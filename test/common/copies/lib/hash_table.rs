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

use crate::lib::functional::equal_to;
use crate::lib::hash_table::{
    BucketListDeallocatorStringHashNode, HashNodeCallReaction, HashNodeInstructionStatisticsEntry,
    HashTableEmplaceUniqueClosureWasmOpcode, HashTableInstructionStatisticsEntry, __constrain_hash_2,
    __hash_const_iterator, __hash_iterator, __hash_node, __hash_node_base, __hash_node_destructor, __hash_table,
    __is_hash_power2_2,
};
use crate::lib::math::ceil_2;
use crate::lib::memory::{
    UniquePtrArrayStringHashNode, UniquePtrArrayWasmOpcode, __construct_at_i32_ptr_ref, allocator, allocator_traits,
    unique_ptr_2,
};
use crate::lib::string::{HashBasicString, __string_hash, string};
use crate::lib::tuple::{tuple_0, tuple_1, tuple_1_2};
use crate::lib::type_traits::false_type;
use crate::lib::utility::{pair, piecewise_construct_t};
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::common::copies::lib::utility::__try_key_extraction_piecewise_construct_t;
use crate::tools::wasm::module_inspector::InstructionStatisticsEntry;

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
        *(this as *mut __hash_node_base<*mut Self>) =
            __hash_node_base::<*mut Self>::with_next(std::ptr::null_mut::<__hash_node_base<*mut Self>>());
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
        *(this as *mut __hash_node_base<*mut Self>) =
            __hash_node_base::<*mut Self>::with_next(std::ptr::null_mut::<__hash_node_base<*mut Self>>());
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

