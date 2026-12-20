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

use crate::lib::algorithm::fill_n_hash_node_ptr___hash_node_base_ptr_ptr;
use crate::lib::functional::__hash_impl_2;
use crate::lib::hash_table::{
    BucketListDeallocatorI32I32HashValueTypeHashNodePtrHashNodeBasePtrAllocator, HashConstIteratorInlineCacheState,
    HashIteratorCanonicalTypeIndex, HashIteratorInlineCacheState, HashIteratorOpIndexHashNodePtr, HashIteratorString,
    HashIteratorString_3, HashIteratorU32HashNodePtr, HashIteratorUsizeHashValueTypeHashNodePtr,
    HashNodeBaseCanonicalTypeIndex, HashNodeBaseInlineCacheState, HashNodeBaseOpIndexHashNodePtr, HashNodeBaseString_4,
    HashNodeBaseU32HashNodePtr, HashNodeBaseUsizeHashValueTypeHashNodePtr, HashNodeI32I32, HashNodeI32ScriptType,
    HashNodeI8CharTraits, HashTableBoolString, HashTableCanonicalTypeIndex, HashTableCrashKeyStoreEntry,
    HashTableEmplaceUniqueClosureCanonicalTypeIndex, HashTableEmplaceUniqueClosureI32HashValueTypeI32I32,
    HashTableEmplaceUniqueClosureI32HashValueTypeI32I32Const, HashTableEmplaceUniqueClosureI32HashValueTypeI32Pair,
    HashTableEmplaceUniqueClosureI32HashValueTypeI32Pair_2, HashTableEmplaceUniqueClosureInlineCacheState,
    HashTableEmplaceUniqueClosureNodeType, HashTableEmplaceUniqueClosureOpIndexOpIndexAllocator,
    HashTableEmplaceUniqueClosureScriptType, HashTableEmplaceUniqueClosureStringHashValueTypeI8,
    HashTableEmplaceUniqueClosureStringHashValueTypeI8_2,
    HashTableEmplaceUniqueClosureStringHashValueTypeStringBasicStringConst,
    HashTableEmplaceUniqueClosureUsizeHashValueTypeString, HashTableEmplaceUniqueClosureUsizeHashValueTypeString_2,
    HashTableI32I32PairAllocator, HashTableI32ScriptType, HashTableI32String, HashTableI8CharTraits,
    HashTableInlineCacheState, HashTableOpIndexOpIndexAllocator, HashTableStringBasicStringUsize, HashTableU32,
    __constrain_hash_2, __hash_iterator, __hash_node, __hash_node_base, __hash_node_destructor, __is_hash_power2_2,
};
use crate::lib::math::ceil_2;
use crate::lib::memory::{
    AllocatorStringHashValueTypeHashNodeBool, AllocatorStringHashValueTypeHashNodeCrashKeyStoreEntry,
    AllocatorStringHashValueTypeHashNodeI32,
    AllocatorTraitsI32HashValueTypeHashNodePtrHashNodeBasePtrI32HashValueTypeHashNodePtrHashNodeBasePtrAllocator,
    UniquePtrBasicString_4, UniquePtrCanonicalTypeIndexHashNode,
    UniquePtrCanonicalTypeIndexHashNodePtrHashNodeBasePtrArray, UniquePtrCrashKeyStoreEntry,
    UniquePtrI32HashValueTypeHashNodeI32,
    UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator,
    UniquePtrInlineCacheStateHashNode, UniquePtrInlineCacheStateHashNodePtrHashNodeBasePtrArray,
    UniquePtrOpIndexHashNodeOpIndexHashNodeAllocatorHashNodeDestructor,
    UniquePtrOpIndexHashNodePtrHashNodeBasePtrArrayOpIndexHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator,
    UniquePtrScriptTypeHashValueTypeHashNode, UniquePtrScriptTypeHashValueTypeHashNodePtrHashNodeBasePtrArray,
    UniquePtrStringHashNodePtrHashNodeBasePtrArray, UniquePtrStringHashValueTypeHashNodeBool,
    UniquePtrStringHashValueTypeHashNodeCrashKeyStoreEntry, UniquePtrStringHashValueTypeHashNodeI32,
    UniquePtrU32HashNode, UniquePtrU32HashNodePtrHashNodeBasePtrArray,
    UniquePtrUsizeHashValueTypeHashNodePtrHashNodeBasePtrArray_3, UniquePtrUsizeHashValueTypeHashNodeString,
    __construct_at_i32_2, allocator, allocator_traits,
};
use crate::lib::string::{__string_hash, basic_string};
use crate::lib::tuple::{tuple, tuple_5};
use crate::lib::unordered_map::{UnorderedMapEqualI32I32, UnorderedMapHasherI32I32};
use crate::lib::utility::{
    PairI32HashValueTypeHashNodePtrHashIterator, PairScriptType, PairStringBasicStringConstBool,
    PairStringBasicStringConstCrashKeyStoreEntry, PairStringBasicStringConstI32, PairUsizeConstString,
    __try_key_extraction_emplace_unique_closure_6, pair, piecewise_construct_t,
};
use crate::opaque::{
    HashValueTypeBool, HashValueTypeCrashKeyStoreEntry, HashValueTypeI32String, HashValueTypeStringUsize,
    __hash_value_type,
};
use crate::src::common::globals::InlineCacheState;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::maglev::maglev_node_type::NodeType;
use crate::src::objects::script::ScriptType;
use crate::src::wasm::value_type::CanonicalTypeIndex;
use crate::test_::unittests::copies::lib::memory::{
    __construct_at_i32___hash_value_type___hash_node_ptr, __construct_at_string___hash_value_type___hash_node_ptr_i32,
    __construct_at_string___hash_value_type___hash_node_ptr_usize,
};
use crate::test_::unittests::copies::lib::utility::{
    __try_key_extraction_i32_pair_i32_pair, __try_key_extraction_i32_pair_i32_pair_move,
    __try_key_extraction_i32_pair_i32_pair_move_2, __try_key_extraction_usize,
};

impl HashNodeI32I32 {
    #[inline]
    pub unsafe fn construct_i32___hash_value_type___hash_node_allocator_ref(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: pair<i32, i32>,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) =
            __hash_node_base::<*mut Self>::with_next(std::ptr::null_mut::<__hash_node_base<*mut Self>>());
        (*this).__hash = __hash;
        allocator_traits::<allocator<Self>>::construct_pair::<i32>(__na, Self::__get_value(this), __args);
    }
}

impl __hash_node<HashValueTypeI32String, PairStringBasicStringConstI32> {
    #[inline]
    pub unsafe fn construct_i8(
        this: *mut Self,
        __hash: usize,
        __na: AllocatorStringHashValueTypeHashNodeI32,
        __args: *mut PairStringBasicStringConstI32,
    ) {
        *(this as *mut HashNodeBaseString_4) =
            HashNodeBaseString_4::with_next(std::ptr::null_mut::<HashNodeBaseString_4>());
        (*this).__hash = __hash;
        allocator_traits::<AllocatorStringHashValueTypeHashNodeI32>::construct_string_pair_move_allocator_ref::<i32>(
            __na,
            Self::__get_value(this),
            __args,
        );
    }
}

