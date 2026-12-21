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
use crate::lib::algorithm::fill_n_hash_node_ptr___hash_node_base_ptr_ptr;
use crate::lib::functional::equal_to;
use crate::lib::hash_table::{
    HashNodeBoolString, HashNodeCachedKey, HashNodeI32I32HashValueType, HashNodeI32String, HashTableBoolString,
    HashTableCachedKey, HashTableCanonicalTypeIndex, HashTableEmplaceUniqueClosureCanonicalTypeIndex,
    HashTableEmplaceUniqueClosureI32HashValueTypeI32Pair, HashTableEmplaceUniqueClosureOpIndexAllocator,
    HashTableEmplaceUniqueClosureStringHashValueTypeI8, HashTableEmplaceUniqueClosureStringHashValueTypeStringConst,
    HashTableEmplaceUniqueClosureStringTupleCachedKey, HashTableI32I32Allocator, HashTableI32String,
    HashTableInlineCacheState, HashTableOpIndexOpIndexAllocator, __constrain_hash_2, __hash_iterator, __hash_node,
    __hash_node_base, __hash_node_destructor, __hash_table, __is_hash_power2_2,
};
use crate::lib::math::ceil_2;
use crate::lib::memory::{
    UniquePtrCanonicalTypeIndex, UniquePtrOpIndexHashNodeAllocator, __construct_at_hash_node_2, allocator,
    allocator_traits, unique_ptr_2,
};
use crate::lib::string::{HashBasicString, string};
use crate::lib::tuple::{tuple_0, tuple_1};
use crate::lib::utility::{
    PairCanonicalTypeIndexHashIterator, PairOpIndexHashNodeHashIterator, __try_key_extraction_emplace_unique_closure_3,
    __try_key_extraction_tuple_tuple, pair, piecewise_construct_t,
};
use crate::src::common::globals::InlineCacheState;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::wasm::value_type::CanonicalTypeIndex;
use crate::test_::unittests::copies::lib::memory::{
    __construct_at_i32_hash_node_i32, __construct_at_i32_hash_node_usize, __construct_at_string_hash_value_type_usize,
    __construct_at_string_tuple_i32, __construct_at_string_tuple_usize,
};
use crate::test_::unittests::copies::lib::utility::{__try_key_extraction_i32, __try_key_extraction_string};
use crate::test_::unittests::objects::swiss_name_dictionary_infra::CachedKey;
use rt::{Place as _, Ptr, Text as _};

impl HashNodeI32I32HashValueType {
    #[inline]
    pub unsafe fn construct_i32(&self, __hash: usize, __na: allocator<Self>, __args: pair<i32, i32>) {
        *self.p().cast::<__hash_node_base<Ptr<Self>>>().m() = __hash_node_base::with_next(Ptr::null());
        self.m().__hash = __hash;
        allocator_traits::construct_with_arg_pair(__na, self.__get_value(), __args);
    }
}

impl HashNodeBoolString {
    #[inline]
    pub unsafe fn construct_string_hash_value_type(
        &self,
        __hash: usize,
        __na: allocator<Self>,
        __args: Ptr<pair<Ptr<i8>, bool>>,
    ) {
        *self.p().cast::<__hash_node_base<Ptr<Self>>>().m() = __hash_node_base::with_next(Ptr::null());
        self.m().__hash = __hash;
        allocator_traits::construct_pair_allocator_string(__na, self.__get_value(), __args);
    }
}

impl HashNodeI32String {
    #[inline]
    pub unsafe fn construct_string_hash_value_type(
        &self,
        __hash: usize,
        __na: allocator<Self>,
        __args: Ptr<pair<string, i32>>,
    ) {
        *self.p().cast::<__hash_node_base<Ptr<Self>>>().m() = __hash_node_base::with_next(Ptr::null());
        self.m().__hash = __hash;
        allocator_traits::construct_string_move_allocator_ref(__na, self.__get_value(), __args);
    }
}

