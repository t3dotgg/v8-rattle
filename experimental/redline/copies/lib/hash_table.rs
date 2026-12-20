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

use crate::experimental::redline::copies::lib::memory::{__construct_at_i32, __construct_at_usize};
use crate::experimental::redline::core_::builder::BindingInfo;
use crate::experimental::redline::mutators::explore::Action;
use crate::lib::hash_table::{
    HashNodeAction, HashNodeBindingInfo, HashTableAction, HashTableBindingInfo,
    HashTableEmplaceUniqueClosureStringView, __constrain_hash_2, __hash_iterator, __hash_node_base,
    __hash_node_destructor, __is_hash_power2_2,
};
use crate::lib::math::ceil_2;
use crate::lib::memory::{
    UniquePtrArrayStringView, __construct_at_i32_ptr_hash_value_type, __construct_at_usize_ptr, allocator,
    allocator_traits, unique_ptr_2,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{tuple_0, tuple_1, tuple_1_2};
use crate::lib::utility::{pair, piecewise_construct_t};

impl HashNodeAction {
    #[inline]
    pub unsafe fn construct_action(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const string>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) =
            __hash_node_base::<*mut Self>::with_next(std::ptr::null_mut::<__hash_node_base<*mut Self>>());
        (*this).__hash = __hash;
        allocator_traits::<allocator<Self>>::construct_allocator_string::<Action>(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
            __args_3,
        );
    }
}

impl HashTableEmplaceUniqueClosureStringView {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string_view,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut tuple_1_2<*mut string_view>,
        __args2_3: *mut tuple_1_2<*mut BindingInfo>,
    ) -> pair<__hash_iterator<*mut HashNodeBindingInfo>, bool> {
        let hash = (*HashTableBindingInfo::hash_function_mut((*this).this_)).call_x(*__key);
        let mut bc = HashTableBindingInfo::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeBindingInfo>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayStringView::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeBindingInfo>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeBindingInfo>::__hash(nd), bc)
                                == chash)
                    {
                        if __hash_node_base::<*mut HashNodeBindingInfo>::__hash(nd) == hash
                            && (*HashTableBindingInfo::key_eq_mut((*this).this_)).call_y(
                                HashNodeBindingInfo::__get_value(
                                    __hash_node_base::<*mut HashNodeBindingInfo>::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodeBindingInfo, __hash_node_destructor<allocator<HashNodeBindingInfo>>>, h = HashTableBindingInfo::__construct_node_hash_binding_info((*this).this_, hash, __args2, __args2_2, __args2_3));
                if (*HashTableBindingInfo::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableBindingInfo::max_load_factor_mut((*this).this_)
                {
                    HashTableBindingInfo::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableBindingInfo::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableBindingInfo::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableBindingInfo::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayStringView::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeBindingInfo>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(<unique_ptr_2<HashNodeBindingInfo, __hash_node_destructor<allocator<HashNodeBindingInfo>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeBindingInfo>)).__next = (*pn).__next;
                    (*pn).__next =
                        __hash_node_base::<*mut HashNodeBindingInfo>::__ptr(<unique_ptr_2<
                            HashNodeBindingInfo,
                            __hash_node_destructor<allocator<HashNodeBindingInfo>>,
                        >>::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeBindingInfo>);
                    // fix up __bucket_list_
                    *UniquePtrArrayStringView::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(<unique_ptr_2<HashNodeBindingInfo, __hash_node_destructor<allocator<HashNodeBindingInfo>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeBindingInfo>)).__next.is_null() {
                        *UniquePtrArrayStringView::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(__hash_node_base::<*mut HashNodeBindingInfo>::__hash((*(<unique_ptr_2<HashNodeBindingInfo, __hash_node_destructor<allocator<HashNodeBindingInfo>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeBindingInfo>)).__next), bc)) = __hash_node_base::<*mut HashNodeBindingInfo>::__ptr(<unique_ptr_2<HashNodeBindingInfo, __hash_node_destructor<allocator<HashNodeBindingInfo>>>>::get(&raw const h) as *mut __hash_node_base<*mut HashNodeBindingInfo>);
                    }
                } else {
                    (*(<unique_ptr_2<HashNodeBindingInfo, __hash_node_destructor<allocator<HashNodeBindingInfo>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeBindingInfo>)).__next = (*pn).__next;
                    (*pn).__next = <unique_ptr_2<
                        HashNodeBindingInfo,
                        __hash_node_destructor<allocator<HashNodeBindingInfo>>,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeBindingInfo>;
                }
                nd =
                    <unique_ptr_2<HashNodeBindingInfo, __hash_node_destructor<allocator<HashNodeBindingInfo>>>>::release(
                        &raw mut h,
                    ) as *mut __hash_node_base<*mut HashNodeBindingInfo>;
                // increment size
                let p = HashTableBindingInfo::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeBindingInfo>::with_node(nd), inserted)
    }
}