impl HashTableI32I32PairAllocator {
    #[inline]
    pub unsafe fn __emplace_unique_i32___hash_value_type_i32_pair(
        this: *mut Self,
        __args: *const pair<i32, i32>,
    ) -> PairI32HashValueTypeHashNodePtrHashIterator {
        __try_key_extraction_i32_pair_i32_pair(
            HashTableEmplaceUniqueClosureI32HashValueTypeI32Pair { this_: this, _of: std::marker::PhantomData },
            HashTableEmplaceUniqueClosureI32HashValueTypeI32Pair_2 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_i32___hash_value_type_i32_pair_move(
        this: *mut Self,
        __args: *mut pair<i32, i32>,
    ) -> PairI32HashValueTypeHashNodePtrHashIterator {
        __try_key_extraction_i32_pair_i32_pair_move(
            HashTableEmplaceUniqueClosureI32HashValueTypeI32I32 { this_: this, _of: std::marker::PhantomData },
            HashTableEmplaceUniqueClosureI32HashValueTypeI32I32Const { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_i32___hash_value_type_i32_pair_move_2(
        this: *mut Self,
        __args: *mut pair<i32, i32>,
    ) -> PairI32HashValueTypeHashNodePtrHashIterator {
        __try_key_extraction_i32_pair_i32_pair_move_2(
            HashTableEmplaceUniqueClosureI32HashValueTypeI32I32 { this_: this, _of: std::marker::PhantomData },
            HashTableEmplaceUniqueClosureI32HashValueTypeI32I32Const { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __assign_value(this: *mut Self, __lhs: *mut pair<i32, i32>, __rhs: *mut pair<i32, i32>) {
        // This is technically UB, since the object was constructed as `const`.
        // Clang doesn't optimize on this currently though.
        (*__lhs).first = (*__rhs).first;
        (*__lhs).second = (*__rhs).second;
    }

    pub unsafe fn assign(this: *mut Self, __other: *const Self) -> *mut Self {
        if this as *const Self == __other {
            return this;
        }
        UnorderedMapHasherI32I32::assign(Self::hash_function(this), Self::hash_function_const(__other));
        UnorderedMapEqualI32I32::assign(Self::key_eq(this), Self::key_eq_const(__other));
        *Self::max_load_factor(this) = Self::max_load_factor_const(__other);
        if Self::size_const(__other) == 0 {
            Self::clear_2(this);
            return this;
        }
        let bucket_count = Self::bucket_count(__other);
        if bucket_count != Self::bucket_count(this) {
            let bucket_list_del = UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator::get_deleter(&raw mut (*this).__bucket_list);
            UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator::reset_with_ptr(&raw mut (*this).__bucket_list, AllocatorTraitsI32HashValueTypeHashNodePtrHashNodeBasePtrI32HashValueTypeHashNodePtrHashNodeBasePtrAllocator::allocate::<*mut __hash_node_base<*mut HashNodeI32I32>>(BucketListDeallocatorI32I32HashValueTypeHashNodePtrHashNodeBasePtrAllocator::__alloc(bucket_list_del), bucket_count));
            *BucketListDeallocatorI32I32HashValueTypeHashNodePtrHashNodeBasePtrAllocator::size(bucket_list_del) =
                bucket_count;
        }
        fill_n_hash_node_ptr___hash_node_base_ptr_ptr::<__hash_value_type<i32, i32>, pair<i32, i32>>(UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator::get_2(&raw const (*this).__bucket_list), bucket_count, &std::ptr::null_mut::<rt::c_void>());
        if (*this).__first_node.__next.is_null() {
            Self::__copy_construct(this, (*__other).__first_node.__next);
            (*this).__size = Self::size_const(__other);
            return this;
        }
        let mut other_iter = (*__other).__first_node.__next;
        let mut own_iter = __hash_node_base::<*mut HashNodeI32I32>::__ptr(&raw mut (*this).__first_node);
        let next = __hash_node_base::<*mut HashNodeI32I32>::__upcast((*own_iter).__next);
        Self::__assign_value(
            this,
            HashNodeI32I32::__get_value(next),
            HashNodeI32I32::__get_value(__hash_node_base::<*mut HashNodeI32I32>::__upcast(other_iter)),
        );
        (*next).__hash = __hash_node_base::<*mut HashNodeI32I32>::__hash(other_iter);
        let mut current_chash =
            __constrain_hash_2(__hash_node_base::<*mut HashNodeI32I32>::__hash((*own_iter).__next), bucket_count);
        *UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator::index(&raw const (*this).__bucket_list, current_chash) = own_iter;
        other_iter = (*other_iter).__next;
        own_iter = (*own_iter).__next;
        // Go through the nodes of the incoming hash table and copy then into the destination hash table, reusing as many
        // existing nodes as posssible in the destination.
        while !other_iter.is_null() && !(*own_iter).__next.is_null() {
            let next_2 = __hash_node_base::<*mut HashNodeI32I32>::__upcast((*own_iter).__next);
            Self::__assign_value(
                this,
                HashNodeI32I32::__get_value(next_2),
                HashNodeI32I32::__get_value(__hash_node_base::<*mut HashNodeI32I32>::__upcast(other_iter)),
            );
            (*next_2).__hash = __hash_node_base::<*mut HashNodeI32I32>::__hash(other_iter);
            let new_chash = __constrain_hash_2((*next_2).__hash, bucket_count);
            if new_chash != current_chash {
                *UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator::index(&raw const (*this).__bucket_list, new_chash) = own_iter;
                current_chash = new_chash;
            }
            other_iter = (*other_iter).__next;
            own_iter = (*own_iter).__next;
        }
        // At this point we either have consumed the whole incoming hash table, or we don't have any more nodes to reuse in
        // the destination. Either continue with constructing new nodes, or deallocate the left over nodes.
        if !(*own_iter).__next.is_null() {
            Self::__deallocate_node_list(this, (*own_iter).__next);
            (*own_iter).__next = std::ptr::null_mut::<__hash_node_base<*mut HashNodeI32I32>>();
        } else {
            Self::__copy_construct_with_own_iter(this, other_iter, own_iter, current_chash);
        }
        (*this).__size = Self::size_const(__other);
        this
    }

    pub unsafe fn __construct_node_hash_i32___hash_value_type(
        this: *mut Self,
        __hash: usize,
        __args: pair<i32, i32>,
    ) -> UniquePtrI32HashValueTypeHashNodeI32 {
        let na = Self::__node_alloc(this);
        let mut h = UniquePtrI32HashValueTypeHashNodeI32::with_p_move(
            allocator_traits::<allocator<HashNodeI32I32>>::allocate::<HashNodeI32I32>(na, 1),
            __hash_node_destructor::<allocator<HashNodeI32I32>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_i32___hash_value_type___hash_node_ptr(
            UniquePtrI32HashValueTypeHashNodeI32::deref(&raw const h),
            /* hash = */ __hash,
            *na,
            __args,
        );
        (*UniquePtrI32HashValueTypeHashNodeI32::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl HashTableBoolString {
    #[inline]
    pub unsafe fn __emplace_unique_string___hash_value_type(
        this: *mut Self,
        __args: *mut pair<*mut i8, bool>,
    ) -> pair<HashIteratorString, bool> {
        __try_key_extraction_emplace_unique_closure_6::<
            HashTableEmplaceUniqueClosureStringHashValueTypeI8,
            HashTableEmplaceUniqueClosureStringHashValueTypeI8_2,
            *mut pair<*mut i8, bool>,
            HashIteratorString,
        >(
            HashTableEmplaceUniqueClosureStringHashValueTypeI8 { this_: this, _of: std::marker::PhantomData },
            HashTableEmplaceUniqueClosureStringHashValueTypeI8_2 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    pub unsafe fn __construct_node(
        this: *mut Self,
        __args: *mut pair<*mut i8, bool>,
    ) -> UniquePtrStringHashValueTypeHashNodeBool {
        let na = Self::__node_alloc(this);
        let mut h = UniquePtrStringHashValueTypeHashNodeBool::with_p_move(
            allocator_traits::<AllocatorStringHashValueTypeHashNodeBool>::allocate::<
                __hash_node<HashValueTypeBool, PairStringBasicStringConstBool>,
            >(na, 1),
            __hash_node_destructor::<AllocatorStringHashValueTypeHashNodeBool>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_string___hash_value_type___hash_node_ptr_i32(
            UniquePtrStringHashValueTypeHashNodeBool::deref(&raw const h),
            /* hash = */ 0,
            *na,
            __args,
        );
        (*UniquePtrStringHashValueTypeHashNodeBool::get_deleter(&raw mut h)).__value_constructed = true;
        (*UniquePtrStringHashValueTypeHashNodeBool::arrow(&raw const h)).__hash = (*Self::hash_function(this))
            .call_string(__hash_node::<HashValueTypeBool, PairStringBasicStringConstBool>::__get_value(
                UniquePtrStringHashValueTypeHashNodeBool::arrow(&raw const h),
            ));
        core::mem::forget(_h);
        h
    }
}

impl HashTableStringBasicStringUsize {
    #[inline]
    pub unsafe fn __emplace_unique_usize___hash_value_type(
        this: *mut Self,
        __args: *mut PairUsizeConstString,
    ) -> pair<HashIteratorUsizeHashValueTypeHashNodePtr, bool> {
        __try_key_extraction_usize(
            HashTableEmplaceUniqueClosureUsizeHashValueTypeString { this_: this, _of: std::marker::PhantomData },
            HashTableEmplaceUniqueClosureUsizeHashValueTypeString_2 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }
}

impl HashTableEmplaceUniqueClosureI32HashValueTypeI32Pair {
    #[inline]
    pub unsafe fn call_i32___hash_value_type_i32_pair(
        this: *const Self,
        __key: *const i32,
        __args2: *const pair<i32, i32>,
    ) -> PairI32HashValueTypeHashNodePtrHashIterator {
        let hash = (*HashTableI32I32PairAllocator::hash_function((*this).this_)).call_x_i32(*__key);
        let mut bc = HashTableI32I32PairAllocator::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeI32I32>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeI32I32>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeI32I32>::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::<*mut HashNodeI32I32>::__hash(nd) == hash
                            && (*HashTableI32I32PairAllocator::key_eq((*this).this_)).call_y_pair(
                                *HashNodeI32I32::__get_value(__hash_node_base::<*mut HashNodeI32I32>::__upcast(nd)),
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
                rt::scoped!(
                    UniquePtrI32HashValueTypeHashNodeI32,
                    h = HashTableI32I32PairAllocator::__construct_node_hash((*this).this_, hash, *__args2)
                );
                if (*HashTableI32I32PairAllocator::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableI32I32PairAllocator::max_load_factor((*this).this_)
                {
                    HashTableI32I32PairAllocator::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableI32I32PairAllocator::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableI32I32PairAllocator::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableI32I32PairAllocator::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeI32I32>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrI32HashValueTypeHashNodeI32::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI32I32>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeI32I32>::__ptr(
                        UniquePtrI32HashValueTypeHashNodeI32::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeI32I32>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(UniquePtrI32HashValueTypeHashNodeI32::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI32I32>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(__hash_node_base::<*mut HashNodeI32I32>::__hash((*(UniquePtrI32HashValueTypeHashNodeI32::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeI32I32>)).__next), bc)) = __hash_node_base::<*mut HashNodeI32I32>::__ptr(UniquePtrI32HashValueTypeHashNodeI32::get(&raw const h) as *mut __hash_node_base<*mut HashNodeI32I32>);
                    }
                } else {
                    (*(UniquePtrI32HashValueTypeHashNodeI32::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI32I32>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrI32HashValueTypeHashNodeI32::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI32I32>;
                }
                nd = UniquePtrI32HashValueTypeHashNodeI32::release(&raw mut h)
                    as *mut __hash_node_base<*mut HashNodeI32I32>;
                // increment size
                let p = HashTableI32I32PairAllocator::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairI32HashValueTypeHashNodePtrHashIterator::with_u1(
            __hash_iterator::<*mut HashNodeI32I32>::with_node(nd),
            inserted,
        )
    }

    #[inline]
    pub unsafe fn call_i32___hash_value_type_i32_pair_2(
        this: *const Self,
        __key: *const i32,
        __args2: *const pair<i32, i32>,
    ) -> PairI32HashValueTypeHashNodePtrHashIterator {
        let hash = (*HashTableI32I32PairAllocator::hash_function((*this).this_)).call_x_i32(*__key);
        let mut bc = HashTableI32I32PairAllocator::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeI32I32>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeI32I32>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeI32I32>::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::<*mut HashNodeI32I32>::__hash(nd) == hash
                            && (*HashTableI32I32PairAllocator::key_eq((*this).this_)).call_y_pair(
                                *HashNodeI32I32::__get_value(__hash_node_base::<*mut HashNodeI32I32>::__upcast(nd)),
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
                rt::scoped!(
                    UniquePtrI32HashValueTypeHashNodeI32,
                    h = HashTableI32I32PairAllocator::__construct_node_hash_i32___hash_value_type(
                        (*this).this_,
                        hash,
                        *__args2
                    )
                );
                if (*HashTableI32I32PairAllocator::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableI32I32PairAllocator::max_load_factor((*this).this_)
                {
                    HashTableI32I32PairAllocator::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableI32I32PairAllocator::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableI32I32PairAllocator::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableI32I32PairAllocator::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeI32I32>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrI32HashValueTypeHashNodeI32::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI32I32>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeI32I32>::__ptr(
                        UniquePtrI32HashValueTypeHashNodeI32::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeI32I32>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(UniquePtrI32HashValueTypeHashNodeI32::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI32I32>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(__hash_node_base::<*mut HashNodeI32I32>::__hash((*(UniquePtrI32HashValueTypeHashNodeI32::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeI32I32>)).__next), bc)) = __hash_node_base::<*mut HashNodeI32I32>::__ptr(UniquePtrI32HashValueTypeHashNodeI32::get(&raw const h) as *mut __hash_node_base<*mut HashNodeI32I32>);
                    }
                } else {
                    (*(UniquePtrI32HashValueTypeHashNodeI32::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI32I32>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrI32HashValueTypeHashNodeI32::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI32I32>;
                }
                nd = UniquePtrI32HashValueTypeHashNodeI32::release(&raw mut h)
                    as *mut __hash_node_base<*mut HashNodeI32I32>;
                // increment size
                let p = HashTableI32I32PairAllocator::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairI32HashValueTypeHashNodePtrHashIterator::with_u1(
            __hash_iterator::<*mut HashNodeI32I32>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureI32HashValueTypeI32I32 {
    #[inline]
    pub unsafe fn call_i32___hash_value_type_i32_i32_const(
        this: *const Self,
        __key: *const i32,
        __args2: *mut pair<i32, i32>,
    ) -> PairI32HashValueTypeHashNodePtrHashIterator {
        let hash = (*HashTableI32I32PairAllocator::hash_function((*this).this_)).call_x_i32(*__key);
        let mut bc = HashTableI32I32PairAllocator::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeI32I32>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeI32I32>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeI32I32>::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::<*mut HashNodeI32I32>::__hash(nd) == hash
                            && (*HashTableI32I32PairAllocator::key_eq((*this).this_)).call_y_pair(
                                *HashNodeI32I32::__get_value(__hash_node_base::<*mut HashNodeI32I32>::__upcast(nd)),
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
                rt::scoped!(
                    UniquePtrI32HashValueTypeHashNodeI32,
                    h = HashTableI32I32PairAllocator::__construct_node_hash((*this).this_, hash, *__args2)
                );
                if (*HashTableI32I32PairAllocator::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableI32I32PairAllocator::max_load_factor((*this).this_)
                {
                    HashTableI32I32PairAllocator::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableI32I32PairAllocator::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableI32I32PairAllocator::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableI32I32PairAllocator::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeI32I32>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrI32HashValueTypeHashNodeI32::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI32I32>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeI32I32>::__ptr(
                        UniquePtrI32HashValueTypeHashNodeI32::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeI32I32>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(UniquePtrI32HashValueTypeHashNodeI32::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI32I32>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(__hash_node_base::<*mut HashNodeI32I32>::__hash((*(UniquePtrI32HashValueTypeHashNodeI32::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeI32I32>)).__next), bc)) = __hash_node_base::<*mut HashNodeI32I32>::__ptr(UniquePtrI32HashValueTypeHashNodeI32::get(&raw const h) as *mut __hash_node_base<*mut HashNodeI32I32>);
                    }
                } else {
                    (*(UniquePtrI32HashValueTypeHashNodeI32::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI32I32>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrI32HashValueTypeHashNodeI32::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI32I32>;
                }
                nd = UniquePtrI32HashValueTypeHashNodeI32::release(&raw mut h)
                    as *mut __hash_node_base<*mut HashNodeI32I32>;
                // increment size
                let p = HashTableI32I32PairAllocator::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairI32HashValueTypeHashNodePtrHashIterator::with_u1(
            __hash_iterator::<*mut HashNodeI32I32>::with_node(nd),
            inserted,
        )
    }

    #[inline]
    pub unsafe fn call_i32___hash_value_type_i32_i32(
        this: *const Self,
        __key: *const i32,
        __args2: *mut pair<i32, i32>,
    ) -> PairI32HashValueTypeHashNodePtrHashIterator {
        let hash = (*HashTableI32I32PairAllocator::hash_function((*this).this_)).call_x_i32(*__key);
        let mut bc = HashTableI32I32PairAllocator::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeI32I32>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeI32I32>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeI32I32>::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::<*mut HashNodeI32I32>::__hash(nd) == hash
                            && (*HashTableI32I32PairAllocator::key_eq((*this).this_)).call_y_pair(
                                *HashNodeI32I32::__get_value(__hash_node_base::<*mut HashNodeI32I32>::__upcast(nd)),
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
                rt::scoped!(
                    UniquePtrI32HashValueTypeHashNodeI32,
                    h = HashTableI32I32PairAllocator::__construct_node_hash_usize_pair::<pair<i32, i32>>(
                        (*this).this_,
                        hash,
                        *__args2
                    )
                );
                if (*HashTableI32I32PairAllocator::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableI32I32PairAllocator::max_load_factor((*this).this_)
                {
                    HashTableI32I32PairAllocator::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableI32I32PairAllocator::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableI32I32PairAllocator::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableI32I32PairAllocator::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeI32I32>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrI32HashValueTypeHashNodeI32::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI32I32>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeI32I32>::__ptr(
                        UniquePtrI32HashValueTypeHashNodeI32::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeI32I32>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(UniquePtrI32HashValueTypeHashNodeI32::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI32I32>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(__hash_node_base::<*mut HashNodeI32I32>::__hash((*(UniquePtrI32HashValueTypeHashNodeI32::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeI32I32>)).__next), bc)) = __hash_node_base::<*mut HashNodeI32I32>::__ptr(UniquePtrI32HashValueTypeHashNodeI32::get(&raw const h) as *mut __hash_node_base<*mut HashNodeI32I32>);
                    }
                } else {
                    (*(UniquePtrI32HashValueTypeHashNodeI32::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI32I32>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrI32HashValueTypeHashNodeI32::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI32I32>;
                }
                nd = UniquePtrI32HashValueTypeHashNodeI32::release(&raw mut h)
                    as *mut __hash_node_base<*mut HashNodeI32I32>;
                // increment size
                let p = HashTableI32I32PairAllocator::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairI32HashValueTypeHashNodePtrHashIterator::with_u1(
            __hash_iterator::<*mut HashNodeI32I32>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureStringHashValueTypeStringBasicStringConst {
    #[inline]
    pub unsafe fn call_string___hash_value_type(
        this: *const Self,
        __key: *const basic_string<i8>,
        __args2: *mut PairStringBasicStringConstI32,
    ) -> pair<HashIteratorString_3, bool> {
        let hash = (*HashTableI32String::hash_function((*this).this_)).call_x_string_2(__key);
        let mut bc = HashTableI32String::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<HashNodeBaseString_4>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrBasicString_4::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseString_4::__hash(nd) == hash
                            || __constrain_hash_2(HashNodeBaseString_4::__hash(nd), bc) == chash)
                    {
                        if HashNodeBaseString_4::__hash(nd) == hash
                            && (*HashTableI32String::key_eq((*this).this_)).call_y_string_2(
                                __hash_node::<HashValueTypeI32String, PairStringBasicStringConstI32>::__get_value(
                                    HashNodeBaseString_4::__upcast(nd),
                                ),
                                __key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrStringHashValueTypeHashNodeI32,
                    h = HashTableI32String::__construct_node_hash_string___hash_value_type(
                        (*this).this_,
                        hash,
                        __args2
                    )
                );
                if (*HashTableI32String::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableI32String::max_load_factor((*this).this_)
                {
                    HashTableI32String::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableI32String::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableI32String::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableI32String::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrBasicString_4::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = HashNodeBaseString_4::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrStringHashValueTypeHashNodeI32::arrow(&raw const h) as *mut HashNodeBaseString_4))
                        .__next = (*pn).__next;
                    (*pn).__next = HashNodeBaseString_4::__ptr(UniquePtrStringHashValueTypeHashNodeI32::get(
                        &raw const h,
                    ) as *mut HashNodeBaseString_4);
                    // fix up __bucket_list_
                    *UniquePtrBasicString_4::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(UniquePtrStringHashValueTypeHashNodeI32::arrow(&raw const h) as *mut HashNodeBaseString_4))
                        .__next
                        .is_null()
                    {
                        *UniquePtrBasicString_4::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                HashNodeBaseString_4::__hash(
                                    (*(UniquePtrStringHashValueTypeHashNodeI32::arrow(&raw const h)
                                        as *mut HashNodeBaseString_4))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = HashNodeBaseString_4::__ptr(
                            UniquePtrStringHashValueTypeHashNodeI32::get(&raw const h) as *mut HashNodeBaseString_4
                        );
                    }
                } else {
                    (*(UniquePtrStringHashValueTypeHashNodeI32::arrow(&raw const h) as *mut HashNodeBaseString_4))
                        .__next = (*pn).__next;
                    (*pn).__next =
                        UniquePtrStringHashValueTypeHashNodeI32::get(&raw const h) as *mut HashNodeBaseString_4;
                }
                nd = UniquePtrStringHashValueTypeHashNodeI32::release(&raw mut h) as *mut HashNodeBaseString_4;
                // increment size
                let p = HashTableI32String::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorString_3::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureUsizeHashValueTypeString {
    #[inline]
    pub unsafe fn call_usize___hash_value_type(
        this: *const Self,
        __key: *const usize,
        __args2: *mut PairUsizeConstString,
    ) -> pair<HashIteratorUsizeHashValueTypeHashNodePtr, bool> {
        let hash = (*HashTableStringBasicStringUsize::hash_function((*this).this_)).call_x_usize(*__key);
        let mut bc = HashTableStringBasicStringUsize::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<HashNodeBaseUsizeHashValueTypeHashNodePtr>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrUsizeHashValueTypeHashNodePtrHashNodeBasePtrArray_3::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseUsizeHashValueTypeHashNodePtr::__hash(nd) == hash
                            || __constrain_hash_2(HashNodeBaseUsizeHashValueTypeHashNodePtr::__hash(nd), bc) == chash)
                    {
                        if HashNodeBaseUsizeHashValueTypeHashNodePtr::__hash(nd) == hash
                            && (*HashTableStringBasicStringUsize::key_eq((*this).this_)).call_y_usize_2(
                                __hash_node::<HashValueTypeStringUsize, PairUsizeConstString>::__get_value(
                                    HashNodeBaseUsizeHashValueTypeHashNodePtr::__upcast(nd),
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
                rt::scoped!(
                    UniquePtrUsizeHashValueTypeHashNodeString,
                    h = HashTableStringBasicStringUsize::__construct_node_hash_usize_2::<*mut PairUsizeConstString>(
                        (*this).this_,
                        hash,
                        __args2
                    )
                );
                if (*HashTableStringBasicStringUsize::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableStringBasicStringUsize::max_load_factor((*this).this_)
                {
                    HashTableStringBasicStringUsize::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableStringBasicStringUsize::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableStringBasicStringUsize::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableStringBasicStringUsize::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrUsizeHashValueTypeHashNodePtrHashNodeBasePtrArray_3::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = HashNodeBaseUsizeHashValueTypeHashNodePtr::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrUsizeHashValueTypeHashNodeString::arrow(&raw const h)
                        as *mut HashNodeBaseUsizeHashValueTypeHashNodePtr))
                        .__next = (*pn).__next;
                    (*pn).__next = HashNodeBaseUsizeHashValueTypeHashNodePtr::__ptr(
                        UniquePtrUsizeHashValueTypeHashNodeString::get(&raw const h)
                            as *mut HashNodeBaseUsizeHashValueTypeHashNodePtr,
                    );
                    // fix up __bucket_list_
                    *UniquePtrUsizeHashValueTypeHashNodePtrHashNodeBasePtrArray_3::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(UniquePtrUsizeHashValueTypeHashNodeString::arrow(&raw const h)
                        as *mut HashNodeBaseUsizeHashValueTypeHashNodePtr))
                        .__next
                        .is_null()
                    {
                        *UniquePtrUsizeHashValueTypeHashNodePtrHashNodeBasePtrArray_3::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                HashNodeBaseUsizeHashValueTypeHashNodePtr::__hash(
                                    (*(UniquePtrUsizeHashValueTypeHashNodeString::arrow(&raw const h)
                                        as *mut HashNodeBaseUsizeHashValueTypeHashNodePtr))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = HashNodeBaseUsizeHashValueTypeHashNodePtr::__ptr(
                            UniquePtrUsizeHashValueTypeHashNodeString::get(&raw const h)
                                as *mut HashNodeBaseUsizeHashValueTypeHashNodePtr,
                        );
                    }
                } else {
                    (*(UniquePtrUsizeHashValueTypeHashNodeString::arrow(&raw const h)
                        as *mut HashNodeBaseUsizeHashValueTypeHashNodePtr))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrUsizeHashValueTypeHashNodeString::get(&raw const h)
                        as *mut HashNodeBaseUsizeHashValueTypeHashNodePtr;
                }
                nd = UniquePtrUsizeHashValueTypeHashNodeString::release(&raw mut h)
                    as *mut HashNodeBaseUsizeHashValueTypeHashNodePtr;
                // increment size
                let p = HashTableStringBasicStringUsize::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorUsizeHashValueTypeHashNodePtr::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureScriptType {
    #[inline]
    pub unsafe fn call_script_type(
        this: *const Self,
        __key: *const ScriptType,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut tuple<*mut ScriptType>,
        __args2_4: *mut tuple_5,
    ) -> PairScriptType {
        let hash = (*HashTableI32ScriptType::hash_function((*this).this_)).call_x_script_type(*__key);
        let mut bc = HashTableI32ScriptType::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeI32ScriptType>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrScriptTypeHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeI32ScriptType>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeI32ScriptType>::__hash(nd), bc)
                                == chash)
                    {
                        if __hash_node_base::<*mut HashNodeI32ScriptType>::__hash(nd) == hash
                            && (*HashTableI32ScriptType::key_eq((*this).this_)).call_y_script_type(
                                *HashNodeI32ScriptType::__get_value(
                                    __hash_node_base::<*mut HashNodeI32ScriptType>::__upcast(nd),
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
                rt::scoped!(
                    UniquePtrScriptTypeHashValueTypeHashNode,
                    h = HashTableI32ScriptType::__construct_node_hash_tuple_tuple::<*mut ScriptType>(
                        (*this).this_,
                        hash,
                        *__args2,
                        *__args2_3,
                        *__args2_4
                    )
                );
                if (*HashTableI32ScriptType::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableI32ScriptType::max_load_factor((*this).this_)
                {
                    HashTableI32ScriptType::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableI32ScriptType::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableI32ScriptType::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableI32ScriptType::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrScriptTypeHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeI32ScriptType>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrScriptTypeHashValueTypeHashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI32ScriptType>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeI32ScriptType>::__ptr(
                        UniquePtrScriptTypeHashValueTypeHashNode::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeI32ScriptType>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrScriptTypeHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(UniquePtrScriptTypeHashValueTypeHashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI32ScriptType>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrScriptTypeHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeI32ScriptType>::__hash(
                                    (*(UniquePtrScriptTypeHashValueTypeHashNode::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut HashNodeI32ScriptType>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeI32ScriptType>::__ptr(
                            UniquePtrScriptTypeHashValueTypeHashNode::get(&raw const h)
                                as *mut __hash_node_base<*mut HashNodeI32ScriptType>,
                        );
                    }
                } else {
                    (*(UniquePtrScriptTypeHashValueTypeHashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI32ScriptType>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrScriptTypeHashValueTypeHashNode::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI32ScriptType>;
                }
                nd = UniquePtrScriptTypeHashValueTypeHashNode::release(&raw mut h)
                    as *mut __hash_node_base<*mut HashNodeI32ScriptType>;
                // increment size
                let p = HashTableI32ScriptType::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairScriptType::with_u1(__hash_iterator::<*mut HashNodeI32ScriptType>::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureInlineCacheState {
    #[inline]
    pub unsafe fn call_inline_cache_state(
        this: *const Self,
        __key: *const InlineCacheState,
        __args2: *const InlineCacheState,
    ) -> pair<HashIteratorInlineCacheState, bool> {
        let hash = (*(HashTableInlineCacheState::hash_function((*this).this_)
            as *const __hash_impl_2<InlineCacheState>))
            .call(*__key);
        let mut bc = HashTableInlineCacheState::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<HashNodeBaseInlineCacheState>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrInlineCacheStateHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseInlineCacheState::__hash(nd) == hash
                            || __constrain_hash_2(HashNodeBaseInlineCacheState::__hash(nd), bc) == chash)
                    {
                        if HashNodeBaseInlineCacheState::__hash(nd) == hash
                            && (*HashTableInlineCacheState::key_eq((*this).this_)).call_inline_cache_state(
                                *__hash_node::<InlineCacheState, InlineCacheState>::__get_value(
                                    HashNodeBaseInlineCacheState::__upcast(nd),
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
                rt::scoped!(
                    UniquePtrInlineCacheStateHashNode,
                    h = HashTableInlineCacheState::__construct_node_hash((*this).this_, hash, *__args2)
                );
                if (*HashTableInlineCacheState::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableInlineCacheState::max_load_factor((*this).this_)
                {
                    HashTableInlineCacheState::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableInlineCacheState::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableInlineCacheState::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableInlineCacheState::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrInlineCacheStateHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = HashNodeBaseInlineCacheState::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrInlineCacheStateHashNode::arrow(&raw const h) as *mut HashNodeBaseInlineCacheState))
                        .__next = (*pn).__next;
                    (*pn).__next = HashNodeBaseInlineCacheState::__ptr(UniquePtrInlineCacheStateHashNode::get(
                        &raw const h,
                    )
                        as *mut HashNodeBaseInlineCacheState);
                    // fix up __bucket_list_
                    *UniquePtrInlineCacheStateHashNodePtrHashNodeBasePtrArray::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(UniquePtrInlineCacheStateHashNode::arrow(&raw const h) as *mut HashNodeBaseInlineCacheState))
                        .__next
                        .is_null()
                    {
                        *UniquePtrInlineCacheStateHashNodePtrHashNodeBasePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                HashNodeBaseInlineCacheState::__hash(
                                    (*(UniquePtrInlineCacheStateHashNode::arrow(&raw const h)
                                        as *mut HashNodeBaseInlineCacheState))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) =
                            HashNodeBaseInlineCacheState::__ptr(UniquePtrInlineCacheStateHashNode::get(&raw const h)
                                as *mut HashNodeBaseInlineCacheState);
                    }
                } else {
                    (*(UniquePtrInlineCacheStateHashNode::arrow(&raw const h) as *mut HashNodeBaseInlineCacheState))
                        .__next = (*pn).__next;
                    (*pn).__next =
                        UniquePtrInlineCacheStateHashNode::get(&raw const h) as *mut HashNodeBaseInlineCacheState;
                }
                nd = UniquePtrInlineCacheStateHashNode::release(&raw mut h) as *mut HashNodeBaseInlineCacheState;
                // increment size
                let p = HashTableInlineCacheState::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorInlineCacheState::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureOpIndexOpIndexAllocator {
    #[inline]
    pub unsafe fn call_op_index(
        this: *const Self,
        __key: *const OpIndex,
        __args2: *const OpIndex,
    ) -> pair<HashIteratorOpIndexHashNodePtr, bool> {
        let hash = (*HashTableOpIndexOpIndexAllocator::hash_function((*this).this_)).call(*__key);
        let mut bc = HashTableOpIndexOpIndexAllocator::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<HashNodeBaseOpIndexHashNodePtr>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrOpIndexHashNodePtrHashNodeBasePtrArrayOpIndexHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseOpIndexHashNodePtr::__hash(nd) == hash
                            || __constrain_hash_2(HashNodeBaseOpIndexHashNodePtr::__hash(nd), bc) == chash)
                    {
                        if HashNodeBaseOpIndexHashNodePtr::__hash(nd) == hash
                            && (*HashTableOpIndexOpIndexAllocator::key_eq((*this).this_)).call_op_index(
                                *__hash_node::<OpIndex, OpIndex>::__get_value(
                                    HashNodeBaseOpIndexHashNodePtr::__upcast(nd),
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
                rt::scoped!(
                    UniquePtrOpIndexHashNodeOpIndexHashNodeAllocatorHashNodeDestructor,
                    h = HashTableOpIndexOpIndexAllocator::__construct_node_hash((*this).this_, hash, *__args2)
                );
                if (*HashTableOpIndexOpIndexAllocator::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableOpIndexOpIndexAllocator::max_load_factor((*this).this_)
                {
                    HashTableOpIndexOpIndexAllocator::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableOpIndexOpIndexAllocator::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableOpIndexOpIndexAllocator::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableOpIndexOpIndexAllocator::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrOpIndexHashNodePtrHashNodeBasePtrArrayOpIndexHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = HashNodeBaseOpIndexHashNodePtr::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrOpIndexHashNodeOpIndexHashNodeAllocatorHashNodeDestructor::arrow(&raw const h)
                        as *mut HashNodeBaseOpIndexHashNodePtr))
                        .__next = (*pn).__next;
                    (*pn).__next = HashNodeBaseOpIndexHashNodePtr::__ptr(
                        UniquePtrOpIndexHashNodeOpIndexHashNodeAllocatorHashNodeDestructor::get(&raw const h)
                            as *mut HashNodeBaseOpIndexHashNodePtr,
                    );
                    // fix up __bucket_list_
                    *UniquePtrOpIndexHashNodePtrHashNodeBasePtrArrayOpIndexHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(UniquePtrOpIndexHashNodeOpIndexHashNodeAllocatorHashNodeDestructor::arrow(&raw const h)
                        as *mut HashNodeBaseOpIndexHashNodePtr))
                        .__next
                        .is_null()
                    {
                        *UniquePtrOpIndexHashNodePtrHashNodeBasePtrArrayOpIndexHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(HashNodeBaseOpIndexHashNodePtr::__hash((*(UniquePtrOpIndexHashNodeOpIndexHashNodeAllocatorHashNodeDestructor::arrow(&raw const h) as *mut HashNodeBaseOpIndexHashNodePtr)).__next), bc)) = HashNodeBaseOpIndexHashNodePtr::__ptr(UniquePtrOpIndexHashNodeOpIndexHashNodeAllocatorHashNodeDestructor::get(&raw const h) as *mut HashNodeBaseOpIndexHashNodePtr);
                    }
                } else {
                    (*(UniquePtrOpIndexHashNodeOpIndexHashNodeAllocatorHashNodeDestructor::arrow(&raw const h)
                        as *mut HashNodeBaseOpIndexHashNodePtr))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrOpIndexHashNodeOpIndexHashNodeAllocatorHashNodeDestructor::get(&raw const h)
                        as *mut HashNodeBaseOpIndexHashNodePtr;
                }
                nd = UniquePtrOpIndexHashNodeOpIndexHashNodeAllocatorHashNodeDestructor::release(&raw mut h)
                    as *mut HashNodeBaseOpIndexHashNodePtr;
                // increment size
                let p = HashTableOpIndexOpIndexAllocator::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorOpIndexHashNodePtr::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureNodeType {
    #[inline]
    pub unsafe fn call_node_type(
        this: *const Self,
        __key: *const NodeType,
        __args2: *const NodeType,
    ) -> pair<HashIteratorU32HashNodePtr, bool> {
        let hash = (*(HashTableU32::hash_function((*this).this_) as *const __hash_impl_2<u32>)).call(*__key);
        let mut bc = HashTableU32::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<HashNodeBaseU32HashNodePtr>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrU32HashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseU32HashNodePtr::__hash(nd) == hash
                            || __constrain_hash_2(HashNodeBaseU32HashNodePtr::__hash(nd), bc) == chash)
                    {
                        if HashNodeBaseU32HashNodePtr::__hash(nd) == hash
                            && (*HashTableU32::key_eq((*this).this_)).call_5(
                                *__hash_node::<u32, u32>::__get_value(HashNodeBaseU32HashNodePtr::__upcast(nd)),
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
                rt::scoped!(
                    UniquePtrU32HashNode,
                    h = HashTableU32::__construct_node_hash((*this).this_, hash, *__args2)
                );
                if (*HashTableU32::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableU32::max_load_factor((*this).this_)
                {
                    HashTableU32::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableU32::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableU32::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableU32::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrU32HashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = HashNodeBaseU32HashNodePtr::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrU32HashNode::arrow(&raw const h) as *mut HashNodeBaseU32HashNodePtr)).__next =
                        (*pn).__next;
                    (*pn).__next = HashNodeBaseU32HashNodePtr::__ptr(
                        UniquePtrU32HashNode::get(&raw const h) as *mut HashNodeBaseU32HashNodePtr
                    );
                    // fix up __bucket_list_
                    *UniquePtrU32HashNodePtrHashNodeBasePtrArray::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(UniquePtrU32HashNode::arrow(&raw const h) as *mut HashNodeBaseU32HashNodePtr))
                        .__next
                        .is_null()
                    {
                        *UniquePtrU32HashNodePtrHashNodeBasePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                HashNodeBaseU32HashNodePtr::__hash(
                                    (*(UniquePtrU32HashNode::arrow(&raw const h) as *mut HashNodeBaseU32HashNodePtr))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = HashNodeBaseU32HashNodePtr::__ptr(
                            UniquePtrU32HashNode::get(&raw const h) as *mut HashNodeBaseU32HashNodePtr
                        );
                    }
                } else {
                    (*(UniquePtrU32HashNode::arrow(&raw const h) as *mut HashNodeBaseU32HashNodePtr)).__next =
                        (*pn).__next;
                    (*pn).__next = UniquePtrU32HashNode::get(&raw const h) as *mut HashNodeBaseU32HashNodePtr;
                }
                nd = UniquePtrU32HashNode::release(&raw mut h) as *mut HashNodeBaseU32HashNodePtr;
                // increment size
                let p = HashTableU32::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorU32HashNodePtr::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureCanonicalTypeIndex {
    #[inline]
    pub unsafe fn call_canonical_type_index(
        this: *const Self,
        __key: *const CanonicalTypeIndex,
        __args2: *const CanonicalTypeIndex,
    ) -> pair<HashIteratorCanonicalTypeIndex, bool> {
        let hash = (*HashTableCanonicalTypeIndex::hash_function((*this).this_)).call_2::<CanonicalTypeIndex>(*__key);
        let mut bc = HashTableCanonicalTypeIndex::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<HashNodeBaseCanonicalTypeIndex>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrCanonicalTypeIndexHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseCanonicalTypeIndex::__hash(nd) == hash
                            || __constrain_hash_2(HashNodeBaseCanonicalTypeIndex::__hash(nd), bc) == chash)
                    {
                        if HashNodeBaseCanonicalTypeIndex::__hash(nd) == hash
                            && (*HashTableCanonicalTypeIndex::key_eq((*this).this_)).call_canonical_type_index(
                                *__hash_node::<CanonicalTypeIndex, CanonicalTypeIndex>::__get_value(
                                    HashNodeBaseCanonicalTypeIndex::__upcast(nd),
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
                rt::scoped!(
                    UniquePtrCanonicalTypeIndexHashNode,
                    h = HashTableCanonicalTypeIndex::__construct_node_hash((*this).this_, hash, *__args2)
                );
                if (*HashTableCanonicalTypeIndex::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableCanonicalTypeIndex::max_load_factor((*this).this_)
                {
                    HashTableCanonicalTypeIndex::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableCanonicalTypeIndex::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableCanonicalTypeIndex::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableCanonicalTypeIndex::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrCanonicalTypeIndexHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = HashNodeBaseCanonicalTypeIndex::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrCanonicalTypeIndexHashNode::arrow(&raw const h)
                        as *mut HashNodeBaseCanonicalTypeIndex))
                        .__next = (*pn).__next;
                    (*pn).__next =
                        HashNodeBaseCanonicalTypeIndex::__ptr(UniquePtrCanonicalTypeIndexHashNode::get(&raw const h)
                            as *mut HashNodeBaseCanonicalTypeIndex);
                    // fix up __bucket_list_
                    *UniquePtrCanonicalTypeIndexHashNodePtrHashNodeBasePtrArray::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(UniquePtrCanonicalTypeIndexHashNode::arrow(&raw const h)
                        as *mut HashNodeBaseCanonicalTypeIndex))
                        .__next
                        .is_null()
                    {
                        *UniquePtrCanonicalTypeIndexHashNodePtrHashNodeBasePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                HashNodeBaseCanonicalTypeIndex::__hash(
                                    (*(UniquePtrCanonicalTypeIndexHashNode::arrow(&raw const h)
                                        as *mut HashNodeBaseCanonicalTypeIndex))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = HashNodeBaseCanonicalTypeIndex::__ptr(
                            UniquePtrCanonicalTypeIndexHashNode::get(&raw const h)
                                as *mut HashNodeBaseCanonicalTypeIndex,
                        );
                    }
                } else {
                    (*(UniquePtrCanonicalTypeIndexHashNode::arrow(&raw const h)
                        as *mut HashNodeBaseCanonicalTypeIndex))
                        .__next = (*pn).__next;
                    (*pn).__next =
                        UniquePtrCanonicalTypeIndexHashNode::get(&raw const h) as *mut HashNodeBaseCanonicalTypeIndex;
                }
                nd = UniquePtrCanonicalTypeIndexHashNode::release(&raw mut h) as *mut HashNodeBaseCanonicalTypeIndex;
                // increment size
                let p = HashTableCanonicalTypeIndex::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorCanonicalTypeIndex::with_node(nd), inserted)
    }
}

impl HashTableI8CharTraits {
    pub unsafe fn find_string_basic_string(
        this: *mut Self,
        __k: *const basic_string<i8>,
    ) -> __hash_iterator<*mut HashNodeI8CharTraits> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash = (*(Self::hash_function(this) as *const __string_hash)).call(__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd =
                *UniquePtrStringHashNodePtrHashNodeBasePtrArray::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut HashNodeI8CharTraits>::__hash(nd) == hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeI8CharTraits>::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::<*mut HashNodeI8CharTraits>::__hash(nd) == hash
                        && (*Self::key_eq(this)).call_string(
                            HashNodeI8CharTraits::__get_value(__hash_node_base::<*mut HashNodeI8CharTraits>::__upcast(
                                nd,
                            )),
                            __k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }
}

impl HashTableInlineCacheState {
    pub unsafe fn find_inline_cache_state(
        this: *mut Self,
        __k: *const InlineCacheState,
    ) -> HashIteratorInlineCacheState {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash = (*(Self::hash_function(this) as *const __hash_impl_2<InlineCacheState>)).call(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrInlineCacheStateHashNodePtrHashNodeBasePtrArray::index(
                &raw const (*this).__bucket_list,
                chash,
            );
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (HashNodeBaseInlineCacheState::__hash(nd) == hash
                        || __constrain_hash_2(HashNodeBaseInlineCacheState::__hash(nd), bc) == chash)
                {
                    if HashNodeBaseInlineCacheState::__hash(nd) == hash
                        && (*Self::key_eq(this)).call_inline_cache_state(
                            *__hash_node::<InlineCacheState, InlineCacheState>::__get_value(
                                HashNodeBaseInlineCacheState::__upcast(nd),
                            ),
                            *__k,
                        )
                    {
                        return HashIteratorInlineCacheState::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }

    pub unsafe fn find_const_inline_cache_state(
        this: *const Self,
        __k: *const InlineCacheState,
    ) -> HashConstIteratorInlineCacheState {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size_const(this) != 0 {
            let hash = (*(Self::hash_function_const(this) as *const __hash_impl_2<InlineCacheState>)).call(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrInlineCacheStateHashNodePtrHashNodeBasePtrArray::index(
                &raw const (*this).__bucket_list,
                chash,
            );
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == HashNodeBaseInlineCacheState::__hash(nd)
                        || __constrain_hash_2(HashNodeBaseInlineCacheState::__hash(nd), bc) == chash)
                {
                    if HashNodeBaseInlineCacheState::__hash(nd) == hash
                        && (*Self::key_eq_const(this)).call_inline_cache_state(
                            *__hash_node::<InlineCacheState, InlineCacheState>::__get_value(
                                HashNodeBaseInlineCacheState::__upcast(nd),
                            ),
                            *__k,
                        )
                    {
                        return HashConstIteratorInlineCacheState::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_const(this)
    }
}

impl HashTableCrashKeyStoreEntry {
    pub unsafe fn __construct_node(
        this: *mut Self,
        __args: *mut *const i8,
        __args_2: *mut *mut rt::c_void,
    ) -> UniquePtrStringHashValueTypeHashNodeCrashKeyStoreEntry {
        let na = Self::__node_alloc(this);
        let mut h = UniquePtrStringHashValueTypeHashNodeCrashKeyStoreEntry::with_p_move(
            allocator_traits::<AllocatorStringHashValueTypeHashNodeCrashKeyStoreEntry>::allocate::<
                __hash_node<HashValueTypeCrashKeyStoreEntry, PairStringBasicStringConstCrashKeyStoreEntry>,
            >(na, 1),
            __hash_node_destructor::<AllocatorStringHashValueTypeHashNodeCrashKeyStoreEntry>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_2::<
            HashValueTypeCrashKeyStoreEntry,
            basic_string<i8>,
            UniquePtrCrashKeyStoreEntry,
            *const i8,
            *mut *mut rt::c_void,
            *mut *const i8,
            *mut rt::c_void,
        >(
            UniquePtrStringHashValueTypeHashNodeCrashKeyStoreEntry::deref(&raw const h),
            /* hash = */ 0,
            *na,
            *__args,
            __args_2,
        );
        (*UniquePtrStringHashValueTypeHashNodeCrashKeyStoreEntry::get_deleter(&raw mut h)).__value_constructed = true;
        (*UniquePtrStringHashValueTypeHashNodeCrashKeyStoreEntry::arrow(&raw const h)).__hash = (*Self::hash_function(
            this,
        ))
        .call_string(
            __hash_node::<HashValueTypeCrashKeyStoreEntry, PairStringBasicStringConstCrashKeyStoreEntry>::__get_value(
                UniquePtrStringHashValueTypeHashNodeCrashKeyStoreEntry::arrow(&raw const h),
            ),
        );
        core::mem::forget(_h);
        h
    }
}

impl HashTableI32String {
    pub unsafe fn __construct_node_hash_string___hash_value_type(
        this: *mut Self,
        __hash: usize,
        __args: *mut PairStringBasicStringConstI32,
    ) -> UniquePtrStringHashValueTypeHashNodeI32 {
        let na = Self::__node_alloc(this);
        let mut h = UniquePtrStringHashValueTypeHashNodeI32::with_p_move(
            allocator_traits::<AllocatorStringHashValueTypeHashNodeI32>::allocate::<
                __hash_node<HashValueTypeI32String, PairStringBasicStringConstI32>,
            >(na, 1),
            __hash_node_destructor::<AllocatorStringHashValueTypeHashNodeI32>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_string___hash_value_type___hash_node_ptr_usize(
            UniquePtrStringHashValueTypeHashNodeI32::deref(&raw const h),
            /* hash = */ __hash,
            *na,
            __args,
        );
        (*UniquePtrStringHashValueTypeHashNodeI32::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}
