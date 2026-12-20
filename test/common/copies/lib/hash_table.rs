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

use std::marker::PhantomData;
use std::ptr;
use crate::lib::functional::equal_to;
use crate::lib::hash_table::{
    BucketListDeallocatorStringHashNode, HashNodeCallReaction,
    HashTableEmplaceUniqueClosureStringBasicStringBasicString, __constrain_hash_2, __hash_const_iterator, __hash_node,
    __hash_node_base, __hash_table,
};
use crate::lib::memory::{UniquePtrArrayStringHashNode, UniquePtrStringHashNode, allocator, allocator_traits};
use crate::lib::string::{HashBasicString, __string_hash, string};
use crate::lib::tuple::{tuple_0, tuple_1, tuple_1_2};
use crate::lib::type_traits::false_type;
use crate::lib::utility::{PairStringHashNodeHashIterator, piecewise_construct_t};
use crate::test_::common::copies::lib::utility::__try_key_extraction;

impl HashNodeCallReaction {
    #[inline]
    pub unsafe fn construct_call_reaction_tuple(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const usize>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) = __hash_node_base::with_next(ptr::null_mut());
        (*this).__hash = __hash;
        allocator_traits::<allocator<Self>>::construct_usize_hash_value_type_tuple(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
            __args_3,
        );
    }

    #[inline]
    pub unsafe fn construct_call_reaction_move(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1_2<*mut usize>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) = __hash_node_base::with_next(ptr::null_mut());
        (*this).__hash = __hash;
        allocator_traits::<allocator<Self>>::construct_usize_hash_value_type_move(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
            __args_3,
        );
    }
}

impl __hash_table<string, HashBasicString, equal_to<string>> {
    #[inline]
    pub unsafe fn __emplace_unique_string_basic_string_basic_string(
        this: *mut Self,
        __args: *mut string,
    ) -> PairStringHashNodeHashIterator {
        __try_key_extraction(
            HashTableEmplaceUniqueClosureStringBasicStringBasicString { this_: this, _of: PhantomData },
            move |__args2: *mut string| -> PairStringHashNodeHashIterator {
                rt::scoped!(UniquePtrStringHashNode, h = Self::__construct_node_string::<*mut string>(this, __args2));
                let r = Self::__node_insert_unique_string(this, UniquePtrStringHashNode::get(&raw const h));
                if r.second {
                    UniquePtrStringHashNode::release(&raw mut h);
                }
                r
            },
            __args,
        )
    }

    pub unsafe fn __move_assign(this: *mut Self, __u: *mut Self, p2: false_type) {
        Self::clear_2(this);
        UniquePtrArrayStringHashNode::reset_with_ptr(
            &raw mut (*this).__bucket_list,
            UniquePtrArrayStringHashNode::release(&raw mut (*__u).__bucket_list),
        );
        *BucketListDeallocatorStringHashNode::size_mut(UniquePtrArrayStringHashNode::get_deleter_mut(
            &raw mut (*this).__bucket_list,
        )) = *BucketListDeallocatorStringHashNode::size_mut(UniquePtrArrayStringHashNode::get_deleter_mut(
            &raw mut (*__u).__bucket_list,
        ));
        *BucketListDeallocatorStringHashNode::size_mut(UniquePtrArrayStringHashNode::get_deleter_mut(
            &raw mut (*__u).__bucket_list,
        )) = 0;
        Self::__move_assign_alloc(this, __u);
        *Self::size_mut(this) = *Self::size_mut(__u);
        HashBasicString::assign_move(Self::hash_function_mut(this), *Self::hash_function_mut(__u));
        *Self::max_load_factor_mut(this) = *Self::max_load_factor_mut(__u);
        equal_to::assign_move(Self::key_eq_mut(this), *Self::key_eq_mut(__u));
        (*this).__first_node.__next = (*__u).__first_node.__next;
        if *Self::size_mut(this) > 0 {
            *UniquePtrArrayStringHashNode::index(
                &raw const (*this).__bucket_list,
                __constrain_hash_2(__hash_node_base::__hash((*this).__first_node.__next), Self::bucket_count(this)),
            ) = __hash_node_base::__ptr(&raw mut (*this).__first_node);
            (*__u).__first_node.__next = ptr::null_mut();
            *Self::size_mut(__u) = 0;
        }
    }

    pub unsafe fn find_string_2(
        this: *const Self,
        __k: *const string,
    ) -> __hash_const_iterator<*mut __hash_node<string, string>> {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size(this) != 0 {
            let hash = (*(Self::hash_function(this) as *const __string_hash)).call(__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayStringHashNode::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == __hash_node_base::__hash(nd)
                        || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::__hash(nd) == hash
                        && (*Self::key_eq(this))
                            .call_string(__hash_node::__get_value(__hash_node_base::__upcast(nd)), __k)
                    {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }
}