impl HashTableInstructionStatisticsEntry {
    #[inline]
    pub unsafe fn __emplace_unique_wasm_opcode(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const u32>,
        __args_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut HashNodeInstructionStatisticsEntry>, bool> {
        __try_key_extraction_piecewise_construct_t(
            HashTableEmplaceUniqueClosureWasmOpcode { this_: this, _of: std::marker::PhantomData },
            move |__args2: piecewise_construct_t,
                  __args2_2: tuple_1<*const u32>,
                  __args2_3: tuple_0|
                  -> pair<__hash_iterator<*mut HashNodeInstructionStatisticsEntry>, bool> {
                rt::scoped!(unique_ptr_2<HashNodeInstructionStatisticsEntry, __hash_node_destructor<allocator<HashNodeInstructionStatisticsEntry>>>, h = Self::__construct_node_wasm_opcode(this, __args2, __args2_2, __args2_3));
                let r = Self::__node_insert_unique_wasm_opcode(
                    this,
                    <unique_ptr_2<
                        HashNodeInstructionStatisticsEntry,
                        __hash_node_destructor<allocator<HashNodeInstructionStatisticsEntry>>,
                    >>::get(&raw const h),
                );
                if r.second {
                    <unique_ptr_2<
                        HashNodeInstructionStatisticsEntry,
                        __hash_node_destructor<allocator<HashNodeInstructionStatisticsEntry>>,
                    >>::release(&raw mut h);
                }
                r
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn __node_insert_unique_wasm_opcode(
        this: *mut Self,
        __nd: *mut HashNodeInstructionStatisticsEntry,
    ) -> pair<__hash_iterator<*mut HashNodeInstructionStatisticsEntry>, bool> {
        (*__nd).__hash =
            (*Self::hash_function_mut(this)).call_wasm_opcode(*HashNodeInstructionStatisticsEntry::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base::<*mut HashNodeInstructionStatisticsEntry>::__hash(
                __nd as *const __hash_node_base<*mut HashNodeInstructionStatisticsEntry>,
            ),
            HashNodeInstructionStatisticsEntry::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::<*mut HashNodeInstructionStatisticsEntry>::__ptr(
                __nd as *mut __hash_node_base<*mut HashNodeInstructionStatisticsEntry>,
            );
            inserted = true;
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeInstructionStatisticsEntry>::with_node(existing_node), inserted)
    }

    pub unsafe fn __construct_node_wasm_opcode(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const u32>,
        __args_3: tuple_0,
    ) -> unique_ptr_2<
        HashNodeInstructionStatisticsEntry,
        __hash_node_destructor<allocator<HashNodeInstructionStatisticsEntry>>,
    > {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            HashNodeInstructionStatisticsEntry,
            __hash_node_destructor<allocator<HashNodeInstructionStatisticsEntry>>,
        >>::with_p_move(
            allocator_traits::<allocator<HashNodeInstructionStatisticsEntry>>::allocate::<
                HashNodeInstructionStatisticsEntry,
            >(na, 1),
            __hash_node_destructor::<allocator<HashNodeInstructionStatisticsEntry>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_ptr_ref::<
            WasmOpcode,
            InstructionStatisticsEntry,
            allocator<HashNodeInstructionStatisticsEntry>,
            tuple_1<*const u32>,
            tuple_0,
            (),
        >(
            <unique_ptr_2<
                HashNodeInstructionStatisticsEntry,
                __hash_node_destructor<allocator<HashNodeInstructionStatisticsEntry>>,
            >>::deref(&raw const h),
            /* hash = */ 0,
            *na,
            __args,
            __args_2,
            __args_3,
        );
        (*<unique_ptr_2<
            HashNodeInstructionStatisticsEntry,
            __hash_node_destructor<allocator<HashNodeInstructionStatisticsEntry>>,
        >>::get_deleter(&raw mut h))
        .__value_constructed = true;
        (*<unique_ptr_2<
            HashNodeInstructionStatisticsEntry,
            __hash_node_destructor<allocator<HashNodeInstructionStatisticsEntry>>,
        >>::arrow(&raw const h))
        .__hash = (*Self::hash_function_mut(this)).call_wasm_opcode(*HashNodeInstructionStatisticsEntry::__get_value(
            <unique_ptr_2<
                HashNodeInstructionStatisticsEntry,
                __hash_node_destructor<allocator<HashNodeInstructionStatisticsEntry>>,
            >>::arrow(&raw const h),
        ));
        core::mem::forget(_h);
        h
    }
}

impl HashTableEmplaceUniqueClosureWasmOpcode {
    #[inline]
    pub unsafe fn call_piecewise_construct_t(
        this: *const Self,
        __key: *const WasmOpcode,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut tuple_1<*const u32>,
        __args2_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut HashNodeInstructionStatisticsEntry>, bool> {
        let hash = (*HashTableInstructionStatisticsEntry::hash_function_mut((*this).this_)).call_x_wasm_opcode(*__key);
        let mut bc = HashTableInstructionStatisticsEntry::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeInstructionStatisticsEntry>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayWasmOpcode::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeInstructionStatisticsEntry>::__hash(nd) == hash
                            || __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeInstructionStatisticsEntry>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut HashNodeInstructionStatisticsEntry>::__hash(nd) == hash
                            && (*HashTableInstructionStatisticsEntry::key_eq_mut((*this).this_)).call_y(
                                *HashNodeInstructionStatisticsEntry::__get_value(__hash_node_base::<
                                    *mut HashNodeInstructionStatisticsEntry,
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
                rt::scoped!(unique_ptr_2<HashNodeInstructionStatisticsEntry, __hash_node_destructor<allocator<HashNodeInstructionStatisticsEntry>>>, h = HashTableInstructionStatisticsEntry::__construct_node_hash_tuple_tuple::<tuple_1<*const u32>, ()>((*this).this_, hash, *__args2, *__args2_2, *__args2_3));
                if (*HashTableInstructionStatisticsEntry::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableInstructionStatisticsEntry::max_load_factor_mut((*this).this_)
                {
                    HashTableInstructionStatisticsEntry::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableInstructionStatisticsEntry::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableInstructionStatisticsEntry::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableInstructionStatisticsEntry::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayWasmOpcode::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeInstructionStatisticsEntry>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*(<unique_ptr_2<
                        HashNodeInstructionStatisticsEntry,
                        __hash_node_destructor<allocator<HashNodeInstructionStatisticsEntry>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeInstructionStatisticsEntry>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeInstructionStatisticsEntry>::__ptr(<unique_ptr_2<
                        HashNodeInstructionStatisticsEntry,
                        __hash_node_destructor<allocator<HashNodeInstructionStatisticsEntry>>,
                    >>::get(
                        &raw const h
                    )
                        as *mut __hash_node_base<*mut HashNodeInstructionStatisticsEntry>);
                    // fix up __bucket_list_
                    *UniquePtrArrayWasmOpcode::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(<unique_ptr_2<
                        HashNodeInstructionStatisticsEntry,
                        __hash_node_destructor<allocator<HashNodeInstructionStatisticsEntry>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeInstructionStatisticsEntry>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayWasmOpcode::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeInstructionStatisticsEntry>::__hash(
                                    (*(<unique_ptr_2<
                                        HashNodeInstructionStatisticsEntry,
                                        __hash_node_destructor<allocator<HashNodeInstructionStatisticsEntry>>,
                                    >>::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut HashNodeInstructionStatisticsEntry>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeInstructionStatisticsEntry>::__ptr(<unique_ptr_2<
                            HashNodeInstructionStatisticsEntry,
                            __hash_node_destructor<allocator<HashNodeInstructionStatisticsEntry>>,
                        >>::get(
                            &raw const h
                        )
                            as *mut __hash_node_base<*mut HashNodeInstructionStatisticsEntry>);
                    }
                } else {
                    (*(<unique_ptr_2<
                        HashNodeInstructionStatisticsEntry,
                        __hash_node_destructor<allocator<HashNodeInstructionStatisticsEntry>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeInstructionStatisticsEntry>))
                        .__next = (*pn).__next;
                    (*pn).__next = <unique_ptr_2<
                        HashNodeInstructionStatisticsEntry,
                        __hash_node_destructor<allocator<HashNodeInstructionStatisticsEntry>>,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeInstructionStatisticsEntry>;
                }
                nd = <unique_ptr_2<
                    HashNodeInstructionStatisticsEntry,
                    __hash_node_destructor<allocator<HashNodeInstructionStatisticsEntry>>,
                >>::release(&raw mut h)
                    as *mut __hash_node_base<*mut HashNodeInstructionStatisticsEntry>;
                // increment size
                let p = HashTableInstructionStatisticsEntry::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeInstructionStatisticsEntry>::with_node(nd), inserted)
    }
}

impl __hash_table<string, HashBasicString, equal_to<string>> {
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
        equal_to::<string>::assign_move(Self::key_eq_mut(this), *Self::key_eq_mut(__u));
        (*this).__first_node.__next = (*__u).__first_node.__next;
        if *Self::size_mut(this) > 0 {
            *UniquePtrArrayStringHashNode::index(
                &raw const (*this).__bucket_list,
                __constrain_hash_2(
                    __hash_node_base::<*mut __hash_node<string, string>>::__hash((*this).__first_node.__next),
                    Self::bucket_count(this),
                ),
            ) = __hash_node_base::<*mut __hash_node<string, string>>::__ptr(&raw mut (*this).__first_node);
            (*__u).__first_node.__next = std::ptr::null_mut::<__hash_node_base<*mut __hash_node<string, string>>>();
            *Self::size_mut(__u) = 0;
        }
    }

    pub unsafe fn find_string_basic_string(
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
                    && (hash == __hash_node_base::<*mut __hash_node<string, string>>::__hash(nd)
                        || __constrain_hash_2(__hash_node_base::<*mut __hash_node<string, string>>::__hash(nd), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut __hash_node<string, string>>::__hash(nd) == hash
                        && (*Self::key_eq(this)).call(
                            __hash_node::<string, string>::__get_value(__hash_node_base::<
                                *mut __hash_node<string, string>,
                            >::__upcast(nd)),
                            __k,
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
}
