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
use crate::imports::__libcpp_verbose_abort;
use crate::include::v8_platform::TraceStateObserver;
use crate::lib::memory;
use crate::lib::algorithm::fill_n_hash_node_ptr___hash_node_base_ptr_ptr;
use crate::lib::functional::{EqualToSharedFunctionInfo, equal_to, hash};
use crate::lib::hash_table::{
    BucketListDeallocatorHashNodePtrHashNodeBasePtr, BucketListDeallocatorI32HashNode, CopyConstructClosureValueNode,
    HashConstIteratorString, HashIteratorHeapObject, HashIteratorModule, HashIteratorSourceTextModule,
    HashIteratorString, HashNodeAbstractCode, HashNodeBaseHeapObject, HashNodeBaseModule, HashNodeBaseSourceTextModule,
    HashNodeBaseString, HashNodeConstant, HashNodeCpuProfiler, HashNodeModuleTypeIndex, HashNodeNativeContextTagInfo,
    HashNodeNodeI32Pair, HashNodeNodeIsizePair, HashNodeNodeValueNode, HashNodeObjectString,
    HashNodeOpIndexSnapshotTableKey, HashNodeProcessedFeedback, HashNodeProfileNode, HashNodePropertyAccessInfo,
    HashNodePropertyPreview, HashNodeScriptData, HashNodeU32JSDispatchHandle, HashNodeUsizePtr, HashNodeV8DebuggerId,
    HashNodeVariableTrackerState, HashNodeVirtualObject, HashNodeVoidUsize,
    HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey, HashTableAbstractCode, HashTableCharacterRange,
    HashTableCodeToLogPerModule, HashTableConstant, HashTableCpuProfiler, HashTableEmplaceUniqueClosureAbstractCode,
    HashTableEmplaceUniqueClosureCodeEntry, HashTableEmplaceUniqueClosureCodeEntryAndPosition,
    HashTableEmplaceUniqueClosureCompilationDependency, HashTableEmplaceUniqueClosureDebugSideTable,
    HashTableEmplaceUniqueClosureHeapObjectHandle, HashTableEmplaceUniqueClosureHeapObjectTaggedHeapObject,
    HashTableEmplaceUniqueClosureI32HashValueTypeV8DebuggerId, HashTableEmplaceUniqueClosureI32MoveIsolate,
    HashTableEmplaceUniqueClosureI32PairTuple, HashTableEmplaceUniqueClosureIsizePair,
    HashTableEmplaceUniqueClosureJSDispatchHandleU32, HashTableEmplaceUniqueClosureMemoryChunk,
    HashTableEmplaceUniqueClosureModuleTypeIndex, HashTableEmplaceUniqueClosureNativeContextTagInfoJSPrototype,
    HashTableEmplaceUniqueClosureNodeNodeHashCode, HashTableEmplaceUniqueClosureObject,
    HashTableEmplaceUniqueClosureOpIndexZoneAllocator, HashTableEmplaceUniqueClosurePropertyAccessTarget,
    HashTableEmplaceUniqueClosureSourceTextModule, HashTableEmplaceUniqueClosureStackEntryWrapperCacheKey,
    HashTableEmplaceUniqueClosureString16, HashTableEmplaceUniqueClosureString16Move,
    HashTableEmplaceUniqueClosureStringHandleHash, HashTableEmplaceUniqueClosureStringStringHandleHash,
    HashTableEmplaceUniqueClosureU32HashValueTypeVariableTrackerState,
    HashTableEmplaceUniqueClosureU32HashValueTypeVirtualObject, HashTableEmplaceUniqueClosureU32I32,
    HashTableEmplaceUniqueClosureUsizePtr, HashTableEmplaceUniqueClosureValueNode,
    HashTableEmplaceUniqueClosureVoidUsize, HashTableHeapObjectHandle, HashTableI32UnorderedSet, HashTableModule,
    HashTableModuleTypeIndex, HashTableNativeContextTagInfo, HashTableNodeI32Pair, HashTableNodeNodeZoneAllocator,
    HashTableNodeValueNode, HashTableObjectString, HashTableOpIndexOpIndexZoneAllocator,
    HashTableOpIndexSnapshotTableKey, HashTablePackNode, HashTableProcessedFeedback, HashTableProfileNode,
    HashTablePropertyPreview, HashTableScriptData, HashTableSourceTextModule, HashTableStringHandleHash,
    HashTableStringStringHandleHash, HashTableTraceStateObserver, HashTableU32, HashTableU32JSDispatchHandle,
    HashTableUsizePtr, HashTableV8DebuggerId, HashTableVariableTrackerState, HashTableVirtualObjectU32,
    HashTableVoidUsize, HashTableWasmWrapperHandleSharedPtrWasmWrapperHandle,
    HashTableWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey, HashTableZoneAllocator, __bucket_list_deallocator,
    __constrain_hash_2, __hash_const_iterator, __hash_iterator, __hash_node, __hash_node_base, __hash_node_destructor,
    __hash_table, __is_hash_power2_2, eq, ne, ne_hash_const_iterator,
};
use crate::lib::math::ceil_2;
use crate::lib::memory::{
    AllocatorHeapObjectHandle, AllocatorTraitsI32HashNode, AllocatorTraitsTraceStateObserver,
    AllocatorWasmWrapperHandle, UniquePtrArrayI32HashNode, UniquePtrArraySharedFunctionInfo, UniquePtrArrayTuple,
    UniquePtrCodeEntry, UniquePtrCompilationDependency, UniquePtrHeapObjectHandle, UniquePtrHeapObjectTagged,
    UniquePtrMemoryChunkHashNode, UniquePtrNodeHashNodeZoneAllocator, UniquePtrObjectTagged,
    UniquePtrOpIndexHashNodeZoneAllocator, UniquePtrSourceTextModuleTagged, UniquePtrString16HashNode,
    UniquePtrStringHandle, UniquePtrU32HashNode, UniquePtrWasmCodeHashValueType, UniquePtrWasmWrapperHandle,
    __construct_at_hash_node, __construct_at_hash_node_2, __construct_at_hash_value_type_i32_ref,
    __construct_at_hash_value_type_usize_ref, __construct_at_tuple_3, __construct_at_tuple_move_tuple_i32,
    __construct_at_with_4_args, __construct_at_with_5_args, allocator, allocator_traits, default_delete, shared_ptr,
    unique_ptr, unique_ptr_2,
};
use crate::lib::string::{HashBasicString, string};
use crate::lib::tuple::{TupleScript, tuple_0, tuple_1, tuple_3};
use crate::lib::type_traits::false_type;
use crate::lib::unordered_map::{UnorderedMapEqualDebugSideTable, UnorderedMapHasherDebugSideTable};
use crate::lib::utility::{
    PairCodeEntryHashIterator, PairCompilationDependencyHashIterator, PairHeapObjectHashIterator,
    PairMemoryChunkHashIterator, PairNodeHashNodeHashIterator, PairObjectHashIterator, PairOpIndexHashNodeHashIterator,
    PairString16HashNodeHashIterator, PairStringHashNodeHashIterator, PairU32HashNodeHashIterator, PairWasmCodeConst,
    PairWasmCodeHashValueType, __exception_guard_noexceptions, __make_exception_guard, __try_key_extraction_2,
    __try_key_extraction_3, __try_key_extraction_emplace_unique_closure_3,
    __try_key_extraction_emplace_unique_closure_pair, __try_key_extraction_emplace_unique_closure_pair_pair,
    __try_key_extraction_tuple_2, __try_key_extraction_tuple_3, pair, piecewise_construct_t, swap_mut,
};
use crate::opaque::HashValueTypeDebugSideTable;
use crate::src::base::strong_alias::{HashStrongAlias, JSDispatchHandle};
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::signature::FunctionSig;
use crate::src::compiler::node;
use crate::src::compiler::access_info::PropertyAccessInfo;
use crate::src::compiler::backend::instruction::Constant;
use crate::src::compiler::compilation_dependencies::{
    CompilationDependency, CompilationDependencyEqual, CompilationDependencyHash,
};
use crate::src::compiler::escape_analysis::{VariableTrackerState, VirtualObject};
use crate::src::compiler::escape_analysis_reducer::{NodeEquals, NodeHashCode};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::js_heap_broker::PropertyAccessTarget;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::WasmMemoryAddress;
use crate::src::copies::lib::functional::HashBuiltin;
use crate::src::copies::lib::memory::{
    __construct_at_string16_hash_value_type_i32, __construct_at_string16_hash_value_type_usize,
    __construct_at_string_hash_value_type_usize, __construct_at_usize_hash_value_type_i32,
};
use crate::src::copies::lib::unordered_map::{swap, swap_unordered_map_equal};
use crate::src::copies::lib::utility::{
    __try_key_extraction_function_sig, __try_key_extraction_i32, __try_key_extraction_i32_pair,
    __try_key_extraction_string16,
};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle_2};
use crate::src::heap::memory_chunk::{HashMemoryChunk, MemoryChunk};
use crate::src::inspector::string_16::{HashString16, String16};
use crate::src::inspector::v8_debugger_id::V8DebuggerId;
use crate::src::logging::log::EnumerateCompiledFunctionsClosure;
use crate::src::maglev::maglev_ir::{Node, ValueNode};
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::cell::Cell;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::module::Module;
use crate::src::objects::objects::{KeyEqualSafe, ObjectHasher};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion};
use crate::src::objects::union::JSPrototype;
use crate::src::profiler::allocation_tracker::AllocationTrackerScriptData;
use crate::src::profiler::cpu_profiler::CpuProfiler;
use crate::src::profiler::heap_snapshot_generator::NativeContextTagInfo;
use crate::src::profiler::profile_generator::{
    CodeEntry, CodeEntryAndPosition, CodeEntryEquals, CodeEntryHasher, ProfileNode, ProfileNodeEquals,
    ProfileNodeHasher,
};
use crate::src::wasm::value_type::ModuleTypeIndex;
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::src::wasm::wasm_debug::DebugSideTable;
use crate::src::wasm::wasm_stack_wrapper_cache::StackEntryWrapperCacheKey;
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperHandle;
use crate::src::zone::zone_allocator::{ZoneAllocator, ZoneAllocatorSourceTextModuleHashNode, ZoneAllocatorStringHashNode};
use rt::{Place as _, Ptr, Text as _};

impl HashNodeVoidUsize {
    #[inline]
    pub unsafe fn construct_void(
        &self,
        __hash: usize,
        __na: allocator<Self>,
        __args: usize,
        __args_2: Ptr<rt::c_void>,
    ) {
        *self.p().cast::<__hash_node_base<Ptr<Self>>>().m() = __hash_node_base::with_next(Ptr::null());
        self.m().__hash = __hash;
        allocator_traits::<allocator<Self>>::construct_with_2_args_ref(__na, self.__get_value(), __args, __args_2);
    }
}

impl HashNodeObjectString {
    #[inline]
    pub unsafe fn construct_string(
        &self,
        __hash: usize,
        __na: Ptr<ZoneAllocator<Self>>,
        __args: pair<Handle_2<String>, Handle_2<Cell>>,
    ) {
        *self.p().cast::<__hash_node_base<Ptr<Self>>>().m() = __hash_node_base::with_next(Ptr::null());
        self.m().__hash = __hash;
        allocator_traits::<ZoneAllocator<Self>>::construct_string(__na, self.__get_value(), __args);
    }
}

impl HashNodePropertyPreview {
    #[inline]
    pub unsafe fn construct_string16(
        &self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<Ptr<String16>>,
        __args_3: tuple_0,
    ) {
        *self.p().cast::<__hash_node_base<Ptr<Self>>>().m() = __hash_node_base::with_next(Ptr::null());
        self.m().__hash = __hash;
        allocator_traits::<allocator<Self>>::construct_string16(__na, self.__get_value(), __args, __args_2, __args_3);
    }
}

impl BucketListDeallocatorI32HashNode {
    #[inline]
    pub unsafe fn with_builtin(
        __a: allocator<Ptr<__hash_node_base<Ptr<__hash_node<i32, i32>>>>>,
        __size: usize,
    ) -> Self {
        Self { __size, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn __alloc(&self) -> Ptr<allocator<Ptr<__hash_node_base<Ptr<__hash_node<i32, i32>>>>>> {
        self.__size.p().cast()
    }
}

impl BucketListDeallocatorHashNodePtrHashNodeBasePtr<ZoneAllocator<Ptr<__hash_node_base<Ptr<HashNodeNodeValueNode>>>>> {
    #[inline]
    pub unsafe fn __alloc(&self) -> Ptr<ZoneAllocator<Ptr<__hash_node_base<Ptr<HashNodeNodeValueNode>>>>> {
        self.__alloc.p()
    }
}

impl HashTableNodeValueNode {
    #[inline]
    pub unsafe fn __copy_construct_with_own_iter(
        &self,
        mut __other_iter: Ptr<__hash_node_base<Ptr<HashNodeNodeValueNode>>>,
        mut __own_iter: Ptr<__hash_node_base<Ptr<HashNodeNodeValueNode>>>,
        mut __current_chash: usize,
    ) {
        let bucket_count = self.bucket_count();
        while !__other_iter.is_null() {
            {
                rt::scoped!(unique_ptr_2<HashNodeNodeValueNode, __hash_node_destructor<ZoneAllocator<HashNodeNodeValueNode>>>, new_node = self.__construct_node_hash_usize::<Ptr<pair<tuple_3<Ptr<ValueNode>>, Ptr<Node>>>>(__other_iter.__hash(), __other_iter.__upcast().__get_value()));
                let new_chash =
                    __constrain_hash_2(__hash_node_base::<Ptr<HashNodeNodeValueNode>>::__hash(&new_node), bucket_count);
                if new_chash != __current_chash {
                    *self.__bucket_list.index(new_chash).m() = __own_iter;
                    __current_chash = new_chash;
                }
                __own_iter.m().__next = new_node.release().cast();
                __own_iter = __own_iter.__next;
            }
            __other_iter = __other_iter.__next;
        }
    }

    #[inline]
    pub unsafe fn __copy_construct(&self, mut __other_iter: Ptr<__hash_node_base<Ptr<HashNodeNodeValueNode>>>) {
        let mut own_iter = self.__first_node.__ptr();
        // If copying a node throws, the nodes that have already been constructed and linked into the
        // list have to be deallocated. When this is called from the copy constructor the enclosing
        // __hash_table is not fully constructed yet, so its destructor would not run to release them.
        // This is also reached from operator= when assigning into an empty table; there the table
        // stays alive, so we must leave it in a valid empty state: besides releasing the nodes we
        // clear the bucket pointers, which were made to point into the now-deallocated node list.
        rt::local!(__exception_guard_noexceptions<CopyConstructClosureValueNode>, mut guard = __make_exception_guard::<CopyConstructClosureValueNode, __exception_guard_noexceptions<CopyConstructClosureValueNode>>(CopyConstructClosureValueNode { this_: self.p(), _of: PhantomData }));
        {
            rt::scoped!(unique_ptr_2<HashNodeNodeValueNode, __hash_node_destructor<ZoneAllocator<HashNodeNodeValueNode>>>, new_node = self.__construct_node_hash_usize::<Ptr<pair<tuple_3<Ptr<ValueNode>>, Ptr<Node>>>>(__other_iter.__hash(), __other_iter.__upcast().__get_value()));
            own_iter.m().__next = new_node.release().cast();
        }
        let current_chash = __constrain_hash_2(own_iter.__next.__hash(), self.bucket_count());
        *self.__bucket_list.index(current_chash).m() = own_iter;
        __other_iter = __other_iter.__next;
        own_iter = own_iter.__next;
        self.__copy_construct_with_own_iter(__other_iter, own_iter, current_chash);
        guard.__complete();
    }

    #[inline]
    pub unsafe fn max_load_factor(&self) -> f32 { self.__max_load_factor }

    #[inline]
    pub unsafe fn __assign_value(
        &self,
        __lhs: Ptr<pair<tuple_3<Ptr<ValueNode>>, Ptr<Node>>>,
        __rhs: Ptr<pair<tuple_3<Ptr<ValueNode>>, Ptr<Node>>>,
    ) {
        // This is technically UB, since the object was constructed as `const`.
        // Clang doesn't optimize on this currently though.
        __lhs.first.assign(__rhs.first.p());
        __lhs.m().second = __rhs.second;
    }

    pub unsafe fn construct_copy(&self, __other: Ptr<Self>) {
        self.m().__bucket_list = UniquePtrArrayTuple::with_ptrrtcvoid(
            Ptr::null(),
            Ptr::to(&mut BucketListDeallocatorHashNodePtrHashNodeBasePtr::new(
                allocator_traits::select_on_container_copy_construction(*__other.__bucket_list.get_deleter().__alloc()),
                0,
            )),
        );
        self.m().__first_node = __hash_node_base::<Ptr<HashNodeNodeValueNode>>::new();
        self.m().__node_alloc = allocator_traits::select_on_container_copy_construction(*__other.__node_alloc());
        self.m().__size = 0;
        _ = *__other.hash_function();
        self.m().__max_load_factor = __other.__max_load_factor;
        if __other.size() == 0 {
            return;
        }
        let bucket_list_del = self.__bucket_list.get_deleter_mut();
        let bucket_count = __other.bucket_count();
        self.__bucket_list.reset_with_ptr(allocator_traits::<
            ZoneAllocator<Ptr<__hash_node_base<Ptr<HashNodeNodeValueNode>>>>,
        >::allocate(bucket_list_del.__alloc_mut(), bucket_count));
        *bucket_list_del.size_mut().m() = bucket_count;
        fill_n_hash_node_ptr___hash_node_base_ptr_ptr(
            self.__bucket_list.get_2(),
            bucket_count,
            Ptr::to(&mut Ptr::null()),
        );
        self.__copy_construct(__other.__first_node.__next);
        self.m().__size = __other.size();
    }

    pub unsafe fn construct_move(&self, __u: Ptr<Self>) {
        self.m().__bucket_list = UniquePtrArrayTuple::new_move(__u.__bucket_list.p());
        self.m().__first_node = __u.__first_node;
        self.m().__node_alloc = __u.__node_alloc;
        self.m().__size = __u.__size;
        self.m().__max_load_factor = __u.__max_load_factor;
        if *self.size_mut() > 0 {
            *self.__bucket_list.index(__constrain_hash_2(self.__first_node.__next.__hash(), self.bucket_count())).m() =
                self.__first_node.__ptr();
            __u.m().__first_node.__next = Ptr::null();
            *__u.size_mut().m() = 0;
        }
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
                ZoneAllocator<Ptr<__hash_node_base<Ptr<HashNodeNodeValueNode>>>>,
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
            own_iter.m().__next = Ptr::null();
        } else {
            self.__copy_construct_with_own_iter(other_iter, own_iter, current_chash);
        }
        self.m().__size = __other.size();
        self.p()
    }
}

impl __hash_table<Builtin, HashBuiltin, equal_to<i32>> {
    #[inline]
    pub unsafe fn __node_alloc(&self) -> Ptr<allocator<__hash_node<i32, i32>>> { self.__bucket_list.p().cast() }

