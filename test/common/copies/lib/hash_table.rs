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
    BucketListDeallocatorString, HashNodeI8CharTraits, HashNodeInstructionStatisticsEntry,
    HashTableEmplaceUniqueClosureWasmOpcode, HashTableEmplaceUniqueClosureWasmOpcode_2, HashTableI8CharTraits,
    HashTableInstructionStatisticsEntry, __constrain_hash_2, __hash_const_iterator, __hash_iterator, __hash_node_base,
    __is_hash_power2_2,
};
use crate::lib::math::ceil_2;
use crate::lib::memory::{
    UniquePtrStringHashNodePtrHashNodeBasePtrArray, UniquePtrWasmOpcodeHashValueTypeHashNode,
    UniquePtrWasmOpcodeHashValueTypeHashNodePtrHashNodeBasePtrArray,
};
use crate::lib::string::{HashString, __string_hash, basic_string};
use crate::lib::tuple::{tuple, tuple_5};
use crate::lib::type_traits::integral_constant;
use crate::lib::utility::{PairWasmOpcode, piecewise_construct_t};
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::common::copies::lib::utility::__try_key_extraction;

impl HashTableInstructionStatisticsEntry {
    #[inline]
    pub unsafe fn __emplace_unique_wasm_opcode(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple<*const u32>,
        __args_3: *mut tuple_5,
    ) -> PairWasmOpcode {
        __try_key_extraction(
            HashTableEmplaceUniqueClosureWasmOpcode { this_: this, _of: std::marker::PhantomData },
            HashTableEmplaceUniqueClosureWasmOpcode_2 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl HashTableEmplaceUniqueClosureWasmOpcode {
    #[inline]
    pub unsafe fn call_wasm_opcode(
        this: *const Self,
        __key: *const WasmOpcode,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut tuple<*const u32>,
        __args2_4: *mut tuple_5,
    ) -> PairWasmOpcode {
        let hash = (*HashTableInstructionStatisticsEntry::hash_function((*this).this_)).call_x_wasm_opcode(*__key);
        let mut bc = HashTableInstructionStatisticsEntry::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeInstructionStatisticsEntry>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrWasmOpcodeHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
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
                            && (*HashTableInstructionStatisticsEntry::key_eq((*this).this_)).call_y_pair_3(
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
                rt::scoped!(
                    UniquePtrWasmOpcodeHashValueTypeHashNode,
                    h = HashTableInstructionStatisticsEntry::__construct_node_hash_tuple_tuple::<*const WasmOpcode>(
                        (*this).this_,
                        hash,
                        *__args2,
                        *__args2_3,
                        *__args2_4
                    )
                );
                if (*HashTableInstructionStatisticsEntry::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableInstructionStatisticsEntry::max_load_factor((*this).this_)
                {
                    HashTableInstructionStatisticsEntry::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableInstructionStatisticsEntry::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableInstructionStatisticsEntry::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableInstructionStatisticsEntry::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrWasmOpcodeHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeInstructionStatisticsEntry>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*(UniquePtrWasmOpcodeHashValueTypeHashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeInstructionStatisticsEntry>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeInstructionStatisticsEntry>::__ptr(
                        UniquePtrWasmOpcodeHashValueTypeHashNode::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeInstructionStatisticsEntry>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrWasmOpcodeHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(UniquePtrWasmOpcodeHashValueTypeHashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeInstructionStatisticsEntry>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrWasmOpcodeHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeInstructionStatisticsEntry>::__hash(
                                    (*(UniquePtrWasmOpcodeHashValueTypeHashNode::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut HashNodeInstructionStatisticsEntry>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeInstructionStatisticsEntry>::__ptr(
                            UniquePtrWasmOpcodeHashValueTypeHashNode::get(&raw const h)
                                as *mut __hash_node_base<*mut HashNodeInstructionStatisticsEntry>,
                        );
                    }
                } else {
                    (*(UniquePtrWasmOpcodeHashValueTypeHashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeInstructionStatisticsEntry>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrWasmOpcodeHashValueTypeHashNode::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeInstructionStatisticsEntry>;
                }
                nd = UniquePtrWasmOpcodeHashValueTypeHashNode::release(&raw mut h)
                    as *mut __hash_node_base<*mut HashNodeInstructionStatisticsEntry>;
                // increment size
                let p = HashTableInstructionStatisticsEntry::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairWasmOpcode::with_u1(__hash_iterator::<*mut HashNodeInstructionStatisticsEntry>::with_node(nd), inserted)
    }
}

impl HashTableI8CharTraits {
    pub unsafe fn __move_assign_string(this: *mut Self, __u: *mut Self, p2: integral_constant<bool>) {
        Self::clear(this);
        UniquePtrStringHashNodePtrHashNodeBasePtrArray::reset_with_ptr(
            &raw mut (*this).__bucket_list,
            UniquePtrStringHashNodePtrHashNodeBasePtrArray::release(&raw mut (*__u).__bucket_list),
        );
        *BucketListDeallocatorString::size(UniquePtrStringHashNodePtrHashNodeBasePtrArray::get_deleter(
            &raw mut (*this).__bucket_list,
        )) = *BucketListDeallocatorString::size(UniquePtrStringHashNodePtrHashNodeBasePtrArray::get_deleter(
            &raw mut (*__u).__bucket_list,
        ));
        *BucketListDeallocatorString::size(UniquePtrStringHashNodePtrHashNodeBasePtrArray::get_deleter(
            &raw mut (*__u).__bucket_list,
        )) = 0;
        Self::__move_assign_alloc(this, __u);
        *Self::size(this) = *Self::size(__u);
        HashString::assign_move(Self::hash_function(this), *Self::hash_function(__u));
        *Self::max_load_factor(this) = *Self::max_load_factor(__u);
        equal_to::<basic_string<i8>>::assign_move(Self::key_eq(this), *Self::key_eq(__u));
        (*this).__first_node.__next = (*__u).__first_node.__next;
        if *Self::size(this) > 0 {
            *UniquePtrStringHashNodePtrHashNodeBasePtrArray::index(
                &raw const (*this).__bucket_list,
                __constrain_hash_2(
                    __hash_node_base::<*mut HashNodeI8CharTraits>::__hash((*this).__first_node.__next),
                    Self::bucket_count(this),
                ),
            ) = __hash_node_base::<*mut HashNodeI8CharTraits>::__ptr(&raw mut (*this).__first_node);
            (*__u).__first_node.__next = std::ptr::null_mut::<__hash_node_base<*mut HashNodeI8CharTraits>>();
            *Self::size(__u) = 0;
        }
    }

    pub unsafe fn find_const_string_basic_string_2(
        this: *const Self,
        __k: *const basic_string<i8>,
    ) -> __hash_const_iterator<*mut HashNodeI8CharTraits> {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size_const(this) != 0 {
            let hash = (*(Self::hash_function_const(this) as *const __string_hash)).call(__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd =
                *UniquePtrStringHashNodePtrHashNodeBasePtrArray::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == __hash_node_base::<*mut HashNodeI8CharTraits>::__hash(nd)
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeI8CharTraits>::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::<*mut HashNodeI8CharTraits>::__hash(nd) == hash
                        && (*Self::key_eq_const(this)).call_string(
                            HashNodeI8CharTraits::__get_value(__hash_node_base::<*mut HashNodeI8CharTraits>::__upcast(
                                nd,
                            )),
                            __k,
                        )
                    {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_const(this)
    }
}
