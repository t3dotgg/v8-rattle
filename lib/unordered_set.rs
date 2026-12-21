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

use crate::include::v8_maybe::New;
use crate::include::v8_platform::TraceStateObserver;
use crate::lib::{functional, hash_table};
use crate::lib::functional::{HashPtr, __hash_impl_2, equal_to};
use crate::lib::hash_table::{
    CallWithValue, ConstructNode, FindBasicBlock, FindOperation, HashTableEmplaceUniqueClosure, HashTableI32I32,
    HashTableI32Ptr, HashTableInlineCacheState, HashTableIsizeIsize, HashTableStrStr, HashTableTraceStateObserver,
    HashTableU32, HashTableUsizeUsize, HashTableVoidVoid, MoveAssign, NodeInsertUnique, NodeInsertUniqueOperation,
    __hash_const_iterator, __hash_iterator, __hash_node, __hash_node_destructor, __hash_table, ne_hash_const_iterator,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::{ConstructAtChunkSourceChunk, DestroyAt, HashSharedPtr, allocator, shared_ptr, unique_ptr_2};
use crate::lib::string::{HashBasicString, string};
use crate::lib::utility::{CallWithKey, CallWithKeyClassType, pair};
use crate::src::base::hashing::{HashValue, hash};
use crate::src::common::globals::InlineCacheState;
use crate::src::compiler::operator::Call;
use rt::{Place as _, Ptr, Text as _};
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
use crate::test_::unittests::copies::lib::functional::HashNodeType;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::streaming_compilation_unittest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatformMockJobHandle;
#[cfg(feature = "v8")]
use crate::lib::functional::EqualToSharedFunctionInfo;
#[cfg(feature = "v8")]
use crate::lib::hash_table::{
    ConstructNodeOperation, HashTableAbstractCode, HashTableAllocationObserver, HashTableBasicBlockBasicBlock,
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
use crate::src::builtins::builtins::Builtin;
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
use crate::src::copies::lib::functional::HashBuiltin;
#[cfg(feature = "v8")]
use crate::src::execution::isolate::Isolate;
#[cfg(feature = "v8")]
use crate::src::handles::handles::{HandleEqualTo, HandleHash, Handle_2};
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
use crate::lib::vector::vector;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::maglev::maglev_node_type::NodeType;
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
    unordered_set<Ptr<i8>, HashPtr<Ptr<i8>>, equal_to<Ptr<i8>>, allocator<Ptr<i8>>, HashTableStrStr>;

#[cfg(feature = "redline")]
pub type UnorderedSetIdentifier = unordered_set<
    Ptr<Identifier>,
    HashPtr<Ptr<Identifier>>,
    equal_to<Ptr<Identifier>>,
    allocator<Ptr<Identifier>>,
    HashTableIdentifierIdentifier,
>;

#[cfg(feature = "unittests")]
pub type UnorderedSetHeapEntry = unordered_set<
    Ptr<HeapEntry>,
    HashPtr<Ptr<HeapEntry>>,
    equal_to<Ptr<HeapEntry>>,
    allocator<Ptr<HeapEntry>>,
    HashTableHeapEntry,
>;

#[cfg(feature = "v8")]
pub type UnorderedSetMemoryChunk = unordered_set<
    Ptr<MemoryChunk>,
    HashMemoryChunk,
    equal_to<Ptr<MemoryChunk>>,
    allocator<Ptr<MemoryChunk>>,
    __hash_table<Ptr<MemoryChunk>, HashMemoryChunk, equal_to<Ptr<MemoryChunk>>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedSetZone =
    unordered_set<Ptr<Zone>, HashPtr<Ptr<Zone>>, equal_to<Ptr<Zone>>, allocator<Ptr<Zone>>, HashTableZone>;

#[cfg(feature = "v8")]
pub type UnorderedSetCompilationDependencyEqual = unordered_set<
    Ptr<CompilationDependency>,
    CompilationDependencyHash,
    CompilationDependencyEqual,
    ZoneAllocator<Ptr<CompilationDependency>>,
    HashTableZoneAllocator<
        Ptr<CompilationDependency>,
        CompilationDependencyHash,
        CompilationDependencyEqual,
        Ptr<CompilationDependency>,
    >,
>;

#[cfg(feature = "v8")]
pub type UnorderedSetOperation = unordered_set<
    Ptr<Operation>,
    hash<Ptr<Operation>>,
    equal_to<Ptr<Operation>>,
    ZoneAllocator<Ptr<Operation>>,
    HashTableOperation,
>;

#[cfg(feature = "v8")]
pub type UnorderedSetBasicBlock = unordered_set<
    Ptr<BasicBlock>,
    HashPtr<Ptr<BasicBlock>>,
    equal_to<Ptr<BasicBlock>>,
    allocator<Ptr<BasicBlock>>,
    HashTableBasicBlockBasicBlock,
>;

#[cfg(feature = "v8")]
pub type UnorderedSetDeoptFrame = unordered_set<
    Ptr<DeoptFrame>,
    HashPtr<Ptr<DeoptFrame>>,
    equal_to<Ptr<DeoptFrame>>,
    allocator<Ptr<DeoptFrame>>,
    HashTableDeoptFrame,
>;

#[cfg(feature = "v8")]
pub type UnorderedSetVirtualObject = unordered_set<
    Ptr<VirtualObject>,
    HashPtr<Ptr<VirtualObject>>,
    equal_to<Ptr<VirtualObject>>,
    allocator<Ptr<VirtualObject>>,
    HashTableVirtualObjectVirtualObject,
>;

#[cfg(feature = "torque_base")]
pub type UnorderedSetClassType = unordered_set<
    Ptr<ClassType>,
    HashPtr<Ptr<ClassType>>,
    equal_to<Ptr<ClassType>>,
    allocator<Ptr<ClassType>>,
    HashTableClassType,
>;

#[cfg(feature = "torque_base")]
pub type UnorderedSetMacro =
    unordered_set<Ptr<Macro>, HashPtr<Ptr<Macro>>, equal_to<Ptr<Macro>>, allocator<Ptr<Macro>>, HashTableMacro>;

pub type UnorderedSetI32Ptr =
    unordered_set<Ptr<i32>, HashPtr<Ptr<i32>>, equal_to<Ptr<i32>>, allocator<Ptr<i32>>, HashTableI32Ptr>;

pub type UnorderedSetI32EqualTo =
    unordered_set<i32, functional::hash<i32>, equal_to<i32>, allocator<i32>, HashTableI32I32>;

pub type UnorderedSetIsize =
    unordered_set<isize, functional::hash<isize>, equal_to<isize>, allocator<isize>, HashTableIsizeIsize>;

#[cfg(feature = "redline")]
pub type UnorderedSetStatementEqualTo = unordered_set<
    Ptr<Statement>,
    HashPtr<Ptr<Statement>>,
    equal_to<Ptr<Statement>>,
    allocator<Ptr<Statement>>,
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
    Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
    HashPtr<Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>>,
    equal_to<Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>>,
    allocator<Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>>,
    HashTableStatementVector,
>;

pub type UnorderedSetU32 = unordered_set<u32, functional::hash<u32>, equal_to<u32>, allocator<u32>, HashTableU32>;

pub type UnorderedSetUsize =
    unordered_set<usize, functional::hash<usize>, equal_to<usize>, allocator<usize>, HashTableUsizeUsize>;

#[cfg(feature = "shell")]
pub type UnorderedSetDynamicImportData = unordered_set<
    Ptr<DynamicImportData>,
    HashPtr<Ptr<DynamicImportData>>,
    equal_to<Ptr<DynamicImportData>>,
    allocator<Ptr<DynamicImportData>>,
    HashTableDynamicImportData,
>;

pub type UnorderedSetTraceStateObserver = unordered_set<
    Ptr<TraceStateObserver>,
    HashPtr<Ptr<TraceStateObserver>>,
    equal_to<Ptr<TraceStateObserver>>,
    allocator<Ptr<TraceStateObserver>>,
    HashTableTraceStateObserver,
>;

#[cfg(feature = "v8")]
pub type UnorderedSetAllocationObserver = unordered_set<
    Ptr<AllocationObserver>,
    HashPtr<Ptr<AllocationObserver>>,
    equal_to<Ptr<AllocationObserver>>,
    allocator<Ptr<AllocationObserver>>,
    HashTableAllocationObserver,
>;

#[cfg(feature = "v8")]
pub type UnorderedSetBuiltin = unordered_set<
    Builtin,
    HashBuiltin,
    equal_to<i32>,
    allocator<i32>,
    __hash_table<Builtin, HashBuiltin, equal_to<i32>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedSetCodeEntryEquals = unordered_set<
    Ptr<CodeEntry>,
    CodeEntryHasher,
    CodeEntryEquals,
    allocator<Ptr<CodeEntry>>,
    __hash_table<Ptr<CodeEntry>, CodeEntryHasher, CodeEntryEquals>,
>;

#[cfg(feature = "v8")]
pub type UnorderedSetEqualToHeapObject = unordered_set<
    Handle_2<HeapObject>,
    HandleHash<HeapObject>,
    HandleEqualTo<HeapObject>,
    allocator<Handle_2<HeapObject>>,
    HashTableHeapObjectHandle,
>;

#[cfg(feature = "v8")]
pub type UnorderedSetModuleHandleEqual = unordered_set<
    Handle_2<Module>,
    ModuleHandleHash,
    ModuleHandleEqual,
    ZoneAllocator<Handle_2<Module>>,
    HashTableModule,
>;

#[cfg(feature = "v8")]
pub type UnorderedSetEqualToString = unordered_set<
    Handle_2<String>,
    HandleHash<String>,
    HandleEqualTo<String>,
    ZoneAllocator<Handle_2<String>>,
    HashTableStringHandleHash,
>;

#[cfg(feature = "v8")]
pub type UnorderedSetStringHandleEqual = unordered_set<
    Handle_2<String>,
    StringHandleHash,
    StringHandleEqual,
    ZoneAllocator<Handle_2<String>>,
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
    Ptr<Isolate>,
    HashPtr<Ptr<Isolate>>,
    equal_to<Ptr<Isolate>>,
    allocator<Ptr<Isolate>>,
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
    unordered_set<Ptr<Node>, HashPtr<Ptr<Node>>, equal_to<Ptr<Node>>, allocator<Ptr<Node>>, HashTableNodeNodeAllocator>;

#[cfg(feature = "v8")]
pub type UnorderedSetNodeZoneAllocator = unordered_set<
    Ptr<Node>,
    hash<Ptr<Node>>,
    equal_to<Ptr<Node>>,
    ZoneAllocator<Ptr<Node>>,
    HashTableNodeNodeZoneAllocator,
>;

#[cfg(feature = "v8")]
pub type UnorderedSetNodeEquals = unordered_set<
    Ptr<Node>,
    NodeHashCode,
    NodeEquals,
    ZoneAllocator<Ptr<Node>>,
    HashTableZoneAllocator<Ptr<Node>, NodeHashCode, NodeEquals, Ptr<Node>>,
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
    Ptr<InlinedAllocation>,
    hash<Ptr<InlinedAllocation>>,
    equal_to<Ptr<InlinedAllocation>>,
    ZoneAllocator<Ptr<InlinedAllocation>>,
    HashTableInlinedAllocation,
>;

#[cfg(feature = "unittests")]
pub type UnorderedSetNodeType = unordered_set<
    NodeType,
    HashNodeType,
    equal_to<u32>,
    allocator<u32>,
    __hash_table<NodeType, HashNodeType, equal_to<u32>>,
>;

#[cfg(feature = "torque_base")]
pub type UnorderedSetBlock =
    unordered_set<Ptr<Block>, HashPtr<Ptr<Block>>, equal_to<Ptr<Block>>, allocator<Ptr<Block>>, HashTableBlockBlock>;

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
    Ptr<MockPlatformMockJobHandle>,
    HashPtr<Ptr<MockPlatformMockJobHandle>>,
    equal_to<Ptr<MockPlatformMockJobHandle>>,
    allocator<Ptr<MockPlatformMockJobHandle>>,
    HashTableMockJobHandle,
>;

#[cfg(feature = "unittests")]
pub type UnorderedSetMockJobHandle_2 = unordered_set<
    Ptr<streaming_compilation_unittest::MockPlatformMockJobHandle>,
    HashPtr<Ptr<streaming_compilation_unittest::MockPlatformMockJobHandle>>,
    equal_to<Ptr<streaming_compilation_unittest::MockPlatformMockJobHandle>>,
    allocator<Ptr<streaming_compilation_unittest::MockPlatformMockJobHandle>>,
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
    Ptr<NativeModule>,
    HashPtr<Ptr<NativeModule>>,
    equal_to<Ptr<NativeModule>>,
    allocator<Ptr<NativeModule>>,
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
    Ptr<WasmCode>,
    HashPtr<Ptr<WasmCode>>,
    equal_to<Ptr<WasmCode>>,
    allocator<Ptr<WasmCode>>,
    HashTableWasmCode,
>;

#[cfg(feature = "v8")]
pub type UnorderedSetWeakPtr = unordered_set<
    Ptr<WeakPtr>,
    HashPtr<Ptr<WeakPtr>>,
    equal_to<Ptr<WeakPtr>>,
    allocator<Ptr<WeakPtr>>,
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
    Ptr<rt::c_void>,
    HashPtr<Ptr<rt::c_void>>,
    equal_to<Ptr<rt::c_void>>,
    allocator<Ptr<rt::c_void>>,
    HashTableVoidVoid,
>;

impl<_Value: Copy, _Hash: Copy, _Pred: Copy>
    unordered_set<_Value, _Hash, _Pred, allocator<_Value>, __hash_table<_Value, _Hash, _Pred>>
{
    #[inline]
    pub unsafe fn new() -> Self { Self { __table: __hash_table::new_2(), _of: PhantomData } }

    #[inline]
    pub unsafe fn destroy(&self) { self.__table.destroy_3(); }

    #[inline]
    pub unsafe fn assign_move(&self, __u: Ptr<Self>) -> Ptr<Self>
    where
        __hash_table<_Value, _Hash, _Pred>: MoveAssign,
    {
        self.__table.assign_move(__u.__table.p());
        self.p()
    }

    #[inline]
    pub unsafe fn empty(&self) -> bool { self.__table.size() == 0 }

    #[inline]
    pub unsafe fn size(&self) -> usize { self.__table.size() }

    #[inline]
    pub unsafe fn begin_mut(&self) -> __hash_const_iterator<Ptr<__hash_node<_Value, _Value>>> {
        __hash_const_iterator::from___hash_node(self.__table.begin_mut())
    }

    #[inline]
    pub unsafe fn end_mut(&self) -> __hash_const_iterator<Ptr<__hash_node<_Value, _Value>>> {
        __hash_const_iterator::from___hash_node(self.__table.end_mut())
    }

    #[inline]
    pub unsafe fn begin(&self) -> __hash_const_iterator<Ptr<__hash_node<_Value, _Value>>> { self.__table.begin() }

    #[inline]
    pub unsafe fn end(&self) -> __hash_const_iterator<Ptr<__hash_node<_Value, _Value>>> { self.__table.end() }

    #[inline]
    pub unsafe fn emplace<_Args0: Copy>(
        &self,
        __args: Ptr<_Value>,
    ) -> pair<__hash_const_iterator<Ptr<__hash_node<_Value, _Value>>>, bool>
    where
        unique_ptr_2<__hash_node<_Value, _Value>, __hash_node_destructor<allocator<__hash_node<_Value, _Value>>>>:
            rt::Destroy,
        HashTableEmplaceUniqueClosure<
            _Value,
            _Hash,
            _Pred,
            allocator<_Value>,
            _Args0,
            __hash_table<_Value, _Hash, _Pred>,
        >: CallWithKey<_Value>,
        __hash_table<_Value, _Hash, _Pred>: ConstructNode<_Value, _Value, _Args0> + NodeInsertUnique<_Value>,
    {
        pair::<__hash_const_iterator<Ptr<__hash_node<_Value, _Value>>>, bool>::from_pair(
            self.__table.__emplace_unique::<_Args0, _Value>(__args),
        )
    }

    #[inline]
    pub unsafe fn insert_copy(
        &self,
        __x: Ptr<_Value>,
    ) -> pair<__hash_const_iterator<Ptr<__hash_node<_Value, _Value>>>, bool>
    where
        unique_ptr_2<__hash_node<_Value, _Value>, __hash_node_destructor<allocator<__hash_node<_Value, _Value>>>>:
            rt::Destroy,
        HashTableEmplaceUniqueClosure<
            _Value,
            _Hash,
            _Pred,
            allocator<_Value>,
            Ptr<_Value>,
            __hash_table<_Value, _Hash, _Pred>,
        >: CallWithKey<_Value>,
        __hash_table<_Value, _Hash, _Pred>: ConstructNode<_Value, _Value, Ptr<_Value>> + NodeInsertUnique<_Value>,
    {
        pair::<__hash_const_iterator<Ptr<__hash_node<_Value, _Value>>>, bool>::from_pair(
            self.__table.__emplace_unique::<Ptr<_Value>, _Value>(__x),
        )
    }

    #[inline]
    pub unsafe fn erase_value(&self, __k: Ptr<_Value>) -> usize
    where
        unique_ptr_2<__hash_node<_Value, _Value>, __hash_node_destructor<allocator<__hash_node<_Value, _Value>>>>:
            rt::Destroy,
        __hash_table<_Value, _Hash, _Pred>: hash_table::Find<_Value, _Value, _Value>,
    {
        self.__table.__erase_unique::<_Value>(__k)
    }

    #[inline]
    pub unsafe fn find_mut(&self, __k: Ptr<_Value>) -> __hash_const_iterator<Ptr<__hash_node<_Value, _Value>>>
    where
        __hash_table<_Value, _Hash, _Pred>: hash_table::Find<_Value, _Value, _Value>,
    {
        __hash_const_iterator::from___hash_node(<__hash_table<_Value, _Hash, _Pred> as hash_table::Find<
            _Value,
            _Value,
            _Value,
        >>::find(&self.__table, __k))
    }

    #[inline]
    pub unsafe fn count(&self, __k: Ptr<_Value>) -> usize
    where
        __hash_table<_Value, _Hash, _Pred>: FindBasicBlock<_Value, _Value, _Value>,
    {
        self.__table.__count_unique::<_Value>(__k)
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
    pub unsafe fn construct_move(&self, __u: Ptr<Self>) { self.__table.construct_move_2(__u.__table.p()); }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_ref(
        &self,
        __args: Ptr<_Value>,
    ) -> pair<__hash_const_iterator<Ptr<__hash_node<_Value, _Value>>>, bool>
    where
        unique_ptr_2<__hash_node<_Value, _Value>, __hash_node_destructor<allocator<__hash_node<_Value, _Value>>>>:
            rt::Destroy,
        Ptr<_Value>: HashValue<_Value> + ConstructAtChunkSourceChunk<Ptr<_Value>, Ptr<_Value>, 0, 0, false>,
        equal_to<_Value>: Call<Ptr<_Value>>,
    {
        pair::<__hash_const_iterator<Ptr<__hash_node<_Value, _Value>>>, bool>::from_pair(
            self.__table.__emplace_unique_ref(__args),
        )
    }
}

#[cfg(feature = "v8")]
impl<_Value: Copy, _Hash: Copy, _Pred: Copy>
    unordered_set<_Value, _Hash, _Pred, ZoneAllocator<_Value>, HashTableZoneAllocator<_Value, _Hash, _Pred, _Value>>
{
    #[inline]
    pub unsafe fn destroy(&self) { self.__table.destroy(); }

    #[inline]
    pub unsafe fn end_mut(&self) -> __hash_const_iterator<Ptr<__hash_node<_Value, _Value>>> {
        __hash_const_iterator::from___hash_node(self.__table.end_mut())
    }

    #[inline]
    pub unsafe fn insert(&self, __x: Ptr<_Value>) -> pair<__hash_const_iterator<Ptr<__hash_node<_Value, _Value>>>, bool>
    where
        unique_ptr_2<__hash_node<_Value, _Value>, __hash_node_destructor<ZoneAllocator<__hash_node<_Value, _Value>>>>:
            rt::Destroy,
        HashTableEmplaceUniqueClosure<
            _Value,
            _Hash,
            _Pred,
            ZoneAllocator<_Value>,
            _Value,
            HashTableZoneAllocator<_Value, _Hash, _Pred, _Value>,
        >: CallWithKey<_Value>,
        HashTableZoneAllocator<_Value, _Hash, _Pred, _Value>:
            ConstructNodeOperation<_Value, _Value> + NodeInsertUniqueOperation<_Value>,
    {
        pair::<__hash_const_iterator<Ptr<__hash_node<_Value, _Value>>>, bool>::from_pair(
            self.__table.__emplace_unique::<_Value>(__x),
        )
    }

    #[inline]
    pub unsafe fn insert_copy(
        &self,
        __x: Ptr<_Value>,
    ) -> pair<__hash_const_iterator<Ptr<__hash_node<_Value, _Value>>>, bool>
    where
        unique_ptr_2<__hash_node<_Value, _Value>, __hash_node_destructor<ZoneAllocator<__hash_node<_Value, _Value>>>>:
            rt::Destroy,
        HashTableEmplaceUniqueClosure<
            _Value,
            _Hash,
            _Pred,
            ZoneAllocator<_Value>,
            Ptr<_Value>,
            HashTableZoneAllocator<_Value, _Hash, _Pred, _Value>,
        >: CallWithKey<_Value>,
        HashTableZoneAllocator<_Value, _Hash, _Pred, _Value>:
            ConstructNodeOperation<_Value, Ptr<_Value>> + NodeInsertUniqueOperation<_Value>,
    {
        pair::<__hash_const_iterator<Ptr<__hash_node<_Value, _Value>>>, bool>::from_pair(
            self.__table.__emplace_unique::<Ptr<_Value>>(__x),
        )
    }

    #[inline]
    pub unsafe fn find_mut(&self, __k: Ptr<_Value>) -> __hash_const_iterator<Ptr<__hash_node<_Value, _Value>>>
    where
        HashTableZoneAllocator<_Value, _Hash, _Pred, _Value>: Find<_Value>,
    {
        __hash_const_iterator::from___hash_node(<HashTableZoneAllocator<_Value, _Hash, _Pred, _Value> as Find<
            _Value,
        >>::find(&self.__table, __k))
    }

    #[inline]
    pub unsafe fn count(&self, __k: Ptr<_Value>) -> usize
    where
        HashTableZoneAllocator<_Value, _Hash, _Pred, _Value>: FindOperation<_Value>,
    {
        self.__table.__count_unique(__k)
    }

    pub unsafe fn construct_with_n_hf(
        &self,
        __n: usize,
        __hf: Ptr<_Hash>,
        __eql: Ptr<_Pred>,
        __a: Ptr<ZoneAllocator<_Value>>,
    ) {
        self.m().__table = HashTableZoneAllocator::<_Value, _Hash, _Pred, _Value>::new(__hf, __eql, __a);
        self.__table.__rehash_unique(__n);
    }
}

impl<T: Copy>
    unordered_set<
        Ptr<T>,
        HashPtr<Ptr<T>>,
        equal_to<Ptr<T>>,
        allocator<Ptr<T>>,
        __hash_table<Ptr<T>, HashPtr<Ptr<T>>, equal_to<Ptr<T>>>,
    >
{
    #[inline]
    pub unsafe fn destroy_3(&self) { self.__table.destroy_2(); }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn erase_value_ptr(&self, __k: Ptr<Ptr<T>>) -> usize
    where
        unique_ptr_2<__hash_node<Ptr<T>, Ptr<T>>, __hash_node_destructor<allocator<__hash_node<Ptr<T>, Ptr<T>>>>>:
            rt::Destroy,
    {
        self.__table.__erase_unique_ptr(__k)
    }
}

impl<_Value: Copy, _Hash: Copy>
    unordered_set<_Value, _Hash, equal_to<_Value>, allocator<_Value>, __hash_table<_Value, _Hash, equal_to<_Value>>>
{
    #[inline]
    pub unsafe fn destroy_2(&self)
    where
        Ptr<_Value>: DestroyAt<()>,
    {
        self.__table.destroy_4();
    }

    #[inline]
    pub unsafe fn destroy_4(&self)
    where
        Ptr<_Value>: DestroyAt<()>,
    {
        self.__table.destroy();
    }

    #[inline]
    pub unsafe fn insert(&self, __x: Ptr<_Value>) -> pair<__hash_const_iterator<Ptr<__hash_node<_Value, _Value>>>, bool>
    where
        unique_ptr_2<__hash_node<_Value, _Value>, __hash_node_destructor<allocator<__hash_node<_Value, _Value>>>>:
            rt::Destroy,
        HashTableEmplaceUniqueClosure<
            _Value,
            _Hash,
            equal_to<_Value>,
            allocator<_Value>,
            _Value,
            __hash_table<_Value, _Hash, equal_to<_Value>>,
        >: CallWithKey<_Value>,
        __hash_table<_Value, _Hash, equal_to<_Value>>: ConstructNode<_Value, _Value, _Value> + NodeInsertUnique<_Value>,
    {
        pair::<__hash_const_iterator<Ptr<__hash_node<_Value, _Value>>>, bool>::from_pair(
            self.__table.__emplace_unique::<_Value, _Value>(__x),
        )
    }

    #[inline]
    pub unsafe fn insert_2(
        &self,
        __x: Ptr<_Value>,
    ) -> pair<__hash_const_iterator<Ptr<__hash_node<_Value, _Value>>>, bool>
    where
        HashTableEmplaceUniqueClosure<
            _Value,
            _Hash,
            equal_to<_Value>,
            allocator<_Value>,
            _Value,
            __hash_table<_Value, _Hash, equal_to<_Value>>,
        >: CallWithKeyClassType<_Value>,
    {
        pair::<__hash_const_iterator<Ptr<__hash_node<_Value, _Value>>>, bool>::from_pair::<
            __hash_iterator<Ptr<__hash_node<_Value, _Value>>>,
        >(self.__table.__emplace_unique_4::<_Value, _Value>(__x))
    }

    #[inline]
    pub unsafe fn insert_3(
        &self,
        __x: Ptr<_Value>,
    ) -> pair<__hash_const_iterator<Ptr<__hash_node<_Value, _Value>>>, bool>
    where
        unique_ptr_2<__hash_node<_Value, _Value>, __hash_node_destructor<allocator<__hash_node<_Value, _Value>>>>:
            rt::Destroy,
        HashTableEmplaceUniqueClosure<
            _Value,
            _Hash,
            equal_to<_Value>,
            allocator<_Value>,
            _Value,
            __hash_table<_Value, _Hash, equal_to<_Value>>,
        >: CallWithKey<_Value>,
        __hash_table<_Value, _Hash, equal_to<_Value>>:
            ConstructNode<Ptr<_Value>, _Value, _Value> + NodeInsertUnique<_Value>,
    {
        pair::<__hash_const_iterator<Ptr<__hash_node<_Value, _Value>>>, bool>::from_pair(
            self.__table.__emplace_unique::<_Value, Ptr<_Value>>(__x),
        )
    }

    #[inline]
    pub unsafe fn insert_copy_3(
        &self,
        __x: Ptr<_Value>,
    ) -> pair<__hash_const_iterator<Ptr<__hash_node<_Value, _Value>>>, bool>
    where
        HashTableEmplaceUniqueClosure<
            _Value,
            _Hash,
            equal_to<_Value>,
            allocator<_Value>,
            Ptr<_Value>,
            __hash_table<_Value, _Hash, equal_to<_Value>>,
        >: CallWithKeyClassType<_Value>,
    {
        pair::<__hash_const_iterator<Ptr<__hash_node<_Value, _Value>>>, bool>::from_pair::<
            __hash_iterator<Ptr<__hash_node<_Value, _Value>>>,
        >(self.__table.__emplace_unique_4::<Ptr<_Value>, _Value>(__x))
    }

    #[inline]
    pub unsafe fn insert_copy_2(
        &self,
        __x: Ptr<_Value>,
    ) -> pair<__hash_const_iterator<Ptr<__hash_node<_Value, _Value>>>, bool>
    where
        unique_ptr_2<__hash_node<_Value, _Value>, __hash_node_destructor<allocator<__hash_node<_Value, _Value>>>>:
            rt::Destroy,
        HashTableEmplaceUniqueClosure<
            _Value,
            _Hash,
            equal_to<_Value>,
            allocator<_Value>,
            Ptr<_Value>,
            __hash_table<_Value, _Hash, equal_to<_Value>>,
        >: CallWithKey<_Value>,
        __hash_table<_Value, _Hash, equal_to<_Value>>:
            ConstructNode<Ptr<_Value>, _Value, Ptr<_Value>> + NodeInsertUnique<_Value>,
    {
        pair::<__hash_const_iterator<Ptr<__hash_node<_Value, _Value>>>, bool>::from_pair(
            self.__table.__emplace_unique::<Ptr<_Value>, Ptr<_Value>>(__x),
        )
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn insert_copy_4(
        &self,
        __x: Ptr<_Value>,
    ) -> pair<__hash_const_iterator<Ptr<__hash_node<_Value, _Value>>>, bool>
    where
        unique_ptr_2<__hash_node<_Value, _Value>, __hash_node_destructor<allocator<__hash_node<_Value, _Value>>>>:
            rt::Destroy,
        __hash_impl_2<_Value>: CallWithValue<_Value>,
        equal_to<_Value>: Call<_Value>,
        Ptr<_Value>: ConstructAtChunkSourceChunk<_Value, Ptr<_Value>, 0, 0, false>,
    {
        pair::<__hash_const_iterator<Ptr<__hash_node<_Value, _Value>>>, bool>::from_pair(
            self.__table.__emplace_unique_2(__x),
        )
    }

    #[inline]
    pub unsafe fn erase(
        &self,
        __p: __hash_const_iterator<Ptr<__hash_node<_Value, _Value>>>,
    ) -> __hash_const_iterator<Ptr<__hash_node<_Value, _Value>>>
    where
        unique_ptr_2<__hash_node<_Value, _Value>, __hash_node_destructor<allocator<__hash_node<_Value, _Value>>>>:
            rt::Destroy,
    {
        __hash_const_iterator::from___hash_node(self.__table.erase(__p))
    }

    #[inline]
    pub unsafe fn clear(&self) { self.__table.clear(); }

    #[inline]
    pub unsafe fn find(&self, __k: Ptr<_Value>) -> __hash_const_iterator<Ptr<__hash_node<_Value, _Value>>>
    where
        __hash_table<_Value, _Hash, equal_to<_Value>>: FindBasicBlock<_Value, _Value, _Value>,
    {
        <__hash_table<_Value, _Hash, equal_to<_Value>> as FindBasicBlock<_Value, _Value, _Value>>::find(
            &self.__table,
            __k,
        )
    }

    pub unsafe fn construct(&self, __il: initializer_list<_Value>)
    where
        Self: Insert<_Value, Ptr<_Value>>,
    {
        self.m().__table = <__hash_table<_Value, _Hash, equal_to<_Value>>>::new_2();
        <Self as Insert<_Value, Ptr<_Value>>>::insert(self, __il.begin(), __il.end());
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, _Hash: Copy, _Pred: Copy>
    unordered_set<Ptr<T>, _Hash, _Pred, ZoneAllocator<Ptr<T>>, HashTableZoneAllocator<Ptr<T>, _Hash, _Pred, Ptr<T>>>
{
    #[inline]
    pub unsafe fn size(&self) -> usize { self.__table.size() }

    #[inline]
    pub unsafe fn begin_mut(&self) -> __hash_const_iterator<Ptr<__hash_node<Ptr<T>, Ptr<T>>>> {
        __hash_const_iterator::from___hash_node(self.__table.begin_mut())
    }
}

impl<_Value: Copy, _Hash: Copy, _Alloc: Copy, T: Copy> unordered_set<_Value, _Hash, equal_to<_Value>, _Alloc, T> {
    #[inline]
    pub unsafe fn contains(&self, __k: Ptr<_Value>) -> bool
    where
        Self: FindStr<_Value> + End<_Value>,
    {
        ne_hash_const_iterator(<Self as FindStr<_Value>>::find(self, __k), <Self as End<_Value>>::end(self))
    }
}

impl rt::Destroy for UnorderedSetString {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetString) { UnorderedSetString::destroy_4(&*this) }
}

impl rt::Destroy for UnorderedSetUsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetUsize) { UnorderedSetUsize::destroy(&*this) }
}

impl<_Value: Copy, _Hash: Copy, _Pred: Copy> New
    for unordered_set<_Value, _Hash, _Pred, allocator<_Value>, __hash_table<_Value, _Hash, _Pred>>
{
    #[inline(always)]
    unsafe fn new() -> Self {
        unordered_set::<_Value, _Hash, _Pred, allocator<_Value>, __hash_table<_Value, _Hash, _Pred>>::new()
    }
}

impl<_Value: Copy, _Hash: Copy, _Pred: Copy> End<_Value>
    for unordered_set<_Value, _Hash, _Pred, allocator<_Value>, __hash_table<_Value, _Hash, _Pred>>
{
    #[inline(always)]
    unsafe fn end(&self) -> __hash_const_iterator<Ptr<__hash_node<_Value, _Value>>> {
        unordered_set::<_Value, _Hash, _Pred, allocator<_Value>, __hash_table<_Value, _Hash, _Pred>>::end(self)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedSetOpIndexZoneAllocator as End<OpIndex>: end(&self) -> __hash_const_iterator<Ptr<__hash_node<OpIndex, OpIndex>>> = Self::end);

pub trait Find<_Tp>: Sized {
    unsafe fn find(&self, __k: Ptr<_Tp>) -> __hash_iterator<Ptr<__hash_node<_Tp, _Tp>>>;
}

impl<_Value: Copy, _Hash: Copy> FindStr<_Value>
    for unordered_set<_Value, _Hash, equal_to<_Value>, allocator<_Value>, __hash_table<_Value, _Hash, equal_to<_Value>>>
where
    __hash_table<_Value, _Hash, equal_to<_Value>>: FindBasicBlock<_Value, _Value, _Value>,
{
    #[inline(always)]
    unsafe fn find(&self, __k: Ptr<_Value>) -> __hash_const_iterator<Ptr<__hash_node<_Value, _Value>>> {
        unordered_set::<_Value, _Hash, equal_to<_Value>, allocator<_Value>, __hash_table<_Value, _Hash, equal_to<_Value>>>::find(self, __k)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedSetOpIndexZoneAllocator as FindStr<OpIndex>: find(&self, __k: Ptr<OpIndex>) -> __hash_const_iterator<Ptr<__hash_node<OpIndex, OpIndex>>> = Self::find);

pub trait End<_Value>: Sized {
    unsafe fn end(&self) -> __hash_const_iterator<Ptr<__hash_node<_Value, _Value>>>;
}

pub trait FindStr<_Value>: Sized {
    unsafe fn find(&self, __k: Ptr<_Value>) -> __hash_const_iterator<Ptr<__hash_node<_Value, _Value>>>;
}

impl UnorderedSetUsize {
    pub unsafe fn construct_with_first(&self, __first: __wrap_iter<Ptr<usize>>, __last: __wrap_iter<Ptr<usize>>) {
        self.m().__table = HashTableUsizeUsize::new_2();
        self.insert_copy_with_last_usize_wrap_iter(__first, __last);
    }

    #[inline]
    pub unsafe fn insert_copy_with_last_usize_wrap_iter(
        &self,
        __first: __wrap_iter<Ptr<usize>>,
        __last: __wrap_iter<Ptr<usize>>,
    ) {
        while !eq_wrap_iter(__first, __last) {
            self.__table.__emplace_unique::<Ptr<usize>, usize>(__first.deref());
            __first.inc();
        }
    }
}

pub trait Insert<_Value, _InputIterator>: Sized {
    unsafe fn insert(&self, __first: _InputIterator, __last: _InputIterator);
}

#[cfg(feature = "unittests")]
rt::forward!(UnorderedSetUsize as Insert<usize, Ptr<usize>>: insert(&self, __first: Ptr<usize>, __last: Ptr<usize>) = Self::insert_copy_with_last_usize);
#[cfg(feature = "unittests")]
rt::forward!(UnorderedSetNodeType as Insert<NodeType, Ptr<NodeType>>: insert(&self, __first: Ptr<NodeType>, __last: Ptr<NodeType>) = Self::insert_copy_with_last_node_type);
