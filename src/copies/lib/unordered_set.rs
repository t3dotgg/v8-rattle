// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/unordered_set

use crate::imports::__libcpp_verbose_abort;
use crate::lib::functional::equal_to;
use crate::lib::hash_table::{
    HashConstIteratorHeapObjectTaggedHashNodePtr, HashConstIteratorI32HashNodePtr, HashConstIteratorSharedFunctionInfo,
    HashConstIteratorU32HashNodePtr, HashIteratorI32HashNodePtr, HashIteratorSharedFunctionInfo,
    HashIteratorU32HashNodePtr, HashTableAbstractCode, HashTableCodeEntry, HashTableHeapObjectTaggedKeyEqualSafe,
    HashTableI32I32Allocator, HashTableOpIndexOpIndexZoneAllocator, HashTableTraceStateObserver, HashTableU32,
    __hash_node, ne_hash_const_iterator,
};
use crate::lib::unordered_set::{
    UnorderedSetCodeEntryEquals, UnorderedSetI32EqualTo, UnorderedSetKeyEqualSafe, UnorderedSetNodeNodePtrAllocator,
    UnorderedSetOpIndexOpIndexZoneAllocator, UnorderedSetSharedFunctionInfo, UnorderedSetString16,
    UnorderedSetTraceStateObserver, UnorderedSetU32, UnorderedSetWasmCode,
};
use crate::lib::utility::{PairSharedFunctionInfoTagged, pair};
use crate::src::builtins::builtins::Builtin;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::copies::lib::iterator::__libcpp_erase_if_container;
use crate::src::logging::log::EnumerateCompiledFunctionsClosure;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject};
use crate::src::wasm::wasm_engine::FreeNativeModuleClosure;
use crate::src::zone::zone_allocator::ZoneAllocator;

impl UnorderedSetI32EqualTo {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, __u: *const Self) {
        HashTableI32I32Allocator::construct_copy(&raw mut (*this).__table, &raw const (*__u).__table);
    }

    #[inline]
    pub unsafe fn cend(this: *const Self) -> HashConstIteratorI32HashNodePtr {
        HashTableI32I32Allocator::end_const(&raw const (*this).__table)
    }

    #[inline]
    pub unsafe fn emplace_builtin(
        this: *mut Self,
        __args: *mut Builtin,
    ) -> pair<HashConstIteratorI32HashNodePtr, bool> {
        pair::<HashConstIteratorI32HashNodePtr, bool>::from_pair_move::<HashIteratorI32HashNodePtr>(
            HashTableI32I32Allocator::__emplace_unique_builtin_builtin_ref(&raw mut (*this).__table, __args),
        )
    }

    #[inline]
    pub unsafe fn insert_x_builtin(
        this: *mut Self,
        __x: *const Builtin,
    ) -> pair<HashConstIteratorI32HashNodePtr, bool> {
        pair::<HashConstIteratorI32HashNodePtr, bool>::from_pair_move::<HashIteratorI32HashNodePtr>(
            HashTableI32I32Allocator::__emplace_unique_builtin_builtin(&raw mut (*this).__table, __x),
        )
    }

    #[inline]
    pub unsafe fn count_builtin(this: *const Self, __k: *const Builtin) -> usize {
        HashTableI32I32Allocator::__count_unique_builtin_builtin(&raw const (*this).__table, __k)
    }
}

impl UnorderedSetCodeEntryEquals {
    #[inline]
    pub unsafe fn construct_move_code_entry(this: *mut Self, __u: *mut Self) {
        HashTableCodeEntry::construct_move(&raw mut (*this).__table, &raw mut (*__u).__table);
    }
}

impl UnorderedSetTraceStateObserver {
    #[inline]
    pub unsafe fn assign(this: *mut Self, __u: *const Self) -> *mut Self {
        HashTableTraceStateObserver::assign(&raw mut (*this).__table, &raw const (*__u).__table);
        this
    }
}

impl UnorderedSetOpIndexOpIndexZoneAllocator {
    #[inline]
    pub unsafe fn get_allocator(this: *const Self) -> ZoneAllocator<OpIndex> {
        ZoneAllocator::<OpIndex>::from_other::<__hash_node<OpIndex, OpIndex>>(
            *HashTableOpIndexOpIndexZoneAllocator::__node_alloc_const(&raw const (*this).__table),
        )
    }

