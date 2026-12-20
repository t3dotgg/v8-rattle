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

use crate::lib::algorithm::fill_n_hash_node;
use crate::lib::functional::{__hash_impl_2, equal_to, hash};
use crate::lib::hash_table::{
    HashNodeBoolString, HashNodeI32I32HashValueType, HashNodeI32ScriptType, HashNodeI32String,
    HashNodeStringBasicStringUsize, HashTableBoolString, HashTableCanonicalTypeIndex,
    HashTableEmplaceUniqueClosureCanonicalTypeIndex, HashTableEmplaceUniqueClosureI32HashValueTypeI32,
    HashTableEmplaceUniqueClosureI32HashValueTypeI32Pair, HashTableEmplaceUniqueClosureInlineCacheState,
    HashTableEmplaceUniqueClosureMutrtcvoid, HashTableEmplaceUniqueClosureNodeType,
    HashTableEmplaceUniqueClosureOpIndexAllocator, HashTableEmplaceUniqueClosureScriptType,
    HashTableEmplaceUniqueClosureStringHashValueTypeI8, HashTableEmplaceUniqueClosureStringHashValueTypeStringConst,
    HashTableEmplaceUniqueClosureUsizeHashValueTypeString, HashTableI32I32Allocator, HashTableI32ScriptType,
    HashTableI32String, HashTableInlineCacheState, HashTableOpIndexOpIndexAllocator, HashTableStringBasicStringUsize,
    HashTableU32, __bucket_list_deallocator, __constrain_hash_2, __hash_const_iterator, __hash_iterator, __hash_node,
    __hash_node_base, __hash_node_destructor, __hash_table, __is_hash_power2_2,
};
use crate::lib::math::ceil_2;
use crate::lib::memory::{
    UniquePtrArrayCanonicalTypeIndex, UniquePtrArrayI32HashValueTypeAllocator, UniquePtrArrayInlineCacheState,
    UniquePtrArrayOpIndexHashNodeAllocator, UniquePtrArrayScriptType, UniquePtrArrayStringHashNode,
    UniquePtrArrayStringHashValueType_4, UniquePtrArrayU32HashNode, UniquePtrArrayUsizeHashValueType_3,
    UniquePtrCanonicalTypeIndex, UniquePtrInlineCacheState, UniquePtrOpIndexHashNodeAllocator,
    UniquePtrStringHashValueTypeCrashKeyStoreEntry, UniquePtrU32HashNode, __construct_at_i32_hash_node,
    __construct_at_i32_hash_value_type, __construct_at_i32_i32_move, __construct_at_i32_ptr_ref,
    __construct_at_i32_ref, allocator, allocator_traits, default_delete, unique_ptr, unique_ptr_2,
};
use crate::lib::string::{HashBasicString, __string_hash, string};
use crate::lib::tuple::{tuple_0, tuple_1_2};
use crate::lib::unordered_map::{
    UnorderedMapEqualI32I32, UnorderedMapEqualI8CharTraitsCrashKeyStoreEntry, UnorderedMapHasherI32I32,
    UnorderedMapHasherI8CharTraitsCrashKeyStoreEntry,
};
use crate::lib::utility::{
    PairCanonicalTypeIndexHashIterator, PairInlineCacheStateHashIterator, PairOpIndexHashNodeHashIterator,
    PairStringBasicStringCrashKeyStoreEntry, PairStringHashValueType, PairU32HashNodeHashIterator,
    __try_key_extraction, pair, piecewise_construct_t,
};
use crate::opaque::{HashValueTypeCrashKeyStoreEntry, __hash_value_type};
use crate::src::common::globals::InlineCacheState;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::maglev::maglev_node_type::NodeType;
use crate::src::objects::script::ScriptType;
use crate::src::wasm::value_type::CanonicalTypeIndex;
use crate::test_::unittests::copies::lib::memory::{
    __construct_at_i32_hash_value_type_i32, __construct_at_i32_hash_value_type_usize,
    __construct_at_string_hash_node_usize,
};
use crate::test_::unittests::copies::lib::utility::{
    __try_key_extraction_emplace_unique_closure_closure, __try_key_extraction_emplace_unique_closure_i32,
    __try_key_extraction_emplace_unique_closure_i32_2, __try_key_extraction_emplace_unique_closure_i32_move,
    __try_key_extraction_emplace_unique_closure_i32_move_2, __try_key_extraction_emplace_unique_closure_i8,
    __try_key_extraction_emplace_unique_closure_usize,
};
use crate::test_::unittests::test_utils::CrashKeyStoreEntry;

impl HashNodeI32I32HashValueType {
    #[inline]
    pub unsafe fn construct_i32_hash_value_type(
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

impl HashNodeBoolString {
    #[inline]
    pub unsafe fn construct_i8_char_traits(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: *mut pair<*mut i8, bool>,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) =
            __hash_node_base::<*mut Self>::with_next(std::ptr::null_mut::<__hash_node_base<*mut Self>>());
        (*this).__hash = __hash;
        allocator_traits::<allocator<Self>>::construct_string_hash_value_type(__na, Self::__get_value(this), __args);
    }
}

impl HashNodeI32String {
    #[inline]
    pub unsafe fn construct_i8_char_traits(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: *mut pair<string, i32>,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) =
            __hash_node_base::<*mut Self>::with_next(std::ptr::null_mut::<__hash_node_base<*mut Self>>());
        (*this).__hash = __hash;
        allocator_traits::<allocator<Self>>::construct_string_move_allocator_ref::<i32>(
            __na,
            Self::__get_value(this),
            __args,
        );
    }
}