    pub unsafe fn construct_copy(&self, __other: Ptr<Self>) {
        self.m().__bucket_list = UniquePtrArrayI32HashNode::with_ptrrtcvoid(
            Ptr::null(),
            Ptr::to(&mut BucketListDeallocatorI32HashNode::with_builtin(
                AllocatorTraitsI32HashNode::select_on_container_copy_construction(
                    *__other.__bucket_list.get_deleter().__alloc(),
                ),
                0,
            )),
        );
        self.m().__first_node = __hash_node_base::<Ptr<__hash_node<i32, i32>>>::new();
        _ = allocator_traits::select_on_container_copy_construction(*__other.__node_alloc());
        self.m().__size = 0;
        _ = *__other.hash_function();
        self.m().__max_load_factor = __other.__max_load_factor;
        if __other.size() == 0 {
            return;
        }
        let bucket_list_del = self.__bucket_list.get_deleter_mut();
        let bucket_count = __other.bucket_count();
        self.__bucket_list
            .reset_with_ptr(AllocatorTraitsI32HashNode::allocate(bucket_list_del.__alloc_mut(), bucket_count));
        *bucket_list_del.size_mut().m() = bucket_count;
        fill_n_hash_node_ptr___hash_node_base_ptr_ptr(
            self.__bucket_list.get_2(),
            bucket_count,
            Ptr::to(&mut Ptr::null()),
        );
        self.__copy_construct(__other.__first_node.__next);
        self.m().__size = __other.size();
    }

    pub unsafe fn __move_assign(&self, __u: Ptr<Self>, p2: false_type) {
        self.clear();
        self.__bucket_list.reset_with_ptr(__u.__bucket_list.release());
        *self.__bucket_list.get_deleter_mut().size_mut().m() = *__u.__bucket_list.get_deleter_mut().size_mut();
        *__u.__bucket_list.get_deleter_mut().size_mut().m() = 0;
        self.__move_assign_alloc(__u);
        *self.size_mut().m() = *__u.size_mut();
        self.hash_function_mut().assign_move(*__u.hash_function_mut());
        *self.max_load_factor_mut().m() = *__u.max_load_factor_mut();
        self.key_eq_mut().assign_move(*__u.key_eq_mut());
        self.m().__first_node.__next = __u.__first_node.__next;
        if *self.size_mut() > 0 {
            *self.__bucket_list.index(__constrain_hash_2(self.__first_node.__next.__hash(), self.bucket_count())).m() =
                self.__first_node.__ptr();
            __u.m().__first_node.__next = Ptr::null();
            *__u.size_mut().m() = 0;
        }
    }

