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

use crate::include::v8_maybe::{Dtor, New};
use crate::include::v8_platform::TraceStateObserver;
use crate::lib::{functional, hash_table};
use crate::lib::algorithm::Eq;
use crate::lib::functional::{HashPtr, __hash_impl, __hash_impl_2, equal_to};
use crate::lib::hash_table::{
    Clear, ConstructAt, HashTableEmplaceUniqueClosure, HashTableI32I32, HashTableI32Ptr, HashTableInlineCacheState,
    HashTableIsizeIsize, HashTableStrStr, HashTableTraceStateObserver, HashTableU32, HashTableUsizeUsize,
    HashTableVoidVoid, MoveAssign, __hash_const_iterator, __hash_iterator, __hash_node, __hash_node_destructor,
    __hash_table, ne_hash_const_iterator,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::{HashSharedPtr, allocator, shared_ptr, unique_ptr_2};
use crate::lib::string::{HashBasicString, string};
use crate::lib::utility::{CallWithKey, PairI32HashNodeHashConstIterator, pair};
use crate::src::base::small_map;
use crate::src::base::hashing::{Call, HashValue, hash};
use crate::src::common::globals::InlineCacheState;
use std::marker::PhantomData;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::{Identifier, Statement};
#[cfg(feature = "redline")]
use crate::lib::hash_table::{HashTableIdentifierIdentifier, HashTableStatement, HashTableStatementVector};
#[cfg(feature = "shell")]
use crate::lib::hash_table::{HashTableDynamicImportData, HashTableWorker};
#[cfg(feature = "shell")]
use crate::src::d8::d8::{DynamicImportData, Worker};
#[cfg(feature = "torque_base")]
use crate::lib::hash_table::{
    HashTableBlockBlock, HashTableBuiltinPointerType, HashTableClassType, HashTableMacro, HashTableUnionType,
};
#[cfg(feature = "torque_base")]
use crate::src::torque::cfg::Block;
#[cfg(feature = "torque_base")]
use crate::src::torque::declarable::Macro;
#[cfg(feature = "torque_base")]
use crate::src::torque::types::{BuiltinPointerType, ClassType, UnionType};
#[cfg(feature = "unittests")]
use crate::lib::hash_table::{
    HashTableCanonicalTypeIndex, HashTableHeapEntry, HashTableMockJobHandle, HashTableMockJobHandle_2,
    HashTableOpIndexOpIndexAllocator,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::streaming_compilation_unittest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatformMockJobHandle;
#[cfg(feature = "v8")]
use crate::lib::functional::EqualToSharedFunctionInfo;
#[cfg(feature = "v8")]
use crate::lib::hash_table::{
    CallWithLhs, HashTableAbstractCode, HashTableAllocationObserver, HashTableBasicBlockBasicBlock,
    HashTableCanonicalGroup, HashTableCanonicalSingletonGroup, HashTableDeoptFrame, HashTableEvaluateCallback,
    HashTableHeapObjectHandle, HashTableInlinedAllocation, HashTableIsolate, HashTableModule, HashTableNativeContext,
    HashTableNativeModule, HashTableNodeNodeAllocator, HashTableNodeNodeZoneAllocator,
    HashTableOpIndexOpIndexZoneAllocator, HashTableOperation, HashTableSourceTextModule, HashTableStringHandleHash,
    HashTableStringStringHandleHash, HashTableVirtualObjectVirtualObject, HashTableWasmCode,
    HashTableWasmWrapperHandleSharedPtrWasmWrapperHandle, HashTableWeakPtr, HashTableZone, HashTableZoneAllocator,
};
#[cfg(feature = "v8")]
use crate::lib::memory::AllocatorSharedFunctionInfoTagged;
#[cfg(feature = "v8")]
use crate::src::compiler::compilation_dependencies::{
    CompilationDependency, CompilationDependencyEqual, CompilationDependencyHash,
};
#[cfg(feature = "v8")]
use crate::src::compiler::escape_analysis_reducer::{NodeEquals, NodeHashCode};
#[cfg(feature = "v8")]
use crate::src::compiler::node::Node;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::OpIndex;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::Operation;
#[cfg(feature = "v8")]
use crate::src::execution::isolate::Isolate;
#[cfg(feature = "v8")]
use crate::src::handles::handles::{DirectHandle, Handle, HandleEqualTo, HandleHash};
#[cfg(feature = "v8")]
use crate::src::heap::allocation_observer::AllocationObserver;
#[cfg(feature = "v8")]
use crate::src::heap::memory_chunk::{HashMemoryChunk, MemoryChunk};
#[cfg(feature = "v8")]
use crate::src::inspector::injected_script::EvaluateCallback;
#[cfg(feature = "v8")]
use crate::src::inspector::string_16::{HashString16, String16};
#[cfg(feature = "v8")]
use crate::src::logging::log::EnumerateCompiledFunctionsClosure;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_basic_block::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{DeoptFrame, InlinedAllocation, VirtualObject};
#[cfg(feature = "v8")]
use crate::src::objects::abstract_code::AbstractCode;
#[cfg(feature = "v8")]
use crate::src::objects::contexts::NativeContext;
#[cfg(feature = "v8")]
use crate::src::objects::heap_object::HeapObject;
#[cfg(feature = "v8")]
use crate::src::objects::module::{Module, ModuleHandleEqual, ModuleHandleHash, ModuleHash};
#[cfg(feature = "v8")]
use crate::src::objects::objects::{KeyEqualSafe, ObjectHasher};
#[cfg(feature = "v8")]
use crate::src::objects::shared_function_info::SharedFunctionInfo;
#[cfg(feature = "v8")]
use crate::src::objects::source_text_module::{SourceTextModule, StringHandleEqual, StringHandleHash};
#[cfg(feature = "v8")]
use crate::src::objects::string::String;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};
#[cfg(feature = "v8")]
use crate::src::profiler::profile_generator::{CodeEntry, CodeEntryEquals, CodeEntryHasher};
#[cfg(feature = "v8")]
use crate::src::wasm::canonical_types::{CanonicalGroup, CanonicalSingletonGroup};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperHandle;
#[cfg(feature = "v8")]
use crate::src::zone::zone::Zone;
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::ZoneAllocator;
#[cfg(feature = "v8")]
use crate::third_party::inspector_protocol::crdtp::dispatch::WeakPtr;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::ConstructWithHash;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::vector::vector;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::value_type::CanonicalTypeIndex;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set<_Value, _Hash, _Pred, _Alloc, T> {
    pub __table: T,
    pub _of: PhantomData<(_Value, _Hash, _Pred, _Alloc)>,
}

pub type UnorderedSetStr =
    unordered_set<*const i8, HashPtr<*const i8>, equal_to<*const i8>, allocator<*const i8>, HashTableStrStr>;

#[cfg(feature = "redline")]
pub type UnorderedSetIdentifier = unordered_set<
    *const Identifier,
    HashPtr<*const Identifier>,
    equal_to<*const Identifier>,
    allocator<*const Identifier>,
    HashTableIdentifierIdentifier,
>;

#[cfg(feature = "unittests")]
pub type UnorderedSetHeapEntry = unordered_set<
    *const HeapEntry,
    HashPtr<*const HeapEntry>,
    equal_to<*const HeapEntry>,
    allocator<*const HeapEntry>,
    HashTableHeapEntry,
>;

#[cfg(feature = "v8")]
pub type UnorderedSetMemoryChunk = unordered_set<
    *const MemoryChunk,
    HashMemoryChunk,
    equal_to<*const MemoryChunk>,
    allocator<*const MemoryChunk>,
    __hash_table<*const MemoryChunk, HashMemoryChunk, equal_to<*const MemoryChunk>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedSetZone =
    unordered_set<*const Zone, HashPtr<*const Zone>, equal_to<*const Zone>, allocator<*const Zone>, HashTableZone>;

#[cfg(feature = "v8")]
pub type UnorderedSetCompilationDependencyEqual = unordered_set<
    *const CompilationDependency,
    CompilationDependencyHash,
    CompilationDependencyEqual,
    ZoneAllocator<*const CompilationDependency>,
    HashTableZoneAllocator<
        *const CompilationDependency,
        CompilationDependencyHash,
        CompilationDependencyEqual,
        *const CompilationDependency,
    >,
>;

#[cfg(feature = "v8")]
pub type UnorderedSetOperation = unordered_set<
    *const Operation,
    hash<*const Operation>,
    equal_to<*const Operation>,
    ZoneAllocator<*const Operation>,
    HashTableOperation,
>;

#[cfg(feature = "v8")]
pub type UnorderedSetBasicBlock = unordered_set<
    *const BasicBlock,
    HashPtr<*const BasicBlock>,
    equal_to<*const BasicBlock>,
    allocator<*const BasicBlock>,
    HashTableBasicBlockBasicBlock,
>;

#[cfg(feature = "v8")]
pub type UnorderedSetDeoptFrame = unordered_set<
    *const DeoptFrame,
    HashPtr<*const DeoptFrame>,
    equal_to<*const DeoptFrame>,
    allocator<*const DeoptFrame>,
    HashTableDeoptFrame,
>;

#[cfg(feature = "v8")]
pub type UnorderedSetVirtualObject = unordered_set<
    *const VirtualObject,
    HashPtr<*const VirtualObject>,
    equal_to<*const VirtualObject>,
    allocator<*const VirtualObject>,
    HashTableVirtualObjectVirtualObject,
>;

#[cfg(feature = "torque_base")]
pub type UnorderedSetClassType = unordered_set<
    *const ClassType,
    HashPtr<*const ClassType>,
    equal_to<*const ClassType>,
    allocator<*const ClassType>,
    HashTableClassType,
>;

#[cfg(feature = "torque_base")]
pub type UnorderedSetMacro =
    unordered_set<*const Macro, HashPtr<*const Macro>, equal_to<*const Macro>, allocator<*const Macro>, HashTableMacro>;

pub type UnorderedSetI32Ptr =
    unordered_set<*mut i32, HashPtr<*mut i32>, equal_to<*mut i32>, allocator<*mut i32>, HashTableI32Ptr>;

pub type UnorderedSetI32EqualTo =
    unordered_set<i32, functional::hash<i32>, equal_to<i32>, allocator<i32>, HashTableI32I32>;

pub type UnorderedSetIsize =
    unordered_set<isize, functional::hash<isize>, equal_to<isize>, allocator<isize>, HashTableIsizeIsize>;

#[cfg(feature = "redline")]
pub type UnorderedSetStatementEqualTo = unordered_set<
    *mut Statement,
    HashPtr<*mut Statement>,
    equal_to<*mut Statement>,
    allocator<*mut Statement>,
    HashTableStatement,
>;

#[cfg(feature = "v8")]
pub type UnorderedSetSharedFunctionInfo = unordered_set<
    pair<Tagged<SharedFunctionInfo>, Tagged<AbstractCode>>,
    EnumerateCompiledFunctionsClosure,
    EqualToSharedFunctionInfo,
    AllocatorSharedFunctionInfoTagged,
    HashTableAbstractCode,
>;

#[cfg(feature = "shell")]
pub type UnorderedSetWorker = unordered_set<
    shared_ptr<Worker>,
    HashSharedPtr<shared_ptr<Worker>>,
    equal_to<shared_ptr<Worker>>,
    allocator<shared_ptr<Worker>>,
    HashTableWorker,
>;

#[cfg(feature = "v8")]
pub type UnorderedSetWasmWrapperHandle = unordered_set<
    shared_ptr<WasmWrapperHandle>,
    HashSharedPtr<shared_ptr<WasmWrapperHandle>>,
    equal_to<shared_ptr<WasmWrapperHandle>>,
    allocator<shared_ptr<WasmWrapperHandle>>,
    HashTableWasmWrapperHandleSharedPtrWasmWrapperHandle,
>;

#[cfg(feature = "v8")]
pub type UnorderedSetEvaluateCallback = unordered_set<
    shared_ptr<EvaluateCallback>,
    HashSharedPtr<shared_ptr<EvaluateCallback>>,
    equal_to<shared_ptr<EvaluateCallback>>,
    allocator<shared_ptr<EvaluateCallback>>,
    HashTableEvaluateCallback,
>;

pub type UnorderedSetString = unordered_set<
    string,
    HashBasicString,
    equal_to<string>,
    allocator<string>,
    __hash_table<string, HashBasicString, equal_to<string>>,
>;

#[cfg(feature = "redline")]
pub type UnorderedSetStatementVector = unordered_set<
    *mut vector<*mut Statement, allocator<*mut Statement>>,
    HashPtr<*mut vector<*mut Statement, allocator<*mut Statement>>>,
    equal_to<*mut vector<*mut Statement, allocator<*mut Statement>>>,
    allocator<*mut vector<*mut Statement, allocator<*mut Statement>>>,
    HashTableStatementVector,
>;

pub type UnorderedSetU32 = unordered_set<u32, functional::hash<u32>, equal_to<u32>, allocator<u32>, HashTableU32>;

pub type UnorderedSetUsize =
    unordered_set<usize, functional::hash<usize>, equal_to<usize>, allocator<usize>, HashTableUsizeUsize>;

#[cfg(feature = "shell")]
pub type UnorderedSetDynamicImportData = unordered_set<
    *mut DynamicImportData,
    HashPtr<*mut DynamicImportData>,
    equal_to<*mut DynamicImportData>,
    allocator<*mut DynamicImportData>,
    HashTableDynamicImportData,
>;

pub type UnorderedSetTraceStateObserver = unordered_set<
    *mut TraceStateObserver,
    HashPtr<*mut TraceStateObserver>,
    equal_to<*mut TraceStateObserver>,
    allocator<*mut TraceStateObserver>,
    HashTableTraceStateObserver,
>;

#[cfg(feature = "v8")]
pub type UnorderedSetAllocationObserver = unordered_set<
    *mut AllocationObserver,
    HashPtr<*mut AllocationObserver>,
    equal_to<*mut AllocationObserver>,
    allocator<*mut AllocationObserver>,
    HashTableAllocationObserver,
>;

#[cfg(feature = "v8")]
pub type UnorderedSetCodeEntryEquals = unordered_set<
    *mut CodeEntry,
    CodeEntryHasher,
    CodeEntryEquals,
    allocator<*mut CodeEntry>,
    __hash_table<*mut CodeEntry, CodeEntryHasher, CodeEntryEquals>,
>;

#[cfg(feature = "v8")]
pub type UnorderedSetEqualToHeapObject = unordered_set<
    Handle<HeapObject>,
    HandleHash<HeapObject>,
    HandleEqualTo<HeapObject>,
    allocator<Handle<HeapObject>>,
    HashTableHeapObjectHandle,
>;

#[cfg(feature = "v8")]
pub type UnorderedSetModuleHandleEqual =
    unordered_set<Handle<Module>, ModuleHandleHash, ModuleHandleEqual, ZoneAllocator<Handle<Module>>, HashTableModule>;

#[cfg(feature = "v8")]
pub type UnorderedSetEqualToString = unordered_set<
    Handle<String>,
    HandleHash<String>,
    HandleEqualTo<String>,
    ZoneAllocator<Handle<String>>,
    HashTableStringHandleHash,
>;

#[cfg(feature = "v8")]
pub type UnorderedSetStringHandleEqual = unordered_set<
    Handle<String>,
    StringHandleHash,
    StringHandleEqual,
    ZoneAllocator<Handle<String>>,
    HashTableStringStringHandleHash,
>;

pub type UnorderedSetInlineCacheState = unordered_set<
    InlineCacheState,
    functional::hash<InlineCacheState>,
    equal_to<InlineCacheState>,
    allocator<InlineCacheState>,
    HashTableInlineCacheState,
>;

#[cfg(feature = "v8")]
pub type UnorderedSetIsolate = unordered_set<
    *mut Isolate,
    HashPtr<*mut Isolate>,
    equal_to<*mut Isolate>,
    allocator<*mut Isolate>,
    HashTableIsolate,
>;

#[cfg(feature = "v8")]
pub type UnorderedSetHeapObject = unordered_set<
    TaggedHeapObject,
    ObjectHasher,
    equal_to<TaggedHeapObject>,
    allocator<TaggedHeapObject>,
    __hash_table<TaggedHeapObject, ObjectHasher, equal_to<TaggedHeapObject>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedSetKeyEqualSafe = unordered_set<
    TaggedHeapObject,
    ObjectHasher,
    KeyEqualSafe,
    allocator<TaggedHeapObject>,
    __hash_table<TaggedHeapObject, ObjectHasher, KeyEqualSafe>,
>;

#[cfg(feature = "v8")]
pub type UnorderedSetNativeContext = unordered_set<
    Tagged<NativeContext>,
    ObjectHasher,
    equal_to<Tagged<NativeContext>>,
    allocator<Tagged<NativeContext>>,
    HashTableNativeContext,
>;

#[cfg(feature = "v8")]
pub type UnorderedSetObject = unordered_set<
    TaggedObject,
    ObjectHasher,
    equal_to<TaggedObject>,
    allocator<TaggedObject>,
    __hash_table<TaggedObject, ObjectHasher, equal_to<TaggedObject>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedSetSourceTextModule = unordered_set<
    Tagged<SourceTextModule>,
    ModuleHash,
    equal_to<Tagged<SourceTextModule>>,
    ZoneAllocator<Tagged<SourceTextModule>>,
    HashTableSourceTextModule,
>;

#[cfg(feature = "v8")]
pub type UnorderedSetNodeAllocator =
    unordered_set<*mut Node, HashPtr<*mut Node>, equal_to<*mut Node>, allocator<*mut Node>, HashTableNodeNodeAllocator>;

#[cfg(feature = "v8")]
pub type UnorderedSetNodeZoneAllocator = unordered_set<
    *mut Node,
    hash<*mut Node>,
    equal_to<*mut Node>,
    ZoneAllocator<*mut Node>,
    HashTableNodeNodeZoneAllocator,
>;

#[cfg(feature = "v8")]
pub type UnorderedSetNodeEquals = unordered_set<
    *mut Node,
    NodeHashCode,
    NodeEquals,
    ZoneAllocator<*mut Node>,
    HashTableZoneAllocator<*mut Node, NodeHashCode, NodeEquals, *mut Node>,
>;

#[cfg(feature = "unittests")]
pub type UnorderedSetOpIndexAllocator =
    unordered_set<OpIndex, hash<OpIndex>, equal_to<OpIndex>, allocator<OpIndex>, HashTableOpIndexOpIndexAllocator>;

#[cfg(feature = "v8")]
pub type UnorderedSetOpIndexZoneAllocator = unordered_set<
    OpIndex,
    hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocator<OpIndex>,
    HashTableOpIndexOpIndexZoneAllocator,
>;

#[cfg(feature = "v8")]
pub type UnorderedSetInlinedAllocation = unordered_set<
    *mut InlinedAllocation,
    hash<*mut InlinedAllocation>,
    equal_to<*mut InlinedAllocation>,
    ZoneAllocator<*mut InlinedAllocation>,
    HashTableInlinedAllocation,
>;

#[cfg(feature = "torque_base")]
pub type UnorderedSetBlock =
    unordered_set<*mut Block, HashPtr<*mut Block>, equal_to<*mut Block>, allocator<*mut Block>, HashTableBlockBlock>;

#[cfg(feature = "torque_base")]
pub type UnorderedSetBuiltinPointerType = unordered_set<
    BuiltinPointerType,
    hash<BuiltinPointerType>,
    equal_to<BuiltinPointerType>,
    allocator<BuiltinPointerType>,
    HashTableBuiltinPointerType,
>;

#[cfg(feature = "torque_base")]
pub type UnorderedSetUnionType =
    unordered_set<UnionType, hash<UnionType>, equal_to<UnionType>, allocator<UnionType>, HashTableUnionType>;

#[cfg(feature = "unittests")]
pub type UnorderedSetMockJobHandle = unordered_set<
    *mut MockPlatformMockJobHandle,
    HashPtr<*mut MockPlatformMockJobHandle>,
    equal_to<*mut MockPlatformMockJobHandle>,
    allocator<*mut MockPlatformMockJobHandle>,
    HashTableMockJobHandle,
>;

#[cfg(feature = "unittests")]
pub type UnorderedSetMockJobHandle_2 = unordered_set<
    *mut streaming_compilation_unittest::MockPlatformMockJobHandle,
    HashPtr<*mut streaming_compilation_unittest::MockPlatformMockJobHandle>,
    equal_to<*mut streaming_compilation_unittest::MockPlatformMockJobHandle>,
    allocator<*mut streaming_compilation_unittest::MockPlatformMockJobHandle>,
    HashTableMockJobHandle_2,
>;

#[cfg(feature = "unittests")]
pub type UnorderedSetCanonicalTypeIndex = unordered_set<
    CanonicalTypeIndex,
    hash<CanonicalTypeIndex>,
    equal_to<CanonicalTypeIndex>,
    allocator<CanonicalTypeIndex>,
    HashTableCanonicalTypeIndex,
>;

#[cfg(feature = "v8")]
pub type UnorderedSetNativeModule = unordered_set<
    *mut NativeModule,
    HashPtr<*mut NativeModule>,
    equal_to<*mut NativeModule>,
    allocator<*mut NativeModule>,
    HashTableNativeModule,
>;

#[cfg(feature = "v8")]
pub type UnorderedSetCanonicalGroup = unordered_set<
    CanonicalGroup,
    hash<CanonicalGroup>,
    equal_to<CanonicalGroup>,
    allocator<CanonicalGroup>,
    HashTableCanonicalGroup,
>;

#[cfg(feature = "v8")]
pub type UnorderedSetCanonicalSingletonGroup = unordered_set<
    CanonicalSingletonGroup,
    hash<CanonicalSingletonGroup>,
    equal_to<CanonicalSingletonGroup>,
    allocator<CanonicalSingletonGroup>,
    HashTableCanonicalSingletonGroup,
>;

#[cfg(feature = "v8")]
pub type UnorderedSetWasmCode = unordered_set<
    *mut WasmCode,
    HashPtr<*mut WasmCode>,
    equal_to<*mut WasmCode>,
    allocator<*mut WasmCode>,
    HashTableWasmCode,
>;

#[cfg(feature = "v8")]
pub type UnorderedSetWeakPtr = unordered_set<
    *mut WeakPtr,
    HashPtr<*mut WeakPtr>,
    equal_to<*mut WeakPtr>,
    allocator<*mut WeakPtr>,
    HashTableWeakPtr,
>;

#[cfg(feature = "v8")]
pub type UnorderedSetString16 = unordered_set<
    String16,
    HashString16,
    equal_to<String16>,
    allocator<String16>,
    __hash_table<String16, HashString16, equal_to<String16>>,
>;

pub type UnorderedSetVoid = unordered_set<
    *mut rt::c_void,
    HashPtr<*mut rt::c_void>,
    equal_to<*mut rt::c_void>,
    allocator<*mut rt::c_void>,
    HashTableVoidVoid,
>;

impl<_Value: Copy, _Hash: Copy, _Pred: Copy>
    unordered_set<_Value, _Hash, _Pred, allocator<_Value>, __hash_table<_Value, _Hash, _Pred>>
{
    #[inline]
    pub unsafe fn new() -> Self { Self { __table: __hash_table::new_2(), _of: PhantomData } }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, __u: *mut Self) -> *mut Self
    where
        __hash_table<_Value, _Hash, _Pred>: MoveAssign,
    {
        <__hash_table<_Value, _Hash, _Pred>>::assign_move(&raw mut (*this).__table, &raw mut (*__u).__table);
        this
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __hash_table::size(&raw const (*this).__table) == 0 }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn insert_copy(
        this: *mut Self,
        __x: *const _Value,
    ) -> pair<__hash_const_iterator<*mut __hash_node<_Value, _Value>>, bool>
    where
        unique_ptr_2<__hash_node<_Value, _Value>, __hash_node_destructor<allocator<__hash_node<_Value, _Value>>>>:
            rt::Destroy,
        _Hash: Call<_Value, ()>,
        _Pred: small_map::Call<_Value, _Value>,
        *mut __hash_node<_Value, _Value>: ConstructAt<
                allocator<__hash_node<_Value, _Value>>,
                _Value,
                *mut allocator<__hash_node<_Value, _Value>>,
                *const _Value,
            >,
    {
        pair::<__hash_const_iterator<*mut __hash_node<_Value, _Value>>, bool>::from_pair(<__hash_table<
            _Value,
            _Hash,
            _Pred,
        >>::__emplace_unique_5::<
            *const _Value,
            *const _Value,
            _Value,
        >(
            &raw mut (*this).__table,
            __x,
        ))
    }
}

