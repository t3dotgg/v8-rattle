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
// What libv8.so has in another form than src/copies/lib/hash_table.rs, or alone.

use super::*;

impl HashTableContext {
    #[inline]
    pub unsafe fn __emplace_unique_usize_ref(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1_2<*mut usize>,
        __args_3: *mut tuple_2<*mut *mut Isolate, *mut Local<Context>>,
    ) -> pair<__hash_iterator<*mut HashNodeContext>, bool> {
        __try_key_extraction_piecewise_construct_t_usize_ref(
            HashTableEmplaceUniqueClosureUsizeRefTuple { this_: this, _of: std::marker::PhantomData },
            move |__args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1_2<*mut usize>,
                  __args2_3: *mut tuple_2<*mut *mut Isolate, *mut Local<Context>>|
                  -> pair<__hash_iterator<*mut HashNodeContext>, bool> {
                rt::scoped!(unique_ptr_2<HashNodeContext, __hash_node_destructor<allocator<HashNodeContext>>>, h = Self::__construct_node_usize_ref(this, __args2, __args2_2, __args2_3));
                let r = Self::__node_insert_unique_usize(
                    this,
                    <unique_ptr_2<HashNodeContext, __hash_node_destructor<allocator<HashNodeContext>>>>::get(
                        &raw const h,
                    ),
                );
                if r.second {
                    <unique_ptr_2<HashNodeContext, __hash_node_destructor<allocator<HashNodeContext>>>>::release(
                        &raw mut h,
                    );
                }
                r
            },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl HashTableEmplaceUniqueClosureWasmCodeTuple {
    #[inline]
    pub unsafe fn call_piecewise_construct_t(
        this: *const Self,
        __key: *const *const WasmCode,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut tuple_1<*const *const WasmCode>,
        __args2_3: *mut tuple_0,
    ) -> PairWasmCodeHashValueType {
        let hash = (*__hash_table::<
            HashValueTypeDebugSideTable,
            UnorderedMapHasherDebugSideTable,
            UnorderedMapEqualDebugSideTable,
            PairWasmCodeConst,
        >::hash_function_mut((*this).this_))
        .call_x(*__key);
        let mut bc = __hash_table::<
            HashValueTypeDebugSideTable,
            UnorderedMapHasherDebugSideTable,
            UnorderedMapEqualDebugSideTable,
            PairWasmCodeConst,
        >::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd =
            std::ptr::null_mut::<__hash_node_base<*mut __hash_node<HashValueTypeDebugSideTable, PairWasmCodeConst>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayWasmCodeHashValueType::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null() && (__hash_node_base::<*mut __hash_node<HashValueTypeDebugSideTable, PairWasmCodeConst>>::__hash(nd) == hash || __constrain_hash_2(__hash_node_base::<*mut __hash_node<HashValueTypeDebugSideTable, PairWasmCodeConst>>::__hash(nd), bc) == chash) {
                        if __hash_node_base::<*mut __hash_node<HashValueTypeDebugSideTable, PairWasmCodeConst>>::__hash(nd) == hash && (*__hash_table::<HashValueTypeDebugSideTable, UnorderedMapHasherDebugSideTable, UnorderedMapEqualDebugSideTable, PairWasmCodeConst>::key_eq_mut((*this).this_)).call_y(*__hash_node::<HashValueTypeDebugSideTable, PairWasmCodeConst>::__get_value(__hash_node_base::<*mut __hash_node<HashValueTypeDebugSideTable, PairWasmCodeConst>>::__upcast(nd)), *__key) {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrWasmCodeHashValueType,
                    h = __hash_table::<
                        HashValueTypeDebugSideTable,
                        UnorderedMapHasherDebugSideTable,
                        UnorderedMapEqualDebugSideTable,
                        PairWasmCodeConst,
                    >::__construct_node_hash_2::<tuple_1<*const *const WasmCode>, ()>(
                        (*this).this_,
                        hash,
                        __args2,
                        __args2_2,
                        __args2_3
                    )
                );
                if (*__hash_table::<
                    HashValueTypeDebugSideTable,
                    UnorderedMapHasherDebugSideTable,
                    UnorderedMapEqualDebugSideTable,
                    PairWasmCodeConst,
                >::size_mut((*this).this_))
                .wrapping_add(1) as f32
                    > bc as f32
                        * *__hash_table::<
                            HashValueTypeDebugSideTable,
                            UnorderedMapHasherDebugSideTable,
                            UnorderedMapEqualDebugSideTable,
                            PairWasmCodeConst,
                        >::max_load_factor_mut((*this).this_)
                {
                    __hash_table::<
                        HashValueTypeDebugSideTable,
                        UnorderedMapHasherDebugSideTable,
                        UnorderedMapEqualDebugSideTable,
                        PairWasmCodeConst,
                    >::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*__hash_table::<
                                    HashValueTypeDebugSideTable,
                                    UnorderedMapHasherDebugSideTable,
                                    UnorderedMapEqualDebugSideTable,
                                    PairWasmCodeConst,
                                >::size_mut((*this).this_))
                                .wrapping_add(1) as f32
                                    / *__hash_table::<
                                        HashValueTypeDebugSideTable,
                                        UnorderedMapHasherDebugSideTable,
                                        UnorderedMapEqualDebugSideTable,
                                        PairWasmCodeConst,
                                    >::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = __hash_table::<
                        HashValueTypeDebugSideTable,
                        UnorderedMapHasherDebugSideTable,
                        UnorderedMapEqualDebugSideTable,
                        PairWasmCodeConst,
                    >::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn =
                    *UniquePtrArrayWasmCodeHashValueType::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node<HashValueTypeDebugSideTable, PairWasmCodeConst>>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*(UniquePtrWasmCodeHashValueType::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<HashValueTypeDebugSideTable, PairWasmCodeConst>>))
                        .__next = (*pn).__next;
                    (*pn).__next =
                        __hash_node_base::<*mut __hash_node<HashValueTypeDebugSideTable, PairWasmCodeConst>>::__ptr(
                            UniquePtrWasmCodeHashValueType::get(&raw const h)
                                as *mut __hash_node_base<
                                    *mut __hash_node<HashValueTypeDebugSideTable, PairWasmCodeConst>,
                                >,
                        );
                    // fix up __bucket_list_
                    *UniquePtrArrayWasmCodeHashValueType::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(UniquePtrWasmCodeHashValueType::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<HashValueTypeDebugSideTable, PairWasmCodeConst>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayWasmCodeHashValueType::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(__hash_node_base::<*mut __hash_node<HashValueTypeDebugSideTable, PairWasmCodeConst>>::__hash((*(UniquePtrWasmCodeHashValueType::arrow(&raw const h) as *mut __hash_node_base<*mut __hash_node<HashValueTypeDebugSideTable, PairWasmCodeConst>>)).__next), bc)) = __hash_node_base::<*mut __hash_node<HashValueTypeDebugSideTable, PairWasmCodeConst>>::__ptr(UniquePtrWasmCodeHashValueType::get(&raw const h) as *mut __hash_node_base<*mut __hash_node<HashValueTypeDebugSideTable, PairWasmCodeConst>>);
                    }
                } else {
                    (*(UniquePtrWasmCodeHashValueType::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<HashValueTypeDebugSideTable, PairWasmCodeConst>>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrWasmCodeHashValueType::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<HashValueTypeDebugSideTable, PairWasmCodeConst>>;
                }
                nd = UniquePtrWasmCodeHashValueType::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<HashValueTypeDebugSideTable, PairWasmCodeConst>>;
                // increment size
                let p = __hash_table::<
                    HashValueTypeDebugSideTable,
                    UnorderedMapHasherDebugSideTable,
                    UnorderedMapEqualDebugSideTable,
                    PairWasmCodeConst,
                >::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairWasmCodeHashValueType::with_u1(
            __hash_iterator::<*mut __hash_node<HashValueTypeDebugSideTable, PairWasmCodeConst>>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureI32TupleI32UnorderedMap {
    #[inline]
    pub unsafe fn call_piecewise_construct_t(
        this: *const Self,
        __key: *const i32,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut tuple_1<*const i32>,
        __args2_3: *mut tuple_0,
    ) -> PairI32HashValueType {
        let hash = (*__hash_table::<
            HashValueTypeI32UnorderedMap,
            UnorderedMapHasherI32UnorderedMapUniquePtr,
            UnorderedMapEqualI32UnorderedMapUniquePtr,
            PairI32ConstI32UnorderedMap,
        >::hash_function_mut((*this).this_))
        .call_x(*__key);
        let mut bc = __hash_table::<
            HashValueTypeI32UnorderedMap,
            UnorderedMapHasherI32UnorderedMapUniquePtr,
            UnorderedMapEqualI32UnorderedMapUniquePtr,
            PairI32ConstI32UnorderedMap,
        >::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<
            __hash_node_base<*mut __hash_node<HashValueTypeI32UnorderedMap, PairI32ConstI32UnorderedMap>>,
        >();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd =
                    *UniquePtrArrayI32HashValueTypeAllocator_7::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<
                            *mut __hash_node<HashValueTypeI32UnorderedMap, PairI32ConstI32UnorderedMap>,
                        >::__hash(nd)
                            == hash
                            || __constrain_hash_2(
                                __hash_node_base::<
                                    *mut __hash_node<HashValueTypeI32UnorderedMap, PairI32ConstI32UnorderedMap>,
                                >::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node<HashValueTypeI32UnorderedMap, PairI32ConstI32UnorderedMap>>::__hash(nd) == hash && (*__hash_table::<HashValueTypeI32UnorderedMap, UnorderedMapHasherI32UnorderedMapUniquePtr, UnorderedMapEqualI32UnorderedMapUniquePtr, PairI32ConstI32UnorderedMap>::key_eq_mut((*this).this_)).call_y(*__hash_node::<HashValueTypeI32UnorderedMap, PairI32ConstI32UnorderedMap>::__get_value(__hash_node_base::<*mut __hash_node<HashValueTypeI32UnorderedMap, PairI32ConstI32UnorderedMap>>::__upcast(nd)), *__key) {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrI32HashValueTypeI32UnorderedMap,
                    h = __hash_table::<
                        HashValueTypeI32UnorderedMap,
                        UnorderedMapHasherI32UnorderedMapUniquePtr,
                        UnorderedMapEqualI32UnorderedMapUniquePtr,
                        PairI32ConstI32UnorderedMap,
                    >::__construct_node_hash_2::<tuple_1<*const i32>, ()>(
                        (*this).this_,
                        hash,
                        __args2,
                        __args2_2,
                        __args2_3
                    )
                );
                if (*__hash_table::<
                    HashValueTypeI32UnorderedMap,
                    UnorderedMapHasherI32UnorderedMapUniquePtr,
                    UnorderedMapEqualI32UnorderedMapUniquePtr,
                    PairI32ConstI32UnorderedMap,
                >::size_mut((*this).this_))
                .wrapping_add(1) as f32
                    > bc as f32
                        * *__hash_table::<
                            HashValueTypeI32UnorderedMap,
                            UnorderedMapHasherI32UnorderedMapUniquePtr,
                            UnorderedMapEqualI32UnorderedMapUniquePtr,
                            PairI32ConstI32UnorderedMap,
                        >::max_load_factor_mut((*this).this_)
                {
                    __hash_table::<
                        HashValueTypeI32UnorderedMap,
                        UnorderedMapHasherI32UnorderedMapUniquePtr,
                        UnorderedMapEqualI32UnorderedMapUniquePtr,
                        PairI32ConstI32UnorderedMap,
                    >::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*__hash_table::<
                                    HashValueTypeI32UnorderedMap,
                                    UnorderedMapHasherI32UnorderedMapUniquePtr,
                                    UnorderedMapEqualI32UnorderedMapUniquePtr,
                                    PairI32ConstI32UnorderedMap,
                                >::size_mut((*this).this_))
                                .wrapping_add(1) as f32
                                    / *__hash_table::<
                                        HashValueTypeI32UnorderedMap,
                                        UnorderedMapHasherI32UnorderedMapUniquePtr,
                                        UnorderedMapEqualI32UnorderedMapUniquePtr,
                                        PairI32ConstI32UnorderedMap,
                                    >::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = __hash_table::<
                        HashValueTypeI32UnorderedMap,
                        UnorderedMapHasherI32UnorderedMapUniquePtr,
                        UnorderedMapEqualI32UnorderedMapUniquePtr,
                        PairI32ConstI32UnorderedMap,
                    >::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn =
                    *UniquePtrArrayI32HashValueTypeAllocator_7::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node<HashValueTypeI32UnorderedMap, PairI32ConstI32UnorderedMap>>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrI32HashValueTypeI32UnorderedMap::arrow(&raw const h)
                        as *mut __hash_node_base<
                            *mut __hash_node<HashValueTypeI32UnorderedMap, PairI32ConstI32UnorderedMap>,
                        >))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<
                        *mut __hash_node<HashValueTypeI32UnorderedMap, PairI32ConstI32UnorderedMap>,
                    >::__ptr(UniquePtrI32HashValueTypeI32UnorderedMap::get(
                        &raw const h,
                    )
                        as *mut __hash_node_base<
                            *mut __hash_node<HashValueTypeI32UnorderedMap, PairI32ConstI32UnorderedMap>,
                        >);
                    // fix up __bucket_list_
                    *UniquePtrArrayI32HashValueTypeAllocator_7::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(UniquePtrI32HashValueTypeI32UnorderedMap::arrow(&raw const h)
                        as *mut __hash_node_base<
                            *mut __hash_node<HashValueTypeI32UnorderedMap, PairI32ConstI32UnorderedMap>,
                        >))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayI32HashValueTypeAllocator_7::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<
                                    *mut __hash_node<HashValueTypeI32UnorderedMap, PairI32ConstI32UnorderedMap>,
                                >::__hash(
                                    (*(UniquePtrI32HashValueTypeI32UnorderedMap::arrow(&raw const h)
                                        as *mut __hash_node_base<
                                            *mut __hash_node<HashValueTypeI32UnorderedMap, PairI32ConstI32UnorderedMap>,
                                        >))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<
                            *mut __hash_node<HashValueTypeI32UnorderedMap, PairI32ConstI32UnorderedMap>,
                        >::__ptr(
                            UniquePtrI32HashValueTypeI32UnorderedMap::get(&raw const h)
                            as *mut __hash_node_base<
                                *mut __hash_node<HashValueTypeI32UnorderedMap, PairI32ConstI32UnorderedMap>,
                            >
                        );
                    }
                } else {
                    (*(UniquePtrI32HashValueTypeI32UnorderedMap::arrow(&raw const h)
                        as *mut __hash_node_base<
                            *mut __hash_node<HashValueTypeI32UnorderedMap, PairI32ConstI32UnorderedMap>,
                        >))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrI32HashValueTypeI32UnorderedMap::get(&raw const h)
                        as *mut __hash_node_base<
                            *mut __hash_node<HashValueTypeI32UnorderedMap, PairI32ConstI32UnorderedMap>,
                        >;
                }
                nd = UniquePtrI32HashValueTypeI32UnorderedMap::release(&raw mut h)
                    as *mut __hash_node_base<
                        *mut __hash_node<HashValueTypeI32UnorderedMap, PairI32ConstI32UnorderedMap>,
                    >;
                // increment size
                let p = __hash_table::<
                    HashValueTypeI32UnorderedMap,
                    UnorderedMapHasherI32UnorderedMapUniquePtr,
                    UnorderedMapEqualI32UnorderedMapUniquePtr,
                    PairI32ConstI32UnorderedMap,
                >::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairI32HashValueType::with_u1(
            __hash_iterator::<*mut __hash_node<HashValueTypeI32UnorderedMap, PairI32ConstI32UnorderedMap>>::with_node(
                nd,
            ),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureUsizeTupleI8 {
    #[inline]
    pub unsafe fn call_piecewise_construct_t(
        this: *const Self,
        __key: *const usize,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut tuple_1<*const usize>,
        __args2_3: *mut tuple_0,
    ) -> PairUsizeHashValueType {
        let hash = (*__hash_table::<
            HashValueTypeI8,
            UnorderedMapHasherI8Array,
            UnorderedMapEqualI8Array,
            PairUsizeConstI8,
        >::hash_function_mut((*this).this_))
        .call_x(*__key);
        let mut bc = __hash_table::<
            HashValueTypeI8,
            UnorderedMapHasherI8Array,
            UnorderedMapEqualI8Array,
            PairUsizeConstI8,
        >::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayUsizeHashValueType_4::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>::__hash(nd) == hash
                            || __constrain_hash_2(
                                __hash_node_base::<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>::__hash(nd) == hash
                            && (*__hash_table::<
                                HashValueTypeI8,
                                UnorderedMapHasherI8Array,
                                UnorderedMapEqualI8Array,
                                PairUsizeConstI8,
                            >::key_eq_mut((*this).this_))
                            .call_y(
                                *__hash_node::<HashValueTypeI8, PairUsizeConstI8>::__get_value(__hash_node_base::<
                                    *mut __hash_node<HashValueTypeI8, PairUsizeConstI8>,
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
                    UniquePtrUsizeHashValueTypeI8,
                    h = __hash_table::<
                        HashValueTypeI8,
                        UnorderedMapHasherI8Array,
                        UnorderedMapEqualI8Array,
                        PairUsizeConstI8,
                    >::__construct_node_hash_2::<tuple_1<*const usize>, ()>(
                        (*this).this_,
                        hash,
                        __args2,
                        __args2_2,
                        __args2_3
                    )
                );
                if (*__hash_table::<
                    HashValueTypeI8,
                    UnorderedMapHasherI8Array,
                    UnorderedMapEqualI8Array,
                    PairUsizeConstI8,
                >::size_mut((*this).this_))
                .wrapping_add(1) as f32
                    > bc as f32
                        * *__hash_table::<
                            HashValueTypeI8,
                            UnorderedMapHasherI8Array,
                            UnorderedMapEqualI8Array,
                            PairUsizeConstI8,
                        >::max_load_factor_mut((*this).this_)
                {
                    __hash_table::<
                        HashValueTypeI8,
                        UnorderedMapHasherI8Array,
                        UnorderedMapEqualI8Array,
                        PairUsizeConstI8,
                    >::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*__hash_table::<
                                    HashValueTypeI8,
                                    UnorderedMapHasherI8Array,
                                    UnorderedMapEqualI8Array,
                                    PairUsizeConstI8,
                                >::size_mut((*this).this_))
                                .wrapping_add(1) as f32
                                    / *__hash_table::<
                                        HashValueTypeI8,
                                        UnorderedMapHasherI8Array,
                                        UnorderedMapEqualI8Array,
                                        PairUsizeConstI8,
                                    >::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = __hash_table::<
                        HashValueTypeI8,
                        UnorderedMapHasherI8Array,
                        UnorderedMapEqualI8Array,
                        PairUsizeConstI8,
                    >::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn =
                    *UniquePtrArrayUsizeHashValueType_4::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*(UniquePtrUsizeHashValueTypeI8::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>::__ptr(
                        UniquePtrUsizeHashValueTypeI8::get(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrArrayUsizeHashValueType_4::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(UniquePtrUsizeHashValueTypeI8::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayUsizeHashValueType_4::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>::__hash(
                                    (*(UniquePtrUsizeHashValueTypeI8::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>::__ptr(
                            UniquePtrUsizeHashValueTypeI8::get(&raw const h)
                                as *mut __hash_node_base<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>,
                        );
                    }
                } else {
                    (*(UniquePtrUsizeHashValueTypeI8::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrUsizeHashValueTypeI8::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>;
                }
                nd = UniquePtrUsizeHashValueTypeI8::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>;
                // increment size
                let p = __hash_table::<
                    HashValueTypeI8,
                    UnorderedMapHasherI8Array,
                    UnorderedMapEqualI8Array,
                    PairUsizeConstI8,
                >::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairUsizeHashValueType::with_u1(
            __hash_iterator::<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureMemoryChunkTuple {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const *mut MemoryChunk,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut tuple_1<*const *mut MemoryChunk>,
        __args2_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut HashNodeUsizePair>, bool> {
        let hash = (*HashTableUsizePair::hash_function_mut((*this).this_)).call_x(*__key);
        let mut bc = HashTableUsizePair::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeUsizePair>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayMemoryChunkHashValueType::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeUsizePair>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeUsizePair>::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::<*mut HashNodeUsizePair>::__hash(nd) == hash
                            && (*HashTableUsizePair::key_eq_mut((*this).this_)).call_y_ptr(
                                HashNodeUsizePair::__get_value(__hash_node_base::<*mut HashNodeUsizePair>::__upcast(
                                    nd,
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
                rt::scoped!(unique_ptr_2<HashNodeUsizePair, __hash_node_destructor<allocator<HashNodeUsizePair>>>, h = HashTableUsizePair::__construct_node_hash_2::<tuple_1<*const *mut MemoryChunk>, *const *mut MemoryChunk>((*this).this_, hash, __args2, __args2_2, __args2_3));
                if (*HashTableUsizePair::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableUsizePair::max_load_factor_mut((*this).this_)
                {
                    HashTableUsizePair::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableUsizePair::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableUsizePair::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableUsizePair::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn =
                    *UniquePtrArrayMemoryChunkHashValueType::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeUsizePair>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(<unique_ptr_2<HashNodeUsizePair, __hash_node_destructor<allocator<HashNodeUsizePair>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeUsizePair>)).__next = (*pn).__next;
                    (*pn).__next =
                        __hash_node_base::<*mut HashNodeUsizePair>::__ptr(<unique_ptr_2<
                            HashNodeUsizePair,
                            __hash_node_destructor<allocator<HashNodeUsizePair>>,
                        >>::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeUsizePair>);
                    // fix up __bucket_list_
                    *UniquePtrArrayMemoryChunkHashValueType::index(&raw const (*(*this).this_).__bucket_list, chash) =
                        pn;
                    if !(*(<unique_ptr_2<HashNodeUsizePair, __hash_node_destructor<allocator<HashNodeUsizePair>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeUsizePair>)).__next.is_null() {
                        *UniquePtrArrayMemoryChunkHashValueType::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(__hash_node_base::<*mut HashNodeUsizePair>::__hash((*(<unique_ptr_2<HashNodeUsizePair, __hash_node_destructor<allocator<HashNodeUsizePair>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeUsizePair>)).__next), bc)) = __hash_node_base::<*mut HashNodeUsizePair>::__ptr(<unique_ptr_2<HashNodeUsizePair, __hash_node_destructor<allocator<HashNodeUsizePair>>>>::get(&raw const h) as *mut __hash_node_base<*mut HashNodeUsizePair>);
                    }
                } else {
                    (*(<unique_ptr_2<HashNodeUsizePair, __hash_node_destructor<allocator<HashNodeUsizePair>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeUsizePair>)).__next = (*pn).__next;
                    (*pn).__next =
                        <unique_ptr_2<HashNodeUsizePair, __hash_node_destructor<allocator<HashNodeUsizePair>>>>::get(
                            &raw const h,
                        ) as *mut __hash_node_base<*mut HashNodeUsizePair>;
                }
                nd = <unique_ptr_2<HashNodeUsizePair, __hash_node_destructor<allocator<HashNodeUsizePair>>>>::release(
                    &raw mut h,
                ) as *mut __hash_node_base<*mut HashNodeUsizePair>;
                // increment size
                let p = HashTableUsizePair::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeUsizePair>::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureMutablePageTuple {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const *mut MutablePage,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut tuple_1<*const *mut MutablePage>,
        __args2_3: *mut tuple_0,
    ) -> PairMutablePageHashValueType {
        let hash = (*__hash_table::<
            HashValueTypeTypedSlots,
            UnorderedMapHasherTypedSlots,
            UnorderedMapEqualTypedSlots,
            PairMutablePage,
        >::hash_function_mut((*this).this_))
        .call_x(*__key);
        let mut bc = __hash_table::<
            HashValueTypeTypedSlots,
            UnorderedMapHasherTypedSlots,
            UnorderedMapEqualTypedSlots,
            PairMutablePage,
        >::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd =
            std::ptr::null_mut::<__hash_node_base<*mut __hash_node<HashValueTypeTypedSlots, PairMutablePage>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayMutablePage_2::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node<HashValueTypeTypedSlots, PairMutablePage>>::__hash(nd)
                            == hash
                            || __constrain_hash_2(
                                __hash_node_base::<*mut __hash_node<HashValueTypeTypedSlots, PairMutablePage>>::__hash(
                                    nd,
                                ),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node<HashValueTypeTypedSlots, PairMutablePage>>::__hash(nd) == hash && (*__hash_table::<HashValueTypeTypedSlots, UnorderedMapHasherTypedSlots, UnorderedMapEqualTypedSlots, PairMutablePage>::key_eq_mut((*this).this_)).call_y(*__hash_node::<HashValueTypeTypedSlots, PairMutablePage>::__get_value(__hash_node_base::<*mut __hash_node<HashValueTypeTypedSlots, PairMutablePage>>::__upcast(nd)), *__key) {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrMutablePage,
                    h = __hash_table::<
                        HashValueTypeTypedSlots,
                        UnorderedMapHasherTypedSlots,
                        UnorderedMapEqualTypedSlots,
                        PairMutablePage,
                    >::__construct_node_hash_2::<tuple_1<*const *mut MutablePage>, ()>(
                        (*this).this_,
                        hash,
                        __args2,
                        __args2_2,
                        __args2_3
                    )
                );
                if (*__hash_table::<
                    HashValueTypeTypedSlots,
                    UnorderedMapHasherTypedSlots,
                    UnorderedMapEqualTypedSlots,
                    PairMutablePage,
                >::size_mut((*this).this_))
                .wrapping_add(1) as f32
                    > bc as f32
                        * *__hash_table::<
                            HashValueTypeTypedSlots,
                            UnorderedMapHasherTypedSlots,
                            UnorderedMapEqualTypedSlots,
                            PairMutablePage,
                        >::max_load_factor_mut((*this).this_)
                {
                    __hash_table::<
                        HashValueTypeTypedSlots,
                        UnorderedMapHasherTypedSlots,
                        UnorderedMapEqualTypedSlots,
                        PairMutablePage,
                    >::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*__hash_table::<
                                    HashValueTypeTypedSlots,
                                    UnorderedMapHasherTypedSlots,
                                    UnorderedMapEqualTypedSlots,
                                    PairMutablePage,
                                >::size_mut((*this).this_))
                                .wrapping_add(1) as f32
                                    / *__hash_table::<
                                        HashValueTypeTypedSlots,
                                        UnorderedMapHasherTypedSlots,
                                        UnorderedMapEqualTypedSlots,
                                        PairMutablePage,
                                    >::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = __hash_table::<
                        HashValueTypeTypedSlots,
                        UnorderedMapHasherTypedSlots,
                        UnorderedMapEqualTypedSlots,
                        PairMutablePage,
                    >::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayMutablePage_2::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node<HashValueTypeTypedSlots, PairMutablePage>>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*(UniquePtrMutablePage::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<HashValueTypeTypedSlots, PairMutablePage>>))
                        .__next = (*pn).__next;
                    (*pn).__next =
                        __hash_node_base::<*mut __hash_node<HashValueTypeTypedSlots, PairMutablePage>>::__ptr(
                            UniquePtrMutablePage::get(&raw const h)
                                as *mut __hash_node_base<*mut __hash_node<HashValueTypeTypedSlots, PairMutablePage>>,
                        );
                    // fix up __bucket_list_
                    *UniquePtrArrayMutablePage_2::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(UniquePtrMutablePage::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<HashValueTypeTypedSlots, PairMutablePage>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayMutablePage_2::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut __hash_node<HashValueTypeTypedSlots, PairMutablePage>>::__hash(
                                    (*(UniquePtrMutablePage::arrow(&raw const h)
                                        as *mut __hash_node_base<
                                            *mut __hash_node<HashValueTypeTypedSlots, PairMutablePage>,
                                        >))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node<HashValueTypeTypedSlots, PairMutablePage>>::__ptr(
                            UniquePtrMutablePage::get(&raw const h)
                                as *mut __hash_node_base<*mut __hash_node<HashValueTypeTypedSlots, PairMutablePage>>,
                        );
                    }
                } else {
                    (*(UniquePtrMutablePage::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<HashValueTypeTypedSlots, PairMutablePage>>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrMutablePage::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<HashValueTypeTypedSlots, PairMutablePage>>;
                }
                nd = UniquePtrMutablePage::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<HashValueTypeTypedSlots, PairMutablePage>>;
                // increment size
                let p = __hash_table::<
                    HashValueTypeTypedSlots,
                    UnorderedMapHasherTypedSlots,
                    UnorderedMapEqualTypedSlots,
                    PairMutablePage,
                >::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairMutablePageHashValueType::with_u1(
            __hash_iterator::<*mut __hash_node<HashValueTypeTypedSlots, PairMutablePage>>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureBytecode {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const Bytecode,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut tuple_1<*const Bytecode>,
        __args2_3: *mut tuple_0,
    ) -> PairBytecodeHashValueType {
        let hash = (*__hash_table::<
            HashValueTypeBytecodeSequenceNode,
            UnorderedMapHasherBytecodeSequenceNode,
            UnorderedMapEqualBytecodeSequenceNode,
            PairBytecodeConst,
        >::hash_function_mut((*this).this_))
        .call_x(*__key);
        let mut bc = __hash_table::<
            HashValueTypeBytecodeSequenceNode,
            UnorderedMapHasherBytecodeSequenceNode,
            UnorderedMapEqualBytecodeSequenceNode,
            PairBytecodeConst,
        >::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<
            __hash_node_base<*mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>>,
        >();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayBytecode::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while
                        !nd.is_null()
                            && (__hash_node_base::<
                                *mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>,
                            >::__hash(nd)
                                == hash
                                || __constrain_hash_2(
                                    __hash_node_base::<
                                        *mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>,
                                    >::__hash(nd),
                                    bc,
                                ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>>::__hash(nd) == hash && (*__hash_table::<HashValueTypeBytecodeSequenceNode, UnorderedMapHasherBytecodeSequenceNode, UnorderedMapEqualBytecodeSequenceNode, PairBytecodeConst>::key_eq_mut((*this).this_)).call_y(*__hash_node::<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>::__get_value(__hash_node_base::<*mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>>::__upcast(nd)), *__key) {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrBytecode,
                    h = __hash_table::<
                        HashValueTypeBytecodeSequenceNode,
                        UnorderedMapHasherBytecodeSequenceNode,
                        UnorderedMapEqualBytecodeSequenceNode,
                        PairBytecodeConst,
                    >::__construct_node_hash_2::<tuple_1<*const Bytecode>, ()>(
                        (*this).this_,
                        hash,
                        __args2,
                        __args2_2,
                        __args2_3
                    )
                );
                if (*__hash_table::<
                    HashValueTypeBytecodeSequenceNode,
                    UnorderedMapHasherBytecodeSequenceNode,
                    UnorderedMapEqualBytecodeSequenceNode,
                    PairBytecodeConst,
                >::size_mut((*this).this_))
                .wrapping_add(1) as f32
                    > bc as f32
                        * *__hash_table::<
                            HashValueTypeBytecodeSequenceNode,
                            UnorderedMapHasherBytecodeSequenceNode,
                            UnorderedMapEqualBytecodeSequenceNode,
                            PairBytecodeConst,
                        >::max_load_factor_mut((*this).this_)
                {
                    __hash_table::<
                        HashValueTypeBytecodeSequenceNode,
                        UnorderedMapHasherBytecodeSequenceNode,
                        UnorderedMapEqualBytecodeSequenceNode,
                        PairBytecodeConst,
                    >::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*__hash_table::<
                                    HashValueTypeBytecodeSequenceNode,
                                    UnorderedMapHasherBytecodeSequenceNode,
                                    UnorderedMapEqualBytecodeSequenceNode,
                                    PairBytecodeConst,
                                >::size_mut((*this).this_))
                                .wrapping_add(1) as f32
                                    / *__hash_table::<
                                        HashValueTypeBytecodeSequenceNode,
                                        UnorderedMapHasherBytecodeSequenceNode,
                                        UnorderedMapEqualBytecodeSequenceNode,
                                        PairBytecodeConst,
                                    >::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = __hash_table::<
                        HashValueTypeBytecodeSequenceNode,
                        UnorderedMapHasherBytecodeSequenceNode,
                        UnorderedMapEqualBytecodeSequenceNode,
                        PairBytecodeConst,
                    >::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayBytecode::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrBytecode::arrow(&raw const h)
                        as *mut __hash_node_base<
                            *mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>,
                        >))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<
                        *mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>,
                    >::__ptr(UniquePtrBytecode::get(&raw const h)
                        as *mut __hash_node_base<
                            *mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>,
                        >);
                    // fix up __bucket_list_
                    *UniquePtrArrayBytecode::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(UniquePtrBytecode::arrow(&raw const h)
                        as *mut __hash_node_base<
                            *mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>,
                        >))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayBytecode::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(__hash_node_base::<*mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>>::__hash((*(UniquePtrBytecode::arrow(&raw const h) as *mut __hash_node_base<*mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>>)).__next), bc)) = __hash_node_base::<*mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>>::__ptr(UniquePtrBytecode::get(&raw const h) as *mut __hash_node_base<*mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>>);
                    }
                } else {
                    (*(UniquePtrBytecode::arrow(&raw const h)
                        as *mut __hash_node_base<
                            *mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>,
                        >))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrBytecode::get(&raw const h)
                        as *mut __hash_node_base<
                            *mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>,
                        >;
                }
                nd = UniquePtrBytecode::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>>;
                // increment size
                let p = __hash_table::<
                    HashValueTypeBytecodeSequenceNode,
                    UnorderedMapHasherBytecodeSequenceNode,
                    UnorderedMapEqualBytecodeSequenceNode,
                    PairBytecodeConst,
                >::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairBytecodeHashValueType::with_u1(
            __hash_iterator::<*mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureImportWrapperCacheKey {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const ImportWrapperCacheKey,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut tuple_1<*const ImportWrapperCacheKey>,
        __args2_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>, bool> {
        let hash =
            (*HashTableWasmWrapperHandleWeakPtrImportWrapperCacheKey::hash_function_mut((*this).this_)).call_x(__key);
        let mut bc = HashTableWasmWrapperHandleWeakPtrImportWrapperCacheKey::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd =
            std::ptr::null_mut::<__hash_node_base<*mut HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayImportWrapperCacheKey::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>::__hash(nd)
                            == hash
                            || __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>::__hash(
                                    nd,
                                ),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>::__hash(nd)
                            == hash
                            && (*HashTableWasmWrapperHandleWeakPtrImportWrapperCacheKey::key_eq_mut((*this).this_))
                                .call_y_pair_2(
                                HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey::__get_value(__hash_node_base::<
                                    *mut HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey,
                                >::__upcast(
                                    nd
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
                rt::scoped!(unique_ptr_2<HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey, __hash_node_destructor<allocator<HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>>>, h = HashTableWasmWrapperHandleWeakPtrImportWrapperCacheKey::__construct_node_hash_2::<tuple_1<*const ImportWrapperCacheKey>, *const ImportWrapperCacheKey>((*this).this_, hash, __args2, __args2_2, __args2_3));
                if (*HashTableWasmWrapperHandleWeakPtrImportWrapperCacheKey::size_mut((*this).this_)).wrapping_add(1)
                    as f32
                    > bc as f32
                        * *HashTableWasmWrapperHandleWeakPtrImportWrapperCacheKey::max_load_factor_mut((*this).this_)
                {
                    HashTableWasmWrapperHandleWeakPtrImportWrapperCacheKey::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableWasmWrapperHandleWeakPtrImportWrapperCacheKey::size_mut((*this).this_))
                                    .wrapping_add(1) as f32
                                    / *HashTableWasmWrapperHandleWeakPtrImportWrapperCacheKey::max_load_factor_mut(
                                        (*this).this_,
                                    ),
                            ),
                        )),
                    );
                    bc = HashTableWasmWrapperHandleWeakPtrImportWrapperCacheKey::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn =
                    *UniquePtrArrayImportWrapperCacheKey::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*(<unique_ptr_2<
                        HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey,
                        __hash_node_destructor<allocator<HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>))
                        .__next = (*pn).__next;
                    (*pn).__next =
                        __hash_node_base::<*mut HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>::__ptr(
                            <unique_ptr_2<
                                HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey,
                                __hash_node_destructor<
                                    allocator<HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>,
                                >,
                            >>::get(&raw const h)
                                as *mut __hash_node_base<*mut HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>,
                        );
                    // fix up __bucket_list_
                    *UniquePtrArrayImportWrapperCacheKey::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(<unique_ptr_2<
                        HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey,
                        __hash_node_destructor<allocator<HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayImportWrapperCacheKey::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>::__hash(
                                    (*(<unique_ptr_2<
                                        HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey,
                                        __hash_node_destructor<
                                            allocator<HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>,
                                        >,
                                    >>::arrow(&raw const h)
                                        as *mut __hash_node_base<
                                            *mut HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey,
                                        >))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>::__ptr(
                            <unique_ptr_2<
                                HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey,
                                __hash_node_destructor<
                                    allocator<HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>,
                                >,
                            >>::get(&raw const h)
                                as *mut __hash_node_base<*mut HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>,
                        );
                    }
                } else {
                    (*(<unique_ptr_2<
                        HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey,
                        __hash_node_destructor<allocator<HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>))
                        .__next = (*pn).__next;
                    (*pn).__next = <unique_ptr_2<
                        HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey,
                        __hash_node_destructor<allocator<HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>>,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>;
                }
                nd = <unique_ptr_2<
                    HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey,
                    __hash_node_destructor<allocator<HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>>,
                >>::release(&raw mut h)
                    as *mut __hash_node_base<*mut HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>;
                // increment size
                let p = HashTableWasmWrapperHandleWeakPtrImportWrapperCacheKey::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(
            __hash_iterator::<*mut HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureStackEntryWrapperCacheKey {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const StackEntryWrapperCacheKey,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut tuple_1<*const StackEntryWrapperCacheKey>,
        __args2_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>, bool> {
        let hash = (*HashTableWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::hash_function_mut((*this).this_))
            .call_x(__key);
        let mut bc = HashTableWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd =
            std::ptr::null_mut::<__hash_node_base<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayStackEntryWrapperCacheKey::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null() && (__hash_node_base::<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>::__hash(nd) == hash || __constrain_hash_2(__hash_node_base::<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>::__hash(nd), bc) == chash) {
                        if __hash_node_base::<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>::__hash(nd) == hash && (*HashTableWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::key_eq_mut((*this).this_)).call_y(HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::__get_value(__hash_node_base::<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>::__upcast(nd)), *__key) {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey, __hash_node_destructor<allocator<HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>>>, h = HashTableWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::__construct_node_hash_2::<tuple_1<*const StackEntryWrapperCacheKey>, *const StackEntryWrapperCacheKey>((*this).this_, hash, __args2, __args2_2, __args2_3));
                if (*HashTableWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::size_mut((*this).this_))
                    .wrapping_add(1) as f32
                    > bc as f32
                        * *HashTableWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::max_load_factor_mut(
                            (*this).this_,
                        )
                {
                    HashTableWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::size_mut((*this).this_))
                                    .wrapping_add(1) as f32
                                    / *HashTableWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::max_load_factor_mut(
                                        (*this).this_,
                                    ),
                            ),
                        )),
                    );
                    bc = HashTableWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn =
                    *UniquePtrArrayStackEntryWrapperCacheKey::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*(<unique_ptr_2<
                        HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey,
                        __hash_node_destructor<allocator<HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>))
                        .__next = (*pn).__next;
                    (*pn).__next =
                        __hash_node_base::<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>::__ptr(
                            <unique_ptr_2<
                                HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey,
                                __hash_node_destructor<
                                    allocator<HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>,
                                >,
                            >>::get(&raw const h)
                                as *mut __hash_node_base<
                                    *mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey,
                                >,
                        );
                    // fix up __bucket_list_
                    *UniquePtrArrayStackEntryWrapperCacheKey::index(&raw const (*(*this).this_).__bucket_list, chash) =
                        pn;
                    if !(*(<unique_ptr_2<
                        HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey,
                        __hash_node_destructor<allocator<HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayStackEntryWrapperCacheKey::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(__hash_node_base::<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>::__hash((*(<unique_ptr_2<HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey, __hash_node_destructor<allocator<HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>)).__next), bc)) = __hash_node_base::<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>::__ptr(<unique_ptr_2<HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey, __hash_node_destructor<allocator<HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>>>>::get(&raw const h) as *mut __hash_node_base<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>);
                    }
                } else {
                    (*(<unique_ptr_2<
                        HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey,
                        __hash_node_destructor<allocator<HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>))
                        .__next = (*pn).__next;
                    (*pn).__next = <unique_ptr_2<
                        HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey,
                        __hash_node_destructor<allocator<HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>>,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>;
                }
                nd = <unique_ptr_2<
                    HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey,
                    __hash_node_destructor<allocator<HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>>,
                >>::release(&raw mut h)
                    as *mut __hash_node_base<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>;
                // increment size
                let p = HashTableWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(
            __hash_iterator::<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>::with_node(nd),
            inserted,
        )
    }
}
