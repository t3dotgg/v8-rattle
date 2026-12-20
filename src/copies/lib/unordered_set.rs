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
use crate::lib::functional::{EqualToSharedFunctionInfo, __hash_impl, __hash_impl_2, equal_to};
use crate::lib::hash_table::{
    HashConstIteratorSourceTextModule, HashConstIteratorWasmWrapperHandle, HashNodeAbstractCode, HashTableAbstractCode,
    HashTableI32I32, HashTableNodeNodeZoneAllocator, HashTableOpIndexOpIndexZoneAllocator, HashTableSourceTextModule,
    HashTableStringStringHandleHash, HashTableTraceStateObserver, HashTableU32, HashTableWasmCode,
    HashTableWasmWrapperHandleSharedPtrWasmWrapperHandle, HashTableZoneAllocator, __hash_const_iterator, __hash_node,
    __hash_table, ne_hash_const_iterator,
};
use crate::lib::memory::shared_ptr;
use crate::lib::string::{HashBasicString, string};
use crate::lib::unordered_set::{
    UnorderedSetCodeEntryEquals, UnorderedSetCompilationDependencyEqual, UnorderedSetHeapObject,
    UnorderedSetI32EqualTo, UnorderedSetKeyEqualSafe, UnorderedSetNodeAllocator, UnorderedSetNodeZoneAllocator,
    UnorderedSetOpIndexZoneAllocator, UnorderedSetSharedFunctionInfo, UnorderedSetSourceTextModule, UnorderedSetString,
    UnorderedSetString16, UnorderedSetStringHandleEqual, UnorderedSetTraceStateObserver, UnorderedSetU32,
    UnorderedSetWasmCode, UnorderedSetWasmWrapperHandle,
};
use crate::lib::utility::{
    PairCodeEntryHashConstIterator, PairCompilationDependencyHashConstIteratorBool, PairHeapObjectHashConstIterator,
    PairString16HashNodeHashConstIterator, PairStringHashNodeHashConstIterator, PairU32HashNodeHashConstIterator, pair,
};
use crate::src::builtins::builtins::Builtin;
use crate::src::compiler::compilation_dependencies::{
    CompilationDependency, CompilationDependencyEqual, CompilationDependencyHash,
};
use crate::src::compiler::node::Node;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::copies::lib::iterator::__libcpp_erase_if_container;
use crate::src::handles::handles::Handle;
use crate::src::inspector::string_16::{HashString16, String16};
use crate::src::logging::log::EnumerateCompiledFunctionsClosure;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::objects::{KeyEqualSafe, ObjectHasher};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject};
use crate::src::profiler::profile_generator::{CodeEntry, CodeEntryEquals, CodeEntryHasher};
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperHandle;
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
    pub unsafe fn erase_value_i32(this: *mut Self, __k: *const i32) -> usize {
        HashTableI32I32::__erase_unique_i32(&raw mut (*this).__table, __k)
    }

    #[inline]
    pub unsafe fn count_builtin(this: *const Self, __k: *const Builtin) -> usize {
        HashTableI32I32::__count_unique_2::<__hash_impl_2<Builtin>>(&raw const (*this).__table, __k)
    }
}