impl<_Value: Copy>
    unordered_set<
        _Value,
        hash<_Value>,
        equal_to<_Value>,
        allocator<_Value>,
        __hash_table<_Value, hash<_Value>, equal_to<_Value>>,
    >
{
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, __u: *mut Self) {
        __hash_table::construct_move_2(&raw mut (*this).__table, &raw mut (*__u).__table);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace(
        this: *mut Self,
        __args: *mut _Value,
    ) -> pair<__hash_const_iterator<*mut __hash_node<_Value, _Value>>, bool>
    where
        unique_ptr_2<__hash_node<_Value, _Value>, __hash_node_destructor<allocator<__hash_node<_Value, _Value>>>>:
            rt::Destroy,
        _Value: HashValue + Eq,
        equal_to<_Value>: small_map::Call<*const _Value, *const _Value>,
    {
        pair::<__hash_const_iterator<*mut __hash_node<_Value, _Value>>, bool>::from_pair(<__hash_table<
            _Value,
            hash<_Value>,
            equal_to<_Value>,
        >>::__emplace_unique_ref(
            &raw mut (*this).__table,
            __args,
        ))
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn insert_move(
        this: *mut Self,
        __x: *mut _Value,
    ) -> pair<__hash_const_iterator<*mut __hash_node<_Value, _Value>>, bool>
    where
        unique_ptr_2<__hash_node<_Value, _Value>, __hash_node_destructor<allocator<__hash_node<_Value, _Value>>>>:
            rt::Destroy,
        hash<_Value>: Call<*const _Value, ()>,
        equal_to<_Value>: small_map::Call<*const _Value, *const _Value>,
        __hash_node<_Value, _Value>: ConstructWithHash<*mut _Value, allocator<__hash_node<_Value, _Value>>, _Value>,
    {
        pair::<__hash_const_iterator<*mut __hash_node<_Value, _Value>>, bool>::from_pair::<
            __hash_iterator<*mut __hash_node<_Value, _Value>>,
        >(<__hash_table<_Value, hash<_Value>, equal_to<_Value>>>::__emplace_unique_move_2(
            &raw mut (*this).__table,
            __x,
        ))
    }

    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const _Value) -> __hash_const_iterator<*mut __hash_node<_Value, _Value>>
    where
        _Value: HashValue + Eq,
    {
        <__hash_table<_Value, hash<_Value>, equal_to<_Value>>>::find_2(&raw const (*this).__table, __k)
    }
}

