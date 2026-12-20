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

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser;
use crate::lib::{tree, utility};
use crate::lib::algorithm::{UnwrapIterImplFalse, __equal_to, equal};
use crate::lib::functional::{LessStringView, LessVoid, less};
use crate::lib::hash_table::Call_4;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::reverse_iterator;
use crate::lib::memory::{AllocatorStringViewBasicStringView, allocator, shared_ptr, unique_ptr_2};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tree::{
    Begin, Begin_2, Call, Construct, ConstructCopy, ConstructNode, Construct_6, CopyConstructTree, CountUnique,
    EmplaceMulti_2, EmplaceUnique_2, EmplaceUnique_3, End, End_2, Erase, EraseUnique, Find, FindEqual, FindEqual_2,
    Find_2, GetValue, InsertRangeUnique, Size, TreeAddressEndOrder, TreeConstIteratorRegionAllocatorRegion, TreeF32,
    TreeF64F64, TreeI16, TreeI32I32Allocator, TreeI64, TreeI8, TreeI8CharTraitsString, TreeI8CharTraitsStringView,
    TreeI8CharTraitsVoid, TreeInsertRangeUniqueClosure, TreeInsertRangeUniqueClosure_2, TreeIsize,
    TreeSizeAddressOrder, TreeStartAddressLess, TreeU16, TreeU32U32Allocator, TreeU64, TreeU8U8,
    TreeUsizeUsizeAllocator, TreeVoid, __tree, __tree_2, __tree_const_iterator, __tree_iterator, __tree_node,
    __tree_node_2, __tree_node_destructor, __tree_tree_deleter, ne_tree_const_iterator,
};
use crate::lib::tuple::tuple_2;
use crate::lib::type_traits::Invoke;
use crate::lib::utility::{
    Greater, Less, TryKeyExtraction, __default_three_way_comparator, __lazy_compare_result,
    __lazy_synth_three_way_comparator, pair,
};
use crate::src::base::small_vector;
use crate::src::base::address_region::{AddressRegion, StartAddressLess};
use crate::src::base::region_allocator::{AddressEndOrder, RegionAllocatorRegion, SizeAddressOrder};
use crate::src::base::small_vector::{Rbegin, Rend};
use crate::src::handles::handles::Handle;
use crate::src::sandbox::segmented_table::SegmentedTableSegment;
#[cfg(feature = "shell")]
use crate::lib::tree::TreeWorker;
#[cfg(feature = "shell")]
use crate::src::d8::d8::Worker;
#[cfg(feature = "testing")]
use crate::lib::tree::{TreeExpectationLess, TreeUntypedFunctionMockerBase};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    Expectation, ExpectationLess, UntypedFunctionMockerBase,
};
#[cfg(feature = "torque_base")]
use crate::lib::functional::LessTorqueMacro;
#[cfg(feature = "torque_base")]
use crate::lib::memory::AllocatorTorqueMacro;
#[cfg(feature = "torque_base")]
use crate::lib::tree::{
    TreeCppInclude, TreeItem, TreeSourceIdSourceId, TreeSourceIdTorqueMacro, TreeSourcePositionSourcePosition,
    TreeTypeLess,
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
    TreeBasePage, TreeCompareOperandModuloType, TreeCopyAssignable, TreeI32I32RecyclingZoneAllocator,
    TreeI8CharTraitsLengthThenLex, TreeMoveAssignable, TreeNodePtrNodePtrAllocator_2, TreeNormalPage,
    TreeNotAssignable, TreeOpIndexOpIndexAllocator, TreePositionTableEntryComparer, TreeRuneRangeLess, TreeSmi,
    TreeUsizeUsizeStrongRootAllocator,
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
use crate::lib::functional::{
    LessSegmentedTableSegment, LessSegmentedTableSegment_2, LessSegmentedTableSegment_3, LessSegmentedTableSegment_4,
    LessValueNode,
};
#[cfg(feature = "v8")]
use crate::lib::memory::{
    AllocatorSegmentedTableSegment, AllocatorSegmentedTableSegment_2, AllocatorSegmentedTableSegment_3,
    AllocatorSegmentedTableSegment_4,
};
#[cfg(feature = "v8")]
use crate::lib::tree::{
    TreeAccessorPair, TreeBasicBlockBasicBlock, TreeBlockCmp, TreeCandidateCompare, TreeElementsKind,
    TreeHeapObjectHeader, TreeI32ValueNode, TreeI32ZoneIntAllocator, TreeImplComparator, TreeInlinedAllocationPtr,
    TreeMemoryChunk, TreeModuleRequestComparer, TreeNativeModuleSharedPtr, TreeNodePtrNodePtrAllocator,
    TreeNodePtrNodePtrZoneAllocator, TreeOldToNewRememberedSetStruct, TreeOpIndexOpIndexZoneAllocator,
    TreeOperandAsKeyLess, TreePropertyKey, TreeRpoNumberRpoNumberAllocator, TreeRpoNumberRpoNumberZoneAllocator,
    TreeSegmentedTableSegment, TreeSegmentedTableSegment_2, TreeSegmentedTableSegment_3, TreeSegmentedTableSegment_4,
    TreeSourceTextModule, TreeStoreOp, TreeString16, TreeU32U32ZoneAllocator, TreeUnhandledLiveRangeOrdering,
    TreeValueNode, TreeVariable,
};
#[cfg(feature = "v8")]
use crate::src::ast::modules::{AstModuleRequest, ModuleRequestComparer};
#[cfg(feature = "v8")]
use crate::src::ast::variables::Variable;
#[cfg(feature = "v8")]
use crate::src::codegen::source_position_table::PositionTableEntry;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::{CompareOperandModuloType, InstructionOperand, RpoNumber};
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
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_page::BasePage;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::marking_worklists::WeakCallbackItem;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::remembered_set::OldToNewRememberedSetStruct;
#[cfg(feature = "v8")]
use crate::src::heap::heap::StrongRootAllocatorUsize;
#[cfg(feature = "v8")]
use crate::src::heap::memory_chunk::MemoryChunk;
#[cfg(feature = "v8")]
use crate::src::heap::normal_page::NormalPage;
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
use crate::src::objects::tagged::{Tagged, TaggedSmi};
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_nodes;
#[cfg(feature = "v8")]
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::external_pointer_table::ExternalPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::js_dispatch_table::JSDispatchEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_manager::NativeModule;
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::{RecyclingZoneAllocator, ZoneAllocator, ZoneAllocatorValueNodePtrTuple};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set<_Key, _Compare, _Allocator, T> {
    pub __tree: T,
    pub _of: std::marker::PhantomData<(_Key, _Compare, _Allocator)>,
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
pub type SetAstModuleRequest = set<
    *const AstModuleRequest,
    ModuleRequestComparer,
    ZoneAllocator<*const AstModuleRequest>,
    TreeModuleRequestComparer,
>;

#[cfg(feature = "v8")]
pub type SetBlock = set<*const Block, BlockCmp, ZoneAllocator<*const Block>, TreeBlockCmp>;

#[cfg(feature = "torque_base")]
pub type SetItem = set<*const Item, less<*const Item>, allocator<*const Item>, TreeItem>;

#[cfg(feature = "torque_base")]
pub type SetType = set<*const Type, TypeLess, allocator<*const Type>, TreeTypeLess>;

#[cfg(feature = "unittests")]
pub type SetBasePage = set<*mut BasePage, less<*mut BasePage>, allocator<*mut BasePage>, TreeBasePage>;

#[cfg(feature = "v8")]
pub type SetHeapObjectHeader =
    set<*mut HeapObjectHeader, less<*mut HeapObjectHeader>, allocator<*mut HeapObjectHeader>, TreeHeapObjectHeader>;

#[cfg(feature = "v8")]
pub type SetWeakCallbackItem =
    set<WeakCallbackItem, OldToNewRememberedSetStruct, allocator<WeakCallbackItem>, TreeOldToNewRememberedSetStruct>;

pub type SetF64 = set<f64, less<f64>, allocator<f64>, TreeF64F64>;

pub type SetF32 = set<f32, less<f32>, allocator<f32>, TreeF32>;

pub type SetI32Allocator = set<i32, less<i32>, allocator<i32>, TreeI32I32Allocator>;

#[cfg(feature = "unittests")]
pub type SetI32RecyclingZoneAllocator =
    set<i32, less<i32>, RecyclingZoneAllocator<i32>, TreeI32I32RecyclingZoneAllocator>;

#[cfg(feature = "v8")]
pub type SetZoneIntAllocator = set<i32, less<i32>, ZoneAllocator<i32>, TreeI32ZoneIntAllocator>;

pub type SetI64 = set<i64, less<i64>, allocator<i64>, TreeI64>;

pub type SetIsize = set<isize, less<isize>, allocator<isize>, TreeIsize>;

#[cfg(feature = "unittests")]
pub type SetRuneRange = set<RuneRange, RuneRangeLess, allocator<RuneRange>, TreeRuneRangeLess>;

pub type SetI16 = set<i16, less<i16>, allocator<i16>, TreeI16>;

pub type SetI8 = set<i8, less<i8>, allocator<i8>, TreeI8>;

#[cfg(feature = "torque_base")]
pub type SetTorqueMacro =
    set<pair<*mut TorqueMacro, SourceId>, LessTorqueMacro, AllocatorTorqueMacro, TreeSourceIdTorqueMacro>;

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
    set<basic_string<i8>, LengthThenLex, allocator<basic_string<i8>>, TreeI8CharTraitsLengthThenLex>;

pub type SetStringString =
    set<basic_string<i8>, less<basic_string<i8>>, allocator<basic_string<i8>>, TreeI8CharTraitsString>;

pub type SetStringVoid = set<basic_string<i8>, LessVoid, allocator<basic_string<i8>>, TreeI8CharTraitsVoid>;

pub type SetStringView = set<
    basic_string_view<i8, CharTraitsI8>,
    LessStringView,
    AllocatorStringViewBasicStringView,
    TreeI8CharTraitsStringView,
>;

#[cfg(feature = "v8")]
pub type SetValueNodePtrTupleZoneAllocator =
    set<tuple_2<*mut ValueNode, i32>, LessValueNode, ZoneAllocatorValueNodePtrTuple, TreeI32ValueNode>;

#[cfg(feature = "testing")]
pub type SetExpectation = set<Expectation, ExpectationLess, allocator<Expectation>, TreeExpectationLess>;

#[cfg(feature = "testing")]
pub type SetUntypedFunctionMockerBase = set<
    *mut UntypedFunctionMockerBase,
    less<*mut UntypedFunctionMockerBase>,
    allocator<*mut UntypedFunctionMockerBase>,
    TreeUntypedFunctionMockerBase,
>;

pub type SetU8 = set<u8, less<u8>, allocator<u8>, TreeU8U8>;

pub type SetU32Allocator = set<u32, less<u32>, allocator<u32>, TreeU32U32Allocator>;

#[cfg(feature = "v8")]
pub type SetU32ZoneAllocator = set<u32, less<u32>, ZoneAllocator<u32>, TreeU32U32ZoneAllocator>;

pub type SetU64 = set<u64, less<u64>, allocator<u64>, TreeU64>;

pub type SetUsizeAllocator = set<usize, less<usize>, allocator<usize>, TreeUsizeUsizeAllocator>;

#[cfg(feature = "unittests")]
pub type SetUsizeStrongRootAllocator =
    set<usize, less<usize>, StrongRootAllocatorUsize, TreeUsizeUsizeStrongRootAllocator>;

pub type SetAddressRegion = set<AddressRegion, StartAddressLess, allocator<AddressRegion>, TreeStartAddressLess>;

pub type SetRegionAllocatorRegionAddressEndOrder =
    set<*mut RegionAllocatorRegion, AddressEndOrder, allocator<*mut RegionAllocatorRegion>, TreeAddressEndOrder>;

pub type SetRegionAllocatorRegionSizeAddressOrder =
    set<*mut RegionAllocatorRegion, SizeAddressOrder, allocator<*mut RegionAllocatorRegion>, TreeSizeAddressOrder>;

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
pub type SetPositionTableEntry =
    set<PositionTableEntry, PositionTableEntryComparer, allocator<PositionTableEntry>, TreePositionTableEntryComparer>;

#[cfg(feature = "v8")]
pub type SetSegmentedTableSegment = set<
    SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>,
    LessSegmentedTableSegment,
    AllocatorSegmentedTableSegment,
    TreeSegmentedTableSegment,
>;

#[cfg(feature = "v8")]
pub type SetSegmentedTableSegment_2 = set<
    SegmentedTableSegment<ExternalPointerTableEntry, 536870912>,
    LessSegmentedTableSegment_2,
    AllocatorSegmentedTableSegment_2,
    TreeSegmentedTableSegment_2,
>;

#[cfg(feature = "v8")]
pub type SetSegmentedTableSegment_3 = set<
    SegmentedTableSegment<JSDispatchEntry, 536870912>,
    LessSegmentedTableSegment_3,
    AllocatorSegmentedTableSegment_3,
    TreeSegmentedTableSegment_3,
>;

#[cfg(feature = "v8")]
pub type SetSegmentedTableSegment_4 = set<
    SegmentedTableSegment<TrustedPointerTableEntry, 67108864>,
    LessSegmentedTableSegment_4,
    AllocatorSegmentedTableSegment_4,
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
    TreeImplComparator,
>;

#[cfg(feature = "unittests")]
pub type SetInstructionOperandAllocator =
    set<InstructionOperand, CompareOperandModuloType, allocator<InstructionOperand>, TreeCompareOperandModuloType>;

#[cfg(feature = "v8")]
pub type SetInstructionOperandZoneAllocator =
    set<InstructionOperand, OperandAsKeyLess, ZoneAllocator<InstructionOperand>, TreeOperandAsKeyLess>;

#[cfg(feature = "v8")]
pub type SetJSInliningHeuristicCandidate = set<
    JSInliningHeuristicCandidate,
    CandidateCompare,
    ZoneAllocator<JSInliningHeuristicCandidate>,
    TreeCandidateCompare,
>;

#[cfg(feature = "v8")]
pub type SetNodePtrAllocator = set<*mut Node, less<*mut Node>, allocator<*mut Node>, TreeNodePtrNodePtrAllocator>;

#[cfg(feature = "v8")]
pub type SetNodePtrZoneAllocator =
    set<*mut Node, less<*mut Node>, ZoneAllocator<*mut Node>, TreeNodePtrNodePtrZoneAllocator>;

#[cfg(feature = "v8")]
pub type SetRpoNumberAllocator = set<RpoNumber, less<RpoNumber>, allocator<RpoNumber>, TreeRpoNumberRpoNumberAllocator>;

#[cfg(feature = "v8")]
pub type SetRpoNumberZoneAllocator =
    set<RpoNumber, less<RpoNumber>, ZoneAllocator<RpoNumber>, TreeRpoNumberRpoNumberZoneAllocator>;

#[cfg(feature = "unittests")]
pub type SetOpIndexAllocator = set<OpIndex, less<OpIndex>, allocator<OpIndex>, TreeOpIndexOpIndexAllocator>;

#[cfg(feature = "v8")]
pub type SetOpIndexZoneAllocator = set<OpIndex, less<OpIndex>, ZoneAllocator<OpIndex>, TreeOpIndexOpIndexZoneAllocator>;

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
    TreeInlinedAllocationPtr,
>;

#[cfg(feature = "v8")]
pub type SetPropertyKey = set<PropertyKey, less<PropertyKey>, ZoneAllocator<PropertyKey>, TreePropertyKey>;

#[cfg(feature = "v8")]
pub type SetValueNodePtrZoneAllocator =
    set<*mut ValueNode, less<*mut ValueNode>, ZoneAllocator<*mut ValueNode>, TreeValueNode>;

#[cfg(feature = "unittests")]
pub type SetNodePtrAllocator_2 = set<
    *mut regexp_nodes::Node,
    less<*mut regexp_nodes::Node>,
    allocator<*mut regexp_nodes::Node>,
    TreeNodePtrNodePtrAllocator_2,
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
        __tree::<_Key, _Compare, allocator<_Key>>::construct_move(&raw mut (*this).__tree, &raw mut (*__s).__tree);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_with_il_2(this: *mut Self, __il: initializer_list<_Key>, __comp: _Compare)
    where
        unique_ptr_2<__tree_node<_Key, _Key>, __tree_node_destructor<allocator<__tree_node<_Key, _Key>>>>: rt::Destroy,
        __tree<_Key, _Compare, allocator<_Key>>: ConstructNode<
                _Key,
                unique_ptr_2<__tree_node<_Key, _Key>, __tree_node_destructor<allocator<__tree_node<_Key, _Key>>>>,
                *const _Key,
            >,
        TreeInsertRangeUniqueClosure<
            _Key,
            _Compare,
            allocator<_Key>,
            *const _Key,
            __tree<_Key, _Compare, allocator<_Key>>,
            __tree_node<_Key, _Key>,
        >: TryKeyExtraction<
                _Key,
                _Compare,
                allocator<_Key>,
                *const _Key,
                __tree<_Key, _Compare, allocator<_Key>>,
                __tree_node<_Key, _Key>,
                *const _Key,
                _Key,
                TreeInsertRangeUniqueClosure_2<
                    _Key,
                    _Compare,
                    allocator<_Key>,
                    *const _Key,
                    __tree<_Key, _Compare, allocator<_Key>>,
                    __tree_node<_Key, _Key>,
                >,
            >,
    {
        __tree::<_Key, _Compare, allocator<_Key>>::construct(&raw mut (*this).__tree, __comp);
        Self::insert_with_last::<*const _Key, __tree_node<_Key, _Key>, _Key>(this, __il.begin(), __il.end());
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        __tree::<_Key, _Compare, allocator<_Key>>::destroy_3::<_Key, allocator<__tree_node<_Key, _Key>>>(
            &raw mut (*this).__tree,
        );
    }

    #[inline]
    pub unsafe fn destroy_4(this: *mut Self) {
        __tree::<_Key, _Compare, allocator<_Key>>::destroy_4(&raw mut (*this).__tree);
    }

    #[inline]
    pub unsafe fn insert_2(
        this: *mut Self,
        __v: *const _Key,
    ) -> pair<__tree_const_iterator<_Key, *mut __tree_node<_Key, _Key>>, bool>
    where
        unique_ptr_2<__tree_node<_Key, _Key>, __tree_node_destructor<allocator<__tree_node<_Key, _Key>>>>: rt::Destroy,
        __tree<_Key, _Compare, allocator<_Key>>: FindEqual<_Key, (), ()>
            + ConstructNode<
                _Key,
                unique_ptr_2<__tree_node<_Key, _Key>, __tree_node_destructor<allocator<__tree_node<_Key, _Key>>>>,
                *const _Key,
            >,
    {
        pair::<__tree_const_iterator<_Key, *mut __tree_node<_Key, _Key>>, bool>::from_pair_move::<
            __tree_iterator<_Key, *mut __tree_node<_Key, _Key>>,
        >(__tree::<_Key, _Compare, allocator<_Key>>::__emplace_unique_5::<__tree_node<_Key, _Key>, (), ()>(
            &raw mut (*this).__tree,
            __v,
        ))
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn insert_3(
        this: *mut Self,
        __v: *const _Key,
    ) -> pair<__tree_const_iterator<_Key, *mut __tree_node<_Key, _Key>>, bool>
    where
        unique_ptr_2<__tree_node<_Key, _Key>, __tree_node_destructor<allocator<__tree_node<_Key, _Key>>>>: rt::Destroy,
        __tree<_Key, _Compare, allocator<_Key>>: FindEqual<_Key, (), ()>,
    {
        pair::<__tree_const_iterator<_Key, *mut __tree_node<_Key, _Key>>, bool>::from_pair_move::<
            __tree_iterator<_Key, *mut __tree_node<_Key, _Key>>,
        >(__tree::<_Key, _Compare, allocator<_Key>>::__emplace_unique_7(&raw mut (*this).__tree, __v))
    }

    #[inline]
    pub unsafe fn insert_5(
        this: *mut Self,
        __v: *const _Key,
    ) -> pair<__tree_const_iterator<_Key, *mut __tree_node_2<_Key>>, bool>
    where
        unique_ptr_2<__tree_node_2<_Key>, __tree_node_destructor<allocator<__tree_node_2<_Key>>>>: rt::Destroy,
        __tree<_Key, _Compare, allocator<_Key>>: FindEqual<_Key, (), ()>
            + ConstructNode<
                _Key,
                unique_ptr_2<__tree_node_2<_Key>, __tree_node_destructor<allocator<__tree_node_2<_Key>>>>,
                *const _Key,
            >,
    {
        pair::<__tree_const_iterator<_Key, *mut __tree_node_2<_Key>>, bool>::from_pair_move::<
            __tree_iterator<_Key, *mut __tree_node_2<_Key>>,
        >(__tree::<_Key, _Compare, allocator<_Key>>::__emplace_unique_5::<__tree_node_2<_Key>, (), ()>(
            &raw mut (*this).__tree,
            __v,
        ))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn insert_tree_const_iterator(
        this: *mut Self,
        __p: __tree_const_iterator<_Key, *mut __tree_node<_Key, _Key>>,
        __v: *const _Key,
    ) -> __tree_const_iterator<_Key, *mut __tree_node<_Key, _Key>>
    where
        unique_ptr_2<__tree_node<_Key, _Key>, __tree_node_destructor<allocator<__tree_node<_Key, _Key>>>>: rt::Destroy,
        __tree<_Key, _Compare, allocator<_Key>>: FindEqual_2<_Key, __tree_node<_Key, _Key>>,
    {
        __tree_const_iterator::<_Key, *mut __tree_node<_Key, _Key>>::from___tree_iterator(
            __tree::<_Key, _Compare, allocator<_Key>>::__emplace_hint_unique(&raw mut (*this).__tree, __p, __v).first,
        )
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn insert_move(
        this: *mut Self,
        __v: *mut _Key,
    ) -> pair<__tree_const_iterator<_Key, *mut __tree_node<_Key, _Key>>, bool>
    where
        unique_ptr_2<__tree_node<_Key, _Key>, __tree_node_destructor<allocator<__tree_node<_Key, _Key>>>>: rt::Destroy,
        __tree<_Key, _Compare, allocator<_Key>>: FindEqual<_Key, (), ()>
            + ConstructNode<
                *mut _Key,
                unique_ptr_2<__tree_node<_Key, _Key>, __tree_node_destructor<allocator<__tree_node<_Key, _Key>>>>,
                _Key,
            >,
    {
        pair::<__tree_const_iterator<_Key, *mut __tree_node<_Key, _Key>>, bool>::from_pair_move::<
            __tree_iterator<_Key, *mut __tree_node<_Key, _Key>>,
        >(__tree::<_Key, _Compare, allocator<_Key>>::__emplace_unique_move_2(&raw mut (*this).__tree, __v))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn insert_tree_const_iterator_move<T: Copy>(
        this: *mut Self,
        __p: __tree_const_iterator<_Key, *mut T>,
        __v: *mut _Key,
    ) -> __tree_const_iterator<_Key, *mut T>
    where
        unique_ptr_2<T, __tree_node_destructor<allocator<T>>>: rt::Destroy,
        __tree<_Key, _Compare, allocator<_Key>>: FindEqual_2<_Key, T>,
        T: Construct<allocator<T>, _Key, allocator<T>, _Key>,
    {
        __tree_const_iterator::<_Key, *mut T>::from___tree_iterator(
            __tree::<_Key, _Compare, allocator<_Key>>::__emplace_hint_unique_move::<T>(
                &raw mut (*this).__tree,
                __p,
                __v,
            )
            .first,
        )
    }

    #[inline]
    pub unsafe fn clear_2(this: *mut Self) {
        __tree::<_Key, _Compare, allocator<_Key>>::clear(&raw mut (*this).__tree);
    }

    #[inline]
    pub unsafe fn clear<T: Copy>(this: *mut Self)
    where
        __tree_tree_deleter<_Key, _Compare, allocator<_Key>, allocator<T>>: Call_4<T, ()>,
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
        __tree_const_iterator::<_Key, *mut __tree_node<_Key, _Key>>::from___tree_iterator(__tree::<
            _Key,
            _Compare,
            allocator<_Key>,
        >::__lower_bound_unique::<
            _Key,
            _Key,
            __lazy_synth_three_way_comparator<_Compare, _Key>,
            _Compare,
        >(
            &raw mut (*this).__tree,
            __k,
        ))
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, _Compare: Copy, T: Copy>
    set<_Key, _Compare, ZoneAllocator<_Key>, __tree_2<_Key, _Compare, ZoneAllocator<_Key>, ZoneAllocator<T>>>
{
    #[inline]
    pub unsafe fn construct_with_comp_comp(this: *mut Self, __comp: _Compare, __a: ZoneAllocator<_Key>) {
        __tree_2::<_Key, _Compare, ZoneAllocator<_Key>, ZoneAllocator<T>>::construct_with_a(
            &raw mut (*this).__tree,
            __comp,
            __a,
        );
    }
}

impl<_Key: Copy> set<_Key, less<_Key>, allocator<_Key>, __tree<_Key, less<_Key>, allocator<_Key>>> {
    #[inline]
    pub unsafe fn construct_copy_2(this: *mut Self, __s: *const Self)
    where
        __tree<_Key, less<_Key>, allocator<_Key>>: CopyConstructTree<__tree_node_2<_Key>, ()>,
    {
        __tree::<_Key, less<_Key>, allocator<_Key>>::construct_copy_tree(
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
        TreeInsertRangeUniqueClosure<
            _Key,
            less<_Key>,
            allocator<_Key>,
            *const _Key,
            __tree<_Key, less<_Key>, allocator<_Key>>,
            __tree_node_2<_Key>,
        >: Call<_Key>,
    {
        __tree::<_Key, less<_Key>, allocator<_Key>>::construct(&raw mut (*this).__tree, __comp);
        Self::insert_with_last::<*const _Key, __tree_node_2<_Key>, _Key>(this, __il.begin(), __il.end());
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, __s: *mut Self) -> *mut Self {
        __tree::<_Key, less<_Key>, allocator<_Key>>::assign_move(&raw mut (*this).__tree, &raw mut (*__s).__tree);
        this
    }

    #[inline]
    pub unsafe fn assign_move_set_move<T: Copy>(this: *mut Self, __s: *mut Self) -> *mut Self
    where
        __tree_tree_deleter<_Key, less<_Key>, allocator<_Key>, allocator<T>>: Call_4<T, ()>,
    {
        __tree::<_Key, less<_Key>, allocator<_Key>>::assign_move_tree_move::<T>(
            &raw mut (*this).__tree,
            &raw mut (*__s).__tree,
        );
        this
    }

    #[inline]
    pub unsafe fn destroy_6(this: *mut Self)
    where
        _Key: Destroy<(), (), (), 0, 0, 0>,
    {
        __tree::<_Key, less<_Key>, allocator<_Key>>::destroy(&raw mut (*this).__tree);
    }

    #[inline]
    pub unsafe fn destroy_7(this: *mut Self) {
        __tree::<_Key, less<_Key>, allocator<_Key>>::destroy_15(&raw mut (*this).__tree);
    }

    #[inline]
    pub unsafe fn begin_const_2(this: *const Self) -> __tree_const_iterator<_Key, *mut __tree_node_2<_Key>> {
        __tree::<_Key, less<_Key>, allocator<_Key>>::begin_const::<__tree_node_2<_Key>>(&raw const (*this).__tree)
    }

    #[inline]
    pub unsafe fn end_const_2(this: *const Self) -> __tree_const_iterator<_Key, *mut __tree_node_2<_Key>> {
        __tree::<_Key, less<_Key>, allocator<_Key>>::end_const::<__tree_node_2<_Key>>(&raw const (*this).__tree)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn insert_4(
        this: *mut Self,
        __v: *const _Key,
    ) -> pair<__tree_const_iterator<_Key, *mut __tree_node_2<_Key>>, bool>
    where
        unique_ptr_2<__tree_node_2<_Key>, __tree_node_destructor<allocator<__tree_node_2<_Key>>>>: rt::Destroy,
        __default_three_way_comparator<_Key>: utility::Call<_Key, _Key>,
        __tree<_Key, less<_Key>, allocator<_Key>>: ConstructNode<
                _Key,
                unique_ptr_2<__tree_node_2<_Key>, __tree_node_destructor<allocator<__tree_node_2<_Key>>>>,
                *const _Key,
            >,
    {
        pair::<__tree_const_iterator<_Key, *mut __tree_node_2<_Key>>, bool>::from_pair_move::<
            __tree_iterator<_Key, *mut __tree_node_2<_Key>>,
        >(__tree::<_Key, less<_Key>, allocator<_Key>>::__emplace_unique_8(&raw mut (*this).__tree, __v))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn insert_move_move(
        this: *mut Self,
        __v: *mut _Key,
    ) -> pair<__tree_const_iterator<_Key, *mut __tree_node_2<_Key>>, bool>
    where
        unique_ptr_2<__tree_node_2<_Key>, __tree_node_destructor<allocator<__tree_node_2<_Key>>>>: rt::Destroy,
        __default_three_way_comparator<_Key>: utility::Call<_Key, _Key>,
        __tree<_Key, less<_Key>, allocator<_Key>>: ConstructNode<
                _Key,
                unique_ptr_2<__tree_node_2<_Key>, __tree_node_destructor<allocator<__tree_node_2<_Key>>>>,
                _Key,
            >,
    {
        pair::<__tree_const_iterator<_Key, *mut __tree_node_2<_Key>>, bool>::from_pair_move::<
            __tree_iterator<_Key, *mut __tree_node_2<_Key>>,
        >(__tree::<_Key, less<_Key>, allocator<_Key>>::__emplace_unique_4::<_Key>(&raw mut (*this).__tree, __v))
    }

    #[inline]
    pub unsafe fn erase_k_2(this: *mut Self, __k: *const _Key) -> usize
    where
        __default_three_way_comparator<_Key>: utility::Call<_Key, _Key>,
    {
        __tree::<_Key, less<_Key>, allocator<_Key>>::__erase_unique_2(&raw mut (*this).__tree, __k)
    }

    /// set operations:
    #[inline]
    pub unsafe fn find_2(this: *mut Self, __k: *const _Key) -> __tree_const_iterator<_Key, *mut __tree_node_2<_Key>>
    where
        __default_three_way_comparator<_Key>: utility::Call<_Key, _Key>,
    {
        __tree_const_iterator::<_Key, *mut __tree_node_2<_Key>>::from___tree_iterator(__tree::<
            _Key,
            less<_Key>,
            allocator<_Key>,
        >::find_2(
            &raw mut (*this).__tree, __k
        ))
    }

    #[inline]
    pub unsafe fn find_const_2(
        this: *const Self,
        __k: *const _Key,
    ) -> __tree_const_iterator<_Key, *mut __tree_node_2<_Key>>
    where
        __default_three_way_comparator<_Key>: utility::Call<_Key, _Key>,
    {
        __tree::<_Key, less<_Key>, allocator<_Key>>::find_const_2(&raw const (*this).__tree, __k)
    }

    #[inline]
    pub unsafe fn count_2(this: *const Self, __k: *const _Key) -> usize
    where
        __default_three_way_comparator<_Key>: utility::Call<_Key, _Key>,
    {
        __tree::<_Key, less<_Key>, allocator<_Key>>::__count_unique(&raw const (*this).__tree, __k)
    }
}

impl<_Key: Copy, _Compare: Copy, _Allocator: Copy, T: Copy> set<_Key, _Compare, _Allocator, T> {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, __s: *const Self)
    where
        T: ConstructCopy<()>,
    {
        <T as ConstructCopy<()>>::construct_copy(&raw mut (*this).__tree, &raw const (*__s).__tree);
    }

    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        T: tree::Destroy<__tree_node_2<_Key>, ()>,
    {
        <T as tree::Destroy<__tree_node_2<_Key>, ()>>::destroy(&raw mut (*this).__tree);
    }

    #[inline]
    pub unsafe fn destroy_3(this: *mut Self)
    where
        T: tree::Destroy<__tree_node<_Key, _Key>, ()>,
    {
        <T as tree::Destroy<__tree_node<_Key, _Key>, ()>>::destroy(&raw mut (*this).__tree);
    }

    #[inline]
    pub unsafe fn begin_2(this: *mut Self) -> __tree_const_iterator<_Key, *mut __tree_node_2<_Key>>
    where
        T: Begin<_Key, __tree_node_2<_Key>>,
    {
        __tree_const_iterator::<_Key, *mut __tree_node_2<_Key>>::from___tree_iterator(<T as Begin<
            _Key,
            __tree_node_2<_Key>,
        >>::begin(
            &raw mut (*this).__tree
        ))
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_const_iterator<_Key, *mut __tree_node<_Key, _Key>>
    where
        T: Begin<_Key, __tree_node<_Key, _Key>>,
    {
        __tree_const_iterator::<_Key, *mut __tree_node<_Key, _Key>>::from___tree_iterator(<T as Begin<
            _Key,
            __tree_node<_Key, _Key>,
        >>::begin(
            &raw mut (*this).__tree
        ))
    }

    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __tree_const_iterator<_Key, *mut __tree_node<_Key, _Key>>
    where
        T: Begin_2<_Key, __tree_node<_Key, _Key>>,
    {
        <T as Begin_2<_Key, __tree_node<_Key, _Key>>>::begin(&raw const (*this).__tree)
    }

    #[inline]
    pub unsafe fn end_2(this: *mut Self) -> __tree_const_iterator<_Key, *mut __tree_node_2<_Key>>
    where
        T: End<_Key, __tree_node_2<_Key>>,
    {
        __tree_const_iterator::<_Key, *mut __tree_node_2<_Key>>::from___tree_iterator(<T as End<
            _Key,
            __tree_node_2<_Key>,
        >>::end(
            &raw mut (*this).__tree
        ))
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_const_iterator<_Key, *mut __tree_node<_Key, _Key>>
    where
        T: End<_Key, __tree_node<_Key, _Key>>,
    {
        __tree_const_iterator::<_Key, *mut __tree_node<_Key, _Key>>::from___tree_iterator(<T as End<
            _Key,
            __tree_node<_Key, _Key>,
        >>::end(
            &raw mut (*this).__tree
        ))
    }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __tree_const_iterator<_Key, *mut __tree_node<_Key, _Key>>
    where
        T: End_2<_Key, __tree_node<_Key, _Key>>,
    {
        <T as End_2<_Key, __tree_node<_Key, _Key>>>::end(&raw const (*this).__tree)
    }

    #[inline]
    pub unsafe fn cbegin<U: Copy>(this: *const Self) -> __tree_const_iterator<_Key, *mut U>
    where
        Self: small_vector::Begin<*const Self, __tree_const_iterator<_Key, *mut U>>,
    {
        <Self as small_vector::Begin<*const Self, __tree_const_iterator<_Key, *mut U>>>::begin(this)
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
    pub unsafe fn insert<U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        __v: *const _Key,
    ) -> pair<__tree_const_iterator<_Key, *mut U>, bool>
    where
        T: EmplaceUnique_3<*const _Key, _Key, U, *const _Key, V, X, (), ()>,
    {
        pair::<__tree_const_iterator<_Key, *mut U>, bool>::from_pair_move::<__tree_iterator<_Key, *mut U>>(
            <T as EmplaceUnique_3<*const _Key, _Key, U, *const _Key, V, X, (), ()>>::__emplace_unique(
                &raw mut (*this).__tree,
                __v,
            ),
        )
    }

    #[inline]
    pub unsafe fn insert_with_last<_InputIterator: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        __first: _InputIterator,
        __last: _InputIterator,
    ) where
        T: InsertRangeUnique<_InputIterator, U, V>,
    {
        <T as InsertRangeUnique<_InputIterator, U, V>>::__insert_range_unique(&raw mut (*this).__tree, __first, __last);
    }

    #[inline]
    pub unsafe fn insert_move_move_2<U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        __v: *mut _Key,
    ) -> pair<__tree_const_iterator<_Key, *mut U>, bool>
    where
        T: EmplaceUnique_2<_Key, U, _Key, V, W, X>,
    {
        pair::<__tree_const_iterator<_Key, *mut U>, bool>::from_pair_move::<__tree_iterator<_Key, *mut U>>(
            <T as EmplaceUnique_2<_Key, U, _Key, V, W, X>>::__emplace_unique(&raw mut (*this).__tree, __v),
        )
    }

    #[inline]
    pub unsafe fn erase<U: Copy, V: Copy>(
        this: *mut Self,
        __p: __tree_const_iterator<_Key, *mut U>,
    ) -> __tree_const_iterator<_Key, *mut U>
    where
        T: Erase<_Key, U, V>,
    {
        __tree_const_iterator::<_Key, *mut U>::from___tree_iterator(<T as Erase<_Key, U, V>>::erase(
            &raw mut (*this).__tree,
            __p,
        ))
    }

    #[inline]
    pub unsafe fn erase_k<U: Copy, V: Copy>(this: *mut Self, __k: *const _Key) -> usize
    where
        T: EraseUnique<_Key, U, V>,
    {
        <T as EraseUnique<_Key, U, V>>::__erase_unique(&raw mut (*this).__tree, __k)
    }

    #[inline]
    pub unsafe fn find<U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        __k: *const _Key,
    ) -> __tree_const_iterator<_Key, *mut U>
    where
        T: Find_2<_Key, _Key, U, V, W>,
    {
        __tree_const_iterator::<_Key, *mut U>::from___tree_iterator(<T as Find_2<_Key, _Key, U, V, W>>::find(
            &raw mut (*this).__tree,
            __k,
        ))
    }

    #[inline]
    pub unsafe fn find_const<U: Copy, V: Copy, W: Copy>(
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
    pub unsafe fn construct_with_a<U: Copy>(this: *mut Self, __a: U)
    where
        T: Construct_6<U>,
    {
        <T as Construct_6<U>>::construct(&raw mut (*this).__tree, __a);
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
        Self: small_vector::End<*const Self, __tree_const_iterator<_Key, *mut U>>,
    {
        ne_tree_const_iterator::<_Key, U>(
            Self::find_const::<U, V, W>(this, __k),
            <Self as small_vector::End<*const Self, __tree_const_iterator<_Key, *mut U>>>::end(this),
        )
    }
}

impl<_Compare: Copy>
    set<
        basic_string<i8>,
        _Compare,
        allocator<basic_string<i8>>,
        __tree<basic_string<i8>, _Compare, allocator<basic_string<i8>>>,
    >
{
    #[inline]
    pub unsafe fn assign_move_string(this: *mut Self, __s: *mut Self) -> *mut Self {
        __tree::<basic_string<i8>, _Compare, allocator<basic_string<i8>>>::assign_move_string___tree_move(
            &raw mut (*this).__tree,
            &raw mut (*__s).__tree,
        );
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
    pub unsafe fn destroy_5(this: *mut Self) {
        __tree_2::<_Key, less<_Key>, ZoneAllocator<_Key>, ZoneAllocator<__tree_node_2<_Key>>>::destroy_2(
            &raw mut (*this).__tree,
        );
    }
}

impl<T: Copy, const N: usize>
    set<
        SegmentedTableSegment<T, N>,
        less<SegmentedTableSegment<T, N>>,
        allocator<SegmentedTableSegment<T, N>>,
        __tree<SegmentedTableSegment<T, N>, less<SegmentedTableSegment<T, N>>, allocator<SegmentedTableSegment<T, N>>>,
    >
{
    #[inline]
    pub unsafe fn rbegin(
        this: *mut Self,
    ) -> reverse_iterator<
        __tree_const_iterator<SegmentedTableSegment<T, N>, *mut __tree_node_2<SegmentedTableSegment<T, N>>>,
    > {
        reverse_iterator::<
            __tree_const_iterator<SegmentedTableSegment<T, N>, *mut __tree_node_2<SegmentedTableSegment<T, N>>>,
        >::new(Self::end_2(this))
    }

    #[inline]
    pub unsafe fn rend(
        this: *mut Self,
    ) -> reverse_iterator<
        __tree_const_iterator<SegmentedTableSegment<T, N>, *mut __tree_node_2<SegmentedTableSegment<T, N>>>,
    > {
        reverse_iterator::<
            __tree_const_iterator<SegmentedTableSegment<T, N>, *mut __tree_node_2<SegmentedTableSegment<T, N>>>,
        >::new(Self::begin_2(this))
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
    pub unsafe fn insert_6(
        this: *mut Self,
        __v: *const _Key,
    ) -> pair<__tree_const_iterator<_Key, *mut __tree_node<_Key, _Key>>, bool>
    where
        unique_ptr_2<__tree_node<_Key, _Key>, __tree_node_destructor<ZoneAllocator<__tree_node<_Key, _Key>>>>:
            rt::Destroy,
        __tree_2<_Key, _Compare, ZoneAllocator<_Key>, ZoneAllocator<__tree_node<_Key, _Key>>>: FindEqual<_Key, (), ()>,
    {
        pair::<__tree_const_iterator<_Key, *mut __tree_node<_Key, _Key>>, bool>::from_pair_move::<
            __tree_iterator<_Key, *mut __tree_node<_Key, _Key>>,
        >(
            __tree_2::<_Key, _Compare, ZoneAllocator<_Key>, ZoneAllocator<__tree_node<_Key, _Key>>>::__emplace_unique::<
                *const _Key,
                *const _Key,
                _Key,
                unique_ptr_2<__tree_node<_Key, _Key>, __tree_node_destructor<ZoneAllocator<__tree_node<_Key, _Key>>>>,
                (),
                (),
            >(&raw mut (*this).__tree, __v),
        )
    }
}

impl<T: Copy, _Compare: Copy>
    set<*const T, _Compare, allocator<*const T>, __tree<*const T, _Compare, allocator<*const T>>>
{
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn insert_move_ptr_move(
        this: *mut Self,
        __v: *mut *const T,
    ) -> pair<__tree_const_iterator<*const T, *mut __tree_node<*const T, *const T>>, bool>
    where
        unique_ptr_2<
            __tree_node<*const T, *const T>,
            __tree_node_destructor<allocator<__tree_node<*const T, *const T>>>,
        >: rt::Destroy,
        __tree<*const T, _Compare, allocator<*const T>>: FindEqual<*const T, (), ()>,
    {
        pair::<__tree_const_iterator<*const T, *mut __tree_node<*const T, *const T>>, bool>::from_pair_move::<
            __tree_iterator<*const T, *mut __tree_node<*const T, *const T>>,
        >(__tree::<*const T, _Compare, allocator<*const T>>::__emplace_unique_ptr(&raw mut (*this).__tree, __v))
    }
}

impl SetRegionAllocatorRegionAddressEndOrder {
    #[inline]
    pub unsafe fn upper_bound(
        this: *mut Self,
        __k: *const *mut RegionAllocatorRegion,
    ) -> TreeConstIteratorRegionAllocatorRegion {
        TreeConstIteratorRegionAllocatorRegion::from___tree_iterator(TreeAddressEndOrder::__upper_bound_unique_ptr::<
            *mut RegionAllocatorRegion,
            __lazy_synth_three_way_comparator<AddressEndOrder, *mut RegionAllocatorRegion>,
            AddressEndOrder,
        >(&raw mut (*this).__tree, __k))
    }
}

impl rt::Destroy for SetStringString {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetStringString) { SetStringString::destroy_6(this) }
}

impl<_Key: Copy, _Compare: Copy> json_parser::Construct
    for set<_Key, _Compare, allocator<_Key>, __tree<_Key, _Compare, allocator<_Key>>>
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self) {
        set::<_Key, _Compare, allocator<_Key>, __tree<_Key, _Compare, allocator<_Key>>>::construct(this)
    }
}

impl<_Key: Copy, _Compare: Copy>
    json_parser::ConstructCopy<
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
        0,
    > for set<_Key, _Compare, allocator<_Key>, __tree<_Key, _Compare, allocator<_Key>>>
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, __s: *mut Self) {
        set::<_Key, _Compare, allocator<_Key>, __tree<_Key, _Compare, allocator<_Key>>>::construct_move(this, __s)
    }
}

impl<_Key: Copy, _Compare: Copy, _Allocator: Copy, T: Copy> Destroy<(), (), (), 0, 0, 0>
    for set<_Key, _Compare, _Allocator, T>
where
    T: tree::Destroy<__tree_node_2<_Key>, ()>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { set::<_Key, _Compare, _Allocator, T>::destroy_2(this) }
}

impl<_Key: Copy>
    small_vector::Begin<
        *const set<_Key, less<_Key>, allocator<_Key>, __tree<_Key, less<_Key>, allocator<_Key>>>,
        __tree_const_iterator<_Key, *mut __tree_node_2<_Key>>,
    > for set<_Key, less<_Key>, allocator<_Key>, __tree<_Key, less<_Key>, allocator<_Key>>>
{
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> __tree_const_iterator<_Key, *mut __tree_node_2<_Key>> {
        set::<_Key, less<_Key>, allocator<_Key>, __tree<_Key, less<_Key>, allocator<_Key>>>::begin_const_2(this)
    }
}

impl<_Key: Copy, _Compare: Copy, _Allocator: Copy, T: Copy>
    small_vector::Begin<
        *const set<_Key, _Compare, _Allocator, T>,
        __tree_const_iterator<_Key, *mut __tree_node<_Key, _Key>>,
    > for set<_Key, _Compare, _Allocator, T>
where
    T: Begin_2<_Key, __tree_node<_Key, _Key>>,
{
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> __tree_const_iterator<_Key, *mut __tree_node<_Key, _Key>> {
        set::<_Key, _Compare, _Allocator, T>::begin_const(this)
    }
}

impl<_Key: Copy>
    small_vector::End<
        *const set<_Key, less<_Key>, allocator<_Key>, __tree<_Key, less<_Key>, allocator<_Key>>>,
        __tree_const_iterator<_Key, *mut __tree_node_2<_Key>>,
    > for set<_Key, less<_Key>, allocator<_Key>, __tree<_Key, less<_Key>, allocator<_Key>>>
{
    #[inline(always)]
    unsafe fn end(this: *const Self) -> __tree_const_iterator<_Key, *mut __tree_node_2<_Key>> {
        set::<_Key, less<_Key>, allocator<_Key>, __tree<_Key, less<_Key>, allocator<_Key>>>::end_const_2(this)
    }
}

impl<_Key: Copy, _Compare: Copy, _Allocator: Copy, T: Copy>
    small_vector::End<
        *const set<_Key, _Compare, _Allocator, T>,
        __tree_const_iterator<_Key, *mut __tree_node<_Key, _Key>>,
    > for set<_Key, _Compare, _Allocator, T>
where
    T: End_2<_Key, __tree_node<_Key, _Key>>,
{
    #[inline(always)]
    unsafe fn end(this: *const Self) -> __tree_const_iterator<_Key, *mut __tree_node<_Key, _Key>> {
        set::<_Key, _Compare, _Allocator, T>::end_const(this)
    }
}

impl<T: Copy, const N: usize>
    Rbegin<__tree_const_iterator<SegmentedTableSegment<T, N>, *mut __tree_node_2<SegmentedTableSegment<T, N>>>>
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
        >::rbegin(this)
    }
}

impl<T: Copy, const N: usize>
    Rend<__tree_const_iterator<SegmentedTableSegment<T, N>, *mut __tree_node_2<SegmentedTableSegment<T, N>>>>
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
        >::rend(this)
    }
}

#[inline]
pub unsafe fn eq<_Key: Copy, _Compare: Copy, T: Copy>(
    __x: *const set<_Key, _Compare, allocator<_Key>, __tree<_Key, _Compare, allocator<_Key>>>,
    __y: *const set<_Key, _Compare, allocator<_Key>, __tree<_Key, _Compare, allocator<_Key>>>,
) -> bool
where
    set<_Key, _Compare, allocator<_Key>, __tree<_Key, _Compare, allocator<_Key>>>: small_vector::Begin<
            *const set<_Key, _Compare, allocator<_Key>, __tree<_Key, _Compare, allocator<_Key>>>,
            __tree_const_iterator<_Key, *mut T>,
        > + small_vector::End<
            *const set<_Key, _Compare, allocator<_Key>, __tree<_Key, _Compare, allocator<_Key>>>,
            __tree_const_iterator<_Key, *mut T>,
        >,
    __equal_to: Invoke<_Key, _Key, bool, *mut __equal_to, *const _Key, *const _Key, 0, 0, 0, 0, 0, 0>,
    T: GetValue<_Key>,
{
    set::<_Key, _Compare, allocator<_Key>, __tree<_Key, _Compare, allocator<_Key>>>::size(__x)
        == set::<_Key, _Compare, allocator<_Key>, __tree<_Key, _Compare, allocator<_Key>>>::size(__y)
        && equal::<
            __tree_const_iterator<_Key, *mut T>,
            __tree_const_iterator<_Key, *mut T>,
            __tree_const_iterator<_Key, *mut T>,
            __tree_const_iterator<_Key, *mut T>,
            UnwrapIterImplFalse<__tree_const_iterator<_Key, *mut T>>,
            UnwrapIterImplFalse<__tree_const_iterator<_Key, *mut T>>,
        >(
            <set<_Key, _Compare, allocator<_Key>, __tree<_Key, _Compare, allocator<_Key>>> as small_vector::Begin<
                *const set<_Key, _Compare, allocator<_Key>, __tree<_Key, _Compare, allocator<_Key>>>,
                __tree_const_iterator<_Key, *mut T>,
            >>::begin(__x),
            <set<_Key, _Compare, allocator<_Key>, __tree<_Key, _Compare, allocator<_Key>>> as small_vector::End<
                *const set<_Key, _Compare, allocator<_Key>, __tree<_Key, _Compare, allocator<_Key>>>,
                __tree_const_iterator<_Key, *mut T>,
            >>::end(__x),
            <set<_Key, _Compare, allocator<_Key>, __tree<_Key, _Compare, allocator<_Key>>> as small_vector::Begin<
                *const set<_Key, _Compare, allocator<_Key>, __tree<_Key, _Compare, allocator<_Key>>>,
                __tree_const_iterator<_Key, *mut T>,
            >>::begin(__y),
        )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct multiset<_Key, _Compare = less<_Key>, _Allocator = allocator<_Key>, T = __tree<_Key, _Compare, _Allocator>> {
    pub __tree: T,
    pub _of: std::marker::PhantomData<(_Key, _Compare, _Allocator)>,
}

#[cfg(feature = "v8")]
pub type MultisetLiveRange =
    multiset<*mut LiveRange, UnhandledLiveRangeOrdering, ZoneAllocator<*mut LiveRange>, TreeUnhandledLiveRangeOrdering>;

impl<T: Copy, _Compare: Copy, _Allocator: Copy, U: Copy> multiset<*mut T, _Compare, _Allocator, U> {
    #[inline]
    pub unsafe fn insert<V: Copy>(
        this: *mut Self,
        __v: V,
    ) -> __tree_const_iterator<*mut T, *mut __tree_node<*mut T, *mut T>>
    where
        U: EmplaceMulti_2<V, *mut T, *mut T, *const *mut T>,
    {
        __tree_const_iterator::<*mut T, *mut __tree_node<*mut T, *mut T>>::from___tree_iterator(<U as EmplaceMulti_2<
            V,
            *mut T,
            *mut T,
            *const *mut T,
        >>::__emplace_multi(
            &raw mut (*this).__tree,
            __v,
        ))
    }
}
