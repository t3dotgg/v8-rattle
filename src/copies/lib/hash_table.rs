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
use std::ptr;
use crate::imports::__libcpp_verbose_abort;
use crate::include::v8_platform::TraceStateObserver;
use crate::lib::memory;
use crate::lib::algorithm::fill_n_hash_node;
use crate::lib::functional::{EqualToSharedFunctionInfo, HashPtr, __hash_impl, equal_to, hash};
use crate::lib::hash_table::{
    BucketListDeallocatorCodeEntry, BucketListDeallocatorHashNodePtrHashNodeBasePtr, BucketListDeallocatorI32HashNode,
    BucketListDeallocatorTraceStateObserver, CopyConstructClosureValueNode, HashConstIteratorString,
    HashIteratorModule, HashIteratorSourceTextModule, HashIteratorWasmWrapperHandle, HashNodeAbstractCode,
    HashNodeBaseSourceTextModule, HashNodeBaseString, HashNodeBoolNode, HashNodeCallProbabilities,
    HashNodeCallProbability, HashNodeConstant, HashNodeCpuProfiler, HashNodeI32FlatHashSet, HashNodeI32Map,
    HashNodeI32SmallVector, HashNodeI32UnorderedMap, HashNodeInstanceType, HashNodeIsize, HashNodeModuleTypeIndex,
    HashNodeNativeContextTagInfo, HashNodeNodeI32Pair, HashNodeNodeIsizePair, HashNodeNodeValueNode,
    HashNodeObjectString, HashNodeOpIndexSnapshotTableKey, HashNodeProcessedFeedback, HashNodeProfileNode,
    HashNodePropertyAccessInfo, HashNodeScriptData, HashNodeStringUnorderedMap, HashNodeU32JSDispatchHandle,
    HashNodeU32U32, HashNodeUsizePtr, HashNodeV8DebuggerId, HashNodeVariableTrackerState, HashNodeVirtualObjectU32,
    HashNodeVoidUsize, HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey, HashTableAbstractCode,
    HashTableCallProbabilities, HashTableCallProbability, HashTableCharacterRange, HashTableCodeToLogPerModule,
    HashTableConstant, HashTableCpuProfiler, HashTableEmplaceUniqueClosureAbstractCode,
    HashTableEmplaceUniqueClosureCallProbability, HashTableEmplaceUniqueClosureCodeEntry,
    HashTableEmplaceUniqueClosureCodeEntryAndPosition, HashTableEmplaceUniqueClosureCompilationDependency,
    HashTableEmplaceUniqueClosureDebugSideTable, HashTableEmplaceUniqueClosureHeapObjectTaggedHeapObject,
    HashTableEmplaceUniqueClosureHeapObjectTaggedKeyEqualSafe, HashTableEmplaceUniqueClosureHeapObjectTaggedRef,
    HashTableEmplaceUniqueClosureI32HashValueTypeV8DebuggerId, HashTableEmplaceUniqueClosureI32MoveIsolate,
    HashTableEmplaceUniqueClosureI32PairTuple, HashTableEmplaceUniqueClosureI32TupleI32SmallVector,
    HashTableEmplaceUniqueClosureIsizePair, HashTableEmplaceUniqueClosureJSDispatchHandleU32,
    HashTableEmplaceUniqueClosureModule, HashTableEmplaceUniqueClosureModuleTypeIndex,
    HashTableEmplaceUniqueClosureNativeContextTagInfoJSPrototype, HashTableEmplaceUniqueClosureOperation,
    HashTableEmplaceUniqueClosurePropertyAccessTarget, HashTableEmplaceUniqueClosureSourceTextModule,
    HashTableEmplaceUniqueClosureStackEntryWrapperCacheKey, HashTableEmplaceUniqueClosureStringBasicString,
    HashTableEmplaceUniqueClosureU32HashValueTypeVariableTrackerState,
    HashTableEmplaceUniqueClosureU32HashValueTypeVirtualObject, HashTableEmplaceUniqueClosureU32I32,
    HashTableEmplaceUniqueClosureUsizePtr, HashTableEmplaceUniqueClosureValueNodeTuple,
    HashTableEmplaceUniqueClosureVoidUsize, HashTableEmplaceUniqueClosureWasmWrapperHandleWasmWrapperHandle,
    HashTableI32FlatHashSet, HashTableI32I32, HashTableI32Map, HashTableI32SmallVector, HashTableModule,
    HashTableModuleTypeIndex, HashTableNativeContextTagInfo, HashTableNodeI32Pair, HashTableNodeIsizePair,
    HashTableNodeNodeZoneAllocator, HashTableNodeValueNode, HashTableObjectString, HashTableOpIndexSnapshotTableKey,
    HashTableOperation, HashTableProcessedFeedback, HashTableProfileNode, HashTablePropertyAccessInfo, HashTableScript,
    HashTableScriptData, HashTableSourceTextModule, HashTableStringStringHandleHash, HashTableTraceStateObserver,
    HashTableU32, HashTableU32JSDispatchHandle, HashTableUsizePtr, HashTableV8DebuggerId,
    HashTableVariableTrackerState, HashTableVirtualObjectU32, HashTableVoidUsize,
    HashTableWasmWrapperHandleSharedPtrWasmWrapperHandle, HashTableWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey,
    HashTableZoneAllocator, __bucket_list_deallocator, __constrain_hash_2, __hash_const_iterator, __hash_iterator,
    __hash_node, __hash_node_base, __hash_node_destructor, __hash_table, __is_hash_power2_2, eq, ne,
    ne_hash_const_iterator,
};
use crate::lib::math::ceil_2;
use crate::lib::memory::{
    AllocatorI32I32, AllocatorTraitsI32HashNode, AllocatorTraitsTraceStateObserver, UniquePtrArray,
    UniquePtrArrayBuiltin_2, UniquePtrArrayBuiltin_4, UniquePtrArrayCodeEntry, UniquePtrArrayCodeEntryAndPosition,
    UniquePtrArrayCompilationDependency, UniquePtrArrayEphemeronHashTable, UniquePtrArrayFeedbackSource,
    UniquePtrArrayFunctionSig, UniquePtrArrayHeapObject, UniquePtrArrayI32HashNode,
    UniquePtrArrayI32HashValueTypeAllocator_2, UniquePtrArrayI32HashValueTypeAllocator_22,
    UniquePtrArrayI32PairZoneAllocator, UniquePtrArrayIsizePair, UniquePtrArrayIsolateHashValueType_2,
    UniquePtrArrayJSDispatchHandle, UniquePtrArrayNativeModuleHashValueType_2,
    UniquePtrArrayNativeModuleHashValueType_4, UniquePtrArrayNodeHashNodeZoneAllocator,
    UniquePtrArrayPropertyAccessTarget, UniquePtrArraySharedFunctionInfo, UniquePtrArrayStackEntryWrapperCacheKey,
    UniquePtrArrayString16HashValueType_2, UniquePtrArrayTraceStateObserver, UniquePtrArrayTuple,
    UniquePtrArrayUsizeHashValueType_12, UniquePtrArrayWasmMemoryAddress, UniquePtrCodeEntry,
    UniquePtrCompilationDependency, UniquePtrHeapObjectTagged, UniquePtrModuleZoneAllocator,
    UniquePtrNodeHashNodeZoneAllocator, UniquePtrOperation, UniquePtrSourceTextModuleTagged, UniquePtrStringHashNode,
    UniquePtrU32HashNode, UniquePtrU32HashValueTypeU32, UniquePtrWasmCodeHashValueType, UniquePtrWasmWrapperHandle,
    __construct_at, __construct_at_i32_hash_value_type, __construct_at_i32_i32_move,
    __construct_at_i32_ptr_hash_value_type, __construct_at_i32_ptr_ref, __construct_at_usize_hash_value_type,
    __construct_at_usize_ptr, __construct_at_usize_usize, __construct_at_with_5_args, __destroy_at, allocator,
    allocator_traits, default_delete, shared_ptr, unique_ptr, unique_ptr_2,
};
use crate::lib::string::{HashBasicString, __string_hash, string};
use crate::lib::tuple::{TupleScript, tuple_0, tuple_1, tuple_1_2};
use crate::lib::type_traits::false_type;
use crate::lib::unordered_map::{
    UnorderedMapEqualCodeToLogPerModule, UnorderedMapEqualDebugSideTable, UnorderedMapEqualI32ValueNode,
    UnorderedMapEqualU32Vector, UnorderedMapEqualWeakScriptHandle, UnorderedMapHasherCodeToLogPerModule,
    UnorderedMapHasherDebugSideTable, UnorderedMapHasherI32ValueNode, UnorderedMapHasherU32Vector,
    UnorderedMapHasherWeakScriptHandle,
};
use crate::lib::utility::{
    PairCodeEntryHashIterator, PairCompilationDependencyHashIterator, PairHeapObjectHashIterator,
    PairNativeModuleConstWeakScriptHandle, PairOperationHashIterator, PairStringHashNodeHashIterator, PairU32ConstU32,
    PairU32HashNodeHashIterator, PairWasmCodeConst, PairWasmCodeHashValueType, __exception_guard_noexceptions,
    __make_exception_guard, __try_key_extraction_3, __try_key_extraction_emplace_unique_closure,
    __try_key_extraction_emplace_unique_closure_2, __try_key_extraction_pair,
    __try_key_extraction_piecewise_construct_t_js_dispatch_handle, __try_key_extraction_piecewise_construct_t_tuple,
    pair, piecewise_construct_t, swap_mut,
};
use crate::lib::vector::vector;
use crate::opaque::{HashValueTypeDebugSideTable, HashValueTypeU32, HashValueTypeWeakScriptHandle, __hash_value_type};
use crate::src::base::hashing;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::JSDispatchHandle;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::signature::FunctionSig;
use crate::src::compiler::access_info::PropertyAccessInfo;
use crate::src::compiler::backend::instruction::Constant;
use crate::src::compiler::compilation_dependencies::{
    CompilationDependency, CompilationDependencyEqual, CompilationDependencyHash,
};
use crate::src::compiler::escape_analysis::{VariableTrackerState, VirtualObject};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::js_heap_broker::PropertyAccessTarget;
use crate::src::compiler::node::Node;
use crate::src::compiler::turboshaft::operations::Operation;
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::WasmMemoryAddress;
use crate::src::copies::base::small_vector::INLINE_SIZE_32;
use crate::src::copies::lib::memory::{
    __construct_at_i32_hash_value_type_i32, __construct_at_i32_hash_value_type_usize,
    __construct_at_string_hash_value_type_usize,
};
use crate::src::copies::lib::tuple::TupleValueNode;
use crate::src::copies::lib::unordered_map::{swap, swap_unordered_map_equal};
use crate::src::copies::lib::utility::{
    __try_key_extraction_code_entry, __try_key_extraction_compilation_dependency, __try_key_extraction_function_sig,
    __try_key_extraction_heap_object, __try_key_extraction_heap_object_2, __try_key_extraction_heap_object_ref,
    __try_key_extraction_i32, __try_key_extraction_i32_pair_tuple, __try_key_extraction_module,
    __try_key_extraction_operation, __try_key_extraction_source_text_module,
    __try_key_extraction_string_emplace_unique_closure, __try_key_extraction_wasm_wrapper_handle,
};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::mutable_page::MutablePage;
use crate::src::inspector::v8_debugger_id::V8DebuggerId;
use crate::src::logging::log::EnumerateCompiledFunctionsClosure;
use crate::src::maglev::maglev_ir;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::cell::Cell;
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
use crate::src::snapshot::sort_builtins::CallProbability;
use crate::src::wasm::value_type::ModuleTypeIndex;
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::src::wasm::wasm_debug::DebugSideTable;
use crate::src::wasm::wasm_stack_wrapper_cache::StackEntryWrapperCacheKey;
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperHandle;
use crate::src::zone::zone_allocator::{ZoneAllocator, ZoneAllocatorModule};

impl HashNodeI32SmallVector {
    #[inline]
    pub unsafe fn construct_i32_small_vector(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const i32>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) = __hash_node_base::with_next(ptr::null_mut());
        (*this).__hash = __hash;
        allocator_traits::construct_allocator_tuple_pair_2::<_, _, { INLINE_SIZE_32 }>(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
            __args_3,
        );
    }
}

impl HashNodeInstanceType {
    #[inline]
    pub unsafe fn construct_instance_type(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1_2<*mut string>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) = __hash_node_base::with_next(ptr::null_mut());
        (*this).__hash = __hash;
        allocator_traits::<allocator<Self>>::construct_string_allocator_hash_value_type(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
            __args_3,
        );
    }
}

impl HashNodeU32U32 {
    #[inline]
    pub unsafe fn construct_u32(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1_2<*mut u32>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) = __hash_node_base::with_next(ptr::null_mut());
        (*this).__hash = __hash;
        allocator_traits::<allocator<Self>>::construct_ref_tuple(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
            __args_3,
        );
    }
}

impl HashNodeObjectString {
    #[inline]
    pub unsafe fn construct_object(
        this: *mut Self,
        __hash: usize,
        __na: *mut ZoneAllocator<Self>,
        __args: pair<Handle<String>, Handle<Cell>>,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) = __hash_node_base::with_next(ptr::null_mut());
        (*this).__hash = __hash;
        allocator_traits::<ZoneAllocator<Self>>::construct(__na, Self::__get_value(this), __args);
    }
}

impl HashNodeIsize {
    #[inline]
    pub unsafe fn construct_isize(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1_2<*mut *mut MutablePage>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) = __hash_node_base::with_next(ptr::null_mut());
        (*this).__hash = __hash;
        allocator_traits::<allocator<Self>>::construct_mutable_page(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
            __args_3,
        );
    }
}

impl HashNodeBoolNode {
    #[inline]
    pub unsafe fn construct_bool(
        this: *mut Self,
        __hash: usize,
        __na: *mut ZoneAllocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const *mut Node>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) = __hash_node_base::with_next(ptr::null_mut());
        (*this).__hash = __hash;
        allocator_traits::<ZoneAllocator<Self>>::construct_ref_tuple_7(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
            __args_3,
        );
    }
}

impl __hash_node<u32, u32> {
    #[inline]
    pub unsafe fn construct_void(this: *mut Self, __hash: usize, __na: allocator<__hash_node<u32, u32>>, __args: i32) {
        *(this as *mut __hash_node_base<*mut __hash_node<u32, u32>>) = __hash_node_base::with_next(ptr::null_mut());
        (*this).__hash = __hash;
        allocator_traits::construct_with_arg_u32(__na, Self::__get_value(this), __args);
    }
}

impl BucketListDeallocatorI32HashNode {
    #[inline]
    pub unsafe fn with_builtin(
        __a: allocator<*mut __hash_node_base<*mut __hash_node<i32, i32>>>,
        __size: usize,
    ) -> Self {
        Self { __size, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn __alloc(this: *const Self) -> *const allocator<*mut __hash_node_base<*mut __hash_node<i32, i32>>> {
        &raw const (*this).__size as *const allocator<*mut __hash_node_base<*mut __hash_node<i32, i32>>>
    }
}

impl BucketListDeallocatorHashNodePtrHashNodeBasePtr<ZoneAllocator<*mut __hash_node_base<*mut HashNodeNodeValueNode>>> {
    #[inline]
    pub unsafe fn __alloc(
        this: *const Self,
    ) -> *const ZoneAllocator<*mut __hash_node_base<*mut HashNodeNodeValueNode>> {
        &raw const (*this).__alloc
    }
}

impl __hash_node_destructor<allocator<HashNodeI32Map>> {
    #[inline]
    pub unsafe fn call_i32(this: *mut Self, __p: *mut HashNodeI32Map) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<HashNodeI32Map>>::destroy_i32_hash_value_type(
                *(*this).__na,
                HashNodeI32Map::__get_value(__p),
            );
            __destroy_at::<_, (), (), 0>(__p);
        }
        if !__p.is_null() {
            allocator_traits::deallocate((*this).__na, __p, 1);
        }
    }
}

impl __hash_node_destructor<allocator<HashNodeI32UnorderedMap>> {
    #[inline]
    pub unsafe fn call_builtin(this: *mut Self, __p: *mut HashNodeI32UnorderedMap) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<HashNodeI32UnorderedMap>>::destroy_builtin(
                *(*this).__na,
                HashNodeI32UnorderedMap::__get_value(__p),
            );
            __destroy_at::<_, (), (), 0>(__p);
        }
        if !__p.is_null() {
            allocator_traits::deallocate((*this).__na, __p, 1);
        }
    }
}

impl __hash_node_destructor<allocator<HashNodeCallProbabilities>> {
    #[inline]
    pub unsafe fn call_builtin(this: *mut Self, __p: *mut HashNodeCallProbabilities) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<HashNodeCallProbabilities>>::destroy_builtin(
                *(*this).__na,
                HashNodeCallProbabilities::__get_value(__p),
            );
            __destroy_at::<_, (), (), 0>(__p);
        }
        if !__p.is_null() {
            allocator_traits::deallocate((*this).__na, __p, 1);
        }
    }
}

impl __hash_node_destructor<allocator<HashNodeStringUnorderedMap>> {
    #[inline]
    pub unsafe fn call_instance_type(this: *mut Self, __p: *mut HashNodeStringUnorderedMap) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<HashNodeStringUnorderedMap>>::destroy_instance_type(
                *(*this).__na,
                HashNodeStringUnorderedMap::__get_value(__p),
            );
            __destroy_at::<_, (), (), 0>(__p);
        }
        if !__p.is_null() {
            allocator_traits::deallocate((*this).__na, __p, 1);
        }
    }
}

impl __hash_node_destructor<allocator<HashNodeI32FlatHashSet>> {
    #[inline]
    pub unsafe fn call_ephemeron_hash_table(this: *mut Self, __p: *mut HashNodeI32FlatHashSet) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<HashNodeI32FlatHashSet>>::destroy_ephemeron_hash_table(
                *(*this).__na,
                HashNodeI32FlatHashSet::__get_value(__p),
            );
            __destroy_at::<_, (), (), 0>(__p);
        }
        if !__p.is_null() {
            allocator_traits::deallocate((*this).__na, __p, 1);
        }
    }
}

impl
    __hash_node_destructor<allocator<__hash_node<HashValueTypeWeakScriptHandle, PairNativeModuleConstWeakScriptHandle>>>
{
    #[inline]
    pub unsafe fn call_native_module(
        this: *mut Self,
        __p: *mut __hash_node<HashValueTypeWeakScriptHandle, PairNativeModuleConstWeakScriptHandle>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::destroy_pair_4(*(*this).__na, __hash_node::__get_value(__p));
            __destroy_at::<_, (), (), 0>(__p);
        }
        if !__p.is_null() {
            allocator_traits::deallocate((*this).__na, __p, 1);
        }
    }
}