impl HashTableBindingInfo {
    /// Prepare the container for an insertion of the value __value with the hash
    /// __hash. This does a lookup into the container to see if __value is already
    /// present, and performs a rehash if necessary. Returns a pointer to the
    /// existing element if it exists, otherwise nullptr.
    ///
    /// Note that this function does forward exceptions if key_eq() throws, and never
    /// mutates __value or actually inserts into the map.
    pub unsafe fn __node_insert_unique_prepare(
        this: *mut Self,
        __hash: usize,
        __value: *mut pair<string_view, BindingInfo>,
    ) -> *mut __hash_node_base<*mut HashNodeBindingInfo> {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArrayStringView::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (__hash_node_base::<*mut HashNodeBindingInfo>::__hash(ndptr) == __hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeBindingInfo>::__hash(ndptr), bc) == chash)
                {
                    if __hash_node_base::<*mut HashNodeBindingInfo>::__hash(ndptr) == __hash
                        && (*Self::key_eq_mut(this)).call(
                            HashNodeBindingInfo::__get_value(__hash_node_base::<*mut HashNodeBindingInfo>::__upcast(
                                ndptr,
                            )),
                            __value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size_mut(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor_mut(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size_mut(this)).wrapping_add(1) as f32 / *Self::max_load_factor_mut(this),
                ))),
            );
        }
        std::ptr::null_mut::<__hash_node_base<*mut HashNodeBindingInfo>>()
    }

    pub unsafe fn __node_insert_unique(
        this: *mut Self,
        __nd: *mut HashNodeBindingInfo,
    ) -> pair<__hash_iterator<*mut HashNodeBindingInfo>, bool> {
        (*__nd).__hash = (*Self::hash_function_mut(this)).call(HashNodeBindingInfo::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base::<*mut HashNodeBindingInfo>::__hash(
                __nd as *const __hash_node_base<*mut HashNodeBindingInfo>,
            ),
            HashNodeBindingInfo::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::<*mut HashNodeBindingInfo>::__ptr(
                __nd as *mut __hash_node_base<*mut HashNodeBindingInfo>,
            );
            inserted = true;
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeBindingInfo>::with_node(existing_node), inserted)
    }

    pub unsafe fn find_mut(this: *mut Self, __k: *const string_view) -> __hash_iterator<*mut HashNodeBindingInfo> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash = (*Self::hash_function_mut(this)).call_x(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayStringView::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut HashNodeBindingInfo>::__hash(nd) == hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeBindingInfo>::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::<*mut HashNodeBindingInfo>::__hash(nd) == hash
                        && (*Self::key_eq_mut(this)).call_y(
                            HashNodeBindingInfo::__get_value(__hash_node_base::<*mut HashNodeBindingInfo>::__upcast(
                                nd,
                            )),
                            *__k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_mut(this)
    }

    pub unsafe fn __construct_node(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1_2<*mut string_view>,
        __args_3: *mut tuple_1_2<*mut BindingInfo>,
    ) -> unique_ptr_2<HashNodeBindingInfo, __hash_node_destructor<allocator<HashNodeBindingInfo>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h =
            <unique_ptr_2<HashNodeBindingInfo, __hash_node_destructor<allocator<HashNodeBindingInfo>>>>::with_p_move(
                allocator_traits::<allocator<HashNodeBindingInfo>>::allocate::<HashNodeBindingInfo>(na, 1),
                __hash_node_destructor::<allocator<HashNodeBindingInfo>>::new(na, false),
            );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_ptr_hash_value_type::<string_view, BindingInfo, tuple_1_2<*mut string_view>, *mut string_view>(
            <unique_ptr_2<HashNodeBindingInfo, __hash_node_destructor<allocator<HashNodeBindingInfo>>>>::deref(
                &raw const h,
            ),
            /* hash = */ 0,
            *na,
            *__args,
            *__args_2,
            *__args_3,
        );
        (*<unique_ptr_2<HashNodeBindingInfo, __hash_node_destructor<allocator<HashNodeBindingInfo>>>>::get_deleter(
            &raw mut h,
        ))
        .__value_constructed = true;
        (*<unique_ptr_2<HashNodeBindingInfo, __hash_node_destructor<allocator<HashNodeBindingInfo>>>>::arrow(
            &raw const h,
        ))
        .__hash =
            (*Self::hash_function_mut(this)).call(HashNodeBindingInfo::__get_value(<unique_ptr_2<
                HashNodeBindingInfo,
                __hash_node_destructor<allocator<HashNodeBindingInfo>>,
            >>::arrow(&raw const h)));
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_hash_binding_info(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1_2<*mut string_view>,
        __args_3: *mut tuple_1_2<*mut BindingInfo>,
    ) -> unique_ptr_2<HashNodeBindingInfo, __hash_node_destructor<allocator<HashNodeBindingInfo>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h =
            <unique_ptr_2<HashNodeBindingInfo, __hash_node_destructor<allocator<HashNodeBindingInfo>>>>::with_p_move(
                allocator_traits::<allocator<HashNodeBindingInfo>>::allocate::<HashNodeBindingInfo>(na, 1),
                __hash_node_destructor::<allocator<HashNodeBindingInfo>>::new(na, false),
            );
        let _h = rt::guard(&raw mut h);
        __construct_at_usize_ptr::<string_view, BindingInfo, tuple_1_2<*mut string_view>, *mut string_view>(
            <unique_ptr_2<HashNodeBindingInfo, __hash_node_destructor<allocator<HashNodeBindingInfo>>>>::deref(
                &raw const h,
            ),
            /* hash = */ __hash,
            *na,
            *__args,
            *__args_2,
            *__args_3,
        );
        (*<unique_ptr_2<HashNodeBindingInfo, __hash_node_destructor<allocator<HashNodeBindingInfo>>>>::get_deleter(
            &raw mut h,
        ))
        .__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl HashTableAction {
    pub unsafe fn __construct_node_string(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const string>,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<HashNodeAction, __hash_node_destructor<allocator<HashNodeAction>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<HashNodeAction, __hash_node_destructor<allocator<HashNodeAction>>>>::with_p_move(
            allocator_traits::<allocator<HashNodeAction>>::allocate::<HashNodeAction>(na, 1),
            __hash_node_destructor::<allocator<HashNodeAction>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32(
            <unique_ptr_2<HashNodeAction, __hash_node_destructor<allocator<HashNodeAction>>>>::deref(&raw const h),
            /* hash = */ 0,
            *na,
            *__args,
            *__args_2,
            *__args_3,
        );
        (*<unique_ptr_2<HashNodeAction, __hash_node_destructor<allocator<HashNodeAction>>>>::get_deleter(&raw mut h))
            .__value_constructed = true;
        (*<unique_ptr_2<HashNodeAction, __hash_node_destructor<allocator<HashNodeAction>>>>::arrow(&raw const h))
            .__hash =
            (*Self::hash_function_mut(this)).call(HashNodeAction::__get_value(<unique_ptr_2<
                HashNodeAction,
                __hash_node_destructor<allocator<HashNodeAction>>,
            >>::arrow(&raw const h)));
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_hash_tuple_action(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const string>,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<HashNodeAction, __hash_node_destructor<allocator<HashNodeAction>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<HashNodeAction, __hash_node_destructor<allocator<HashNodeAction>>>>::with_p_move(
            allocator_traits::<allocator<HashNodeAction>>::allocate::<HashNodeAction>(na, 1),
            __hash_node_destructor::<allocator<HashNodeAction>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_usize(
            <unique_ptr_2<HashNodeAction, __hash_node_destructor<allocator<HashNodeAction>>>>::deref(&raw const h),
            /* hash = */ __hash,
            *na,
            *__args,
            *__args_2,
            *__args_3,
        );
        (*<unique_ptr_2<HashNodeAction, __hash_node_destructor<allocator<HashNodeAction>>>>::get_deleter(&raw mut h))
            .__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}
