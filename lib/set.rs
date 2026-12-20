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

use crate::include::v8_maybe::Dtor;
use crate::lib::{algorithm, memory};
use crate::lib::algorithm::{UnwrapIterImplFalse, __equal_to, equal};
use crate::lib::functional::{LessVoid, less};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{Rbegin_3, Rend_3, reverse_iterator};
use crate::lib::map::{Begin, Begin_2, End, End_2, Erase, Size};
use crate::lib::memory::{ConstructWithNa, allocator, shared_ptr, unique_ptr_2};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tree::{
    CallWithValue, ConstructFromTree, ConstructNode, FindEqual, FindEqualAstRawString, FindEqualWithHint, GetValue,
    Greater, Less, TreeF32, TreeF64F64, TreeI16, TreeI32I32Allocator, TreeI64, TreeI8, TreeI8CharTraitsString,
    TreeI8CharTraitsStringView, TreeIsize, TreeU16, TreeU32U32Allocator, TreeU64, TreeU8, TreeUsizeUsize, TreeVoid,
    __tree, __tree_2, __tree_const_iterator, __tree_deleter, __tree_iterator, __tree_node, __tree_node_2,
    __tree_node_destructor, ne_tree_const_iterator,
};
use crate::lib::utility::{
    CallWithLhs, TryKeyExtractionImpl, TryKeyExtractionImplString, __default_three_way_comparator,
    __lazy_compare_result, __lazy_synth_three_way_comparator_2, __priority_tag_1, pair,
};
use crate::src::base::lazy_instance;
use crate::src::base::address_region::{AddressRegion, StartAddressLess};
use crate::src::base::region_allocator::{AddressEndOrder, RegionAllocatorRegion, SizeAddressOrder};
use crate::src::base::small_map::Call;
use crate::src::heap::memory_pool::Ctor;
use crate::src::maglev::maglev_known_node_aspects;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::EqWithValue;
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
    TreeBasePage, TreeCopyAssignable, TreeI32I32RecyclingZoneAllocator, TreeMoveAssignable, TreeNodeNodeAllocator_2,
    TreeNormalPage, TreeNotAssignable, TreeOpIndexAllocator, TreeSmi,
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
    TreeInstructionOperand_2, TreeJSInliningHeuristicCandidate, TreeLiveRange, TreeMemoryChunk,
    TreeNativeModuleSharedPtr, TreeNodeNodeAllocator, TreeNodeNodeZoneAllocator, TreeOpIndexZoneAllocator,
    TreePropertyKey, TreeRpoNumberAllocator, TreeRpoNumberZoneAllocator, TreeSegmentedTableSegment,
    TreeSegmentedTableSegment_2, TreeSegmentedTableSegment_3, TreeSegmentedTableSegment_4, TreeSourceTextModule,
    TreeStoreOp, TreeString16, TreeU32U32ZoneAllocator, TreeValueNode, TreeVariable,
};
#[cfg(feature = "v8")]
use crate::src::ast::modules::{AstModuleRequest, ModuleRequestComparer};
#[cfg(feature = "v8")]
use crate::src::ast::variables::Variable;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::{InstructionOperand, RpoNumber};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator::{LiveRange, UnhandledLiveRangeOrdering};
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
use crate::src::copies::lib::tuple::TupleValueNode;
#[cfg(feature = "v8")]
use crate::src::handles::handles::Handle;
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
use crate::lib::tree::ConstructNodeI32;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::source_position_table::PositionTableEntry;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::backend::instruction::CompareOperandModuloType;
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set<_Key, _Compare, _Allocator, T> {
    pub __tree: T,
    pub _of: PhantomData<(_Key, _Compare, _Allocator)>,
}

pub type SetU16 = set<u16, less<u16>, allocator<u16>, TreeU16>;

#[cfg(feature = "unittests")]
pub type SetCopyAssignable =
    set<*const CopyAssignable, less<*const CopyAssignable>, allocator<*const CopyAssignable>, TreeCopyAssignable>;

#[cfg(feature = "v8")]
pub type SetMemoryChunk =
    set<*const MemoryChunk, less<*const MemoryChunk>, allocator<*const MemoryChunk>, TreeMemoryChunk>;

#[cfg(feature = "unittests")]
pub type SetMoveAssignable =
    set<*const MoveAssignable, less<*const MoveAssignable>, allocator<*const MoveAssignable>, TreeMoveAssignable>;

#[cfg(feature = "unittests")]
pub type SetNotAssignable =
    set<*const NotAssignable, less<*const NotAssignable>, allocator<*const NotAssignable>, TreeNotAssignable>;

#[cfg(feature = "v8")]
pub type SetAstModuleRequest =
    set<*const AstModuleRequest, ModuleRequestComparer, ZoneAllocator<*const AstModuleRequest>, TreeAstModuleRequest>;

#[cfg(feature = "v8")]
pub type SetBlock = set<*const Block, BlockCmp, ZoneAllocator<*const Block>, TreeBlock>;

#[cfg(feature = "torque_base")]
pub type SetItem = set<*const Item, less<*const Item>, allocator<*const Item>, TreeItem>;

#[cfg(feature = "torque_base")]
pub type SetType =
    set<*const Type, TypeLess, allocator<*const Type>, __tree<*const Type, TypeLess, allocator<*const Type>>>;

#[cfg(feature = "unittests")]
pub type SetBasePage = set<*mut BasePage, less<*mut BasePage>, allocator<*mut BasePage>, TreeBasePage>;

#[cfg(feature = "v8")]
pub type SetHeapObjectHeader =
    set<*mut HeapObjectHeader, less<*mut HeapObjectHeader>, allocator<*mut HeapObjectHeader>, TreeHeapObjectHeader>;

#[cfg(feature = "v8")]
pub type SetWeakCallbackItem = set<
    WeakCallbackItem,
    OldToNewRememberedSetStruct,
    allocator<WeakCallbackItem>,
    __tree<WeakCallbackItem, OldToNewRememberedSetStruct, allocator<WeakCallbackItem>>,
>;

pub type SetF64 = set<f64, less<f64>, allocator<f64>, TreeF64F64>;

pub type SetF32 = set<f32, less<f32>, allocator<f32>, TreeF32>;

pub type SetI32Allocator = set<i32, less<i32>, allocator<i32>, TreeI32I32Allocator>;

#[cfg(feature = "unittests")]
pub type SetI32RecyclingZoneAllocator =
    set<i32, less<i32>, RecyclingZoneAllocator<i32>, TreeI32I32RecyclingZoneAllocator>;

#[cfg(feature = "v8")]
pub type SetZoneIntAllocator = set<i32, less<i32>, ZoneIntAllocator, TreeI32ZoneIntAllocator>;

pub type SetI64 = set<i64, less<i64>, allocator<i64>, TreeI64>;

pub type SetIsize = set<isize, less<isize>, allocator<isize>, TreeIsize>;

#[cfg(feature = "unittests")]
pub type RuneRangeSet =
    set<RuneRange, RuneRangeLess, allocator<RuneRange>, __tree<RuneRange, RuneRangeLess, allocator<RuneRange>>>;

pub type SetI16 = set<i16, less<i16>, allocator<i16>, TreeI16>;

pub type SetI8 = set<i8, less<i8>, allocator<i8>, TreeI8>;