impl<_Value: Copy, _Hash: Copy, _Pred: Copy, _Alloc: Copy, T: Copy> unordered_set<_Value, _Hash, _Pred, _Alloc, T> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        T: Destroy,
    {
        <T as Destroy>::destroy(&raw mut (*this).__table);
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize
    where
        T: Size,
    {
        <T as Size>::size(&raw const (*this).__table)
    }

    #[inline]
    pub unsafe fn begin_mut(this: *mut Self) -> __hash_const_iterator<*mut __hash_node<_Value, _Value>>
    where
        T: Begin<_Value, _Value>,
    {
        __hash_const_iterator::from___hash_node(<T as Begin<_Value, _Value>>::begin(&raw mut (*this).__table))
    }

    #[inline]
    pub unsafe fn end_mut(this: *mut Self) -> __hash_const_iterator<*mut __hash_node<_Value, _Value>>
    where
        T: End_2<_Value, _Value>,
    {
        __hash_const_iterator::from___hash_node(<T as End_2<_Value, _Value>>::end(&raw mut (*this).__table))
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> __hash_const_iterator<*mut __hash_node<_Value, _Value>>
    where
        T: Begin_2<_Value, _Value>,
    {
        <T as Begin_2<_Value, _Value>>::begin(&raw const (*this).__table)
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> __hash_const_iterator<*mut __hash_node<_Value, _Value>>
    where
        T: End<_Value, _Value>,
    {
        <T as End<_Value, _Value>>::end(&raw const (*this).__table)
    }

    #[inline]
    pub unsafe fn insert(
        this: *mut Self,
        __x: *mut _Value,
    ) -> pair<__hash_const_iterator<*mut __hash_node<_Value, _Value>>, bool>
    where
        T: EmplaceUnique<_Value>,
    {
        pair::<__hash_const_iterator<*mut __hash_node<_Value, _Value>>, bool>::from_pair(
            <T as EmplaceUnique<_Value>>::__emplace_unique(&raw mut (*this).__table, __x),
        )
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self)
    where
        T: Clear,
    {
        <T as Clear>::clear(&raw mut (*this).__table);
    }

    #[inline]
    pub unsafe fn find_mut(
        this: *mut Self,
        __k: *const _Value,
    ) -> __hash_const_iterator<*mut __hash_node<_Value, _Value>>
    where
        T: FindHeapEntry<_Value, _Value, _Value>,
    {
        __hash_const_iterator::from___hash_node(<T as FindHeapEntry<_Value, _Value, _Value>>::find(
            &raw mut (*this).__table,
            __k,
        ))
    }
}

impl<_Value: Copy>
    unordered_set<
        _Value,
        HashPtr<_Value>,
        equal_to<_Value>,
        allocator<_Value>,
        __hash_table<_Value, HashPtr<_Value>, equal_to<_Value>>,
    >
{
    #[inline]
    pub unsafe fn destroy_3(this: *mut Self) { __hash_table::destroy(&raw mut (*this).__table); }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn erase_value_ptr(this: *mut Self, __k: *const _Value) -> usize
    where
        unique_ptr_2<__hash_node<_Value, _Value>, __hash_node_destructor<allocator<__hash_node<_Value, _Value>>>>:
            rt::Destroy,
        HashPtr<_Value>: Call<_Value, ()>,
        equal_to<_Value>: small_map::Call<_Value, _Value>,
    {
        <__hash_table<_Value, HashPtr<_Value>, equal_to<_Value>>>::__erase_unique_ptr(&raw mut (*this).__table, __k)
    }
}

impl<_Value: Copy, _Hash: Copy>
    unordered_set<_Value, _Hash, equal_to<_Value>, allocator<_Value>, __hash_table<_Value, _Hash, equal_to<_Value>>>
{
    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        _Value: Dtor<(), (), (), 0, 0, 0>,
    {
        <__hash_table<_Value, _Hash, equal_to<_Value>>>::destroy_3(&raw mut (*this).__table);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn destroy_4(this: *mut Self)
    where
        _Value: Dtor<(), (), (), 0, 0, 0>,
    {
        <__hash_table<_Value, _Hash, equal_to<_Value>>>::destroy_2(&raw mut (*this).__table);
    }

    #[inline]
    pub unsafe fn insert_copy_3(
        this: *mut Self,
        __x: *const _Value,
    ) -> pair<__hash_const_iterator<*mut __hash_node<_Value, _Value>>, bool>
    where
        HashTableEmplaceUniqueClosure<
            _Value,
            _Hash,
            equal_to<_Value>,
            allocator<_Value>,
            *const _Value,
            __hash_table<_Value, _Hash, equal_to<_Value>>,
        >: CallWithKey<_Value, *const _Value, __hash_iterator<*mut __hash_node<_Value, _Value>>, ()>,
    {
        pair::<__hash_const_iterator<*mut __hash_node<_Value, _Value>>, bool>::from_pair::<
            __hash_iterator<*mut __hash_node<_Value, _Value>>,
        >(__hash_table::__emplace_unique::<*const _Value, _, _Value>(&raw mut (*this).__table, __x))
    }

    #[inline]
    pub unsafe fn erase(
        this: *mut Self,
        __p: __hash_const_iterator<*mut __hash_node<_Value, _Value>>,
    ) -> __hash_const_iterator<*mut __hash_node<_Value, _Value>>
    where
        unique_ptr_2<__hash_node<_Value, _Value>, __hash_node_destructor<allocator<__hash_node<_Value, _Value>>>>:
            rt::Destroy,
    {
        __hash_const_iterator::from___hash_node(__hash_table::erase(&raw mut (*this).__table, __p))
    }

    #[inline]
    pub unsafe fn clear_2(this: *mut Self) { __hash_table::clear(&raw mut (*this).__table); }
}

impl UnorderedSetI32EqualTo {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace<_Args0: Copy, T: Copy>(this: *mut Self, __args: *mut i32) -> PairI32HashNodeHashConstIterator
    where
        T: functional::Call<i32>,
    {
        PairI32HashNodeHashConstIterator::from_pair(HashTableI32I32::__emplace_unique_3::<_Args0, T>(
            &raw mut (*this).__table,
            __args,
        ))
    }
}

impl<_Value: Copy>
    unordered_set<
        _Value,
        functional::hash<_Value>,
        equal_to<_Value>,
        allocator<_Value>,
        __hash_table<_Value, functional::hash<_Value>, equal_to<_Value>>,
    >
{
    #[inline]
    pub unsafe fn insert_move(
        this: *mut Self,
        __x: *mut _Value,
    ) -> pair<__hash_const_iterator<*mut __hash_node<_Value, _Value>>, bool>
    where
        unique_ptr_2<__hash_node<_Value, _Value>, __hash_node_destructor<allocator<__hash_node<_Value, _Value>>>>:
            rt::Destroy,
        __hash_impl<_Value>: functional::Call<_Value>,
        equal_to<_Value>: small_map::Call<_Value, _Value>,
        *mut __hash_node<_Value, _Value>: ConstructAt<
                allocator<__hash_node<_Value, _Value>>,
                _Value,
                *mut allocator<__hash_node<_Value, _Value>>,
                _Value,
            >,
    {
        pair::<__hash_const_iterator<*mut __hash_node<_Value, _Value>>, bool>::from_pair(<__hash_table<
            _Value,
            functional::hash<_Value>,
            equal_to<_Value>,
        >>::__emplace_unique_3::<
            _Value,
            __hash_impl<_Value>,
        >(
            &raw mut (*this).__table,
            __x,
        ))
    }

    #[inline]
    pub unsafe fn insert_copy_2(
        this: *mut Self,
        __x: *const _Value,
    ) -> pair<__hash_const_iterator<*mut __hash_node<_Value, _Value>>, bool>
    where
        unique_ptr_2<__hash_node<_Value, _Value>, __hash_node_destructor<allocator<__hash_node<_Value, _Value>>>>:
            rt::Destroy,
        __hash_impl<_Value>: functional::Call<_Value>,
        equal_to<_Value>: small_map::Call<_Value, _Value>,
        *mut __hash_node<_Value, _Value>: ConstructAt<
                allocator<__hash_node<_Value, _Value>>,
                _Value,
                *mut allocator<__hash_node<_Value, _Value>>,
                *const _Value,
            >,
    {
        pair::<__hash_const_iterator<*mut __hash_node<_Value, _Value>>, bool>::from_pair(<__hash_table<
            _Value,
            functional::hash<_Value>,
            equal_to<_Value>,
        >>::__emplace_unique_2::<
            __hash_impl<_Value>,
        >(
            &raw mut (*this).__table,
            __x,
        ))
    }

    #[inline]
    pub unsafe fn insert_copy_4(
        this: *mut Self,
        __x: *const _Value,
    ) -> pair<__hash_const_iterator<*mut __hash_node<_Value, _Value>>, bool>
    where
        unique_ptr_2<__hash_node<_Value, _Value>, __hash_node_destructor<allocator<__hash_node<_Value, _Value>>>>:
            rt::Destroy,
        __hash_impl_2<_Value>: functional::Call<_Value>,
        equal_to<_Value>: small_map::Call<_Value, _Value>,
        *mut __hash_node<_Value, _Value>: ConstructAt<
                allocator<__hash_node<_Value, _Value>>,
                _Value,
                *mut allocator<__hash_node<_Value, _Value>>,
                *const _Value,
            >,
    {
        pair::<__hash_const_iterator<*mut __hash_node<_Value, _Value>>, bool>::from_pair(<__hash_table<
            _Value,
            functional::hash<_Value>,
            equal_to<_Value>,
        >>::__emplace_unique_2::<
            __hash_impl_2<_Value>,
        >(
            &raw mut (*this).__table,
            __x,
        ))
    }

    #[inline]
    pub unsafe fn find_mut_2<T: Copy>(
        this: *mut Self,
        __k: *const _Value,
    ) -> __hash_const_iterator<*mut __hash_node<_Value, _Value>>
    where
        T: functional::Call<_Value>,
        equal_to<_Value>: small_map::Call<_Value, _Value>,
    {
        __hash_const_iterator::from___hash_node(
            <__hash_table<_Value, functional::hash<_Value>, equal_to<_Value>>>::find_mut_4::<T>(
                &raw mut (*this).__table,
                __k,
            ),
        )
    }

    #[inline]
    pub unsafe fn find<T: Copy>(
        this: *const Self,
        __k: *const _Value,
    ) -> __hash_const_iterator<*mut __hash_node<_Value, _Value>>
    where
        T: functional::Call<_Value>,
        equal_to<_Value>: small_map::Call<_Value, _Value>,
    {
        <__hash_table<_Value, functional::hash<_Value>, equal_to<_Value>>>::find_2::<T>(&raw const (*this).__table, __k)
    }

    #[inline]
    pub unsafe fn count_2(this: *const Self, __k: *const _Value) -> usize
    where
        __hash_impl<_Value>: functional::Call<_Value>,
        equal_to<_Value>: small_map::Call<_Value, _Value>,
    {
        <__hash_table<_Value, functional::hash<_Value>, equal_to<_Value>>>::__count_unique_2::<__hash_impl<_Value>>(
            &raw const (*this).__table,
            __k,
        )
    }

    pub unsafe fn construct<T: Copy>(this: *mut Self, __il: initializer_list<_Value>)
    where
        unique_ptr_2<__hash_node<_Value, _Value>, __hash_node_destructor<allocator<__hash_node<_Value, _Value>>>>:
            rt::Destroy,
        T: functional::Call<_Value>,
        equal_to<_Value>: small_map::Call<_Value, _Value>,
        *mut __hash_node<_Value, _Value>: ConstructAt<
                allocator<__hash_node<_Value, _Value>>,
                _Value,
                *mut allocator<__hash_node<_Value, _Value>>,
                *const _Value,
            >,
    {
        (*this).__table = __hash_table::new_2();
        Self::insert_copy_with_last::<T>(this, __il.begin(), __il.end());
    }

    #[inline]
    pub unsafe fn insert_copy_with_last<T: Copy>(this: *mut Self, mut __first: *const _Value, __last: *const _Value)
    where
        unique_ptr_2<__hash_node<_Value, _Value>, __hash_node_destructor<allocator<__hash_node<_Value, _Value>>>>:
            rt::Destroy,
        T: functional::Call<_Value>,
        equal_to<_Value>: small_map::Call<_Value, _Value>,
        *mut __hash_node<_Value, _Value>: ConstructAt<
                allocator<__hash_node<_Value, _Value>>,
                _Value,
                *mut allocator<__hash_node<_Value, _Value>>,
                *const _Value,
            >,
    {
        while __first != __last {
            <__hash_table<_Value, functional::hash<_Value>, equal_to<_Value>>>::__emplace_unique_2::<T>(
                &raw mut (*this).__table,
                __first,
            );
            __first = __first.add(1);
        }
    }
}

impl<T: Copy>
    unordered_set<
        shared_ptr<T>,
        HashSharedPtr<shared_ptr<T>>,
        equal_to<shared_ptr<T>>,
        allocator<shared_ptr<T>>,
        __hash_table<shared_ptr<T>, HashSharedPtr<shared_ptr<T>>, equal_to<shared_ptr<T>>>,
    >
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn insert_copy_shared_ptr(
        this: *mut Self,
        __x: *const shared_ptr<T>,
    ) -> pair<__hash_const_iterator<*mut __hash_node<shared_ptr<T>, shared_ptr<T>>>, bool>
    where
        unique_ptr_2<
            __hash_node<shared_ptr<T>, shared_ptr<T>>,
            __hash_node_destructor<allocator<__hash_node<shared_ptr<T>, shared_ptr<T>>>>,
        >: rt::Destroy,
    {
        pair::<__hash_const_iterator<*mut __hash_node<shared_ptr<T>, shared_ptr<T>>>, bool>::from_pair(
            __hash_table::__emplace_unique_shared_ptr(&raw mut (*this).__table, __x),
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, _Hash: Copy, _Pred: Copy>
    unordered_set<
        Handle<T>,
        _Hash,
        _Pred,
        ZoneAllocator<Handle<T>>,
        HashTableZoneAllocator<Handle<T>, _Hash, _Pred, Handle<T>>,
    >
{
    #[inline]
    pub unsafe fn insert_copy(
        this: *mut Self,
        __x: *const Handle<T>,
    ) -> pair<__hash_const_iterator<*mut __hash_node<Handle<T>, Handle<T>>>, bool>
    where
        unique_ptr_2<
            __hash_node<Handle<T>, Handle<T>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<Handle<T>, Handle<T>>>>,
        >: rt::Destroy,
        _Hash: hash_table::Call<DirectHandle<T>>,
        _Pred: CallWithLhs<T>,
    {
        pair::<__hash_const_iterator<*mut __hash_node<Handle<T>, Handle<T>>>, bool>::from_pair(
            HashTableZoneAllocator::<Handle<T>, _Hash, _Pred, Handle<T>>::__emplace_unique(
                &raw mut (*this).__table,
                __x,
            ),
        )
    }
}

#[cfg(feature = "v8")]
impl<_Value: Copy, _Hash: Copy, _Pred: Copy>
    unordered_set<_Value, _Hash, _Pred, ZoneAllocator<_Value>, HashTableZoneAllocator<_Value, _Hash, _Pred, _Value>>
{
    #[inline]
    pub unsafe fn insert_copy_2(
        this: *mut Self,
        __x: *const _Value,
    ) -> pair<__hash_const_iterator<*mut __hash_node<_Value, _Value>>, bool>
    where
        unique_ptr_2<__hash_node<_Value, _Value>, __hash_node_destructor<ZoneAllocator<__hash_node<_Value, _Value>>>>:
            rt::Destroy,
        _Hash: Call<_Value, ()>,
        _Pred: small_map::Call<_Value, _Value>,
    {
        pair::<__hash_const_iterator<*mut __hash_node<_Value, _Value>>, bool>::from_pair(HashTableZoneAllocator::<
            _Value,
            _Hash,
            _Pred,
            _Value,
        >::__emplace_unique_3(
            &raw mut (*this).__table,
            __x,
        ))
    }

    pub unsafe fn construct_with_n_hf(
        this: *mut Self,
        __n: usize,
        __hf: *const _Hash,
        __eql: *const _Pred,
        __a: *const ZoneAllocator<_Value>,
    ) {
        (*this).__table = HashTableZoneAllocator::new(__hf, __eql, __a);
        HashTableZoneAllocator::__rehash_unique(&raw mut (*this).__table, __n);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    unordered_set<
        *mut T,
        hash<*mut T>,
        equal_to<*mut T>,
        ZoneAllocator<*mut T>,
        HashTableZoneAllocator<*mut T, hash<*mut T>, equal_to<*mut T>, *mut T>,
    >
{
    #[inline]
    pub unsafe fn insert_copy(
        this: *mut Self,
        __x: *const *mut T,
    ) -> pair<__hash_const_iterator<*mut __hash_node<*mut T, *mut T>>, bool>
    where
        unique_ptr_2<__hash_node<*mut T, *mut T>, __hash_node_destructor<ZoneAllocator<__hash_node<*mut T, *mut T>>>>:
            rt::Destroy,
    {
        pair::<__hash_const_iterator<*mut __hash_node<*mut T, *mut T>>, bool>::from_pair(HashTableZoneAllocator::<
            *mut T,
            hash<*mut T>,
            equal_to<*mut T>,
            *mut T,
        >::__emplace_unique(
            &raw mut (*this).__table,
            __x,
        ))
    }
}

impl<_Value: Copy, _Hash: Copy, _Alloc: Copy, T: Copy> unordered_set<_Value, _Hash, equal_to<_Value>, _Alloc, T> {
    #[inline]
    pub unsafe fn erase_value(this: *mut Self, __k: *const _Value) -> usize
    where
        T: EraseUnique<_Value>,
    {
        <T as EraseUnique<_Value>>::__erase_unique(&raw mut (*this).__table, __k)
    }

    #[inline]
    pub unsafe fn find_2(
        this: *const Self,
        __k: *const _Value,
    ) -> __hash_const_iterator<*mut __hash_node<_Value, _Value>>
    where
        T: Find<_Value, _Value, _Value>,
    {
        <T as Find<_Value, _Value, _Value>>::find(&raw const (*this).__table, __k)
    }

    #[inline]
    pub unsafe fn count<U: Copy>(this: *const Self, __k: *const _Value) -> usize
    where
        T: CountUnique<_Value, U>,
    {
        <T as CountUnique<_Value, U>>::__count_unique(&raw const (*this).__table, __k)
    }

    #[inline]
    pub unsafe fn contains(this: *const Self, __k: *const _Value) -> bool
    where
        T: Find<_Value, _Value, _Value> + End<_Value, _Value>,
    {
        ne_hash_const_iterator(Self::find_2(this, __k), Self::end(this))
    }
}

impl rt::Destroy for UnorderedSetString {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetString) { UnorderedSetString::destroy_4(this) }
}

impl rt::Destroy for UnorderedSetUsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetUsize) { UnorderedSetUsize::destroy(this) }
}

impl<_Value: Copy, _Hash: Copy, _Pred: Copy> New
    for unordered_set<_Value, _Hash, _Pred, allocator<_Value>, __hash_table<_Value, _Hash, _Pred>>
{
    #[inline(always)]
    unsafe fn new() -> Self {
        unordered_set::<_Value, _Hash, _Pred, allocator<_Value>, __hash_table<_Value, _Hash, _Pred>>::new()
    }
}

pub trait Destroy: Sized {
    unsafe fn destroy(this: *mut Self);
}

impl<_Value: Copy, _Hash: Copy, _Pred: Copy, _Alloc: Copy, T: Copy> Dtor<(), (), (), 0, 0, 0>
    for unordered_set<_Value, _Hash, _Pred, _Alloc, T>
where
    T: Destroy,
{
    #[inline(always)]
    unsafe fn dtor(this: *mut Self) { unordered_set::<_Value, _Hash, _Pred, _Alloc, T>::destroy(this) }
}

pub trait Size: Sized {
    unsafe fn size(this: *const Self) -> usize;
}

pub trait Begin<_Tp, T>: Sized {
    unsafe fn begin(this: *mut Self) -> __hash_iterator<*mut __hash_node<_Tp, T>>;
}

pub trait End_2<_Tp, T>: Sized {
    unsafe fn end(this: *mut Self) -> __hash_iterator<*mut __hash_node<_Tp, T>>;
}

pub trait Begin_2<_Tp, T>: Sized {
    unsafe fn begin(this: *const Self) -> __hash_const_iterator<*mut __hash_node<_Tp, T>>;
}

pub trait End<_Tp, T>: Sized {
    unsafe fn end(this: *const Self) -> __hash_const_iterator<*mut __hash_node<_Tp, T>>;
}

pub trait EmplaceUnique<_Tp>: Sized {
    unsafe fn __emplace_unique(
        this: *mut Self,
        __args: *mut _Tp,
    ) -> pair<__hash_iterator<*mut __hash_node<_Tp, _Tp>>, bool>;
}

pub trait EraseUnique<_Key>: Sized {
    unsafe fn __erase_unique(this: *mut Self, __k: *const _Key) -> usize;
}

pub trait FindHeapEntry<_Key, _Tp, T>: Sized {
    unsafe fn find(this: *mut Self, __k: *const _Key) -> __hash_iterator<*mut __hash_node<_Tp, T>>;
}

pub trait Find<_Key, _Tp, T>: Sized {
    unsafe fn find(this: *const Self, __k: *const _Key) -> __hash_const_iterator<*mut __hash_node<_Tp, T>>;
}

pub trait CountUnique<_Key, T>: Sized {
    unsafe fn __count_unique(this: *const Self, __k: *const _Key) -> usize;
}

impl UnorderedSetUsize {
    pub unsafe fn construct_with_first(
        this: *mut Self,
        __first: __wrap_iter<*mut usize>,
        __last: __wrap_iter<*mut usize>,
    ) {
        (*this).__table = HashTableUsizeUsize::new_2();
        Self::insert_copy_with_last_usize(this, __first, __last);
    }

    #[inline]
    pub unsafe fn insert_copy_with_last_usize(
        this: *mut Self,
        mut __first: __wrap_iter<*mut usize>,
        __last: __wrap_iter<*mut usize>,
    ) {
        while !eq_wrap_iter(__first, __last) {
            HashTableUsizeUsize::__emplace_unique_3::<*mut usize, __hash_impl<usize>>(
                &raw mut (*this).__table,
                __first.deref(),
            );
            __wrap_iter::<*mut usize>::inc(&raw mut __first);
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../embed/lib/unordered_set.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
