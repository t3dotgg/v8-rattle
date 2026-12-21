// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/set

use crate::lib::algorithm;
use crate::lib::algorithm::{UnwrapIterImplFalse, __equal_to, equal};
use crate::lib::functional::{LessVoid, less};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::reverse_iterator;
use crate::lib::map::EmplaceUniqueAstModuleRequest;
use crate::lib::memory::{
    CallWrapperTypeInfo, ConstructAtChunkSourceChunk, DestroyAt, allocator, allocator_traits, shared_ptr, unique_ptr_2,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tree::{
    ConstructFromTree, ConstructNode, Destroy, FindEqual, FindEqualAstRawString, FindEqualWithHintHeapObjectHeader,
    LowerUpperBoundUniqueImplAddressRegion, MoveAssign, TreeF32, TreeF64F64, TreeI16, TreeI32I32Allocator, TreeI64,
    TreeI8, TreeI8CharTraitsString, TreeI8CharTraitsStringView, TreeIsize, TreeU16, TreeU32U32Allocator, TreeU64,
    TreeU8, TreeUsizeUsize, TreeVoid, __tree, __tree_2, __tree_const_iterator, __tree_deleter, __tree_iterator,
    __tree_node, __tree_node_2, __tree_node_destructor, ne_tree_const_iterator,
};
use crate::lib::tuple::tuple_3;
use crate::lib::utility::{
    Call, CallWithValue, TryKeyExtractionImpl, __default_three_way_comparator, __priority_tag_1, pair,
};
use crate::src::base::address_region::{AddressRegion, StartAddressLess};
use crate::src::base::region_allocator::{AddressEndOrder, RegionAllocatorRegion, SizeAddressOrder};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{Allocate, New};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{Begin_2, Deref, End_2};
use rt::{Place as _, Ptr, Text as _};
use std::marker::PhantomData;
#[cfg(feature = "shell")]
use crate::lib::tree::TreeWorker;
#[cfg(feature = "shell")]
use crate::src::d8::d8::Worker;
#[cfg(feature = "testing")]
use crate::lib::tree::TreeUntypedFunctionMockerBase;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    Expectation, ExpectationLess, UntypedFunctionMockerBase,
};
#[cfg(feature = "torque_base")]
use crate::lib::tree::{
    TreeCppInclude, TreeItem, TreeSourceIdSourceId, TreeSourceIdTorqueMacro, TreeSourcePositionSourcePosition,
};
#[cfg(feature = "torque_base")]
use crate::src::torque::declarable::TorqueMacro;
#[cfg(feature = "torque_base")]
use crate::src::torque::earley_parser::Item;
#[cfg(feature = "torque_base")]
use crate::src::torque::global_context::CppInclude;
#[cfg(feature = "torque_base")]
use crate::src::torque::source_positions::{SourceId, SourcePosition};
#[cfg(feature = "torque_base")]
use crate::src::torque::types::{Type, TypeLess};
#[cfg(feature = "unittests")]
use crate::lib::tree::{
    TreeBasePage, TreeCopyAssignable, TreeI32, TreeI32I32RecyclingZoneAllocator, TreeMoveAssignable,
    TreeNodeNodeAllocator_2, TreeNormalPage, TreeNotAssignable, TreeOpIndexAllocator, TreeSmi,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::interpreter::source_position_matcher::PositionTableEntryComparer;
#[cfg(feature = "unittests")]
use crate::test_::unittests::zone::zone_vector_unittest::{CopyAssignable, MoveAssignable, NotAssignable};
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::prefilter::LengthThenLex;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::regexp::{RuneRange, RuneRangeLess};
#[cfg(feature = "v8")]
use crate::lib::tree::{
    TreeAccessorPair, TreeAstModuleRequest, TreeBasicBlockBasicBlock, TreeBlock, TreeCodeAssemblerVariableImpl,
    TreeElementsKind, TreeHeapObjectHeader, TreeI32ValueNode, TreeI32ZoneIntAllocator, TreeInlinedAllocation,
    TreeInstructionOperand_2, TreeJSInliningHeuristicCandidate, TreeMemoryChunk, TreeNativeModuleSharedPtr,
    TreeNodeNodeAllocator, TreeNodeNodeZoneAllocator, TreeOpIndexZoneAllocator, TreePropertyKey,
    TreeRpoNumberAllocator, TreeRpoNumberZoneAllocator, TreeSegmentedTableSegment, TreeSegmentedTableSegment_2,
    TreeSegmentedTableSegment_3, TreeSegmentedTableSegment_4, TreeSourceTextModule, TreeStoreOp, TreeString16,
    TreeU32U32ZoneAllocator, TreeValueNode, TreeVariable,
};
#[cfg(feature = "v8")]
use crate::src::ast::modules::{AstModuleRequest, ModuleRequestComparer};
#[cfg(feature = "v8")]
use crate::src::ast::variables::Variable;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::{InstructionOperand, RpoNumber};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator_verifier::OperandAsKeyLess;
#[cfg(feature = "v8")]
use crate::src::compiler::code_assembler::{CodeAssemblerVariableImpl, ImplComparator};
#[cfg(feature = "v8")]
use crate::src::compiler::js_inlining_heuristic::{CandidateCompare, JSInliningHeuristicCandidate};
#[cfg(feature = "v8")]
use crate::src::compiler::node::Node;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::graph::Block;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::OpIndex;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::loop_finder::BlockCmp;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::StoreOp;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_revec_reducer::{StoreInfoCompare, StoreLoadInfo};
#[cfg(feature = "v8")]
use crate::src::handles::handles::Handle_2;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::marking_worklists::WeakCallbackItem;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::remembered_set::OldToNewRememberedSetStruct;
#[cfg(feature = "v8")]
use crate::src::heap::memory_chunk::MemoryChunk;
#[cfg(feature = "v8")]
use crate::src::inspector::string_16::String16;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_basic_block::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{InlinedAllocation, PropertyKey, ValueNode};
#[cfg(feature = "v8")]
use crate::src::objects::elements_kind::ElementsKind;
#[cfg(feature = "v8")]
use crate::src::objects::source_text_module::{AsyncEvaluationOrdinalCompare, SourceTextModule};
#[cfg(feature = "v8")]
use crate::src::objects::struct_::AccessorPair;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::Tagged;
#[cfg(feature = "v8")]
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::external_pointer_table::ExternalPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::js_dispatch_table::JSDispatchEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::segmented_table::SegmentedTableSegment;
#[cfg(feature = "v8")]
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_manager::NativeModule;
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::{ZoneAllocator, ZoneIntAllocator};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::ConstructAtItem;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::source_position_table::PositionTableEntry;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::backend::instruction::CompareOperandModuloType;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::persistent_map::IterationOrder;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::cppgc_internal::heap_page::BasePage;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::heap::StrongRootAllocatorUsize;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::normal_page::NormalPage;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::tagged::TaggedSmi;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::regexp::regexp_nodes;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::zone::zone_allocator::RecyclingZoneAllocator;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::test_::unittests::compiler::persistent_unittest::PersistentMapTestIterationOrderTestTestBodyBadHash;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set<_Key, _Compare, _Allocator, T> {
    pub __tree: T,
    pub _of: PhantomData<(_Key, _Compare, _Allocator)>,
}

pub type SetU16 = set<u16, less<u16>, allocator<u16>, TreeU16>;

#[cfg(feature = "unittests")]
pub type SetCopyAssignable =
    set<Ptr<CopyAssignable>, less<Ptr<CopyAssignable>>, allocator<Ptr<CopyAssignable>>, TreeCopyAssignable>;

#[cfg(feature = "v8")]
pub type SetMemoryChunk = set<Ptr<MemoryChunk>, less<Ptr<MemoryChunk>>, allocator<Ptr<MemoryChunk>>, TreeMemoryChunk>;

#[cfg(feature = "unittests")]
pub type SetMoveAssignable =
    set<Ptr<MoveAssignable>, less<Ptr<MoveAssignable>>, allocator<Ptr<MoveAssignable>>, TreeMoveAssignable>;

#[cfg(feature = "unittests")]
pub type SetNotAssignable =
    set<Ptr<NotAssignable>, less<Ptr<NotAssignable>>, allocator<Ptr<NotAssignable>>, TreeNotAssignable>;

#[cfg(feature = "v8")]
pub type SetAstModuleRequest =
    set<Ptr<AstModuleRequest>, ModuleRequestComparer, ZoneAllocator<Ptr<AstModuleRequest>>, TreeAstModuleRequest>;

#[cfg(feature = "v8")]
pub type SetBlock = set<Ptr<Block>, BlockCmp, ZoneAllocator<Ptr<Block>>, TreeBlock>;

#[cfg(feature = "torque_base")]
pub type SetItem = set<Ptr<Item>, less<Ptr<Item>>, allocator<Ptr<Item>>, TreeItem>;

#[cfg(feature = "torque_base")]
pub type SetType = set<Ptr<Type>, TypeLess, allocator<Ptr<Type>>, __tree<Ptr<Type>, TypeLess, allocator<Ptr<Type>>>>;

#[cfg(feature = "unittests")]
pub type SetBasePage = set<Ptr<BasePage>, less<Ptr<BasePage>>, allocator<Ptr<BasePage>>, TreeBasePage>;

#[cfg(feature = "v8")]
pub type SetHeapObjectHeader =
    set<Ptr<HeapObjectHeader>, less<Ptr<HeapObjectHeader>>, allocator<Ptr<HeapObjectHeader>>, TreeHeapObjectHeader>;

#[cfg(feature = "v8")]
pub type SetWeakCallbackItem = set<
    WeakCallbackItem,
    OldToNewRememberedSetStruct,
    allocator<WeakCallbackItem>,
    __tree<WeakCallbackItem, OldToNewRememberedSetStruct, allocator<WeakCallbackItem>>,
>;

pub type SetF64 = set<f64, less<f64>, allocator<f64>, TreeF64F64>;

pub type SetF32 = set<f32, less<f32>, allocator<f32>, TreeF32>;

pub type SetI32AllocatorI32 = set<i32, less<i32>, allocator<i32>, TreeI32I32Allocator>;

#[cfg(feature = "unittests")]
pub type SetI32RecyclingZoneAllocator =
    set<i32, less<i32>, RecyclingZoneAllocator<i32>, TreeI32I32RecyclingZoneAllocator>;

#[cfg(feature = "v8")]
pub type SetZoneIntAllocator = set<i32, less<i32>, ZoneIntAllocator, TreeI32ZoneIntAllocator>;

#[cfg(feature = "unittests")]
pub type SetI32AllocatorIterationOrder =
    set<i32, IterationOrder<i32, i32, PersistentMapTestIterationOrderTestTestBodyBadHash>, allocator<i32>, TreeI32>;

pub type SetI64 = set<i64, less<i64>, allocator<i64>, TreeI64>;

pub type SetIsize = set<isize, less<isize>, allocator<isize>, TreeIsize>;

#[cfg(feature = "unittests")]
pub type RuneRangeSet =
    set<RuneRange, RuneRangeLess, allocator<RuneRange>, __tree<RuneRange, RuneRangeLess, allocator<RuneRange>>>;

pub type SetI16 = set<i16, less<i16>, allocator<i16>, TreeI16>;

pub type SetI8 = set<i8, less<i8>, allocator<i8>, TreeI8>;

#[cfg(feature = "torque_base")]
pub type SetTorqueMacro = set<
    pair<Ptr<TorqueMacro>, SourceId>,
    less<pair<Ptr<TorqueMacro>, SourceId>>,
    allocator<pair<Ptr<TorqueMacro>, SourceId>>,
    TreeSourceIdTorqueMacro,
>;

#[cfg(feature = "shell")]
pub type SetWorker = set<shared_ptr<Worker>, less<shared_ptr<Worker>>, allocator<shared_ptr<Worker>>, TreeWorker>;

#[cfg(feature = "v8")]
pub type SetNativeModule = set<
    shared_ptr<NativeModule>,
    less<shared_ptr<NativeModule>>,
    allocator<shared_ptr<NativeModule>>,
    TreeNativeModuleSharedPtr,
>;

#[cfg(feature = "unittests")]
pub type SetStringLengthThenLex =
    set<string, LengthThenLex, allocator<string>, __tree<string, LengthThenLex, allocator<string>>>;

pub type SetStringString = set<string, less<string>, allocator<string>, TreeI8CharTraitsString>;

pub type SetStringVoid = set<string, LessVoid, allocator<string>, __tree<string, LessVoid, allocator<string>>>;

pub type SetStringView = set<string_view, less<string_view>, allocator<string_view>, TreeI8CharTraitsStringView>;

#[cfg(feature = "v8")]
pub type SetValueNodeTuple = set<
    tuple_3<Ptr<ValueNode>>,
    less<tuple_3<Ptr<ValueNode>>>,
    ZoneAllocator<tuple_3<Ptr<ValueNode>>>,
    TreeI32ValueNode,
>;

#[cfg(feature = "testing")]
pub type SetExpectation = set<
    Expectation,
    ExpectationLess,
    allocator<Expectation>,
    __tree<Expectation, ExpectationLess, allocator<Expectation>>,
>;

#[cfg(feature = "testing")]
pub type SetUntypedFunctionMockerBase = set<
    Ptr<UntypedFunctionMockerBase>,
    less<Ptr<UntypedFunctionMockerBase>>,
    allocator<Ptr<UntypedFunctionMockerBase>>,
    TreeUntypedFunctionMockerBase,
>;

pub type SetU8 = set<u8, less<u8>, allocator<u8>, TreeU8>;

pub type SetU32Allocator = set<u32, less<u32>, allocator<u32>, TreeU32U32Allocator>;

#[cfg(feature = "v8")]
pub type SetU32ZoneAllocator = set<u32, less<u32>, ZoneAllocator<u32>, TreeU32U32ZoneAllocator>;

pub type SetU64 = set<u64, less<u64>, allocator<u64>, TreeU64>;

pub type SetUsizeAllocator = set<usize, less<usize>, allocator<usize>, TreeUsizeUsize>;

#[cfg(feature = "unittests")]
pub type SetUsizeStrongRootAllocator =
    set<usize, less<usize>, StrongRootAllocatorUsize, __tree<usize, less<usize>, StrongRootAllocatorUsize>>;

pub type SetAddressRegion = set<
    AddressRegion,
    StartAddressLess,
    allocator<AddressRegion>,
    __tree<AddressRegion, StartAddressLess, allocator<AddressRegion>>,
>;

pub type SetRegionAllocatorRegionAddressEndOrder = set<
    Ptr<RegionAllocatorRegion>,
    AddressEndOrder,
    allocator<Ptr<RegionAllocatorRegion>>,
    __tree<Ptr<RegionAllocatorRegion>, AddressEndOrder, allocator<Ptr<RegionAllocatorRegion>>>,
>;

pub type SetRegionAllocatorRegionSizeAddressOrder = set<
    Ptr<RegionAllocatorRegion>,
    SizeAddressOrder,
    allocator<Ptr<RegionAllocatorRegion>>,
    __tree<Ptr<RegionAllocatorRegion>, SizeAddressOrder, allocator<Ptr<RegionAllocatorRegion>>>,
>;

#[cfg(feature = "v8")]
pub type SetElementsKind = set<ElementsKind, less<ElementsKind>, allocator<ElementsKind>, TreeElementsKind>;

#[cfg(feature = "v8")]
pub type SetSourceTextModule = set<
    Handle_2<SourceTextModule>,
    AsyncEvaluationOrdinalCompare,
    ZoneAllocator<Handle_2<SourceTextModule>>,
    TreeSourceTextModule,
>;

#[cfg(feature = "unittests")]
pub type SetNormalPage = set<Ptr<NormalPage>, less<Ptr<NormalPage>>, allocator<Ptr<NormalPage>>, TreeNormalPage>;

#[cfg(feature = "unittests")]
pub type SetPositionTableEntry = set<
    PositionTableEntry,
    PositionTableEntryComparer,
    allocator<PositionTableEntry>,
    __tree<PositionTableEntry, PositionTableEntryComparer, allocator<PositionTableEntry>>,
>;

#[cfg(feature = "v8")]
pub type SetSegmentedTableSegment = set<
    SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>,
    less<SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>>,
    allocator<SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>>,
    TreeSegmentedTableSegment,
>;

#[cfg(feature = "v8")]
pub type SetSegmentedTableSegment_2 = set<
    SegmentedTableSegment<ExternalPointerTableEntry, 536870912>,
    less<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>>,
    allocator<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>>,
    TreeSegmentedTableSegment_2,
>;

#[cfg(feature = "v8")]
pub type SetSegmentedTableSegment_3 = set<
    SegmentedTableSegment<JSDispatchEntry, 536870912>,
    less<SegmentedTableSegment<JSDispatchEntry, 536870912>>,
    allocator<SegmentedTableSegment<JSDispatchEntry, 536870912>>,
    TreeSegmentedTableSegment_3,
>;

#[cfg(feature = "v8")]
pub type SetSegmentedTableSegment_4 = set<
    SegmentedTableSegment<TrustedPointerTableEntry, 67108864>,
    less<SegmentedTableSegment<TrustedPointerTableEntry, 67108864>>,
    allocator<SegmentedTableSegment<TrustedPointerTableEntry, 67108864>>,
    TreeSegmentedTableSegment_4,
>;

#[cfg(feature = "v8")]
pub type SetAccessorPair =
    set<Tagged<AccessorPair>, less<Tagged<AccessorPair>>, allocator<Tagged<AccessorPair>>, TreeAccessorPair>;

#[cfg(feature = "unittests")]
pub type SetSmi = set<TaggedSmi, less<TaggedSmi>, allocator<TaggedSmi>, TreeSmi>;

#[cfg(feature = "v8")]
pub type SetVariable = set<Ptr<Variable>, less<Ptr<Variable>>, allocator<Ptr<Variable>>, TreeVariable>;

#[cfg(feature = "v8")]
pub type SetCodeAssemblerVariableImpl = set<
    Ptr<CodeAssemblerVariableImpl>,
    ImplComparator,
    ZoneAllocator<Ptr<CodeAssemblerVariableImpl>>,
    TreeCodeAssemblerVariableImpl,
>;

#[cfg(feature = "unittests")]
pub type SetInstructionOperandAllocator = set<
    InstructionOperand,
    CompareOperandModuloType,
    allocator<InstructionOperand>,
    __tree<InstructionOperand, CompareOperandModuloType, allocator<InstructionOperand>>,
>;

#[cfg(feature = "v8")]
pub type SetInstructionOperandZoneAllocator =
    set<InstructionOperand, OperandAsKeyLess, ZoneAllocator<InstructionOperand>, TreeInstructionOperand_2>;

#[cfg(feature = "v8")]
pub type SetJSInliningHeuristicCandidate = set<
    JSInliningHeuristicCandidate,
    CandidateCompare,
    ZoneAllocator<JSInliningHeuristicCandidate>,
    TreeJSInliningHeuristicCandidate,
>;

#[cfg(feature = "v8")]
pub type SetNodeAllocator = set<Ptr<Node>, less<Ptr<Node>>, allocator<Ptr<Node>>, TreeNodeNodeAllocator>;

#[cfg(feature = "v8")]
pub type SetNodeZoneAllocator = set<Ptr<Node>, less<Ptr<Node>>, ZoneAllocator<Ptr<Node>>, TreeNodeNodeZoneAllocator>;

#[cfg(feature = "v8")]
pub type SetRpoNumberAllocator = set<RpoNumber, less<RpoNumber>, allocator<RpoNumber>, TreeRpoNumberAllocator>;

#[cfg(feature = "v8")]
pub type SetRpoNumberZoneAllocator =
    set<RpoNumber, less<RpoNumber>, ZoneAllocator<RpoNumber>, TreeRpoNumberZoneAllocator>;

#[cfg(feature = "unittests")]
pub type SetOpIndexAllocator = set<OpIndex, less<OpIndex>, allocator<OpIndex>, TreeOpIndexAllocator>;

#[cfg(feature = "v8")]
pub type SetOpIndexZoneAllocator = set<OpIndex, less<OpIndex>, ZoneAllocator<OpIndex>, TreeOpIndexZoneAllocator>;

#[cfg(feature = "v8")]
pub type SetStoreOp = set<StoreLoadInfo<StoreOp>, StoreInfoCompare, ZoneAllocator<StoreLoadInfo<StoreOp>>, TreeStoreOp>;

#[cfg(feature = "v8")]
pub type SetBasicBlock =
    set<Ptr<BasicBlock>, less<Ptr<BasicBlock>>, allocator<Ptr<BasicBlock>>, TreeBasicBlockBasicBlock>;

#[cfg(feature = "v8")]
pub type SetInlinedAllocation = set<
    Ptr<InlinedAllocation>,
    less<Ptr<InlinedAllocation>>,
    ZoneAllocator<Ptr<InlinedAllocation>>,
    TreeInlinedAllocation,
>;

#[cfg(feature = "v8")]
pub type SetPropertyKey = set<PropertyKey, less<PropertyKey>, ZoneAllocator<PropertyKey>, TreePropertyKey>;

#[cfg(feature = "v8")]
pub type SetValueNodeZoneAllocator =
    set<Ptr<ValueNode>, less<Ptr<ValueNode>>, ZoneAllocator<Ptr<ValueNode>>, TreeValueNode>;

#[cfg(feature = "unittests")]
pub type SetNodeAllocator_2 = set<
    Ptr<regexp_nodes::Node>,
    less<Ptr<regexp_nodes::Node>>,
    allocator<Ptr<regexp_nodes::Node>>,
    TreeNodeNodeAllocator_2,
>;

#[cfg(feature = "torque_base")]
pub type SetCppInclude = set<CppInclude, less<CppInclude>, allocator<CppInclude>, TreeCppInclude>;

#[cfg(feature = "torque_base")]
pub type SetSourceId = set<SourceId, less<SourceId>, allocator<SourceId>, TreeSourceIdSourceId>;

#[cfg(feature = "torque_base")]
pub type SetSourcePosition =
    set<SourcePosition, less<SourcePosition>, allocator<SourcePosition>, TreeSourcePositionSourcePosition>;

#[cfg(feature = "v8")]
pub type SetString16 = set<String16, less<String16>, allocator<String16>, TreeString16>;

pub type SetVoid = set<Ptr<rt::c_void>, less<Ptr<rt::c_void>>, allocator<Ptr<rt::c_void>>, TreeVoid>;

impl<_Key: Copy, _Compare: Copy> set<_Key, _Compare, allocator<_Key>, __tree<_Key, _Compare, allocator<_Key>>> {
    #[inline]
    pub unsafe fn construct(&self) { self.__tree.construct(rt::zeroed::<_Compare>()); }

    #[inline]
    pub unsafe fn construct_move(&self, __s: Ptr<Self>) { self.__tree.construct_move(__s.__tree.p()); }

    #[inline]
    pub unsafe fn construct_with_il(&self, __il: initializer_list<_Key>, __comp: _Compare)
    where
        __tree<_Key, _Compare, allocator<_Key>>: InsertRangeUnique<Ptr<_Key>>,
    {
        self.__tree.construct(__comp);
        self.insert_copy_with_last::<Ptr<_Key>>(__il.begin(), __il.end());
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn construct_with_il_initializer_list(&self, __il: initializer_list<_Key>, __comp: _Compare)
    where
        __tree<_Key, _Compare, allocator<_Key>>: InsertRangeUnique<Ptr<_Key>>,
    {
        self.__tree.construct(__comp);

        self.insert_copy_with_last::<Ptr<_Key>>(__il.begin(), __il.end());
    }

    #[inline]
    pub unsafe fn assign_move(&self, __s: Ptr<Self>) -> Ptr<Self>
    where
        __tree<_Key, _Compare, allocator<_Key>>: MoveAssign<()>,
    {
        self.__tree.assign_move::<()>(__s.__tree.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy_2(&self) { self.__tree.destroy_2::<__tree_node_2<_Key>>(); }

    #[inline]
    pub unsafe fn destroy(&self) { self.__tree.destroy_3::<_Key, allocator<__tree_node<_Key, _Key>>>(); }

    #[inline]
    pub unsafe fn destroy_5(&self) { self.__tree.destroy_4(); }

    #[inline]
    pub unsafe fn destroy_3(&self)
    where
        Ptr<_Key>: DestroyAt<()>,
    {
        self.__tree.destroy_2::<__tree_node<_Key, _Key>>();
    }

    #[inline]
    pub unsafe fn begin_mut_2(&self) -> __tree_const_iterator<_Key, Ptr<__tree_node_2<_Key>>> {
        __tree_const_iterator::from___tree_iterator(self.__tree.begin_mut::<__tree_node_2<_Key>>())
    }

    #[inline]
    pub unsafe fn begin_mut(&self) -> __tree_const_iterator<_Key, Ptr<__tree_node<_Key, _Key>>> {
        __tree_const_iterator::from___tree_iterator(self.__tree.begin_mut::<__tree_node<_Key, _Key>>())
    }

    #[inline]
    pub unsafe fn begin(&self) -> __tree_const_iterator<_Key, Ptr<__tree_node<_Key, _Key>>> {
        self.__tree.begin::<__tree_node<_Key, _Key>>()
    }

    #[inline]
    pub unsafe fn end_mut_2(&self) -> __tree_const_iterator<_Key, Ptr<__tree_node_2<_Key>>> {
        __tree_const_iterator::from___tree_iterator(self.__tree.end_mut::<__tree_node_2<_Key>>())
    }

    #[inline]
    pub unsafe fn end_mut(&self) -> __tree_const_iterator<_Key, Ptr<__tree_node<_Key, _Key>>> {
        __tree_const_iterator::from___tree_iterator(self.__tree.end_mut::<__tree_node<_Key, _Key>>())
    }

    #[inline]
    pub unsafe fn end(&self) -> __tree_const_iterator<_Key, Ptr<__tree_node<_Key, _Key>>> {
        self.__tree.end::<__tree_node<_Key, _Key>>()
    }

    #[inline]
    pub unsafe fn empty(&self) -> bool { self.__tree.size() == 0 }

    #[inline]
    pub unsafe fn size(&self) -> usize { self.__tree.size() }

    #[inline]
    pub unsafe fn insert_copy_2(
        &self,
        __v: Ptr<_Key>,
    ) -> pair<__tree_const_iterator<_Key, Ptr<__tree_node<_Key, _Key>>>, bool>
    where
        unique_ptr_2<__tree_node<_Key, _Key>, __tree_node_destructor<allocator<__tree_node<_Key, _Key>>>>: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImpl<
                _Key,
                _Key,
                _Key,
                __tree_node<_Key, _Key>,
                _Key,
                pair<__tree_iterator<_Key, Ptr<__tree_node<_Key, _Key>>>, bool>,
                Ptr<_Key>,
            >,
        __tree<_Key, _Compare, allocator<_Key>>: FindEqual<_Key>
            + ConstructNode<
                _Key,
                unique_ptr_2<__tree_node<_Key, _Key>, __tree_node_destructor<allocator<__tree_node<_Key, _Key>>>>,
                Ptr<_Key>,
            >,
    {
        pair::<__tree_const_iterator<_Key, Ptr<__tree_node<_Key, _Key>>>, bool>::from_pair(
            self.__tree.__emplace_unique_6::<Ptr<_Key>, _Key, _Key, allocator<__tree_node<_Key, _Key>>>(__v),
        )
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn insert_copy_5<T: Copy>(&self, __v: Ptr<_Key>) -> pair<__tree_const_iterator<_Key, Ptr<T>>, bool>
    where
        unique_ptr_2<T, __tree_node_destructor<allocator<T>>>: rt::Destroy,
        __tree<_Key, _Compare, allocator<_Key>>: FindEqual<_Key>,
        Ptr<T>: ConstructAtItem<allocator<T>, _Key, Ptr<allocator<T>>, Ptr<_Key>>,
    {
        pair::<__tree_const_iterator<_Key, Ptr<T>>, bool>::from_pair::<__tree_iterator<_Key, Ptr<T>>>(
            self.__tree.__emplace_unique_7::<Ptr<_Key>, T>(__v),
        )
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn insert_copy(
        &self,
        __v: Ptr<_Key>,
    ) -> pair<__tree_const_iterator<_Key, Ptr<__tree_node_2<_Key>>>, bool>
    where
        unique_ptr_2<__tree_node_2<_Key>, __tree_node_destructor<allocator<__tree_node_2<_Key>>>>: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImpl<
                _Key,
                _Key,
                _Key,
                __tree_node_2<_Key>,
                _Key,
                pair<__tree_iterator<_Key, Ptr<__tree_node_2<_Key>>>, bool>,
                Ptr<_Key>,
            >,
        __tree<_Key, _Compare, allocator<_Key>>: FindEqual<_Key>
            + ConstructNode<
                _Key,
                unique_ptr_2<__tree_node_2<_Key>, __tree_node_destructor<allocator<__tree_node_2<_Key>>>>,
                Ptr<_Key>,
            >,
    {
        pair::<__tree_const_iterator<_Key, Ptr<__tree_node_2<_Key>>>, bool>::from_pair(
            self.__tree.__emplace_unique_5::<Ptr<_Key>, _Key>(__v),
        )
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn insert_copy_3(
        &self,
        __v: Ptr<_Key>,
    ) -> pair<__tree_const_iterator<_Key, Ptr<__tree_node<_Key, _Key>>>, bool>
    where
        unique_ptr_2<__tree_node<_Key, _Key>, __tree_node_destructor<allocator<__tree_node<_Key, _Key>>>>: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImpl<
                _Key,
                _Key,
                _Key,
                __tree_node<_Key, _Key>,
                Ptr<_Key>,
                pair<__tree_iterator<_Key, Ptr<__tree_node<_Key, _Key>>>, bool>,
                Ptr<_Key>,
            >,
        __tree<_Key, _Compare, allocator<_Key>>: FindEqual<_Key>
            + ConstructNode<
                Ptr<_Key>,
                unique_ptr_2<__tree_node<_Key, _Key>, __tree_node_destructor<allocator<__tree_node<_Key, _Key>>>>,
                Ptr<_Key>,
            >,
    {
        pair::<__tree_const_iterator<_Key, Ptr<__tree_node<_Key, _Key>>>, bool>::from_pair(
            self.__tree.__emplace_unique::<Ptr<_Key>, _Key>(__v),
        )
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn insert_tree_const_iterator_copy(
        &self,
        __p: __tree_const_iterator<_Key, Ptr<__tree_node<_Key, _Key>>>,
        __v: Ptr<_Key>,
    ) -> __tree_const_iterator<_Key, Ptr<__tree_node<_Key, _Key>>>
    where
        unique_ptr_2<__tree_node<_Key, _Key>, __tree_node_destructor<allocator<__tree_node<_Key, _Key>>>>: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImpl<
                _Key,
                _Key,
                _Key,
                __tree_node<_Key, _Key>,
                _Key,
                pair<__tree_iterator<_Key, Ptr<__tree_node<_Key, _Key>>>, bool>,
                Ptr<_Key>,
            >,
        __tree<_Key, _Compare, allocator<_Key>>: FindEqualWithHintHeapObjectHeader<_Key>,
        Ptr<_Key>: ConstructAtChunkSourceChunk<_Key, Ptr<_Key>, 0, 0, false>,
    {
        __tree_const_iterator::from___tree_iterator(self.__tree.__emplace_hint_unique::<Ptr<_Key>>(__p, __v).first)
    }

    #[inline]
    pub unsafe fn insert_copy_with_last<_InputIterator: Copy>(&self, __first: _InputIterator, __last: _InputIterator)
    where
        __tree<_Key, _Compare, allocator<_Key>>: InsertRangeUnique<_InputIterator>,
    {
        <__tree<_Key, _Compare, allocator<_Key>> as InsertRangeUnique<_InputIterator>>::__insert_range_unique(
            &self.__tree,
            __first,
            __last,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn insert(&self, __v: Ptr<_Key>) -> pair<__tree_const_iterator<_Key, Ptr<__tree_node_2<_Key>>>, bool>
    where
        unique_ptr_2<__tree_node_2<_Key>, __tree_node_destructor<allocator<__tree_node_2<_Key>>>>: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImpl<
                _Key,
                _Key,
                _Key,
                __tree_node_2<_Key>,
                _Key,
                pair<__tree_iterator<_Key, Ptr<__tree_node_2<_Key>>>, bool>,
                _Key,
            >,
        __tree<_Key, _Compare, allocator<_Key>>: FindEqual<_Key>
            + ConstructNode<
                _Key,
                unique_ptr_2<__tree_node_2<_Key>, __tree_node_destructor<allocator<__tree_node_2<_Key>>>>,
                _Key,
            >,
    {
        pair::<__tree_const_iterator<_Key, Ptr<__tree_node_2<_Key>>>, bool>::from_pair(
            self.__tree.__emplace_unique_5::<_Key, _Key>(__v),
        )
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn insert_move_3<T: Copy>(&self, __v: Ptr<_Key>) -> pair<__tree_const_iterator<_Key, Ptr<T>>, bool>
    where
        unique_ptr_2<T, __tree_node_destructor<allocator<T>>>: rt::Destroy,
        __tree<_Key, _Compare, allocator<_Key>>: FindEqual<_Key>,
        Ptr<T>: ConstructAtItem<allocator<T>, _Key, Ptr<allocator<T>>, _Key>,
    {
        pair::<__tree_const_iterator<_Key, Ptr<T>>, bool>::from_pair::<__tree_iterator<_Key, Ptr<T>>>(
            self.__tree.__emplace_unique_7::<_Key, T>(__v),
        )
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn insert_move_2(
        &self,
        __v: Ptr<_Key>,
    ) -> pair<__tree_const_iterator<_Key, Ptr<__tree_node<_Key, _Key>>>, bool>
    where
        unique_ptr_2<__tree_node<_Key, _Key>, __tree_node_destructor<allocator<__tree_node<_Key, _Key>>>>: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImpl<
                _Key,
                _Key,
                _Key,
                __tree_node<_Key, _Key>,
                Ptr<_Key>,
                pair<__tree_iterator<_Key, Ptr<__tree_node<_Key, _Key>>>, bool>,
                _Key,
            >,
        __tree<_Key, _Compare, allocator<_Key>>: FindEqual<_Key>
            + ConstructNode<
                Ptr<_Key>,
                unique_ptr_2<__tree_node<_Key, _Key>, __tree_node_destructor<allocator<__tree_node<_Key, _Key>>>>,
                _Key,
            >,
    {
        pair::<__tree_const_iterator<_Key, Ptr<__tree_node<_Key, _Key>>>, bool>::from_pair(
            self.__tree.__emplace_unique::<_Key, _Key>(__v),
        )
    }

    #[inline]
    pub unsafe fn insert_tree_const_iterator<T: Copy>(
        &self,
        __p: __tree_const_iterator<_Key, Ptr<T>>,
        __v: Ptr<_Key>,
    ) -> __tree_const_iterator<_Key, Ptr<T>>
    where
        __tree<_Key, _Compare, allocator<_Key>>: EmplaceHintUnique<_Key, T, _Key>,
    {
        __tree_const_iterator::from___tree_iterator(
            <__tree<_Key, _Compare, allocator<_Key>> as EmplaceHintUnique<_Key, T, _Key>>::__emplace_hint_unique(
                &self.__tree,
                __p,
                __v,
            )
            .first,
        )
    }

    #[inline]
    pub unsafe fn erase<T: Copy>(
        &self,
        __p: __tree_const_iterator<_Key, Ptr<T>>,
    ) -> __tree_const_iterator<_Key, Ptr<T>> {
        __tree_const_iterator::from___tree_iterator(self.__tree.erase::<_, allocator<T>>(__p))
    }

    #[inline]
    pub unsafe fn clear_2(&self) { self.__tree.clear_2(); }

    #[inline]
    pub unsafe fn clear<T: Copy>(&self)
    where
        __tree_deleter<_Key, _Compare, allocator<_Key>, allocator<T>>: CallWrapperTypeInfo<T>,
    {
        self.__tree.clear::<T>();
    }

    /// set operations:
    #[inline]
    pub unsafe fn find_mut_2(&self, __k: Ptr<_Key>) -> __tree_const_iterator<_Key, Ptr<__tree_node_2<_Key>>>
    where
        __tree<_Key, _Compare, allocator<_Key>>: FindEqual<_Key>,
    {
        __tree_const_iterator::from___tree_iterator(self.__tree.find_mut::<_Key, __tree_node_2<_Key>>(__k))
    }

    #[inline]
    pub unsafe fn find_mut(&self, __k: Ptr<_Key>) -> __tree_const_iterator<_Key, Ptr<__tree_node<_Key, _Key>>>
    where
        __tree<_Key, _Compare, allocator<_Key>>: FindEqual<_Key>,
    {
        __tree_const_iterator::from___tree_iterator(self.__tree.find_mut::<_Key, __tree_node<_Key, _Key>>(__k))
    }

    #[inline]
    pub unsafe fn lower_bound(&self, __k: Ptr<_Key>) -> __tree_const_iterator<_Key, Ptr<__tree_node<_Key, _Key>>>
    where
        __tree<_Key, _Compare, allocator<_Key>>: LowerUpperBoundUniqueImplAddressRegion<_Key>,
    {
        __tree_const_iterator::from___tree_iterator(self.__tree.__lower_bound_unique::<_Key, _Key>(__k))
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, _Compare: Copy, T: Copy>
    set<_Key, _Compare, ZoneAllocator<_Key>, __tree_2<_Key, _Compare, ZoneAllocator<_Key>, ZoneAllocator<T>>>
{
    #[inline]
    pub unsafe fn construct_with_comp_comp(&self, __comp: _Compare, __a: ZoneAllocator<_Key>) {
        self.__tree.construct_with_value(__comp, __a);
    }

    #[inline]
    pub unsafe fn insert(&self, __v: Ptr<_Key>) -> pair<__tree_const_iterator<_Key, Ptr<T>>, bool>
    where
        __tree_2<_Key, _Compare, ZoneAllocator<_Key>, ZoneAllocator<T>>:
            EmplaceUniqueAstModuleRequest<_Key, _Key, T, _Key, _Key>,
    {
        pair::<__tree_const_iterator<_Key, Ptr<T>>, bool>::from_pair(<__tree_2<
            _Key,
            _Compare,
            ZoneAllocator<_Key>,
            ZoneAllocator<T>,
        > as EmplaceUniqueAstModuleRequest<
            _Key,
            _Key,
            T,
            _Key,
            _Key,
        >>::__emplace_unique(&self.__tree, __v))
    }

    #[inline]
    pub unsafe fn erase_value(&self, __k: Ptr<_Key>) -> usize
    where
        __tree_2<_Key, _Compare, ZoneAllocator<_Key>, ZoneAllocator<T>>: FindEqualAstRawString<_Key>,
    {
        self.__tree.__erase_unique::<_Key>(__k)
    }

    #[inline]
    pub unsafe fn find_mut(&self, __k: Ptr<_Key>) -> __tree_const_iterator<_Key, Ptr<T>>
    where
        __tree_2<_Key, _Compare, ZoneAllocator<_Key>, ZoneAllocator<T>>: FindEqualAstRawString<_Key>,
    {
        __tree_const_iterator::from___tree_iterator(self.__tree.find_mut::<_Key>(__k))
    }
}

impl<_Key: Copy> set<_Key, less<_Key>, allocator<_Key>, __tree<_Key, less<_Key>, allocator<_Key>>> {
    #[inline]
    pub unsafe fn construct_copy(&self, __s: Ptr<Self>)
    where
        __tree<_Key, less<_Key>, allocator<_Key>>: ConstructFromTree<
                __tree_node_2<_Key>,
                _Key,
                unique_ptr_2<__tree_node_2<_Key>, __tree_node_destructor<allocator<__tree_node_2<_Key>>>>,
            > + ConstructNode<
                _Key,
                unique_ptr_2<__tree_node_2<_Key>, __tree_node_destructor<allocator<__tree_node_2<_Key>>>>,
                Ptr<_Key>,
            >,
    {
        self.__tree.construct_copy::<_Key>(__s.__tree.p());
    }

    #[inline]
    pub unsafe fn destroy_4(&self)
    where
        Ptr<_Key>: DestroyAt<()>,
    {
        self.__tree.destroy();
    }

    #[inline]
    pub unsafe fn destroy_6(&self) { self.__tree.destroy_5(); }

    #[inline]
    pub unsafe fn begin_2(&self) -> __tree_const_iterator<_Key, Ptr<__tree_node_2<_Key>>> {
        self.__tree.begin::<__tree_node_2<_Key>>()
    }

    #[inline]
    pub unsafe fn end_2(&self) -> __tree_const_iterator<_Key, Ptr<__tree_node_2<_Key>>> {
        self.__tree.end::<__tree_node_2<_Key>>()
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn insert_copy_4(
        &self,
        __v: Ptr<_Key>,
    ) -> pair<__tree_const_iterator<_Key, Ptr<__tree_node_2<_Key>>>, bool>
    where
        unique_ptr_2<__tree_node_2<_Key>, __tree_node_destructor<allocator<__tree_node_2<_Key>>>>: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImpl<
                _Key,
                _Key,
                _Key,
                __tree_node_2<_Key>,
                _Key,
                pair<__tree_iterator<_Key, Ptr<__tree_node_2<_Key>>>, bool>,
                Ptr<_Key>,
            >,
        LessVoid: CallWithValue<_Key, Ptr<_Key>>,
        __tree<_Key, less<_Key>, allocator<_Key>>: ConstructNode<
                _Key,
                unique_ptr_2<__tree_node_2<_Key>, __tree_node_destructor<allocator<__tree_node_2<_Key>>>>,
                Ptr<_Key>,
            >,
    {
        pair::<__tree_const_iterator<_Key, Ptr<__tree_node_2<_Key>>>, bool>::from_pair(
            self.__tree.__emplace_unique_2::<Ptr<_Key>>(__v),
        )
    }

    #[inline]
    pub unsafe fn insert_move(
        &self,
        __v: Ptr<_Key>,
    ) -> pair<__tree_const_iterator<_Key, Ptr<__tree_node<_Key, _Key>>>, bool>
    where
        unique_ptr_2<__tree_node<_Key, _Key>, __tree_node_destructor<allocator<__tree_node<_Key, _Key>>>>: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImpl<
                _Key,
                _Key,
                _Key,
                __tree_node<_Key, _Key>,
                _Key,
                pair<__tree_iterator<_Key, Ptr<__tree_node<_Key, _Key>>>, bool>,
                _Key,
            >,
        __tree<_Key, less<_Key>, allocator<_Key>>: FindEqual<_Key>
            + ConstructNode<
                _Key,
                unique_ptr_2<__tree_node<_Key, _Key>, __tree_node_destructor<allocator<__tree_node<_Key, _Key>>>>,
                _Key,
            >,
    {
        pair::<__tree_const_iterator<_Key, Ptr<__tree_node<_Key, _Key>>>, bool>::from_pair(
            self.__tree.__emplace_unique_6::<_Key, _Key, _Key, allocator<__tree_node<_Key, _Key>>>(__v),
        )
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn insert_move_4(
        &self,
        __v: Ptr<_Key>,
    ) -> pair<__tree_const_iterator<_Key, Ptr<__tree_node_2<_Key>>>, bool>
    where
        unique_ptr_2<__tree_node_2<_Key>, __tree_node_destructor<allocator<__tree_node_2<_Key>>>>: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImpl<
                _Key,
                _Key,
                _Key,
                __tree_node_2<_Key>,
                _Key,
                pair<__tree_iterator<_Key, Ptr<__tree_node_2<_Key>>>, bool>,
                _Key,
            >,
        LessVoid: CallWithValue<_Key, Ptr<_Key>>,
        __tree<_Key, less<_Key>, allocator<_Key>>: ConstructNode<
                _Key,
                unique_ptr_2<__tree_node_2<_Key>, __tree_node_destructor<allocator<__tree_node_2<_Key>>>>,
                _Key,
            >,
    {
        pair::<__tree_const_iterator<_Key, Ptr<__tree_node_2<_Key>>>, bool>::from_pair(
            self.__tree.__emplace_unique_2::<_Key>(__v),
        )
    }

    #[inline]
    pub unsafe fn erase_value<T: Copy>(&self, __k: Ptr<_Key>) -> usize
    where
        __tree<_Key, less<_Key>, allocator<_Key>>: FindEqual<_Key>,
    {
        self.__tree.__erase_unique::<_Key, T, allocator<T>>(__k)
    }

    #[inline]
    pub unsafe fn find<T: Copy>(&self, __k: Ptr<_Key>) -> __tree_const_iterator<_Key, Ptr<T>>
    where
        __tree<_Key, less<_Key>, allocator<_Key>>: FindEqual<_Key>,
    {
        self.__tree.find::<_Key, T>(__k)
    }

    #[inline]
    pub unsafe fn find_2(&self, __k: Ptr<_Key>) -> __tree_const_iterator<_Key, Ptr<__tree_node_2<_Key>>>
    where
        LessVoid: CallWithValue<_Key, Ptr<_Key>>,
    {
        self.__tree.find_2(__k)
    }

    #[inline]
    pub unsafe fn count(&self, __k: Ptr<_Key>) -> usize
    where
        __default_three_way_comparator<_Key>: Call<_Key, _Key, ()>,
    {
        self.__tree.__count_unique(__k)
    }

    #[inline]
    pub unsafe fn contains(&self, __k: Ptr<_Key>) -> bool
    where
        LessVoid: CallWithValue<_Key, Ptr<_Key>>,
    {
        ne_tree_const_iterator(self.find_2(__k), self.end_2())
    }
}

impl<_Allocator: Copy, T: Copy> set<i32, less<i32>, _Allocator, __tree_2<i32, less<i32>, _Allocator, T>> {
    #[inline]
    pub unsafe fn construct_with_value(&self, __a: _Allocator)
    where
        T: New<_Allocator, i32>,
    {
        self.__tree.construct(__a);
    }

    #[inline]
    pub unsafe fn begin_mut_2(&self) -> __tree_const_iterator<i32, Ptr<__tree_node_2<i32>>> {
        __tree_const_iterator::from___tree_iterator(self.__tree.begin_mut::<__tree_node_2<i32>>())
    }
}

impl<_Key: Copy, _Compare: Copy, _Allocator: Copy, T: Copy>
    set<_Key, _Compare, _Allocator, __tree_2<_Key, _Compare, _Allocator, T>>
{
    #[inline]
    pub unsafe fn destroy<U: Copy>(&self)
    where
        __tree_2<_Key, _Compare, _Allocator, T>: Destroy<U>,
    {
        self.__tree.destroy::<U>();
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, _Compare: Copy>
    set<
        _Key,
        _Compare,
        ZoneAllocator<_Key>,
        __tree_2<_Key, _Compare, ZoneAllocator<_Key>, ZoneAllocator<__tree_node<_Key, _Key>>>,
    >
{
    #[inline]
    pub unsafe fn begin_mut(&self) -> __tree_const_iterator<_Key, Ptr<__tree_node<_Key, _Key>>> {
        __tree_const_iterator::from___tree_iterator(self.__tree.begin_mut::<__tree_node<_Key, _Key>>())
    }

    #[inline]
    pub unsafe fn begin(&self) -> __tree_const_iterator<_Key, Ptr<__tree_node<_Key, _Key>>> { self.__tree.begin() }

    #[inline]
    pub unsafe fn end_mut(&self) -> __tree_const_iterator<_Key, Ptr<__tree_node<_Key, _Key>>> {
        __tree_const_iterator::from___tree_iterator(self.__tree.end_mut::<__tree_node<_Key, _Key>>())
    }

    #[inline]
    pub unsafe fn end(&self) -> __tree_const_iterator<_Key, Ptr<__tree_node<_Key, _Key>>> { self.__tree.end() }

    #[inline]
    pub unsafe fn cbegin(&self) -> __tree_const_iterator<_Key, Ptr<__tree_node<_Key, _Key>>> { self.begin() }

    #[inline]
    pub unsafe fn empty(&self) -> bool { self.__tree.size() == 0 }

    #[inline]
    pub unsafe fn size(&self) -> usize { self.__tree.size() }

    #[inline]
    pub unsafe fn insert_copy(
        &self,
        __v: Ptr<_Key>,
    ) -> pair<__tree_const_iterator<_Key, Ptr<__tree_node<_Key, _Key>>>, bool>
    where
        unique_ptr_2<__tree_node<_Key, _Key>, __tree_node_destructor<ZoneAllocator<__tree_node<_Key, _Key>>>>:
            rt::Destroy,
        __priority_tag_1: TryKeyExtractionImpl<
                _Key,
                _Key,
                _Key,
                __tree_node<_Key, _Key>,
                Ptr<_Key>,
                pair<__tree_iterator<_Key, Ptr<__tree_node<_Key, _Key>>>, bool>,
                Ptr<_Key>,
            >,
        __tree_2<_Key, _Compare, ZoneAllocator<_Key>, ZoneAllocator<__tree_node<_Key, _Key>>>:
            FindEqualAstRawString<_Key>,
        Ptr<_Key>: ConstructAtChunkSourceChunk<_Key, Ptr<_Key>, 0, 0, false>,
    {
        pair::<__tree_const_iterator<_Key, Ptr<__tree_node<_Key, _Key>>>, bool>::from_pair(
            self.__tree.__emplace_unique_5::<Ptr<_Key>, _Key, _Key>(__v),
        )
    }

    #[inline]
    pub unsafe fn insert_copy_3(
        &self,
        __v: Ptr<_Key>,
    ) -> pair<__tree_const_iterator<_Key, Ptr<__tree_node<_Key, _Key>>>, bool>
    where
        unique_ptr_2<__tree_node<_Key, _Key>, __tree_node_destructor<ZoneAllocator<__tree_node<_Key, _Key>>>>:
            rt::Destroy,
        __priority_tag_1: TryKeyExtractionImpl<
                _Key,
                _Key,
                _Key,
                __tree_node<_Key, _Key>,
                Ptr<_Key>,
                pair<__tree_iterator<_Key, Ptr<__tree_node<_Key, _Key>>>, bool>,
                Ptr<_Key>,
            >,
        __tree_2<_Key, _Compare, ZoneAllocator<_Key>, ZoneAllocator<__tree_node<_Key, _Key>>>:
            FindEqualAstRawString<_Key>,
        Ptr<_Key>: ConstructAtChunkSourceChunk<Ptr<_Key>, Ptr<_Key>, 0, 0, false>,
    {
        pair::<__tree_const_iterator<_Key, Ptr<__tree_node<_Key, _Key>>>, bool>::from_pair(
            self.__tree.__emplace_unique_6::<Ptr<_Key>, _Key>(__v),
        )
    }

    #[inline]
    pub unsafe fn insert_copy_with_last(
        &self,
        __first: __tree_const_iterator<_Key, Ptr<__tree_node<_Key, _Key>>>,
        __last: __tree_const_iterator<_Key, Ptr<__tree_node<_Key, _Key>>>,
    ) where
        __tree_2<_Key, _Compare, ZoneAllocator<_Key>, ZoneAllocator<__tree_node<_Key, _Key>>>:
            InsertRangeUniqueInlinedAllocation<_Key, __tree_const_iterator<_Key, Ptr<__tree_node<_Key, _Key>>>>,
    {
        <__tree_2<_Key, _Compare, ZoneAllocator<_Key>, ZoneAllocator<__tree_node<_Key, _Key>>> as InsertRangeUniqueInlinedAllocation<_Key, __tree_const_iterator<_Key, Ptr<__tree_node<_Key, _Key>>>>>::__insert_range_unique(&self.__tree, __first, __last);
    }

    #[inline]
    pub unsafe fn find(&self, __k: Ptr<_Key>) -> __tree_const_iterator<_Key, Ptr<__tree_node<_Key, _Key>>>
    where
        __tree_2<_Key, _Compare, ZoneAllocator<_Key>, ZoneAllocator<__tree_node<_Key, _Key>>>:
            FindEqualAstRawString<_Key>,
    {
        self.__tree.find::<_Key>(__k)
    }
}

impl<_Key: Copy, _Allocator: Copy, T: Copy>
    set<_Key, less<_Key>, _Allocator, __tree_2<_Key, less<_Key>, _Allocator, T>>
{
    #[inline]
    pub unsafe fn end_mut_2(&self) -> __tree_const_iterator<_Key, Ptr<__tree_node_2<_Key>>> {
        __tree_const_iterator::from___tree_iterator(self.__tree.end_mut::<__tree_node_2<_Key>>())
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn insert_copy_2(
        &self,
        __v: Ptr<_Key>,
    ) -> pair<__tree_const_iterator<_Key, Ptr<__tree_node_2<_Key>>>, bool>
    where
        unique_ptr_2<__tree_node_2<_Key>, __tree_node_destructor<T>>: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImpl<
                _Key,
                _Key,
                _Key,
                __tree_node_2<_Key>,
                Ptr<_Key>,
                pair<__tree_iterator<_Key, Ptr<__tree_node_2<_Key>>>, bool>,
                Ptr<_Key>,
            >,
        __tree_2<_Key, less<_Key>, _Allocator, T>: FindEqualAstRawString<_Key>,
        allocator_traits<T>: Allocate<T, __tree_node_2<_Key>>,
        Ptr<_Key>: ConstructAtChunkSourceChunk<_Key, Ptr<_Key>, 0, 0, false>,
    {
        pair::<__tree_const_iterator<_Key, Ptr<__tree_node_2<_Key>>>, bool>::from_pair(
            self.__tree.__emplace_unique_7::<Ptr<_Key>, _Key, _Key>(__v),
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize>
    set<
        SegmentedTableSegment<T, N>,
        less<SegmentedTableSegment<T, N>>,
        allocator<SegmentedTableSegment<T, N>>,
        __tree<SegmentedTableSegment<T, N>, less<SegmentedTableSegment<T, N>>, allocator<SegmentedTableSegment<T, N>>>,
    >
{
    #[inline]
    pub unsafe fn rbegin_mut(
        &self,
    ) -> reverse_iterator<
        __tree_const_iterator<SegmentedTableSegment<T, N>, Ptr<__tree_node_2<SegmentedTableSegment<T, N>>>>,
    > {
        reverse_iterator::new(self.end_mut_2())
    }

    #[inline]
    pub unsafe fn rend_mut(
        &self,
    ) -> reverse_iterator<
        __tree_const_iterator<SegmentedTableSegment<T, N>, Ptr<__tree_node_2<SegmentedTableSegment<T, N>>>>,
    > {
        reverse_iterator::new(self.begin_mut_2())
    }

    #[inline]
    pub unsafe fn erase_value_segmented_table_segment(&self, __k: Ptr<SegmentedTableSegment<T, N>>) -> usize {
        self.__tree.__erase_unique_segmented_table_segment(__k)
    }
}

impl<T: Copy> set<Ptr<T>, less<Ptr<T>>, allocator<Ptr<T>>, __tree<Ptr<T>, less<Ptr<T>>, allocator<Ptr<T>>>> {
    #[inline]
    pub unsafe fn count_ptr(&self, __k: Ptr<Ptr<T>>) -> usize { self.__tree.__count_unique_ptr(__k) }
}

#[cfg(feature = "v8")]
impl<_Key: Copy>
    set<
        _Key,
        less<_Key>,
        ZoneAllocator<_Key>,
        __tree_2<_Key, less<_Key>, ZoneAllocator<_Key>, ZoneAllocator<__tree_node_2<_Key>>>,
    >
{
    #[inline]
    pub unsafe fn count(&self, __k: Ptr<_Key>) -> usize
    where
        __tree_2<_Key, less<_Key>, ZoneAllocator<_Key>, ZoneAllocator<__tree_node_2<_Key>>>: CountUnique<_Key>,
    {
        <__tree_2<_Key, less<_Key>, ZoneAllocator<_Key>, ZoneAllocator<__tree_node_2<_Key>>> as CountUnique<_Key>>::__count_unique(&self.__tree, __k)
    }
}

impl<_Key: Copy, _Allocator: Copy, T: Copy> set<_Key, less<_Key>, _Allocator, T> {
    #[inline]
    pub unsafe fn contains_2(&self, __k: Ptr<_Key>) -> bool
    where
        Self: Find<_Key, __tree_node<_Key, _Key>> + End_2<_Key, __tree_node<_Key, _Key>>,
    {
        ne_tree_const_iterator(
            <Self as Find<_Key, __tree_node<_Key, _Key>>>::find(self, __k),
            <Self as End_2<_Key, __tree_node<_Key, _Key>>>::end(self),
        )
    }
}

impl SetRegionAllocatorRegionAddressEndOrder {
    #[inline]
    pub unsafe fn upper_bound(
        &self,
        __k: Ptr<Ptr<RegionAllocatorRegion>>,
    ) -> __tree_const_iterator<
        Ptr<RegionAllocatorRegion>,
        Ptr<__tree_node<Ptr<RegionAllocatorRegion>, Ptr<RegionAllocatorRegion>>>,
    > {
        __tree_const_iterator::from___tree_iterator(
            self.__tree
                .__upper_bound_unique_mut::<_, __tree_node<Ptr<RegionAllocatorRegion>, Ptr<RegionAllocatorRegion>>>(
                    __k,
                ),
        )
    }
}

impl rt::Destroy for SetStringString {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetStringString) { SetStringString::destroy_4(&*this) }
}

impl<_Key: Copy> Begin_2<_Key, __tree_node_2<_Key>>
    for set<_Key, less<_Key>, allocator<_Key>, __tree<_Key, less<_Key>, allocator<_Key>>>
{
    #[inline(always)]
    unsafe fn begin(&self) -> __tree_const_iterator<_Key, Ptr<__tree_node_2<_Key>>> {
        set::<_Key, less<_Key>, allocator<_Key>, __tree<_Key, less<_Key>, allocator<_Key>>>::begin_2(self)
    }
}

impl<_Key: Copy, _Compare: Copy> Begin_2<_Key, __tree_node<_Key, _Key>>
    for set<_Key, _Compare, allocator<_Key>, __tree<_Key, _Compare, allocator<_Key>>>
{
    #[inline(always)]
    unsafe fn begin(&self) -> __tree_const_iterator<_Key, Ptr<__tree_node<_Key, _Key>>> {
        set::<_Key, _Compare, allocator<_Key>, __tree<_Key, _Compare, allocator<_Key>>>::begin(self)
    }
}

impl<_Key: Copy> End_2<_Key, __tree_node_2<_Key>>
    for set<_Key, less<_Key>, allocator<_Key>, __tree<_Key, less<_Key>, allocator<_Key>>>
{
    #[inline(always)]
    unsafe fn end(&self) -> __tree_const_iterator<_Key, Ptr<__tree_node_2<_Key>>> {
        set::<_Key, less<_Key>, allocator<_Key>, __tree<_Key, less<_Key>, allocator<_Key>>>::end_2(self)
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, _Compare: Copy> End_2<_Key, __tree_node<_Key, _Key>>
    for set<
        _Key,
        _Compare,
        ZoneAllocator<_Key>,
        __tree_2<_Key, _Compare, ZoneAllocator<_Key>, ZoneAllocator<__tree_node<_Key, _Key>>>,
    >
{
    #[inline(always)]
    unsafe fn end(&self) -> __tree_const_iterator<_Key, Ptr<__tree_node<_Key, _Key>>> {
        set::<
            _Key,
            _Compare,
            ZoneAllocator<_Key>,
            __tree_2<_Key, _Compare, ZoneAllocator<_Key>, ZoneAllocator<__tree_node<_Key, _Key>>>,
        >::end(self)
    }
}

impl<_Key: Copy, _Compare: Copy> End_2<_Key, __tree_node<_Key, _Key>>
    for set<_Key, _Compare, allocator<_Key>, __tree<_Key, _Compare, allocator<_Key>>>
{
    #[inline(always)]
    unsafe fn end(&self) -> __tree_const_iterator<_Key, Ptr<__tree_node<_Key, _Key>>> {
        set::<_Key, _Compare, allocator<_Key>, __tree<_Key, _Compare, allocator<_Key>>>::end(self)
    }
}

pub trait InsertRangeUnique<_InIter>: Sized {
    unsafe fn __insert_range_unique(&self, __first: _InIter, __last: _InIter);
}

pub trait InsertRangeUniqueInlinedAllocation<_Tp, _InIter>: Sized {
    unsafe fn __insert_range_unique(&self, __first: _InIter, __last: _InIter);
}

pub trait EmplaceHintUnique<_Tp, T, _Args0>: Sized {
    unsafe fn __emplace_hint_unique(
        &self,
        __p: __tree_const_iterator<_Tp, Ptr<T>>,
        __args: Ptr<_Tp>,
    ) -> pair<__tree_iterator<_Tp, Ptr<T>>, bool>;
}

impl<_Key: Copy, T: Copy> Find<_Key, T>
    for set<_Key, less<_Key>, allocator<_Key>, __tree<_Key, less<_Key>, allocator<_Key>>>
where
    __tree<_Key, less<_Key>, allocator<_Key>>: FindEqual<_Key>,
{
    #[inline(always)]
    unsafe fn find(&self, __k: Ptr<_Key>) -> __tree_const_iterator<_Key, Ptr<T>> {
        set::<_Key, less<_Key>, allocator<_Key>, __tree<_Key, less<_Key>, allocator<_Key>>>::find::<T>(self, __k)
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, _Compare: Copy> Find<_Key, __tree_node<_Key, _Key>>
    for set<
        _Key,
        _Compare,
        ZoneAllocator<_Key>,
        __tree_2<_Key, _Compare, ZoneAllocator<_Key>, ZoneAllocator<__tree_node<_Key, _Key>>>,
    >
where
    __tree_2<_Key, _Compare, ZoneAllocator<_Key>, ZoneAllocator<__tree_node<_Key, _Key>>>: FindEqualAstRawString<_Key>,
{
    #[inline(always)]
    unsafe fn find(&self, __k: Ptr<_Key>) -> __tree_const_iterator<_Key, Ptr<__tree_node<_Key, _Key>>> {
        set::<
            _Key,
            _Compare,
            ZoneAllocator<_Key>,
            __tree_2<_Key, _Compare, ZoneAllocator<_Key>, ZoneAllocator<__tree_node<_Key, _Key>>>,
        >::find(self, __k)
    }
}

pub trait CountUnique<_Tp>: Sized {
    unsafe fn __count_unique(&self, __k: Ptr<_Tp>) -> usize;
}

pub trait Find<_Key, T>: Sized {
    unsafe fn find(&self, __k: Ptr<_Key>) -> __tree_const_iterator<_Key, Ptr<T>>;
}

#[inline]
pub unsafe fn eq<_Key: Copy, _Compare: Copy, T: Copy>(
    __x: Ptr<set<_Key, _Compare, allocator<_Key>, __tree<_Key, _Compare, allocator<_Key>>>>,
    __y: Ptr<set<_Key, _Compare, allocator<_Key>, __tree<_Key, _Compare, allocator<_Key>>>>,
) -> bool
where
    __equal_to: algorithm::CallWithValue<_Key, _Key, _Key, _Key>,
    __tree_const_iterator<_Key, Ptr<T>>: Deref<_Key>,
    set<_Key, _Compare, allocator<_Key>, __tree<_Key, _Compare, allocator<_Key>>>: Begin_2<_Key, T> + End_2<_Key, T>,
{
    __x.size() == __y.size()
        && equal::<
            __tree_const_iterator<_Key, Ptr<T>>,
            __tree_const_iterator<_Key, Ptr<T>>,
            __tree_const_iterator<_Key, Ptr<T>>,
            _,
            UnwrapIterImplFalse<__tree_const_iterator<_Key, Ptr<T>>>,
            UnwrapIterImplFalse<__tree_const_iterator<_Key, Ptr<T>>>,
        >(
            <set<_Key, _Compare, allocator<_Key>, __tree<_Key, _Compare, allocator<_Key>>> as Begin_2<_Key, T>>::begin(
                &__x,
            ),
            <set<_Key, _Compare, allocator<_Key>, __tree<_Key, _Compare, allocator<_Key>>> as End_2<_Key, T>>::end(
                &__x,
            ),
            <set<_Key, _Compare, allocator<_Key>, __tree<_Key, _Compare, allocator<_Key>>> as Begin_2<_Key, T>>::begin(
                &__y,
            ),
        )
}