#[cfg(feature = "torque_base")]
pub type SetTorqueMacro = set<
    pair<*mut TorqueMacro, SourceId>,
    less<pair<*mut TorqueMacro, SourceId>>,
    allocator<pair<*mut TorqueMacro, SourceId>>,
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
pub type SetValueNodeTuple = set<TupleValueNode, less<TupleValueNode>, ZoneAllocator<TupleValueNode>, TreeI32ValueNode>;

#[cfg(feature = "testing")]
pub type SetExpectation = set<
    Expectation,
    ExpectationLess,
    allocator<Expectation>,
    __tree<Expectation, ExpectationLess, allocator<Expectation>>,
>;

#[cfg(feature = "testing")]
pub type SetUntypedFunctionMockerBase = set<
    *mut UntypedFunctionMockerBase,
    less<*mut UntypedFunctionMockerBase>,
    allocator<*mut UntypedFunctionMockerBase>,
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
    *mut RegionAllocatorRegion,
    AddressEndOrder,
    allocator<*mut RegionAllocatorRegion>,
    __tree<*mut RegionAllocatorRegion, AddressEndOrder, allocator<*mut RegionAllocatorRegion>>,
>;

pub type SetRegionAllocatorRegionSizeAddressOrder = set<
    *mut RegionAllocatorRegion,
    SizeAddressOrder,
    allocator<*mut RegionAllocatorRegion>,
    __tree<*mut RegionAllocatorRegion, SizeAddressOrder, allocator<*mut RegionAllocatorRegion>>,
>;

#[cfg(feature = "v8")]
pub type SetElementsKind = set<ElementsKind, less<ElementsKind>, allocator<ElementsKind>, TreeElementsKind>;

#[cfg(feature = "v8")]
pub type SetSourceTextModule = set<
    Handle<SourceTextModule>,
    AsyncEvaluationOrdinalCompare,
    ZoneAllocator<Handle<SourceTextModule>>,
    TreeSourceTextModule,
>;

#[cfg(feature = "unittests")]
pub type SetNormalPage = set<*mut NormalPage, less<*mut NormalPage>, allocator<*mut NormalPage>, TreeNormalPage>;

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
pub type SetVariable = set<*mut Variable, less<*mut Variable>, allocator<*mut Variable>, TreeVariable>;

#[cfg(feature = "v8")]
pub type SetCodeAssemblerVariableImpl = set<
    *mut CodeAssemblerVariableImpl,
    ImplComparator,
    ZoneAllocator<*mut CodeAssemblerVariableImpl>,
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
pub type SetNodeAllocator = set<*mut Node, less<*mut Node>, allocator<*mut Node>, TreeNodeNodeAllocator>;

#[cfg(feature = "v8")]
pub type SetNodeZoneAllocator = set<*mut Node, less<*mut Node>, ZoneAllocator<*mut Node>, TreeNodeNodeZoneAllocator>;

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
    set<*mut BasicBlock, less<*mut BasicBlock>, allocator<*mut BasicBlock>, TreeBasicBlockBasicBlock>;

#[cfg(feature = "v8")]
pub type SetInlinedAllocation = set<
    *mut InlinedAllocation,
    less<*mut InlinedAllocation>,
    ZoneAllocator<*mut InlinedAllocation>,
    TreeInlinedAllocation,
>;

#[cfg(feature = "v8")]
pub type SetPropertyKey = set<PropertyKey, less<PropertyKey>, ZoneAllocator<PropertyKey>, TreePropertyKey>;

#[cfg(feature = "v8")]
pub type SetValueNodeZoneAllocator =
    set<*mut ValueNode, less<*mut ValueNode>, ZoneAllocator<*mut ValueNode>, TreeValueNode>;

#[cfg(feature = "unittests")]
pub type SetNodeAllocator_2 = set<
    *mut regexp_nodes::Node,
    less<*mut regexp_nodes::Node>,
    allocator<*mut regexp_nodes::Node>,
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

pub type SetVoid = set<*mut rt::c_void, less<*mut rt::c_void>, allocator<*mut rt::c_void>, TreeVoid>;