    #[inline]
    pub unsafe fn merge(this: *mut Self, __source: *mut Self) {
        rt::check!(Self::get_allocator(__source).eq(Self::get_allocator(this)), __libcpp_verbose_abort(c"%s".as_ptr(), c"unordered_set:808: libc++ Hardening assertion __source.get_allocator() == get_allocator() failed: merging container with incompatible allocator\n".as_ptr()));
        HashTableOpIndexOpIndexZoneAllocator::__node_handle_merge_unique(
            &raw mut (*this).__table,
            &raw mut (*__source).__table,
        );
    }
}

impl UnorderedSetSharedFunctionInfo {
    #[inline]
    pub unsafe fn emplace_shared_function_info(
        this: *mut Self,
        __args: *mut Tagged<SharedFunctionInfo>,
        __args_2: *mut Tagged<AbstractCode>,
    ) -> pair<HashConstIteratorSharedFunctionInfo, bool> {
        pair::<HashConstIteratorSharedFunctionInfo, bool>::from_pair_move::<HashIteratorSharedFunctionInfo>(
            HashTableAbstractCode::__emplace_unique_3::<
                Tagged<SharedFunctionInfo>,
                *mut Tagged<SharedFunctionInfo>,
                *mut Tagged<AbstractCode>,
            >(&raw mut (*this).__table, __args, __args_2),
        )
    }

    pub unsafe fn construct_with_n(
        this: *mut Self,
        __n: usize,
        __hf: *const EnumerateCompiledFunctionsClosure,
        __eql: *const equal_to<PairSharedFunctionInfoTagged>,
    ) {
        (*this).__table = HashTableAbstractCode::with_hf(__hf, __eql);
        HashTableAbstractCode::__rehash_unique(&raw mut (*this).__table, __n);
    }
}

impl UnorderedSetU32 {
    #[inline]
    pub unsafe fn emplace_i32(this: *mut Self, __args: *mut i32) -> pair<HashConstIteratorU32HashNodePtr, bool> {
        pair::<HashConstIteratorU32HashNodePtr, bool>::from_pair_move::<HashIteratorU32HashNodePtr>(
            HashTableU32::__emplace_unique_u32_i32(&raw mut (*this).__table, __args),
        )
    }
}

impl rt::Destroy for UnorderedSetI32EqualTo {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetI32EqualTo) { UnorderedSetI32EqualTo::destroy(this) }
}

impl rt::Destroy for UnorderedSetSharedFunctionInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetSharedFunctionInfo) { UnorderedSetSharedFunctionInfo::destroy(this) }
}

impl rt::Destroy for UnorderedSetTraceStateObserver {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetTraceStateObserver) { UnorderedSetTraceStateObserver::destroy(this) }
}

impl rt::Destroy for UnorderedSetCodeEntryEquals {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetCodeEntryEquals) { UnorderedSetCodeEntryEquals::destroy(this) }
}

impl rt::Destroy for UnorderedSetKeyEqualSafe {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetKeyEqualSafe) { UnorderedSetKeyEqualSafe::destroy(this) }
}

impl rt::Destroy for UnorderedSetNodeNodePtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetNodeNodePtrAllocator) { UnorderedSetNodeNodePtrAllocator::destroy(this) }
}

impl rt::Destroy for UnorderedSetWasmCode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetWasmCode) { UnorderedSetWasmCode::destroy(this) }
}

impl rt::Destroy for UnorderedSetString16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetString16) { UnorderedSetString16::destroy_3(this) }
}

impl UnorderedSetKeyEqualSafe {
    #[inline]
    pub unsafe fn insert_first_heap_object(
        this: *mut Self,
        mut __first: HashConstIteratorHeapObjectTaggedHashNodePtr,
        __last: HashConstIteratorHeapObjectTaggedHashNodePtr,
    ) {
        while ne_hash_const_iterator::<TaggedHeapObject, TaggedHeapObject>(__first, __last) {
            HashTableHeapObjectTaggedKeyEqualSafe::__emplace_unique::<
                *const TaggedHeapObject,
                *const TaggedHeapObject,
                TaggedHeapObject,
            >(&raw mut (*this).__table, __first.deref());
            HashConstIteratorHeapObjectTaggedHashNodePtr::inc(&raw mut __first);
        }
    }
}

#[inline]
pub unsafe fn erase_if(__c: *mut UnorderedSetWasmCode, mut __pred: FreeNativeModuleClosure) -> usize {
    __libcpp_erase_if_container(__c, &raw mut __pred)
}