impl HashTableI32I32Allocator {
    #[inline]
    pub unsafe fn __emplace_unique_i32_hash_value_type(
        this: *mut Self,
        __args: *const pair<i32, i32>,
    ) -> pair<__hash_iterator<*mut HashNodeI32I32HashValueType>, bool> {
        __try_key_extraction_emplace_unique_closure_i32(
            HashTableEmplaceUniqueClosureI32HashValueTypeI32Pair { this_: this, _of: std::marker::PhantomData },
            move |__args2: pair<i32, i32>| -> pair<__hash_iterator<*mut HashNodeI32I32HashValueType>, bool> {
                rt::scoped!(unique_ptr_2<HashNodeI32I32HashValueType, __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>>, h = Self::__construct_node_2::<pair<i32, i32>, *const pair<i32, i32>>(this, __args2));
                let r = Self::__node_insert_unique_i32(
                    this,
                    <unique_ptr_2<
                        HashNodeI32I32HashValueType,
                        __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>,
                    >>::get(&raw const h),
                );
                if r.second {
                    <unique_ptr_2<
                        HashNodeI32I32HashValueType,
                        __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>,
                    >>::release(&raw mut h);
                }
                r
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_i32_hash_value_type_2(
        this: *mut Self,
        __args: *const pair<i32, i32>,
    ) -> pair<__hash_iterator<*mut HashNodeI32I32HashValueType>, bool> {
        __try_key_extraction_emplace_unique_closure_i32_2(
            HashTableEmplaceUniqueClosureI32HashValueTypeI32Pair { this_: this, _of: std::marker::PhantomData },
            move |__args2: pair<i32, i32>| -> pair<__hash_iterator<*mut HashNodeI32I32HashValueType>, bool> {
                rt::scoped!(unique_ptr_2<HashNodeI32I32HashValueType, __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>>, h = Self::__construct_node_i32_hash_value_type_i32(this, __args2));
                let r = Self::__node_insert_unique_i32(
                    this,
                    <unique_ptr_2<
                        HashNodeI32I32HashValueType,
                        __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>,
                    >>::get(&raw const h),
                );
                if r.second {
                    <unique_ptr_2<
                        HashNodeI32I32HashValueType,
                        __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>,
                    >>::release(&raw mut h);
                }
                r
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_i32_hash_value_type_move(
        this: *mut Self,
        __args: *mut pair<i32, i32>,
    ) -> pair<__hash_iterator<*mut HashNodeI32I32HashValueType>, bool> {
        __try_key_extraction_emplace_unique_closure_i32_move(
            HashTableEmplaceUniqueClosureI32HashValueTypeI32 { this_: this, _of: std::marker::PhantomData },
            move |__args2: pair<i32, i32>| -> pair<__hash_iterator<*mut HashNodeI32I32HashValueType>, bool> {
                rt::scoped!(unique_ptr_2<HashNodeI32I32HashValueType, __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>>, h = Self::__construct_node_2::<pair<i32, i32>, pair<i32, i32>>(this, __args2));
                let r = Self::__node_insert_unique_i32(
                    this,
                    <unique_ptr_2<
                        HashNodeI32I32HashValueType,
                        __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>,
                    >>::get(&raw const h),
                );
                if r.second {
                    <unique_ptr_2<
                        HashNodeI32I32HashValueType,
                        __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>,
                    >>::release(&raw mut h);
                }
                r
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_i32_hash_value_type_move_2(
        this: *mut Self,
        __args: *mut pair<i32, i32>,
    ) -> pair<__hash_iterator<*mut HashNodeI32I32HashValueType>, bool> {
        __try_key_extraction_emplace_unique_closure_i32_move_2(
            HashTableEmplaceUniqueClosureI32HashValueTypeI32 { this_: this, _of: std::marker::PhantomData },
            move |__args2: pair<i32, i32>| -> pair<__hash_iterator<*mut HashNodeI32I32HashValueType>, bool> {
                rt::scoped!(unique_ptr_2<HashNodeI32I32HashValueType, __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>>, h = Self::__construct_node_i32_hash_value_type_i32_move(this, __args2));
                let r = Self::__node_insert_unique_i32(
                    this,
                    <unique_ptr_2<
                        HashNodeI32I32HashValueType,
                        __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>,
                    >>::get(&raw const h),
                );
                if r.second {
                    <unique_ptr_2<
                        HashNodeI32I32HashValueType,
                        __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>,
                    >>::release(&raw mut h);
                }
                r
            },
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
        UnorderedMapHasherI32I32::assign(Self::hash_function_mut(this), Self::hash_function(__other));
        UnorderedMapEqualI32I32::assign(Self::key_eq_mut(this), Self::key_eq(__other));
        *Self::max_load_factor_mut(this) = Self::max_load_factor(__other);
        if Self::size(__other) == 0 {
            Self::clear(this);
            return this;
        }
        let bucket_count = Self::bucket_count(__other);
        if bucket_count != Self::bucket_count(this) {
            let bucket_list_del =
                UniquePtrArrayI32HashValueTypeAllocator::get_deleter_mut(&raw mut (*this).__bucket_list);
            UniquePtrArrayI32HashValueTypeAllocator::reset_with_ptr(&raw mut (*this).__bucket_list, allocator_traits::<allocator<*mut __hash_node_base<*mut HashNodeI32I32HashValueType>>>::allocate::<*mut __hash_node_base<*mut HashNodeI32I32HashValueType>>(__bucket_list_deallocator::<allocator<*mut __hash_node_base<*mut HashNodeI32I32HashValueType>>>::__alloc_mut(bucket_list_del), bucket_count));
            *__bucket_list_deallocator::<allocator<*mut __hash_node_base<*mut HashNodeI32I32HashValueType>>>::size_mut(bucket_list_del) = bucket_count;
        }
        fill_n_hash_node::<__hash_value_type<i32, i32>, pair<i32, i32>>(
            UniquePtrArrayI32HashValueTypeAllocator::get_2(&raw const (*this).__bucket_list),
            bucket_count,
            &std::ptr::null_mut::<rt::c_void>(),
        );
        if (*this).__first_node.__next.is_null() {
            Self::__copy_construct(this, (*__other).__first_node.__next);
            (*this).__size = Self::size(__other);
            return this;
        }
        let mut other_iter = (*__other).__first_node.__next;
        let mut own_iter = __hash_node_base::<*mut HashNodeI32I32HashValueType>::__ptr(&raw mut (*this).__first_node);
        let next = __hash_node_base::<*mut HashNodeI32I32HashValueType>::__upcast((*own_iter).__next);
        Self::__assign_value(
            this,
            HashNodeI32I32HashValueType::__get_value(next),
            HashNodeI32I32HashValueType::__get_value(__hash_node_base::<*mut HashNodeI32I32HashValueType>::__upcast(
                other_iter,
            )),
        );
        (*next).__hash = __hash_node_base::<*mut HashNodeI32I32HashValueType>::__hash(other_iter);
        let mut current_chash = __constrain_hash_2(
            __hash_node_base::<*mut HashNodeI32I32HashValueType>::__hash((*own_iter).__next),
            bucket_count,
        );
        *UniquePtrArrayI32HashValueTypeAllocator::index(&raw const (*this).__bucket_list, current_chash) = own_iter;
        other_iter = (*other_iter).__next;
        own_iter = (*own_iter).__next;
        // Go through the nodes of the incoming hash table and copy then into the destination hash table, reusing as many
        // existing nodes as posssible in the destination.
        while !other_iter.is_null() && !(*own_iter).__next.is_null() {
            let next_2 = __hash_node_base::<*mut HashNodeI32I32HashValueType>::__upcast((*own_iter).__next);
            Self::__assign_value(
                this,
                HashNodeI32I32HashValueType::__get_value(next_2),
                HashNodeI32I32HashValueType::__get_value(
                    __hash_node_base::<*mut HashNodeI32I32HashValueType>::__upcast(other_iter),
                ),
            );
            (*next_2).__hash = __hash_node_base::<*mut HashNodeI32I32HashValueType>::__hash(other_iter);
            let new_chash = __constrain_hash_2((*next_2).__hash, bucket_count);
            if new_chash != current_chash {
                *UniquePtrArrayI32HashValueTypeAllocator::index(&raw const (*this).__bucket_list, new_chash) = own_iter;
                current_chash = new_chash;
            }
            other_iter = (*other_iter).__next;
            own_iter = (*own_iter).__next;
        }
        // At this point we either have consumed the whole incoming hash table, or we don't have any more nodes to reuse in
        // the destination. Either continue with constructing new nodes, or deallocate the left over nodes.
        if !(*own_iter).__next.is_null() {
            Self::__deallocate_node_list(this, (*own_iter).__next);
            (*own_iter).__next = std::ptr::null_mut::<__hash_node_base<*mut HashNodeI32I32HashValueType>>();
        } else {
            Self::__copy_construct_with_own_iter(this, other_iter, own_iter, current_chash);
        }
        (*this).__size = Self::size(__other);
        this
    }

    pub unsafe fn __construct_node_i32_hash_value_type_i32(
        this: *mut Self,
        __args: pair<i32, i32>,
    ) -> unique_ptr_2<HashNodeI32I32HashValueType, __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            HashNodeI32I32HashValueType,
            __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>,
        >>::with_p_move(
            allocator_traits::<allocator<HashNodeI32I32HashValueType>>::allocate::<HashNodeI32I32HashValueType>(na, 1),
            __hash_node_destructor::<allocator<HashNodeI32I32HashValueType>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_hash_value_type_i32(<unique_ptr_2<HashNodeI32I32HashValueType, __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>>>::deref(&raw const h), /* hash = */ 0, *na, __args);
        (*<unique_ptr_2<HashNodeI32I32HashValueType, __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>>>::get_deleter(&raw mut h)).__value_constructed = true;
        (*<unique_ptr_2<HashNodeI32I32HashValueType, __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>>>::arrow(&raw const h)).__hash = (*Self::hash_function_mut(this)).call_i32(*HashNodeI32I32HashValueType::__get_value(<unique_ptr_2<HashNodeI32I32HashValueType, __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>>>::arrow(&raw const h)));
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_i32_hash_value_type_i32_move(
        this: *mut Self,
        __args: pair<i32, i32>,
    ) -> unique_ptr_2<HashNodeI32I32HashValueType, __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            HashNodeI32I32HashValueType,
            __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>,
        >>::with_p_move(
            allocator_traits::<allocator<HashNodeI32I32HashValueType>>::allocate::<HashNodeI32I32HashValueType>(na, 1),
            __hash_node_destructor::<allocator<HashNodeI32I32HashValueType>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_hash_value_type::<i32, i32, allocator<HashNodeI32I32HashValueType>, pair<i32, i32>, allocator<HashNodeI32I32HashValueType>>(<unique_ptr_2<HashNodeI32I32HashValueType, __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>>>::deref(&raw const h), /* hash = */ 0, *na, __args);
        (*<unique_ptr_2<HashNodeI32I32HashValueType, __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>>>::get_deleter(&raw mut h)).__value_constructed = true;
        (*<unique_ptr_2<HashNodeI32I32HashValueType, __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>>>::arrow(&raw const h)).__hash = (*Self::hash_function_mut(this)).call_i32(*HashNodeI32I32HashValueType::__get_value(<unique_ptr_2<HashNodeI32I32HashValueType, __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>>>::arrow(&raw const h)));
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_hash_i32(
        this: *mut Self,
        __hash: usize,
        __args: pair<i32, i32>,
    ) -> unique_ptr_2<HashNodeI32I32HashValueType, __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            HashNodeI32I32HashValueType,
            __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>,
        >>::with_p_move(
            allocator_traits::<allocator<HashNodeI32I32HashValueType>>::allocate::<HashNodeI32I32HashValueType>(na, 1),
            __hash_node_destructor::<allocator<HashNodeI32I32HashValueType>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_i32_hash_value_type_usize(<unique_ptr_2<HashNodeI32I32HashValueType, __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>>>::deref(&raw const h), /* hash = */ __hash, *na, __args);
        (*<unique_ptr_2<HashNodeI32I32HashValueType, __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>>>::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl HashTableBoolString {
    #[inline]
    pub unsafe fn __emplace_unique_string(
        this: *mut Self,
        __args: *mut pair<*mut i8, bool>,
    ) -> pair<__hash_iterator<*mut HashNodeBoolString>, bool> {
        __try_key_extraction_emplace_unique_closure_i8(
            HashTableEmplaceUniqueClosureStringHashValueTypeI8 { this_: this, _of: std::marker::PhantomData },
            move |__args2: *mut pair<*mut i8, bool>| -> pair<__hash_iterator<*mut HashNodeBoolString>, bool> {
                rt::scoped!(unique_ptr_2<HashNodeBoolString, __hash_node_destructor<allocator<HashNodeBoolString>>>, h = Self::__construct_node_pair::<*mut i8>(this, __args2));
                let r = Self::__node_insert_unique(
                    this,
                    <unique_ptr_2<HashNodeBoolString, __hash_node_destructor<allocator<HashNodeBoolString>>>>::get(
                        &raw const h,
                    ),
                );
                if r.second {
                    <unique_ptr_2<HashNodeBoolString, __hash_node_destructor<allocator<HashNodeBoolString>>>>::release(
                        &raw mut h,
                    );
                }
                r
            },
            __args,
        )
    }
}

impl
    __hash_table<
        HashValueTypeCrashKeyStoreEntry,
        UnorderedMapHasherI8CharTraitsCrashKeyStoreEntry,
        UnorderedMapEqualI8CharTraitsCrashKeyStoreEntry,
        PairStringBasicStringCrashKeyStoreEntry,
    >
{
    #[inline]
    pub unsafe fn __emplace_unique_mutrtcvoid(
        this: *mut Self,
        __args: *mut *const i8,
        __args_2: *mut *mut rt::c_void,
    ) -> PairStringHashValueType {
        __try_key_extraction_emplace_unique_closure_closure(
            HashTableEmplaceUniqueClosureMutrtcvoid { this_: this, _of: std::marker::PhantomData },
            move |__args2: *mut *const i8, __args2_2: *mut *mut rt::c_void| -> PairStringHashValueType {
                rt::scoped!(
                    UniquePtrStringHashValueTypeCrashKeyStoreEntry,
                    h = Self::__construct_node_mutrtcvoid(this, __args2, __args2_2)
                );
                let r =
                    Self::__node_insert_unique(this, UniquePtrStringHashValueTypeCrashKeyStoreEntry::get(&raw const h));
                if r.second {
                    UniquePtrStringHashValueTypeCrashKeyStoreEntry::release(&raw mut h);
                }
                r
            },
            __args,
            __args_2,
        )
    }

    pub unsafe fn __construct_node_mutrtcvoid(
        this: *mut Self,
        __args: *mut *const i8,
        __args_2: *mut *mut rt::c_void,
    ) -> UniquePtrStringHashValueTypeCrashKeyStoreEntry {
        let na = Self::__node_alloc_mut(this);
        let mut h = UniquePtrStringHashValueTypeCrashKeyStoreEntry::with_p_move(
            allocator_traits::<
                allocator<__hash_node<HashValueTypeCrashKeyStoreEntry, PairStringBasicStringCrashKeyStoreEntry>>,
            >::allocate::<__hash_node<HashValueTypeCrashKeyStoreEntry, PairStringBasicStringCrashKeyStoreEntry>>(
                na, 1
            ),
            __hash_node_destructor::<
                allocator<__hash_node<HashValueTypeCrashKeyStoreEntry, PairStringBasicStringCrashKeyStoreEntry>>,
            >::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_i32_move::<
            HashValueTypeCrashKeyStoreEntry,
            string,
            unique_ptr<CrashKeyStoreEntry, default_delete<CrashKeyStoreEntry>>,
            allocator<__hash_node<HashValueTypeCrashKeyStoreEntry, PairStringBasicStringCrashKeyStoreEntry>>,
            *const i8,
            *mut *mut rt::c_void,
            allocator<__hash_node<HashValueTypeCrashKeyStoreEntry, PairStringBasicStringCrashKeyStoreEntry>>,
            *mut *const i8,
            *mut rt::c_void,
        >(
            UniquePtrStringHashValueTypeCrashKeyStoreEntry::deref(&raw const h),
            /* hash = */ 0,
            *na,
            *__args,
            __args_2,
        );
        (*UniquePtrStringHashValueTypeCrashKeyStoreEntry::get_deleter(&raw mut h)).__value_constructed = true;
        (*UniquePtrStringHashValueTypeCrashKeyStoreEntry::arrow(&raw const h)).__hash =
            (*Self::hash_function_mut(this)).call(__hash_node::<
                HashValueTypeCrashKeyStoreEntry,
                PairStringBasicStringCrashKeyStoreEntry,
            >::__get_value(
                UniquePtrStringHashValueTypeCrashKeyStoreEntry::arrow(&raw const h),
            ));
        core::mem::forget(_h);
        h
    }
}

impl HashTableStringBasicStringUsize {
    #[inline]
    pub unsafe fn __emplace_unique_usize_hash_value_type(
        this: *mut Self,
        __args: *mut pair<usize, string>,
    ) -> pair<__hash_iterator<*mut HashNodeStringBasicStringUsize>, bool> {
        __try_key_extraction_emplace_unique_closure_usize(HashTableEmplaceUniqueClosureUsizeHashValueTypeString { this_: this, _of: std::marker::PhantomData }, move |__args2: *mut pair<usize, string>| -> pair<__hash_iterator<*mut HashNodeStringBasicStringUsize>, bool> {
            rt::scoped!(unique_ptr_2<HashNodeStringBasicStringUsize, __hash_node_destructor<allocator<HashNodeStringBasicStringUsize>>>, h = Self::__construct_node_usize_hash_value_type(this, __args2));
            let r = Self::__node_insert_unique_usize(this, <unique_ptr_2<HashNodeStringBasicStringUsize, __hash_node_destructor<allocator<HashNodeStringBasicStringUsize>>>>::get(&raw const h));
            if r.second {
                <unique_ptr_2<HashNodeStringBasicStringUsize, __hash_node_destructor<allocator<HashNodeStringBasicStringUsize>>>>::release(&raw mut h);
            }
            r
        }, __args)
    }

    pub unsafe fn __construct_node_usize_hash_value_type(
        this: *mut Self,
        __args: *mut pair<usize, string>,
    ) -> unique_ptr_2<HashNodeStringBasicStringUsize, __hash_node_destructor<allocator<HashNodeStringBasicStringUsize>>>
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            HashNodeStringBasicStringUsize,
            __hash_node_destructor<allocator<HashNodeStringBasicStringUsize>>,
        >>::with_p_move(
            allocator_traits::<allocator<HashNodeStringBasicStringUsize>>::allocate::<HashNodeStringBasicStringUsize>(
                na, 1,
            ),
            __hash_node_destructor::<allocator<HashNodeStringBasicStringUsize>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_ref::<
            __hash_value_type<usize, string>,
            pair<usize, string>,
            *mut pair<usize, string>,
            (),
            false,
            (),
            (),
        >(
            <unique_ptr_2<
                HashNodeStringBasicStringUsize,
                __hash_node_destructor<allocator<HashNodeStringBasicStringUsize>>,
            >>::deref(&raw const h),
            /* hash = */ 0,
            *na,
            __args,
        );
        (*<unique_ptr_2<
            HashNodeStringBasicStringUsize,
            __hash_node_destructor<allocator<HashNodeStringBasicStringUsize>>,
        >>::get_deleter(&raw mut h))
        .__value_constructed = true;
        (*<unique_ptr_2<
            HashNodeStringBasicStringUsize,
            __hash_node_destructor<allocator<HashNodeStringBasicStringUsize>>,
        >>::arrow(&raw const h))
        .__hash =
            (*Self::hash_function_mut(this)).call_usize(HashNodeStringBasicStringUsize::__get_value(<unique_ptr_2<
                HashNodeStringBasicStringUsize,
                __hash_node_destructor<allocator<HashNodeStringBasicStringUsize>>,
            >>::arrow(
                &raw const h
            )));
        core::mem::forget(_h);
        h
    }
}

impl HashTableU32 {
    #[inline]
    pub unsafe fn __emplace_unique_node_type(this: *mut Self, __args: *const NodeType) -> PairU32HashNodeHashIterator {
        __try_key_extraction::<NodeType, hash<u32>, equal_to<u32>, allocator<u32>, HashTableU32, NodeType>(
            HashTableEmplaceUniqueClosureNodeType { this_: this, _of: std::marker::PhantomData },
            move |__args2: NodeType| -> PairU32HashNodeHashIterator {
                rt::scoped!(UniquePtrU32HashNode, h = Self::__construct_node_node_type(this, __args2));
                let r = Self::__node_insert_unique_node_type(this, UniquePtrU32HashNode::get(&raw const h));
                if r.second {
                    UniquePtrU32HashNode::release(&raw mut h);
                }
                r
            },
            __args,
        )
    }

    pub unsafe fn __node_insert_unique_node_type(
        this: *mut Self,
        __nd: *mut __hash_node<u32, u32>,
    ) -> PairU32HashNodeHashIterator {
        (*__nd).__hash = (*(Self::hash_function_mut(this) as *const __hash_impl_2<u32>))
            .call(*__hash_node::<u32, u32>::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base::<*mut __hash_node<u32, u32>>::__hash(
                __nd as *const __hash_node_base<*mut __hash_node<u32, u32>>,
            ),
            __hash_node::<u32, u32>::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::<*mut __hash_node<u32, u32>>::__ptr(
                __nd as *mut __hash_node_base<*mut __hash_node<u32, u32>>,
            );
            inserted = true;
        }
        PairU32HashNodeHashIterator::with_u1(
            __hash_iterator::<*mut __hash_node<u32, u32>>::with_node(existing_node),
            inserted,
        )
    }

    pub unsafe fn __construct_node_node_type(this: *mut Self, __args: NodeType) -> UniquePtrU32HashNode {
        let na = Self::__node_alloc_mut(this);
        let mut h = UniquePtrU32HashNode::with_p_move(
            allocator_traits::<allocator<__hash_node<u32, u32>>>::allocate::<__hash_node<u32, u32>>(na, 1),
            __hash_node_destructor::<allocator<__hash_node<u32, u32>>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_hash_node::<
            NodeType,
            NodeType,
            allocator<__hash_node<u32, u32>>,
            allocator<__hash_node<u32, u32>>,
        >(UniquePtrU32HashNode::deref(&raw const h), /* hash = */ 0, *na, __args);
        (*UniquePtrU32HashNode::get_deleter(&raw mut h)).__value_constructed = true;
        (*UniquePtrU32HashNode::arrow(&raw const h)).__hash = (*(Self::hash_function_mut(this)
            as *const __hash_impl_2<u32>))
            .call(*__hash_node::<u32, u32>::__get_value(UniquePtrU32HashNode::arrow(&raw const h)));
        core::mem::forget(_h);
        h
    }
}

impl HashTableEmplaceUniqueClosureI32HashValueTypeI32Pair {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const i32,
        __args2: *const pair<i32, i32>,
    ) -> pair<__hash_iterator<*mut HashNodeI32I32HashValueType>, bool> {
        let hash = (*HashTableI32I32Allocator::hash_function_mut((*this).this_)).call_x(*__key);
        let mut bc = HashTableI32I32Allocator::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeI32I32HashValueType>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayI32HashValueTypeAllocator::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeI32I32HashValueType>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeI32I32HashValueType>::__hash(nd), bc)
                                == chash)
                    {
                        if __hash_node_base::<*mut HashNodeI32I32HashValueType>::__hash(nd) == hash
                            && (*HashTableI32I32Allocator::key_eq_mut((*this).this_)).call_y(
                                *HashNodeI32I32HashValueType::__get_value(__hash_node_base::<
                                    *mut HashNodeI32I32HashValueType,
                                >::__upcast(
                                    nd
                                )),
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
                rt::scoped!(unique_ptr_2<HashNodeI32I32HashValueType, __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>>, h = HashTableI32I32Allocator::__construct_node_hash((*this).this_, hash, *__args2));
                if (*HashTableI32I32Allocator::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableI32I32Allocator::max_load_factor_mut((*this).this_)
                {
                    HashTableI32I32Allocator::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableI32I32Allocator::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableI32I32Allocator::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableI32I32Allocator::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn =
                    *UniquePtrArrayI32HashValueTypeAllocator::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeI32I32HashValueType>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*(<unique_ptr_2<
                        HashNodeI32I32HashValueType,
                        __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI32I32HashValueType>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeI32I32HashValueType>::__ptr(<unique_ptr_2<
                        HashNodeI32I32HashValueType,
                        __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>,
                    >>::get(
                        &raw const h
                    )
                        as *mut __hash_node_base<*mut HashNodeI32I32HashValueType>);
                    // fix up __bucket_list_
                    *UniquePtrArrayI32HashValueTypeAllocator::index(&raw const (*(*this).this_).__bucket_list, chash) =
                        pn;
                    if !(*(<unique_ptr_2<
                        HashNodeI32I32HashValueType,
                        __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI32I32HashValueType>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayI32HashValueTypeAllocator::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeI32I32HashValueType>::__hash(
                                    (*(<unique_ptr_2<
                                        HashNodeI32I32HashValueType,
                                        __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>,
                                    >>::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut HashNodeI32I32HashValueType>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeI32I32HashValueType>::__ptr(<unique_ptr_2<
                            HashNodeI32I32HashValueType,
                            __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>,
                        >>::get(
                            &raw const h
                        )
                            as *mut __hash_node_base<*mut HashNodeI32I32HashValueType>);
                    }
                } else {
                    (*(<unique_ptr_2<
                        HashNodeI32I32HashValueType,
                        __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI32I32HashValueType>))
                        .__next = (*pn).__next;
                    (*pn).__next = <unique_ptr_2<
                        HashNodeI32I32HashValueType,
                        __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI32I32HashValueType>;
                }
                nd = <unique_ptr_2<
                    HashNodeI32I32HashValueType,
                    __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>,
                >>::release(&raw mut h) as *mut __hash_node_base<*mut HashNodeI32I32HashValueType>;
                // increment size
                let p = HashTableI32I32Allocator::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeI32I32HashValueType>::with_node(nd), inserted)
    }

    #[inline]
    pub unsafe fn call_i32_pair(
        this: *const Self,
        __key: *const i32,
        __args2: *const pair<i32, i32>,
    ) -> pair<__hash_iterator<*mut HashNodeI32I32HashValueType>, bool> {
        let hash = (*HashTableI32I32Allocator::hash_function_mut((*this).this_)).call_x(*__key);
        let mut bc = HashTableI32I32Allocator::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeI32I32HashValueType>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayI32HashValueTypeAllocator::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeI32I32HashValueType>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeI32I32HashValueType>::__hash(nd), bc)
                                == chash)
                    {
                        if __hash_node_base::<*mut HashNodeI32I32HashValueType>::__hash(nd) == hash
                            && (*HashTableI32I32Allocator::key_eq_mut((*this).this_)).call_y(
                                *HashNodeI32I32HashValueType::__get_value(__hash_node_base::<
                                    *mut HashNodeI32I32HashValueType,
                                >::__upcast(
                                    nd
                                )),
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
                rt::scoped!(unique_ptr_2<HashNodeI32I32HashValueType, __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>>, h = HashTableI32I32Allocator::__construct_node_hash_i32((*this).this_, hash, *__args2));
                if (*HashTableI32I32Allocator::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableI32I32Allocator::max_load_factor_mut((*this).this_)
                {
                    HashTableI32I32Allocator::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableI32I32Allocator::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableI32I32Allocator::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableI32I32Allocator::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn =
                    *UniquePtrArrayI32HashValueTypeAllocator::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeI32I32HashValueType>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*(<unique_ptr_2<
                        HashNodeI32I32HashValueType,
                        __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI32I32HashValueType>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeI32I32HashValueType>::__ptr(<unique_ptr_2<
                        HashNodeI32I32HashValueType,
                        __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>,
                    >>::get(
                        &raw const h
                    )
                        as *mut __hash_node_base<*mut HashNodeI32I32HashValueType>);
                    // fix up __bucket_list_
                    *UniquePtrArrayI32HashValueTypeAllocator::index(&raw const (*(*this).this_).__bucket_list, chash) =
                        pn;
                    if !(*(<unique_ptr_2<
                        HashNodeI32I32HashValueType,
                        __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI32I32HashValueType>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayI32HashValueTypeAllocator::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeI32I32HashValueType>::__hash(
                                    (*(<unique_ptr_2<
                                        HashNodeI32I32HashValueType,
                                        __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>,
                                    >>::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut HashNodeI32I32HashValueType>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeI32I32HashValueType>::__ptr(<unique_ptr_2<
                            HashNodeI32I32HashValueType,
                            __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>,
                        >>::get(
                            &raw const h
                        )
                            as *mut __hash_node_base<*mut HashNodeI32I32HashValueType>);
                    }
                } else {
                    (*(<unique_ptr_2<
                        HashNodeI32I32HashValueType,
                        __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI32I32HashValueType>))
                        .__next = (*pn).__next;
                    (*pn).__next = <unique_ptr_2<
                        HashNodeI32I32HashValueType,
                        __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI32I32HashValueType>;
                }
                nd = <unique_ptr_2<
                    HashNodeI32I32HashValueType,
                    __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>,
                >>::release(&raw mut h) as *mut __hash_node_base<*mut HashNodeI32I32HashValueType>;
                // increment size
                let p = HashTableI32I32Allocator::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeI32I32HashValueType>::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureI32HashValueTypeI32 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const i32,
        __args2: *mut pair<i32, i32>,
    ) -> pair<__hash_iterator<*mut HashNodeI32I32HashValueType>, bool> {
        let hash = (*HashTableI32I32Allocator::hash_function_mut((*this).this_)).call_x(*__key);
        let mut bc = HashTableI32I32Allocator::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeI32I32HashValueType>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayI32HashValueTypeAllocator::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeI32I32HashValueType>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeI32I32HashValueType>::__hash(nd), bc)
                                == chash)
                    {
                        if __hash_node_base::<*mut HashNodeI32I32HashValueType>::__hash(nd) == hash
                            && (*HashTableI32I32Allocator::key_eq_mut((*this).this_)).call_y(
                                *HashNodeI32I32HashValueType::__get_value(__hash_node_base::<
                                    *mut HashNodeI32I32HashValueType,
                                >::__upcast(
                                    nd
                                )),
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
                rt::scoped!(unique_ptr_2<HashNodeI32I32HashValueType, __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>>, h = HashTableI32I32Allocator::__construct_node_hash((*this).this_, hash, *__args2));
                if (*HashTableI32I32Allocator::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableI32I32Allocator::max_load_factor_mut((*this).this_)
                {
                    HashTableI32I32Allocator::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableI32I32Allocator::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableI32I32Allocator::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableI32I32Allocator::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn =
                    *UniquePtrArrayI32HashValueTypeAllocator::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeI32I32HashValueType>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*(<unique_ptr_2<
                        HashNodeI32I32HashValueType,
                        __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI32I32HashValueType>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeI32I32HashValueType>::__ptr(<unique_ptr_2<
                        HashNodeI32I32HashValueType,
                        __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>,
                    >>::get(
                        &raw const h
                    )
                        as *mut __hash_node_base<*mut HashNodeI32I32HashValueType>);
                    // fix up __bucket_list_
                    *UniquePtrArrayI32HashValueTypeAllocator::index(&raw const (*(*this).this_).__bucket_list, chash) =
                        pn;
                    if !(*(<unique_ptr_2<
                        HashNodeI32I32HashValueType,
                        __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI32I32HashValueType>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayI32HashValueTypeAllocator::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeI32I32HashValueType>::__hash(
                                    (*(<unique_ptr_2<
                                        HashNodeI32I32HashValueType,
                                        __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>,
                                    >>::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut HashNodeI32I32HashValueType>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeI32I32HashValueType>::__ptr(<unique_ptr_2<
                            HashNodeI32I32HashValueType,
                            __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>,
                        >>::get(
                            &raw const h
                        )
                            as *mut __hash_node_base<*mut HashNodeI32I32HashValueType>);
                    }
                } else {
                    (*(<unique_ptr_2<
                        HashNodeI32I32HashValueType,
                        __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI32I32HashValueType>))
                        .__next = (*pn).__next;
                    (*pn).__next = <unique_ptr_2<
                        HashNodeI32I32HashValueType,
                        __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI32I32HashValueType>;
                }
                nd = <unique_ptr_2<
                    HashNodeI32I32HashValueType,
                    __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>,
                >>::release(&raw mut h) as *mut __hash_node_base<*mut HashNodeI32I32HashValueType>;
                // increment size
                let p = HashTableI32I32Allocator::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeI32I32HashValueType>::with_node(nd), inserted)
    }

    #[inline]
    pub unsafe fn call_i32_pair(
        this: *const Self,
        __key: *const i32,
        __args2: *mut pair<i32, i32>,
    ) -> pair<__hash_iterator<*mut HashNodeI32I32HashValueType>, bool> {
        let hash = (*HashTableI32I32Allocator::hash_function_mut((*this).this_)).call_x(*__key);
        let mut bc = HashTableI32I32Allocator::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeI32I32HashValueType>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayI32HashValueTypeAllocator::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeI32I32HashValueType>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeI32I32HashValueType>::__hash(nd), bc)
                                == chash)
                    {
                        if __hash_node_base::<*mut HashNodeI32I32HashValueType>::__hash(nd) == hash
                            && (*HashTableI32I32Allocator::key_eq_mut((*this).this_)).call_y(
                                *HashNodeI32I32HashValueType::__get_value(__hash_node_base::<
                                    *mut HashNodeI32I32HashValueType,
                                >::__upcast(
                                    nd
                                )),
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
                rt::scoped!(unique_ptr_2<HashNodeI32I32HashValueType, __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>>, h = HashTableI32I32Allocator::__construct_node_hash_pair::<pair<i32, i32>>((*this).this_, hash, *__args2));
                if (*HashTableI32I32Allocator::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableI32I32Allocator::max_load_factor_mut((*this).this_)
                {
                    HashTableI32I32Allocator::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableI32I32Allocator::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableI32I32Allocator::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableI32I32Allocator::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn =
                    *UniquePtrArrayI32HashValueTypeAllocator::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeI32I32HashValueType>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*(<unique_ptr_2<
                        HashNodeI32I32HashValueType,
                        __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI32I32HashValueType>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeI32I32HashValueType>::__ptr(<unique_ptr_2<
                        HashNodeI32I32HashValueType,
                        __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>,
                    >>::get(
                        &raw const h
                    )
                        as *mut __hash_node_base<*mut HashNodeI32I32HashValueType>);
                    // fix up __bucket_list_
                    *UniquePtrArrayI32HashValueTypeAllocator::index(&raw const (*(*this).this_).__bucket_list, chash) =
                        pn;
                    if !(*(<unique_ptr_2<
                        HashNodeI32I32HashValueType,
                        __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI32I32HashValueType>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayI32HashValueTypeAllocator::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeI32I32HashValueType>::__hash(
                                    (*(<unique_ptr_2<
                                        HashNodeI32I32HashValueType,
                                        __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>,
                                    >>::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut HashNodeI32I32HashValueType>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeI32I32HashValueType>::__ptr(<unique_ptr_2<
                            HashNodeI32I32HashValueType,
                            __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>,
                        >>::get(
                            &raw const h
                        )
                            as *mut __hash_node_base<*mut HashNodeI32I32HashValueType>);
                    }
                } else {
                    (*(<unique_ptr_2<
                        HashNodeI32I32HashValueType,
                        __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI32I32HashValueType>))
                        .__next = (*pn).__next;
                    (*pn).__next = <unique_ptr_2<
                        HashNodeI32I32HashValueType,
                        __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI32I32HashValueType>;
                }
                nd = <unique_ptr_2<
                    HashNodeI32I32HashValueType,
                    __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>,
                >>::release(&raw mut h) as *mut __hash_node_base<*mut HashNodeI32I32HashValueType>;
                // increment size
                let p = HashTableI32I32Allocator::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeI32I32HashValueType>::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureStringHashValueTypeStringConst {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *mut pair<string, i32>,
    ) -> pair<__hash_iterator<*mut HashNodeI32String>, bool> {
        let hash = (*HashTableI32String::hash_function_mut((*this).this_)).call_x(__key);
        let mut bc = HashTableI32String::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeI32String>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayStringHashValueType_4::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeI32String>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeI32String>::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::<*mut HashNodeI32String>::__hash(nd) == hash
                            && (*HashTableI32String::key_eq_mut((*this).this_)).call_y(
                                HashNodeI32String::__get_value(__hash_node_base::<*mut HashNodeI32String>::__upcast(
                                    nd,
                                )),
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
                rt::scoped!(unique_ptr_2<HashNodeI32String, __hash_node_destructor<allocator<HashNodeI32String>>>, h = HashTableI32String::__construct_node_hash_string((*this).this_, hash, __args2));
                if (*HashTableI32String::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableI32String::max_load_factor_mut((*this).this_)
                {
                    HashTableI32String::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableI32String::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableI32String::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableI32String::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn =
                    *UniquePtrArrayStringHashValueType_4::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeI32String>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(<unique_ptr_2<HashNodeI32String, __hash_node_destructor<allocator<HashNodeI32String>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeI32String>)).__next = (*pn).__next;
                    (*pn).__next =
                        __hash_node_base::<*mut HashNodeI32String>::__ptr(<unique_ptr_2<
                            HashNodeI32String,
                            __hash_node_destructor<allocator<HashNodeI32String>>,
                        >>::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeI32String>);
                    // fix up __bucket_list_
                    *UniquePtrArrayStringHashValueType_4::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(<unique_ptr_2<HashNodeI32String, __hash_node_destructor<allocator<HashNodeI32String>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeI32String>)).__next.is_null() {
                        *UniquePtrArrayStringHashValueType_4::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(__hash_node_base::<*mut HashNodeI32String>::__hash((*(<unique_ptr_2<HashNodeI32String, __hash_node_destructor<allocator<HashNodeI32String>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeI32String>)).__next), bc)) = __hash_node_base::<*mut HashNodeI32String>::__ptr(<unique_ptr_2<HashNodeI32String, __hash_node_destructor<allocator<HashNodeI32String>>>>::get(&raw const h) as *mut __hash_node_base<*mut HashNodeI32String>);
                    }
                } else {
                    (*(<unique_ptr_2<HashNodeI32String, __hash_node_destructor<allocator<HashNodeI32String>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeI32String>)).__next = (*pn).__next;
                    (*pn).__next =
                        <unique_ptr_2<HashNodeI32String, __hash_node_destructor<allocator<HashNodeI32String>>>>::get(
                            &raw const h,
                        ) as *mut __hash_node_base<*mut HashNodeI32String>;
                }
                nd = <unique_ptr_2<HashNodeI32String, __hash_node_destructor<allocator<HashNodeI32String>>>>::release(
                    &raw mut h,
                ) as *mut __hash_node_base<*mut HashNodeI32String>;
                // increment size
                let p = HashTableI32String::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeI32String>::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureUsizeHashValueTypeString {
    #[inline]
    pub unsafe fn call_usize_pair(
        this: *const Self,
        __key: *const usize,
        __args2: *mut pair<usize, string>,
    ) -> pair<__hash_iterator<*mut HashNodeStringBasicStringUsize>, bool> {
        let hash = (*HashTableStringBasicStringUsize::hash_function_mut((*this).this_)).call_x(*__key);
        let mut bc = HashTableStringBasicStringUsize::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeStringBasicStringUsize>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayUsizeHashValueType_3::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeStringBasicStringUsize>::__hash(nd) == hash
                            || __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeStringBasicStringUsize>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut HashNodeStringBasicStringUsize>::__hash(nd) == hash
                            && (*HashTableStringBasicStringUsize::key_eq_mut((*this).this_)).call_y_usize(
                                HashNodeStringBasicStringUsize::__get_value(__hash_node_base::<
                                    *mut HashNodeStringBasicStringUsize,
                                >::__upcast(
                                    nd
                                )),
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
                rt::scoped!(unique_ptr_2<HashNodeStringBasicStringUsize, __hash_node_destructor<allocator<HashNodeStringBasicStringUsize>>>, h = HashTableStringBasicStringUsize::__construct_node_hash_4::<*mut pair<usize, string>, (), false, (), ()>((*this).this_, hash, __args2));
                if (*HashTableStringBasicStringUsize::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableStringBasicStringUsize::max_load_factor_mut((*this).this_)
                {
                    HashTableStringBasicStringUsize::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableStringBasicStringUsize::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableStringBasicStringUsize::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableStringBasicStringUsize::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn =
                    *UniquePtrArrayUsizeHashValueType_3::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeStringBasicStringUsize>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*(<unique_ptr_2<
                        HashNodeStringBasicStringUsize,
                        __hash_node_destructor<allocator<HashNodeStringBasicStringUsize>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeStringBasicStringUsize>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeStringBasicStringUsize>::__ptr(<unique_ptr_2<
                        HashNodeStringBasicStringUsize,
                        __hash_node_destructor<allocator<HashNodeStringBasicStringUsize>>,
                    >>::get(
                        &raw const h
                    )
                        as *mut __hash_node_base<*mut HashNodeStringBasicStringUsize>);
                    // fix up __bucket_list_
                    *UniquePtrArrayUsizeHashValueType_3::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(<unique_ptr_2<
                        HashNodeStringBasicStringUsize,
                        __hash_node_destructor<allocator<HashNodeStringBasicStringUsize>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeStringBasicStringUsize>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayUsizeHashValueType_3::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeStringBasicStringUsize>::__hash(
                                    (*(<unique_ptr_2<
                                        HashNodeStringBasicStringUsize,
                                        __hash_node_destructor<allocator<HashNodeStringBasicStringUsize>>,
                                    >>::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut HashNodeStringBasicStringUsize>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeStringBasicStringUsize>::__ptr(<unique_ptr_2<
                            HashNodeStringBasicStringUsize,
                            __hash_node_destructor<allocator<HashNodeStringBasicStringUsize>>,
                        >>::get(
                            &raw const h
                        )
                            as *mut __hash_node_base<*mut HashNodeStringBasicStringUsize>);
                    }
                } else {
                    (*(<unique_ptr_2<
                        HashNodeStringBasicStringUsize,
                        __hash_node_destructor<allocator<HashNodeStringBasicStringUsize>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeStringBasicStringUsize>))
                        .__next = (*pn).__next;
                    (*pn).__next = <unique_ptr_2<
                        HashNodeStringBasicStringUsize,
                        __hash_node_destructor<allocator<HashNodeStringBasicStringUsize>>,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeStringBasicStringUsize>;
                }
                nd = <unique_ptr_2<
                    HashNodeStringBasicStringUsize,
                    __hash_node_destructor<allocator<HashNodeStringBasicStringUsize>>,
                >>::release(&raw mut h)
                    as *mut __hash_node_base<*mut HashNodeStringBasicStringUsize>;
                // increment size
                let p = HashTableStringBasicStringUsize::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeStringBasicStringUsize>::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureScriptType {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const ScriptType,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut tuple_1_2<*mut ScriptType>,
        __args2_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut HashNodeI32ScriptType>, bool> {
        let hash = (*HashTableI32ScriptType::hash_function_mut((*this).this_)).call_x(*__key);
        let mut bc = HashTableI32ScriptType::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeI32ScriptType>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayScriptType::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeI32ScriptType>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeI32ScriptType>::__hash(nd), bc)
                                == chash)
                    {
                        if __hash_node_base::<*mut HashNodeI32ScriptType>::__hash(nd) == hash
                            && (*HashTableI32ScriptType::key_eq_mut((*this).this_)).call_y(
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
                rt::scoped!(unique_ptr_2<HashNodeI32ScriptType, __hash_node_destructor<allocator<HashNodeI32ScriptType>>>, h = HashTableI32ScriptType::__construct_node_hash_tuple_tuple::<tuple_1_2<*mut ScriptType>, ()>((*this).this_, hash, *__args2, *__args2_2, *__args2_3));
                if (*HashTableI32ScriptType::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableI32ScriptType::max_load_factor_mut((*this).this_)
                {
                    HashTableI32ScriptType::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableI32ScriptType::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableI32ScriptType::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableI32ScriptType::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayScriptType::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeI32ScriptType>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(<unique_ptr_2<HashNodeI32ScriptType, __hash_node_destructor<allocator<HashNodeI32ScriptType>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeI32ScriptType>)).__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeI32ScriptType>::__ptr(<unique_ptr_2<
                        HashNodeI32ScriptType,
                        __hash_node_destructor<allocator<HashNodeI32ScriptType>>,
                    >>::get(
                        &raw const h
                    )
                        as *mut __hash_node_base<*mut HashNodeI32ScriptType>);
                    // fix up __bucket_list_
                    *UniquePtrArrayScriptType::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(<unique_ptr_2<HashNodeI32ScriptType, __hash_node_destructor<allocator<HashNodeI32ScriptType>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeI32ScriptType>)).__next.is_null() {
                        *UniquePtrArrayScriptType::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(__hash_node_base::<*mut HashNodeI32ScriptType>::__hash((*(<unique_ptr_2<HashNodeI32ScriptType, __hash_node_destructor<allocator<HashNodeI32ScriptType>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeI32ScriptType>)).__next), bc)) = __hash_node_base::<*mut HashNodeI32ScriptType>::__ptr(<unique_ptr_2<HashNodeI32ScriptType, __hash_node_destructor<allocator<HashNodeI32ScriptType>>>>::get(&raw const h) as *mut __hash_node_base<*mut HashNodeI32ScriptType>);
                    }
                } else {
                    (*(<unique_ptr_2<HashNodeI32ScriptType, __hash_node_destructor<allocator<HashNodeI32ScriptType>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeI32ScriptType>)).__next = (*pn).__next;
                    (*pn).__next = <unique_ptr_2<
                        HashNodeI32ScriptType,
                        __hash_node_destructor<allocator<HashNodeI32ScriptType>>,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI32ScriptType>;
                }
                nd = <unique_ptr_2<HashNodeI32ScriptType, __hash_node_destructor<allocator<HashNodeI32ScriptType>>>>::release(&raw mut h) as *mut __hash_node_base<*mut HashNodeI32ScriptType>;
                // increment size
                let p = HashTableI32ScriptType::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeI32ScriptType>::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureInlineCacheState {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const InlineCacheState,
        __args2: *const InlineCacheState,
    ) -> PairInlineCacheStateHashIterator {
        let hash = (*(HashTableInlineCacheState::hash_function_mut((*this).this_)
            as *const __hash_impl_2<InlineCacheState>))
            .call(*__key);
        let mut bc = HashTableInlineCacheState::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node<InlineCacheState, InlineCacheState>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayInlineCacheState::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node<InlineCacheState, InlineCacheState>>::__hash(nd)
                            == hash
                            || __constrain_hash_2(
                                __hash_node_base::<*mut __hash_node<InlineCacheState, InlineCacheState>>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node<InlineCacheState, InlineCacheState>>::__hash(nd) == hash
                            && (*HashTableInlineCacheState::key_eq_mut((*this).this_)).call(
                                *__hash_node::<InlineCacheState, InlineCacheState>::__get_value(__hash_node_base::<
                                    *mut __hash_node<InlineCacheState, InlineCacheState>,
                                >::__upcast(
                                    nd
                                )),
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
                    UniquePtrInlineCacheState,
                    h = HashTableInlineCacheState::__construct_node_hash((*this).this_, hash, *__args2)
                );
                if (*HashTableInlineCacheState::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableInlineCacheState::max_load_factor_mut((*this).this_)
                {
                    HashTableInlineCacheState::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableInlineCacheState::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableInlineCacheState::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableInlineCacheState::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayInlineCacheState::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node<InlineCacheState, InlineCacheState>>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*(UniquePtrInlineCacheState::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<InlineCacheState, InlineCacheState>>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut __hash_node<InlineCacheState, InlineCacheState>>::__ptr(
                        UniquePtrInlineCacheState::get(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node<InlineCacheState, InlineCacheState>>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrArrayInlineCacheState::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(UniquePtrInlineCacheState::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<InlineCacheState, InlineCacheState>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayInlineCacheState::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut __hash_node<InlineCacheState, InlineCacheState>>::__hash(
                                    (*(UniquePtrInlineCacheState::arrow(&raw const h)
                                        as *mut __hash_node_base<
                                            *mut __hash_node<InlineCacheState, InlineCacheState>,
                                        >))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node<InlineCacheState, InlineCacheState>>::__ptr(
                            UniquePtrInlineCacheState::get(&raw const h)
                                as *mut __hash_node_base<*mut __hash_node<InlineCacheState, InlineCacheState>>,
                        );
                    }
                } else {
                    (*(UniquePtrInlineCacheState::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<InlineCacheState, InlineCacheState>>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrInlineCacheState::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<InlineCacheState, InlineCacheState>>;
                }
                nd = UniquePtrInlineCacheState::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<InlineCacheState, InlineCacheState>>;
                // increment size
                let p = HashTableInlineCacheState::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairInlineCacheStateHashIterator::with_u1(
            __hash_iterator::<*mut __hash_node<InlineCacheState, InlineCacheState>>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureOpIndexAllocator {
    #[inline]
    pub unsafe fn call_op_index(
        this: *const Self,
        __key: *const OpIndex,
        __args2: *const OpIndex,
    ) -> PairOpIndexHashNodeHashIterator {
        let hash = (*HashTableOpIndexOpIndexAllocator::hash_function_mut((*this).this_)).call(*__key);
        let mut bc = HashTableOpIndexOpIndexAllocator::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node<OpIndex, OpIndex>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayOpIndexHashNodeAllocator::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node<OpIndex, OpIndex>>::__hash(nd) == hash
                            || __constrain_hash_2(
                                __hash_node_base::<*mut __hash_node<OpIndex, OpIndex>>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node<OpIndex, OpIndex>>::__hash(nd) == hash
                            && (*HashTableOpIndexOpIndexAllocator::key_eq_mut((*this).this_)).call(
                                *__hash_node::<OpIndex, OpIndex>::__get_value(__hash_node_base::<
                                    *mut __hash_node<OpIndex, OpIndex>,
                                >::__upcast(
                                    nd
                                )),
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
                    UniquePtrOpIndexHashNodeAllocator,
                    h = HashTableOpIndexOpIndexAllocator::__construct_node_hash((*this).this_, hash, *__args2)
                );
                if (*HashTableOpIndexOpIndexAllocator::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableOpIndexOpIndexAllocator::max_load_factor_mut((*this).this_)
                {
                    HashTableOpIndexOpIndexAllocator::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableOpIndexOpIndexAllocator::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableOpIndexOpIndexAllocator::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableOpIndexOpIndexAllocator::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn =
                    *UniquePtrArrayOpIndexHashNodeAllocator::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node<OpIndex, OpIndex>>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*(UniquePtrOpIndexHashNodeAllocator::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<OpIndex, OpIndex>>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut __hash_node<OpIndex, OpIndex>>::__ptr(
                        UniquePtrOpIndexHashNodeAllocator::get(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node<OpIndex, OpIndex>>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrArrayOpIndexHashNodeAllocator::index(&raw const (*(*this).this_).__bucket_list, chash) =
                        pn;
                    if !(*(UniquePtrOpIndexHashNodeAllocator::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<OpIndex, OpIndex>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayOpIndexHashNodeAllocator::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut __hash_node<OpIndex, OpIndex>>::__hash(
                                    (*(UniquePtrOpIndexHashNodeAllocator::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut __hash_node<OpIndex, OpIndex>>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node<OpIndex, OpIndex>>::__ptr(
                            UniquePtrOpIndexHashNodeAllocator::get(&raw const h)
                                as *mut __hash_node_base<*mut __hash_node<OpIndex, OpIndex>>,
                        );
                    }
                } else {
                    (*(UniquePtrOpIndexHashNodeAllocator::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<OpIndex, OpIndex>>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrOpIndexHashNodeAllocator::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<OpIndex, OpIndex>>;
                }
                nd = UniquePtrOpIndexHashNodeAllocator::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<OpIndex, OpIndex>>;
                // increment size
                let p = HashTableOpIndexOpIndexAllocator::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairOpIndexHashNodeHashIterator::with_u1(
            __hash_iterator::<*mut __hash_node<OpIndex, OpIndex>>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureNodeType {
    #[inline]
    pub unsafe fn call_node_type(
        this: *const Self,
        __key: *const NodeType,
        __args2: *const NodeType,
    ) -> PairU32HashNodeHashIterator {
        let hash = (*(HashTableU32::hash_function_mut((*this).this_) as *const __hash_impl_2<u32>)).call(*__key);
        let mut bc = HashTableU32::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node<u32, u32>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayU32HashNode::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node<u32, u32>>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut __hash_node<u32, u32>>::__hash(nd), bc)
                                == chash)
                    {
                        if __hash_node_base::<*mut __hash_node<u32, u32>>::__hash(nd) == hash
                            && (*HashTableU32::key_eq_mut((*this).this_)).call(
                                *__hash_node::<u32, u32>::__get_value(
                                    __hash_node_base::<*mut __hash_node<u32, u32>>::__upcast(nd),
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
                    UniquePtrU32HashNode,
                    h = HashTableU32::__construct_node_hash((*this).this_, hash, *__args2)
                );
                if (*HashTableU32::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableU32::max_load_factor_mut((*this).this_)
                {
                    HashTableU32::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableU32::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableU32::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableU32::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayU32HashNode::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node<u32, u32>>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrU32HashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<u32, u32>>))
                        .__next = (*pn).__next;
                    (*pn).__next =
                        __hash_node_base::<*mut __hash_node<u32, u32>>::__ptr(UniquePtrU32HashNode::get(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node<u32, u32>>);
                    // fix up __bucket_list_
                    *UniquePtrArrayU32HashNode::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(UniquePtrU32HashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<u32, u32>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayU32HashNode::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut __hash_node<u32, u32>>::__hash(
                                    (*(UniquePtrU32HashNode::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut __hash_node<u32, u32>>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node<u32, u32>>::__ptr(UniquePtrU32HashNode::get(
                            &raw const h,
                        )
                            as *mut __hash_node_base<*mut __hash_node<u32, u32>>);
                    }
                } else {
                    (*(UniquePtrU32HashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<u32, u32>>))
                        .__next = (*pn).__next;
                    (*pn).__next =
                        UniquePtrU32HashNode::get(&raw const h) as *mut __hash_node_base<*mut __hash_node<u32, u32>>;
                }
                nd = UniquePtrU32HashNode::release(&raw mut h) as *mut __hash_node_base<*mut __hash_node<u32, u32>>;
                // increment size
                let p = HashTableU32::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairU32HashNodeHashIterator::with_u1(__hash_iterator::<*mut __hash_node<u32, u32>>::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureCanonicalTypeIndex {
    #[inline]
    pub unsafe fn call_canonical_type_index(
        this: *const Self,
        __key: *const CanonicalTypeIndex,
        __args2: *const CanonicalTypeIndex,
    ) -> PairCanonicalTypeIndexHashIterator {
        let hash =
            (*HashTableCanonicalTypeIndex::hash_function_mut((*this).this_)).call_3::<CanonicalTypeIndex>(*__key);
        let mut bc = HashTableCanonicalTypeIndex::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node<CanonicalTypeIndex, CanonicalTypeIndex>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayCanonicalTypeIndex::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node<CanonicalTypeIndex, CanonicalTypeIndex>>::__hash(nd)
                            == hash
                            || __constrain_hash_2(
                                __hash_node_base::<*mut __hash_node<CanonicalTypeIndex, CanonicalTypeIndex>>::__hash(
                                    nd,
                                ),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node<CanonicalTypeIndex, CanonicalTypeIndex>>::__hash(nd) == hash && (*HashTableCanonicalTypeIndex::key_eq_mut((*this).this_)).call(*__hash_node::<CanonicalTypeIndex, CanonicalTypeIndex>::__get_value(__hash_node_base::<*mut __hash_node<CanonicalTypeIndex, CanonicalTypeIndex>>::__upcast(nd)), *__key) {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrCanonicalTypeIndex,
                    h = HashTableCanonicalTypeIndex::__construct_node_hash((*this).this_, hash, *__args2)
                );
                if (*HashTableCanonicalTypeIndex::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableCanonicalTypeIndex::max_load_factor_mut((*this).this_)
                {
                    HashTableCanonicalTypeIndex::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableCanonicalTypeIndex::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableCanonicalTypeIndex::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableCanonicalTypeIndex::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayCanonicalTypeIndex::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node<CanonicalTypeIndex, CanonicalTypeIndex>>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*(UniquePtrCanonicalTypeIndex::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<CanonicalTypeIndex, CanonicalTypeIndex>>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut __hash_node<CanonicalTypeIndex, CanonicalTypeIndex>>::__ptr(
                        UniquePtrCanonicalTypeIndex::get(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node<CanonicalTypeIndex, CanonicalTypeIndex>>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrArrayCanonicalTypeIndex::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(UniquePtrCanonicalTypeIndex::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<CanonicalTypeIndex, CanonicalTypeIndex>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayCanonicalTypeIndex::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut __hash_node<CanonicalTypeIndex, CanonicalTypeIndex>>::__hash(
                                    (*(UniquePtrCanonicalTypeIndex::arrow(&raw const h)
                                        as *mut __hash_node_base<
                                            *mut __hash_node<CanonicalTypeIndex, CanonicalTypeIndex>,
                                        >))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node<CanonicalTypeIndex, CanonicalTypeIndex>>::__ptr(
                            UniquePtrCanonicalTypeIndex::get(&raw const h)
                                as *mut __hash_node_base<*mut __hash_node<CanonicalTypeIndex, CanonicalTypeIndex>>,
                        );
                    }
                } else {
                    (*(UniquePtrCanonicalTypeIndex::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<CanonicalTypeIndex, CanonicalTypeIndex>>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrCanonicalTypeIndex::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<CanonicalTypeIndex, CanonicalTypeIndex>>;
                }
                nd = UniquePtrCanonicalTypeIndex::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<CanonicalTypeIndex, CanonicalTypeIndex>>;
                // increment size
                let p = HashTableCanonicalTypeIndex::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairCanonicalTypeIndexHashIterator::with_u1(
            __hash_iterator::<*mut __hash_node<CanonicalTypeIndex, CanonicalTypeIndex>>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableI32ScriptType {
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
        __value: *mut pair<ScriptType, i32>,
    ) -> *mut __hash_node_base<*mut HashNodeI32ScriptType> {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArrayScriptType::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (__hash_node_base::<*mut HashNodeI32ScriptType>::__hash(ndptr) == __hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeI32ScriptType>::__hash(ndptr), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut HashNodeI32ScriptType>::__hash(ndptr) == __hash
                        && (*Self::key_eq_mut(this)).call(
                            *HashNodeI32ScriptType::__get_value(
                                __hash_node_base::<*mut HashNodeI32ScriptType>::__upcast(ndptr),
                            ),
                            *__value,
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
        std::ptr::null_mut::<__hash_node_base<*mut HashNodeI32ScriptType>>()
    }

    pub unsafe fn __node_insert_unique(
        this: *mut Self,
        __nd: *mut HashNodeI32ScriptType,
    ) -> pair<__hash_iterator<*mut HashNodeI32ScriptType>, bool> {
        (*__nd).__hash = (*Self::hash_function_mut(this)).call(*HashNodeI32ScriptType::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base::<*mut HashNodeI32ScriptType>::__hash(
                __nd as *const __hash_node_base<*mut HashNodeI32ScriptType>,
            ),
            HashNodeI32ScriptType::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::<*mut HashNodeI32ScriptType>::__ptr(
                __nd as *mut __hash_node_base<*mut HashNodeI32ScriptType>,
            );
            inserted = true;
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeI32ScriptType>::with_node(existing_node), inserted)
    }

    pub unsafe fn __construct_node(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: tuple_1_2<*mut ScriptType>,
        __args_3: tuple_0,
    ) -> unique_ptr_2<HashNodeI32ScriptType, __hash_node_destructor<allocator<HashNodeI32ScriptType>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<HashNodeI32ScriptType, __hash_node_destructor<allocator<HashNodeI32ScriptType>>>>::with_p_move(allocator_traits::<allocator<HashNodeI32ScriptType>>::allocate::<HashNodeI32ScriptType>(na, 1), __hash_node_destructor::<allocator<HashNodeI32ScriptType>>::new(na, false));
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_ptr_ref::<
            ScriptType,
            i32,
            allocator<HashNodeI32ScriptType>,
            tuple_1_2<*mut ScriptType>,
            tuple_0,
            (),
        >(
            <unique_ptr_2<HashNodeI32ScriptType, __hash_node_destructor<allocator<HashNodeI32ScriptType>>>>::deref(
                &raw const h,
            ),
            /* hash = */ 0,
            *na,
            __args,
            __args_2,
            __args_3,
        );
        (*<unique_ptr_2<HashNodeI32ScriptType, __hash_node_destructor<allocator<HashNodeI32ScriptType>>>>::get_deleter(&raw mut h)).__value_constructed = true;
        (*<unique_ptr_2<HashNodeI32ScriptType, __hash_node_destructor<allocator<HashNodeI32ScriptType>>>>::arrow(
            &raw const h,
        ))
        .__hash = (*Self::hash_function_mut(this)).call(*HashNodeI32ScriptType::__get_value(<unique_ptr_2<
            HashNodeI32ScriptType,
            __hash_node_destructor<allocator<HashNodeI32ScriptType>>,
        >>::arrow(
            &raw const h
        )));
        core::mem::forget(_h);
        h
    }
}

impl HashTableInlineCacheState {
    pub unsafe fn __node_insert_unique_prepare(
        this: *mut Self,
        __hash: usize,
        __value: *mut InlineCacheState,
    ) -> *mut __hash_node_base<*mut __hash_node<InlineCacheState, InlineCacheState>> {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArrayInlineCacheState::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (__hash_node_base::<*mut __hash_node<InlineCacheState, InlineCacheState>>::__hash(ndptr)
                        == __hash
                        || __constrain_hash_2(
                            __hash_node_base::<*mut __hash_node<InlineCacheState, InlineCacheState>>::__hash(ndptr),
                            bc,
                        ) == chash)
                {
                    if __hash_node_base::<*mut __hash_node<InlineCacheState, InlineCacheState>>::__hash(ndptr) == __hash
                        && (*Self::key_eq_mut(this)).call(
                            *__hash_node::<InlineCacheState, InlineCacheState>::__get_value(__hash_node_base::<
                                *mut __hash_node<InlineCacheState, InlineCacheState>,
                            >::__upcast(
                                ndptr
                            )),
                            *__value,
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
        std::ptr::null_mut::<__hash_node_base<*mut __hash_node<InlineCacheState, InlineCacheState>>>()
    }

    pub unsafe fn __node_insert_unique(
        this: *mut Self,
        __nd: *mut __hash_node<InlineCacheState, InlineCacheState>,
    ) -> PairInlineCacheStateHashIterator {
        (*__nd).__hash = (*(Self::hash_function_mut(this) as *const __hash_impl_2<InlineCacheState>))
            .call(*__hash_node::<InlineCacheState, InlineCacheState>::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base::<*mut __hash_node<InlineCacheState, InlineCacheState>>::__hash(
                __nd as *const __hash_node_base<*mut __hash_node<InlineCacheState, InlineCacheState>>,
            ),
            __hash_node::<InlineCacheState, InlineCacheState>::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::<*mut __hash_node<InlineCacheState, InlineCacheState>>::__ptr(
                __nd as *mut __hash_node_base<*mut __hash_node<InlineCacheState, InlineCacheState>>,
            );
            inserted = true;
        }
        PairInlineCacheStateHashIterator::with_u1(
            __hash_iterator::<*mut __hash_node<InlineCacheState, InlineCacheState>>::with_node(existing_node),
            inserted,
        )
    }

    pub unsafe fn find_mut(
        this: *mut Self,
        __k: *const InlineCacheState,
    ) -> __hash_iterator<*mut __hash_node<InlineCacheState, InlineCacheState>> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash = (*(Self::hash_function_mut(this) as *const __hash_impl_2<InlineCacheState>)).call(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayInlineCacheState::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut __hash_node<InlineCacheState, InlineCacheState>>::__hash(nd) == hash
                        || __constrain_hash_2(
                            __hash_node_base::<*mut __hash_node<InlineCacheState, InlineCacheState>>::__hash(nd),
                            bc,
                        ) == chash)
                {
                    if __hash_node_base::<*mut __hash_node<InlineCacheState, InlineCacheState>>::__hash(nd) == hash
                        && (*Self::key_eq_mut(this)).call(
                            *__hash_node::<InlineCacheState, InlineCacheState>::__get_value(__hash_node_base::<
                                *mut __hash_node<InlineCacheState, InlineCacheState>,
                            >::__upcast(
                                nd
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

    pub unsafe fn find(
        this: *const Self,
        __k: *const InlineCacheState,
    ) -> __hash_const_iterator<*mut __hash_node<InlineCacheState, InlineCacheState>> {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size(this) != 0 {
            let hash = (*(Self::hash_function(this) as *const __hash_impl_2<InlineCacheState>)).call(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayInlineCacheState::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == __hash_node_base::<*mut __hash_node<InlineCacheState, InlineCacheState>>::__hash(nd)
                        || __constrain_hash_2(
                            __hash_node_base::<*mut __hash_node<InlineCacheState, InlineCacheState>>::__hash(nd),
                            bc,
                        ) == chash)
                {
                    if __hash_node_base::<*mut __hash_node<InlineCacheState, InlineCacheState>>::__hash(nd) == hash
                        && (*Self::key_eq(this)).call(
                            *__hash_node::<InlineCacheState, InlineCacheState>::__get_value(__hash_node_base::<
                                *mut __hash_node<InlineCacheState, InlineCacheState>,
                            >::__upcast(
                                nd
                            )),
                            *__k,
                        )
                    {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }

    pub unsafe fn __construct_node(this: *mut Self, __args: InlineCacheState) -> UniquePtrInlineCacheState {
        let na = Self::__node_alloc_mut(this);
        let mut h = UniquePtrInlineCacheState::with_p_move(
            allocator_traits::<allocator<__hash_node<InlineCacheState, InlineCacheState>>>::allocate::<
                __hash_node<InlineCacheState, InlineCacheState>,
            >(na, 1),
            __hash_node_destructor::<allocator<__hash_node<InlineCacheState, InlineCacheState>>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_hash_node::<
            InlineCacheState,
            InlineCacheState,
            allocator<__hash_node<InlineCacheState, InlineCacheState>>,
            allocator<__hash_node<InlineCacheState, InlineCacheState>>,
        >(UniquePtrInlineCacheState::deref(&raw const h), /* hash = */ 0, *na, __args);
        (*UniquePtrInlineCacheState::get_deleter(&raw mut h)).__value_constructed = true;
        (*UniquePtrInlineCacheState::arrow(&raw const h)).__hash = (*(Self::hash_function_mut(this)
            as *const __hash_impl_2<InlineCacheState>))
            .call(*__hash_node::<InlineCacheState, InlineCacheState>::__get_value(UniquePtrInlineCacheState::arrow(
                &raw const h,
            )));
        core::mem::forget(_h);
        h
    }
}

impl HashTableOpIndexOpIndexAllocator {
    pub unsafe fn __node_insert_unique_prepare(
        this: *mut Self,
        __hash: usize,
        __value: *mut OpIndex,
    ) -> *mut __hash_node_base<*mut __hash_node<OpIndex, OpIndex>> {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArrayOpIndexHashNodeAllocator::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (__hash_node_base::<*mut __hash_node<OpIndex, OpIndex>>::__hash(ndptr) == __hash
                        || __constrain_hash_2(
                            __hash_node_base::<*mut __hash_node<OpIndex, OpIndex>>::__hash(ndptr),
                            bc,
                        ) == chash)
                {
                    if __hash_node_base::<*mut __hash_node<OpIndex, OpIndex>>::__hash(ndptr) == __hash
                        && (*Self::key_eq_mut(this)).call(
                            *__hash_node::<OpIndex, OpIndex>::__get_value(__hash_node_base::<
                                *mut __hash_node<OpIndex, OpIndex>,
                            >::__upcast(
                                ndptr
                            )),
                            *__value,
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
        std::ptr::null_mut::<__hash_node_base<*mut __hash_node<OpIndex, OpIndex>>>()
    }

    pub unsafe fn __node_insert_unique_op_index(
        this: *mut Self,
        __nd: *mut __hash_node<OpIndex, OpIndex>,
    ) -> PairOpIndexHashNodeHashIterator {
        (*__nd).__hash = (*Self::hash_function_mut(this)).call(*__hash_node::<OpIndex, OpIndex>::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base::<*mut __hash_node<OpIndex, OpIndex>>::__hash(
                __nd as *const __hash_node_base<*mut __hash_node<OpIndex, OpIndex>>,
            ),
            __hash_node::<OpIndex, OpIndex>::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::<*mut __hash_node<OpIndex, OpIndex>>::__ptr(
                __nd as *mut __hash_node_base<*mut __hash_node<OpIndex, OpIndex>>,
            );
            inserted = true;
        }
        PairOpIndexHashNodeHashIterator::with_u1(
            __hash_iterator::<*mut __hash_node<OpIndex, OpIndex>>::with_node(existing_node),
            inserted,
        )
    }

    pub unsafe fn __construct_node_op_index(this: *mut Self, __args: OpIndex) -> UniquePtrOpIndexHashNodeAllocator {
        let na = Self::__node_alloc_mut(this);
        let mut h = UniquePtrOpIndexHashNodeAllocator::with_p_move(
            allocator_traits::<allocator<__hash_node<OpIndex, OpIndex>>>::allocate::<__hash_node<OpIndex, OpIndex>>(
                na, 1,
            ),
            __hash_node_destructor::<allocator<__hash_node<OpIndex, OpIndex>>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_hash_node::<
            OpIndex,
            OpIndex,
            allocator<__hash_node<OpIndex, OpIndex>>,
            allocator<__hash_node<OpIndex, OpIndex>>,
        >(UniquePtrOpIndexHashNodeAllocator::deref(&raw const h), /* hash = */ 0, *na, __args);
        (*UniquePtrOpIndexHashNodeAllocator::get_deleter(&raw mut h)).__value_constructed = true;
        (*UniquePtrOpIndexHashNodeAllocator::arrow(&raw const h)).__hash = (*Self::hash_function_mut(this)).call(
            *__hash_node::<OpIndex, OpIndex>::__get_value(UniquePtrOpIndexHashNodeAllocator::arrow(&raw const h)),
        );
        core::mem::forget(_h);
        h
    }
}

impl HashTableCanonicalTypeIndex {
    pub unsafe fn __node_insert_unique_prepare(
        this: *mut Self,
        __hash: usize,
        __value: *mut CanonicalTypeIndex,
    ) -> *mut __hash_node_base<*mut __hash_node<CanonicalTypeIndex, CanonicalTypeIndex>> {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArrayCanonicalTypeIndex::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (__hash_node_base::<*mut __hash_node<CanonicalTypeIndex, CanonicalTypeIndex>>::__hash(ndptr)
                        == __hash
                        || __constrain_hash_2(
                            __hash_node_base::<*mut __hash_node<CanonicalTypeIndex, CanonicalTypeIndex>>::__hash(ndptr),
                            bc,
                        ) == chash)
                {
                    if __hash_node_base::<*mut __hash_node<CanonicalTypeIndex, CanonicalTypeIndex>>::__hash(ndptr)
                        == __hash
                        && (*Self::key_eq_mut(this)).call(
                            *__hash_node::<CanonicalTypeIndex, CanonicalTypeIndex>::__get_value(__hash_node_base::<
                                *mut __hash_node<CanonicalTypeIndex, CanonicalTypeIndex>,
                            >::__upcast(
                                ndptr
                            )),
                            *__value,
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
        std::ptr::null_mut::<__hash_node_base<*mut __hash_node<CanonicalTypeIndex, CanonicalTypeIndex>>>()
    }

    pub unsafe fn __node_insert_unique_canonical_type_index(
        this: *mut Self,
        __nd: *mut __hash_node<CanonicalTypeIndex, CanonicalTypeIndex>,
    ) -> PairCanonicalTypeIndexHashIterator {
        (*__nd).__hash = (*Self::hash_function_mut(this))
            .call_3::<CanonicalTypeIndex>(*__hash_node::<CanonicalTypeIndex, CanonicalTypeIndex>::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base::<*mut __hash_node<CanonicalTypeIndex, CanonicalTypeIndex>>::__hash(
                __nd as *const __hash_node_base<*mut __hash_node<CanonicalTypeIndex, CanonicalTypeIndex>>,
            ),
            __hash_node::<CanonicalTypeIndex, CanonicalTypeIndex>::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::<*mut __hash_node<CanonicalTypeIndex, CanonicalTypeIndex>>::__ptr(
                __nd as *mut __hash_node_base<*mut __hash_node<CanonicalTypeIndex, CanonicalTypeIndex>>,
            );
            inserted = true;
        }
        PairCanonicalTypeIndexHashIterator::with_u1(
            __hash_iterator::<*mut __hash_node<CanonicalTypeIndex, CanonicalTypeIndex>>::with_node(existing_node),
            inserted,
        )
    }

    pub unsafe fn __construct_node_canonical_type_index(
        this: *mut Self,
        __args: CanonicalTypeIndex,
    ) -> UniquePtrCanonicalTypeIndex {
        let na = Self::__node_alloc_mut(this);
        let mut h = UniquePtrCanonicalTypeIndex::with_p_move(
            allocator_traits::<allocator<__hash_node<CanonicalTypeIndex, CanonicalTypeIndex>>>::allocate::<
                __hash_node<CanonicalTypeIndex, CanonicalTypeIndex>,
            >(na, 1),
            __hash_node_destructor::<allocator<__hash_node<CanonicalTypeIndex, CanonicalTypeIndex>>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_hash_node::<
            CanonicalTypeIndex,
            CanonicalTypeIndex,
            allocator<__hash_node<CanonicalTypeIndex, CanonicalTypeIndex>>,
            allocator<__hash_node<CanonicalTypeIndex, CanonicalTypeIndex>>,
        >(UniquePtrCanonicalTypeIndex::deref(&raw const h), /* hash = */ 0, *na, __args);
        (*UniquePtrCanonicalTypeIndex::get_deleter(&raw mut h)).__value_constructed = true;
        (*UniquePtrCanonicalTypeIndex::arrow(&raw const h)).__hash = (*Self::hash_function_mut(this))
            .call_3::<CanonicalTypeIndex>(*__hash_node::<CanonicalTypeIndex, CanonicalTypeIndex>::__get_value(
                UniquePtrCanonicalTypeIndex::arrow(&raw const h),
            ));
        core::mem::forget(_h);
        h
    }
}

impl __hash_table<string, HashBasicString, equal_to<string>> {
    pub unsafe fn find_mut(this: *mut Self, __k: *const string) -> __hash_iterator<*mut __hash_node<string, string>> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash = (*(Self::hash_function_mut(this) as *const __string_hash)).call(__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayStringHashNode::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut __hash_node<string, string>>::__hash(nd) == hash
                        || __constrain_hash_2(__hash_node_base::<*mut __hash_node<string, string>>::__hash(nd), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut __hash_node<string, string>>::__hash(nd) == hash
                        && (*Self::key_eq_mut(this)).call(
                            __hash_node::<string, string>::__get_value(__hash_node_base::<
                                *mut __hash_node<string, string>,
                            >::__upcast(nd)),
                            __k,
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
}

impl HashTableI32String {
    pub unsafe fn __construct_node_hash_string(
        this: *mut Self,
        __hash: usize,
        __args: *mut pair<string, i32>,
    ) -> unique_ptr_2<HashNodeI32String, __hash_node_destructor<allocator<HashNodeI32String>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h =
            <unique_ptr_2<HashNodeI32String, __hash_node_destructor<allocator<HashNodeI32String>>>>::with_p_move(
                allocator_traits::<allocator<HashNodeI32String>>::allocate::<HashNodeI32String>(na, 1),
                __hash_node_destructor::<allocator<HashNodeI32String>>::new(na, false),
            );
        let _h = rt::guard(&raw mut h);
        __construct_at_string_hash_node_usize(
            <unique_ptr_2<HashNodeI32String, __hash_node_destructor<allocator<HashNodeI32String>>>>::deref(
                &raw const h,
            ),
            /* hash = */ __hash,
            *na,
            __args,
        );
        (*<unique_ptr_2<HashNodeI32String, __hash_node_destructor<allocator<HashNodeI32String>>>>::get_deleter(
            &raw mut h,
        ))
        .__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}
