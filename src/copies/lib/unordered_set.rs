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
use crate::lib::functional::EqualToSharedFunctionInfo;
use crate::lib::hash_table::{
    HashNodeAbstractCode, HashTableAbstractCode, HashTableI32I32, HashTableOpIndexOpIndexZoneAllocator,
    HashTableTraceStateObserver, HashTableU32, __hash_const_iterator, __hash_iterator, __hash_node, __hash_table,
    ne_hash_const_iterator,
};
use crate::lib::unordered_set::{
    UnorderedSetCodeEntryEquals, UnorderedSetI32EqualTo, UnorderedSetKeyEqualSafe, UnorderedSetNodeAllocator,
    UnorderedSetOpIndexZoneAllocator, UnorderedSetSharedFunctionInfo, UnorderedSetString16,
    UnorderedSetTraceStateObserver, UnorderedSetU32, UnorderedSetWasmCode,
};
use crate::lib::utility::{PairI32HashNodeHashConstIterator, PairU32HashNodeHashConstIterator, pair};
use crate::src::builtins::builtins::Builtin;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::copies::lib::iterator::__libcpp_erase_if_container;
use crate::src::logging::log::EnumerateCompiledFunctionsClosure;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::objects::{KeyEqualSafe, ObjectHasher};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject};
use crate::src::profiler::profile_generator::{CodeEntry, CodeEntryEquals, CodeEntryHasher};
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::src::zone::zone_allocator::ZoneAllocator;

impl UnorderedSetI32EqualTo {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, __u: *const Self) {
        HashTableI32I32::construct_copy(&raw mut (*this).__table, &raw const (*__u).__table);
    }

    #[inline]
    pub unsafe fn cend(this: *const Self) -> __hash_const_iterator<*mut __hash_node<i32, i32>> {
        HashTableI32I32::end(&raw const (*this).__table)
    }

    #[inline]
    pub unsafe fn emplace_builtin(this: *mut Self, __args: *mut Builtin) -> PairI32HashNodeHashConstIterator {
        PairI32HashNodeHashConstIterator::from_pair::<__hash_iterator<*mut __hash_node<i32, i32>>>(
            HashTableI32I32::__emplace_unique_builtin_ref(&raw mut (*this).__table, __args),
        )
    }

    #[inline]
    pub unsafe fn insert_copy_builtin(this: *mut Self, __x: *const Builtin) -> PairI32HashNodeHashConstIterator {
        PairI32HashNodeHashConstIterator::from_pair::<__hash_iterator<*mut __hash_node<i32, i32>>>(
            HashTableI32I32::__emplace_unique_builtin(&raw mut (*this).__table, __x),
        )
    }

    #[inline]
    pub unsafe fn count_builtin(this: *const Self, __k: *const Builtin) -> usize {
        HashTableI32I32::__count_unique_builtin_builtin(&raw const (*this).__table, __k)
    }
}

impl UnorderedSetCodeEntryEquals {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, __u: *mut Self) {
        <__hash_table<*mut CodeEntry, CodeEntryHasher, CodeEntryEquals>>::construct_move(
            &raw mut (*this).__table,
            &raw mut (*__u).__table,
        );
    }
}

impl UnorderedSetTraceStateObserver {
    #[inline]
    pub unsafe fn assign(this: *mut Self, __u: *const Self) -> *mut Self {
        HashTableTraceStateObserver::assign(&raw mut (*this).__table, &raw const (*__u).__table);
        this
    }
}

impl UnorderedSetOpIndexZoneAllocator {
    #[inline]
    pub unsafe fn get_allocator(this: *const Self) -> ZoneAllocator<OpIndex> {
        ZoneAllocator::<OpIndex>::from_other::<__hash_node<OpIndex, OpIndex>>(
            *HashTableOpIndexOpIndexZoneAllocator::__node_alloc(&raw const (*this).__table),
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
    ) -> pair<__hash_const_iterator<*mut HashNodeAbstractCode>, bool> {
        pair::<__hash_const_iterator<*mut HashNodeAbstractCode>, bool>::from_pair::<
            __hash_iterator<*mut HashNodeAbstractCode>,
        >(HashTableAbstractCode::__emplace_unique_abstract_code(&raw mut (*this).__table, __args, __args_2))
    }

    pub unsafe fn construct_with_n(
        this: *mut Self,
        __n: usize,
        __hf: *const EnumerateCompiledFunctionsClosure,
        __eql: *const EqualToSharedFunctionInfo,
    ) {
        (*this).__table = HashTableAbstractCode::with_hf(__hf, __eql);
        HashTableAbstractCode::__rehash_unique(&raw mut (*this).__table, __n);
    }
}

impl UnorderedSetU32 {
    #[inline]
    pub unsafe fn emplace_i32(this: *mut Self, __args: *mut i32) -> PairU32HashNodeHashConstIterator {
        PairU32HashNodeHashConstIterator::from_pair::<__hash_iterator<*mut __hash_node<u32, u32>>>(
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

impl rt::Destroy for UnorderedSetNodeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetNodeAllocator) { UnorderedSetNodeAllocator::destroy(this) }
}

impl rt::Destroy for UnorderedSetWasmCode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetWasmCode) { UnorderedSetWasmCode::destroy(this) }
}

impl rt::Destroy for UnorderedSetString16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetString16) { UnorderedSetString16::destroy_2(this) }
}

impl UnorderedSetKeyEqualSafe {
    #[inline]
    pub unsafe fn insert_copy_with_last_heap_object(
        this: *mut Self,
        mut __first: __hash_const_iterator<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>,
        __last: __hash_const_iterator<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>,
    ) {
        while ne_hash_const_iterator::<TaggedHeapObject, TaggedHeapObject>(__first, __last) {
            <__hash_table<TaggedHeapObject, ObjectHasher, KeyEqualSafe>>::__emplace_unique::<TaggedHeapObject>(
                &raw mut (*this).__table,
                __first.deref(),
            );
            __hash_const_iterator::<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>::inc(&raw mut __first);
        }
    }
}

#[inline]
pub unsafe fn erase_if(__c: *mut UnorderedSetWasmCode, __pred: impl Fn(*mut WasmCode) -> bool + Copy) -> usize {
    __libcpp_erase_if_container(__c, __pred)
}