impl HashNodeCachedKey {
    #[inline]
    pub unsafe fn construct_string_tuple_string(
        &self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<Ptr<string>>,
        __args_3: tuple_0,
    ) {
        *self.p().cast::<__hash_node_base<Ptr<Self>>>().m() = __hash_node_base::with_next(Ptr::null());
        self.m().__hash = __hash;
        allocator_traits::construct_allocator_string_2(__na, self.__get_value(), __args, __args_2, __args_3);
    }
}

impl HashTableI32I32Allocator {
    #[inline]
    pub unsafe fn __emplace_unique_i32_hash_value_type(
        &self,
        __args: Ptr<pair<i32, i32>>,
    ) -> pair<__hash_iterator<Ptr<HashNodeI32I32HashValueType>>, bool> {
        __try_key_extraction_i32(
            HashTableEmplaceUniqueClosureI32HashValueTypeI32Pair { this_: self.p(), _of: PhantomData },
            move |__args2: pair<i32, i32>| -> pair<__hash_iterator<Ptr<HashNodeI32I32HashValueType>>, bool> {
                rt::scoped!(unique_ptr_2<HashNodeI32I32HashValueType, __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>>, h = self.__construct_node_i32_hash_value_type(__args2));
                let r = self.__node_insert_unique_hash_value_type(h.get());
                if r.second {
                    h.release();
                }
                r
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __assign_value(&self, __lhs: Ptr<pair<i32, i32>>, __rhs: Ptr<pair<i32, i32>>) {
        // This is technically UB, since the object was constructed as `const`.
        // Clang doesn't optimize on this currently though.
        __lhs.m().first = __rhs.first;
        __lhs.m().second = __rhs.second;
    }

    pub unsafe fn assign(&self, __other: Ptr<Self>) -> Ptr<Self> {
        if self.p() == __other {
            return self.p();
        }
        self.hash_function_mut().assign(__other.hash_function());
        self.key_eq_mut().assign(__other.key_eq());
        *self.max_load_factor_mut().m() = __other.max_load_factor();
        if __other.size() == 0 {
            self.clear();
            return self.p();
        }
        let bucket_count = __other.bucket_count();
        if bucket_count != self.bucket_count() {
            let bucket_list_del = self.__bucket_list.get_deleter_mut();
            self.__bucket_list.reset_with_ptr(allocator_traits::<
                allocator<Ptr<__hash_node_base<Ptr<HashNodeI32I32HashValueType>>>>,
            >::allocate(bucket_list_del.__alloc_mut(), bucket_count));
            *bucket_list_del.size_mut().m() = bucket_count;
        }
        fill_n_hash_node_ptr___hash_node_base_ptr_ptr(
            self.__bucket_list.get_2(),
            bucket_count,
            Ptr::to(&mut Ptr::null()),
        );
        if self.__first_node.__next.is_null() {
            self.__copy_construct(__other.__first_node.__next);
            self.m().__size = __other.size();
            return self.p();
        }
        let mut other_iter = __other.__first_node.__next;
        let mut own_iter = self.__first_node.__ptr();
        let next = own_iter.__next.__upcast();
        self.__assign_value(next.__get_value(), other_iter.__upcast().__get_value());
        next.m().__hash = other_iter.__hash();
        let mut current_chash = __constrain_hash_2(own_iter.__next.__hash(), bucket_count);
        *self.__bucket_list.index(current_chash).m() = own_iter;
        other_iter = other_iter.__next;
        own_iter = own_iter.__next;
        // Go through the nodes of the incoming hash table and copy then into the destination hash table, reusing as many
        // existing nodes as posssible in the destination.
        while !other_iter.is_null() && !own_iter.__next.is_null() {
            let next_2 = own_iter.__next.__upcast();
            self.__assign_value(next_2.__get_value(), other_iter.__upcast().__get_value());
            next_2.m().__hash = other_iter.__hash();
            let new_chash = __constrain_hash_2(next_2.__hash, bucket_count);
            if new_chash != current_chash {
                *self.__bucket_list.index(new_chash).m() = own_iter;
                current_chash = new_chash;
            }
            other_iter = other_iter.__next;
            own_iter = own_iter.__next;
        }
        // At this point we either have consumed the whole incoming hash table, or we don't have any more nodes to reuse in
        // the destination. Either continue with constructing new nodes, or deallocate the left over nodes.
        if !own_iter.__next.is_null() {
            self.__deallocate_node_list(own_iter.__next);
            own_iter.m().__next = Ptr::null();
        } else {
            self.__copy_construct_with_own_iter(other_iter, own_iter, current_chash);
        }
        self.m().__size = __other.size();
        self.p()
    }

    pub unsafe fn __construct_node_i32_hash_value_type(
        &self,
        __args: pair<i32, i32>,
    ) -> unique_ptr_2<HashNodeI32I32HashValueType, __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>> {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<
            HashNodeI32I32HashValueType,
            __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>,
        >>::with_ptr_move(
            allocator_traits::<allocator<HashNodeI32I32HashValueType>>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_hash_node_i32(h.deref(), /* hash = */ 0, *na, __args);
        h.get_deleter().m().__value_constructed = true;
        h.m().__hash = self.hash_function_mut().call(*h.__get_value());
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_hash_i32_pair(
        &self,
        __hash: usize,
        __args: pair<i32, i32>,
    ) -> unique_ptr_2<HashNodeI32I32HashValueType, __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>> {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<
            HashNodeI32I32HashValueType,
            __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>,
        >>::with_ptr_move(
            allocator_traits::<allocator<HashNodeI32I32HashValueType>>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        __construct_at_i32_hash_node_usize(h.deref(), /* hash = */ __hash, *na, __args);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl HashTableBoolString {
    #[inline]
    pub unsafe fn __emplace_unique_string_hash_value_type(
        &self,
        __args: Ptr<pair<Ptr<i8>, bool>>,
    ) -> pair<__hash_iterator<Ptr<HashNodeBoolString>>, bool> {
        __try_key_extraction_emplace_unique_closure_3::<string, _, _, _, _, _, _>(
            HashTableEmplaceUniqueClosureStringHashValueTypeI8 { this_: self.p(), _of: PhantomData },
            move |__args2: Ptr<pair<Ptr<i8>, bool>>| -> pair<__hash_iterator<Ptr<HashNodeBoolString>>, bool> {
                rt::scoped!(unique_ptr_2<HashNodeBoolString, __hash_node_destructor<allocator<HashNodeBoolString>>>, h = self.__construct_node_pair(__args2));
                let r = self.__node_insert_unique(h.get());
                if r.second {
                    h.release();
                }
                r
            },
            __args,
        )
    }
}

impl HashTableI32String {
    #[inline]
    pub unsafe fn __emplace_unique_string_hash_value_type(
        &self,
        __args: Ptr<pair<string, i32>>,
    ) -> pair<__hash_iterator<Ptr<HashNodeI32String>>, bool> {
        __try_key_extraction_string(
            HashTableEmplaceUniqueClosureStringHashValueTypeStringConst { this_: self.p(), _of: PhantomData },
            move |__args2: Ptr<pair<string, i32>>| -> pair<__hash_iterator<Ptr<HashNodeI32String>>, bool> {
                rt::scoped!(unique_ptr_2<HashNodeI32String, __hash_node_destructor<allocator<HashNodeI32String>>>, h = self.__construct_node_pair(__args2));
                let r = self.__node_insert_unique(h.get());
                if r.second {
                    h.release();
                }
                r
            },
            __args,
        )
    }

    pub unsafe fn __construct_node_hash_string_pair(
        &self,
        __hash: usize,
        __args: Ptr<pair<string, i32>>,
    ) -> unique_ptr_2<HashNodeI32String, __hash_node_destructor<allocator<HashNodeI32String>>> {
        let na = self.__node_alloc_mut();
        let mut h =
            <unique_ptr_2<HashNodeI32String, __hash_node_destructor<allocator<HashNodeI32String>>>>::with_ptr_move(
                allocator_traits::<allocator<HashNodeI32String>>::allocate(na, 1),
                __hash_node_destructor::new(na, false),
            );
        let _h = rt::guard(h.p());
        __construct_at_string_hash_value_type_usize(h.deref(), /* hash = */ __hash, *na, __args);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl HashTableCachedKey {
    #[inline]
    pub unsafe fn __emplace_unique_string_tuple(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<string>>>,
        __args_3: Ptr<tuple_0>,
    ) -> pair<__hash_iterator<Ptr<HashNodeCachedKey>>, bool> {
        __try_key_extraction_tuple_tuple::<string, CachedKey, HashBasicString>(
            HashTableEmplaceUniqueClosureStringTupleCachedKey { this_: self.p(), _of: PhantomData },
            move |__args2: Ptr<piecewise_construct_t>,
                  __args2_2: Ptr<tuple_1<Ptr<string>>>,
                  __args2_3: Ptr<tuple_0>|
                  -> pair<__hash_iterator<Ptr<HashNodeCachedKey>>, bool> {
                rt::scoped!(unique_ptr_2<HashNodeCachedKey, __hash_node_destructor<allocator<HashNodeCachedKey>>>, h = self.__construct_node_string_tuple(__args2, __args2_2, __args2_3));
                let r = self.__node_insert_unique(h.get());
                if r.second {
                    h.release();
                }
                r
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn __construct_node_string_tuple(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<string>>>,
        __args_3: Ptr<tuple_0>,
    ) -> unique_ptr_2<HashNodeCachedKey, __hash_node_destructor<allocator<HashNodeCachedKey>>> {
        let na = self.__node_alloc_mut();
        let mut h =
            <unique_ptr_2<HashNodeCachedKey, __hash_node_destructor<allocator<HashNodeCachedKey>>>>::with_ptr_move(
                allocator_traits::<allocator<HashNodeCachedKey>>::allocate(na, 1),
                __hash_node_destructor::new(na, false),
            );
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_string_tuple_i32(h.deref(), /* hash = */ 0, *na, *__args, *__args_2, *__args_3);
        h.get_deleter().m().__value_constructed = true;
        h.m().__hash = self.hash_function_mut().call(h.__get_value());
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_hash_string_unordered_map_hasher(
        &self,
        __hash: usize,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<string>>>,
        __args_3: Ptr<tuple_0>,
    ) -> unique_ptr_2<HashNodeCachedKey, __hash_node_destructor<allocator<HashNodeCachedKey>>> {
        let na = self.__node_alloc_mut();
        let mut h =
            <unique_ptr_2<HashNodeCachedKey, __hash_node_destructor<allocator<HashNodeCachedKey>>>>::with_ptr_move(
                allocator_traits::<allocator<HashNodeCachedKey>>::allocate(na, 1),
                __hash_node_destructor::new(na, false),
            );
        let _h = rt::guard(h.p());
        __construct_at_string_tuple_usize(h.deref(), /* hash = */ __hash, *na, *__args, *__args_2, *__args_3);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl HashTableEmplaceUniqueClosureI32HashValueTypeI32Pair {
    #[inline]
    pub unsafe fn call_i32(
        &self,
        __key: Ptr<i32>,
        __args2: Ptr<pair<i32, i32>>,
    ) -> pair<__hash_iterator<Ptr<HashNodeI32I32HashValueType>>, bool> {
        let hash = self.this_.hash_function_mut().call_value(*__key);
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<__hash_node_base<Ptr<HashNodeI32I32HashValueType>>>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash
                            && self.this_.key_eq_mut().call_value(*nd.__upcast().__get_value(), *__key)
                        {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            rt::scoped!(unique_ptr_2<HashNodeI32I32HashValueType, __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>>, h = self.this_.__construct_node_hash_i32_pair(hash, *__args2));
            if (*self.this_.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.this_.max_load_factor_mut() {
                self.this_.__rehash_unique(2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(
                    rt::f32_to_usize(ceil_2(
                        (*self.this_.size_mut()).wrapping_add(1) as f32 / *self.this_.max_load_factor_mut(),
                    )),
                ));
                bc = self.this_.bucket_count();
                chash = __constrain_hash_2(hash, bc);
            }
            // insert_after __bucket_list_[__chash], or __first_node if bucket is null
            let mut pn = *self.this_.__bucket_list.index(chash);
            if pn.is_null() {
                pn = self.this_.__first_node.__ptr();
                h.m().__next = pn.__next;
                pn.m().__next = __hash_node_base::<Ptr<HashNodeI32I32HashValueType>>::__ptr(&*h.get());
                // fix up __bucket_list_
                *self.this_.__bucket_list.index(chash).m() = pn;
                if !h.__next.is_null() {
                    *self.this_.__bucket_list.index(__constrain_hash_2(h.__next.__hash(), bc)).m() =
                        __hash_node_base::<Ptr<HashNodeI32I32HashValueType>>::__ptr(&*h.get());
                }
            } else {
                h.m().__next = pn.__next;
                pn.m().__next = h.get().cast();
            }
            nd = h.release().cast();
            // increment size
            let p = self.this_.size_mut();
            *p.m() = (*p).wrapping_add(1);
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureStringHashValueTypeStringConst {
    #[inline]
    pub unsafe fn call_string_hash_value_type(
        &self,
        __key: Ptr<string>,
        __args2: Ptr<pair<string, i32>>,
    ) -> pair<__hash_iterator<Ptr<HashNodeI32String>>, bool> {
        let hash = self.this_.hash_function_mut().call_value(__key);
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<__hash_node_base<Ptr<HashNodeI32String>>>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash
                            && self.this_.key_eq_mut().call_value_2(nd.__upcast().__get_value(), __key)
                        {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            rt::scoped!(unique_ptr_2<HashNodeI32String, __hash_node_destructor<allocator<HashNodeI32String>>>, h = self.this_.__construct_node_hash_string_pair(hash, __args2));
            if (*self.this_.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.this_.max_load_factor_mut() {
                self.this_.__rehash_unique(2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(
                    rt::f32_to_usize(ceil_2(
                        (*self.this_.size_mut()).wrapping_add(1) as f32 / *self.this_.max_load_factor_mut(),
                    )),
                ));
                bc = self.this_.bucket_count();
                chash = __constrain_hash_2(hash, bc);
            }
            // insert_after __bucket_list_[__chash], or __first_node if bucket is null
            let mut pn = *self.this_.__bucket_list.index(chash);
            if pn.is_null() {
                pn = self.this_.__first_node.__ptr();
                h.m().__next = pn.__next;
                pn.m().__next = __hash_node_base::<Ptr<HashNodeI32String>>::__ptr(&*h.get());
                // fix up __bucket_list_
                *self.this_.__bucket_list.index(chash).m() = pn;
                if !h.__next.is_null() {
                    *self.this_.__bucket_list.index(__constrain_hash_2(h.__next.__hash(), bc)).m() =
                        __hash_node_base::<Ptr<HashNodeI32String>>::__ptr(&*h.get());
                }
            } else {
                h.m().__next = pn.__next;
                pn.m().__next = h.get().cast();
            }
            nd = h.release().cast();
            // increment size
            let p = self.this_.size_mut();
            *p.m() = (*p).wrapping_add(1);
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureOpIndexAllocator {
    #[inline]
    pub unsafe fn call_op_index(&self, __key: Ptr<OpIndex>, __args2: Ptr<OpIndex>) -> PairOpIndexHashNodeHashIterator {
        let hash = self.this_.hash_function_mut().call(*__key);
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<__hash_node_base<Ptr<__hash_node<OpIndex, OpIndex>>>>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash
                            && self.this_.key_eq_mut().call_op_index(*nd.__upcast().__get_value(), *__key)
                        {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            rt::scoped!(
                UniquePtrOpIndexHashNodeAllocator,
                h = self.this_.__construct_node_hash::<Ptr<OpIndex>, _, false>(hash, *__args2)
            );
            if (*self.this_.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.this_.max_load_factor_mut() {
                self.this_.__rehash_unique(2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(
                    rt::f32_to_usize(ceil_2(
                        (*self.this_.size_mut()).wrapping_add(1) as f32 / *self.this_.max_load_factor_mut(),
                    )),
                ));
                bc = self.this_.bucket_count();
                chash = __constrain_hash_2(hash, bc);
            }
            // insert_after __bucket_list_[__chash], or __first_node if bucket is null
            let mut pn = *self.this_.__bucket_list.index(chash);
            if pn.is_null() {
                pn = self.this_.__first_node.__ptr();
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().__ptr();
                // fix up __bucket_list_
                *self.this_.__bucket_list.index(chash).m() = pn;
                if !h.arrow().__next.is_null() {
                    *self.this_.__bucket_list.index(__constrain_hash_2(h.arrow().__next.__hash(), bc)).m() =
                        h.get().__ptr();
                }
            } else {
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().cast();
            }
            nd = h.release().cast();
            // increment size
            let p = self.this_.size_mut();
            *p.m() = (*p).wrapping_add(1);
            inserted = true;
        }
        PairOpIndexHashNodeHashIterator::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureCanonicalTypeIndex {
    #[inline]
    pub unsafe fn call_canonical_type_index(
        &self,
        __key: Ptr<CanonicalTypeIndex>,
        __args2: Ptr<CanonicalTypeIndex>,
    ) -> PairCanonicalTypeIndexHashIterator {
        let hash = self.this_.hash_function_mut().call_2(*__key);
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<__hash_node_base<Ptr<__hash_node<CanonicalTypeIndex, CanonicalTypeIndex>>>>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash
                            && self.this_.key_eq_mut().call_canonical_type_index(*nd.__upcast().__get_value(), *__key)
                        {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            rt::scoped!(
                UniquePtrCanonicalTypeIndex,
                h = self.this_.__construct_node_hash::<Ptr<CanonicalTypeIndex>, _, false>(hash, *__args2)
            );
            if (*self.this_.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.this_.max_load_factor_mut() {
                self.this_.__rehash_unique(2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(
                    rt::f32_to_usize(ceil_2(
                        (*self.this_.size_mut()).wrapping_add(1) as f32 / *self.this_.max_load_factor_mut(),
                    )),
                ));
                bc = self.this_.bucket_count();
                chash = __constrain_hash_2(hash, bc);
            }
            // insert_after __bucket_list_[__chash], or __first_node if bucket is null
            let mut pn = *self.this_.__bucket_list.index(chash);
            if pn.is_null() {
                pn = self.this_.__first_node.__ptr();
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().__ptr();
                // fix up __bucket_list_
                *self.this_.__bucket_list.index(chash).m() = pn;
                if !h.arrow().__next.is_null() {
                    *self.this_.__bucket_list.index(__constrain_hash_2(h.arrow().__next.__hash(), bc)).m() =
                        h.get().__ptr();
                }
            } else {
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().cast();
            }
            nd = h.release().cast();
            // increment size
            let p = self.this_.size_mut();
            *p.m() = (*p).wrapping_add(1);
            inserted = true;
        }
        PairCanonicalTypeIndexHashIterator::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

impl HashTableOpIndexOpIndexAllocator {
    pub unsafe fn __node_insert_unique_op_index(
        &self,
        __nd: Ptr<__hash_node<OpIndex, OpIndex>>,
    ) -> PairOpIndexHashNodeHashIterator {
        __nd.m().__hash = self.hash_function_mut().call(*__nd.__get_value());
        let mut existing_node = self.__node_insert_unique_prepare(__nd.__hash(), __nd.__get_value());
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            self.__node_insert_unique_perform(__nd);
            existing_node = __nd.__ptr();
            inserted = true;
        }
        PairOpIndexHashNodeHashIterator::with_u1(__hash_iterator::with_node(existing_node), inserted)
    }

    pub unsafe fn __construct_node_op_index(&self, __args: OpIndex) -> UniquePtrOpIndexHashNodeAllocator {
        let na = self.__node_alloc_mut();
        let mut h = UniquePtrOpIndexHashNodeAllocator::with_ptr_move(
            allocator_traits::<allocator<__hash_node<OpIndex, OpIndex>>>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_hash_node_2::<Ptr<OpIndex>, _, _, _, _, allocator<__hash_node<OpIndex, OpIndex>>, false>(
            h.deref(),
            /* hash = */ 0,
            *na,
            __args,
        );
        h.get_deleter().m().__value_constructed = true;
        h.arrow().m().__hash = self.hash_function_mut().call(*h.arrow().__get_value());
        core::mem::forget(_h);
        h
    }
}

impl HashTableCanonicalTypeIndex {
    pub unsafe fn __node_insert_unique_canonical_type_index(
        &self,
        __nd: Ptr<__hash_node<CanonicalTypeIndex, CanonicalTypeIndex>>,
    ) -> PairCanonicalTypeIndexHashIterator {
        __nd.m().__hash = self.hash_function_mut().call_2(*__nd.__get_value());
        let mut existing_node = self.__node_insert_unique_prepare(__nd.__hash(), __nd.__get_value());
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            self.__node_insert_unique_perform(__nd);
            existing_node = __nd.__ptr();
            inserted = true;
        }
        PairCanonicalTypeIndexHashIterator::with_u1(__hash_iterator::with_node(existing_node), inserted)
    }

    pub unsafe fn __construct_node_canonical_type_index(
        &self,
        __args: CanonicalTypeIndex,
    ) -> UniquePtrCanonicalTypeIndex {
        let na = self.__node_alloc_mut();
        let mut h = UniquePtrCanonicalTypeIndex::with_ptr_move(
            allocator_traits::<allocator<__hash_node<CanonicalTypeIndex, CanonicalTypeIndex>>>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_hash_node_2::<
            Ptr<CanonicalTypeIndex>,
            _,
            _,
            _,
            _,
            allocator<__hash_node<CanonicalTypeIndex, CanonicalTypeIndex>>,
            false,
        >(h.deref(), /* hash = */ 0, *na, __args);
        h.get_deleter().m().__value_constructed = true;
        h.arrow().m().__hash = self.hash_function_mut().call_2(*h.arrow().__get_value());
        core::mem::forget(_h);
        h
    }
}

impl __hash_table<string, HashBasicString, equal_to<string>> {
    pub unsafe fn find_mut(&self, __k: Ptr<string>) -> __hash_iterator<Ptr<__hash_node<string, string>>> {
        let bc = self.bucket_count();
        if bc != 0 && *self.size_mut() != 0 {
            let hash = self.hash_function_mut().call(__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *self.__bucket_list.index(chash);
            if !nd.is_null() {
                nd = nd.__next;
                while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                    if nd.__hash() == hash && self.key_eq_mut().call_string(nd.__upcast().__get_value(), __k) {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = nd.__next;
                }
            }
        }
        self.end_mut()
    }
}

impl HashTableInlineCacheState {
    pub unsafe fn find_mut_inline_cache_state(
        &self,
        __k: Ptr<InlineCacheState>,
    ) -> __hash_iterator<Ptr<__hash_node<InlineCacheState, InlineCacheState>>> {
        let bc = self.bucket_count();
        if bc != 0 && *self.size_mut() != 0 {
            let hash = self.hash_function_mut().call_inline_cache_state(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *self.__bucket_list.index(chash);
            if !nd.is_null() {
                nd = nd.__next;
                while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                    if nd.__hash() == hash
                        && self.key_eq_mut().call_inline_cache_state(*nd.__upcast().__get_value(), *__k)
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = nd.__next;
                }
            }
        }
        self.end_mut()
    }
}