    #[inline]
    pub unsafe fn __count_unique_builtin(&self, __k: Ptr<Builtin>) -> usize {
        ne_hash_const_iterator(self.find(__k), self.end()) as usize
    }
}

impl
    __hash_table<
        HashValueTypeDebugSideTable,
        UnorderedMapHasherDebugSideTable,
        UnorderedMapEqualDebugSideTable,
        PairWasmCodeConst,
    >
{
    #[inline]
    pub unsafe fn __emplace_unique_debug_side_table(
        &self,
        __args: Ptr<Ptr<WasmCode>>,
        __args_2: Ptr<unique_ptr<DebugSideTable, default_delete<DebugSideTable>>>,
    ) -> PairWasmCodeHashValueType {
        __try_key_extraction_2::<Ptr<WasmCode>, _, _, _, _, _, _, _, _, _>(
            HashTableEmplaceUniqueClosureDebugSideTable { this_: self.p(), _of: PhantomData },
            move |__args2: Ptr<Ptr<WasmCode>>,
                  __args2_2: Ptr<unique_ptr<DebugSideTable, default_delete<DebugSideTable>>>|
                  -> PairWasmCodeHashValueType {
                rt::scoped!(
                    UniquePtrWasmCodeHashValueType,
                    h = self.__construct_node_unique_ptr::<Ptr<WasmCode>>(__args2, __args2_2)
                );
                let r = self.__node_insert_unique_hash_value_type(h.get());
                if r.second {
                    h.release();
                }
                r
            },
            __args,
            __args_2,
        )
    }
}

impl HashTableScriptData {
    #[inline]
    pub unsafe fn __emplace_unique_i32_move(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<i32>>>,
        __args_3: Ptr<TupleScript>,
    ) -> pair<__hash_iterator<Ptr<HashNodeScriptData>>, bool> {
        __try_key_extraction_tuple_2::<
            i32,
            TupleScript,
            AllocationTrackerScriptData,
            hash<i32>,
            equal_to<i32>,
            allocator<pair<i32, AllocationTrackerScriptData>>,
            Self,
            Ptr<piecewise_construct_t>,
            Ptr<tuple_1<Ptr<i32>>>,
            Ptr<TupleScript>,
        >(
            HashTableEmplaceUniqueClosureI32MoveIsolate { this_: self.p(), _of: PhantomData },
            move |__args2: Ptr<piecewise_construct_t>,
                  __args2_2: Ptr<tuple_1<Ptr<i32>>>,
                  __args2_3: Ptr<TupleScript>|
                  -> pair<__hash_iterator<Ptr<HashNodeScriptData>>, bool> {
                rt::scoped!(unique_ptr_2<HashNodeScriptData, __hash_node_destructor<allocator<HashNodeScriptData>>>, h = self.__construct_node_i32_move(__args2, __args2_2, __args2_3));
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

    pub unsafe fn __construct_node_i32_move(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<i32>>>,
        __args_3: Ptr<TupleScript>,
    ) -> unique_ptr_2<HashNodeScriptData, __hash_node_destructor<allocator<HashNodeScriptData>>> {
        let na = self.__node_alloc_mut();
        let mut h =
            <unique_ptr_2<HashNodeScriptData, __hash_node_destructor<allocator<HashNodeScriptData>>>>::with_ptr_move(
                allocator_traits::<allocator<HashNodeScriptData>>::allocate(na, 1),
                __hash_node_destructor::new(na, false),
            );
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_tuple_3::<
            TupleScript,
            i32,
            AllocationTrackerScriptData,
            allocator<HashNodeScriptData>,
            Ptr<TupleScript>,
            allocator<HashNodeScriptData>,
        >(h.deref(), /* hash = */ 0, *na, *__args, *__args_2, __args_3);
        h.get_deleter().m().__value_constructed = true;
        h.m().__hash = self.hash_function_mut().call_pair(h.__get_value());
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_hash_i32_unordered_map_hasher(
        &self,
        __hash: usize,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<i32>>>,
        __args_3: Ptr<TupleScript>,
    ) -> unique_ptr_2<HashNodeScriptData, __hash_node_destructor<allocator<HashNodeScriptData>>> {
        let na = self.__node_alloc_mut();
        let mut h =
            <unique_ptr_2<HashNodeScriptData, __hash_node_destructor<allocator<HashNodeScriptData>>>>::with_ptr_move(
                allocator_traits::<allocator<HashNodeScriptData>>::allocate(na, 1),
                __hash_node_destructor::new(na, false),
            );
        let _h = rt::guard(h.p());
        __construct_at_with_5_args::<
            HashNodeScriptData,
            usize,
            allocator<HashNodeScriptData>,
            piecewise_construct_t,
            tuple_1<Ptr<i32>>,
            Ptr<TupleScript>,
            allocator<HashNodeScriptData>,
            TupleScript,
        >(h.deref(), /* hash = */ __hash, *na, *__args, *__args_2, __args_3);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl HashTableV8DebuggerId {
    #[inline]
    pub unsafe fn __emplace_unique_i32_hash_value_type(
        &self,
        __args: Ptr<pair<i32, V8DebuggerId>>,
    ) -> pair<__hash_iterator<Ptr<HashNodeV8DebuggerId>>, bool> {
        __try_key_extraction_i32(
            HashTableEmplaceUniqueClosureI32HashValueTypeV8DebuggerId { this_: self.p(), _of: PhantomData },
            move |__args2: Ptr<pair<i32, V8DebuggerId>>| -> pair<__hash_iterator<Ptr<HashNodeV8DebuggerId>>, bool> {
                rt::scoped!(unique_ptr_2<HashNodeV8DebuggerId, __hash_node_destructor<allocator<HashNodeV8DebuggerId>>>, h = self.__construct_node_i32_hash_value_type(__args2));
                let r = self.__node_insert_unique(h.get());
                if r.second {
                    h.release();
                }
                r
            },
            __args,
        )
    }

    pub unsafe fn __construct_node_i32_hash_value_type(
        &self,
        __args: Ptr<pair<i32, V8DebuggerId>>,
    ) -> unique_ptr_2<HashNodeV8DebuggerId, __hash_node_destructor<allocator<HashNodeV8DebuggerId>>> {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<HashNodeV8DebuggerId, __hash_node_destructor<allocator<HashNodeV8DebuggerId>>>>::with_ptr_move(allocator_traits::<allocator<HashNodeV8DebuggerId>>::allocate(na, 1), __hash_node_destructor::new(na, false));
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_hash_value_type_i32_ref::<_, _, _, _, allocator<HashNodeV8DebuggerId>>(
            h.deref(),
            /* hash = */ 0,
            *na,
            __args,
        );
        h.get_deleter().m().__value_constructed = true;
        h.m().__hash = self.hash_function_mut().call_pair(h.__get_value());
        core::mem::forget(_h);
        h
    }
}

impl HashTableNodeI32Pair {
    #[inline]
    pub unsafe fn __emplace_unique_i32(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<pair<i32, i8>>>>,
        __args_3: Ptr<tuple_0>,
    ) -> pair<__hash_iterator<Ptr<HashNodeNodeI32Pair>>, bool> {
        __try_key_extraction_i32_pair(
            HashTableEmplaceUniqueClosureI32PairTuple { this_: self.p(), _of: PhantomData },
            move |__args2: Ptr<piecewise_construct_t>,
                  __args2_2: Ptr<tuple_1<Ptr<pair<i32, i8>>>>,
                  __args2_3: Ptr<tuple_0>|
                  -> pair<__hash_iterator<Ptr<HashNodeNodeI32Pair>>, bool> {
                rt::scoped!(unique_ptr_2<HashNodeNodeI32Pair, __hash_node_destructor<ZoneAllocator<HashNodeNodeI32Pair>>>, h = self.__construct_node_tuple::<i32, i8>(__args2, __args2_2, __args2_3));
                let r = self.__node_insert_unique_i32(h.get());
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

    pub unsafe fn __node_insert_unique_i32(
        &self,
        __nd: Ptr<HashNodeNodeI32Pair>,
    ) -> pair<__hash_iterator<Ptr<HashNodeNodeI32Pair>>, bool> {
        __nd.m().__hash = self.hash_function_mut().call_pair::<i32, i8>(__nd.__get_value());
        let mut existing_node = self.__node_insert_unique_prepare(
            __hash_node_base::<Ptr<HashNodeNodeI32Pair>>::__hash(&*__nd),
            __nd.__get_value(),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            self.__node_insert_unique_perform(__nd);
            existing_node = __hash_node_base::<Ptr<HashNodeNodeI32Pair>>::__ptr(&*__nd);
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(existing_node), inserted)
    }
}

impl HashTableUsizePtr {
    #[inline]
    pub unsafe fn __emplace_unique_usize(
        &self,
        __args: Ptr<i32>,
        __args_2: Ptr<Ptr<usize>>,
    ) -> pair<__hash_iterator<Ptr<HashNodeUsizePtr>>, bool> {
        __try_key_extraction_2::<u32, _, _, _, _, _, _, _, _, _>(
            HashTableEmplaceUniqueClosureUsizePtr { this_: self.p(), _of: PhantomData },
            move |__args2: i32, __args2_2: Ptr<usize>| -> pair<__hash_iterator<Ptr<HashNodeUsizePtr>>, bool> {
                rt::scoped!(unique_ptr_2<HashNodeUsizePtr, __hash_node_destructor<allocator<HashNodeUsizePtr>>>, h = self.__construct_node::<i32, Ptr<Ptr<usize>>, _, _>(__args2, __args2_2));
                let r = self.__node_insert_unique_hash_value_type(h.get());
                if r.second {
                    h.release();
                }
                r
            },
            *__args,
            *__args_2,
        )
    }
}

impl HashTableVariableTrackerState {
    #[inline]
    pub unsafe fn __emplace_unique_u32(
        &self,
        __args: Ptr<pair<u32, VariableTrackerState>>,
    ) -> pair<__hash_iterator<Ptr<HashNodeVariableTrackerState>>, bool> {
        __try_key_extraction_emplace_unique_closure_pair::<_, _, _, _, _, _, _, _, Ptr<pair<u32, VariableTrackerState>>>(HashTableEmplaceUniqueClosureU32HashValueTypeVariableTrackerState { this_: self.p(), _of: PhantomData }, move |__args2: Ptr<pair<u32, VariableTrackerState>>| -> pair<__hash_iterator<Ptr<HashNodeVariableTrackerState>>, bool> {
            rt::scoped!(unique_ptr_2<HashNodeVariableTrackerState, __hash_node_destructor<ZoneAllocator<HashNodeVariableTrackerState>>>, h = self.__construct_node_u32(__args2));
            let r = self.__node_insert_unique(h.get());
            if r.second {
                h.release();
            }
            r
        }, __args)
    }

    pub unsafe fn __construct_node_u32(
        &self,
        __args: Ptr<pair<u32, VariableTrackerState>>,
    ) -> unique_ptr_2<HashNodeVariableTrackerState, __hash_node_destructor<ZoneAllocator<HashNodeVariableTrackerState>>>
    {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<
            HashNodeVariableTrackerState,
            __hash_node_destructor<ZoneAllocator<HashNodeVariableTrackerState>>,
        >>::with_ptr_move(
            allocator_traits::<ZoneAllocator<HashNodeVariableTrackerState>>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_hash_value_type_i32_ref::<_, _, _, _, ZoneAllocator<HashNodeVariableTrackerState>>(
            h.deref(),
            /* hash = */ 0,
            na,
            __args,
        );
        h.get_deleter().m().__value_constructed = true;
        h.m().__hash = self.hash_function_mut().call_pair_3(h.__get_value());
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_hash_u32(
        &self,
        __hash: usize,
        __args: Ptr<pair<u32, VariableTrackerState>>,
    ) -> unique_ptr_2<HashNodeVariableTrackerState, __hash_node_destructor<ZoneAllocator<HashNodeVariableTrackerState>>>
    {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<
            HashNodeVariableTrackerState,
            __hash_node_destructor<ZoneAllocator<HashNodeVariableTrackerState>>,
        >>::with_ptr_move(
            allocator_traits::<ZoneAllocator<HashNodeVariableTrackerState>>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        __construct_at_hash_value_type_usize_ref::<_, _, _, _, ZoneAllocator<HashNodeVariableTrackerState>>(
            h.deref(),
            /* hash = */ __hash,
            na,
            __args,
        );
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl HashTableVirtualObjectU32 {
    #[inline]
    pub unsafe fn __emplace_unique_u32(
        &self,
        __args: Ptr<pair<u32, Ptr<VirtualObject>>>,
    ) -> pair<__hash_iterator<Ptr<HashNodeVirtualObject>>, bool> {
        __try_key_extraction_emplace_unique_closure_pair_pair(HashTableEmplaceUniqueClosureU32HashValueTypeVirtualObject { this_: self.p(), _of: PhantomData }, move |__args2: Ptr<pair<u32, Ptr<VirtualObject>>>| -> pair<__hash_iterator<Ptr<HashNodeVirtualObject>>, bool> {
            rt::scoped!(unique_ptr_2<HashNodeVirtualObject, __hash_node_destructor<ZoneAllocator<HashNodeVirtualObject>>>, h = self.__construct_node_u32(__args2));
            let r = self.__node_insert_unique_hash_value_type___hash_node_ptr(h.get());
            if r.second {
                h.release();
            }
            r
        }, __args)
    }

    pub unsafe fn __construct_node_u32(
        &self,
        __args: Ptr<pair<u32, Ptr<VirtualObject>>>,
    ) -> unique_ptr_2<HashNodeVirtualObject, __hash_node_destructor<ZoneAllocator<HashNodeVirtualObject>>> {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<HashNodeVirtualObject, __hash_node_destructor<ZoneAllocator<HashNodeVirtualObject>>>>::with_ptr_move(allocator_traits::<ZoneAllocator<HashNodeVirtualObject>>::allocate(na, 1), __hash_node_destructor::new(na, false));
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_hash_value_type_i32_ref::<_, _, _, _, ZoneAllocator<HashNodeVirtualObject>>(
            h.deref(),
            /* hash = */ 0,
            na,
            *__args,
        );
        h.get_deleter().m().__value_constructed = true;
        h.m().__hash = self.hash_function_mut().call(*h.__get_value());
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_hash_u32(
        &self,
        __hash: usize,
        __args: Ptr<pair<u32, Ptr<VirtualObject>>>,
    ) -> unique_ptr_2<HashNodeVirtualObject, __hash_node_destructor<ZoneAllocator<HashNodeVirtualObject>>> {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<HashNodeVirtualObject, __hash_node_destructor<ZoneAllocator<HashNodeVirtualObject>>>>::with_ptr_move(allocator_traits::<ZoneAllocator<HashNodeVirtualObject>>::allocate(na, 1), __hash_node_destructor::new(na, false));
        let _h = rt::guard(h.p());
        __construct_at_hash_value_type_usize_ref::<_, _, _, _, ZoneAllocator<HashNodeVirtualObject>>(
            h.deref(),
            /* hash = */ __hash,
            na,
            *__args,
        );
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl HashTableVoidUsize {
    #[inline]
    pub unsafe fn __emplace_unique_void(
        &self,
        __args: Ptr<usize>,
        __args_2: Ptr<Ptr<rt::c_void>>,
    ) -> pair<__hash_iterator<Ptr<HashNodeVoidUsize>>, bool> {
        __try_key_extraction_3::<
            usize,
            Ptr<usize>,
            Ptr<Ptr<rt::c_void>>,
            Ptr<rt::c_void>,
            hash<usize>,
            equal_to<usize>,
            allocator<pair<usize, Ptr<rt::c_void>>>,
            Self,
            usize,
            Ptr<rt::c_void>,
            Ptr<rt::c_void>,
        >(
            HashTableEmplaceUniqueClosureVoidUsize { this_: self.p(), _of: PhantomData },
            move |__args2: usize, __args2_2: Ptr<rt::c_void>| -> pair<__hash_iterator<Ptr<HashNodeVoidUsize>>, bool> {
                rt::scoped!(unique_ptr_2<HashNodeVoidUsize, __hash_node_destructor<allocator<HashNodeVoidUsize>>>, h = self.__construct_node_void(__args2, __args2_2));
                let r = self.__node_insert_unique_hash_value_type(h.get());
                if r.second {
                    h.release();
                }
                r
            },
            __args,
            __args_2,
        )
    }

    pub unsafe fn __construct_node_void(
        &self,
        __args: usize,
        __args_2: Ptr<rt::c_void>,
    ) -> unique_ptr_2<HashNodeVoidUsize, __hash_node_destructor<allocator<HashNodeVoidUsize>>> {
        let na = self.__node_alloc_mut();
        let mut h =
            <unique_ptr_2<HashNodeVoidUsize, __hash_node_destructor<allocator<HashNodeVoidUsize>>>>::with_ptr_move(
                allocator_traits::<allocator<HashNodeVoidUsize>>::allocate(na, 1),
                __hash_node_destructor::new(na, false),
            );
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_usize_hash_value_type_i32(h.deref(), /* hash = */ 0, *na, __args, __args_2);
        h.get_deleter().m().__value_constructed = true;
        h.m().__hash = self.hash_function_mut().call(*h.__get_value());
        core::mem::forget(_h);
        h
    }
}

impl HashTableU32JSDispatchHandle {
    #[inline]
    pub unsafe fn __emplace_unique_js_dispatch_handle(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<JSDispatchHandle>>>,
        __args_3: Ptr<tuple_1<Ptr<u32>>>,
    ) -> pair<__hash_iterator<Ptr<HashNodeU32JSDispatchHandle>>, bool> {
        __try_key_extraction_tuple_3::<JSDispatchHandle, tuple_1<Ptr<u32>>, u32, HashStrongAlias>(
            HashTableEmplaceUniqueClosureJSDispatchHandleU32 { this_: self.p(), _of: PhantomData },
            move |__args2: piecewise_construct_t,
                  __args2_2: tuple_1<Ptr<JSDispatchHandle>>,
                  __args2_3: tuple_1<Ptr<u32>>|
                  -> pair<__hash_iterator<Ptr<HashNodeU32JSDispatchHandle>>, bool> {
                rt::scoped!(unique_ptr_2<HashNodeU32JSDispatchHandle, __hash_node_destructor<allocator<HashNodeU32JSDispatchHandle>>>, h = self.__construct_node_js_dispatch_handle(__args2, __args2_2, __args2_3));
                let r = self.__node_insert_unique_hash_value_type_2(h.get());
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

    pub unsafe fn find_mut_js_dispatch_handle(
        &self,
        __k: Ptr<JSDispatchHandle>,
    ) -> __hash_iterator<Ptr<HashNodeU32JSDispatchHandle>> {
        let bc = self.bucket_count();
        if bc != 0 && *self.size_mut() != 0 {
            let hash = self.hash_function_mut().call_value(__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *self.__bucket_list.index(chash);
            if !nd.is_null() {
                nd = nd.__next;
                while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                    if nd.__hash() == hash && self.key_eq_mut().call_value(*nd.__upcast().__get_value(), *__k) {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = nd.__next;
                }
            }
        }
        self.end_mut()
    }

    pub unsafe fn __construct_node_js_dispatch_handle(
        &self,
        __args: piecewise_construct_t,
        __args_2: tuple_1<Ptr<JSDispatchHandle>>,
        __args_3: tuple_1<Ptr<u32>>,
    ) -> unique_ptr_2<HashNodeU32JSDispatchHandle, __hash_node_destructor<allocator<HashNodeU32JSDispatchHandle>>> {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<
            HashNodeU32JSDispatchHandle,
            __hash_node_destructor<allocator<HashNodeU32JSDispatchHandle>>,
        >>::with_ptr_move(
            allocator_traits::<allocator<HashNodeU32JSDispatchHandle>>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_tuple_move_tuple_i32(h.deref(), /* hash = */ 0, *na, __args, __args_2, __args_3);
        h.get_deleter().m().__value_constructed = true;
        h.m().__hash = self.hash_function_mut().call(h.__get_value());
        core::mem::forget(_h);
        h
    }
}

impl HashTableProfileNode {
    #[inline]
    pub unsafe fn __emplace_unique_code_entry_and_position(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<CodeEntryAndPosition>>>,
        __args_3: Ptr<tuple_0>,
    ) -> pair<__hash_iterator<Ptr<HashNodeProfileNode>>, bool> {
        __try_key_extraction_tuple_2::<
            CodeEntryAndPosition,
            tuple_0,
            Ptr<ProfileNode>,
            ProfileNodeHasher,
            ProfileNodeEquals,
            allocator<pair<CodeEntryAndPosition, Ptr<ProfileNode>>>,
            Self,
            piecewise_construct_t,
            tuple_1<Ptr<CodeEntryAndPosition>>,
            tuple_0,
        >(
            HashTableEmplaceUniqueClosureCodeEntryAndPosition { this_: self.p(), _of: PhantomData },
            move |__args2: piecewise_construct_t,
                  __args2_2: tuple_1<Ptr<CodeEntryAndPosition>>,
                  __args2_3: tuple_0|
                  -> pair<__hash_iterator<Ptr<HashNodeProfileNode>>, bool> {
                rt::scoped!(unique_ptr_2<HashNodeProfileNode, __hash_node_destructor<allocator<HashNodeProfileNode>>>, h = self.__construct_node_tuple_tuple(__args2, __args2_2, __args2_3));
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
}

impl HashTableModuleTypeIndex {
    #[inline]
    pub unsafe fn __emplace_unique_module_type_index(
        &self,
        __args: Ptr<FunctionSig>,
        __args_2: Ptr<ModuleTypeIndex>,
    ) -> pair<__hash_iterator<Ptr<HashNodeModuleTypeIndex>>, bool> {
        __try_key_extraction_function_sig(
            HashTableEmplaceUniqueClosureModuleTypeIndex { this_: self.p(), _of: PhantomData },
            move |__args2: Ptr<FunctionSig>,
                  __args2_2: Ptr<ModuleTypeIndex>|
                  -> pair<__hash_iterator<Ptr<HashNodeModuleTypeIndex>>, bool> {
                rt::scoped!(unique_ptr_2<HashNodeModuleTypeIndex, __hash_node_destructor<ZoneAllocator<HashNodeModuleTypeIndex>>>, h = self.__construct_node_module_type_index(__args2, __args2_2));
                let r = self.__node_insert_unique(h.get());
                if r.second {
                    h.release();
                }
                r
            },
            __args,
            __args_2,
        )
    }

    pub unsafe fn __construct_node_module_type_index(
        &self,
        __args: Ptr<FunctionSig>,
        __args_2: Ptr<ModuleTypeIndex>,
    ) -> unique_ptr_2<HashNodeModuleTypeIndex, __hash_node_destructor<ZoneAllocator<HashNodeModuleTypeIndex>>> {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<
            HashNodeModuleTypeIndex,
            __hash_node_destructor<ZoneAllocator<HashNodeModuleTypeIndex>>,
        >>::with_ptr_move(
            allocator_traits::<ZoneAllocator<HashNodeModuleTypeIndex>>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_hash_node::<
            Ptr<FunctionSig>,
            Ptr<ModuleTypeIndex>,
            _,
            _,
            _,
            _,
            _,
            _,
            ZoneAllocator<HashNodeModuleTypeIndex>,
        >(h.deref(), /* hash = */ 0, na, __args, *__args_2);
        h.get_deleter().m().__value_constructed = true;
        h.m().__hash = self.hash_function_mut().call_function_sig(h.__get_value());
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_hash_module_type_index(
        &self,
        __hash: usize,
        __args: Ptr<FunctionSig>,
        __args_2: Ptr<ModuleTypeIndex>,
    ) -> unique_ptr_2<HashNodeModuleTypeIndex, __hash_node_destructor<ZoneAllocator<HashNodeModuleTypeIndex>>> {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<
            HashNodeModuleTypeIndex,
            __hash_node_destructor<ZoneAllocator<HashNodeModuleTypeIndex>>,
        >>::with_ptr_move(
            allocator_traits::<ZoneAllocator<HashNodeModuleTypeIndex>>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        __construct_at_with_4_args::<
            HashNodeModuleTypeIndex,
            usize,
            Ptr<ZoneAllocator<HashNodeModuleTypeIndex>>,
            Ptr<FunctionSig>,
            ModuleTypeIndex,
            ZoneAllocator<HashNodeModuleTypeIndex>,
            Ptr<FunctionSig>,
            Ptr<ModuleTypeIndex>,
        >(h.deref(), /* hash = */ __hash, na, __args, *__args_2);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl HashTableNativeContextTagInfo {
    #[inline]
    pub unsafe fn __emplace_unique_native_context_tag_info(
        &self,
        __args: Ptr<TaggedUnion<JSPrototype>>,
        __args_2: Ptr<NativeContextTagInfo>,
    ) -> pair<__hash_iterator<Ptr<HashNodeNativeContextTagInfo>>, bool> {
        __try_key_extraction_2::<TaggedHeapObject, _, _, _, _, _, _, _, _, _>(
            HashTableEmplaceUniqueClosureNativeContextTagInfoJSPrototype { this_: self.p(), _of: PhantomData },
            move |__args2: TaggedUnion<JSPrototype>,
                  __args2_2: NativeContextTagInfo|
                  -> pair<__hash_iterator<Ptr<HashNodeNativeContextTagInfo>>, bool> {
                rt::scoped!(unique_ptr_2<HashNodeNativeContextTagInfo, __hash_node_destructor<allocator<HashNodeNativeContextTagInfo>>>, h = self.__construct_node_2::<TaggedUnion<JSPrototype>, NativeContextTagInfo, _, _>(__args2, __args2_2));
                let r = self.__node_insert_unique(h.get());
                if r.second {
                    h.release();
                }
                r
            },
            *__args,
            *__args_2,
        )
    }
}

impl HashTablePropertyPreview {
    #[inline]
    pub unsafe fn __emplace_unique_string16(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<String16>>>,
        __args_3: Ptr<tuple_0>,
    ) -> pair<__hash_iterator<Ptr<HashNodePropertyPreview>>, bool> {
        __try_key_extraction_string16(
            HashTableEmplaceUniqueClosureString16Move { this_: self.p(), _of: PhantomData },
            move |__args2: Ptr<piecewise_construct_t>,
                  __args2_2: Ptr<tuple_1<Ptr<String16>>>,
                  __args2_3: Ptr<tuple_0>|
                  -> pair<__hash_iterator<Ptr<HashNodePropertyPreview>>, bool> {
                rt::scoped!(unique_ptr_2<HashNodePropertyPreview, __hash_node_destructor<allocator<HashNodePropertyPreview>>>, h = self.__construct_node_string16(__args2, __args2_2, __args2_3));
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

    pub unsafe fn __construct_node_string16(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<String16>>>,
        __args_3: Ptr<tuple_0>,
    ) -> unique_ptr_2<HashNodePropertyPreview, __hash_node_destructor<allocator<HashNodePropertyPreview>>> {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<HashNodePropertyPreview, __hash_node_destructor<allocator<HashNodePropertyPreview>>>>::with_ptr_move(allocator_traits::<allocator<HashNodePropertyPreview>>::allocate(na, 1), __hash_node_destructor::new(na, false));
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_string16_hash_value_type_i32(h.deref(), /* hash = */ 0, *na, *__args, *__args_2, *__args_3);
        h.get_deleter().m().__value_constructed = true;
        h.m().__hash = self.hash_function_mut().call(h.__get_value());
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_hash_string16(
        &self,
        __hash: usize,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<String16>>>,
        __args_3: Ptr<tuple_0>,
    ) -> unique_ptr_2<HashNodePropertyPreview, __hash_node_destructor<allocator<HashNodePropertyPreview>>> {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<HashNodePropertyPreview, __hash_node_destructor<allocator<HashNodePropertyPreview>>>>::with_ptr_move(allocator_traits::<allocator<HashNodePropertyPreview>>::allocate(na, 1), __hash_node_destructor::new(na, false));
        let _h = rt::guard(h.p());
        __construct_at_string16_hash_value_type_usize(
            h.deref(),
            /* hash = */ __hash,
            *na,
            *__args,
            *__args_2,
            *__args_3,
        );
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl HashTableAbstractCode {
    #[inline]
    pub unsafe fn __emplace_unique_abstract_code(
        &self,
        __args: Ptr<Tagged<SharedFunctionInfo>>,
        __args_2: Ptr<Tagged<AbstractCode>>,
    ) -> pair<__hash_iterator<Ptr<HashNodeAbstractCode>>, bool> {
        __try_key_extraction_2::<pair<Tagged<SharedFunctionInfo>, Tagged<AbstractCode>>, _, _, _, _, _, _, _, _, _>(
            HashTableEmplaceUniqueClosureAbstractCode { this_: self.p(), _of: PhantomData },
            move |__args2: Tagged<SharedFunctionInfo>,
                  __args2_2: Tagged<AbstractCode>|
                  -> pair<__hash_iterator<Ptr<HashNodeAbstractCode>>, bool> {
                rt::scoped!(unique_ptr_2<HashNodeAbstractCode, __hash_node_destructor<allocator<HashNodeAbstractCode>>>, h = self.__construct_node(__args2, __args2_2));
                let r = self.__node_insert_unique(h.get());
                if r.second {
                    h.release();
                }
                r
            },
            *__args,
            *__args_2,
        )
    }

    #[inline]
    pub unsafe fn with_hf(__hf: Ptr<EnumerateCompiledFunctionsClosure>, __eql: Ptr<EqualToSharedFunctionInfo>) -> Self {
        Self {
            __bucket_list: UniquePtrArraySharedFunctionInfo::with_ptrrtcvoid(
                Ptr::null(),
                Ptr::to(
                    &mut __bucket_list_deallocator::<allocator<Ptr<__hash_node_base<Ptr<HashNodeAbstractCode>>>>>::new(
                    ),
                ),
            ),
            __first_node: __hash_node_base::new(),
            __size: 0,
            __max_load_factor: 1.0,
            _of: PhantomData,
        }
    }

    pub unsafe fn __node_insert_unique(
        &self,
        __nd: Ptr<HashNodeAbstractCode>,
    ) -> pair<__hash_iterator<Ptr<HashNodeAbstractCode>>, bool> {
        __nd.m().__hash = self.hash_function_mut().call(*__nd.__get_value());
        let mut existing_node = self.__node_insert_unique_prepare(
            __hash_node_base::<Ptr<HashNodeAbstractCode>>::__hash(&*__nd),
            __nd.__get_value(),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            self.__node_insert_unique_perform(__nd);
            existing_node = __hash_node_base::<Ptr<HashNodeAbstractCode>>::__ptr(&*__nd);
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(existing_node), inserted)
    }

    pub unsafe fn __construct_node(
        &self,
        __args: Tagged<SharedFunctionInfo>,
        __args_2: Tagged<AbstractCode>,
    ) -> unique_ptr_2<HashNodeAbstractCode, __hash_node_destructor<allocator<HashNodeAbstractCode>>> {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<HashNodeAbstractCode, __hash_node_destructor<allocator<HashNodeAbstractCode>>>>::with_ptr_move(allocator_traits::<allocator<HashNodeAbstractCode>>::allocate(na, 1), __hash_node_destructor::new(na, false));
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_hash_node::<
            Ptr<Tagged<SharedFunctionInfo>>,
            Ptr<Tagged<AbstractCode>>,
            _,
            _,
            _,
            _,
            _,
            _,
            allocator<HashNodeAbstractCode>,
        >(h.deref(), /* hash = */ 0, *na, __args, __args_2);
        h.get_deleter().m().__value_constructed = true;
        h.m().__hash = self.hash_function_mut().call(*h.__get_value());
        core::mem::forget(_h);
        h
    }
}

impl HashTableU32 {
    #[inline]
    pub unsafe fn __emplace_unique_u32(&self, __args: Ptr<i32>) -> PairU32HashNodeHashIterator {
        __try_key_extraction_emplace_unique_closure_3::<u32, _, _, _, _, _, _>(
            HashTableEmplaceUniqueClosureU32I32 { this_: self.p(), _of: PhantomData },
            move |__args2: i32| -> PairU32HashNodeHashIterator {
                rt::scoped!(UniquePtrU32HashNode, h = self.__construct_node::<Ptr<i32>, _>(__args2));
                let r = self.__node_insert_unique(h.get());
                if r.second {
                    h.release();
                }
                r
            },
            *__args,
        )
    }
}

impl HashTableEmplaceUniqueClosureMemoryChunk {
    #[inline]
    pub unsafe fn call(
        &self,
        __key: Ptr<Ptr<MemoryChunk>>,
        __args2: Ptr<Ptr<MemoryChunk>>,
    ) -> PairMemoryChunkHashIterator {
        let hash = self.this_.hash_function_mut().call(*__key);
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<__hash_node_base<Ptr<__hash_node<Ptr<MemoryChunk>, Ptr<MemoryChunk>>>>>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash && self.this_.key_eq_mut().call_2(*nd.__upcast().__get_value(), *__key) {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            rt::scoped!(
                UniquePtrMemoryChunkHashNode,
                h = self.this_.__construct_node_hash::<Ptr<MemoryChunk>, _, false>(hash, *__args2)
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
        PairMemoryChunkHashIterator::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureCompilationDependency {
    #[inline]
    pub unsafe fn call(
        &self,
        __key: Ptr<Ptr<CompilationDependency>>,
        __args2: Ptr<Ptr<CompilationDependency>>,
    ) -> PairCompilationDependencyHashIterator {
        let hash = self.this_.hash_function_mut().call(*__key);
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd =
            Ptr::<__hash_node_base<Ptr<__hash_node<Ptr<CompilationDependency>, Ptr<CompilationDependency>>>>>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash && self.this_.key_eq_mut().call(*nd.__upcast().__get_value(), *__key) {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            rt::scoped!(
                UniquePtrCompilationDependency,
                h = self.this_.__construct_node_hash::<Ptr<Ptr<CompilationDependency>>>(hash, __args2)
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
        PairCompilationDependencyHashIterator::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureI32HashValueTypeV8DebuggerId {
    #[inline]
    pub unsafe fn call_i32(
        &self,
        __key: Ptr<i32>,
        __args2: Ptr<pair<i32, V8DebuggerId>>,
    ) -> pair<__hash_iterator<Ptr<HashNodeV8DebuggerId>>, bool> {
        let hash = self.this_.hash_function_mut().call_value(*__key);
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<__hash_node_base<Ptr<HashNodeV8DebuggerId>>>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash
                            && self.this_.key_eq_mut().call_value_3(nd.__upcast().__get_value(), *__key)
                        {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            rt::scoped!(unique_ptr_2<HashNodeV8DebuggerId, __hash_node_destructor<allocator<HashNodeV8DebuggerId>>>, h = self.this_.__construct_node_hash_pair(hash, __args2));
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
                pn.m().__next = __hash_node_base::<Ptr<HashNodeV8DebuggerId>>::__ptr(&*h.get());
                // fix up __bucket_list_
                *self.this_.__bucket_list.index(chash).m() = pn;
                if !h.__next.is_null() {
                    *self.this_.__bucket_list.index(__constrain_hash_2(h.__next.__hash(), bc)).m() =
                        __hash_node_base::<Ptr<HashNodeV8DebuggerId>>::__ptr(&*h.get());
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

impl HashTableEmplaceUniqueClosureI32PairTuple {
    #[inline]
    pub unsafe fn call_i32(
        &self,
        __key: Ptr<pair<i32, i8>>,
        __args2: Ptr<piecewise_construct_t>,
        __args2_2: Ptr<tuple_1<Ptr<pair<i32, i8>>>>,
        __args2_3: Ptr<tuple_0>,
    ) -> pair<__hash_iterator<Ptr<HashNodeNodeI32Pair>>, bool> {
        let hash = self.this_.hash_function_mut().call_value::<i32, i8>(__key);
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<__hash_node_base<Ptr<HashNodeNodeI32Pair>>>::null();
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
            rt::scoped!(unique_ptr_2<HashNodeNodeI32Pair, __hash_node_destructor<ZoneAllocator<HashNodeNodeI32Pair>>>, h = self.this_.__construct_node_hash_tuple(hash, __args2, __args2_2, __args2_3));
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
                pn.m().__next = __hash_node_base::<Ptr<HashNodeNodeI32Pair>>::__ptr(&*h.get());
                // fix up __bucket_list_
                *self.this_.__bucket_list.index(chash).m() = pn;
                if !h.__next.is_null() {
                    *self.this_.__bucket_list.index(__constrain_hash_2(h.__next.__hash(), bc)).m() =
                        __hash_node_base::<Ptr<HashNodeNodeI32Pair>>::__ptr(&*h.get());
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

impl HashTableEmplaceUniqueClosureIsizePair {
    #[inline]
    pub unsafe fn call_isize(
        &self,
        __key: Ptr<pair<isize, i8>>,
        __args2: Ptr<piecewise_construct_t>,
        __args2_2: Ptr<tuple_1<Ptr<pair<isize, i8>>>>,
        __args2_3: Ptr<tuple_0>,
    ) -> pair<__hash_iterator<Ptr<HashNodeNodeIsizePair>>, bool> {
        let hash = self.this_.hash_function_mut().call_value::<isize, i8>(__key);
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<__hash_node_base<Ptr<HashNodeNodeIsizePair>>>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash
                            && self.this_.key_eq_mut().call_value_3(nd.__upcast().__get_value(), *__key)
                        {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            rt::scoped!(unique_ptr_2<HashNodeNodeIsizePair, __hash_node_destructor<ZoneAllocator<HashNodeNodeIsizePair>>>, h = self.this_.__construct_node_hash_tuple(hash, __args2, __args2_2, __args2_3));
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
                pn.m().__next = __hash_node_base::<Ptr<HashNodeNodeIsizePair>>::__ptr(&*h.get());
                // fix up __bucket_list_
                *self.this_.__bucket_list.index(chash).m() = pn;
                if !h.__next.is_null() {
                    *self.this_.__bucket_list.index(__constrain_hash_2(h.__next.__hash(), bc)).m() =
                        __hash_node_base::<Ptr<HashNodeNodeIsizePair>>::__ptr(&*h.get());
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

impl HashTableEmplaceUniqueClosureValueNode {
    #[inline]
    pub unsafe fn call_value_node(
        &self,
        __key: Ptr<tuple_3<Ptr<ValueNode>>>,
        __args2: Ptr<piecewise_construct_t>,
        __args2_2: Ptr<tuple_1<Ptr<tuple_3<Ptr<ValueNode>>>>>,
        __args2_3: Ptr<tuple_0>,
    ) -> pair<__hash_iterator<Ptr<HashNodeNodeValueNode>>, bool> {
        let hash = self.this_.hash_function_mut().call_value::<Ptr<ValueNode>, i32>(__key);
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<__hash_node_base<Ptr<HashNodeNodeValueNode>>>::null();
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
            rt::scoped!(unique_ptr_2<HashNodeNodeValueNode, __hash_node_destructor<ZoneAllocator<HashNodeNodeValueNode>>>, h = self.this_.__construct_node_hash_tuple(hash, __args2, __args2_2, __args2_3));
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
                pn.m().__next = __hash_node_base::<Ptr<HashNodeNodeValueNode>>::__ptr(&*h.get());
                // fix up __bucket_list_
                *self.this_.__bucket_list.index(chash).m() = pn;
                if !h.__next.is_null() {
                    *self.this_.__bucket_list.index(__constrain_hash_2(h.__next.__hash(), bc)).m() =
                        __hash_node_base::<Ptr<HashNodeNodeValueNode>>::__ptr(&*h.get());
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

impl HashTableEmplaceUniqueClosureCodeEntryAndPosition {
    #[inline]
    pub unsafe fn call(
        &self,
        __key: Ptr<CodeEntryAndPosition>,
        __args2: Ptr<piecewise_construct_t>,
        __args2_2: Ptr<tuple_1<Ptr<CodeEntryAndPosition>>>,
        __args2_3: Ptr<tuple_0>,
    ) -> pair<__hash_iterator<Ptr<HashNodeProfileNode>>, bool> {
        let hash = self.this_.hash_function_mut().call_value(*__key);
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<__hash_node_base<Ptr<HashNodeProfileNode>>>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash
                            && self.this_.key_eq_mut().call_value(nd.__upcast().__get_value(), *__key)
                        {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            rt::scoped!(unique_ptr_2<HashNodeProfileNode, __hash_node_destructor<allocator<HashNodeProfileNode>>>, h = self.this_.__construct_node_hash_piecewise_construct_t_tuple_2::<tuple_0>(hash, *__args2, *__args2_2, *__args2_3));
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
                pn.m().__next = __hash_node_base::<Ptr<HashNodeProfileNode>>::__ptr(&*h.get());
                // fix up __bucket_list_
                *self.this_.__bucket_list.index(chash).m() = pn;
                if !h.__next.is_null() {
                    *self.this_.__bucket_list.index(__constrain_hash_2(h.__next.__hash(), bc)).m() =
                        __hash_node_base::<Ptr<HashNodeProfileNode>>::__ptr(&*h.get());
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

impl HashTableEmplaceUniqueClosureModuleTypeIndex {
    #[inline]
    pub unsafe fn call_function_sig(
        &self,
        __key: Ptr<FunctionSig>,
        __args2: Ptr<FunctionSig>,
        __args2_2: Ptr<ModuleTypeIndex>,
    ) -> pair<__hash_iterator<Ptr<HashNodeModuleTypeIndex>>, bool> {
        let hash = self.this_.hash_function_mut().call_value_3(__key);
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<__hash_node_base<Ptr<HashNodeModuleTypeIndex>>>::null();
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
            rt::scoped!(unique_ptr_2<HashNodeModuleTypeIndex, __hash_node_destructor<ZoneAllocator<HashNodeModuleTypeIndex>>>, h = self.this_.__construct_node_hash_module_type_index(hash, __args2, __args2_2));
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
                pn.m().__next = __hash_node_base::<Ptr<HashNodeModuleTypeIndex>>::__ptr(&*h.get());
                // fix up __bucket_list_
                *self.this_.__bucket_list.index(chash).m() = pn;
                if !h.__next.is_null() {
                    *self.this_.__bucket_list.index(__constrain_hash_2(h.__next.__hash(), bc)).m() =
                        __hash_node_base::<Ptr<HashNodeModuleTypeIndex>>::__ptr(&*h.get());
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

impl HashTableEmplaceUniqueClosurePropertyAccessTarget {
    #[inline]
    pub unsafe fn call(
        &self,
        __key: Ptr<PropertyAccessTarget>,
        __args2: Ptr<pair<PropertyAccessTarget, PropertyAccessInfo>>,
    ) -> pair<__hash_iterator<Ptr<HashNodePropertyAccessInfo>>, bool> {
        let hash = self.this_.hash_function_mut().call_value(__key);
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<__hash_node_base<Ptr<HashNodePropertyAccessInfo>>>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash && self.this_.key_eq_mut().call_value(nd.__upcast().__get_value(), __key)
                        {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            rt::scoped!(unique_ptr_2<HashNodePropertyAccessInfo, __hash_node_destructor<ZoneAllocator<HashNodePropertyAccessInfo>>>, h = self.this_.__construct_node_hash_usize::<pair<PropertyAccessTarget, PropertyAccessInfo>>(hash, __args2));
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
                pn.m().__next = __hash_node_base::<Ptr<HashNodePropertyAccessInfo>>::__ptr(&*h.get());
                // fix up __bucket_list_
                *self.this_.__bucket_list.index(chash).m() = pn;
                if !h.__next.is_null() {
                    *self.this_.__bucket_list.index(__constrain_hash_2(h.__next.__hash(), bc)).m() =
                        __hash_node_base::<Ptr<HashNodePropertyAccessInfo>>::__ptr(&*h.get());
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

impl HashTableEmplaceUniqueClosureStackEntryWrapperCacheKey {
    #[inline]
    pub unsafe fn call_stack_entry_wrapper_cache_key(
        &self,
        __key: Ptr<StackEntryWrapperCacheKey>,
        __args2: Ptr<piecewise_construct_t>,
        __args2_2: Ptr<tuple_1<Ptr<StackEntryWrapperCacheKey>>>,
        __args2_3: Ptr<tuple_0>,
    ) -> pair<__hash_iterator<Ptr<HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>>, bool> {
        let hash = self.this_.hash_function_mut().call_value(__key);
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<__hash_node_base<Ptr<HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>>>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash
                            && self.this_.key_eq_mut().call_value_3(nd.__upcast().__get_value(), *__key)
                        {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            rt::scoped!(unique_ptr_2<HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey, __hash_node_destructor<allocator<HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>>>, h = self.this_.__construct_node_hash_piecewise_construct_t_tuple::<tuple_0>(hash, __args2, __args2_2, __args2_3));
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
                pn.m().__next =
                    __hash_node_base::<Ptr<HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>>::__ptr(
                        &*h.get(),
                    );
                // fix up __bucket_list_
                *self.this_.__bucket_list.index(chash).m() = pn;
                if !h.__next.is_null() {
                    *self.this_.__bucket_list.index(__constrain_hash_2(h.__next.__hash(), bc)).m() =
                        __hash_node_base::<Ptr<HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>>::__ptr(
                            &*h.get(),
                        );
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

impl HashTableEmplaceUniqueClosureString16Move {
    #[inline]
    pub unsafe fn call_string16(
        &self,
        __key: Ptr<String16>,
        __args2: Ptr<piecewise_construct_t>,
        __args2_2: Ptr<tuple_1<Ptr<String16>>>,
        __args2_3: Ptr<tuple_0>,
    ) -> pair<__hash_iterator<Ptr<HashNodePropertyPreview>>, bool> {
        let hash = self.this_.hash_function_mut().call_value(__key);
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<__hash_node_base<Ptr<HashNodePropertyPreview>>>::null();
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
            rt::scoped!(unique_ptr_2<HashNodePropertyPreview, __hash_node_destructor<allocator<HashNodePropertyPreview>>>, h = self.this_.__construct_node_hash_string16(hash, __args2, __args2_2, __args2_3));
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
                pn.m().__next = __hash_node_base::<Ptr<HashNodePropertyPreview>>::__ptr(&*h.get());
                // fix up __bucket_list_
                *self.this_.__bucket_list.index(chash).m() = pn;
                if !h.__next.is_null() {
                    *self.this_.__bucket_list.index(__constrain_hash_2(h.__next.__hash(), bc)).m() =
                        __hash_node_base::<Ptr<HashNodePropertyPreview>>::__ptr(&*h.get());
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

impl HashTableEmplaceUniqueClosureCodeEntry {
    #[inline]
    pub unsafe fn call(&self, __key: Ptr<Ptr<CodeEntry>>, __args2: Ptr<Ptr<CodeEntry>>) -> PairCodeEntryHashIterator {
        let hash = self.this_.hash_function_mut().call(*__key);
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<__hash_node_base<Ptr<__hash_node<Ptr<CodeEntry>, Ptr<CodeEntry>>>>>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash && self.this_.key_eq_mut().call(*nd.__upcast().__get_value(), *__key) {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            rt::scoped!(
                UniquePtrCodeEntry,
                h = self.this_.__construct_node_hash::<Ptr<Ptr<CodeEntry>>, _, false>(hash, *__args2)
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
        PairCodeEntryHashIterator::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureHeapObjectHandle {
    #[inline]
    pub unsafe fn call(
        &self,
        __key: Ptr<Handle_2<HeapObject>>,
        __args2: Ptr<Handle_2<HeapObject>>,
    ) -> pair<HashIteratorHeapObject, bool> {
        let hash = self.this_.hash_function_mut().call(*__key);
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<HashNodeBaseHeapObject>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash && self.this_.key_eq_mut().call(*nd.__upcast().__get_value(), *__key) {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            rt::scoped!(
                UniquePtrHeapObjectHandle,
                h = self.this_.__construct_node_hash::<Ptr<Handle_2<HeapObject>>, _, false>(hash, *__args2)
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
        pair::with_u1(HashIteratorHeapObject::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureStringHandleHash {
    #[inline]
    pub unsafe fn call(
        &self,
        __key: Ptr<Handle_2<String>>,
        __args2: Ptr<Handle_2<String>>,
    ) -> pair<HashIteratorString, bool> {
        let hash = self.this_.hash_function_mut().call(*__key);
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<HashNodeBaseString>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash && self.this_.key_eq_mut().call(*nd.__upcast().__get_value(), *__key) {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            rt::scoped!(
                UniquePtrStringHandle,
                h = self.this_.__construct_node_hash::<Ptr<Handle_2<String>>>(hash, __args2)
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
        pair::with_u1(HashIteratorString::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureStringStringHandleHash {
    #[inline]
    pub unsafe fn call(
        &self,
        __key: Ptr<Handle_2<String>>,
        __args2: Ptr<Handle_2<String>>,
    ) -> pair<HashIteratorString, bool> {
        let hash = self.this_.hash_function_mut().call(DirectHandle::from_handle(*__key));
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<HashNodeBaseString>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash
                            && self.this_.key_eq_mut().call(
                                DirectHandle::from_handle(*nd.__upcast().__get_value()),
                                DirectHandle::from_handle(*__key),
                            )
                        {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            rt::scoped!(
                UniquePtrStringHandle,
                h = self.this_.__construct_node_hash::<Ptr<Handle_2<String>>>(hash, __args2)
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
        pair::with_u1(HashIteratorString::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureHeapObjectTaggedHeapObject {
    #[inline]
    pub unsafe fn call(
        &self,
        __key: Ptr<TaggedHeapObject>,
        __args2: Ptr<TaggedHeapObject>,
    ) -> PairHeapObjectHashIterator {
        let hash = self.this_.hash_function_mut().call(TaggedObject::from_tagged_impl(__key.base));
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<__hash_node_base<Ptr<__hash_node<TaggedHeapObject, TaggedHeapObject>>>>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash
                            && self.this_.key_eq_mut().call_heap_object(*nd.__upcast().__get_value(), *__key)
                        {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            rt::scoped!(
                UniquePtrHeapObjectTagged,
                h = self.this_.__construct_node_hash::<Ptr<TaggedHeapObject>, _, false>(hash, *__args2)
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
        PairHeapObjectHashIterator::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureObject {
    #[inline]
    pub unsafe fn call(&self, __key: Ptr<TaggedObject>, __args2: Ptr<TaggedObject>) -> PairObjectHashIterator {
        let hash = self.this_.hash_function_mut().call(*__key);
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<__hash_node_base<Ptr<__hash_node<TaggedObject, TaggedObject>>>>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash
                            && self.this_.key_eq_mut().call_object(*nd.__upcast().__get_value(), *__key)
                        {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            rt::scoped!(
                UniquePtrObjectTagged,
                h = self.this_.__construct_node_hash::<TaggedObject, _, false>(hash, *__args2)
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
        PairObjectHashIterator::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureSourceTextModule {
    #[inline]
    pub unsafe fn call(
        &self,
        __key: Ptr<Tagged<SourceTextModule>>,
        __args2: Ptr<Tagged<SourceTextModule>>,
    ) -> pair<HashIteratorSourceTextModule, bool> {
        let hash = self.this_.hash_function_mut().call(Tagged::from_tagged(*__key));
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<HashNodeBaseSourceTextModule>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash
                            && self.this_.key_eq_mut().call_tagged(*nd.__upcast().__get_value(), *__key)
                        {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            rt::scoped!(
                UniquePtrSourceTextModuleTagged,
                h = self.this_.__construct_node_hash::<Ptr<Tagged<SourceTextModule>>>(hash, __args2)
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
        pair::with_u1(HashIteratorSourceTextModule::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureNodeNodeHashCode {
    #[inline]
    pub unsafe fn call(
        &self,
        __key: Ptr<Ptr<node::Node>>,
        __args2: Ptr<Ptr<node::Node>>,
    ) -> PairNodeHashNodeHashIterator {
        let hash = self.this_.hash_function_mut().call(*__key);
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<__hash_node_base<Ptr<__hash_node<Ptr<node::Node>, Ptr<node::Node>>>>>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash && self.this_.key_eq_mut().call(*nd.__upcast().__get_value(), *__key) {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            rt::scoped!(
                UniquePtrNodeHashNodeZoneAllocator,
                h = self.this_.__construct_node_hash::<Ptr<Ptr<node::Node>>>(hash, __args2)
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
        PairNodeHashNodeHashIterator::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureOpIndexZoneAllocator {
    #[inline]
    pub unsafe fn call(&self, __key: Ptr<OpIndex>, __args2: Ptr<OpIndex>) -> PairOpIndexHashNodeHashIterator {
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
                UniquePtrOpIndexHashNodeZoneAllocator,
                h = self.this_.__construct_node_hash::<Ptr<OpIndex>>(hash, __args2)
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

impl HashTableEmplaceUniqueClosureString16 {
    #[inline]
    pub unsafe fn call(&self, __key: Ptr<String16>, __args2: Ptr<String16>) -> PairString16HashNodeHashIterator {
        let hash = self.this_.hash_function_mut().call(__key);
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<__hash_node_base<Ptr<__hash_node<String16, String16>>>>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash
                            && self.this_.key_eq_mut().call_string16(nd.__upcast().__get_value(), __key)
                        {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            rt::scoped!(
                UniquePtrString16HashNode,
                h = self.this_.__construct_node_hash::<Ptr<String16>, _, false>(hash, __args2)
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
        PairString16HashNodeHashIterator::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

impl HashTableCpuProfiler {
    #[inline]
    pub unsafe fn __rehash_multi(&self, __n: usize) { self.__rehash::<false>(__n); }

    /// Prepare the container for an insertion of the value __cp_val with the hash
    /// __cp_hash. This does a lookup into the container to see if __cp_value is
    /// already present, and performs a rehash if necessary. Returns a pointer to the
    /// last occurrence of __cp_val in the map.
    ///
    /// Note that this function does forward exceptions if key_eq() throws, and never
    /// mutates __value or actually inserts into the map.
    pub unsafe fn __node_insert_multi_prepare(
        &self,
        __cp_hash: usize,
        __cp_val: Ptr<pair<Ptr<Isolate>, Ptr<CpuProfiler>>>,
    ) -> Ptr<__hash_node_base<Ptr<HashNodeCpuProfiler>>> {
        let mut bc = self.bucket_count();
        if (*self.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.max_load_factor_mut() || bc == 0 {
            self.__rehash_multi(2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(
                rt::f32_to_usize(ceil_2((*self.size_mut()).wrapping_add(1) as f32 / *self.max_load_factor_mut())),
            ));
            bc = self.bucket_count();
        }
        let chash = __constrain_hash_2(__cp_hash, bc);
        let mut pn = *self.__bucket_list.index(chash);
        if !pn.is_null() {
            let mut found = false;
            while !pn.__next.is_null() && __constrain_hash_2(pn.__next.__hash(), bc) == chash {
                //      __found    key_eq()     action
                //      false       false       loop
                //      true        true        loop
                //      false       true        set __found to true
                //      true        false       break
                if found
                    != (pn.__next.__hash() == __cp_hash
                        && self.key_eq_mut().call_3(*pn.__next.__upcast().__get_value(), *__cp_val))
                {
                    if !found {
                        found = true;
                    } else {
                        break;
                    }
                }
                pn = pn.__next;
            }
        }
        pn
    }

    /// Insert the node __cp into the container after __pn (which is the last node in
    /// the bucket that compares equal to __cp). Rehashing, and checking for
    /// uniqueness has already been performed (in __node_insert_multi_prepare), so
    /// all we need to do is update the bucket and size(). Assumes that __cp->__hash
    /// is up-to-date.
    pub unsafe fn __node_insert_multi_perform(
        &self,
        __cp: Ptr<HashNodeCpuProfiler>,
        mut __pn: Ptr<__hash_node_base<Ptr<HashNodeCpuProfiler>>>,
    ) {
        let bc = self.bucket_count();
        let chash = __constrain_hash_2(__cp.__hash, bc);
        if __pn.is_null() {
            __pn = self.__first_node.__ptr();
            __cp.m().__next = __pn.__next;
            __pn.m().__next = __hash_node_base::<Ptr<HashNodeCpuProfiler>>::__ptr(&*__cp);
            // fix up __bucket_list_
            *self.__bucket_list.index(chash).m() = __pn;
            if !__cp.__next.is_null() {
                *self.__bucket_list.index(__constrain_hash_2(__cp.__next.__hash(), bc)).m() =
                    __hash_node_base::<Ptr<HashNodeCpuProfiler>>::__ptr(&*__cp);
            }
        } else {
            __cp.m().__next = __pn.__next;
            __pn.m().__next = __hash_node_base::<Ptr<HashNodeCpuProfiler>>::__ptr(&*__cp);
            if !__cp.__next.is_null() {
                let nhash = __constrain_hash_2(__cp.__next.__hash(), bc);
                if nhash != chash {
                    *self.__bucket_list.index(nhash).m() = __hash_node_base::<Ptr<HashNodeCpuProfiler>>::__ptr(&*__cp);
                }
            }
        }
        let p = self.size_mut();
        *p.m() = (*p).wrapping_add(1);
    }

    pub unsafe fn __node_insert_multi(
        &self,
        __cp: Ptr<HashNodeCpuProfiler>,
    ) -> __hash_iterator<Ptr<HashNodeCpuProfiler>> {
        __cp.m().__hash = self.hash_function_mut().call(*__cp.__get_value());
        let pn = self.__node_insert_multi_prepare(
            __hash_node_base::<Ptr<HashNodeCpuProfiler>>::__hash(&*__cp),
            __cp.__get_value(),
        );
        self.__node_insert_multi_perform(__cp, pn);
        __hash_iterator::with_node(__hash_node_base::<Ptr<HashNodeCpuProfiler>>::__ptr(&*__cp))
    }

    pub unsafe fn __emplace_multi(
        &self,
        __args: Ptr<Isolate>,
        __args_2: Ptr<CpuProfiler>,
    ) -> __hash_iterator<Ptr<HashNodeCpuProfiler>> {
        rt::scoped!(unique_ptr_2<HashNodeCpuProfiler, __hash_node_destructor<allocator<HashNodeCpuProfiler>>>, h = self.__construct_node::<Ptr<Ptr<Isolate>>, Ptr<Ptr<CpuProfiler>>, _, _>(__args, __args_2));
        let r = self.__node_insert_multi(h.get());
        h.release();
        r
    }

    pub unsafe fn __do_rehash_no_unique_keys(&self, __bucket_count: usize) {
        let ptr_alloc = self.__bucket_list.get_deleter_mut().__alloc_mut();
        self.__bucket_list.reset_with_ptr(if __bucket_count > 0 {
            allocator_traits::<allocator<Ptr<__hash_node_base<Ptr<HashNodeCpuProfiler>>>>>::allocate(
                ptr_alloc,
                __bucket_count,
            )
        } else {
            Ptr::null()
        });
        *self.__bucket_list.get_deleter_mut().size_mut().m() = __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *self.__bucket_list.index(__i).m() = Ptr::null();
        }
        let mut pp = self.__first_node.__ptr();
        let mut cp = pp.__next;
        if cp.is_null() {
            return;
        }
        let mut chash = __constrain_hash_2(cp.__hash(), __bucket_count);
        *self.__bucket_list.index(chash).m() = pp;
        let mut phash = chash;
        pp = cp;
        cp = cp.__next;
        while !cp.is_null() {
            chash = __constrain_hash_2(cp.__hash(), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*self.__bucket_list.index(chash)).is_null() {
                *self.__bucket_list.index(chash).m() = pp;
                pp = cp;
                phash = chash;
            } else {
                let mut np = cp;
                while !np.__next.is_null()
                    && self.key_eq_mut().call_3(*cp.__upcast().__get_value(), *np.__next.__upcast().__get_value())
                {
                    np = np.__next;
                }
                pp.m().__next = np.__next;
                np.m().__next = (*self.__bucket_list.index(chash)).__next;
                (*self.__bucket_list.index(chash)).m().__next = cp;
            }
            cp = pp.__next;
        }
    }

    pub unsafe fn __equal_range_multi(
        &self,
        __k: Ptr<Ptr<Isolate>>,
    ) -> pair<__hash_iterator<Ptr<HashNodeCpuProfiler>>, __hash_iterator<Ptr<HashNodeCpuProfiler>>> {
        let i = self.find_mut(__k);
        let j = i;
        if ne(i, self.end_mut()) {
            let e = self.end_mut();
            loop {
                j.inc();
                if !(ne(j, e) && self.key_eq_mut().call_value(*j.deref(), *__k)) {
                    break;
                }
            }
        }
        pair::with_u1(i, j)
    }
}

impl HashTableTraceStateObserver {
    #[inline]
    pub unsafe fn __assign_value_trace_state_observer(
        &self,
        __lhs: Ptr<Ptr<TraceStateObserver>>,
        __rhs: Ptr<TraceStateObserver>,
    ) {
        *__lhs.m() = __rhs;
    }

    pub unsafe fn assign(&self, __other: Ptr<Self>) -> Ptr<Self> {
        if self.p() == __other {
            return self.p();
        }
        self.hash_function_mut().assign(*__other.hash_function());
        self.key_eq_mut().assign(*__other.key_eq());
        *self.max_load_factor_mut().m() = __other.max_load_factor();
        if __other.size() == 0 {
            self.clear();
            return self.p();
        }
        let bucket_count = __other.bucket_count();
        if bucket_count != self.bucket_count() {
            let bucket_list_del = self.__bucket_list.get_deleter_mut();
            self.__bucket_list.reset_with_ptr(AllocatorTraitsTraceStateObserver::allocate(
                bucket_list_del.__alloc_mut(),
                bucket_count,
            ));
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
        self.__assign_value_trace_state_observer(next.__get_value(), *other_iter.__upcast().__get_value());
        next.m().__hash = other_iter.__hash();
        let mut current_chash = __constrain_hash_2(own_iter.__next.__hash(), bucket_count);
        *self.__bucket_list.index(current_chash).m() = own_iter;
        other_iter = other_iter.__next;
        own_iter = own_iter.__next;
        // Go through the nodes of the incoming hash table and copy then into the destination hash table, reusing as many
        // existing nodes as posssible in the destination.
        while !other_iter.is_null() && !own_iter.__next.is_null() {
            let next_2 = own_iter.__next.__upcast();
            self.__assign_value_trace_state_observer(next_2.__get_value(), *other_iter.__upcast().__get_value());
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
}

impl __hash_table<Ptr<CodeEntry>, CodeEntryHasher, CodeEntryEquals> {
    pub unsafe fn __move_assign(&self, __u: Ptr<Self>, p2: false_type) {
        self.clear();
        self.__bucket_list.reset_with_ptr(__u.__bucket_list.release());
        *self.__bucket_list.get_deleter_mut().size_mut().m() = *__u.__bucket_list.get_deleter_mut().size_mut();
        *__u.__bucket_list.get_deleter_mut().size_mut().m() = 0;
        self.__move_assign_alloc(__u);
        *self.size_mut().m() = *__u.size_mut();
        *self.max_load_factor_mut().m() = *__u.max_load_factor_mut();
        self.m().__first_node.__next = __u.__first_node.__next;
        if *self.size_mut() > 0 {
            *self.__bucket_list.index(__constrain_hash_2(self.__first_node.__next.__hash(), self.bucket_count())).m() =
                self.__first_node.__ptr();
            __u.m().__first_node.__next = Ptr::null();
            *__u.size_mut().m() = 0;
        }
    }

    /// Prepare the container for an insertion of the value __value with the hash
    /// __hash. This does a lookup into the container to see if __value is already
    /// present, and performs a rehash if necessary. Returns a pointer to the
    /// existing element if it exists, otherwise nullptr.
    ///
    /// Note that this function does forward exceptions if key_eq() throws, and never
    /// mutates __value or actually inserts into the map.
    pub unsafe fn __node_insert_unique_prepare(
        &self,
        __hash: usize,
        __value: Ptr<Ptr<CodeEntry>>,
    ) -> Ptr<__hash_node_base<Ptr<__hash_node<Ptr<CodeEntry>, Ptr<CodeEntry>>>>> {
        let bc = self.bucket_count();
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *self.__bucket_list.index(chash);
            if !ndptr.is_null() {
                ndptr = ndptr.__next;
                while !ndptr.is_null() && (ndptr.__hash() == __hash || __constrain_hash_2(ndptr.__hash(), bc) == chash)
                {
                    if ndptr.__hash() == __hash && self.key_eq_mut().call(*ndptr.__upcast().__get_value(), *__value) {
                        return ndptr;
                    }
                    ndptr = ndptr.__next;
                }
            }
        }
        if (*self.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.max_load_factor_mut() || bc == 0 {
            self.__rehash_unique(2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(
                rt::f32_to_usize(ceil_2((*self.size_mut()).wrapping_add(1) as f32 / *self.max_load_factor_mut())),
            ));
        }
        Ptr::null()
    }

    pub unsafe fn __node_insert_unique(
        &self,
        __nd: Ptr<__hash_node<Ptr<CodeEntry>, Ptr<CodeEntry>>>,
    ) -> PairCodeEntryHashIterator {
        __nd.m().__hash = self.hash_function_mut().call(*__nd.__get_value());
        let mut existing_node = self.__node_insert_unique_prepare(__nd.__hash(), __nd.__get_value());
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            self.__node_insert_unique_perform(__nd);
            existing_node = __nd.__ptr();
            inserted = true;
        }
        PairCodeEntryHashIterator::with_u1(__hash_iterator::with_node(existing_node), inserted)
    }

    pub unsafe fn find_mut(
        &self,
        __k: Ptr<Ptr<CodeEntry>>,
    ) -> __hash_iterator<Ptr<__hash_node<Ptr<CodeEntry>, Ptr<CodeEntry>>>> {
        let bc = self.bucket_count();
        if bc != 0 && *self.size_mut() != 0 {
            let hash = self.hash_function_mut().call(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *self.__bucket_list.index(chash);
            if !nd.is_null() {
                nd = nd.__next;
                while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                    if nd.__hash() == hash && self.key_eq_mut().call(*nd.__upcast().__get_value(), *__k) {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = nd.__next;
                }
            }
        }
        self.end_mut()
    }

    pub unsafe fn __construct_node(&self, __args: Ptr<CodeEntry>) -> UniquePtrCodeEntry {
        let na = self.__node_alloc_mut();
        let mut h = UniquePtrCodeEntry::with_ptr_move(
            allocator_traits::<allocator<__hash_node<Ptr<CodeEntry>, Ptr<CodeEntry>>>>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_hash_node_2::<
            Ptr<Ptr<CodeEntry>>,
            _,
            _,
            _,
            _,
            allocator<__hash_node<Ptr<CodeEntry>, Ptr<CodeEntry>>>,
            false,
        >(h.deref(), /* hash = */ 0, *na, __args);
        h.get_deleter().m().__value_constructed = true;
        h.arrow().m().__hash = self.hash_function_mut().call(*h.arrow().__get_value());
        core::mem::forget(_h);
        h
    }
}

impl
    HashTableZoneAllocator<
        Ptr<CompilationDependency>,
        CompilationDependencyHash,
        CompilationDependencyEqual,
        Ptr<CompilationDependency>,
    >
{
    pub unsafe fn __node_insert_unique_prepare(
        &self,
        __hash: usize,
        __value: Ptr<Ptr<CompilationDependency>>,
    ) -> Ptr<__hash_node_base<Ptr<__hash_node<Ptr<CompilationDependency>, Ptr<CompilationDependency>>>>> {
        let bc = self.bucket_count();
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *self.__bucket_list.index(chash);
            if !ndptr.is_null() {
                ndptr = ndptr.__next;
                while !ndptr.is_null() && (ndptr.__hash() == __hash || __constrain_hash_2(ndptr.__hash(), bc) == chash)
                {
                    if ndptr.__hash() == __hash && self.key_eq_mut().call(*ndptr.__upcast().__get_value(), *__value) {
                        return ndptr;
                    }
                    ndptr = ndptr.__next;
                }
            }
        }
        if (*self.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.max_load_factor_mut() || bc == 0 {
            self.__rehash_unique(2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(
                rt::f32_to_usize(ceil_2((*self.size_mut()).wrapping_add(1) as f32 / *self.max_load_factor_mut())),
            ));
        }
        Ptr::null()
    }

    pub unsafe fn __node_insert_unique(
        &self,
        __nd: Ptr<__hash_node<Ptr<CompilationDependency>, Ptr<CompilationDependency>>>,
    ) -> PairCompilationDependencyHashIterator {
        __nd.m().__hash = self.hash_function_mut().call(*__nd.__get_value());
        let mut existing_node = self.__node_insert_unique_prepare(__nd.__hash(), __nd.__get_value());
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            self.__node_insert_unique_perform(__nd);
            existing_node = __nd.__ptr();
            inserted = true;
        }
        PairCompilationDependencyHashIterator::with_u1(__hash_iterator::with_node(existing_node), inserted)
    }

    pub unsafe fn __construct_node(&self, __args: Ptr<Ptr<CompilationDependency>>) -> UniquePtrCompilationDependency {
        let na = self.__node_alloc_mut();
        let mut h = UniquePtrCompilationDependency::with_ptr_move(allocator_traits::<ZoneAllocator<__hash_node<Ptr<CompilationDependency>, Ptr<CompilationDependency>>>>::allocate(na, 1), __hash_node_destructor::new(na, false));
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_hash_node_2::<
            Ptr<Ptr<CompilationDependency>>,
            _,
            _,
            _,
            _,
            ZoneAllocator<__hash_node<Ptr<CompilationDependency>, Ptr<CompilationDependency>>>,
            false,
        >(h.deref(), /* hash = */ 0, na, *__args);
        h.get_deleter().m().__value_constructed = true;
        h.arrow().m().__hash = self.hash_function_mut().call(*h.arrow().__get_value());
        core::mem::forget(_h);
        h
    }
}

impl HashTableHeapObjectHandle {
    pub unsafe fn __node_insert_unique_prepare(
        &self,
        __hash: usize,
        __value: Ptr<Handle_2<HeapObject>>,
    ) -> Ptr<HashNodeBaseHeapObject> {
        let bc = self.bucket_count();
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *self.__bucket_list.index(chash);
            if !ndptr.is_null() {
                ndptr = ndptr.__next;
                while !ndptr.is_null() && (ndptr.__hash() == __hash || __constrain_hash_2(ndptr.__hash(), bc) == chash)
                {
                    if ndptr.__hash() == __hash && self.key_eq_mut().call(*ndptr.__upcast().__get_value(), *__value) {
                        return ndptr;
                    }
                    ndptr = ndptr.__next;
                }
            }
        }
        if (*self.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.max_load_factor_mut() || bc == 0 {
            self.__rehash_unique(2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(
                rt::f32_to_usize(ceil_2((*self.size_mut()).wrapping_add(1) as f32 / *self.max_load_factor_mut())),
            ));
        }
        Ptr::null()
    }

    pub unsafe fn __node_insert_unique(
        &self,
        __nd: Ptr<__hash_node<Handle_2<HeapObject>, Handle_2<HeapObject>>>,
    ) -> pair<HashIteratorHeapObject, bool> {
        __nd.m().__hash = self.hash_function_mut().call(*__nd.__get_value());
        let mut existing_node = self.__node_insert_unique_prepare(__nd.__hash(), __nd.__get_value());
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            self.__node_insert_unique_perform(__nd);
            existing_node = __nd.__ptr();
            inserted = true;
        }
        pair::with_u1(HashIteratorHeapObject::with_node(existing_node), inserted)
    }

    pub unsafe fn __construct_node(&self, __args: Handle_2<HeapObject>) -> UniquePtrHeapObjectHandle {
        let na = self.__node_alloc_mut();
        let mut h = UniquePtrHeapObjectHandle::with_ptr_move(
            allocator_traits::<AllocatorHeapObjectHandle>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_hash_node_2::<Ptr<Handle_2<HeapObject>>, _, _, _, _, AllocatorHeapObjectHandle, false>(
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

impl HashTableModule {
    pub unsafe fn __node_insert_unique_prepare(
        &self,
        __hash: usize,
        __value: Ptr<Handle_2<Module>>,
    ) -> Ptr<HashNodeBaseModule> {
        let bc = self.bucket_count();
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *self.__bucket_list.index(chash);
            if !ndptr.is_null() {
                ndptr = ndptr.__next;
                while !ndptr.is_null() && (ndptr.__hash() == __hash || __constrain_hash_2(ndptr.__hash(), bc) == chash)
                {
                    if ndptr.__hash() == __hash
                        && self.key_eq_mut().call(
                            DirectHandle::from_handle(*ndptr.__upcast().__get_value()),
                            DirectHandle::from_handle(*__value),
                        )
                    {
                        return ndptr;
                    }
                    ndptr = ndptr.__next;
                }
            }
        }
        if (*self.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.max_load_factor_mut() || bc == 0 {
            self.__rehash_unique(2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(
                rt::f32_to_usize(ceil_2((*self.size_mut()).wrapping_add(1) as f32 / *self.max_load_factor_mut())),
            ));
        }
        Ptr::null()
    }

    pub unsafe fn __node_insert_unique(
        &self,
        __nd: Ptr<__hash_node<Handle_2<Module>, Handle_2<Module>>>,
    ) -> pair<HashIteratorModule, bool> {
        __nd.m().__hash = self.hash_function_mut().call(DirectHandle::from_handle(*__nd.__get_value()));
        let mut existing_node = self.__node_insert_unique_prepare(__nd.__hash(), __nd.__get_value());
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            self.__node_insert_unique_perform(__nd);
            existing_node = __nd.__ptr();
            inserted = true;
        }
        pair::with_u1(HashIteratorModule::with_node(existing_node), inserted)
    }
}

impl HashTableStringHandleHash {
    pub unsafe fn __node_insert_unique_prepare(
        &self,
        __hash: usize,
        __value: Ptr<Handle_2<String>>,
    ) -> Ptr<HashNodeBaseString> {
        let bc = self.bucket_count();
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *self.__bucket_list.index(chash);
            if !ndptr.is_null() {
                ndptr = ndptr.__next;
                while !ndptr.is_null() && (ndptr.__hash() == __hash || __constrain_hash_2(ndptr.__hash(), bc) == chash)
                {
                    if ndptr.__hash() == __hash && self.key_eq_mut().call(*ndptr.__upcast().__get_value(), *__value) {
                        return ndptr;
                    }
                    ndptr = ndptr.__next;
                }
            }
        }
        if (*self.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.max_load_factor_mut() || bc == 0 {
            self.__rehash_unique(2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(
                rt::f32_to_usize(ceil_2((*self.size_mut()).wrapping_add(1) as f32 / *self.max_load_factor_mut())),
            ));
        }
        Ptr::null()
    }

    pub unsafe fn __node_insert_unique(
        &self,
        __nd: Ptr<__hash_node<Handle_2<String>, Handle_2<String>>>,
    ) -> pair<HashIteratorString, bool> {
        __nd.m().__hash = self.hash_function_mut().call(*__nd.__get_value());
        let mut existing_node = self.__node_insert_unique_prepare(__nd.__hash(), __nd.__get_value());
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            self.__node_insert_unique_perform(__nd);
            existing_node = __nd.__ptr();
            inserted = true;
        }
        pair::with_u1(HashIteratorString::with_node(existing_node), inserted)
    }

    pub unsafe fn find_mut(&self, __k: Ptr<Handle_2<String>>) -> HashIteratorString {
        let bc = self.bucket_count();
        if bc != 0 && *self.size_mut() != 0 {
            let hash = self.hash_function_mut().call(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *self.__bucket_list.index(chash);
            if !nd.is_null() {
                nd = nd.__next;
                while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                    if nd.__hash() == hash && self.key_eq_mut().call(*nd.__upcast().__get_value(), *__k) {
                        return HashIteratorString::with_node(nd);
                    }
                    nd = nd.__next;
                }
            }
        }
        self.end_mut()
    }

    pub unsafe fn __construct_node(&self, __args: Ptr<Handle_2<String>>) -> UniquePtrStringHandle {
        let na = self.__node_alloc_mut();
        let mut h = UniquePtrStringHandle::with_ptr_move(
            allocator_traits::<ZoneAllocatorStringHashNode>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_hash_node_2::<Ptr<Handle_2<String>>, _, _, _, _, ZoneAllocatorStringHashNode, false>(
            h.deref(),
            /* hash = */ 0,
            na,
            *__args,
        );
        h.get_deleter().m().__value_constructed = true;
        h.arrow().m().__hash = self.hash_function_mut().call(*h.arrow().__get_value());
        core::mem::forget(_h);
        h
    }
}

impl HashTableStringStringHandleHash {
    pub unsafe fn __node_insert_unique_prepare(
        &self,
        __hash: usize,
        __value: Ptr<Handle_2<String>>,
    ) -> Ptr<HashNodeBaseString> {
        let bc = self.bucket_count();
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *self.__bucket_list.index(chash);
            if !ndptr.is_null() {
                ndptr = ndptr.__next;
                while !ndptr.is_null() && (ndptr.__hash() == __hash || __constrain_hash_2(ndptr.__hash(), bc) == chash)
                {
                    if ndptr.__hash() == __hash
                        && self.key_eq_mut().call(
                            DirectHandle::from_handle(*ndptr.__upcast().__get_value()),
                            DirectHandle::from_handle(*__value),
                        )
                    {
                        return ndptr;
                    }
                    ndptr = ndptr.__next;
                }
            }
        }
        if (*self.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.max_load_factor_mut() || bc == 0 {
            self.__rehash_unique(2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(
                rt::f32_to_usize(ceil_2((*self.size_mut()).wrapping_add(1) as f32 / *self.max_load_factor_mut())),
            ));
        }
        Ptr::null()
    }

    pub unsafe fn __node_insert_unique(
        &self,
        __nd: Ptr<__hash_node<Handle_2<String>, Handle_2<String>>>,
    ) -> pair<HashIteratorString, bool> {
        __nd.m().__hash = self.hash_function_mut().call(DirectHandle::from_handle(*__nd.__get_value()));
        let mut existing_node = self.__node_insert_unique_prepare(__nd.__hash(), __nd.__get_value());
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            self.__node_insert_unique_perform(__nd);
            existing_node = __nd.__ptr();
            inserted = true;
        }
        pair::with_u1(HashIteratorString::with_node(existing_node), inserted)
    }

    pub unsafe fn find(&self, __k: Ptr<Handle_2<String>>) -> HashConstIteratorString {
        let bc = self.bucket_count();
        if bc != 0 && self.size() != 0 {
            let hash = self.hash_function().call(DirectHandle::from_handle(*__k));
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *self.__bucket_list.index(chash);
            if !nd.is_null() {
                nd = nd.__next;
                while !nd.is_null() && (hash == nd.__hash() || __constrain_hash_2(nd.__hash(), bc) == chash) {
                    if nd.__hash() == hash
                        && self.key_eq().call(
                            DirectHandle::from_handle(*nd.__upcast().__get_value()),
                            DirectHandle::from_handle(*__k),
                        )
                    {
                        return HashConstIteratorString::with_node(nd);
                    }
                    nd = nd.__next;
                }
            }
        }
        self.end()
    }

    pub unsafe fn __construct_node(&self, __args: Ptr<Handle_2<String>>) -> UniquePtrStringHandle {
        let na = self.__node_alloc_mut();
        let mut h = UniquePtrStringHandle::with_ptr_move(
            allocator_traits::<ZoneAllocatorStringHashNode>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_hash_node_2::<Ptr<Handle_2<String>>, _, _, _, _, ZoneAllocatorStringHashNode, false>(
            h.deref(),
            /* hash = */ 0,
            na,
            *__args,
        );
        h.get_deleter().m().__value_constructed = true;
        h.arrow().m().__hash = self.hash_function_mut().call(DirectHandle::from_handle(*h.arrow().__get_value()));
        core::mem::forget(_h);
        h
    }
}

impl __hash_table<TaggedHeapObject, ObjectHasher, KeyEqualSafe> {
    pub unsafe fn __node_insert_unique_prepare(
        &self,
        __hash: usize,
        __value: Ptr<TaggedHeapObject>,
    ) -> Ptr<__hash_node_base<Ptr<__hash_node<TaggedHeapObject, TaggedHeapObject>>>> {
        let bc = self.bucket_count();
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *self.__bucket_list.index(chash);
            if !ndptr.is_null() {
                ndptr = ndptr.__next;
                while !ndptr.is_null() && (ndptr.__hash() == __hash || __constrain_hash_2(ndptr.__hash(), bc) == chash)
                {
                    if ndptr.__hash() == __hash
                        && self.key_eq_mut().call(
                            TaggedObject::from_tagged_impl(ndptr.__upcast().__get_value().base),
                            TaggedObject::from_tagged_impl(__value.base),
                        )
                    {
                        return ndptr;
                    }
                    ndptr = ndptr.__next;
                }
            }
        }
        if (*self.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.max_load_factor_mut() || bc == 0 {
            self.__rehash_unique(2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(
                rt::f32_to_usize(ceil_2((*self.size_mut()).wrapping_add(1) as f32 / *self.max_load_factor_mut())),
            ));
        }
        Ptr::null()
    }

    pub unsafe fn find_mut(
        &self,
        __k: Ptr<TaggedHeapObject>,
    ) -> __hash_iterator<Ptr<__hash_node<TaggedHeapObject, TaggedHeapObject>>> {
        let bc = self.bucket_count();
        if bc != 0 && *self.size_mut() != 0 {
            let hash = self.hash_function_mut().call(TaggedObject::from_tagged_impl(__k.base));
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *self.__bucket_list.index(chash);
            if !nd.is_null() {
                nd = nd.__next;
                while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                    if nd.__hash() == hash
                        && self.key_eq_mut().call(
                            TaggedObject::from_tagged_impl(nd.__upcast().__get_value().base),
                            TaggedObject::from_tagged_impl(__k.base),
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = nd.__next;
                }
            }
        }
        self.end_mut()
    }

    pub unsafe fn find(
        &self,
        __k: Ptr<TaggedHeapObject>,
    ) -> __hash_const_iterator<Ptr<__hash_node<TaggedHeapObject, TaggedHeapObject>>> {
        let bc = self.bucket_count();
        if bc != 0 && self.size() != 0 {
            let hash = self.hash_function().call(TaggedObject::from_tagged_impl(__k.base));
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *self.__bucket_list.index(chash);
            if !nd.is_null() {
                nd = nd.__next;
                while !nd.is_null() && (hash == nd.__hash() || __constrain_hash_2(nd.__hash(), bc) == chash) {
                    if nd.__hash() == hash
                        && self.key_eq().call(
                            TaggedObject::from_tagged_impl(nd.__upcast().__get_value().base),
                            TaggedObject::from_tagged_impl(__k.base),
                        )
                    {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = nd.__next;
                }
            }
        }
        self.end()
    }
}

impl HashTableZoneAllocator<Ptr<node::Node>, NodeHashCode, NodeEquals, Ptr<node::Node>> {
    pub unsafe fn __node_insert_unique_prepare(
        &self,
        __hash: usize,
        __value: Ptr<Ptr<node::Node>>,
    ) -> Ptr<__hash_node_base<Ptr<__hash_node<Ptr<node::Node>, Ptr<node::Node>>>>> {
        let bc = self.bucket_count();
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *self.__bucket_list.index(chash);
            if !ndptr.is_null() {
                ndptr = ndptr.__next;
                while !ndptr.is_null() && (ndptr.__hash() == __hash || __constrain_hash_2(ndptr.__hash(), bc) == chash)
                {
                    if ndptr.__hash() == __hash && self.key_eq_mut().call(*ndptr.__upcast().__get_value(), *__value) {
                        return ndptr;
                    }
                    ndptr = ndptr.__next;
                }
            }
        }
        if (*self.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.max_load_factor_mut() || bc == 0 {
            self.__rehash_unique(2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(
                rt::f32_to_usize(ceil_2((*self.size_mut()).wrapping_add(1) as f32 / *self.max_load_factor_mut())),
            ));
        }
        Ptr::null()
    }

    pub unsafe fn __node_insert_unique(
        &self,
        __nd: Ptr<__hash_node<Ptr<node::Node>, Ptr<node::Node>>>,
    ) -> PairNodeHashNodeHashIterator {
        __nd.m().__hash = self.hash_function_mut().call(*__nd.__get_value());
        let mut existing_node = self.__node_insert_unique_prepare(__nd.__hash(), __nd.__get_value());
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            self.__node_insert_unique_perform(__nd);
            existing_node = __nd.__ptr();
            inserted = true;
        }
        PairNodeHashNodeHashIterator::with_u1(__hash_iterator::with_node(existing_node), inserted)
    }

    pub unsafe fn find_mut(
        &self,
        __k: Ptr<Ptr<node::Node>>,
    ) -> __hash_iterator<Ptr<__hash_node<Ptr<node::Node>, Ptr<node::Node>>>> {
        let bc = self.bucket_count();
        if bc != 0 && *self.size_mut() != 0 {
            let hash = self.hash_function_mut().call(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *self.__bucket_list.index(chash);
            if !nd.is_null() {
                nd = nd.__next;
                while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                    if nd.__hash() == hash && self.key_eq_mut().call(*nd.__upcast().__get_value(), *__k) {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = nd.__next;
                }
            }
        }
        self.end_mut()
    }

    pub unsafe fn __construct_node(&self, __args: Ptr<Ptr<node::Node>>) -> UniquePtrNodeHashNodeZoneAllocator {
        let na = self.__node_alloc_mut();
        let mut h = UniquePtrNodeHashNodeZoneAllocator::with_ptr_move(
            allocator_traits::<ZoneAllocator<__hash_node<Ptr<node::Node>, Ptr<node::Node>>>>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_hash_node_2::<
            Ptr<Ptr<node::Node>>,
            _,
            _,
            _,
            _,
            ZoneAllocator<__hash_node<Ptr<node::Node>, Ptr<node::Node>>>,
            false,
        >(h.deref(), /* hash = */ 0, na, *__args);
        h.get_deleter().m().__value_constructed = true;
        h.arrow().m().__hash = self.hash_function_mut().call(*h.arrow().__get_value());
        core::mem::forget(_h);
        h
    }
}

impl __hash_table<Ptr<MemoryChunk>, HashMemoryChunk, equal_to<Ptr<MemoryChunk>>> {
    pub unsafe fn __node_insert_unique(
        &self,
        __nd: Ptr<__hash_node<Ptr<MemoryChunk>, Ptr<MemoryChunk>>>,
    ) -> PairMemoryChunkHashIterator {
        __nd.m().__hash = self.hash_function_mut().call(*__nd.__get_value());
        let mut existing_node = self.__node_insert_unique_prepare(__nd.__hash(), __nd.__get_value());
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            self.__node_insert_unique_perform(__nd);
            existing_node = __nd.__ptr();
            inserted = true;
        }
        PairMemoryChunkHashIterator::with_u1(__hash_iterator::with_node(existing_node), inserted)
    }

    pub unsafe fn find_mut(
        &self,
        __k: Ptr<Ptr<MemoryChunk>>,
    ) -> __hash_iterator<Ptr<__hash_node<Ptr<MemoryChunk>, Ptr<MemoryChunk>>>> {
        let bc = self.bucket_count();
        if bc != 0 && *self.size_mut() != 0 {
            let hash = self.hash_function_mut().call(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *self.__bucket_list.index(chash);
            if !nd.is_null() {
                nd = nd.__next;
                while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                    if nd.__hash() == hash && self.key_eq_mut().call_2(*nd.__upcast().__get_value(), *__k) {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = nd.__next;
                }
            }
        }
        self.end_mut()
    }

    pub unsafe fn find_memory_chunk(
        &self,
        __k: Ptr<Ptr<MemoryChunk>>,
    ) -> __hash_const_iterator<Ptr<__hash_node<Ptr<MemoryChunk>, Ptr<MemoryChunk>>>> {
        let bc = self.bucket_count();
        if bc != 0 && self.size() != 0 {
            let hash = self.hash_function().call(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *self.__bucket_list.index(chash);
            if !nd.is_null() {
                nd = nd.__next;
                while !nd.is_null() && (hash == nd.__hash() || __constrain_hash_2(nd.__hash(), bc) == chash) {
                    if nd.__hash() == hash && self.key_eq().call_2(*nd.__upcast().__get_value(), *__k) {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = nd.__next;
                }
            }
        }
        self.end()
    }

    pub unsafe fn __construct_node(&self, __args: Ptr<MemoryChunk>) -> UniquePtrMemoryChunkHashNode {
        let na = self.__node_alloc_mut();
        let mut h = UniquePtrMemoryChunkHashNode::with_ptr_move(
            allocator_traits::<allocator<__hash_node<Ptr<MemoryChunk>, Ptr<MemoryChunk>>>>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_hash_node_2::<
            Ptr<MemoryChunk>,
            _,
            _,
            _,
            _,
            allocator<__hash_node<Ptr<MemoryChunk>, Ptr<MemoryChunk>>>,
            false,
        >(h.deref(), /* hash = */ 0, *na, __args);
        h.get_deleter().m().__value_constructed = true;
        h.arrow().m().__hash = self.hash_function_mut().call(*h.arrow().__get_value());
        core::mem::forget(_h);
        h
    }
}

impl __hash_table<string, HashBasicString, equal_to<string>> {
    pub unsafe fn __node_insert_unique(
        &self,
        __nd: Ptr<__hash_node<string, string>>,
    ) -> PairStringHashNodeHashIterator {
        __nd.m().__hash = self.hash_function_mut().call(__nd.__get_value());
        let mut existing_node = self.__node_insert_unique_prepare_ref(__nd.__hash(), __nd.__get_value());
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            self.__node_insert_unique_perform(__nd);
            existing_node = __nd.__ptr();
            inserted = true;
        }
        PairStringHashNodeHashIterator::with_u1(__hash_iterator::with_node(existing_node), inserted)
    }
}

impl __hash_table<TaggedObject, ObjectHasher, equal_to<TaggedObject>> {
    pub unsafe fn __node_insert_unique(
        &self,
        __nd: Ptr<__hash_node<TaggedObject, TaggedObject>>,
    ) -> PairObjectHashIterator {
        __nd.m().__hash = self.hash_function_mut().call(*__nd.__get_value());
        let mut existing_node = self.__node_insert_unique_prepare(__nd.__hash(), __nd.__get_value());
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            self.__node_insert_unique_perform(__nd);
            existing_node = __nd.__ptr();
            inserted = true;
        }
        PairObjectHashIterator::with_u1(__hash_iterator::with_node(existing_node), inserted)
    }

    pub unsafe fn find_mut(
        &self,
        __k: Ptr<TaggedObject>,
    ) -> __hash_iterator<Ptr<__hash_node<TaggedObject, TaggedObject>>> {
        let bc = self.bucket_count();
        if bc != 0 && *self.size_mut() != 0 {
            let hash = self.hash_function_mut().call(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *self.__bucket_list.index(chash);
            if !nd.is_null() {
                nd = nd.__next;
                while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                    if nd.__hash() == hash && self.key_eq_mut().call_object(*nd.__upcast().__get_value(), *__k) {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = nd.__next;
                }
            }
        }
        self.end_mut()
    }

    pub unsafe fn __construct_node(&self, __args: TaggedObject) -> UniquePtrObjectTagged {
        let na = self.__node_alloc_mut();
        let mut h = UniquePtrObjectTagged::with_ptr_move(
            allocator_traits::<allocator<__hash_node<TaggedObject, TaggedObject>>>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_hash_node_2::<TaggedObject, _, _, _, _, allocator<__hash_node<TaggedObject, TaggedObject>>, false>(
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

impl HashTableSourceTextModule {
    pub unsafe fn __node_insert_unique(
        &self,
        __nd: Ptr<__hash_node<Tagged<SourceTextModule>, Tagged<SourceTextModule>>>,
    ) -> pair<HashIteratorSourceTextModule, bool> {
        __nd.m().__hash = self.hash_function_mut().call(Tagged::from_tagged(*__nd.__get_value()));
        let mut existing_node = self.__node_insert_unique_prepare(__nd.__hash(), __nd.__get_value());
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            self.__node_insert_unique_perform(__nd);
            existing_node = __nd.__ptr();
            inserted = true;
        }
        pair::with_u1(HashIteratorSourceTextModule::with_node(existing_node), inserted)
    }

    pub unsafe fn __construct_node(&self, __args: Ptr<Tagged<SourceTextModule>>) -> UniquePtrSourceTextModuleTagged {
        let na = self.__node_alloc_mut();
        let mut h = UniquePtrSourceTextModuleTagged::with_ptr_move(
            allocator_traits::<ZoneAllocatorSourceTextModuleHashNode>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_hash_node_2::<
            Ptr<Tagged<SourceTextModule>>,
            _,
            _,
            _,
            _,
            ZoneAllocatorSourceTextModuleHashNode,
            false,
        >(h.deref(), /* hash = */ 0, na, *__args);
        h.get_deleter().m().__value_constructed = true;
        h.arrow().m().__hash = self.hash_function_mut().call(Tagged::from_tagged(*h.arrow().__get_value()));
        core::mem::forget(_h);
        h
    }
}

impl HashTableOpIndexOpIndexZoneAllocator {
    pub unsafe fn __node_insert_unique(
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

    pub unsafe fn __node_handle_merge_unique(&self, __source: Ptr<Self>) {
        let it = __source.begin_mut();
        while ne(it, __source.end_mut()) {
            let src_ptr = it.__node.__upcast();
            let hash = self.hash_function_mut().call(*src_ptr.__get_value());
            let existing_node = self.__node_insert_unique_prepare(hash, src_ptr.__get_value());
            let prev_iter = it.post_inc(0);
            if existing_node.is_null() {
                Ptr::to(&mut rt::scoped(__source.remove(__hash_const_iterator::from___hash_node(prev_iter))).0)
                    .release();
                src_ptr.m().__hash = hash;
                self.__node_insert_unique_perform(src_ptr);
            }
        }
    }

    pub unsafe fn find(&self, __k: Ptr<OpIndex>) -> __hash_const_iterator<Ptr<__hash_node<OpIndex, OpIndex>>> {
        let bc = self.bucket_count();
        if bc != 0 && self.size() != 0 {
            let hash = self.hash_function().call(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *self.__bucket_list.index(chash);
            if !nd.is_null() {
                nd = nd.__next;
                while !nd.is_null() && (hash == nd.__hash() || __constrain_hash_2(nd.__hash(), bc) == chash) {
                    if nd.__hash() == hash && self.key_eq().call_op_index(*nd.__upcast().__get_value(), *__k) {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = nd.__next;
                }
            }
        }
        self.end()
    }

    pub unsafe fn __construct_node(&self, __args: Ptr<OpIndex>) -> UniquePtrOpIndexHashNodeZoneAllocator {
        let na = self.__node_alloc_mut();
        let mut h = UniquePtrOpIndexHashNodeZoneAllocator::with_ptr_move(
            allocator_traits::<ZoneAllocator<__hash_node<OpIndex, OpIndex>>>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_hash_node_2::<Ptr<OpIndex>, _, _, _, _, ZoneAllocator<__hash_node<OpIndex, OpIndex>>, false>(
            h.deref(),
            /* hash = */ 0,
            na,
            *__args,
        );
        h.get_deleter().m().__value_constructed = true;
        h.arrow().m().__hash = self.hash_function_mut().call(*h.arrow().__get_value());
        core::mem::forget(_h);
        h
    }
}

impl __hash_table<String16, HashString16, equal_to<String16>> {
    pub unsafe fn __node_insert_unique(
        &self,
        __nd: Ptr<__hash_node<String16, String16>>,
    ) -> PairString16HashNodeHashIterator {
        __nd.m().__hash = self.hash_function_mut().call(__nd.__get_value());
        let mut existing_node = self.__node_insert_unique_prepare_ref(__nd.__hash(), __nd.__get_value());
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            self.__node_insert_unique_perform(__nd);
            existing_node = __nd.__ptr();
            inserted = true;
        }
        PairString16HashNodeHashIterator::with_u1(__hash_iterator::with_node(existing_node), inserted)
    }

    pub unsafe fn find_mut(&self, __k: Ptr<String16>) -> __hash_iterator<Ptr<__hash_node<String16, String16>>> {
        let bc = self.bucket_count();
        if bc != 0 && *self.size_mut() != 0 {
            let hash = self.hash_function_mut().call(__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *self.__bucket_list.index(chash);
            if !nd.is_null() {
                nd = nd.__next;
                while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                    if nd.__hash() == hash && self.key_eq_mut().call_string16(nd.__upcast().__get_value(), __k) {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = nd.__next;
                }
            }
        }
        self.end_mut()
    }

    pub unsafe fn find_string16(
        &self,
        __k: Ptr<String16>,
    ) -> __hash_const_iterator<Ptr<__hash_node<String16, String16>>> {
        let bc = self.bucket_count();
        if bc != 0 && self.size() != 0 {
            let hash = self.hash_function().call(__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *self.__bucket_list.index(chash);
            if !nd.is_null() {
                nd = nd.__next;
                while !nd.is_null() && (hash == nd.__hash() || __constrain_hash_2(nd.__hash(), bc) == chash) {
                    if nd.__hash() == hash && self.key_eq().call_string16(nd.__upcast().__get_value(), __k) {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = nd.__next;
                }
            }
        }
        self.end()
    }

    pub unsafe fn __construct_node(&self, __args: Ptr<String16>) -> UniquePtrString16HashNode {
        let na = self.__node_alloc_mut();
        let mut h = UniquePtrString16HashNode::with_ptr_move(
            allocator_traits::<allocator<__hash_node<String16, String16>>>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_hash_node_2::<Ptr<String16>, _, _, _, _, allocator<__hash_node<String16, String16>>, false>(
            h.deref(),
            /* hash = */ 0,
            *na,
            __args,
        );
        h.get_deleter().m().__value_constructed = true;
        h.arrow().m().__hash = self.hash_function_mut().call(h.arrow().__get_value());
        core::mem::forget(_h);
        h
    }
}

impl HashTablePackNode {
    pub unsafe fn __node_handle_merge_unique(&self, __source: Ptr<Self>) {
        let it = __source.begin_mut();
        while ne(it, __source.end_mut()) {
            let src_ptr = it.__node.__upcast();
            let hash = self.hash_function_mut().call(*src_ptr.__get_value());
            let existing_node = self.__node_insert_unique_prepare(hash, src_ptr.__get_value());
            let prev_iter = it.post_inc(0);
            if existing_node.is_null() {
                Ptr::to(&mut rt::scoped(__source.remove(__hash_const_iterator::from___hash_node(prev_iter))).0)
                    .release();
                src_ptr.m().__hash = hash;
                self.__node_insert_unique_perform(src_ptr);
            }
        }
    }
}

impl HashTableOpIndexSnapshotTableKey {
    pub unsafe fn find_mut_wasm_memory_address(
        &self,
        __k: Ptr<WasmMemoryAddress>,
    ) -> __hash_iterator<Ptr<HashNodeOpIndexSnapshotTableKey>> {
        let bc = self.bucket_count();
        if bc != 0 && *self.size_mut() != 0 {
            let hash = self.hash_function_mut().call_value_5(__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *self.__bucket_list.index(chash);
            if !nd.is_null() {
                nd = nd.__next;
                while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                    if nd.__hash() == hash && self.key_eq_mut().call_value_3(nd.__upcast().__get_value(), *__k) {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = nd.__next;
                }
            }
        }
        self.end_mut()
    }
}

impl HashTableWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey {
    pub unsafe fn find_mut_stack_entry_wrapper_cache_key(
        &self,
        __k: Ptr<StackEntryWrapperCacheKey>,
    ) -> __hash_iterator<Ptr<HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>> {
        let bc = self.bucket_count();
        if bc != 0 && *self.size_mut() != 0 {
            let hash = self.hash_function_mut().call_value(__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *self.__bucket_list.index(chash);
            if !nd.is_null() {
                nd = nd.__next;
                while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                    if nd.__hash() == hash && self.key_eq_mut().call_value_3(nd.__upcast().__get_value(), *__k) {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = nd.__next;
                }
            }
        }
        self.end_mut()
    }
}

impl HashTableNodeNodeZoneAllocator {
    pub unsafe fn find_mut(
        &self,
        __k: Ptr<Ptr<node::Node>>,
    ) -> __hash_iterator<Ptr<__hash_node<Ptr<node::Node>, Ptr<node::Node>>>> {
        let bc = self.bucket_count();
        if bc != 0 && *self.size_mut() != 0 {
            let hash = self.hash_function_mut().call_2(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *self.__bucket_list.index(chash);
            if !nd.is_null() {
                nd = nd.__next;
                while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                    if nd.__hash() == hash && self.key_eq_mut().call_2(*nd.__upcast().__get_value(), *__k) {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = nd.__next;
                }
            }
        }
        self.end_mut()
    }

    pub unsafe fn erase(
        &self,
        __p: __hash_const_iterator<Ptr<__hash_node<Ptr<node::Node>, Ptr<node::Node>>>>,
    ) -> __hash_iterator<Ptr<__hash_node<Ptr<node::Node>, Ptr<node::Node>>>> {
        let np = __p.__node;
        rt::check!(ne_hash_const_iterator(__p, __hash_const_iterator::from___hash_node(self.end_mut())), __libcpp_verbose_abort(c"%s".as_ptr(), c"__hash_table:1869: libc++ Hardening assertion __p != end() failed: unordered container::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr() as *mut i8));
        let r = __hash_iterator::with_node(np);
        r.inc();
        Ptr::to(&mut rt::scoped(self.remove(__p)).0);
        r
    }

    pub unsafe fn __erase_unique(&self, __k: Ptr<Ptr<node::Node>>) -> usize {
        let i = self.find_mut(__k);
        if eq(i, self.end_mut()) {
            return 0;
        }
        self.erase(__hash_const_iterator::from___hash_node(i));
        1
    }
}

impl HashTableProcessedFeedback {
    pub unsafe fn find(&self, __k: Ptr<FeedbackSource>) -> __hash_const_iterator<Ptr<HashNodeProcessedFeedback>> {
        let bc = self.bucket_count();
        if bc != 0 && self.size() != 0 {
            let hash = self.hash_function().call_value(__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *self.__bucket_list.index(chash);
            if !nd.is_null() {
                nd = nd.__next;
                while !nd.is_null() && (hash == nd.__hash() || __constrain_hash_2(nd.__hash(), bc) == chash) {
                    if nd.__hash() == hash && self.key_eq().call_value(nd.__upcast().__get_value(), *__k) {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = nd.__next;
                }
            }
        }
        self.end()
    }
}

impl __hash_table<TaggedHeapObject, ObjectHasher, equal_to<TaggedHeapObject>> {
    pub unsafe fn find_heap_object(
        &self,
        __k: Ptr<TaggedHeapObject>,
    ) -> __hash_const_iterator<Ptr<__hash_node<TaggedHeapObject, TaggedHeapObject>>> {
        let bc = self.bucket_count();
        if bc != 0 && self.size() != 0 {
            let hash = self.hash_function().call(TaggedObject::from_tagged_impl(__k.base));
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *self.__bucket_list.index(chash);
            if !nd.is_null() {
                nd = nd.__next;
                while !nd.is_null() && (hash == nd.__hash() || __constrain_hash_2(nd.__hash(), bc) == chash) {
                    if nd.__hash() == hash && self.key_eq().call_heap_object(*nd.__upcast().__get_value(), *__k) {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = nd.__next;
                }
            }
        }
        self.end()
    }
}

impl HashTableConstant {
    pub unsafe fn __construct_node_constant(
        &self,
        __args: Ptr<i32>,
        __args_2: Ptr<Constant>,
    ) -> unique_ptr_2<HashNodeConstant, __hash_node_destructor<ZoneAllocator<HashNodeConstant>>> {
        let na = self.__node_alloc_mut();
        let mut h =
            <unique_ptr_2<HashNodeConstant, __hash_node_destructor<ZoneAllocator<HashNodeConstant>>>>::with_ptr_move(
                allocator_traits::<ZoneAllocator<HashNodeConstant>>::allocate(na, 1),
                __hash_node_destructor::new(na, false),
            );
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_hash_node::<Ptr<i32>, Ptr<Constant>, _, _, _, _, _, _, ZoneAllocator<HashNodeConstant>>(
            h.deref(),
            /* hash = */ 0,
            na,
            *__args,
            *__args_2,
        );
        h.get_deleter().m().__value_constructed = true;
        h.m().__hash = self.hash_function_mut().call_i32(h.__get_value());
        core::mem::forget(_h);
        h
    }
}

impl HashTableWasmWrapperHandleSharedPtrWasmWrapperHandle {
    pub unsafe fn __construct_node_wasm_wrapper_handle(
        &self,
        __args: Ptr<shared_ptr<WasmWrapperHandle>>,
    ) -> UniquePtrWasmWrapperHandle {
        let na = self.__node_alloc_mut();
        let mut h = UniquePtrWasmWrapperHandle::with_ptr_move(
            allocator_traits::<AllocatorWasmWrapperHandle>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_hash_node_2::<shared_ptr<WasmWrapperHandle>, _, _, _, _, AllocatorWasmWrapperHandle, false>(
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

impl HashTableObjectString {
    pub unsafe fn __construct_node_hash_string(
        &self,
        __hash: usize,
        __args: Ptr<pair<Handle_2<String>, Handle_2<Cell>>>,
    ) -> unique_ptr_2<HashNodeObjectString, __hash_node_destructor<ZoneAllocator<HashNodeObjectString>>> {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<HashNodeObjectString, __hash_node_destructor<ZoneAllocator<HashNodeObjectString>>>>::with_ptr_move(allocator_traits::<ZoneAllocator<HashNodeObjectString>>::allocate(na, 1), __hash_node_destructor::new(na, false));
        let _h = rt::guard(h.p());
        __construct_at_string_hash_value_type_usize(h.deref(), /* hash = */ __hash, na, *__args);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl HashTableCharacterRange {
    #[inline]
    pub unsafe fn __count_unique_u32(&self, __k: Ptr<u32>) -> usize {
        ne_hash_const_iterator(self.find(__k), self.end()) as usize
    }
}

impl HashTableI32UnorderedSet {
    #[inline]
    pub unsafe fn __count_unique_string16(&self, __k: Ptr<String16>) -> usize {
        ne_hash_const_iterator(self.find_3(__k), self.end()) as usize
    }
}

impl HashTableCodeToLogPerModule {
    pub unsafe fn swap(&self, __u: Ptr<Self>) {
        rt::check!(memory::eq(*self.__node_alloc_mut(), *__u.__node_alloc_mut()), __libcpp_verbose_abort(c"%s".as_ptr(), c"__hash_table:2089: libc++ Hardening assertion __node_traits::propagate_on_container_swap::value || this->__node_alloc() == __u.__node_alloc() failed: unordered container::swap: Either propagate_on_container_swap must be true or the allocators must compare equal\n".as_ptr() as *mut i8));
        let npp = self.__bucket_list.release();
        self.__bucket_list.reset_with_ptr(__u.__bucket_list.release());
        __u.__bucket_list.reset_with_ptr(npp);
        swap_mut(self.__bucket_list.get_deleter_mut().size_mut(), __u.__bucket_list.get_deleter_mut().size_mut());
        swap_mut(self.__first_node.__next.p(), __u.__first_node.__next.p());
        swap_mut(self.__size.p(), __u.__size.p());
        swap(self.__bucket_list.p().cast(), __u.__bucket_list.p().cast());
        swap_mut(self.__max_load_factor.p(), __u.__max_load_factor.p());
        swap_unordered_map_equal(self.__bucket_list.p().cast(), __u.__bucket_list.p().cast());
        if *self.size_mut() > 0 {
            *self.__bucket_list.index(__constrain_hash_2(self.__first_node.__next.__hash(), self.bucket_count())).m() =
                self.__first_node.__ptr();
        }
        if *__u.size_mut() > 0 {
            *__u.__bucket_list.index(__constrain_hash_2(__u.__first_node.__next.__hash(), __u.bucket_count())).m() =
                __u.__first_node.__ptr();
        }
    }
}