impl<_Key: Copy, _Compare: Copy> set<_Key, _Compare, allocator<_Key>, __tree<_Key, _Compare, allocator<_Key>>> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        __tree::<_Key, _Compare, allocator<_Key>>::construct(&raw mut (*this).__tree, rt::zeroed::<_Compare>());
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, __s: *mut Self) {
        __tree::construct_move(&raw mut (*this).__tree, &raw mut (*__s).__tree);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_with_il_2(this: *mut Self, __il: initializer_list<_Key>, __comp: _Compare)
    where
        unique_ptr_2<__tree_node<_Key, _Key>, __tree_node_destructor<allocator<__tree_node<_Key, _Key>>>>: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImplString<_Key, *const _Key, _Key>,
        _Compare: Call<_Key, _Key>,
        __tree<_Key, _Compare, allocator<_Key>>: FindEqual<_Key, (), ()>,
    {
        __tree::construct(&raw mut (*this).__tree, __comp);
        Self::insert_copy_with_last(this, __il.begin(), __il.end());
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        __tree::destroy_4::<_Key, allocator<__tree_node<_Key, _Key>>>(&raw mut (*this).__tree);
    }

    #[inline]
    pub unsafe fn destroy_5(this: *mut Self) { __tree::destroy_5(&raw mut (*this).__tree); }

    #[inline]
    pub unsafe fn insert_copy_3(
        this: *mut Self,
        __v: *const _Key,
    ) -> pair<__tree_const_iterator<_Key, *mut __tree_node<_Key, _Key>>, bool>
    where
        unique_ptr_2<__tree_node<_Key, _Key>, __tree_node_destructor<allocator<__tree_node<_Key, _Key>>>>: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImpl<
                _Key,
                *const _Key,
                _Key,
                __tree_node<_Key, _Key>,
                _Key,
                pair<__tree_iterator<_Key, *mut __tree_node<_Key, _Key>>, bool>,
                *const _Key,
            >,
        __tree<_Key, _Compare, allocator<_Key>>: FindEqual<_Key, (), ()>
            + ConstructNode<
                _Key,
                unique_ptr_2<__tree_node<_Key, _Key>, __tree_node_destructor<allocator<__tree_node<_Key, _Key>>>>,
                *const _Key,
            >,
    {
        pair::<__tree_const_iterator<_Key, *mut __tree_node<_Key, _Key>>, bool>::from_pair(__tree::<
            _Key,
            _Compare,
            allocator<_Key>,
        >::__emplace_unique_5::<
            __tree_node<_Key, _Key>,
            _Key,
            (),
        >(
            &raw mut (*this).__tree,
            __v,
        ))
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn insert_copy_5<T: Copy>(
        this: *mut Self,
        __v: *const _Key,
    ) -> pair<__tree_const_iterator<_Key, *mut T>, bool>
    where
        unique_ptr_2<T, __tree_node_destructor<allocator<T>>>: rt::Destroy,
        __tree<_Key, _Compare, allocator<_Key>>: FindEqual<_Key, (), ()>
            + ConstructNodeI32<_Key, unique_ptr_2<T, __tree_node_destructor<allocator<T>>>, *const _Key>,
    {
        pair::<__tree_const_iterator<_Key, *mut T>, bool>::from_pair::<__tree_iterator<_Key, *mut T>>(
            __tree::<_Key, _Compare, allocator<_Key>>::__emplace_unique_7::<T>(&raw mut (*this).__tree, __v),
        )
    }

    #[inline]
    pub unsafe fn insert_copy_4(
        this: *mut Self,
        __v: *const _Key,
    ) -> pair<__tree_const_iterator<_Key, *mut __tree_node_2<_Key>>, bool>
    where
        unique_ptr_2<__tree_node_2<_Key>, __tree_node_destructor<allocator<__tree_node_2<_Key>>>>: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImpl<
                _Key,
                *const _Key,
                _Key,
                __tree_node_2<_Key>,
                _Key,
                pair<__tree_iterator<_Key, *mut __tree_node_2<_Key>>, bool>,
                *const _Key,
            >,
        __tree<_Key, _Compare, allocator<_Key>>: FindEqual<_Key, (), ()>
            + ConstructNode<
                _Key,
                unique_ptr_2<__tree_node_2<_Key>, __tree_node_destructor<allocator<__tree_node_2<_Key>>>>,
                *const _Key,
            >,
    {
        pair::<__tree_const_iterator<_Key, *mut __tree_node_2<_Key>>, bool>::from_pair(__tree::<
            _Key,
            _Compare,
            allocator<_Key>,
        >::__emplace_unique_5::<
            __tree_node_2<_Key>,
            _Key,
            (),
        >(
            &raw mut (*this).__tree, __v
        ))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn insert_tree_const_iterator_copy(
        this: *mut Self,
        __p: __tree_const_iterator<_Key, *mut __tree_node<_Key, _Key>>,
        __v: *const _Key,
    ) -> __tree_const_iterator<_Key, *mut __tree_node<_Key, _Key>>
    where
        unique_ptr_2<__tree_node<_Key, _Key>, __tree_node_destructor<allocator<__tree_node<_Key, _Key>>>>: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImpl<
                _Key,
                *const _Key,
                _Key,
                __tree_node<_Key, _Key>,
                _Key,
                pair<__tree_iterator<_Key, *mut __tree_node<_Key, _Key>>, bool>,
                *const _Key,
            >,
        __tree<_Key, _Compare, allocator<_Key>>: FindEqualWithHint<_Key, __tree_node<_Key, _Key>, _Key, ()>,
    {
        __tree_const_iterator::from___tree_iterator(
            __tree::<_Key, _Compare, allocator<_Key>>::__emplace_hint_unique_2(&raw mut (*this).__tree, __p, __v).first,
        )
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn insert_move_3<T: Copy>(
        this: *mut Self,
        __v: *mut _Key,
    ) -> pair<__tree_const_iterator<_Key, *mut T>, bool>
    where
        unique_ptr_2<T, __tree_node_destructor<allocator<T>>>: rt::Destroy,
        __tree<_Key, _Compare, allocator<_Key>>: FindEqual<_Key, (), ()>
            + ConstructNodeI32<_Key, unique_ptr_2<T, __tree_node_destructor<allocator<T>>>, _Key>,
    {
        pair::<__tree_const_iterator<_Key, *mut T>, bool>::from_pair::<__tree_iterator<_Key, *mut T>>(
            __tree::<_Key, _Compare, allocator<_Key>>::__emplace_unique_move::<T>(&raw mut (*this).__tree, __v),
        )
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn insert_move_4(
        this: *mut Self,
        __v: *mut _Key,
    ) -> pair<__tree_const_iterator<_Key, *mut __tree_node_2<_Key>>, bool>
    where
        unique_ptr_2<__tree_node_2<_Key>, __tree_node_destructor<allocator<__tree_node_2<_Key>>>>: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImpl<
                _Key,
                *mut _Key,
                _Key,
                __tree_node_2<_Key>,
                _Key,
                pair<__tree_iterator<_Key, *mut __tree_node_2<_Key>>, bool>,
                _Key,
            >,
        __tree<_Key, _Compare, allocator<_Key>>: FindEqual<_Key, (), ()>
            + ConstructNode<
                _Key,
                unique_ptr_2<__tree_node_2<_Key>, __tree_node_destructor<allocator<__tree_node_2<_Key>>>>,
                _Key,
            >,
    {
        pair::<__tree_const_iterator<_Key, *mut __tree_node_2<_Key>>, bool>::from_pair(__tree::<
            _Key,
            _Compare,
            allocator<_Key>,
        >::__emplace_unique::<
            _Key,
            _Key,
            __tree_node_2<_Key>,
            _Key,
            (),
            allocator<__tree_node_2<_Key>>,
        >(
            &raw mut (*this).__tree, __v
        ))
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn insert_tree_const_iterator<T: Copy>(
        this: *mut Self,
        __p: __tree_const_iterator<_Key, *mut T>,
        __v: *mut _Key,
    ) -> __tree_const_iterator<_Key, *mut T>
    where
        unique_ptr_2<T, __tree_node_destructor<allocator<T>>>: rt::Destroy,
        __priority_tag_1:
            TryKeyExtractionImpl<_Key, *mut _Key, _Key, T, _Key, pair<__tree_iterator<_Key, *mut T>, bool>, _Key>,
        __tree<_Key, _Compare, allocator<_Key>>: FindEqualWithHint<_Key, T, _Key, ()>,
        T: ConstructWithNa<allocator<T>, _Key, allocator<T>, _Key> + GetValue<_Key>,
    {
        __tree_const_iterator::from___tree_iterator(
            __tree::<_Key, _Compare, allocator<_Key>>::__emplace_hint_unique_move::<T>(
                &raw mut (*this).__tree,
                __p,
                __v,
            )
            .first,
        )
    }

    #[inline]
    pub unsafe fn clear_2(this: *mut Self) { __tree::clear(&raw mut (*this).__tree); }

    #[inline]
    pub unsafe fn clear<T: Copy>(this: *mut Self)
    where
        __tree_deleter<_Key, _Compare, allocator<_Key>, allocator<T>>: memory::Call<T, ()>,
    {
        __tree::<_Key, _Compare, allocator<_Key>>::clear_2::<T>(&raw mut (*this).__tree);
    }

    #[inline]
    pub unsafe fn lower_bound(
        this: *mut Self,
        __k: *const _Key,
    ) -> __tree_const_iterator<_Key, *mut __tree_node<_Key, _Key>>
    where
        __lazy_compare_result<_Compare, _Key>: Less + Greater,
    {
        __tree_const_iterator::from___tree_iterator(__tree::__lower_bound_unique::<
            _,
            _Key,
            __lazy_synth_three_way_comparator_2<_Compare, _Key>,
            _Compare,
        >(&raw mut (*this).__tree, __k))
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, _Compare: Copy, T: Copy>
    set<_Key, _Compare, ZoneAllocator<_Key>, __tree_2<_Key, _Compare, ZoneAllocator<_Key>, ZoneAllocator<T>>>
{
    #[inline]
    pub unsafe fn construct_with_comp_comp(this: *mut Self, __comp: _Compare, __a: ZoneAllocator<_Key>) {
        __tree_2::construct_with_value(&raw mut (*this).__tree, __comp, __a);
    }
}

impl<_Key: Copy> set<_Key, less<_Key>, allocator<_Key>, __tree<_Key, less<_Key>, allocator<_Key>>> {
    #[inline]
    pub unsafe fn construct_copy_set(this: *mut Self, __s: *const Self)
    where
        __tree<_Key, less<_Key>, allocator<_Key>>: ConstructFromTree<
                __tree_node_2<_Key>,
                _Key,
                unique_ptr_2<__tree_node_2<_Key>, __tree_node_destructor<allocator<__tree_node_2<_Key>>>>,
            > + ConstructNode<
                _Key,
                unique_ptr_2<__tree_node_2<_Key>, __tree_node_destructor<allocator<__tree_node_2<_Key>>>>,
                *const _Key,
            >,
    {
        __tree::<_Key, less<_Key>, allocator<_Key>>::construct_copy::<_Key>(
            &raw mut (*this).__tree,
            &raw const (*__s).__tree,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_with_il(this: *mut Self, __il: initializer_list<_Key>, __comp: less<_Key>)
    where
        unique_ptr_2<__tree_node_2<_Key>, __tree_node_destructor<allocator<__tree_node_2<_Key>>>>: rt::Destroy,
        __tree<_Key, less<_Key>, allocator<_Key>>: ConstructNode<
                _Key,
                unique_ptr_2<__tree_node_2<_Key>, __tree_node_destructor<allocator<__tree_node_2<_Key>>>>,
                *const _Key,
            >,
        __priority_tag_1: TryKeyExtractionImplString<_Key, *const _Key, _Key>,
        less<_Key>: Call<_Key, _Key>,
        __default_three_way_comparator<_Key>: CallWithLhs<_Key, _Key>,
    {
        __tree::construct(&raw mut (*this).__tree, __comp);
        Self::insert_copy_with_last_ptr(this, __il.begin(), __il.end());
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_with_il_less(this: *mut Self, __il: initializer_list<_Key>, __comp: less<_Key>)
    where
        unique_ptr_2<__tree_node_2<_Key>, __tree_node_destructor<allocator<__tree_node_2<_Key>>>>: rt::Destroy,
        __tree<_Key, less<_Key>, allocator<_Key>>: ConstructNode<
                _Key,
                unique_ptr_2<__tree_node_2<_Key>, __tree_node_destructor<allocator<__tree_node_2<_Key>>>>,
                *const _Key,
            > + FindEqual<_Key, (), ()>,
        __priority_tag_1: TryKeyExtractionImplString<_Key, *const _Key, _Key>,
        less<_Key>: Call<_Key, _Key>,
    {
        __tree::construct(&raw mut (*this).__tree, __comp);
        Self::insert_copy_with_last_ptr_2(this, __il.begin(), __il.end());
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, __s: *mut Self) -> *mut Self {
        __tree::assign_move(&raw mut (*this).__tree, &raw mut (*__s).__tree);
        this
    }

    #[inline]
    pub unsafe fn assign_move_set_move<T: Copy>(this: *mut Self, __s: *mut Self) -> *mut Self
    where
        __tree_deleter<_Key, less<_Key>, allocator<_Key>, allocator<T>>: memory::Call<T, ()>,
    {
        __tree::<_Key, less<_Key>, allocator<_Key>>::assign_move_tree_move::<T>(
            &raw mut (*this).__tree,
            &raw mut (*__s).__tree,
        );
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn destroy_4(this: *mut Self)
    where
        _Key: Dtor<(), (), (), 0, 0, 0>,
    {
        __tree::<_Key, less<_Key>, allocator<_Key>>::destroy(&raw mut (*this).__tree);
    }

    #[inline]
    pub unsafe fn destroy_6(this: *mut Self) {
        __tree::<_Key, less<_Key>, allocator<_Key>>::destroy_2(&raw mut (*this).__tree);
    }

    #[inline]
    pub unsafe fn begin_2(this: *const Self) -> __tree_const_iterator<_Key, *mut __tree_node_2<_Key>> {
        __tree::begin(&raw const (*this).__tree)
    }

    #[inline]
    pub unsafe fn end_2(this: *const Self) -> __tree_const_iterator<_Key, *mut __tree_node_2<_Key>> {
        __tree::end(&raw const (*this).__tree)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn insert_copy_2(
        this: *mut Self,
        __v: *const _Key,
    ) -> pair<__tree_const_iterator<_Key, *mut __tree_node_2<_Key>>, bool>
    where
        unique_ptr_2<__tree_node_2<_Key>, __tree_node_destructor<allocator<__tree_node_2<_Key>>>>: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImpl<
                _Key,
                *const _Key,
                _Key,
                __tree_node_2<_Key>,
                _Key,
                pair<__tree_iterator<_Key, *mut __tree_node_2<_Key>>, bool>,
                *const _Key,
            >,
        __default_three_way_comparator<_Key>: CallWithLhs<_Key, _Key>,
        __tree<_Key, less<_Key>, allocator<_Key>>: ConstructNode<
                _Key,
                unique_ptr_2<__tree_node_2<_Key>, __tree_node_destructor<allocator<__tree_node_2<_Key>>>>,
                *const _Key,
            >,
    {
        pair::<__tree_const_iterator<_Key, *mut __tree_node_2<_Key>>, bool>::from_pair(__tree::<
            _Key,
            less<_Key>,
            allocator<_Key>,
        >::__emplace_unique_3(
            &raw mut (*this).__tree, __v
        ))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn insert_copy_with_last_ptr(this: *mut Self, __first: *const _Key, __last: *const _Key)
    where
        unique_ptr_2<__tree_node_2<_Key>, __tree_node_destructor<allocator<__tree_node_2<_Key>>>>: rt::Destroy,
        __tree<_Key, less<_Key>, allocator<_Key>>: ConstructNode<
                _Key,
                unique_ptr_2<__tree_node_2<_Key>, __tree_node_destructor<allocator<__tree_node_2<_Key>>>>,
                *const _Key,
            >,
        __priority_tag_1: TryKeyExtractionImplString<_Key, *const _Key, _Key>,
        less<_Key>: Call<_Key, _Key>,
        __default_three_way_comparator<_Key>: CallWithLhs<_Key, _Key>,
    {
        __tree::<_Key, less<_Key>, allocator<_Key>>::__insert_range_unique_ptr_2(
            &raw mut (*this).__tree,
            __first,
            __last,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn insert_copy_with_last_ptr_2(this: *mut Self, __first: *const _Key, __last: *const _Key)
    where
        unique_ptr_2<__tree_node_2<_Key>, __tree_node_destructor<allocator<__tree_node_2<_Key>>>>: rt::Destroy,
        __tree<_Key, less<_Key>, allocator<_Key>>: ConstructNode<
                _Key,
                unique_ptr_2<__tree_node_2<_Key>, __tree_node_destructor<allocator<__tree_node_2<_Key>>>>,
                *const _Key,
            > + FindEqual<_Key, (), ()>,
        __priority_tag_1: TryKeyExtractionImplString<_Key, *const _Key, _Key>,
        less<_Key>: Call<_Key, _Key>,
    {
        __tree::<_Key, less<_Key>, allocator<_Key>>::__insert_range_unique::<_Key>(
            &raw mut (*this).__tree,
            __first,
            __last,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn insert_move_2(
        this: *mut Self,
        __v: *mut _Key,
    ) -> pair<__tree_const_iterator<_Key, *mut __tree_node_2<_Key>>, bool>
    where
        unique_ptr_2<__tree_node_2<_Key>, __tree_node_destructor<allocator<__tree_node_2<_Key>>>>: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImpl<
                _Key,
                *mut _Key,
                _Key,
                __tree_node_2<_Key>,
                _Key,
                pair<__tree_iterator<_Key, *mut __tree_node_2<_Key>>, bool>,
                _Key,
            >,
        __default_three_way_comparator<_Key>: CallWithLhs<_Key, _Key>,
        __tree<_Key, less<_Key>, allocator<_Key>>: ConstructNode<
                _Key,
                unique_ptr_2<__tree_node_2<_Key>, __tree_node_destructor<allocator<__tree_node_2<_Key>>>>,
                _Key,
            >,
    {
        pair::<__tree_const_iterator<_Key, *mut __tree_node_2<_Key>>, bool>::from_pair(__tree::<
            _Key,
            less<_Key>,
            allocator<_Key>,
        >::__emplace_unique_2::<_Key>(
            &raw mut (*this).__tree, __v
        ))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn insert_move(
        this: *mut Self,
        __v: *mut _Key,
    ) -> pair<__tree_const_iterator<_Key, *mut __tree_node<_Key, _Key>>, bool>
    where
        unique_ptr_2<__tree_node<_Key, _Key>, __tree_node_destructor<allocator<__tree_node<_Key, _Key>>>>: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImpl<
                _Key,
                *mut _Key,
                _Key,
                __tree_node<_Key, _Key>,
                _Key,
                pair<__tree_iterator<_Key, *mut __tree_node<_Key, _Key>>, bool>,
                _Key,
            >,
        __tree<_Key, less<_Key>, allocator<_Key>>: FindEqual<_Key, (), ()>
            + ConstructNode<
                _Key,
                unique_ptr_2<__tree_node<_Key, _Key>, __tree_node_destructor<allocator<__tree_node<_Key, _Key>>>>,
                _Key,
            >,
    {
        pair::<__tree_const_iterator<_Key, *mut __tree_node<_Key, _Key>>, bool>::from_pair(__tree::<
            _Key,
            less<_Key>,
            allocator<_Key>,
        >::__emplace_unique::<
            _Key,
            _Key,
            __tree_node<_Key, _Key>,
            _Key,
            (),
            allocator<__tree_node<_Key, _Key>>,
        >(
            &raw mut (*this).__tree,
            __v,
        ))
    }

    #[inline]
    pub unsafe fn erase_value_2(this: *mut Self, __k: *const _Key) -> usize
    where
        __default_three_way_comparator<_Key>: CallWithLhs<_Key, _Key>,
    {
        __tree::<_Key, less<_Key>, allocator<_Key>>::__erase_unique_3(&raw mut (*this).__tree, __k)
    }

    /// set operations:
    #[inline]
    pub unsafe fn find_mut_2(this: *mut Self, __k: *const _Key) -> __tree_const_iterator<_Key, *mut __tree_node_2<_Key>>
    where
        __default_three_way_comparator<_Key>: CallWithLhs<_Key, _Key>,
    {
        __tree_const_iterator::from___tree_iterator(__tree::<_Key, less<_Key>, allocator<_Key>>::find_mut_2(
            &raw mut (*this).__tree,
            __k,
        ))
    }

    #[inline]
    pub unsafe fn find_2(this: *const Self, __k: *const _Key) -> __tree_const_iterator<_Key, *mut __tree_node_2<_Key>>
    where
        __default_three_way_comparator<_Key>: CallWithLhs<_Key, _Key>,
    {
        __tree::<_Key, less<_Key>, allocator<_Key>>::find_2(&raw const (*this).__tree, __k)
    }

    #[inline]
    pub unsafe fn count_2(this: *const Self, __k: *const _Key) -> usize
    where
        __default_three_way_comparator<_Key>: CallWithLhs<_Key, _Key>,
    {
        __tree::<_Key, less<_Key>, allocator<_Key>>::__count_unique(&raw const (*this).__tree, __k)
    }
}

impl<_Key: Copy, _Compare: Copy, _Allocator: Copy, T: Copy> set<_Key, _Compare, _Allocator, T> {
    #[inline]
    pub unsafe fn construct_copy<U: Copy, V: Copy>(this: *mut Self, __s: *const Self)
    where
        T: ConstructCopy<U, V>,
    {
        <T as ConstructCopy<U, V>>::construct_copy(&raw mut (*this).__tree, &raw const (*__s).__tree);
    }

    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        T: Destroy<__tree_node_2<_Key>, ()>,
    {
        <T as Destroy<__tree_node_2<_Key>, ()>>::destroy(&raw mut (*this).__tree);
    }

    #[inline]
    pub unsafe fn destroy_3(this: *mut Self)
    where
        T: Destroy<__tree_node<_Key, _Key>, ()>,
    {
        <T as Destroy<__tree_node<_Key, _Key>, ()>>::destroy(&raw mut (*this).__tree);
    }

    #[inline]
    pub unsafe fn begin_mut_2(this: *mut Self) -> __tree_const_iterator<_Key, *mut __tree_node_2<_Key>>
    where
        T: Begin<_Key, __tree_node_2<_Key>>,
    {
        __tree_const_iterator::from___tree_iterator(<T as Begin<_Key, __tree_node_2<_Key>>>::begin(
            &raw mut (*this).__tree,
        ))
    }

    #[inline]
    pub unsafe fn begin_mut(this: *mut Self) -> __tree_const_iterator<_Key, *mut __tree_node<_Key, _Key>>
    where
        T: Begin<_Key, __tree_node<_Key, _Key>>,
    {
        __tree_const_iterator::from___tree_iterator(<T as Begin<_Key, __tree_node<_Key, _Key>>>::begin(
            &raw mut (*this).__tree,
        ))
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> __tree_const_iterator<_Key, *mut __tree_node<_Key, _Key>>
    where
        T: Begin_2<_Key, __tree_node<_Key, _Key>>,
    {
        <T as Begin_2<_Key, __tree_node<_Key, _Key>>>::begin(&raw const (*this).__tree)
    }

    #[inline]
    pub unsafe fn end_mut_2(this: *mut Self) -> __tree_const_iterator<_Key, *mut __tree_node_2<_Key>>
    where
        T: End<_Key, __tree_node_2<_Key>>,
    {
        __tree_const_iterator::from___tree_iterator(<T as End<_Key, __tree_node_2<_Key>>>::end(&raw mut (*this).__tree))
    }

    #[inline]
    pub unsafe fn end_mut(this: *mut Self) -> __tree_const_iterator<_Key, *mut __tree_node<_Key, _Key>>
    where
        T: End<_Key, __tree_node<_Key, _Key>>,
    {
        __tree_const_iterator::from___tree_iterator(<T as End<_Key, __tree_node<_Key, _Key>>>::end(
            &raw mut (*this).__tree,
        ))
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> __tree_const_iterator<_Key, *mut __tree_node<_Key, _Key>>
    where
        T: End_2<_Key, __tree_node<_Key, _Key>>,
    {
        <T as End_2<_Key, __tree_node<_Key, _Key>>>::end(&raw const (*this).__tree)
    }

    #[inline]
    pub unsafe fn cbegin<U: Copy>(this: *const Self) -> __tree_const_iterator<_Key, *mut U>
    where
        Self: maglev_known_node_aspects::Begin<*const Self, __tree_const_iterator<_Key, *mut U>>,
    {
        <Self as maglev_known_node_aspects::Begin<*const Self, __tree_const_iterator<_Key, *mut U>>>::begin(this)
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool
    where
        T: Size,
    {
        <T as Size>::size(&raw const (*this).__tree) == 0
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize
    where
        T: Size,
    {
        <T as Size>::size(&raw const (*this).__tree)
    }

    #[inline]
    pub unsafe fn insert_copy<U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        __v: *const _Key,
    ) -> pair<__tree_const_iterator<_Key, *mut U>, bool>
    where
        T: EmplaceUnique<*const _Key, _Key, U, *const _Key, _Key, V, W, X, ()>,
    {
        pair::<__tree_const_iterator<_Key, *mut U>, bool>::from_pair(<T as EmplaceUnique<
            *const _Key,
            _Key,
            U,
            *const _Key,
            _Key,
            V,
            W,
            X,
            (),
        >>::__emplace_unique(
            &raw mut (*this).__tree, __v
        ))
    }

    #[inline]
    pub unsafe fn insert_copy_with_last<_InputIterator: Copy>(
        this: *mut Self,
        __first: _InputIterator,
        __last: _InputIterator,
    ) where
        T: InsertRangeUnique<_InputIterator>,
    {
        <T as InsertRangeUnique<_InputIterator>>::__insert_range_unique(&raw mut (*this).__tree, __first, __last);
    }

    #[inline]
    pub unsafe fn insert<U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        __v: *mut _Key,
    ) -> pair<__tree_const_iterator<_Key, *mut U>, bool>
    where
        T: EmplaceUnique<*mut _Key, _Key, U, _Key, _Key, V, W, X, W>,
    {
        pair::<__tree_const_iterator<_Key, *mut U>, bool>::from_pair(<T as EmplaceUnique<
            *mut _Key,
            _Key,
            U,
            _Key,
            _Key,
            V,
            W,
            X,
            W,
        >>::__emplace_unique(
            &raw mut (*this).__tree, __v
        ))
    }

    #[inline]
    pub unsafe fn erase<U: Copy, V: Copy>(
        this: *mut Self,
        __p: __tree_const_iterator<_Key, *mut U>,
    ) -> __tree_const_iterator<_Key, *mut U>
    where
        T: Erase<_Key, U, V>,
    {
        __tree_const_iterator::from___tree_iterator(<T as Erase<_Key, U, V>>::erase(&raw mut (*this).__tree, __p))
    }

    #[inline]
    pub unsafe fn erase_value<U: Copy, V: Copy>(this: *mut Self, __k: *const _Key) -> usize
    where
        T: EraseUnique<_Key, U, V>,
    {
        <T as EraseUnique<_Key, U, V>>::__erase_unique(&raw mut (*this).__tree, __k)
    }

    #[inline]
    pub unsafe fn find_mut<U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        __k: *const _Key,
    ) -> __tree_const_iterator<_Key, *mut U>
    where
        T: FindCopyAssignable<_Key, _Key, U, V, W>,
    {
        __tree_const_iterator::from___tree_iterator(<T as FindCopyAssignable<_Key, _Key, U, V, W>>::find(
            &raw mut (*this).__tree,
            __k,
        ))
    }

    #[inline]
    pub unsafe fn find<U: Copy, V: Copy, W: Copy>(
        this: *const Self,
        __k: *const _Key,
    ) -> __tree_const_iterator<_Key, *mut U>
    where
        T: Find<_Key, _Key, U, V, W>,
    {
        <T as Find<_Key, _Key, U, V, W>>::find(&raw const (*this).__tree, __k)
    }
}

impl<_Key: Copy, _Allocator: Copy, T: Copy> set<_Key, less<_Key>, _Allocator, T> {
    #[inline]
    pub unsafe fn construct_with_value<U: Copy>(this: *mut Self, __a: U)
    where
        T: Construct<U>,
    {
        <T as Construct<U>>::construct(&raw mut (*this).__tree, __a);
    }

    #[inline]
    pub unsafe fn count<U: Copy>(this: *const Self, __k: *const _Key) -> usize
    where
        T: CountUnique<_Key, U>,
    {
        <T as CountUnique<_Key, U>>::__count_unique(&raw const (*this).__tree, __k)
    }

    #[inline]
    pub unsafe fn contains<U: Copy, V: Copy, W: Copy>(this: *const Self, __k: *const _Key) -> bool
    where
        T: Find<_Key, _Key, U, V, W>,
        Self: maglev_known_node_aspects::End<*const Self, __tree_const_iterator<_Key, *mut U>>,
    {
        ne_tree_const_iterator(
            Self::find::<U, V, W>(this, __k),
            <Self as maglev_known_node_aspects::End<*const Self, __tree_const_iterator<_Key, *mut U>>>::end(this),
        )
    }
}

impl<_Compare: Copy> set<string, _Compare, allocator<string>, __tree<string, _Compare, allocator<string>>> {
    #[inline]
    pub unsafe fn assign_move_string(this: *mut Self, __s: *mut Self) -> *mut Self {
        __tree::assign_move_string_tree(&raw mut (*this).__tree, &raw mut (*__s).__tree);
        this
    }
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
    pub unsafe fn destroy(this: *mut Self) { __tree_2::destroy_2(&raw mut (*this).__tree); }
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
        this: *mut Self,
    ) -> reverse_iterator<
        __tree_const_iterator<SegmentedTableSegment<T, N>, *mut __tree_node_2<SegmentedTableSegment<T, N>>>,
    > {
        reverse_iterator::new(Self::end_mut_2(this))
    }

    #[inline]
    pub unsafe fn rend_mut(
        this: *mut Self,
    ) -> reverse_iterator<
        __tree_const_iterator<SegmentedTableSegment<T, N>, *mut __tree_node_2<SegmentedTableSegment<T, N>>>,
    > {
        reverse_iterator::new(Self::begin_mut_2(this))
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
    pub unsafe fn insert_copy_2(
        this: *mut Self,
        __v: *const _Key,
    ) -> pair<__tree_const_iterator<_Key, *mut __tree_node<_Key, _Key>>, bool>
    where
        unique_ptr_2<__tree_node<_Key, _Key>, __tree_node_destructor<ZoneAllocator<__tree_node<_Key, _Key>>>>:
            rt::Destroy,
        __priority_tag_1: TryKeyExtractionImpl<
                _Key,
                *const _Key,
                _Key,
                __tree_node<_Key, _Key>,
                *const _Key,
                pair<__tree_iterator<_Key, *mut __tree_node<_Key, _Key>>, bool>,
                *const _Key,
            >,
        __tree_2<_Key, _Compare, ZoneAllocator<_Key>, ZoneAllocator<__tree_node<_Key, _Key>>>:
            FindEqualAstRawString<_Key, (), ()>,
    {
        pair::<__tree_const_iterator<_Key, *mut __tree_node<_Key, _Key>>, bool>::from_pair(__tree_2::<
            _Key,
            _Compare,
            ZoneAllocator<_Key>,
            ZoneAllocator<__tree_node<_Key, _Key>>,
        >::__emplace_unique::<
            *const _Key,
            *const _Key,
            _Key,
            (),
            (),
            (),
        >(
            &raw mut (*this).__tree,
            __v,
        ))
    }

    #[inline]
    pub unsafe fn insert_copy_with_last_tree_const_iterator<T: Copy>(
        this: *mut Self,
        __first: __tree_const_iterator<_Key, *mut __tree_node<_Key, _Key>>,
        __last: __tree_const_iterator<_Key, *mut __tree_node<_Key, _Key>>,
    ) where
        unique_ptr_2<__tree_node<_Key, _Key>, __tree_node_destructor<ZoneAllocator<__tree_node<_Key, _Key>>>>:
            rt::Destroy,
        __priority_tag_1: TryKeyExtractionImplString<_Key, *const _Key, *const _Key>,
        _Compare: CallWithValue<_Key, _Key>,
        __tree_2<_Key, _Compare, ZoneAllocator<_Key>, ZoneAllocator<__tree_node<_Key, _Key>>>:
            FindEqualAstRawString<_Key, T, ()>,
    {
        __tree_2::<_Key, _Compare, ZoneAllocator<_Key>, ZoneAllocator<__tree_node<_Key, _Key>>>::__insert_range_unique_2::<T>(&raw mut (*this).__tree, __first, __last);
    }
}

impl SetRegionAllocatorRegionAddressEndOrder {
    #[inline]
    pub unsafe fn upper_bound(
        this: *mut Self,
        __k: *const *mut RegionAllocatorRegion,
    ) -> __tree_const_iterator<
        *mut RegionAllocatorRegion,
        *mut __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
    > {
        __tree_const_iterator::from___tree_iterator(__tree::<
            *mut RegionAllocatorRegion,
            AddressEndOrder,
            allocator<*mut RegionAllocatorRegion>,
        >::__upper_bound_unique_mut_ptr::<
            *mut RegionAllocatorRegion,
            __lazy_synth_three_way_comparator_2<AddressEndOrder, *mut RegionAllocatorRegion>,
            AddressEndOrder,
        >(&raw mut (*this).__tree, __k))
    }
}

impl rt::Destroy for SetStringString {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetStringString) { SetStringString::destroy_4(this) }
}

impl<_Key: Copy, _Compare: Copy> lazy_instance::Construct
    for set<_Key, _Compare, allocator<_Key>, __tree<_Key, _Compare, allocator<_Key>>>
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self) {
        set::<_Key, _Compare, allocator<_Key>, __tree<_Key, _Compare, allocator<_Key>>>::construct(this)
    }
}

pub trait ConstructCopy<T, U>: Sized {
    unsafe fn construct_copy(this: *mut Self, __t: *const Self);
}

impl<_Key: Copy, _Compare: Copy>
    Ctor<
        *mut set<_Key, _Compare, allocator<_Key>, __tree<_Key, _Compare, allocator<_Key>>>,
        0,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
    > for set<_Key, _Compare, allocator<_Key>, __tree<_Key, _Compare, allocator<_Key>>>
{
    #[inline(always)]
    unsafe fn ctor(this: *mut Self, __s: *mut Self) {
        set::<_Key, _Compare, allocator<_Key>, __tree<_Key, _Compare, allocator<_Key>>>::construct_move(this, __s)
    }
}

pub trait Construct<T>: Sized {
    unsafe fn construct(this: *mut Self, __a: T);
}

pub trait Destroy<T, U>: Sized {
    unsafe fn destroy(this: *mut Self);
}

impl<_Key: Copy, _Compare: Copy, _Allocator: Copy, T: Copy> Dtor<(), (), (), 0, 0, 0>
    for set<_Key, _Compare, _Allocator, T>
where
    T: Destroy<__tree_node_2<_Key>, ()>,
{
    #[inline(always)]
    unsafe fn dtor(this: *mut Self) { set::<_Key, _Compare, _Allocator, T>::destroy_2(this) }
}

impl<_Key: Copy>
    maglev_known_node_aspects::Begin<
        *const set<_Key, less<_Key>, allocator<_Key>, __tree<_Key, less<_Key>, allocator<_Key>>>,
        __tree_const_iterator<_Key, *mut __tree_node_2<_Key>>,
    > for set<_Key, less<_Key>, allocator<_Key>, __tree<_Key, less<_Key>, allocator<_Key>>>
{
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> __tree_const_iterator<_Key, *mut __tree_node_2<_Key>> {
        set::<_Key, less<_Key>, allocator<_Key>, __tree<_Key, less<_Key>, allocator<_Key>>>::begin_2(this)
    }
}

impl<_Key: Copy, _Compare: Copy, _Allocator: Copy, T: Copy>
    maglev_known_node_aspects::Begin<
        *const set<_Key, _Compare, _Allocator, T>,
        __tree_const_iterator<_Key, *mut __tree_node<_Key, _Key>>,
    > for set<_Key, _Compare, _Allocator, T>
where
    T: Begin_2<_Key, __tree_node<_Key, _Key>>,
{
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> __tree_const_iterator<_Key, *mut __tree_node<_Key, _Key>> {
        set::<_Key, _Compare, _Allocator, T>::begin(this)
    }
}

impl<_Key: Copy>
    maglev_known_node_aspects::End<
        *const set<_Key, less<_Key>, allocator<_Key>, __tree<_Key, less<_Key>, allocator<_Key>>>,
        __tree_const_iterator<_Key, *mut __tree_node_2<_Key>>,
    > for set<_Key, less<_Key>, allocator<_Key>, __tree<_Key, less<_Key>, allocator<_Key>>>
{
    #[inline(always)]
    unsafe fn end(this: *const Self) -> __tree_const_iterator<_Key, *mut __tree_node_2<_Key>> {
        set::<_Key, less<_Key>, allocator<_Key>, __tree<_Key, less<_Key>, allocator<_Key>>>::end_2(this)
    }
}

impl<_Key: Copy, _Compare: Copy, _Allocator: Copy, T: Copy>
    maglev_known_node_aspects::End<
        *const set<_Key, _Compare, _Allocator, T>,
        __tree_const_iterator<_Key, *mut __tree_node<_Key, _Key>>,
    > for set<_Key, _Compare, _Allocator, T>
where
    T: End_2<_Key, __tree_node<_Key, _Key>>,
{
    #[inline(always)]
    unsafe fn end(this: *const Self) -> __tree_const_iterator<_Key, *mut __tree_node<_Key, _Key>> {
        set::<_Key, _Compare, _Allocator, T>::end(this)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize>
    Rbegin_3<__tree_const_iterator<SegmentedTableSegment<T, N>, *mut __tree_node_2<SegmentedTableSegment<T, N>>>>
    for set<
        SegmentedTableSegment<T, N>,
        less<SegmentedTableSegment<T, N>>,
        allocator<SegmentedTableSegment<T, N>>,
        __tree<SegmentedTableSegment<T, N>, less<SegmentedTableSegment<T, N>>, allocator<SegmentedTableSegment<T, N>>>,
    >
{
    #[inline(always)]
    unsafe fn rbegin(
        this: *mut Self,
    ) -> reverse_iterator<
        __tree_const_iterator<SegmentedTableSegment<T, N>, *mut __tree_node_2<SegmentedTableSegment<T, N>>>,
    > {
        set::<
            SegmentedTableSegment<T, N>,
            less<SegmentedTableSegment<T, N>>,
            allocator<SegmentedTableSegment<T, N>>,
            __tree<
                SegmentedTableSegment<T, N>,
                less<SegmentedTableSegment<T, N>>,
                allocator<SegmentedTableSegment<T, N>>,
            >,
        >::rbegin_mut(this)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize>
    Rend_3<__tree_const_iterator<SegmentedTableSegment<T, N>, *mut __tree_node_2<SegmentedTableSegment<T, N>>>>
    for set<
        SegmentedTableSegment<T, N>,
        less<SegmentedTableSegment<T, N>>,
        allocator<SegmentedTableSegment<T, N>>,
        __tree<SegmentedTableSegment<T, N>, less<SegmentedTableSegment<T, N>>, allocator<SegmentedTableSegment<T, N>>>,
    >
{
    #[inline(always)]
    unsafe fn rend(
        this: *mut Self,
    ) -> reverse_iterator<
        __tree_const_iterator<SegmentedTableSegment<T, N>, *mut __tree_node_2<SegmentedTableSegment<T, N>>>,
    > {
        set::<
            SegmentedTableSegment<T, N>,
            less<SegmentedTableSegment<T, N>>,
            allocator<SegmentedTableSegment<T, N>>,
            __tree<
                SegmentedTableSegment<T, N>,
                less<SegmentedTableSegment<T, N>>,
                allocator<SegmentedTableSegment<T, N>>,
            >,
        >::rend_mut(this)
    }
}

pub trait EmplaceUnique<T, _Tp, U, _Args0, V, W, X, Y, Z>: Sized {
    unsafe fn __emplace_unique(this: *mut Self, __args: T) -> pair<__tree_iterator<_Tp, *mut U>, bool>;
}

pub trait InsertRangeUnique<_InIter>: Sized {
    unsafe fn __insert_range_unique(this: *mut Self, __first: _InIter, __last: _InIter);
}

pub trait EraseUnique<_Key, T, U>: Sized {
    unsafe fn __erase_unique(this: *mut Self, __k: *const _Key) -> usize;
}

pub trait FindCopyAssignable<_Key, _Tp, T, U, V>: Sized {
    unsafe fn find(this: *mut Self, __key: *const _Key) -> __tree_iterator<_Tp, *mut T>;
}

pub trait Find<_Key, _Tp, T, U, V>: Sized {
    unsafe fn find(this: *const Self, __key: *const _Key) -> __tree_const_iterator<_Tp, *mut T>;
}

pub trait CountUnique<_Key, T>: Sized {
    unsafe fn __count_unique(this: *const Self, __k: *const _Key) -> usize;
}

#[inline]
pub unsafe fn eq<_Key: Copy, _Compare: Copy, T: Copy>(
    __x: *const set<_Key, _Compare, allocator<_Key>, __tree<_Key, _Compare, allocator<_Key>>>,
    __y: *const set<_Key, _Compare, allocator<_Key>, __tree<_Key, _Compare, allocator<_Key>>>,
) -> bool
where
    __equal_to: algorithm::CallWithLhs<_Key, _Key, bool, _Key, _Key>,
    T: GetValue<_Key>,
    set<_Key, _Compare, allocator<_Key>, __tree<_Key, _Compare, allocator<_Key>>>: maglev_known_node_aspects::Begin<
            *const set<_Key, _Compare, allocator<_Key>, __tree<_Key, _Compare, allocator<_Key>>>,
            __tree_const_iterator<_Key, *mut T>,
        > + maglev_known_node_aspects::End<
            *const set<_Key, _Compare, allocator<_Key>, __tree<_Key, _Compare, allocator<_Key>>>,
            __tree_const_iterator<_Key, *mut T>,
        >,
{
    set::size(__x) == set::size(__y) && equal::<__tree_const_iterator<_Key, *mut T>, __tree_const_iterator<_Key, *mut T>, __tree_const_iterator<_Key, *mut T>, _, UnwrapIterImplFalse<__tree_const_iterator<_Key, *mut T>>, UnwrapIterImplFalse<__tree_const_iterator<_Key, *mut T>>>(<set<_Key, _Compare, allocator<_Key>, __tree<_Key, _Compare, allocator<_Key>>> as maglev_known_node_aspects::Begin<*const set<_Key, _Compare, allocator<_Key>, __tree<_Key, _Compare, allocator<_Key>>>, __tree_const_iterator<_Key, *mut T>>>::begin(__x), <set<_Key, _Compare, allocator<_Key>, __tree<_Key, _Compare, allocator<_Key>>> as maglev_known_node_aspects::End<*const set<_Key, _Compare, allocator<_Key>, __tree<_Key, _Compare, allocator<_Key>>>, __tree_const_iterator<_Key, *mut T>>>::end(__x), <set<_Key, _Compare, allocator<_Key>, __tree<_Key, _Compare, allocator<_Key>>> as maglev_known_node_aspects::Begin<*const set<_Key, _Compare, allocator<_Key>, __tree<_Key, _Compare, allocator<_Key>>>, __tree_const_iterator<_Key, *mut T>>>::begin(__y))
}

impl<_Key: Copy, _Compare: Copy, T: Copy>
    EqWithValue<
        set<_Key, _Compare, allocator<_Key>, __tree<_Key, _Compare, allocator<_Key>>>,
        _Key,
        _Compare,
        allocator<_Key>,
        T,
    > for *const set<_Key, _Compare, allocator<_Key>, __tree<_Key, _Compare, allocator<_Key>>>
where
    __equal_to: algorithm::CallWithLhs<_Key, _Key, bool, _Key, _Key>,
    T: GetValue<_Key>,
    set<_Key, _Compare, allocator<_Key>, __tree<_Key, _Compare, allocator<_Key>>>: maglev_known_node_aspects::Begin<Self, __tree_const_iterator<_Key, *mut T>>
        + maglev_known_node_aspects::End<Self, __tree_const_iterator<_Key, *mut T>>,
{
    #[inline(always)]
    unsafe fn eq(__x: Self, __y: Self) -> bool { eq::<_Key, _Compare, T>(__x, __y) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct multiset<_Key, _Compare = less<_Key>, _Allocator = allocator<_Key>, T = __tree<_Key, _Compare, _Allocator>> {
    pub __tree: T,
    pub _of: PhantomData<(_Key, _Compare, _Allocator)>,
}

#[cfg(feature = "v8")]
pub type MultisetLiveRange =
    multiset<*mut LiveRange, UnhandledLiveRangeOrdering, ZoneAllocator<*mut LiveRange>, TreeLiveRange>;

impl<T: Copy, _Compare: Copy, _Allocator: Copy, U: Copy> multiset<*mut T, _Compare, _Allocator, U> {
    #[inline]
    pub unsafe fn insert<V: Copy>(
        this: *mut Self,
        __v: V,
    ) -> __tree_const_iterator<*mut T, *mut __tree_node<*mut T, *mut T>>
    where
        U: EmplaceMulti<V, *mut T, *mut T, *const *mut T>,
    {
        __tree_const_iterator::from___tree_iterator(
            <U as EmplaceMulti<V, *mut T, *mut T, *const *mut T>>::__emplace_multi(&raw mut (*this).__tree, __v),
        )
    }
}

pub trait EmplaceMulti<T, _Tp, U, _Args0>: Sized {
    unsafe fn __emplace_multi(this: *mut Self, __args: T) -> __tree_iterator<_Tp, *mut __tree_node<_Tp, U>>;
}

#[cfg(feature = "libv8.so")]
#[path = "../embed/lib/set.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