impl HashTableNodeValueNode {
    #[inline]
    pub unsafe fn __copy_construct_with_own_iter(
        this: *mut Self,
        mut __other_iter: *mut __hash_node_base<*mut HashNodeNodeValueNode>,
        mut __own_iter: *mut __hash_node_base<*mut HashNodeNodeValueNode>,
        mut __current_chash: usize,
    ) {
        let bucket_count = Self::bucket_count(this);
        while !__other_iter.is_null() {
            {
                rt::scoped!(unique_ptr_2<HashNodeNodeValueNode, __hash_node_destructor<ZoneAllocator<HashNodeNodeValueNode>>>, new_node = Self::__construct_node_hash(this, __hash_node_base::__hash(__other_iter), HashNodeNodeValueNode::__get_value(__hash_node_base::__upcast(__other_iter))));
                let new_chash = __constrain_hash_2(
                    __hash_node_base::__hash(
                        unique_ptr_2::arrow(&raw const new_node) as *const __hash_node_base<*mut HashNodeNodeValueNode>
                    ),
                    bucket_count,
                );
                if new_chash != __current_chash {
                    *UniquePtrArrayTuple::index(&raw const (*this).__bucket_list, new_chash) = __own_iter;
                    __current_chash = new_chash;
                }
                (*__own_iter).__next =
                    unique_ptr_2::release(&raw mut new_node) as *mut __hash_node_base<*mut HashNodeNodeValueNode>;
                __own_iter = (*__own_iter).__next;
            }
            __other_iter = (*__other_iter).__next;
        }
    }

    #[inline]
    pub unsafe fn __copy_construct(
        this: *mut Self,
        mut __other_iter: *mut __hash_node_base<*mut HashNodeNodeValueNode>,
    ) {
        let mut own_iter = __hash_node_base::__ptr(&raw mut (*this).__first_node);
        // If copying a node throws, the nodes that have already been constructed and linked into the
        // list have to be deallocated. When this is called from the copy constructor the enclosing
        // __hash_table is not fully constructed yet, so its destructor would not run to release them.
        // This is also reached from operator= when assigning into an empty table; there the table
        // stays alive, so we must leave it in a valid empty state: besides releasing the nodes we
        // clear the bucket pointers, which were made to point into the now-deallocated node list.
        let mut guard = rt::room!(__exception_guard_noexceptions<CopyConstructClosureValueNode>);
        __make_exception_guard(&raw mut guard, CopyConstructClosureValueNode { this_: this, _of: PhantomData });
        {
            rt::scoped!(unique_ptr_2<HashNodeNodeValueNode, __hash_node_destructor<ZoneAllocator<HashNodeNodeValueNode>>>, new_node = Self::__construct_node_hash(this, __hash_node_base::__hash(__other_iter), HashNodeNodeValueNode::__get_value(__hash_node_base::__upcast(__other_iter))));
            (*own_iter).__next =
                unique_ptr_2::release(&raw mut new_node) as *mut __hash_node_base<*mut HashNodeNodeValueNode>;
        }
        let current_chash = __constrain_hash_2(__hash_node_base::__hash((*own_iter).__next), Self::bucket_count(this));
        *UniquePtrArrayTuple::index(&raw const (*this).__bucket_list, current_chash) = own_iter;
        __other_iter = (*__other_iter).__next;
        own_iter = (*own_iter).__next;
        Self::__copy_construct_with_own_iter(this, __other_iter, own_iter, current_chash);
        __exception_guard_noexceptions::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn max_load_factor(this: *const Self) -> f32 { (*this).__max_load_factor }

    #[inline]
    pub unsafe fn __assign_value(
        this: *mut Self,
        __lhs: *mut pair<TupleValueNode, *mut maglev_ir::Node>,
        __rhs: *mut pair<TupleValueNode, *mut maglev_ir::Node>,
    ) {
        // This is technically UB, since the object was constructed as `const`.
        // Clang doesn't optimize on this currently though.
        TupleValueNode::assign(&raw mut (*__lhs).first, &raw const (*__rhs).first);
        (*__lhs).second = (*__rhs).second;
    }

    pub unsafe fn construct_copy(this: *mut Self, __other: *const Self) {
        (*this).__bucket_list = UniquePtrArrayTuple::with_mutrtcvoid(
            ptr::null_mut(),
            &mut BucketListDeallocatorHashNodePtrHashNodeBasePtr::new(
                allocator_traits::select_on_container_copy_construction(
                    *BucketListDeallocatorHashNodePtrHashNodeBasePtr::<
                        ZoneAllocator<*mut __hash_node_base<*mut HashNodeNodeValueNode>>,
                    >::__alloc(UniquePtrArrayTuple::get_deleter(
                        &raw const (*__other).__bucket_list,
                    )),
                ),
                0,
            ),
        );
        (*this).__first_node = __hash_node_base::new();
        (*this).__node_alloc = allocator_traits::select_on_container_copy_construction(*Self::__node_alloc(__other));
        (*this).__size = 0;
        _ = *Self::hash_function(__other);
        (*this).__max_load_factor = (*__other).__max_load_factor;
        if Self::size(__other) == 0 {
            return;
        }
        let bucket_list_del = UniquePtrArrayTuple::get_deleter_mut(&raw mut (*this).__bucket_list);
        let bucket_count = Self::bucket_count(__other);
        UniquePtrArrayTuple::reset_with_ptr(
            &raw mut (*this).__bucket_list,
            allocator_traits::allocate::<*mut __hash_node_base<*mut HashNodeNodeValueNode>>(
                BucketListDeallocatorHashNodePtrHashNodeBasePtr::__alloc_mut(bucket_list_del),
                bucket_count,
            ),
        );
        *BucketListDeallocatorHashNodePtrHashNodeBasePtr::size_mut(bucket_list_del) = bucket_count;
        fill_n_hash_node(
            UniquePtrArrayTuple::get_2(&raw const (*this).__bucket_list),
            bucket_count,
            &ptr::null_mut::<rt::c_void>(),
        );
        Self::__copy_construct(this, (*__other).__first_node.__next);
        (*this).__size = Self::size(__other);
    }

    pub unsafe fn construct_move(this: *mut Self, __u: *mut Self) {
        (*this).__bucket_list = UniquePtrArrayTuple::new_move(&raw mut (*__u).__bucket_list);
        (*this).__first_node = (*__u).__first_node;
        (*this).__node_alloc = (*__u).__node_alloc;
        (*this).__size = (*__u).__size;
        (*this).__max_load_factor = (*__u).__max_load_factor;
        if *Self::size_mut(this) > 0 {
            *UniquePtrArrayTuple::index(
                &raw const (*this).__bucket_list,
                __constrain_hash_2(__hash_node_base::__hash((*this).__first_node.__next), Self::bucket_count(this)),
            ) = __hash_node_base::__ptr(&raw mut (*this).__first_node);
            (*__u).__first_node.__next = ptr::null_mut();
            *Self::size_mut(__u) = 0;
        }
    }

    pub unsafe fn assign(this: *mut Self, __other: *const Self) -> *mut Self {
        if this as *const Self == __other {
            return this;
        }
        UnorderedMapHasherI32ValueNode::assign(Self::hash_function_mut(this), Self::hash_function(__other));
        UnorderedMapEqualI32ValueNode::assign(Self::key_eq_mut(this), Self::key_eq(__other));
        *Self::max_load_factor_mut(this) = Self::max_load_factor(__other);
        if Self::size(__other) == 0 {
            Self::clear(this);
            return this;
        }
        let bucket_count = Self::bucket_count(__other);
        if bucket_count != Self::bucket_count(this) {
            let bucket_list_del = UniquePtrArrayTuple::get_deleter_mut(&raw mut (*this).__bucket_list);
            UniquePtrArrayTuple::reset_with_ptr(
                &raw mut (*this).__bucket_list,
                allocator_traits::allocate::<*mut __hash_node_base<*mut HashNodeNodeValueNode>>(
                    BucketListDeallocatorHashNodePtrHashNodeBasePtr::__alloc_mut(bucket_list_del),
                    bucket_count,
                ),
            );
            *BucketListDeallocatorHashNodePtrHashNodeBasePtr::size_mut(bucket_list_del) = bucket_count;
        }
        fill_n_hash_node(
            UniquePtrArrayTuple::get_2(&raw const (*this).__bucket_list),
            bucket_count,
            &ptr::null_mut::<rt::c_void>(),
        );
        if (*this).__first_node.__next.is_null() {
            Self::__copy_construct(this, (*__other).__first_node.__next);
            (*this).__size = Self::size(__other);
            return this;
        }
        let mut other_iter = (*__other).__first_node.__next;
        let mut own_iter = __hash_node_base::__ptr(&raw mut (*this).__first_node);
        let next = __hash_node_base::__upcast((*own_iter).__next);
        Self::__assign_value(
            this,
            HashNodeNodeValueNode::__get_value(next),
            HashNodeNodeValueNode::__get_value(__hash_node_base::__upcast(other_iter)),
        );
        (*next).__hash = __hash_node_base::__hash(other_iter);
        let mut current_chash = __constrain_hash_2(__hash_node_base::__hash((*own_iter).__next), bucket_count);
        *UniquePtrArrayTuple::index(&raw const (*this).__bucket_list, current_chash) = own_iter;
        other_iter = (*other_iter).__next;
        own_iter = (*own_iter).__next;
        // Go through the nodes of the incoming hash table and copy then into the destination hash table, reusing as many
        // existing nodes as posssible in the destination.
        while !other_iter.is_null() && !(*own_iter).__next.is_null() {
            let next_2 = __hash_node_base::__upcast((*own_iter).__next);
            Self::__assign_value(
                this,
                HashNodeNodeValueNode::__get_value(next_2),
                HashNodeNodeValueNode::__get_value(__hash_node_base::__upcast(other_iter)),
            );
            (*next_2).__hash = __hash_node_base::__hash(other_iter);
            let new_chash = __constrain_hash_2((*next_2).__hash, bucket_count);
            if new_chash != current_chash {
                *UniquePtrArrayTuple::index(&raw const (*this).__bucket_list, new_chash) = own_iter;
                current_chash = new_chash;
            }
            other_iter = (*other_iter).__next;
            own_iter = (*own_iter).__next;
        }
        // At this point we either have consumed the whole incoming hash table, or we don't have any more nodes to reuse in
        // the destination. Either continue with constructing new nodes, or deallocate the left over nodes.
        if !(*own_iter).__next.is_null() {
            (*own_iter).__next = ptr::null_mut();
        } else {
            Self::__copy_construct_with_own_iter(this, other_iter, own_iter, current_chash);
        }
        (*this).__size = Self::size(__other);
        this
    }
}

impl HashTableI32I32 {
    #[inline]
    pub unsafe fn __node_alloc(this: *const Self) -> *const allocator<__hash_node<i32, i32>> {
        &raw const (*this).__bucket_list as *const allocator<__hash_node<i32, i32>>
    }

    pub unsafe fn construct_copy(this: *mut Self, __other: *const Self) {
        (*this).__bucket_list = UniquePtrArrayI32HashNode::with_mutrtcvoid(
            ptr::null_mut(),
            &mut BucketListDeallocatorI32HashNode::with_builtin(
                AllocatorTraitsI32HashNode::select_on_container_copy_construction(
                    *BucketListDeallocatorI32HashNode::__alloc(UniquePtrArrayI32HashNode::get_deleter(
                        &raw const (*__other).__bucket_list,
                    )),
                ),
                0,
            ),
        );
        (*this).__first_node = __hash_node_base::new();
        _ = allocator_traits::select_on_container_copy_construction(*Self::__node_alloc(__other));
        (*this).__size = 0;
        _ = *Self::hash_function(__other);
        (*this).__max_load_factor = (*__other).__max_load_factor;
        if Self::size(__other) == 0 {
            return;
        }
        let bucket_list_del = UniquePtrArrayI32HashNode::get_deleter_mut(&raw mut (*this).__bucket_list);
        let bucket_count = Self::bucket_count(__other);
        UniquePtrArrayI32HashNode::reset_with_ptr(
            &raw mut (*this).__bucket_list,
            AllocatorTraitsI32HashNode::allocate::<*mut __hash_node_base<*mut __hash_node<i32, i32>>>(
                BucketListDeallocatorI32HashNode::__alloc_mut(bucket_list_del),
                bucket_count,
            ),
        );
        *BucketListDeallocatorI32HashNode::size_mut(bucket_list_del) = bucket_count;
        fill_n_hash_node(
            UniquePtrArrayI32HashNode::get_2(&raw const (*this).__bucket_list),
            bucket_count,
            &ptr::null_mut::<rt::c_void>(),
        );
        Self::__copy_construct(this, (*__other).__first_node.__next);
        (*this).__size = Self::size(__other);
    }

    pub unsafe fn __move_assign(this: *mut Self, __u: *mut Self, p2: false_type) {
        Self::clear(this);
        UniquePtrArrayI32HashNode::reset_with_ptr(
            &raw mut (*this).__bucket_list,
            UniquePtrArrayI32HashNode::release(&raw mut (*__u).__bucket_list),
        );
        *BucketListDeallocatorI32HashNode::size_mut(UniquePtrArrayI32HashNode::get_deleter_mut(
            &raw mut (*this).__bucket_list,
        )) = *BucketListDeallocatorI32HashNode::size_mut(UniquePtrArrayI32HashNode::get_deleter_mut(
            &raw mut (*__u).__bucket_list,
        ));
        *BucketListDeallocatorI32HashNode::size_mut(UniquePtrArrayI32HashNode::get_deleter_mut(
            &raw mut (*__u).__bucket_list,
        )) = 0;
        Self::__move_assign_alloc(this, __u);
        *Self::size_mut(this) = *Self::size_mut(__u);
        hash::<i32>::assign_move_builtin(Self::hash_function_mut(this), *Self::hash_function_mut(__u));
        *Self::max_load_factor_mut(this) = *Self::max_load_factor_mut(__u);
        equal_to::assign_move(Self::key_eq_mut(this), *Self::key_eq_mut(__u));
        (*this).__first_node.__next = (*__u).__first_node.__next;
        if *Self::size_mut(this) > 0 {
            *UniquePtrArrayI32HashNode::index(
                &raw const (*this).__bucket_list,
                __constrain_hash_2(__hash_node_base::__hash((*this).__first_node.__next), Self::bucket_count(this)),
            ) = __hash_node_base::__ptr(&raw mut (*this).__first_node);
            (*__u).__first_node.__next = ptr::null_mut();
            *Self::size_mut(__u) = 0;
        }
    }

