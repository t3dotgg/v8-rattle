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
    HashNodeAbstractCode, HashTableAbstractCode, __hash_const_iterator, __hash_node, ne_hash_const_iterator,
};
use crate::lib::unordered_set::{
    UnorderedSetBuiltin, UnorderedSetCodeEntryEquals, UnorderedSetI32EqualTo, UnorderedSetKeyEqualSafe,
    UnorderedSetNodeAllocator, UnorderedSetNodeZoneAllocator, UnorderedSetOpIndexZoneAllocator,
    UnorderedSetSharedFunctionInfo, UnorderedSetString16, UnorderedSetTraceStateObserver, UnorderedSetU32,
    UnorderedSetWasmCode,
};
use crate::lib::utility::{PairI32HashNodeHashConstIterator, PairU32HashNodeHashConstIterator, pair};
use crate::src::builtins::builtins::Builtin;
use crate::src::compiler::node::Node;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::copies::lib::iterator::__libcpp_erase_if_container;
use crate::src::logging::log::EnumerateCompiledFunctionsClosure;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject};
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::src::zone::zone_allocator::ZoneAllocator;
use rt::{Place as _, Ptr, Text as _};

impl UnorderedSetBuiltin {
    #[inline]
    pub unsafe fn construct_copy(&self, __u: Ptr<Self>) { self.__table.construct_copy(__u.__table.p()); }

    #[inline]
    pub unsafe fn emplace_builtin(&self, __args: Ptr<Builtin>) -> PairI32HashNodeHashConstIterator {
        PairI32HashNodeHashConstIterator::from_pair(self.__table.__emplace_unique_2(__args))
    }

    #[inline]
    pub unsafe fn count_builtin(&self, __k: Ptr<Builtin>) -> usize { self.__table.__count_unique_builtin(__k) }
}

impl UnorderedSetCodeEntryEquals {
    #[inline]
    pub unsafe fn construct_move(&self, __u: Ptr<Self>) { self.__table.construct_move(__u.__table.p()); }
}

impl UnorderedSetTraceStateObserver {
    #[inline]
    pub unsafe fn assign(&self, __u: Ptr<Self>) -> Ptr<Self> {
        self.__table.assign(__u.__table.p());
        self.p()
    }
}

impl UnorderedSetOpIndexZoneAllocator {
    #[inline]
    pub unsafe fn get_allocator(&self) -> ZoneAllocator<OpIndex> {
        ZoneAllocator::from_other(*self.__table.__node_alloc())
    }

    #[inline]
    pub unsafe fn begin(&self) -> __hash_const_iterator<Ptr<__hash_node<OpIndex, OpIndex>>> { self.__table.begin() }

    #[inline]
    pub unsafe fn end(&self) -> __hash_const_iterator<Ptr<__hash_node<OpIndex, OpIndex>>> { self.__table.end() }

    #[inline]
    pub unsafe fn clear(&self) { self.__table.clear(); }

    #[inline]
    pub unsafe fn merge(&self, __source: Ptr<Self>) {
        rt::check!(__source.get_allocator().eq(self.get_allocator()), __libcpp_verbose_abort(c"%s".as_ptr(), c"unordered_set:808: libc++ Hardening assertion __source.get_allocator() == get_allocator() failed: merging container with incompatible allocator\n".as_ptr() as *mut i8));
        self.__table.__node_handle_merge_unique(__source.__table.p());
    }

    #[inline]
    pub unsafe fn find(&self, __k: Ptr<OpIndex>) -> __hash_const_iterator<Ptr<__hash_node<OpIndex, OpIndex>>> {
        self.__table.find(__k)
    }
}

impl UnorderedSetI32EqualTo {
    #[inline]
    pub unsafe fn cend(&self) -> __hash_const_iterator<Ptr<__hash_node<i32, i32>>> { self.__table.end() }
}

impl UnorderedSetSharedFunctionInfo {
    #[inline]
    pub unsafe fn emplace_shared_function_info(
        &self,
        __args: Ptr<Tagged<SharedFunctionInfo>>,
        __args_2: Ptr<Tagged<AbstractCode>>,
    ) -> pair<__hash_const_iterator<Ptr<HashNodeAbstractCode>>, bool> {
        pair::<__hash_const_iterator<Ptr<HashNodeAbstractCode>>, bool>::from_pair(
            self.__table.__emplace_unique_abstract_code(__args, __args_2),
        )
    }

    pub unsafe fn construct_with_n(
        &self,
        __n: usize,
        __hf: Ptr<EnumerateCompiledFunctionsClosure>,
        __eql: Ptr<EqualToSharedFunctionInfo>,
    ) {
        self.m().__table = HashTableAbstractCode::with_hf(__hf, __eql);
        self.__table.__rehash_unique(__n);
    }
}

impl UnorderedSetU32 {
    #[inline]
    pub unsafe fn emplace_i32(&self, __args: Ptr<i32>) -> PairU32HashNodeHashConstIterator {
        PairU32HashNodeHashConstIterator::from_pair(self.__table.__emplace_unique_u32(__args))
    }
}

impl UnorderedSetNodeZoneAllocator {
    #[inline]
    pub unsafe fn erase_value(&self, __k: Ptr<Ptr<Node>>) -> usize { self.__table.__erase_unique(__k) }
}

impl UnorderedSetString16 {
    #[inline]
    pub unsafe fn clear_string16(&self) { self.__table.clear_2(); }
}

impl rt::Destroy for UnorderedSetI32EqualTo {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetI32EqualTo) { UnorderedSetI32EqualTo::destroy(&*this) }
}

impl rt::Destroy for UnorderedSetSharedFunctionInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetSharedFunctionInfo) { UnorderedSetSharedFunctionInfo::destroy(&*this) }
}

impl rt::Destroy for UnorderedSetTraceStateObserver {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetTraceStateObserver) { UnorderedSetTraceStateObserver::destroy(&*this) }
}

impl rt::Destroy for UnorderedSetBuiltin {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetBuiltin) { UnorderedSetBuiltin::destroy(&*this) }
}

impl rt::Destroy for UnorderedSetCodeEntryEquals {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetCodeEntryEquals) { UnorderedSetCodeEntryEquals::destroy(&*this) }
}

impl rt::Destroy for UnorderedSetKeyEqualSafe {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetKeyEqualSafe) { UnorderedSetKeyEqualSafe::destroy(&*this) }
}

impl rt::Destroy for UnorderedSetNodeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetNodeAllocator) { UnorderedSetNodeAllocator::destroy(&*this) }
}

impl rt::Destroy for UnorderedSetWasmCode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetWasmCode) { UnorderedSetWasmCode::destroy(&*this) }
}

impl rt::Destroy for UnorderedSetString16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetString16) { UnorderedSetString16::destroy_2(&*this) }
}

impl UnorderedSetKeyEqualSafe {
    #[inline]
    pub unsafe fn insert_copy_with_last_heap_object(
        &self,
        __first: __hash_const_iterator<Ptr<__hash_node<TaggedHeapObject, TaggedHeapObject>>>,
        __last: __hash_const_iterator<Ptr<__hash_node<TaggedHeapObject, TaggedHeapObject>>>,
    ) {
        while ne_hash_const_iterator(__first, __last) {
            self.__table.__emplace_unique::<Ptr<TaggedHeapObject>, TaggedHeapObject>(__first.deref());
            __first.inc();
        }
    }
}

#[inline]
pub unsafe fn erase_if(__c: Ptr<UnorderedSetWasmCode>, __pred: impl Fn(Ptr<WasmCode>) -> bool + Copy) -> usize {
    __libcpp_erase_if_container(__c, __pred)
}