impl UnorderedSetCodeEntryEquals {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, __u: *mut Self) {
        __hash_table::construct_move(&raw mut (*this).__table, &raw mut (*__u).__table);
    }

    #[inline]
    pub unsafe fn insert_copy_code_entry(
        this: *mut Self,
        __x: *const *mut CodeEntry,
    ) -> PairCodeEntryHashConstIterator {
        PairCodeEntryHashConstIterator::from_pair(
            <__hash_table<*mut CodeEntry, CodeEntryHasher, CodeEntryEquals>>::__emplace_unique_code_entry(
                &raw mut (*this).__table,
                __x,
            ),
        )
    }

    #[inline]
    pub unsafe fn find_mut_code_entry(
        this: *mut Self,
        __k: *const *mut CodeEntry,
    ) -> __hash_const_iterator<*mut __hash_node<*mut CodeEntry, *mut CodeEntry>> {
        __hash_const_iterator::from___hash_node(
            <__hash_table<*mut CodeEntry, CodeEntryHasher, CodeEntryEquals>>::find_mut_code_entry(
                &raw mut (*this).__table,
                __k,
            ),
        )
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
        ZoneAllocator::from_other(*HashTableOpIndexOpIndexZoneAllocator::__node_alloc(&raw const (*this).__table))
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

impl UnorderedSetWasmCode {
    #[inline]
    pub unsafe fn size_wasm_code(this: *const Self) -> usize { HashTableWasmCode::size(&raw const (*this).__table) }
}

impl UnorderedSetSharedFunctionInfo {
    #[inline]
    pub unsafe fn emplace(
        this: *mut Self,
        __args: *mut Tagged<SharedFunctionInfo>,
        __args_2: *mut Tagged<AbstractCode>,
    ) -> pair<__hash_const_iterator<*mut HashNodeAbstractCode>, bool> {
        pair::<__hash_const_iterator<*mut HashNodeAbstractCode>, bool>::from_pair(
            HashTableAbstractCode::__emplace_unique_abstract_code(&raw mut (*this).__table, __args, __args_2),
        )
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
    pub unsafe fn emplace(this: *mut Self, __args: *mut i32) -> PairU32HashNodeHashConstIterator {
        PairU32HashNodeHashConstIterator::from_pair(HashTableU32::__emplace_unique_u32(
            &raw mut (*this).__table,
            __args,
        ))
    }

    #[inline]
    pub unsafe fn contains_u32(this: *const Self, __k: *const u32) -> bool {
        ne_hash_const_iterator(Self::find::<__hash_impl<u32>>(this, __k), Self::end(this))
    }
}

impl UnorderedSetKeyEqualSafe {
    #[inline]
    pub unsafe fn emplace(this: *mut Self, __args: *mut TaggedHeapObject) -> PairHeapObjectHashConstIterator {
        PairHeapObjectHashConstIterator::from_pair(
            <__hash_table<TaggedHeapObject, ObjectHasher, KeyEqualSafe>>::__emplace_unique_heap_object_ref(
                &raw mut (*this).__table,
                __args,
            ),
        )
    }

    #[inline]
    pub unsafe fn insert_copy_heap_object(
        this: *mut Self,
        __x: *const TaggedHeapObject,
    ) -> PairHeapObjectHashConstIterator {
        PairHeapObjectHashConstIterator::from_pair(
            <__hash_table<TaggedHeapObject, ObjectHasher, KeyEqualSafe>>::__emplace_unique_heap_object_tagged(
                &raw mut (*this).__table,
                __x,
            ),
        )
    }

    #[inline]
    pub unsafe fn erase_value(this: *mut Self, __k: *const TaggedHeapObject) -> usize {
        <__hash_table<TaggedHeapObject, ObjectHasher, KeyEqualSafe>>::__erase_unique_heap_object(
            &raw mut (*this).__table,
            __k,
        )
    }

    #[inline]
    pub unsafe fn find_mut_heap_object(
        this: *mut Self,
        __k: *const TaggedHeapObject,
    ) -> __hash_const_iterator<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>> {
        __hash_const_iterator::from___hash_node(
            <__hash_table<TaggedHeapObject, ObjectHasher, KeyEqualSafe>>::find_mut_heap_object(
                &raw mut (*this).__table,
                __k,
            ),
        )
    }

    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const TaggedHeapObject) -> usize {
        <__hash_table<TaggedHeapObject, ObjectHasher, KeyEqualSafe>>::__count_unique_heap_object(
            &raw const (*this).__table,
            __k,
        )
    }

    #[inline]
    pub unsafe fn insert_copy_with_last(
        this: *mut Self,
        mut __first: __hash_const_iterator<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>,
        __last: __hash_const_iterator<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>,
    ) {
        while ne_hash_const_iterator(__first, __last) {
            <__hash_table<TaggedHeapObject, ObjectHasher, KeyEqualSafe>>::__emplace_unique_heap_object_tagged(
                &raw mut (*this).__table,
                __first.deref(),
            );
            __hash_const_iterator::inc(&raw mut __first);
        }
    }
}

impl UnorderedSetWasmWrapperHandle {
    #[inline]
    pub unsafe fn insert_wasm_wrapper_handle(
        this: *mut Self,
        __x: *mut shared_ptr<WasmWrapperHandle>,
    ) -> pair<HashConstIteratorWasmWrapperHandle, bool> {
        pair::<HashConstIteratorWasmWrapperHandle, bool>::from_pair(
            HashTableWasmWrapperHandleSharedPtrWasmWrapperHandle::__emplace_unique_wasm_wrapper_handle(
                &raw mut (*this).__table,
                __x,
            ),
        )
    }
}

impl UnorderedSetCompilationDependencyEqual {
    #[inline]
    pub unsafe fn insert_copy(
        this: *mut Self,
        __x: *const *const CompilationDependency,
    ) -> PairCompilationDependencyHashConstIteratorBool {
        PairCompilationDependencyHashConstIteratorBool::from_pair(HashTableZoneAllocator::<
            *const CompilationDependency,
            CompilationDependencyHash,
            CompilationDependencyEqual,
            *const CompilationDependency,
        >::__emplace_unique(
            &raw mut (*this).__table, __x
        ))
    }
}

impl UnorderedSetString {
    #[inline]
    pub unsafe fn insert_copy_string(this: *mut Self, __x: *const string) -> PairStringHashNodeHashConstIterator {
        PairStringHashNodeHashConstIterator::from_pair(
            <__hash_table<string, HashBasicString, equal_to<string>>>::__emplace_unique_string_basic_string(
                &raw mut (*this).__table,
                __x,
            ),
        )
    }
}

impl UnorderedSetHeapObject {
    #[inline]
    pub unsafe fn insert_copy_heap_object(
        this: *mut Self,
        __x: *const TaggedHeapObject,
    ) -> PairHeapObjectHashConstIterator {
        PairHeapObjectHashConstIterator::from_pair(<__hash_table<
            TaggedHeapObject,
            ObjectHasher,
            equal_to<TaggedHeapObject>,
        >>::__emplace_unique_heap_object(
            &raw mut (*this).__table, __x
        ))
    }

    #[inline]
    pub unsafe fn find(
        this: *const Self,
        __k: *const TaggedHeapObject,
    ) -> __hash_const_iterator<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>> {
        <__hash_table<TaggedHeapObject, ObjectHasher, equal_to<TaggedHeapObject>>>::find_heap_object(
            &raw const (*this).__table,
            __k,
        )
    }

    #[inline]
    pub unsafe fn contains_heap_object(this: *const Self, __k: *const TaggedHeapObject) -> bool {
        ne_hash_const_iterator(Self::find(this, __k), Self::end(this))
    }
}

impl UnorderedSetSourceTextModule {
    #[inline]
    pub unsafe fn insert_copy(
        this: *mut Self,
        __x: *const Tagged<SourceTextModule>,
    ) -> pair<HashConstIteratorSourceTextModule, bool> {
        pair::<HashConstIteratorSourceTextModule, bool>::from_pair(HashTableSourceTextModule::__emplace_unique(
            &raw mut (*this).__table,
            __x,
        ))
    }
}

impl UnorderedSetString16 {
    #[inline]
    pub unsafe fn insert_copy_string16(this: *mut Self, __x: *const String16) -> PairString16HashNodeHashConstIterator {
        PairString16HashNodeHashConstIterator::from_pair(
            <__hash_table<String16, HashString16, equal_to<String16>>>::__emplace_unique_4::<
                *const String16,
                *const String16,
                String16,
            >(&raw mut (*this).__table, __x),
        )
    }

    #[inline]
    pub unsafe fn find_mut_string16(
        this: *mut Self,
        __k: *const String16,
    ) -> __hash_const_iterator<*mut __hash_node<String16, String16>> {
        __hash_const_iterator::from___hash_node(__hash_table::find_mut_2(&raw mut (*this).__table, __k))
    }

    #[inline]
    pub unsafe fn count_string16(this: *const Self, __k: *const String16) -> usize {
        __hash_table::__count_unique_string16(&raw const (*this).__table, __k)
    }
}

impl UnorderedSetNodeZoneAllocator {
    #[inline]
    pub unsafe fn find_mut_node(
        this: *mut Self,
        __k: *const *mut Node,
    ) -> __hash_const_iterator<*mut __hash_node<*mut Node, *mut Node>> {
        __hash_const_iterator::from___hash_node(HashTableNodeNodeZoneAllocator::find_mut_node(
            &raw mut (*this).__table,
            __k,
        ))
    }
}

impl UnorderedSetStringHandleEqual {
    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const Handle<String>) -> usize {
        HashTableStringStringHandleHash::__count_unique(&raw const (*this).__table, __k)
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

#[inline]
pub unsafe fn erase_if(__c: *mut UnorderedSetWasmCode, __pred: impl Fn(*mut WasmCode) -> bool + Copy) -> usize {
    __libcpp_erase_if_container(__c, __pred)
}
