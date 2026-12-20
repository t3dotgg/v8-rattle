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

use crate::experimental::redline::copies::lib::memory::__construct_at_usize;
use crate::experimental::redline::core_::builder::BindingInfo;
use crate::experimental::redline::mutators::explore::Action;
use crate::lib::hash_table::{
    HashIteratorStringView, HashNodeBaseStringView, HashNodeBaseString_5, HashTableAction, HashTableBindingInfo,
    HashTableEmplaceUniqueClosureStringView, __constrain_hash_2, __hash_node, __hash_node_destructor,
    __is_hash_power2_2,
};
use crate::lib::math::ceil_2;
use crate::lib::memory::{
    AllocatorStringHashValueTypeHashNodeAction, UniquePtrBasicStringView, UniquePtrStringHashValueTypeHashNodeAction,
    UniquePtrStringViewHashValueTypeHashNode, allocator_traits,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{TupleStringViewMove, tuple, tuple_5};
use crate::lib::utility::{
    PairStringBasicStringConstAction, PairStringViewBasicStringViewConstBindingInfo, pair, piecewise_construct_t,
};
use crate::opaque::{HashValueTypeAction, HashValueTypeBindingInfo};

impl __hash_node<HashValueTypeAction, PairStringBasicStringConstAction> {
    #[inline]
    pub unsafe fn construct_action(
        this: *mut Self,
        __hash: usize,
        __na: AllocatorStringHashValueTypeHashNodeAction,
        __args: piecewise_construct_t,
        __args_4: tuple<*const basic_string<i8>>,
        __args_5: tuple_5,
    ) {
        *(this as *mut HashNodeBaseString_5) =
            HashNodeBaseString_5::with_next(std::ptr::null_mut::<HashNodeBaseString_5>());
        (*this).__hash = __hash;
        allocator_traits::<AllocatorStringHashValueTypeHashNodeAction>::construct_allocator_ref_tuple_string::<
            Action,
            *const basic_string<i8>,
        >(__na, Self::__get_value(this), __args, __args_4, __args_5);
    }
}

impl HashTableEmplaceUniqueClosureStringView {
    #[inline]
    pub unsafe fn call_string_view(
        this: *const Self,
        __key: *const basic_string_view<i8, CharTraitsI8>,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut TupleStringViewMove,
        __args2_4: *mut tuple<*mut BindingInfo>,
    ) -> pair<HashIteratorStringView, bool> {
        let hash = (*HashTableBindingInfo::hash_function((*this).this_)).call_x_string_view(*__key);
        let mut bc = HashTableBindingInfo::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<HashNodeBaseStringView>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrBasicStringView::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseStringView::__hash(nd) == hash
                            || __constrain_hash_2(HashNodeBaseStringView::__hash(nd), bc) == chash)
                    {
                        if HashNodeBaseStringView::__hash(nd) == hash && (*HashTableBindingInfo::key_eq((*this).this_)).call_y_string_view(__hash_node::<HashValueTypeBindingInfo, PairStringViewBasicStringViewConstBindingInfo>::__get_value(HashNodeBaseStringView::__upcast(nd)), *__key) {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrStringViewHashValueTypeHashNode,
                    h = HashTableBindingInfo::__construct_node_hash_tuple_move_tuple::<tuple<*mut BindingInfo>>(
                        (*this).this_,
                        hash,
                        __args2,
                        __args2_3,
                        __args2_4
                    )
                );
                if (*HashTableBindingInfo::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableBindingInfo::max_load_factor((*this).this_)
                {
                    HashTableBindingInfo::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableBindingInfo::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableBindingInfo::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableBindingInfo::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrBasicStringView::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = HashNodeBaseStringView::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrStringViewHashValueTypeHashNode::arrow(&raw const h) as *mut HashNodeBaseStringView))
                        .__next = (*pn).__next;
                    (*pn).__next = HashNodeBaseStringView::__ptr(UniquePtrStringViewHashValueTypeHashNode::get(
                        &raw const h,
                    ) as *mut HashNodeBaseStringView);
                    // fix up __bucket_list_
                    *UniquePtrBasicStringView::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(UniquePtrStringViewHashValueTypeHashNode::arrow(&raw const h)
                        as *mut HashNodeBaseStringView))
                        .__next
                        .is_null()
                    {
                        *UniquePtrBasicStringView::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                HashNodeBaseStringView::__hash(
                                    (*(UniquePtrStringViewHashValueTypeHashNode::arrow(&raw const h)
                                        as *mut HashNodeBaseStringView))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) =
                            HashNodeBaseStringView::__ptr(UniquePtrStringViewHashValueTypeHashNode::get(&raw const h)
                                as *mut HashNodeBaseStringView);
                    }
                } else {
                    (*(UniquePtrStringViewHashValueTypeHashNode::arrow(&raw const h) as *mut HashNodeBaseStringView))
                        .__next = (*pn).__next;
                    (*pn).__next =
                        UniquePtrStringViewHashValueTypeHashNode::get(&raw const h) as *mut HashNodeBaseStringView;
                }
                nd = UniquePtrStringViewHashValueTypeHashNode::release(&raw mut h) as *mut HashNodeBaseStringView;
                // increment size
                let p = HashTableBindingInfo::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorStringView::with_node(nd), inserted)
    }
}

impl HashTableBindingInfo {
    pub unsafe fn find_string_view(
        this: *mut Self,
        __k: *const basic_string_view<i8, CharTraitsI8>,
    ) -> HashIteratorStringView {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call_x_string_view(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrBasicStringView::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (HashNodeBaseStringView::__hash(nd) == hash
                        || __constrain_hash_2(HashNodeBaseStringView::__hash(nd), bc) == chash)
                {
                    if HashNodeBaseStringView::__hash(nd) == hash && (*Self::key_eq(this)).call_y_string_view(__hash_node::<HashValueTypeBindingInfo, PairStringViewBasicStringViewConstBindingInfo>::__get_value(HashNodeBaseStringView::__upcast(nd)), *__k) {
                        return HashIteratorStringView::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }
}

impl HashTableAction {
    pub unsafe fn __construct_node_hash_string_tuple(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_3: *mut tuple<*const basic_string<i8>>,
        __args_4: *mut tuple_5,
    ) -> UniquePtrStringHashValueTypeHashNodeAction {
        let na = Self::__node_alloc(this);
        let mut h = UniquePtrStringHashValueTypeHashNodeAction::with_p_move(
            allocator_traits::<AllocatorStringHashValueTypeHashNodeAction>::allocate::<
                __hash_node<HashValueTypeAction, PairStringBasicStringConstAction>,
            >(na, 1),
            __hash_node_destructor::<AllocatorStringHashValueTypeHashNodeAction>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_usize(
            UniquePtrStringHashValueTypeHashNodeAction::deref(&raw const h),
            /* hash = */ __hash,
            *na,
            *__args,
            *__args_3,
            *__args_4,
        );
        (*UniquePtrStringHashValueTypeHashNodeAction::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}