    pub unsafe fn __erase_unique_i32(this: *mut Self, __k: *const i32) -> usize {
        let i = Self::find_mut_4::<__hash_impl<i32>>(this, __k);
        if eq(i, Self::end_mut(this)) {
            return 0;
        }
        Self::erase(this, __hash_const_iterator::from___hash_node(i));
        1
    }
}

impl
    HashTableZoneAllocator<
        *const CompilationDependency,
        CompilationDependencyHash,
        CompilationDependencyEqual,
        *const CompilationDependency,
    >
{
    #[inline]
    pub unsafe fn __emplace_unique(
        this: *mut Self,
        __args: *const *const CompilationDependency,
    ) -> PairCompilationDependencyHashIterator {
        __try_key_extraction_compilation_dependency(
            HashTableEmplaceUniqueClosureCompilationDependency { this_: this, _of: PhantomData },
            move |__args2: *const *const CompilationDependency| -> PairCompilationDependencyHashIterator {
                rt::scoped!(
                    UniquePtrCompilationDependency,
                    h = Self::__construct_node_compilation_dependency(this, __args2)
                );
                let r = Self::__node_insert_unique(this, UniquePtrCompilationDependency::get(&raw const h));
                if r.second {
                    UniquePtrCompilationDependency::release(&raw mut h);
                }
                r
            },
            __args,
        )
    }

    /// Prepare the container for an insertion of the value __value with the hash
    /// __hash. This does a lookup into the container to see if __value is already
    /// present, and performs a rehash if necessary. Returns a pointer to the
    /// existing element if it exists, otherwise nullptr.
    ///
    /// Note that this function does forward exceptions if key_eq() throws, and never
    /// mutates __value or actually inserts into the map.
    pub unsafe fn __node_insert_unique_prepare_compilation_dependency_hash(
        this: *mut Self,
        __hash: usize,
        __value: *mut *const CompilationDependency,
    ) -> *mut __hash_node_base<*mut __hash_node<*const CompilationDependency, *const CompilationDependency>> {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArrayCompilationDependency::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (__hash_node_base::__hash(ndptr) == __hash
                        || __constrain_hash_2(__hash_node_base::__hash(ndptr), bc) == chash)
                {
                    if __hash_node_base::__hash(ndptr) == __hash
                        && CompilationDependencyEqual::call(
                            Self::key_eq_mut(this),
                            *__hash_node::__get_value(__hash_node_base::__upcast(ndptr)),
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
        ptr::null_mut()
    }

    pub unsafe fn __node_insert_unique(
        this: *mut Self,
        __nd: *mut __hash_node<*const CompilationDependency, *const CompilationDependency>,
    ) -> PairCompilationDependencyHashIterator {
        (*__nd).__hash =
            CompilationDependencyHash::call(Self::hash_function_mut(this), *__hash_node::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare_compilation_dependency_hash(
            this,
            __hash_node_base::__hash(
                __nd as *const __hash_node_base<
                    *mut __hash_node<*const CompilationDependency, *const CompilationDependency>,
                >,
            ),
            __hash_node::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::__ptr(
                __nd as *mut __hash_node_base<
                    *mut __hash_node<*const CompilationDependency, *const CompilationDependency>,
                >,
            );
            inserted = true;
        }
        PairCompilationDependencyHashIterator::with_u1(__hash_iterator::with_node(existing_node), inserted)
    }

    pub unsafe fn __construct_node_compilation_dependency(
        this: *mut Self,
        __args: *const *const CompilationDependency,
    ) -> UniquePtrCompilationDependency {
        let na = Self::__node_alloc_mut(this);
        let mut h = UniquePtrCompilationDependency::with_ptr_move(
            allocator_traits::allocate::<__hash_node<*const CompilationDependency, *const CompilationDependency>>(
                na, 1,
            ),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at::<_, _, _, ZoneAllocator<__hash_node<*const CompilationDependency, *const CompilationDependency>>>(
            UniquePtrCompilationDependency::deref(&raw const h),
            /* hash = */ 0,
            na,
            *__args,
        );
        (*UniquePtrCompilationDependency::get_deleter(&raw mut h)).__value_constructed = true;
        (*UniquePtrCompilationDependency::arrow(&raw const h)).__hash = CompilationDependencyHash::call(
            Self::hash_function_mut(this),
            *__hash_node::__get_value(UniquePtrCompilationDependency::arrow(&raw const h)),
        );
        core::mem::forget(_h);
        h
    }
}

impl HashTableOperation {
    #[inline]
    pub unsafe fn __emplace_unique(this: *mut Self, __args: *mut *const Operation) -> PairOperationHashIterator {
        __try_key_extraction_operation(
            HashTableEmplaceUniqueClosureOperation { this_: this, _of: PhantomData },
            move |__args2: *mut *const Operation| -> PairOperationHashIterator {
                rt::scoped!(UniquePtrOperation, h = Self::__construct_node_operation(this, __args2));
                let r = Self::__node_insert_unique::<Operation>(this, UniquePtrOperation::get(&raw const h));
                if r.second {
                    UniquePtrOperation::release(&raw mut h);
                }
                r
            },
            __args,
        )
    }

    pub unsafe fn __construct_node_operation(this: *mut Self, __args: *mut *const Operation) -> UniquePtrOperation {
        let na = Self::__node_alloc_mut(this);
        let mut h = UniquePtrOperation::with_ptr_move(
            allocator_traits::allocate::<__hash_node<*const Operation, *const Operation>>(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at::<_, _, _, ZoneAllocator<__hash_node<*const Operation, *const Operation>>>(
            UniquePtrOperation::deref(&raw const h),
            /* hash = */ 0,
            na,
            *__args,
        );
        (*UniquePtrOperation::get_deleter(&raw mut h)).__value_constructed = true;
        (*UniquePtrOperation::arrow(&raw const h)).__hash = (*Self::hash_function_mut(this))
            .call_3::<Operation>(*__hash_node::__get_value(UniquePtrOperation::arrow(&raw const h)));
        core::mem::forget(_h);
        h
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
        this: *mut Self,
        __args: *mut *mut WasmCode,
        __args_2: *mut unique_ptr<DebugSideTable, default_delete<DebugSideTable>>,
    ) -> PairWasmCodeHashValueType {
        __try_key_extraction_3::<*const WasmCode, _, _, _, _, _, _, _, _, _>(
            HashTableEmplaceUniqueClosureDebugSideTable { this_: this, _of: PhantomData },
            move |__args2: *mut *mut WasmCode,
                  __args2_2: *mut unique_ptr<DebugSideTable, default_delete<DebugSideTable>>|
                  -> PairWasmCodeHashValueType {
                rt::scoped!(
                    UniquePtrWasmCodeHashValueType,
                    h = Self::__construct_node_unique_ptr::<WasmCode, *mut WasmCode>(this, __args2, __args2_2)
                );
                let r = Self::__node_insert_unique_hash_node(this, UniquePtrWasmCodeHashValueType::get(&raw const h));
                if r.second {
                    UniquePtrWasmCodeHashValueType::release(&raw mut h);
                }
                r
            },
            __args,
            __args_2,
        )
    }
}

impl HashTableI32SmallVector {
    #[inline]
    pub unsafe fn __emplace_unique_i32_tuple(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const i32>,
        __args_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut HashNodeI32SmallVector>, bool> {
        __try_key_extraction_piecewise_construct_t_tuple::<
            i32,
            tuple_1<*const i32>,
            tuple_0,
            SmallVector<i32, 32>,
            hash<i32>,
            equal_to<i32>,
            AllocatorI32I32,
            Self,
            *const piecewise_construct_t,
            *mut tuple_1<*const i32>,
            *mut tuple_0,
            (),
        >(
            HashTableEmplaceUniqueClosureI32TupleI32SmallVector { this_: this, _of: PhantomData },
            move |__args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const i32>,
                  __args2_3: *mut tuple_0|
                  -> pair<__hash_iterator<*mut HashNodeI32SmallVector>, bool> {
                rt::scoped!(unique_ptr_2<HashNodeI32SmallVector, __hash_node_destructor<allocator<HashNodeI32SmallVector>>>, h = Self::__construct_node_i32_tuple(this, __args2, __args2_2, __args2_3));
                let r = Self::__node_insert_unique(this, unique_ptr_2::get(&raw const h));
                if r.second {
                    unique_ptr_2::release(&raw mut h);
                }
                r
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn __construct_node_i32_tuple(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const i32>,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<HashNodeI32SmallVector, __hash_node_destructor<allocator<HashNodeI32SmallVector>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<HashNodeI32SmallVector, __hash_node_destructor<allocator<HashNodeI32SmallVector>>>>::with_ptr_move(allocator_traits::allocate::<HashNodeI32SmallVector>(na, 1), __hash_node_destructor::new(na, false));
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_hash_value_type_i32(
            unique_ptr_2::deref(&raw const h),
            /* hash = */ 0,
            *na,
            *__args,
            *__args_2,
            *__args_3,
        );
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        (*unique_ptr_2::arrow(&raw const h)).__hash = (*Self::hash_function_mut(this))
            .call(HashNodeI32SmallVector::__get_value(unique_ptr_2::arrow(&raw const h)));
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_hash_tuple_i32(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const i32>,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<HashNodeI32SmallVector, __hash_node_destructor<allocator<HashNodeI32SmallVector>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<HashNodeI32SmallVector, __hash_node_destructor<allocator<HashNodeI32SmallVector>>>>::with_ptr_move(allocator_traits::allocate::<HashNodeI32SmallVector>(na, 1), __hash_node_destructor::new(na, false));
        let _h = rt::guard(&raw mut h);
        __construct_at_i32_hash_value_type_usize(
            unique_ptr_2::deref(&raw const h),
            /* hash = */ __hash,
            *na,
            *__args,
            *__args_2,
            *__args_3,
        );
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl HashTableScriptData {
    #[inline]
    pub unsafe fn __emplace_unique_i32_move(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1_2<*mut i32>,
        __args_3: *mut TupleScript,
    ) -> pair<__hash_iterator<*mut HashNodeScriptData>, bool> {
        __try_key_extraction_piecewise_construct_t_tuple::<
            i32,
            tuple_1_2<*mut i32>,
            TupleScript,
            AllocationTrackerScriptData,
            hash<i32>,
            equal_to<i32>,
            allocator<pair<i32, AllocationTrackerScriptData>>,
            Self,
            *const piecewise_construct_t,
            *mut tuple_1_2<*mut i32>,
            *mut TupleScript,
            (),
        >(
            HashTableEmplaceUniqueClosureI32MoveIsolate { this_: this, _of: PhantomData },
            move |__args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1_2<*mut i32>,
                  __args2_3: *mut TupleScript|
                  -> pair<__hash_iterator<*mut HashNodeScriptData>, bool> {
                rt::scoped!(unique_ptr_2<HashNodeScriptData, __hash_node_destructor<allocator<HashNodeScriptData>>>, h = Self::__construct_node_i32_move(this, __args2, __args2_2, __args2_3));
                let r = Self::__node_insert_unique(this, unique_ptr_2::get(&raw const h));
                if r.second {
                    unique_ptr_2::release(&raw mut h);
                }
                r
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn __construct_node_i32_move(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1_2<*mut i32>,
        __args_3: *mut TupleScript,
    ) -> unique_ptr_2<HashNodeScriptData, __hash_node_destructor<allocator<HashNodeScriptData>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h =
            <unique_ptr_2<HashNodeScriptData, __hash_node_destructor<allocator<HashNodeScriptData>>>>::with_ptr_move(
                allocator_traits::allocate::<HashNodeScriptData>(na, 1),
                __hash_node_destructor::new(na, false),
            );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_ptr_ref::<
            tuple_1_2<*mut i32>,
            i32,
            AllocationTrackerScriptData,
            allocator<HashNodeScriptData>,
            *mut TupleScript,
            (),
        >(unique_ptr_2::deref(&raw const h), /* hash = */ 0, *na, *__args, *__args_2, __args_3);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        (*unique_ptr_2::arrow(&raw const h)).__hash =
            (*Self::hash_function_mut(this)).call(HashNodeScriptData::__get_value(unique_ptr_2::arrow(&raw const h)));
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_hash_script(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1_2<*mut i32>,
        __args_3: *mut TupleScript,
    ) -> unique_ptr_2<HashNodeScriptData, __hash_node_destructor<allocator<HashNodeScriptData>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h =
            <unique_ptr_2<HashNodeScriptData, __hash_node_destructor<allocator<HashNodeScriptData>>>>::with_ptr_move(
                allocator_traits::allocate::<HashNodeScriptData>(na, 1),
                __hash_node_destructor::new(na, false),
            );
        let _h = rt::guard(&raw mut h);
        __construct_at_with_5_args::<
            HashNodeScriptData,
            usize,
            allocator<HashNodeScriptData>,
            piecewise_construct_t,
            tuple_1_2<*mut i32>,
            *mut TupleScript,
            (),
        >(unique_ptr_2::deref(&raw const h), /* hash = */ __hash, *na, *__args, *__args_2, __args_3);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl HashTableV8DebuggerId {
    #[inline]
    pub unsafe fn __emplace_unique_i32_hash_value_type_v8_debugger_id(
        this: *mut Self,
        __args: *mut pair<i32, V8DebuggerId>,
    ) -> pair<__hash_iterator<*mut HashNodeV8DebuggerId>, bool> {
        __try_key_extraction_i32(
            HashTableEmplaceUniqueClosureI32HashValueTypeV8DebuggerId { this_: this, _of: PhantomData },
            move |__args2: *mut pair<i32, V8DebuggerId>| -> pair<__hash_iterator<*mut HashNodeV8DebuggerId>, bool> {
                rt::scoped!(unique_ptr_2<HashNodeV8DebuggerId, __hash_node_destructor<allocator<HashNodeV8DebuggerId>>>, h = Self::__construct_node_i32_hash_value_type(this, __args2));
                let r = Self::__node_insert_unique(this, unique_ptr_2::get(&raw const h));
                if r.second {
                    unique_ptr_2::release(&raw mut h);
                }
                r
            },
            __args,
        )
    }

    pub unsafe fn __construct_node_i32_hash_value_type(
        this: *mut Self,
        __args: *mut pair<i32, V8DebuggerId>,
    ) -> unique_ptr_2<HashNodeV8DebuggerId, __hash_node_destructor<allocator<HashNodeV8DebuggerId>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<HashNodeV8DebuggerId, __hash_node_destructor<allocator<HashNodeV8DebuggerId>>>>::with_ptr_move(allocator_traits::allocate::<HashNodeV8DebuggerId>(na, 1), __hash_node_destructor::new(na, false));
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_hash_value_type::<_, _, _, _, allocator<HashNodeV8DebuggerId>>(
            unique_ptr_2::deref(&raw const h),
            /* hash = */ 0,
            *na,
            __args,
        );
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        (*unique_ptr_2::arrow(&raw const h)).__hash =
            (*Self::hash_function_mut(this)).call(HashNodeV8DebuggerId::__get_value(unique_ptr_2::arrow(&raw const h)));
        core::mem::forget(_h);
        h
    }
}

impl HashTableNodeI32Pair {
    #[inline]
    pub unsafe fn __emplace_unique_i32(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const pair<i32, i8>>,
        __args_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut HashNodeNodeI32Pair>, bool> {
        __try_key_extraction_i32_pair_tuple(
            HashTableEmplaceUniqueClosureI32PairTuple { this_: this, _of: PhantomData },
            move |__args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const pair<i32, i8>>,
                  __args2_3: *mut tuple_0|
                  -> pair<__hash_iterator<*mut HashNodeNodeI32Pair>, bool> {
                rt::scoped!(unique_ptr_2<HashNodeNodeI32Pair, __hash_node_destructor<ZoneAllocator<HashNodeNodeI32Pair>>>, h = Self::__construct_node_tuple(this, __args2, __args2_2, __args2_3));
                let r = Self::__node_insert_unique_i32(this, unique_ptr_2::get(&raw const h));
                if r.second {
                    unique_ptr_2::release(&raw mut h);
                }
                r
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn __node_insert_unique_i32(
        this: *mut Self,
        __nd: *mut HashNodeNodeI32Pair,
    ) -> pair<__hash_iterator<*mut HashNodeNodeI32Pair>, bool> {
        (*__nd).__hash = (*Self::hash_function_mut(this)).call(HashNodeNodeI32Pair::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base::__hash(__nd as *const __hash_node_base<*mut HashNodeNodeI32Pair>),
            HashNodeNodeI32Pair::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::__ptr(__nd as *mut __hash_node_base<*mut HashNodeNodeI32Pair>);
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(existing_node), inserted)
    }
}

impl HashTableUsizePtr {
    #[inline]
    pub unsafe fn __emplace_unique_usize(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut *mut usize,
    ) -> pair<__hash_iterator<*mut HashNodeUsizePtr>, bool> {
        __try_key_extraction_3::<u32, _, _, _, _, _, _, _, _, _>(
            HashTableEmplaceUniqueClosureUsizePtr { this_: this, _of: PhantomData },
            move |__args2: i32, __args2_2: *mut usize| -> pair<__hash_iterator<*mut HashNodeUsizePtr>, bool> {
                rt::scoped!(unique_ptr_2<HashNodeUsizePtr, __hash_node_destructor<allocator<HashNodeUsizePtr>>>, h = Self::__construct_node_2::<i32, *mut *mut usize, i32, *mut usize>(this, __args2, __args2_2));
                let r = Self::__node_insert_unique_hash_node(this, unique_ptr_2::get(&raw const h));
                if r.second {
                    unique_ptr_2::release(&raw mut h);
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
        this: *mut Self,
        __args: *mut pair<u32, VariableTrackerState>,
    ) -> pair<__hash_iterator<*mut HashNodeVariableTrackerState>, bool> {
        __try_key_extraction_pair::<u32, VariableTrackerState, hashing::hash<u32>>(HashTableEmplaceUniqueClosureU32HashValueTypeVariableTrackerState { this_: this, _of: PhantomData }, move |__args2: *mut pair<u32, VariableTrackerState>| -> pair<__hash_iterator<*mut HashNodeVariableTrackerState>, bool> {
            rt::scoped!(unique_ptr_2<HashNodeVariableTrackerState, __hash_node_destructor<ZoneAllocator<HashNodeVariableTrackerState>>>, h = Self::__construct_node_u32(this, __args2));
            let r = Self::__node_insert_unique(this, unique_ptr_2::get(&raw const h));
            if r.second {
                unique_ptr_2::release(&raw mut h);
            }
            r
        }, __args)
    }

    pub unsafe fn __construct_node_u32(
        this: *mut Self,
        __args: *mut pair<u32, VariableTrackerState>,
    ) -> unique_ptr_2<HashNodeVariableTrackerState, __hash_node_destructor<ZoneAllocator<HashNodeVariableTrackerState>>>
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            HashNodeVariableTrackerState,
            __hash_node_destructor<ZoneAllocator<HashNodeVariableTrackerState>>,
        >>::with_ptr_move(
            allocator_traits::allocate::<HashNodeVariableTrackerState>(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_hash_value_type::<_, _, _, _, ZoneAllocator<HashNodeVariableTrackerState>>(
            unique_ptr_2::deref(&raw const h),
            /* hash = */ 0,
            na,
            __args,
        );
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        (*unique_ptr_2::arrow(&raw const h)).__hash = (*Self::hash_function_mut(this))
            .call_pair_2(HashNodeVariableTrackerState::__get_value(unique_ptr_2::arrow(&raw const h)));
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_hash_u32(
        this: *mut Self,
        __hash: usize,
        __args: *mut pair<u32, VariableTrackerState>,
    ) -> unique_ptr_2<HashNodeVariableTrackerState, __hash_node_destructor<ZoneAllocator<HashNodeVariableTrackerState>>>
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            HashNodeVariableTrackerState,
            __hash_node_destructor<ZoneAllocator<HashNodeVariableTrackerState>>,
        >>::with_ptr_move(
            allocator_traits::allocate::<HashNodeVariableTrackerState>(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_usize_hash_value_type::<_, _, _, _, ZoneAllocator<HashNodeVariableTrackerState>>(
            unique_ptr_2::deref(&raw const h),
            /* hash = */ __hash,
            na,
            __args,
        );
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl HashTableVirtualObjectU32 {
    #[inline]
    pub unsafe fn __emplace_unique_u32(
        this: *mut Self,
        __args: *mut pair<u32, *mut VirtualObject>,
    ) -> pair<__hash_iterator<*mut HashNodeVirtualObjectU32>, bool> {
        __try_key_extraction_emplace_unique_closure::<u32, _, _, _, _, _, _, *mut pair<u32, *mut VirtualObject>, _, _>(HashTableEmplaceUniqueClosureU32HashValueTypeVirtualObject { this_: this, _of: PhantomData }, move |__args2: *mut pair<u32, *mut VirtualObject>| -> pair<__hash_iterator<*mut HashNodeVirtualObjectU32>, bool> {
            rt::scoped!(unique_ptr_2<HashNodeVirtualObjectU32, __hash_node_destructor<ZoneAllocator<HashNodeVirtualObjectU32>>>, h = Self::__construct_node_u32(this, __args2));
            let r = Self::__node_insert_unique_hash_node(this, unique_ptr_2::get(&raw const h));
            if r.second {
                unique_ptr_2::release(&raw mut h);
            }
            r
        }, __args)
    }

    pub unsafe fn __construct_node_u32(
        this: *mut Self,
        __args: *mut pair<u32, *mut VirtualObject>,
    ) -> unique_ptr_2<HashNodeVirtualObjectU32, __hash_node_destructor<ZoneAllocator<HashNodeVirtualObjectU32>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            HashNodeVirtualObjectU32,
            __hash_node_destructor<ZoneAllocator<HashNodeVirtualObjectU32>>,
        >>::with_ptr_move(
            allocator_traits::allocate::<HashNodeVirtualObjectU32>(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_hash_value_type::<_, _, _, _, ZoneAllocator<HashNodeVirtualObjectU32>>(
            unique_ptr_2::deref(&raw const h),
            /* hash = */ 0,
            na,
            *__args,
        );
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        (*unique_ptr_2::arrow(&raw const h)).__hash = (*Self::hash_function_mut(this))
            .call_pair(*HashNodeVirtualObjectU32::__get_value(unique_ptr_2::arrow(&raw const h)));
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_hash_u32(
        this: *mut Self,
        __hash: usize,
        __args: *mut pair<u32, *mut VirtualObject>,
    ) -> unique_ptr_2<HashNodeVirtualObjectU32, __hash_node_destructor<ZoneAllocator<HashNodeVirtualObjectU32>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            HashNodeVirtualObjectU32,
            __hash_node_destructor<ZoneAllocator<HashNodeVirtualObjectU32>>,
        >>::with_ptr_move(
            allocator_traits::allocate::<HashNodeVirtualObjectU32>(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_usize_hash_value_type::<_, _, _, _, ZoneAllocator<HashNodeVirtualObjectU32>>(
            unique_ptr_2::deref(&raw const h),
            /* hash = */ __hash,
            na,
            *__args,
        );
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl HashTableU32JSDispatchHandle {
    #[inline]
    pub unsafe fn __emplace_unique_js_dispatch_handle(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const JSDispatchHandle>,
        __args_3: *mut tuple_1_2<*mut u32>,
    ) -> pair<__hash_iterator<*mut HashNodeU32JSDispatchHandle>, bool> {
        __try_key_extraction_piecewise_construct_t_js_dispatch_handle::<tuple_1_2<*mut u32>>(
            HashTableEmplaceUniqueClosureJSDispatchHandleU32 { this_: this, _of: PhantomData },
            move |__args2: piecewise_construct_t,
                  __args2_2: tuple_1<*const JSDispatchHandle>,
                  __args2_3: tuple_1_2<*mut u32>|
                  -> pair<__hash_iterator<*mut HashNodeU32JSDispatchHandle>, bool> {
                rt::scoped!(unique_ptr_2<HashNodeU32JSDispatchHandle, __hash_node_destructor<allocator<HashNodeU32JSDispatchHandle>>>, h = Self::__construct_node_js_dispatch_handle(this, __args2, __args2_2, __args2_3));
                let r = Self::__node_insert_unique_hash_value_type(this, unique_ptr_2::get(&raw const h));
                if r.second {
                    unique_ptr_2::release(&raw mut h);
                }
                r
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn find_mut_js_dispatch_handle(
        this: *mut Self,
        __k: *const JSDispatchHandle,
    ) -> __hash_iterator<*mut HashNodeU32JSDispatchHandle> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash = (*Self::hash_function_mut(this)).call_value(__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayJSDispatchHandle::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::__hash(nd) == hash
                        || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::__hash(nd) == hash
                        && (*Self::key_eq_mut(this))
                            .call_value(*HashNodeU32JSDispatchHandle::__get_value(__hash_node_base::__upcast(nd)), *__k)
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_mut(this)
    }

    pub unsafe fn __construct_node_js_dispatch_handle(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const JSDispatchHandle>,
        __args_3: tuple_1_2<*mut u32>,
    ) -> unique_ptr_2<HashNodeU32JSDispatchHandle, __hash_node_destructor<allocator<HashNodeU32JSDispatchHandle>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            HashNodeU32JSDispatchHandle,
            __hash_node_destructor<allocator<HashNodeU32JSDispatchHandle>>,
        >>::with_ptr_move(
            allocator_traits::allocate::<HashNodeU32JSDispatchHandle>(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_ptr_hash_value_type(
            unique_ptr_2::deref(&raw const h),
            /* hash = */ 0,
            *na,
            __args,
            __args_2,
            __args_3,
        );
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        (*unique_ptr_2::arrow(&raw const h)).__hash = (*Self::hash_function_mut(this))
            .call(HashNodeU32JSDispatchHandle::__get_value(unique_ptr_2::arrow(&raw const h)));
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_hash_u32(
        this: *mut Self,
        __hash: usize,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const JSDispatchHandle>,
        __args_3: tuple_1_2<*mut u32>,
    ) -> unique_ptr_2<HashNodeU32JSDispatchHandle, __hash_node_destructor<allocator<HashNodeU32JSDispatchHandle>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            HashNodeU32JSDispatchHandle,
            __hash_node_destructor<allocator<HashNodeU32JSDispatchHandle>>,
        >>::with_ptr_move(
            allocator_traits::allocate::<HashNodeU32JSDispatchHandle>(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_usize_ptr(
            unique_ptr_2::deref(&raw const h),
            /* hash = */ __hash,
            *na,
            __args,
            __args_2,
            __args_3,
        );
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl HashTableProfileNode {
    #[inline]
    pub unsafe fn __emplace_unique_code_entry_and_position(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1_2<*mut CodeEntryAndPosition>,
        __args_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut HashNodeProfileNode>, bool> {
        __try_key_extraction_piecewise_construct_t_tuple::<
            CodeEntryAndPosition,
            tuple_1_2<*mut CodeEntryAndPosition>,
            tuple_0,
            *mut ProfileNode,
            ProfileNodeHasher,
            ProfileNodeEquals,
            allocator<pair<CodeEntryAndPosition, *mut ProfileNode>>,
            Self,
            piecewise_construct_t,
            tuple_1_2<*mut CodeEntryAndPosition>,
            tuple_0,
            (),
        >(
            HashTableEmplaceUniqueClosureCodeEntryAndPosition { this_: this, _of: PhantomData },
            move |__args2: piecewise_construct_t,
                  __args2_2: tuple_1_2<*mut CodeEntryAndPosition>,
                  __args2_3: tuple_0|
                  -> pair<__hash_iterator<*mut HashNodeProfileNode>, bool> {
                rt::scoped!(unique_ptr_2<HashNodeProfileNode, __hash_node_destructor<allocator<HashNodeProfileNode>>>, h = Self::__construct_node_tuple_tuple::<tuple_1_2<*mut CodeEntryAndPosition>>(this, __args2, __args2_2, __args2_3));
                let r = Self::__node_insert_unique(this, unique_ptr_2::get(&raw const h));
                if r.second {
                    unique_ptr_2::release(&raw mut h);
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
        this: *mut Self,
        __args: *const FunctionSig,
        __args_2: *mut ModuleTypeIndex,
    ) -> pair<__hash_iterator<*mut HashNodeModuleTypeIndex>, bool> {
        __try_key_extraction_function_sig(
            HashTableEmplaceUniqueClosureModuleTypeIndex { this_: this, _of: PhantomData },
            move |__args2: *const FunctionSig,
                  __args2_2: *mut ModuleTypeIndex|
                  -> pair<__hash_iterator<*mut HashNodeModuleTypeIndex>, bool> {
                rt::scoped!(unique_ptr_2<HashNodeModuleTypeIndex, __hash_node_destructor<ZoneAllocator<HashNodeModuleTypeIndex>>>, h = Self::__construct_node_module_type_index(this, __args2, __args2_2));
                let r = Self::__node_insert_unique(this, unique_ptr_2::get(&raw const h));
                if r.second {
                    unique_ptr_2::release(&raw mut h);
                }
                r
            },
            __args,
            __args_2,
        )
    }

    pub unsafe fn __construct_node_module_type_index(
        this: *mut Self,
        __args: *const FunctionSig,
        __args_2: *mut ModuleTypeIndex,
    ) -> unique_ptr_2<HashNodeModuleTypeIndex, __hash_node_destructor<ZoneAllocator<HashNodeModuleTypeIndex>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            HashNodeModuleTypeIndex,
            __hash_node_destructor<ZoneAllocator<HashNodeModuleTypeIndex>>,
        >>::with_ptr_move(
            allocator_traits::allocate::<HashNodeModuleTypeIndex>(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_i32_move::<
            *const FunctionSig,
            *mut ModuleTypeIndex,
            __hash_value_type<FunctionSig, ModuleTypeIndex>,
            FunctionSig,
            ModuleTypeIndex,
            *mut ZoneAllocator<HashNodeModuleTypeIndex>,
            *const FunctionSig,
            ModuleTypeIndex,
            ZoneAllocator<HashNodeModuleTypeIndex>,
        >(unique_ptr_2::deref(&raw const h), /* hash = */ 0, na, __args, *__args_2);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        (*unique_ptr_2::arrow(&raw const h)).__hash = (*Self::hash_function_mut(this))
            .call_function_sig(HashNodeModuleTypeIndex::__get_value(unique_ptr_2::arrow(&raw const h)));
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_hash_function_sig(
        this: *mut Self,
        __hash: usize,
        __args: *const FunctionSig,
        __args_2: *mut ModuleTypeIndex,
    ) -> unique_ptr_2<HashNodeModuleTypeIndex, __hash_node_destructor<ZoneAllocator<HashNodeModuleTypeIndex>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            HashNodeModuleTypeIndex,
            __hash_node_destructor<ZoneAllocator<HashNodeModuleTypeIndex>>,
        >>::with_ptr_move(
            allocator_traits::allocate::<HashNodeModuleTypeIndex>(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_usize_usize::<
            *const FunctionSig,
            *mut ModuleTypeIndex,
            FunctionSig,
            ModuleTypeIndex,
            *mut ZoneAllocator<HashNodeModuleTypeIndex>,
            *const FunctionSig,
            ModuleTypeIndex,
            ZoneAllocator<HashNodeModuleTypeIndex>,
        >(unique_ptr_2::deref(&raw const h), /* hash = */ __hash, na, __args, *__args_2);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl HashTableNativeContextTagInfo {
    #[inline]
    pub unsafe fn __emplace_unique_native_context_tag_info_js_prototype(
        this: *mut Self,
        __args: *mut TaggedUnion<JSPrototype>,
        __args_2: *mut NativeContextTagInfo,
    ) -> pair<__hash_iterator<*mut HashNodeNativeContextTagInfo>, bool> {
        __try_key_extraction_3::<TaggedHeapObject, _, _, _, _, _, _, _, _, _>(
            HashTableEmplaceUniqueClosureNativeContextTagInfoJSPrototype { this_: this, _of: PhantomData },
            move |__args2: TaggedUnion<JSPrototype>,
                  __args2_2: NativeContextTagInfo|
                  -> pair<__hash_iterator<*mut HashNodeNativeContextTagInfo>, bool> {
                rt::scoped!(unique_ptr_2<HashNodeNativeContextTagInfo, __hash_node_destructor<allocator<HashNodeNativeContextTagInfo>>>, h = Self::__construct_node_3::<TaggedUnion<JSPrototype>, NativeContextTagInfo, TaggedUnion<JSPrototype>, NativeContextTagInfo>(this, __args2, __args2_2));
                let r = Self::__node_insert_unique(this, unique_ptr_2::get(&raw const h));
                if r.second {
                    unique_ptr_2::release(&raw mut h);
                }
                r
            },
            *__args,
            *__args_2,
        )
    }
}

impl HashTableAbstractCode {
    #[inline]
    pub unsafe fn __emplace_unique_abstract_code(
        this: *mut Self,
        __args: *mut Tagged<SharedFunctionInfo>,
        __args_2: *mut Tagged<AbstractCode>,
    ) -> pair<__hash_iterator<*mut HashNodeAbstractCode>, bool> {
        __try_key_extraction_3::<pair<Tagged<SharedFunctionInfo>, Tagged<AbstractCode>>, _, _, _, _, _, _, _, _, _>(
            HashTableEmplaceUniqueClosureAbstractCode { this_: this, _of: PhantomData },
            move |__args2: Tagged<SharedFunctionInfo>,
                  __args2_2: Tagged<AbstractCode>|
                  -> pair<__hash_iterator<*mut HashNodeAbstractCode>, bool> {
                rt::scoped!(unique_ptr_2<HashNodeAbstractCode, __hash_node_destructor<allocator<HashNodeAbstractCode>>>, h = Self::__construct_node_abstract_code(this, __args2, __args2_2));
                let r = Self::__node_insert_unique_shared_function_info(this, unique_ptr_2::get(&raw const h));
                if r.second {
                    unique_ptr_2::release(&raw mut h);
                }
                r
            },
            *__args,
            *__args_2,
        )
    }

    #[inline]
    pub unsafe fn with_hf(
        __hf: *const EnumerateCompiledFunctionsClosure,
        __eql: *const EqualToSharedFunctionInfo,
    ) -> Self {
        Self {
            __bucket_list: UniquePtrArraySharedFunctionInfo::with_mutrtcvoid(
                ptr::null_mut(),
                &mut __bucket_list_deallocator::<allocator<*mut __hash_node_base<*mut HashNodeAbstractCode>>>::new(),
            ),
            __first_node: __hash_node_base::new(),
            __size: 0,
            __max_load_factor: 1.0,
            _of: PhantomData,
        }
    }

    pub unsafe fn __node_insert_unique_shared_function_info(
        this: *mut Self,
        __nd: *mut HashNodeAbstractCode,
    ) -> pair<__hash_iterator<*mut HashNodeAbstractCode>, bool> {
        (*__nd).__hash = EnumerateCompiledFunctionsClosure::call(
            Self::hash_function_mut(this),
            *HashNodeAbstractCode::__get_value(__nd),
        );
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base::__hash(__nd as *const __hash_node_base<*mut HashNodeAbstractCode>),
            HashNodeAbstractCode::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::__ptr(__nd as *mut __hash_node_base<*mut HashNodeAbstractCode>);
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(existing_node), inserted)
    }

    pub unsafe fn __construct_node_abstract_code(
        this: *mut Self,
        __args: Tagged<SharedFunctionInfo>,
        __args_2: Tagged<AbstractCode>,
    ) -> unique_ptr_2<HashNodeAbstractCode, __hash_node_destructor<allocator<HashNodeAbstractCode>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<HashNodeAbstractCode, __hash_node_destructor<allocator<HashNodeAbstractCode>>>>::with_ptr_move(allocator_traits::allocate::<HashNodeAbstractCode>(na, 1), __hash_node_destructor::new(na, false));
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_i32_move::<
            *mut Tagged<SharedFunctionInfo>,
            *mut Tagged<AbstractCode>,
            pair<Tagged<SharedFunctionInfo>, Tagged<AbstractCode>>,
            Tagged<SharedFunctionInfo>,
            Tagged<AbstractCode>,
            allocator<HashNodeAbstractCode>,
            Tagged<SharedFunctionInfo>,
            Tagged<AbstractCode>,
            allocator<HashNodeAbstractCode>,
        >(unique_ptr_2::deref(&raw const h), /* hash = */ 0, *na, __args, __args_2);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        (*unique_ptr_2::arrow(&raw const h)).__hash = EnumerateCompiledFunctionsClosure::call(
            Self::hash_function_mut(this),
            *HashNodeAbstractCode::__get_value(unique_ptr_2::arrow(&raw const h)),
        );
        core::mem::forget(_h);
        h
    }
}

impl HashTableWasmWrapperHandleSharedPtrWasmWrapperHandle {
    #[inline]
    pub unsafe fn __emplace_unique_wasm_wrapper_handle(
        this: *mut Self,
        __args: *mut shared_ptr<WasmWrapperHandle>,
    ) -> pair<HashIteratorWasmWrapperHandle, bool> {
        __try_key_extraction_wasm_wrapper_handle(
            HashTableEmplaceUniqueClosureWasmWrapperHandleWasmWrapperHandle { this_: this, _of: PhantomData },
            move |__args2: *mut shared_ptr<WasmWrapperHandle>| -> pair<HashIteratorWasmWrapperHandle, bool> {
                rt::scoped!(
                    UniquePtrWasmWrapperHandle,
                    h = Self::__construct_node::<shared_ptr<WasmWrapperHandle>, *mut shared_ptr<WasmWrapperHandle>>(
                        this, __args2
                    )
                );
                let r = Self::__node_insert_unique_hash_node(this, UniquePtrWasmWrapperHandle::get(&raw const h));
                if r.second {
                    UniquePtrWasmWrapperHandle::release(&raw mut h);
                }
                r
            },
            __args,
        )
    }
}

impl __hash_table<string, HashBasicString, equal_to<string>> {
    #[inline]
    pub unsafe fn __emplace_unique_string_basic_string(
        this: *mut Self,
        __args: *const string,
    ) -> PairStringHashNodeHashIterator {
        __try_key_extraction_string_emplace_unique_closure(
            HashTableEmplaceUniqueClosureStringBasicString { this_: this, _of: PhantomData },
            move |__args2: *const string| -> PairStringHashNodeHashIterator {
                rt::scoped!(UniquePtrStringHashNode, h = Self::__construct_node_string::<*const string>(this, __args2));
                let r = Self::__node_insert_unique_string(this, UniquePtrStringHashNode::get(&raw const h));
                if r.second {
                    UniquePtrStringHashNode::release(&raw mut h);
                }
                r
            },
            __args,
        )
    }

    pub unsafe fn __node_insert_unique_string(
        this: *mut Self,
        __nd: *mut __hash_node<string, string>,
    ) -> PairStringHashNodeHashIterator {
        (*__nd).__hash =
            (*(Self::hash_function_mut(this) as *const __string_hash)).call(__hash_node::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare_usize(
            this,
            __hash_node_base::__hash(__nd as *const __hash_node_base<*mut __hash_node<string, string>>),
            __hash_node::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::__ptr(__nd as *mut __hash_node_base<*mut __hash_node<string, string>>);
            inserted = true;
        }
        PairStringHashNodeHashIterator::with_u1(__hash_iterator::with_node(existing_node), inserted)
    }
}

impl HashTableU32 {
    #[inline]
    pub unsafe fn __emplace_unique_u32(this: *mut Self, __args: *mut i32) -> PairU32HashNodeHashIterator {
        __try_key_extraction_emplace_unique_closure_2::<u32, _, _, _, _, _, _>(
            HashTableEmplaceUniqueClosureU32I32 { this_: this, _of: PhantomData },
            move |__args2: i32| -> PairU32HashNodeHashIterator {
                rt::scoped!(
                    UniquePtrU32HashNode,
                    h = Self::__construct_node_2::<*mut i32, i32, __hash_impl<u32>>(this, __args2)
                );
                let r = Self::__node_insert_unique_hash_node_2::<__hash_impl<u32>>(
                    this,
                    UniquePtrU32HashNode::get(&raw const h),
                );
                if r.second {
                    UniquePtrU32HashNode::release(&raw mut h);
                }
                r
            },
            *__args,
        )
    }
}

impl __hash_table<*mut CodeEntry, CodeEntryHasher, CodeEntryEquals> {
    #[inline]
    pub unsafe fn __emplace_unique_code_entry(
        this: *mut Self,
        __args: *const *mut CodeEntry,
    ) -> PairCodeEntryHashIterator {
        __try_key_extraction_code_entry(
            HashTableEmplaceUniqueClosureCodeEntry { this_: this, _of: PhantomData },
            move |__args2: *mut CodeEntry| -> PairCodeEntryHashIterator {
                rt::scoped!(
                    UniquePtrCodeEntry,
                    h = Self::__construct_node::<*const *mut CodeEntry, *mut CodeEntry>(this, __args2)
                );
                let r = Self::__node_insert_unique_code_entry(this, UniquePtrCodeEntry::get(&raw const h));
                if r.second {
                    UniquePtrCodeEntry::release(&raw mut h);
                }
                r
            },
            __args,
        )
    }

    pub unsafe fn __move_assign(this: *mut Self, __u: *mut Self, p2: false_type) {
        Self::clear(this);
        UniquePtrArrayCodeEntry::reset_with_ptr(
            &raw mut (*this).__bucket_list,
            UniquePtrArrayCodeEntry::release(&raw mut (*__u).__bucket_list),
        );
        *BucketListDeallocatorCodeEntry::size_mut(UniquePtrArrayCodeEntry::get_deleter_mut(
            &raw mut (*this).__bucket_list,
        )) = *BucketListDeallocatorCodeEntry::size_mut(UniquePtrArrayCodeEntry::get_deleter_mut(
            &raw mut (*__u).__bucket_list,
        ));
        *BucketListDeallocatorCodeEntry::size_mut(UniquePtrArrayCodeEntry::get_deleter_mut(
            &raw mut (*__u).__bucket_list,
        )) = 0;
        Self::__move_assign_alloc(this, __u);
        *Self::size_mut(this) = *Self::size_mut(__u);
        *Self::max_load_factor_mut(this) = *Self::max_load_factor_mut(__u);
        (*this).__first_node.__next = (*__u).__first_node.__next;
        if *Self::size_mut(this) > 0 {
            *UniquePtrArrayCodeEntry::index(
                &raw const (*this).__bucket_list,
                __constrain_hash_2(__hash_node_base::__hash((*this).__first_node.__next), Self::bucket_count(this)),
            ) = __hash_node_base::__ptr(&raw mut (*this).__first_node);
            (*__u).__first_node.__next = ptr::null_mut();
            *Self::size_mut(__u) = 0;
        }
    }

    pub unsafe fn __node_insert_unique_prepare_code_entry(
        this: *mut Self,
        __hash: usize,
        __value: *mut *mut CodeEntry,
    ) -> *mut __hash_node_base<*mut __hash_node<*mut CodeEntry, *mut CodeEntry>> {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArrayCodeEntry::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (__hash_node_base::__hash(ndptr) == __hash
                        || __constrain_hash_2(__hash_node_base::__hash(ndptr), bc) == chash)
                {
                    if __hash_node_base::__hash(ndptr) == __hash
                        && (*Self::key_eq_mut(this))
                            .call(*__hash_node::__get_value(__hash_node_base::__upcast(ndptr)), *__value)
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
        ptr::null_mut()
    }

    pub unsafe fn __node_insert_unique_code_entry(
        this: *mut Self,
        __nd: *mut __hash_node<*mut CodeEntry, *mut CodeEntry>,
    ) -> PairCodeEntryHashIterator {
        (*__nd).__hash = (*Self::hash_function_mut(this)).call(*__hash_node::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare_code_entry(
            this,
            __hash_node_base::__hash(__nd as *const __hash_node_base<*mut __hash_node<*mut CodeEntry, *mut CodeEntry>>),
            __hash_node::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::__ptr(
                __nd as *mut __hash_node_base<*mut __hash_node<*mut CodeEntry, *mut CodeEntry>>,
            );
            inserted = true;
        }
        PairCodeEntryHashIterator::with_u1(__hash_iterator::with_node(existing_node), inserted)
    }

    pub unsafe fn find_mut_code_entry(
        this: *mut Self,
        __k: *const *mut CodeEntry,
    ) -> __hash_iterator<*mut __hash_node<*mut CodeEntry, *mut CodeEntry>> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash = (*Self::hash_function_mut(this)).call(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayCodeEntry::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::__hash(nd) == hash
                        || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::__hash(nd) == hash
                        && (*Self::key_eq_mut(this))
                            .call(*__hash_node::__get_value(__hash_node_base::__upcast(nd)), *__k)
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

impl HashTableModule {
    #[inline]
    pub unsafe fn __emplace_unique_module(
        this: *mut Self,
        __args: *mut Handle<Module>,
    ) -> pair<HashIteratorModule, bool> {
        __try_key_extraction_module(
            HashTableEmplaceUniqueClosureModule { this_: this, _of: PhantomData },
            move |__args2: *mut Handle<Module>| -> pair<HashIteratorModule, bool> {
                rt::scoped!(UniquePtrModuleZoneAllocator, h = Self::__construct_node_module(this, __args2));
                let r = Self::__node_insert_unique_handle(this, UniquePtrModuleZoneAllocator::get(&raw const h));
                if r.second {
                    UniquePtrModuleZoneAllocator::release(&raw mut h);
                }
                r
            },
            __args,
        )
    }

    pub unsafe fn __construct_node_module(
        this: *mut Self,
        __args: *mut Handle<Module>,
    ) -> UniquePtrModuleZoneAllocator {
        let na = Self::__node_alloc_mut(this);
        let mut h = UniquePtrModuleZoneAllocator::with_ptr_move(
            allocator_traits::allocate::<__hash_node<Handle<Module>, Handle<Module>>>(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at::<_, _, _, ZoneAllocatorModule>(
            UniquePtrModuleZoneAllocator::deref(&raw const h),
            /* hash = */ 0,
            na,
            *__args,
        );
        (*UniquePtrModuleZoneAllocator::get_deleter(&raw mut h)).__value_constructed = true;
        (*UniquePtrModuleZoneAllocator::arrow(&raw const h)).__hash = (*Self::hash_function_mut(this)).call(
            DirectHandle::from_handle(*__hash_node::__get_value(UniquePtrModuleZoneAllocator::arrow(&raw const h))),
        );
        core::mem::forget(_h);
        h
    }
}

impl __hash_table<TaggedHeapObject, ObjectHasher, equal_to<TaggedHeapObject>> {
    #[inline]
    pub unsafe fn __emplace_unique_heap_object(
        this: *mut Self,
        __args: *const TaggedHeapObject,
    ) -> PairHeapObjectHashIterator {
        __try_key_extraction_heap_object(
            HashTableEmplaceUniqueClosureHeapObjectTaggedHeapObject { this_: this, _of: PhantomData },
            move |__args2: TaggedHeapObject| -> PairHeapObjectHashIterator {
                rt::scoped!(UniquePtrHeapObjectTagged, h = Self::__construct_node_2(this, __args2));
                let r = Self::__node_insert_unique_heap_object(this, UniquePtrHeapObjectTagged::get(&raw const h));
                if r.second {
                    UniquePtrHeapObjectTagged::release(&raw mut h);
                }
                r
            },
            __args,
        )
    }

    pub unsafe fn __node_insert_unique_heap_object(
        this: *mut Self,
        __nd: *mut __hash_node<TaggedHeapObject, TaggedHeapObject>,
    ) -> PairHeapObjectHashIterator {
        (*__nd).__hash = (*Self::hash_function_mut(this))
            .call(TaggedObject::from_tagged_impl((*__hash_node::__get_value(__nd)).base));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base::__hash(
                __nd as *const __hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>,
            ),
            __hash_node::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::__ptr(
                __nd as *mut __hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>,
            );
            inserted = true;
        }
        PairHeapObjectHashIterator::with_u1(__hash_iterator::with_node(existing_node), inserted)
    }

    pub unsafe fn find_heap_object(
        this: *const Self,
        __k: *const TaggedHeapObject,
    ) -> __hash_const_iterator<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>> {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call(TaggedObject::from_tagged_impl((*__k).base));
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayHeapObject::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == __hash_node_base::__hash(nd)
                        || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::__hash(nd) == hash
                        && (*Self::key_eq(this))
                            .call_heap_object(*__hash_node::__get_value(__hash_node_base::__upcast(nd)), *__k)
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

impl __hash_table<TaggedHeapObject, ObjectHasher, KeyEqualSafe> {
    #[inline]
    pub unsafe fn __emplace_unique_heap_object_tagged(
        this: *mut Self,
        __args: *const TaggedHeapObject,
    ) -> PairHeapObjectHashIterator {
        __try_key_extraction_heap_object_2(
            HashTableEmplaceUniqueClosureHeapObjectTaggedKeyEqualSafe { this_: this, _of: PhantomData },
            move |__args2: TaggedHeapObject| -> PairHeapObjectHashIterator {
                rt::scoped!(UniquePtrHeapObjectTagged, h = Self::__construct_node_2(this, __args2));
                let r = Self::__node_insert_unique_heap_object(this, UniquePtrHeapObjectTagged::get(&raw const h));
                if r.second {
                    UniquePtrHeapObjectTagged::release(&raw mut h);
                }
                r
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_heap_object_ref(
        this: *mut Self,
        __args: *mut TaggedHeapObject,
    ) -> PairHeapObjectHashIterator {
        __try_key_extraction_heap_object_ref(
            HashTableEmplaceUniqueClosureHeapObjectTaggedRef { this_: this, _of: PhantomData },
            move |__args2: TaggedHeapObject| -> PairHeapObjectHashIterator {
                rt::scoped!(UniquePtrHeapObjectTagged, h = Self::__construct_node_2(this, __args2));
                let r = Self::__node_insert_unique_heap_object(this, UniquePtrHeapObjectTagged::get(&raw const h));
                if r.second {
                    UniquePtrHeapObjectTagged::release(&raw mut h);
                }
                r
            },
            __args,
        )
    }

    pub unsafe fn __node_insert_unique_prepare_heap_object(
        this: *mut Self,
        __hash: usize,
        __value: *mut TaggedHeapObject,
    ) -> *mut __hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>> {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArrayHeapObject::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (__hash_node_base::__hash(ndptr) == __hash
                        || __constrain_hash_2(__hash_node_base::__hash(ndptr), bc) == chash)
                {
                    if __hash_node_base::__hash(ndptr) == __hash
                        && (*Self::key_eq_mut(this)).call(
                            TaggedObject::from_tagged_impl(
                                (*__hash_node::__get_value(__hash_node_base::__upcast(ndptr))).base,
                            ),
                            TaggedObject::from_tagged_impl((*__value).base),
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
        ptr::null_mut()
    }

    pub unsafe fn __node_insert_unique_heap_object(
        this: *mut Self,
        __nd: *mut __hash_node<TaggedHeapObject, TaggedHeapObject>,
    ) -> PairHeapObjectHashIterator {
        (*__nd).__hash = (*Self::hash_function_mut(this))
            .call(TaggedObject::from_tagged_impl((*__hash_node::__get_value(__nd)).base));
        let mut existing_node = Self::__node_insert_unique_prepare_heap_object(
            this,
            __hash_node_base::__hash(
                __nd as *const __hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>,
            ),
            __hash_node::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::__ptr(
                __nd as *mut __hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>,
            );
            inserted = true;
        }
        PairHeapObjectHashIterator::with_u1(__hash_iterator::with_node(existing_node), inserted)
    }

    pub unsafe fn find_mut_heap_object(
        this: *mut Self,
        __k: *const TaggedHeapObject,
    ) -> __hash_iterator<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash = (*Self::hash_function_mut(this)).call(TaggedObject::from_tagged_impl((*__k).base));
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayHeapObject::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::__hash(nd) == hash
                        || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::__hash(nd) == hash
                        && (*Self::key_eq_mut(this)).call(
                            TaggedObject::from_tagged_impl(
                                (*__hash_node::__get_value(__hash_node_base::__upcast(nd))).base,
                            ),
                            TaggedObject::from_tagged_impl((*__k).base),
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

    pub unsafe fn find_key_equal_safe(
        this: *const Self,
        __k: *const TaggedHeapObject,
    ) -> __hash_const_iterator<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>> {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call(TaggedObject::from_tagged_impl((*__k).base));
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayHeapObject::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == __hash_node_base::__hash(nd)
                        || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::__hash(nd) == hash
                        && (*Self::key_eq(this)).call(
                            TaggedObject::from_tagged_impl(
                                (*__hash_node::__get_value(__hash_node_base::__upcast(nd))).base,
                            ),
                            TaggedObject::from_tagged_impl((*__k).base),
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

    pub unsafe fn __erase_unique_heap_object(this: *mut Self, __k: *const TaggedHeapObject) -> usize {
        let i = Self::find_mut_heap_object(this, __k);
        if eq(i, Self::end_mut(this)) {
            return 0;
        }
        Self::erase(this, __hash_const_iterator::from___hash_node(i));
        1
    }

    #[inline]
    pub unsafe fn __count_unique_heap_object(this: *const Self, __k: *const TaggedHeapObject) -> usize {
        ne_hash_const_iterator(Self::find_key_equal_safe(this, __k), Self::end(this)) as usize
    }
}

impl HashTableSourceTextModule {
    #[inline]
    pub unsafe fn __emplace_unique(
        this: *mut Self,
        __args: *const Tagged<SourceTextModule>,
    ) -> pair<HashIteratorSourceTextModule, bool> {
        __try_key_extraction_source_text_module(
            HashTableEmplaceUniqueClosureSourceTextModule { this_: this, _of: PhantomData },
            move |__args2: *const Tagged<SourceTextModule>| -> pair<HashIteratorSourceTextModule, bool> {
                rt::scoped!(
                    UniquePtrSourceTextModuleTagged,
                    h = Self::__construct_node::<Tagged<Module>, SourceTextModule>(this, __args2)
                );
                let r = Self::__node_insert_unique(this, UniquePtrSourceTextModuleTagged::get(&raw const h));
                if r.second {
                    UniquePtrSourceTextModuleTagged::release(&raw mut h);
                }
                r
            },
            __args,
        )
    }

    pub unsafe fn __node_insert_unique(
        this: *mut Self,
        __nd: *mut __hash_node<Tagged<SourceTextModule>, Tagged<SourceTextModule>>,
    ) -> pair<HashIteratorSourceTextModule, bool> {
        (*__nd).__hash = (*Self::hash_function_mut(this)).call(Tagged::from_tagged(*__hash_node::__get_value(__nd)));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            HashNodeBaseSourceTextModule::__hash(__nd as *const HashNodeBaseSourceTextModule),
            __hash_node::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = HashNodeBaseSourceTextModule::__ptr(__nd as *mut HashNodeBaseSourceTextModule);
            inserted = true;
        }
        pair::with_u1(HashIteratorSourceTextModule::with_node(existing_node), inserted)
    }
}

impl HashTableEmplaceUniqueClosureCompilationDependency {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const *const CompilationDependency,
        __args2: *const *const CompilationDependency,
    ) -> PairCompilationDependencyHashIterator {
        let hash = CompilationDependencyHash::call(HashTableZoneAllocator::hash_function_mut((*this).this_), *__key);
        let mut bc = HashTableZoneAllocator::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = ptr::null_mut::<
            __hash_node_base<*mut __hash_node<*const CompilationDependency, *const CompilationDependency>>,
        >();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayCompilationDependency::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::__hash(nd) == hash
                            && CompilationDependencyEqual::call(
                                HashTableZoneAllocator::key_eq_mut((*this).this_),
                                *__hash_node::__get_value(__hash_node_base::__upcast(nd)),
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
                    UniquePtrCompilationDependency,
                    h = HashTableZoneAllocator::__construct_node_hash_2((*this).this_, hash, __args2)
                );
                if (*HashTableZoneAllocator::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableZoneAllocator::max_load_factor_mut((*this).this_)
                {
                    HashTableZoneAllocator::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableZoneAllocator::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableZoneAllocator::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableZoneAllocator::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn =
                    *UniquePtrArrayCompilationDependency::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*UniquePtrCompilationDependency::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::__ptr(UniquePtrCompilationDependency::get(&raw const h)
                        as *mut __hash_node_base<
                            *mut __hash_node<*const CompilationDependency, *const CompilationDependency>,
                        >);
                    // fix up __bucket_list_
                    *UniquePtrArrayCompilationDependency::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*UniquePtrCompilationDependency::arrow(&raw const h)).base.__next.is_null() {
                        *UniquePtrArrayCompilationDependency::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::__hash(
                                    (*UniquePtrCompilationDependency::arrow(&raw const h)).base.__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::__ptr(UniquePtrCompilationDependency::get(&raw const h)
                            as *mut __hash_node_base<
                                *mut __hash_node<*const CompilationDependency, *const CompilationDependency>,
                            >);
                    }
                } else {
                    (*UniquePtrCompilationDependency::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = UniquePtrCompilationDependency::get(&raw const h)
                        as *mut __hash_node_base<
                            *mut __hash_node<*const CompilationDependency, *const CompilationDependency>,
                        >;
                }
                nd = UniquePtrCompilationDependency::release(&raw mut h)
                    as *mut __hash_node_base<
                        *mut __hash_node<*const CompilationDependency, *const CompilationDependency>,
                    >;
                // increment size
                let p = HashTableZoneAllocator::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairCompilationDependencyHashIterator::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureI32HashValueTypeV8DebuggerId {
    #[inline]
    pub unsafe fn call_i32(
        this: *const Self,
        __key: *const i32,
        __args2: *mut pair<i32, V8DebuggerId>,
    ) -> pair<__hash_iterator<*mut HashNodeV8DebuggerId>, bool> {
        let hash = (*HashTableV8DebuggerId::hash_function_mut((*this).this_)).call_value(*__key);
        let mut bc = HashTableV8DebuggerId::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = ptr::null_mut::<__hash_node_base<*mut HashNodeV8DebuggerId>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayI32HashValueTypeAllocator_22::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::__hash(nd) == hash
                            && (*HashTableV8DebuggerId::key_eq_mut((*this).this_))
                                .call_value_3(HashNodeV8DebuggerId::__get_value(__hash_node_base::__upcast(nd)), *__key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodeV8DebuggerId, __hash_node_destructor<allocator<HashNodeV8DebuggerId>>>, h = HashTableV8DebuggerId::__construct_node_hash_pair((*this).this_, hash, __args2));
                if (*HashTableV8DebuggerId::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableV8DebuggerId::max_load_factor_mut((*this).this_)
                {
                    HashTableV8DebuggerId::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableV8DebuggerId::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableV8DebuggerId::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableV8DebuggerId::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayI32HashValueTypeAllocator_22::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(unique_ptr_2::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeV8DebuggerId>)).__next =
                        (*pn).__next;
                    (*pn).__next = __hash_node_base::__ptr(
                        unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut HashNodeV8DebuggerId>
                    );
                    // fix up __bucket_list_
                    *UniquePtrArrayI32HashValueTypeAllocator_22::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(unique_ptr_2::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeV8DebuggerId>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayI32HashValueTypeAllocator_22::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::__hash(
                                    (*(unique_ptr_2::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut HashNodeV8DebuggerId>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::__ptr(
                            unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut HashNodeV8DebuggerId>
                        );
                    }
                } else {
                    (*(unique_ptr_2::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeV8DebuggerId>)).__next =
                        (*pn).__next;
                    (*pn).__next = unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut HashNodeV8DebuggerId>;
                }
                nd = unique_ptr_2::release(&raw mut h) as *mut __hash_node_base<*mut HashNodeV8DebuggerId>;
                // increment size
                let p = HashTableV8DebuggerId::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureI32PairTuple {
    #[inline]
    pub unsafe fn call_i32(
        this: *const Self,
        __key: *const pair<i32, i8>,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut tuple_1<*const pair<i32, i8>>,
        __args2_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut HashNodeNodeI32Pair>, bool> {
        let hash = (*HashTableNodeI32Pair::hash_function_mut((*this).this_)).call_value(__key);
        let mut bc = HashTableNodeI32Pair::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = ptr::null_mut::<__hash_node_base<*mut HashNodeNodeI32Pair>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayI32PairZoneAllocator::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::__hash(nd) == hash
                            && (*HashTableNodeI32Pair::key_eq_mut((*this).this_))
                                .call_value(*HashNodeNodeI32Pair::__get_value(__hash_node_base::__upcast(nd)), *__key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodeNodeI32Pair, __hash_node_destructor<ZoneAllocator<HashNodeNodeI32Pair>>>, h = HashTableNodeI32Pair::__construct_node_hash_piecewise_construct_t::<tuple_1<*const pair<i32, i8>>, ()>((*this).this_, hash, __args2, __args2_2, __args2_3));
                if (*HashTableNodeI32Pair::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableNodeI32Pair::max_load_factor_mut((*this).this_)
                {
                    HashTableNodeI32Pair::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableNodeI32Pair::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableNodeI32Pair::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableNodeI32Pair::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn =
                    *UniquePtrArrayI32PairZoneAllocator::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*unique_ptr_2::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::__ptr(
                        unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut HashNodeNodeI32Pair>
                    );
                    // fix up __bucket_list_
                    *UniquePtrArrayI32PairZoneAllocator::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*unique_ptr_2::arrow(&raw const h)).base.__next.is_null() {
                        *UniquePtrArrayI32PairZoneAllocator::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::__hash((*unique_ptr_2::arrow(&raw const h)).base.__next),
                                bc,
                            ),
                        ) = __hash_node_base::__ptr(
                            unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut HashNodeNodeI32Pair>
                        );
                    }
                } else {
                    (*unique_ptr_2::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut HashNodeNodeI32Pair>;
                }
                nd = unique_ptr_2::release(&raw mut h) as *mut __hash_node_base<*mut HashNodeNodeI32Pair>;
                // increment size
                let p = HashTableNodeI32Pair::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureIsizePair {
    #[inline]
    pub unsafe fn call_isize(
        this: *const Self,
        __key: *const pair<isize, i8>,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut tuple_1<*const pair<isize, i8>>,
        __args2_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut HashNodeNodeIsizePair>, bool> {
        let hash = (*HashTableNodeIsizePair::hash_function_mut((*this).this_)).call_value(__key);
        let mut bc = HashTableNodeIsizePair::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = ptr::null_mut::<__hash_node_base<*mut HashNodeNodeIsizePair>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayIsizePair::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::__hash(nd) == hash
                            && (*HashTableNodeIsizePair::key_eq_mut((*this).this_)).call_value_3(
                                HashNodeNodeIsizePair::__get_value(__hash_node_base::__upcast(nd)),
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
                rt::scoped!(unique_ptr_2<HashNodeNodeIsizePair, __hash_node_destructor<ZoneAllocator<HashNodeNodeIsizePair>>>, h = HashTableNodeIsizePair::__construct_node_hash_piecewise_construct_t::<tuple_1<*const pair<isize, i8>>, ()>((*this).this_, hash, __args2, __args2_2, __args2_3));
                if (*HashTableNodeIsizePair::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableNodeIsizePair::max_load_factor_mut((*this).this_)
                {
                    HashTableNodeIsizePair::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableNodeIsizePair::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableNodeIsizePair::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableNodeIsizePair::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayIsizePair::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*unique_ptr_2::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::__ptr(
                        unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut HashNodeNodeIsizePair>
                    );
                    // fix up __bucket_list_
                    *UniquePtrArrayIsizePair::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*unique_ptr_2::arrow(&raw const h)).base.__next.is_null() {
                        *UniquePtrArrayIsizePair::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::__hash((*unique_ptr_2::arrow(&raw const h)).base.__next),
                                bc,
                            ),
                        ) = __hash_node_base::__ptr(
                            unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut HashNodeNodeIsizePair>
                        );
                    }
                } else {
                    (*unique_ptr_2::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut HashNodeNodeIsizePair>;
                }
                nd = unique_ptr_2::release(&raw mut h) as *mut __hash_node_base<*mut HashNodeNodeIsizePair>;
                // increment size
                let p = HashTableNodeIsizePair::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureValueNodeTuple {
    #[inline]
    pub unsafe fn call_value_node(
        this: *const Self,
        __key: *const TupleValueNode,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut tuple_1<*const TupleValueNode>,
        __args2_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut HashNodeNodeValueNode>, bool> {
        let hash = (*HashTableNodeValueNode::hash_function_mut((*this).this_)).call_value(__key);
        let mut bc = HashTableNodeValueNode::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = ptr::null_mut::<__hash_node_base<*mut HashNodeNodeValueNode>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayTuple::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::__hash(nd) == hash
                            && (*HashTableNodeValueNode::key_eq_mut((*this).this_))
                                .call_value_2(HashNodeNodeValueNode::__get_value(__hash_node_base::__upcast(nd)), __key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodeNodeValueNode, __hash_node_destructor<ZoneAllocator<HashNodeNodeValueNode>>>, h = HashTableNodeValueNode::__construct_node_hash_piecewise_construct_t::<tuple_1<*const TupleValueNode>, ()>((*this).this_, hash, __args2, __args2_2, __args2_3));
                if (*HashTableNodeValueNode::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableNodeValueNode::max_load_factor_mut((*this).this_)
                {
                    HashTableNodeValueNode::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableNodeValueNode::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableNodeValueNode::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableNodeValueNode::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayTuple::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*unique_ptr_2::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::__ptr(
                        unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut HashNodeNodeValueNode>
                    );
                    // fix up __bucket_list_
                    *UniquePtrArrayTuple::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*unique_ptr_2::arrow(&raw const h)).base.__next.is_null() {
                        *UniquePtrArrayTuple::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::__hash((*unique_ptr_2::arrow(&raw const h)).base.__next),
                                bc,
                            ),
                        ) = __hash_node_base::__ptr(
                            unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut HashNodeNodeValueNode>
                        );
                    }
                } else {
                    (*unique_ptr_2::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut HashNodeNodeValueNode>;
                }
                nd = unique_ptr_2::release(&raw mut h) as *mut __hash_node_base<*mut HashNodeNodeValueNode>;
                // increment size
                let p = HashTableNodeValueNode::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureVoidUsize {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const usize,
        __args2: *const usize,
        __args2_2: *const *mut rt::c_void,
    ) -> pair<__hash_iterator<*mut HashNodeVoidUsize>, bool> {
        let hash = (*HashTableVoidUsize::hash_function_mut((*this).this_)).call_value(*__key);
        let mut bc = HashTableVoidUsize::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = ptr::null_mut::<__hash_node_base<*mut HashNodeVoidUsize>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayUsizeHashValueType_12::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::__hash(nd) == hash
                            && (*HashTableVoidUsize::key_eq_mut((*this).this_))
                                .call_value(*HashNodeVoidUsize::__get_value(__hash_node_base::__upcast(nd)), *__key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodeVoidUsize, __hash_node_destructor<allocator<HashNodeVoidUsize>>>, h = HashTableVoidUsize::__construct_node_hash_usize::<*const usize, *const *mut rt::c_void, usize, *mut rt::c_void>((*this).this_, hash, *__args2, *__args2_2));
                if (*HashTableVoidUsize::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableVoidUsize::max_load_factor_mut((*this).this_)
                {
                    HashTableVoidUsize::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableVoidUsize::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableVoidUsize::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableVoidUsize::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn =
                    *UniquePtrArrayUsizeHashValueType_12::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(unique_ptr_2::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeVoidUsize>)).__next =
                        (*pn).__next;
                    (*pn).__next = __hash_node_base::__ptr(
                        unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut HashNodeVoidUsize>
                    );
                    // fix up __bucket_list_
                    *UniquePtrArrayUsizeHashValueType_12::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(unique_ptr_2::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeVoidUsize>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayUsizeHashValueType_12::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::__hash(
                                    (*(unique_ptr_2::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut HashNodeVoidUsize>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::__ptr(
                            unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut HashNodeVoidUsize>
                        );
                    }
                } else {
                    (*(unique_ptr_2::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeVoidUsize>)).__next =
                        (*pn).__next;
                    (*pn).__next = unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut HashNodeVoidUsize>;
                }
                nd = unique_ptr_2::release(&raw mut h) as *mut __hash_node_base<*mut HashNodeVoidUsize>;
                // increment size
                let p = HashTableVoidUsize::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureCallProbability {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const Builtin,
        __args2: *const Builtin,
        __args2_2: *mut CallProbability,
    ) -> pair<__hash_iterator<*mut HashNodeCallProbability>, bool> {
        let hash = (*HashTableCallProbability::hash_function_mut((*this).this_)).call_value_2(*__key);
        let mut bc = HashTableCallProbability::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = ptr::null_mut::<__hash_node_base<*mut HashNodeCallProbability>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayBuiltin_4::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::__hash(nd) == hash
                            && (*HashTableCallProbability::key_eq_mut((*this).this_)).call_value(
                                *HashNodeCallProbability::__get_value(__hash_node_base::__upcast(nd)),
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
                rt::scoped!(unique_ptr_2<HashNodeCallProbability, __hash_node_destructor<allocator<HashNodeCallProbability>>>, h = HashTableCallProbability::__construct_node_hash_usize::<*const Builtin, *mut CallProbability, Builtin, CallProbability>((*this).this_, hash, *__args2, *__args2_2));
                if (*HashTableCallProbability::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableCallProbability::max_load_factor_mut((*this).this_)
                {
                    HashTableCallProbability::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableCallProbability::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableCallProbability::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableCallProbability::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayBuiltin_4::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(unique_ptr_2::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeCallProbability>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::__ptr(
                        unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut HashNodeCallProbability>
                    );
                    // fix up __bucket_list_
                    *UniquePtrArrayBuiltin_4::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(unique_ptr_2::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeCallProbability>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayBuiltin_4::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::__hash(
                                    (*(unique_ptr_2::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut HashNodeCallProbability>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::__ptr(
                            unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut HashNodeCallProbability>
                        );
                    }
                } else {
                    (*(unique_ptr_2::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeCallProbability>))
                        .__next = (*pn).__next;
                    (*pn).__next =
                        unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut HashNodeCallProbability>;
                }
                nd = unique_ptr_2::release(&raw mut h) as *mut __hash_node_base<*mut HashNodeCallProbability>;
                // increment size
                let p = HashTableCallProbability::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureCodeEntryAndPosition {
    #[inline]
    pub unsafe fn call_code_entry_and_position(
        this: *const Self,
        __key: *const CodeEntryAndPosition,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut tuple_1_2<*mut CodeEntryAndPosition>,
        __args2_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut HashNodeProfileNode>, bool> {
        let hash = (*HashTableProfileNode::hash_function_mut((*this).this_)).call_value(*__key);
        let mut bc = HashTableProfileNode::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = ptr::null_mut::<__hash_node_base<*mut HashNodeProfileNode>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayCodeEntryAndPosition::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::__hash(nd) == hash
                            && (*HashTableProfileNode::key_eq_mut((*this).this_))
                                .call_value(HashNodeProfileNode::__get_value(__hash_node_base::__upcast(nd)), *__key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodeProfileNode, __hash_node_destructor<allocator<HashNodeProfileNode>>>, h = HashTableProfileNode::__construct_node_hash_tuple_tuple::<tuple_1_2<*mut CodeEntryAndPosition>, ()>((*this).this_, hash, *__args2, *__args2_2, *__args2_3));
                if (*HashTableProfileNode::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableProfileNode::max_load_factor_mut((*this).this_)
                {
                    HashTableProfileNode::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableProfileNode::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableProfileNode::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableProfileNode::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn =
                    *UniquePtrArrayCodeEntryAndPosition::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(unique_ptr_2::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeProfileNode>)).__next =
                        (*pn).__next;
                    (*pn).__next = __hash_node_base::__ptr(
                        unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut HashNodeProfileNode>
                    );
                    // fix up __bucket_list_
                    *UniquePtrArrayCodeEntryAndPosition::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(unique_ptr_2::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeProfileNode>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayCodeEntryAndPosition::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::__hash(
                                    (*(unique_ptr_2::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut HashNodeProfileNode>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::__ptr(
                            unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut HashNodeProfileNode>
                        );
                    }
                } else {
                    (*(unique_ptr_2::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeProfileNode>)).__next =
                        (*pn).__next;
                    (*pn).__next = unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut HashNodeProfileNode>;
                }
                nd = unique_ptr_2::release(&raw mut h) as *mut __hash_node_base<*mut HashNodeProfileNode>;
                // increment size
                let p = HashTableProfileNode::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureModuleTypeIndex {
    #[inline]
    pub unsafe fn call_function_sig(
        this: *const Self,
        __key: *const FunctionSig,
        __args2: *const FunctionSig,
        __args2_2: *mut ModuleTypeIndex,
    ) -> pair<__hash_iterator<*mut HashNodeModuleTypeIndex>, bool> {
        let hash = (*HashTableModuleTypeIndex::hash_function_mut((*this).this_)).call_value_function_sig(__key);
        let mut bc = HashTableModuleTypeIndex::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = ptr::null_mut::<__hash_node_base<*mut HashNodeModuleTypeIndex>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayFunctionSig::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::__hash(nd) == hash
                            && (*HashTableModuleTypeIndex::key_eq_mut((*this).this_)).call_value_2(
                                HashNodeModuleTypeIndex::__get_value(__hash_node_base::__upcast(nd)),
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
                rt::scoped!(unique_ptr_2<HashNodeModuleTypeIndex, __hash_node_destructor<ZoneAllocator<HashNodeModuleTypeIndex>>>, h = HashTableModuleTypeIndex::__construct_node_hash_function_sig((*this).this_, hash, __args2, __args2_2));
                if (*HashTableModuleTypeIndex::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableModuleTypeIndex::max_load_factor_mut((*this).this_)
                {
                    HashTableModuleTypeIndex::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableModuleTypeIndex::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableModuleTypeIndex::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableModuleTypeIndex::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayFunctionSig::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*unique_ptr_2::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::__ptr(
                        unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut HashNodeModuleTypeIndex>
                    );
                    // fix up __bucket_list_
                    *UniquePtrArrayFunctionSig::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*unique_ptr_2::arrow(&raw const h)).base.__next.is_null() {
                        *UniquePtrArrayFunctionSig::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::__hash((*unique_ptr_2::arrow(&raw const h)).base.__next),
                                bc,
                            ),
                        ) = __hash_node_base::__ptr(
                            unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut HashNodeModuleTypeIndex>
                        );
                    }
                } else {
                    (*unique_ptr_2::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next =
                        unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut HashNodeModuleTypeIndex>;
                }
                nd = unique_ptr_2::release(&raw mut h) as *mut __hash_node_base<*mut HashNodeModuleTypeIndex>;
                // increment size
                let p = HashTableModuleTypeIndex::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosurePropertyAccessTarget {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const PropertyAccessTarget,
        __args2: *mut pair<PropertyAccessTarget, PropertyAccessInfo>,
    ) -> pair<__hash_iterator<*mut HashNodePropertyAccessInfo>, bool> {
        let hash = (*HashTablePropertyAccessInfo::hash_function_mut((*this).this_)).call_value(__key);
        let mut bc = HashTablePropertyAccessInfo::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = ptr::null_mut::<__hash_node_base<*mut HashNodePropertyAccessInfo>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayPropertyAccessTarget::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::__hash(nd) == hash
                            && (*HashTablePropertyAccessInfo::key_eq_mut((*this).this_)).call_value(
                                HashNodePropertyAccessInfo::__get_value(__hash_node_base::__upcast(nd)),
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
                rt::scoped!(unique_ptr_2<HashNodePropertyAccessInfo, __hash_node_destructor<ZoneAllocator<HashNodePropertyAccessInfo>>>, h = HashTablePropertyAccessInfo::__construct_node_hash_pair((*this).this_, hash, __args2));
                if (*HashTablePropertyAccessInfo::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTablePropertyAccessInfo::max_load_factor_mut((*this).this_)
                {
                    HashTablePropertyAccessInfo::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTablePropertyAccessInfo::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTablePropertyAccessInfo::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTablePropertyAccessInfo::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn =
                    *UniquePtrArrayPropertyAccessTarget::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*unique_ptr_2::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::__ptr(
                        unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut HashNodePropertyAccessInfo>
                    );
                    // fix up __bucket_list_
                    *UniquePtrArrayPropertyAccessTarget::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*unique_ptr_2::arrow(&raw const h)).base.__next.is_null() {
                        *UniquePtrArrayPropertyAccessTarget::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::__hash((*unique_ptr_2::arrow(&raw const h)).base.__next),
                                bc,
                            ),
                        ) =
                            __hash_node_base::__ptr(unique_ptr_2::get(&raw const h)
                                as *mut __hash_node_base<*mut HashNodePropertyAccessInfo>);
                    }
                } else {
                    (*unique_ptr_2::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next =
                        unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut HashNodePropertyAccessInfo>;
                }
                nd = unique_ptr_2::release(&raw mut h) as *mut __hash_node_base<*mut HashNodePropertyAccessInfo>;
                // increment size
                let p = HashTablePropertyAccessInfo::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureStackEntryWrapperCacheKey {
    #[inline]
    pub unsafe fn call_stack_entry_wrapper_cache_key(
        this: *const Self,
        __key: *const StackEntryWrapperCacheKey,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut tuple_1<*const StackEntryWrapperCacheKey>,
        __args2_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>, bool> {
        let hash = (*HashTableWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::hash_function_mut((*this).this_))
            .call_value(__key);
        let mut bc = HashTableWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd =
            ptr::null_mut::<__hash_node_base<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayStackEntryWrapperCacheKey::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::__hash(nd) == hash
                            && (*HashTableWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::key_eq_mut((*this).this_))
                                .call_value_3(
                                    HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::__get_value(
                                        __hash_node_base::__upcast(nd),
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
                rt::scoped!(unique_ptr_2<HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey, __hash_node_destructor<allocator<HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>>>, h = HashTableWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::__construct_node_hash_2::<tuple_1<*const StackEntryWrapperCacheKey>, tuple_0, *const StackEntryWrapperCacheKey>((*this).this_, hash, __args2, __args2_2, __args2_3));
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
                    pn = __hash_node_base::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(unique_ptr_2::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::__ptr(unique_ptr_2::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>);
                    // fix up __bucket_list_
                    *UniquePtrArrayStackEntryWrapperCacheKey::index(&raw const (*(*this).this_).__bucket_list, chash) =
                        pn;
                    if !(*(unique_ptr_2::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayStackEntryWrapperCacheKey::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::__hash(
                                    (*(unique_ptr_2::arrow(&raw const h)
                                        as *mut __hash_node_base<
                                            *mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey,
                                        >))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::__ptr(unique_ptr_2::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>);
                    }
                } else {
                    (*(unique_ptr_2::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>))
                        .__next = (*pn).__next;
                    (*pn).__next = unique_ptr_2::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>;
                }
                nd = unique_ptr_2::release(&raw mut h)
                    as *mut __hash_node_base<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>;
                // increment size
                let p = HashTableWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureCodeEntry {
    #[inline]
    pub unsafe fn call_code_entry(
        this: *const Self,
        __key: *const *mut CodeEntry,
        __args2: *const *mut CodeEntry,
    ) -> PairCodeEntryHashIterator {
        let hash = (*__hash_table::hash_function_mut((*this).this_)).call(*__key);
        let mut bc = __hash_table::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = ptr::null_mut::<__hash_node_base<*mut __hash_node<*mut CodeEntry, *mut CodeEntry>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayCodeEntry::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::__hash(nd) == hash
                            && (*__hash_table::key_eq_mut((*this).this_))
                                .call(*__hash_node::__get_value(__hash_node_base::__upcast(nd)), *__key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(UniquePtrCodeEntry, h = __hash_table::__construct_node_hash((*this).this_, hash, *__args2));
                if (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table::max_load_factor_mut((*this).this_)
                {
                    __hash_table::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = __hash_table::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayCodeEntry::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrCodeEntry::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<*mut CodeEntry, *mut CodeEntry>>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::__ptr(UniquePtrCodeEntry::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<*mut CodeEntry, *mut CodeEntry>>);
                    // fix up __bucket_list_
                    *UniquePtrArrayCodeEntry::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(UniquePtrCodeEntry::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<*mut CodeEntry, *mut CodeEntry>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayCodeEntry::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::__hash(
                                    (*(UniquePtrCodeEntry::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut __hash_node<*mut CodeEntry, *mut CodeEntry>>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::__ptr(UniquePtrCodeEntry::get(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node<*mut CodeEntry, *mut CodeEntry>>);
                    }
                } else {
                    (*(UniquePtrCodeEntry::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<*mut CodeEntry, *mut CodeEntry>>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrCodeEntry::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<*mut CodeEntry, *mut CodeEntry>>;
                }
                nd = UniquePtrCodeEntry::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<*mut CodeEntry, *mut CodeEntry>>;
                // increment size
                let p = __hash_table::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairCodeEntryHashIterator::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureHeapObjectTaggedHeapObject {
    #[inline]
    pub unsafe fn call_heap_object(
        this: *const Self,
        __key: *const TaggedHeapObject,
        __args2: *const TaggedHeapObject,
    ) -> PairHeapObjectHashIterator {
        let hash =
            (*__hash_table::hash_function_mut((*this).this_)).call(TaggedObject::from_tagged_impl((*__key).base));
        let mut bc = __hash_table::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = ptr::null_mut::<__hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayHeapObject::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::__hash(nd) == hash
                            && (*__hash_table::key_eq_mut((*this).this_))
                                .call_heap_object(*__hash_node::__get_value(__hash_node_base::__upcast(nd)), *__key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrHeapObjectTagged,
                    h = __hash_table::__construct_node_hash((*this).this_, hash, *__args2)
                );
                if (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table::max_load_factor_mut((*this).this_)
                {
                    __hash_table::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = __hash_table::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayHeapObject::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrHeapObjectTagged::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::__ptr(UniquePtrHeapObjectTagged::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>);
                    // fix up __bucket_list_
                    *UniquePtrArrayHeapObject::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(UniquePtrHeapObjectTagged::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayHeapObject::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::__hash(
                                    (*(UniquePtrHeapObjectTagged::arrow(&raw const h)
                                        as *mut __hash_node_base<
                                            *mut __hash_node<TaggedHeapObject, TaggedHeapObject>,
                                        >))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::__ptr(UniquePtrHeapObjectTagged::get(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>);
                    }
                } else {
                    (*(UniquePtrHeapObjectTagged::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrHeapObjectTagged::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>;
                }
                nd = UniquePtrHeapObjectTagged::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>;
                // increment size
                let p = __hash_table::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairHeapObjectHashIterator::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureHeapObjectTaggedKeyEqualSafe {
    #[inline]
    pub unsafe fn call_heap_object(
        this: *const Self,
        __key: *const TaggedHeapObject,
        __args2: *const TaggedHeapObject,
    ) -> PairHeapObjectHashIterator {
        let hash =
            (*__hash_table::hash_function_mut((*this).this_)).call(TaggedObject::from_tagged_impl((*__key).base));
        let mut bc = __hash_table::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = ptr::null_mut::<__hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayHeapObject::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::__hash(nd) == hash
                            && (*__hash_table::key_eq_mut((*this).this_)).call(
                                TaggedObject::from_tagged_impl(
                                    (*__hash_node::__get_value(__hash_node_base::__upcast(nd))).base,
                                ),
                                TaggedObject::from_tagged_impl((*__key).base),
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
                    UniquePtrHeapObjectTagged,
                    h = __hash_table::__construct_node_hash((*this).this_, hash, *__args2)
                );
                if (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table::max_load_factor_mut((*this).this_)
                {
                    __hash_table::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = __hash_table::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayHeapObject::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrHeapObjectTagged::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::__ptr(UniquePtrHeapObjectTagged::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>);
                    // fix up __bucket_list_
                    *UniquePtrArrayHeapObject::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(UniquePtrHeapObjectTagged::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayHeapObject::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::__hash(
                                    (*(UniquePtrHeapObjectTagged::arrow(&raw const h)
                                        as *mut __hash_node_base<
                                            *mut __hash_node<TaggedHeapObject, TaggedHeapObject>,
                                        >))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::__ptr(UniquePtrHeapObjectTagged::get(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>);
                    }
                } else {
                    (*(UniquePtrHeapObjectTagged::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrHeapObjectTagged::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>;
                }
                nd = UniquePtrHeapObjectTagged::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>;
                // increment size
                let p = __hash_table::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairHeapObjectHashIterator::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureHeapObjectTaggedRef {
    #[inline]
    pub unsafe fn call_heap_object(
        this: *const Self,
        __key: *const TaggedHeapObject,
        __args2: *mut TaggedHeapObject,
    ) -> PairHeapObjectHashIterator {
        let hash =
            (*__hash_table::hash_function_mut((*this).this_)).call(TaggedObject::from_tagged_impl((*__key).base));
        let mut bc = __hash_table::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = ptr::null_mut::<__hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayHeapObject::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::__hash(nd) == hash
                            && (*__hash_table::key_eq_mut((*this).this_)).call(
                                TaggedObject::from_tagged_impl(
                                    (*__hash_node::__get_value(__hash_node_base::__upcast(nd))).base,
                                ),
                                TaggedObject::from_tagged_impl((*__key).base),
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
                    UniquePtrHeapObjectTagged,
                    h = __hash_table::__construct_node_hash((*this).this_, hash, *__args2)
                );
                if (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table::max_load_factor_mut((*this).this_)
                {
                    __hash_table::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = __hash_table::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayHeapObject::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrHeapObjectTagged::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::__ptr(UniquePtrHeapObjectTagged::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>);
                    // fix up __bucket_list_
                    *UniquePtrArrayHeapObject::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(UniquePtrHeapObjectTagged::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayHeapObject::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::__hash(
                                    (*(UniquePtrHeapObjectTagged::arrow(&raw const h)
                                        as *mut __hash_node_base<
                                            *mut __hash_node<TaggedHeapObject, TaggedHeapObject>,
                                        >))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::__ptr(UniquePtrHeapObjectTagged::get(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>);
                    }
                } else {
                    (*(UniquePtrHeapObjectTagged::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrHeapObjectTagged::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>;
                }
                nd = UniquePtrHeapObjectTagged::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>;
                // increment size
                let p = __hash_table::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairHeapObjectHashIterator::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureSourceTextModule {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const Tagged<SourceTextModule>,
        __args2: *const Tagged<SourceTextModule>,
    ) -> pair<HashIteratorSourceTextModule, bool> {
        let hash = (*HashTableSourceTextModule::hash_function_mut((*this).this_)).call(Tagged::from_tagged(*__key));
        let mut bc = HashTableSourceTextModule::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = ptr::null_mut::<HashNodeBaseSourceTextModule>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseSourceTextModule::__hash(nd) == hash
                            || __constrain_hash_2(HashNodeBaseSourceTextModule::__hash(nd), bc) == chash)
                    {
                        if HashNodeBaseSourceTextModule::__hash(nd) == hash
                            && (*HashTableSourceTextModule::key_eq_mut((*this).this_)).call_tagged(
                                *__hash_node::__get_value(HashNodeBaseSourceTextModule::__upcast(nd)),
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
                    UniquePtrSourceTextModuleTagged,
                    h = HashTableSourceTextModule::__construct_node_hash_2((*this).this_, hash, __args2)
                );
                if (*HashTableSourceTextModule::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableSourceTextModule::max_load_factor_mut((*this).this_)
                {
                    HashTableSourceTextModule::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableSourceTextModule::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableSourceTextModule::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableSourceTextModule::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = HashNodeBaseSourceTextModule::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*UniquePtrSourceTextModuleTagged::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = HashNodeBaseSourceTextModule::__ptr(UniquePtrSourceTextModuleTagged::get(
                        &raw const h,
                    )
                        as *mut HashNodeBaseSourceTextModule);
                    // fix up __bucket_list_
                    *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*UniquePtrSourceTextModuleTagged::arrow(&raw const h)).base.__next.is_null() {
                        *UniquePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                HashNodeBaseSourceTextModule::__hash(
                                    (*UniquePtrSourceTextModuleTagged::arrow(&raw const h)).base.__next,
                                ),
                                bc,
                            ),
                        ) = HashNodeBaseSourceTextModule::__ptr(
                            UniquePtrSourceTextModuleTagged::get(&raw const h) as *mut HashNodeBaseSourceTextModule
                        );
                    }
                } else {
                    (*UniquePtrSourceTextModuleTagged::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next =
                        UniquePtrSourceTextModuleTagged::get(&raw const h) as *mut HashNodeBaseSourceTextModule;
                }
                nd = UniquePtrSourceTextModuleTagged::release(&raw mut h) as *mut HashNodeBaseSourceTextModule;
                // increment size
                let p = HashTableSourceTextModule::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorSourceTextModule::with_node(nd), inserted)
    }
}

impl HashTableCpuProfiler {
    #[inline]
    pub unsafe fn __rehash_multi(this: *mut Self, __n: usize) { Self::__rehash::<false>(this, __n); }

    /// Prepare the container for an insertion of the value __cp_val with the hash
    /// __cp_hash. This does a lookup into the container to see if __cp_value is
    /// already present, and performs a rehash if necessary. Returns a pointer to the
    /// last occurrence of __cp_val in the map.
    ///
    /// Note that this function does forward exceptions if key_eq() throws, and never
    /// mutates __value or actually inserts into the map.
    pub unsafe fn __node_insert_multi_prepare(
        this: *mut Self,
        __cp_hash: usize,
        __cp_val: *mut pair<*mut Isolate, *mut CpuProfiler>,
    ) -> *mut __hash_node_base<*mut HashNodeCpuProfiler> {
        let mut bc = Self::bucket_count(this);
        if (*Self::size_mut(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor_mut(this) || bc == 0 {
            Self::__rehash_multi(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size_mut(this)).wrapping_add(1) as f32 / *Self::max_load_factor_mut(this),
                ))),
            );
            bc = Self::bucket_count(this);
        }
        let chash = __constrain_hash_2(__cp_hash, bc);
        let mut pn = *UniquePtrArrayIsolateHashValueType_2::index(&raw const (*this).__bucket_list, chash);
        if !pn.is_null() {
            let mut found = false;
            while !(*pn).__next.is_null() && __constrain_hash_2(__hash_node_base::__hash((*pn).__next), bc) == chash {
                //      __found    key_eq()     action
                //      false       false       loop
                //      true        true        loop
                //      false       true        set __found to true
                //      true        false       break
                if found
                    != (__hash_node_base::__hash((*pn).__next) == __cp_hash
                        && (*Self::key_eq_mut(this)).call(
                            *HashNodeCpuProfiler::__get_value(__hash_node_base::__upcast((*pn).__next)),
                            *__cp_val,
                        ))
                {
                    if !found {
                        found = true;
                    } else {
                        break;
                    }
                }
                pn = (*pn).__next;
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
        this: *mut Self,
        __cp: *mut HashNodeCpuProfiler,
        mut __pn: *mut __hash_node_base<*mut HashNodeCpuProfiler>,
    ) {
        let bc = Self::bucket_count(this);
        let chash = __constrain_hash_2((*__cp).__hash, bc);
        if __pn.is_null() {
            __pn = __hash_node_base::__ptr(&raw mut (*this).__first_node);
            (*(__cp as *mut __hash_node_base<*mut HashNodeCpuProfiler>)).__next = (*__pn).__next;
            (*__pn).__next = __hash_node_base::__ptr(__cp as *mut __hash_node_base<*mut HashNodeCpuProfiler>);
            // fix up __bucket_list_
            *UniquePtrArrayIsolateHashValueType_2::index(&raw const (*this).__bucket_list, chash) = __pn;
            if !(*(__cp as *mut __hash_node_base<*mut HashNodeCpuProfiler>)).__next.is_null() {
                *UniquePtrArrayIsolateHashValueType_2::index(
                    &raw const (*this).__bucket_list,
                    __constrain_hash_2(
                        __hash_node_base::__hash((*(__cp as *mut __hash_node_base<*mut HashNodeCpuProfiler>)).__next),
                        bc,
                    ),
                ) = __hash_node_base::__ptr(__cp as *mut __hash_node_base<*mut HashNodeCpuProfiler>);
            }
        } else {
            (*(__cp as *mut __hash_node_base<*mut HashNodeCpuProfiler>)).__next = (*__pn).__next;
            (*__pn).__next = __hash_node_base::__ptr(__cp as *mut __hash_node_base<*mut HashNodeCpuProfiler>);
            if !(*(__cp as *mut __hash_node_base<*mut HashNodeCpuProfiler>)).__next.is_null() {
                let nhash = __constrain_hash_2(
                    __hash_node_base::__hash((*(__cp as *mut __hash_node_base<*mut HashNodeCpuProfiler>)).__next),
                    bc,
                );
                if nhash != chash {
                    *UniquePtrArrayIsolateHashValueType_2::index(&raw const (*this).__bucket_list, nhash) =
                        __hash_node_base::__ptr(__cp as *mut __hash_node_base<*mut HashNodeCpuProfiler>);
                }
            }
        }
        let p = Self::size_mut(this);
        *p = (*p).wrapping_add(1);
    }

    pub unsafe fn __node_insert_multi(
        this: *mut Self,
        __cp: *mut HashNodeCpuProfiler,
    ) -> __hash_iterator<*mut HashNodeCpuProfiler> {
        (*__cp).__hash = (*Self::hash_function_mut(this)).call_ptr(*HashNodeCpuProfiler::__get_value(__cp));
        let pn = Self::__node_insert_multi_prepare(
            this,
            __hash_node_base::__hash(__cp as *const __hash_node_base<*mut HashNodeCpuProfiler>),
            HashNodeCpuProfiler::__get_value(__cp),
        );
        Self::__node_insert_multi_perform(this, __cp, pn);
        __hash_iterator::with_node(__hash_node_base::__ptr(__cp as *mut __hash_node_base<*mut HashNodeCpuProfiler>))
    }

    pub unsafe fn __emplace_multi(
        this: *mut Self,
        __args: *mut Isolate,
        __args_2: *mut CpuProfiler,
    ) -> __hash_iterator<*mut HashNodeCpuProfiler> {
        rt::scoped!(unique_ptr_2<HashNodeCpuProfiler, __hash_node_destructor<allocator<HashNodeCpuProfiler>>>, h = Self::__construct_node_2::<*mut *mut Isolate, *mut *mut CpuProfiler, *mut Isolate, *mut CpuProfiler>(this, __args, __args_2));
        let r = Self::__node_insert_multi(this, unique_ptr_2::get(&raw const h));
        unique_ptr_2::release(&raw mut h);
        r
    }

    pub unsafe fn __do_rehash_no_unique_keys(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc = __bucket_list_deallocator::__alloc_mut(UniquePtrArrayIsolateHashValueType_2::get_deleter_mut(
            &raw mut (*this).__bucket_list,
        ));
        UniquePtrArrayIsolateHashValueType_2::reset_with_ptr(
            &raw mut (*this).__bucket_list,
            if __bucket_count > 0 {
                allocator_traits::allocate::<*mut __hash_node_base<*mut HashNodeCpuProfiler>>(ptr_alloc, __bucket_count)
            } else {
                ptr::null_mut()
            },
        );
        *__bucket_list_deallocator::size_mut(UniquePtrArrayIsolateHashValueType_2::get_deleter_mut(
            &raw mut (*this).__bucket_list,
        )) = __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *UniquePtrArrayIsolateHashValueType_2::index(&raw const (*this).__bucket_list, __i) = ptr::null_mut();
        }
        let mut pp = __hash_node_base::__ptr(&raw mut (*this).__first_node);
        let mut cp = (*pp).__next;
        if cp.is_null() {
            return;
        }
        let mut chash = __constrain_hash_2(__hash_node_base::__hash(cp), __bucket_count);
        *UniquePtrArrayIsolateHashValueType_2::index(&raw const (*this).__bucket_list, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next;
        while !cp.is_null() {
            chash = __constrain_hash_2(__hash_node_base::__hash(cp), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*UniquePtrArrayIsolateHashValueType_2::index(&raw const (*this).__bucket_list, chash)).is_null()
            {
                *UniquePtrArrayIsolateHashValueType_2::index(&raw const (*this).__bucket_list, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let mut np = cp;
                while !(*np).__next.is_null()
                    && (*Self::key_eq_mut(this)).call(
                        *HashNodeCpuProfiler::__get_value(__hash_node_base::__upcast(cp)),
                        *HashNodeCpuProfiler::__get_value(__hash_node_base::__upcast((*np).__next)),
                    )
                {
                    np = (*np).__next;
                }
                (*pp).__next = (*np).__next;
                (*np).__next =
                    (**UniquePtrArrayIsolateHashValueType_2::index(&raw const (*this).__bucket_list, chash)).__next;
                (**UniquePtrArrayIsolateHashValueType_2::index(&raw const (*this).__bucket_list, chash)).__next = cp;
            }
            cp = (*pp).__next;
        }
    }

    pub unsafe fn __equal_range_multi(
        this: *mut Self,
        __k: *const *mut Isolate,
    ) -> pair<__hash_iterator<*mut HashNodeCpuProfiler>, __hash_iterator<*mut HashNodeCpuProfiler>> {
        let i = Self::find_mut(this, __k);
        let mut j = i;
        if ne(i, Self::end_mut(this)) {
            let e = Self::end_mut(this);
            loop {
                __hash_iterator::inc(&raw mut j);
                if !(ne(j, e) && (*Self::key_eq_mut(this)).call_value(*j.deref(), *__k)) {
                    break;
                }
            }
        }
        pair::with_u1(i, j)
    }
}

impl HashTableI32Map {
    #[inline]
    pub unsafe fn __deallocate_node_i32(this: *mut Self, __nd: *mut HashNodeI32Map) {
        let alloc_ = Self::__node_alloc_mut(this);
        allocator_traits::<allocator<HashNodeI32Map>>::destroy_i32_hash_value_type(
            *alloc_,
            HashNodeI32Map::__get_value(__nd),
        );
        __destroy_at::<_, (), (), 0>(__nd);
        allocator_traits::deallocate(alloc_, __nd, 1);
    }

    #[inline]
    pub unsafe fn __deallocate_node_list_i32(this: *mut Self, mut __np: *mut __hash_node_base<*mut HashNodeI32Map>) {
        while !__np.is_null() {
            let next = (*__np).__next;
            Self::__deallocate_node_i32(this, __hash_node_base::__upcast(__np));
            __np = next;
        }
    }

    pub unsafe fn destroy_i32_map(this: *mut Self) {
        Self::__deallocate_node_list_i32(this, (*this).__first_node.__next);
        UniquePtrArrayI32HashValueTypeAllocator_2::destroy_2(&raw mut (*this).__bucket_list);
    }
}

impl HashTableCallProbabilities {
    #[inline]
    pub unsafe fn __deallocate_node_builtin(this: *mut Self, __nd: *mut HashNodeCallProbabilities) {
        let alloc_ = Self::__node_alloc_mut(this);
        allocator_traits::<allocator<HashNodeCallProbabilities>>::destroy_builtin(
            *alloc_,
            HashNodeCallProbabilities::__get_value(__nd),
        );
        __destroy_at::<_, (), (), 0>(__nd);
        allocator_traits::deallocate(alloc_, __nd, 1);
    }

    #[inline]
    pub unsafe fn __deallocate_node_list_builtin(
        this: *mut Self,
        mut __np: *mut __hash_node_base<*mut HashNodeCallProbabilities>,
    ) {
        while !__np.is_null() {
            let next = (*__np).__next;
            Self::__deallocate_node_builtin(this, __hash_node_base::__upcast(__np));
            __np = next;
        }
    }

    pub unsafe fn destroy_call_probabilities(this: *mut Self) {
        Self::__deallocate_node_list_builtin(this, (*this).__first_node.__next);
        UniquePtrArrayBuiltin_2::destroy_2(&raw mut (*this).__bucket_list);
    }
}

impl HashTableI32FlatHashSet {
    #[inline]
    pub unsafe fn __deallocate_node_ephemeron_hash_table(this: *mut Self, __nd: *mut HashNodeI32FlatHashSet) {
        let alloc_ = Self::__node_alloc_mut(this);
        allocator_traits::<allocator<HashNodeI32FlatHashSet>>::destroy_ephemeron_hash_table(
            *alloc_,
            HashNodeI32FlatHashSet::__get_value(__nd),
        );
        __destroy_at::<_, (), (), 0>(__nd);
        allocator_traits::deallocate(alloc_, __nd, 1);
    }

    #[inline]
    pub unsafe fn __deallocate_node_list_ephemeron_hash_table(
        this: *mut Self,
        mut __np: *mut __hash_node_base<*mut HashNodeI32FlatHashSet>,
    ) {
        while !__np.is_null() {
            let next = (*__np).__next;
            Self::__deallocate_node_ephemeron_hash_table(this, __hash_node_base::__upcast(__np));
            __np = next;
        }
    }

    pub unsafe fn destroy_i32_flat_hash_set(this: *mut Self) {
        Self::__deallocate_node_list_ephemeron_hash_table(this, (*this).__first_node.__next);
        UniquePtrArrayEphemeronHashTable::destroy_2(&raw mut (*this).__bucket_list);
    }

    pub unsafe fn clear_ephemeron_hash_table(this: *mut Self) {
        if *Self::size_mut(this) > 0 {
            Self::__deallocate_node_list_ephemeron_hash_table(this, (*this).__first_node.__next);
            (*this).__first_node.__next = ptr::null_mut();
            let bc = Self::bucket_count(this);
            for __i in 0..bc {
                *UniquePtrArrayEphemeronHashTable::index(&raw const (*this).__bucket_list, __i) = ptr::null_mut();
            }
            *Self::size_mut(this) = 0;
        }
    }
}

impl
    __hash_table<
        HashValueTypeWeakScriptHandle,
        UnorderedMapHasherWeakScriptHandle,
        UnorderedMapEqualWeakScriptHandle,
        PairNativeModuleConstWeakScriptHandle,
    >
{
    #[inline]
    pub unsafe fn __deallocate_node_native_module(
        this: *mut Self,
        __nd: *mut __hash_node<HashValueTypeWeakScriptHandle, PairNativeModuleConstWeakScriptHandle>,
    ) {
        let alloc_ = Self::__node_alloc_mut(this);
        allocator_traits::destroy_pair_4(*alloc_, __hash_node::__get_value(__nd));
        __destroy_at::<_, (), (), 0>(__nd);
        allocator_traits::deallocate(alloc_, __nd, 1);
    }

    #[inline]
    pub unsafe fn __deallocate_node_list_native_module(
        this: *mut Self,
        mut __np: *mut __hash_node_base<
            *mut __hash_node<HashValueTypeWeakScriptHandle, PairNativeModuleConstWeakScriptHandle>,
        >,
    ) {
        while !__np.is_null() {
            let next = (*__np).__next;
            Self::__deallocate_node_native_module(this, __hash_node_base::__upcast(__np));
            __np = next;
        }
    }

    pub unsafe fn destroy_weak_script_handle(this: *mut Self) {
        Self::__deallocate_node_list_native_module(this, (*this).__first_node.__next);
        UniquePtrArrayNativeModuleHashValueType_2::destroy_2(&raw mut (*this).__bucket_list);
    }
}

impl HashTableTraceStateObserver {
    #[inline]
    pub unsafe fn __assign_value_trace_state_observer(
        this: *mut Self,
        __lhs: *mut *mut TraceStateObserver,
        __rhs: *mut TraceStateObserver,
    ) {
        *__lhs = __rhs;
    }

    pub unsafe fn assign(this: *mut Self, __other: *const Self) -> *mut Self {
        if this as *const Self == __other {
            return this;
        }
        HashPtr::<*mut TraceStateObserver>::assign(Self::hash_function_mut(this), *Self::hash_function(__other));
        equal_to::assign(Self::key_eq_mut(this), *Self::key_eq(__other));
        *Self::max_load_factor_mut(this) = Self::max_load_factor(__other);
        if Self::size(__other) == 0 {
            Self::clear(this);
            return this;
        }
        let bucket_count = Self::bucket_count(__other);
        if bucket_count != Self::bucket_count(this) {
            let bucket_list_del = UniquePtrArrayTraceStateObserver::get_deleter_mut(&raw mut (*this).__bucket_list);
            UniquePtrArrayTraceStateObserver::reset_with_ptr(
                &raw mut (*this).__bucket_list,
                AllocatorTraitsTraceStateObserver::allocate::<
                    *mut __hash_node_base<*mut __hash_node<*mut TraceStateObserver, *mut TraceStateObserver>>,
                >(BucketListDeallocatorTraceStateObserver::__alloc_mut(bucket_list_del), bucket_count),
            );
            *BucketListDeallocatorTraceStateObserver::size_mut(bucket_list_del) = bucket_count;
        }
        fill_n_hash_node(
            UniquePtrArrayTraceStateObserver::get_2(&raw const (*this).__bucket_list),
            bucket_count,
            &ptr::null_mut::<rt::c_void>(),
        );
        if (*this).__first_node.__next.is_null() {
            Self::__copy_construct(this, (*__other).__first_node.__next);
            (*this).__size = Self::size(__other);
            return this;
        }
        let mut other_iter = (*__other).__first_node.__next;
        let mut own_iter = __hash_node_base::__ptr(&raw mut (*this).__first_node);
        let next = __hash_node_base::__upcast((*own_iter).__next);
        Self::__assign_value_trace_state_observer(
            this,
            __hash_node::__get_value(next),
            *__hash_node::__get_value(__hash_node_base::__upcast(other_iter)),
        );
        (*next).__hash = __hash_node_base::__hash(other_iter);
        let mut current_chash = __constrain_hash_2(__hash_node_base::__hash((*own_iter).__next), bucket_count);
        *UniquePtrArrayTraceStateObserver::index(&raw const (*this).__bucket_list, current_chash) = own_iter;
        other_iter = (*other_iter).__next;
        own_iter = (*own_iter).__next;
        // Go through the nodes of the incoming hash table and copy then into the destination hash table, reusing as many
        // existing nodes as posssible in the destination.
        while !other_iter.is_null() && !(*own_iter).__next.is_null() {
            let next_2 = __hash_node_base::__upcast((*own_iter).__next);
            Self::__assign_value_trace_state_observer(
                this,
                __hash_node::__get_value(next_2),
                *__hash_node::__get_value(__hash_node_base::__upcast(other_iter)),
            );
            (*next_2).__hash = __hash_node_base::__hash(other_iter);
            let new_chash = __constrain_hash_2((*next_2).__hash, bucket_count);
            if new_chash != current_chash {
                *UniquePtrArrayTraceStateObserver::index(&raw const (*this).__bucket_list, new_chash) = own_iter;
                current_chash = new_chash;
            }
            other_iter = (*other_iter).__next;
            own_iter = (*own_iter).__next;
        }
        // At this point we either have consumed the whole incoming hash table, or we don't have any more nodes to reuse in
        // the destination. Either continue with constructing new nodes, or deallocate the left over nodes.
        if !(*own_iter).__next.is_null() {
            Self::__deallocate_node_list(this, (*own_iter).__next);
            (*own_iter).__next = ptr::null_mut();
        } else {
            Self::__copy_construct_with_own_iter(this, other_iter, own_iter, current_chash);
        }
        (*this).__size = Self::size(__other);
        this
    }
}

impl HashTableScript {
    pub unsafe fn clear_string16(this: *mut Self) {
        if *Self::size_mut(this) > 0 {
            Self::__deallocate_node_list_hash_value_type_3(this, (*this).__first_node.__next);
            (*this).__first_node.__next = ptr::null_mut();
            let bc = Self::bucket_count(this);
            for __i in 0..bc {
                *UniquePtrArrayString16HashValueType_2::index(&raw const (*this).__bucket_list, __i) = ptr::null_mut();
            }
            *Self::size_mut(this) = 0;
        }
    }
}

impl HashTableOpIndexSnapshotTableKey {
    pub unsafe fn find_mut_wasm_memory_address(
        this: *mut Self,
        __k: *const WasmMemoryAddress,
    ) -> __hash_iterator<*mut HashNodeOpIndexSnapshotTableKey> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash = (*Self::hash_function_mut(this)).call_value(__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayWasmMemoryAddress::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::__hash(nd) == hash
                        || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::__hash(nd) == hash
                        && (*Self::key_eq_mut(this)).call_value_3(
                            HashNodeOpIndexSnapshotTableKey::__get_value(__hash_node_base::__upcast(nd)),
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
}

impl HashTableWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey {
    pub unsafe fn find_mut_stack_entry_wrapper_cache_key(
        this: *mut Self,
        __k: *const StackEntryWrapperCacheKey,
    ) -> __hash_iterator<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash = (*Self::hash_function_mut(this)).call_value(__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayStackEntryWrapperCacheKey::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::__hash(nd) == hash
                        || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::__hash(nd) == hash
                        && (*Self::key_eq_mut(this)).call_value_3(
                            HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::__get_value(
                                __hash_node_base::__upcast(nd),
                            ),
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
}

impl HashTableNodeNodeZoneAllocator {
    pub unsafe fn find_mut_node(
        this: *mut Self,
        __k: *const *mut Node,
    ) -> __hash_iterator<*mut __hash_node<*mut Node, *mut Node>> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash = (*Self::hash_function_mut(this)).call_3::<Node>(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayNodeHashNodeZoneAllocator::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::__hash(nd) == hash
                        || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::__hash(nd) == hash
                        && (*Self::key_eq_mut(this))
                            .call_ptr(*__hash_node::__get_value(__hash_node_base::__upcast(nd)), *__k)
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_mut(this)
    }

    pub unsafe fn erase(
        this: *mut Self,
        __p: __hash_const_iterator<*mut __hash_node<*mut Node, *mut Node>>,
    ) -> __hash_iterator<*mut __hash_node<*mut Node, *mut Node>> {
        let np = __p.__node;
        rt::check!(ne_hash_const_iterator(__p, __hash_const_iterator::from___hash_node(Self::end_mut(this))), __libcpp_verbose_abort(c"%s".as_ptr(), c"__hash_table:1869: libc++ Hardening assertion __p != end() failed: unordered container::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let mut r = __hash_iterator::with_node(np);
        __hash_iterator::inc(&raw mut r);
        &mut rt::scoped(Self::remove(this, __p)).0 as *mut UniquePtrNodeHashNodeZoneAllocator;
        r
    }

    pub unsafe fn __erase_unique(this: *mut Self, __k: *const *mut Node) -> usize {
        let i = Self::find_mut_node(this, __k);
        if eq(i, Self::end_mut(this)) {
            return 0;
        }
        Self::erase(this, __hash_const_iterator::from___hash_node(i));
        1
    }
}

impl HashTableProcessedFeedback {
    pub unsafe fn find_feedback_source(
        this: *const Self,
        __k: *const FeedbackSource,
    ) -> __hash_const_iterator<*mut HashNodeProcessedFeedback> {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call_value(__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayFeedbackSource::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == __hash_node_base::__hash(nd)
                        || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::__hash(nd) == hash
                        && (*Self::key_eq(this))
                            .call_value(HashNodeProcessedFeedback::__get_value(__hash_node_base::__upcast(nd)), *__k)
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

impl HashTableStringStringHandleHash {
    pub unsafe fn find_string(this: *const Self, __k: *const Handle<String>) -> HashConstIteratorString {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call(DirectHandle::from_handle(*__k));
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArray::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == HashNodeBaseString::__hash(nd)
                        || __constrain_hash_2(HashNodeBaseString::__hash(nd), bc) == chash)
                {
                    if HashNodeBaseString::__hash(nd) == hash
                        && (*Self::key_eq(this)).call(
                            DirectHandle::from_handle(*__hash_node::__get_value(HashNodeBaseString::__upcast(nd))),
                            DirectHandle::from_handle(*__k),
                        )
                    {
                        return HashConstIteratorString::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }

    #[inline]
    pub unsafe fn __count_unique(this: *const Self, __k: *const Handle<String>) -> usize {
        ne_hash_const_iterator(Self::find_string(this, __k), Self::end(this)) as usize
    }
}

impl HashTableConstant {
    pub unsafe fn __construct_node_constant(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut Constant,
    ) -> unique_ptr_2<HashNodeConstant, __hash_node_destructor<ZoneAllocator<HashNodeConstant>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h =
            <unique_ptr_2<HashNodeConstant, __hash_node_destructor<ZoneAllocator<HashNodeConstant>>>>::with_ptr_move(
                allocator_traits::allocate::<HashNodeConstant>(na, 1),
                __hash_node_destructor::new(na, false),
            );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_i32_move::<
            *mut i32,
            *mut Constant,
            __hash_value_type<i32, Constant>,
            i32,
            Constant,
            *mut ZoneAllocator<HashNodeConstant>,
            i32,
            Constant,
            ZoneAllocator<HashNodeConstant>,
        >(unique_ptr_2::deref(&raw const h), /* hash = */ 0, na, *__args, *__args_2);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        (*unique_ptr_2::arrow(&raw const h)).__hash =
            (*Self::hash_function_mut(this)).call_i32(HashNodeConstant::__get_value(unique_ptr_2::arrow(&raw const h)));
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_hash_i32(
        this: *mut Self,
        __hash: usize,
        __args: *mut i32,
        __args_2: *mut Constant,
    ) -> unique_ptr_2<HashNodeConstant, __hash_node_destructor<ZoneAllocator<HashNodeConstant>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h =
            <unique_ptr_2<HashNodeConstant, __hash_node_destructor<ZoneAllocator<HashNodeConstant>>>>::with_ptr_move(
                allocator_traits::allocate::<HashNodeConstant>(na, 1),
                __hash_node_destructor::new(na, false),
            );
        let _h = rt::guard(&raw mut h);
        __construct_at_usize_usize::<
            *mut i32,
            *mut Constant,
            i32,
            Constant,
            *mut ZoneAllocator<HashNodeConstant>,
            i32,
            Constant,
            ZoneAllocator<HashNodeConstant>,
        >(unique_ptr_2::deref(&raw const h), /* hash = */ __hash, na, *__args, *__args_2);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __hash_table<HashValueTypeU32, UnorderedMapHasherU32Vector, UnorderedMapEqualU32Vector, PairU32ConstU32> {
    pub unsafe fn __construct_node_u32(
        this: *mut Self,
        __args: *const i32,
        __args_2: *mut vector<u32, allocator<u32>>,
    ) -> UniquePtrU32HashValueTypeU32 {
        let na = Self::__node_alloc_mut(this);
        let mut h = UniquePtrU32HashValueTypeU32::with_ptr_move(
            allocator_traits::allocate::<__hash_node<HashValueTypeU32, PairU32ConstU32>>(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_i32_move::<
            *const i32,
            vector<u32, allocator<u32>>,
            HashValueTypeU32,
            u32,
            vector<u32, allocator<u32>>,
            allocator<__hash_node<HashValueTypeU32, PairU32ConstU32>>,
            i32,
            *mut vector<u32, allocator<u32>>,
            allocator<__hash_node<HashValueTypeU32, PairU32ConstU32>>,
        >(UniquePtrU32HashValueTypeU32::deref(&raw const h), /* hash = */ 0, *na, *__args, __args_2);
        (*UniquePtrU32HashValueTypeU32::get_deleter(&raw mut h)).__value_constructed = true;
        (*UniquePtrU32HashValueTypeU32::arrow(&raw const h)).__hash = (*Self::hash_function_mut(this))
            .call(__hash_node::__get_value(UniquePtrU32HashValueTypeU32::arrow(&raw const h)));
        core::mem::forget(_h);
        h
    }
}

impl HashTableObjectString {
    pub unsafe fn __construct_node_hash_string(
        this: *mut Self,
        __hash: usize,
        __args: *mut pair<Handle<String>, Handle<Cell>>,
    ) -> unique_ptr_2<HashNodeObjectString, __hash_node_destructor<ZoneAllocator<HashNodeObjectString>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<HashNodeObjectString, __hash_node_destructor<ZoneAllocator<HashNodeObjectString>>>>::with_ptr_move(allocator_traits::allocate::<HashNodeObjectString>(na, 1), __hash_node_destructor::new(na, false));
        let _h = rt::guard(&raw mut h);
        __construct_at_string_hash_value_type_usize(
            unique_ptr_2::deref(&raw const h),
            /* hash = */ __hash,
            na,
            *__args,
        );
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl HashTableCharacterRange {
    #[inline]
    pub unsafe fn __count_unique(this: *const Self, __k: *const u32) -> usize {
        ne_hash_const_iterator(Self::find(this, __k), Self::end(this)) as usize
    }
}

impl HashTableCodeToLogPerModule {
    pub unsafe fn swap(this: *mut Self, __u: *mut Self) {
        rt::check!(memory::eq(*Self::__node_alloc_mut(this), *Self::__node_alloc_mut(__u)), __libcpp_verbose_abort(c"%s".as_ptr(), c"__hash_table:2089: libc++ Hardening assertion __node_traits::propagate_on_container_swap::value || this->__node_alloc() == __u.__node_alloc() failed: unordered container::swap: Either propagate_on_container_swap must be true or the allocators must compare equal\n".as_ptr()));
        let npp = UniquePtrArrayNativeModuleHashValueType_4::release(&raw mut (*this).__bucket_list);
        UniquePtrArrayNativeModuleHashValueType_4::reset_with_ptr(
            &raw mut (*this).__bucket_list,
            UniquePtrArrayNativeModuleHashValueType_4::release(&raw mut (*__u).__bucket_list),
        );
        UniquePtrArrayNativeModuleHashValueType_4::reset_with_ptr(&raw mut (*__u).__bucket_list, npp);
        swap_mut(
            __bucket_list_deallocator::size_mut(UniquePtrArrayNativeModuleHashValueType_4::get_deleter_mut(
                &raw mut (*this).__bucket_list,
            )),
            __bucket_list_deallocator::size_mut(UniquePtrArrayNativeModuleHashValueType_4::get_deleter_mut(
                &raw mut (*__u).__bucket_list,
            )),
        );
        swap_mut(&raw mut (*this).__first_node.__next, &raw mut (*__u).__first_node.__next);
        swap_mut(&raw mut (*this).__size, &raw mut (*__u).__size);
        swap(
            &raw mut (*this).__bucket_list as *mut UnorderedMapHasherCodeToLogPerModule,
            &raw mut (*__u).__bucket_list as *mut UnorderedMapHasherCodeToLogPerModule,
        );
        swap_mut(&raw mut (*this).__max_load_factor, &raw mut (*__u).__max_load_factor);
        swap_unordered_map_equal(
            &raw mut (*this).__bucket_list as *mut UnorderedMapEqualCodeToLogPerModule,
            &raw mut (*__u).__bucket_list as *mut UnorderedMapEqualCodeToLogPerModule,
        );
        if *Self::size_mut(this) > 0 {
            *UniquePtrArrayNativeModuleHashValueType_4::index(
                &raw const (*this).__bucket_list,
                __constrain_hash_2(__hash_node_base::__hash((*this).__first_node.__next), Self::bucket_count(this)),
            ) = __hash_node_base::__ptr(&raw mut (*this).__first_node);
        }
        if *Self::size_mut(__u) > 0 {
            *UniquePtrArrayNativeModuleHashValueType_4::index(
                &raw const (*__u).__bucket_list,
                __constrain_hash_2(__hash_node_base::__hash((*__u).__first_node.__next), Self::bucket_count(__u)),
            ) = __hash_node_base::__ptr(&raw mut (*__u).__first_node);
        }
    }
}
