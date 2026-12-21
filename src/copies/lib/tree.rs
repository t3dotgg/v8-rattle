// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__tree

use crate::include::v8_isolate::Isolate;
use crate::lib::{iterator, map, tree};
use crate::lib::array::array;
use crate::lib::functional::{LessVoid, less};
use crate::lib::map::{
    LazySynthThreeWayComparatorCodeEntryMapInfo, LazySynthThreeWayComparatorI32I32I32,
    LazySynthThreeWayComparatorJitAllocationUsize, LazySynthThreeWayComparatorUsizeOpIndexOpIndex,
    LazySynthThreeWayComparatorUsizeUsizeUsize, MapConstIteratorAssessment, MapIteratorJitAllocation, __map_iterator,
    eq, ne, ne_tree_const_iterator,
};
use crate::lib::memory::{
    UniquePtrInstructionOperandZoneAllocator, UniquePtrSlotKind, UniquePtrStringTreeNode,
    UniquePtrStringValueTypeString, UniquePtrU16Allocator, UniquePtrUsizeTreeNodeAllocator, UniquePtrValueNodeTuple,
    __construct_at_string_value_type, __construct_at_value_type_ref, __static_fancy_pointer_cast,
    __static_fancy_pointer_cast_2, allocator, allocator_traits, shared_ptr, unique_ptr_2,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::icu::source::i18n::unicode::measunit::MeasureUnit;
use crate::lib::tree::{
    TreeAssessment, TreeCodeEntryMapInfo, TreeComputeStateFromManyPredecessorsVote, TreeConstIteratorValueNode,
    TreeDefaultForegroundTaskRunner, TreeDeleterStringBasicStringString, TreeDeleterU16,
    TreeDeleterUsizeUsizeAllocator, TreeHeapObjectHeader, TreeI32I32Allocator, TreeI32I32ZoneAllocator,
    TreeI32SlotKind, TreeI32ValueNode, TreeI32ZoneIntAllocator, TreeI8CharTraitsString, TreeI8CharTraitsStringView,
    TreeInlinedAllocationSmallZoneVector, TreeInstructionOperand_2, TreeIteratorDefaultForegroundTaskRunner,
    TreeIteratorI32I32, TreeIteratorI32ZoneMap, TreeIteratorInlinedAllocation, TreeIteratorInliningTree,
    TreeIteratorLabelArray, TreeIteratorLabelPair, TreeIteratorMapRefZoneCompactSet, TreeIteratorScript,
    TreeIteratorTree, TreeIteratorU32, TreeIteratorUsizePairString, TreeJitAllocation, TreeMeasureUnit,
    TreeNodeAssessment, TreeNodeBlockAssessments, TreeNodeBoolU32, TreeNodeBreakpointInfo,
    TreeNodeBytecodeGraphBuilderEnvironment, TreeNodeCodeAssemblerVariableImpl, TreeNodeCodeEntryMapInfo,
    TreeNodeComputeStateFromManyPredecessorsVote, TreeNodeDefaultForegroundTaskRunner, TreeNodeFieldInfo_2,
    TreeNodeI32I32ValueType, TreeNodeI32UnorderedSet, TreeNodeInductionVariable, TreeNodeInlinedAllocation,
    TreeNodeJitAllocation, TreeNodeJumpInfo, TreeNodeMeasureUnit, TreeNodeNodeBasicBlock,
    TreeNodeNodeCodeAssemblerVariableImpl, TreeNodeNodeObservation, TreeNodeOpIndex, TreeNodeOrderedStats,
    TreeNodePageMemoryRegion, TreeNodePerContextData, TreeNodePhaseStats, TreeNodeRange,
    TreeNodeSourceTextModuleDescriptorEntry, TreeNodeStackSegment, TreeNodeStringBasicStringU32, TreeNodeStringConst,
    TreeNodeTree, TreeNodeU32F64, TreeNodeU32PairCallTargetVector, TreeNodeU32PairU8, TreeNodeU32Smi, TreeNodeU32U32,
    TreeNodeU32UsizeValueType, TreeNodeU8, TreeNodeUsizeOpIndex, TreeNodeUsizeUsize, TreeNodeV8InspectorSessionImpl,
    TreeNodeWasmCode, TreeNodeWasmCompileControls, TreeOpIndexZoneAllocator, TreeOrderedStats, TreePageMemoryRegion,
    TreePhaseStats, TreeSegmentedTableSegment_2, TreeSourceTextModuleDescriptorEntryAstRawStringComparer, TreeString16,
    TreeStringBasicStringString, TreeStringConst, TreeTree, TreeU16, TreeUsizeOpIndex, TreeUsizeUsize,
    TreeUsizeUsizeValueType, TreeWasmCodePtr, __tree, __tree_const_iterator, __tree_end_node, __tree_iterator,
    __tree_max, __tree_min, __tree_node, __tree_node_2, __tree_node_base, __tree_node_destructor,
    eq_tree_const_iterator,
};
use crate::lib::tuple::{tuple, tuple_0, tuple_1, tuple_3};
use crate::lib::unordered_set::UnorderedSetI32EqualTo;
use crate::lib::utility::{
    LazySynthThreeWayComparatorValueNode, PairCodeAssemblerVariableImplConst, PairCodeAssemblerVariableImplValueType,
    PairI32ValueTypeI32, PairLabelConst, PairOpIndexConst, PairSlotKindConst, PairSlotKindValueType, PairStrValueType,
    PairString16ConstDisassemblyCollectorImpl, PairStringBasicStringCalendar,
    PairStringBasicStringDateTimePatternGenerator, PairStringBasicStringSimpleDateFormat,
    PairStringValueTypeMeasureUnit, PairStringValueTypeStringBasicString,
    PairTopLevelLiveRangeComputeStateFromManyPredecessorsVote, PairUsizeValueTypeUsize,
    PairUsizeValueTypeUsizeValueType, PairUsizeValueTypeWasmCodePtr, __default_three_way_comparator,
    __default_three_way_comparator_2, __lazy_synth_three_way_comparator, __lazy_synth_three_way_comparator_2,
    __try_key_extraction, __try_key_extraction_closure, __try_key_extraction_closure_2,
    __try_key_extraction_closure_closure, __try_key_extraction_closure_closure_2, __try_key_extraction_tuple, pair,
    piecewise_construct_t, swap_mut, swap_mut_less,
};
use crate::lib::vector::{VectorU32PairCallTargetVector, VectorU32PairU8};
use crate::opaque::{
    ValueTypeCalendar, ValueTypeDateTimePatternGenerator, ValueTypeDisassemblyCollectorImpl, ValueTypeI32,
    ValueTypeI32Vector, ValueTypeNode, ValueTypeOpIndex, ValueTypeSimpleDateFormat, __value_type,
};
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::modules::SourceTextModuleDescriptorEntry;
use crate::src::base::address_region::{AddressRegion, StartAddressLess};
use crate::src::base::vector::Vector;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::assembler::JumpInfo;
use crate::src::codegen::label::Label;
use crate::src::common::code_memory_access::{JitAllocation, StlAllocator};
use crate::src::compiler::backend::instruction::{InstructionOperand, RpoNumber};
use crate::src::compiler::backend::register_allocator::{ComputeStateFromManyPredecessorsVote, TopLevelLiveRange};
use crate::src::compiler::backend::register_allocator_verifier::{Assessment, BlockAssessments};
use crate::src::compiler::bytecode_graph_builder::BytecodeGraphBuilderEnvironment;
use crate::src::compiler::code_assembler::CodeAssemblerVariableImpl;
use crate::src::compiler::heap_refs::MapRef;
use crate::src::compiler::load_elimination::LoadEliminationFieldInfo;
use crate::src::compiler::loop_variable_optimizer::InductionVariable;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::NodeObservation;
use crate::src::compiler::schedule::BasicBlock;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::copies::lib::memory::{
    __construct_at_isolate_pair, __construct_at_slot_kind_ref, __construct_at_str_pair, __construct_at_string_pair_2,
    __construct_at_top_level_live_range,
};
use crate::src::copies::lib::utility::__try_key_extraction_string;
use crate::src::diagnostics::compilation_statistics::{OrderedStats, PhaseStats};
use crate::src::handles::handles::Handle_2;
use crate::src::heap::base::stack::StackSegment;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::page_memory::PageMemoryRegion;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::v8_console_message::V8ConsoleMessageStoragePerContextData;
use crate::src::inspector::v8_debugger_agent_impl::BreakpointInfo;
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImpl;
use crate::src::interpreter::bytecode_generator::SlotKind;
use crate::src::libplatform::default_foreground_task_runner::DefaultForegroundTaskRunner;
use crate::src::maglev::maglev_ir::{InlinedAllocation, ValueNode};
use crate::src::maglev::maglev_range::Range;
use crate::src::objects::script::Script;
use crate::src::objects::tagged::TaggedSmi;
use crate::src::profiler::profile_generator::CodeEntryMapInfo;
use crate::src::regexp::regexp_ast::Tree;
use crate::src::runtime::runtime_test_wasm::WasmCompileControls;
use crate::src::sandbox::external_pointer_table::ExternalPointerTableEntry;
use crate::src::sandbox::segmented_table::SegmentedTableSegment;
use crate::src::wasm::inlining_tree::InliningTree;
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_allocator::ZoneAllocator;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::src::zone::zone_containers::{SmallZoneVector, ZoneMap};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

impl TreeNodeStringConst {
    #[inline]
    pub unsafe fn construct_string_value_type_string(
        &self,
        __na: allocator<Self>,
        __args: Ptr<pair<Ptr<i8>, Ptr<i8>>>,
    ) {
        *self.p().cast::<__tree_node_base>().m() = __tree_node_base::new();
        allocator_traits::<allocator<Self>>::construct_string_value_type(__na, self.__get_value(), __args);
    }
}

impl TreeNodePhaseStats {
    #[inline]
    pub unsafe fn construct_string_value_type_phase_stats(
        &self,
        __na: allocator<Self>,
        __args: Ptr<pair<string, PhaseStats>>,
    ) {
        *self.p().cast::<__tree_node_base>().m() = __tree_node_base::new();
        allocator_traits::<allocator<Self>>::construct_string_value_type(__na, self.__get_value(), __args);
    }
}

impl __tree_node<ValueTypeI32, PairSlotKindConst> {
    #[inline]
    pub unsafe fn construct_slot_kind(
        &self,
        __na: Ptr<ZoneAllocator<__tree_node<ValueTypeI32, PairSlotKindConst>>>,
        __args: Ptr<PairSlotKindConst>,
    ) {
        *self.p().cast::<__tree_node_base>().m() = __tree_node_base::new();
        allocator_traits::<ZoneAllocator<__tree_node<ValueTypeI32, PairSlotKindConst>>>::construct_slot_kind(
            __na,
            self.__get_value(),
            __args,
        );
    }
}

impl TreeNodeU8 {
    #[inline]
    pub unsafe fn construct_i32(&self, __na: allocator<Self>, __args: u8, __args_2: i32) {
        let made = __tree_node_base::new();
        rt::copy_bytes(
            self.p().cast::<u8>(),
            made.p().cast::<u8>(),
            offset_of!(__tree_node_base, __is_black) + size_of::<bool>(),
        );
        allocator_traits::<allocator<Self>>::construct_with_2_args::<_, Ptr<u8>, i32, _, _, _>(
            __na,
            self.__get_value(),
            __args,
            __args_2,
        );
    }
}

impl TreeNodeDefaultForegroundTaskRunner {
    #[inline]
    pub unsafe fn construct_isolate(
        &self,
        __na: allocator<Self>,
        __args: Ptr<pair<Ptr<Isolate>, shared_ptr<DefaultForegroundTaskRunner>>>,
    ) {
        *self.p().cast::<__tree_node_base>().m() = __tree_node_base::new();
        allocator_traits::construct_pair_allocator_pair(__na, self.__get_value(), __args);
    }
}

rt::leads!(__tree_iterator<__value_type<string, MeasureUnit>, Ptr<TreeNodeMeasureUnit>> => pair<string, MeasureUnit>, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<f64, u32>, Ptr<TreeNodeU32F64>> => pair<f64, u32>, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<i32, StackSegment>, Ptr<TreeNodeStackSegment>> => pair<i32, StackSegment>, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<i32, i32>, Ptr<TreeNodeI32I32ValueType>> => pair<i32, i32>, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<i32, UnorderedSetI32EqualTo>, Ptr<TreeNodeI32UnorderedSet>> => pair<i32, UnorderedSetI32EqualTo>, |this| this.arrow());

rt::leads!(TreeIteratorScript => pair<i32, Handle_2<Script>>, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<i32, JumpInfo>, Ptr<TreeNodeJumpInfo>> => pair<i32, JumpInfo>, |this| this.arrow());

rt::leads!(TreeIteratorI32ZoneMap => pair<i32, Ptr<ZoneMap<i32, Ptr<BasicBlock>>>>, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<i32, Ptr<BytecodeGraphBuilderEnvironment>>, Ptr<TreeNodeBytecodeGraphBuilderEnvironment>> => pair<i32, Ptr<BytecodeGraphBuilderEnvironment>>, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<i32, Ptr<InductionVariable>>, Ptr<TreeNodeInductionVariable>> => pair<i32, Ptr<InductionVariable>>, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<i32, V8ConsoleMessageStoragePerContextData>, Ptr<TreeNodePerContextData>> => pair<i32, V8ConsoleMessageStoragePerContextData>, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<i32, Ptr<V8InspectorSessionImpl>>, Ptr<TreeNodeV8InspectorSessionImpl>> => pair<i32, Ptr<V8InspectorSessionImpl>>, |this| this.arrow());

rt::leads!(TreeIteratorLabelArray => pair<array<usize, 4>, Label>, |this| this.arrow());

rt::leads!(TreeIteratorI32I32 => pair<pair<i32, String16>, i32>, |this| this.arrow());

rt::leads!(TreeIteratorU32 => pair<pair<usize, usize>, u32>, |this| this.arrow());

rt::leads!(TreeIteratorLabelPair => pair<pair<usize, usize>, Label>, |this| this.arrow());

rt::leads!(TreeIteratorUsizePairString => pair<string, pair<usize, usize>>, |this| this.arrow());

rt::leads!(__tree_iterator<ValueTypeCalendar, Ptr<__tree_node<ValueTypeCalendar, PairStringBasicStringCalendar>>> => PairStringBasicStringCalendar, |this| this.arrow());

rt::leads!(__tree_iterator<ValueTypeDateTimePatternGenerator, Ptr<__tree_node<ValueTypeDateTimePatternGenerator, PairStringBasicStringDateTimePatternGenerator>>> => PairStringBasicStringDateTimePatternGenerator, |this| this.arrow());

rt::leads!(__tree_iterator<ValueTypeSimpleDateFormat, Ptr<__tree_node<ValueTypeSimpleDateFormat, PairStringBasicStringSimpleDateFormat>>> => PairStringBasicStringSimpleDateFormat, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<u32, bool>, Ptr<TreeNodeBoolU32>> => pair<u32, bool>, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<u32, string>, Ptr<TreeNodeStringBasicStringU32>> => pair<u32, string>, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<u32, VectorU32PairU8>, Ptr<TreeNodeU32PairU8>> => pair<u32, VectorU32PairU8>, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<u32, VectorU32PairCallTargetVector>, Ptr<TreeNodeU32PairCallTargetVector>> => pair<u32, VectorU32PairCallTargetVector>, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<u32, u32>, Ptr<TreeNodeU32U32>> => pair<u32, u32>, |this| this.arrow());

rt::leads!(TreeIteratorInliningTree => pair<u32, Vector<Ptr<InliningTree>>>, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<u32, Ptr<NodeObservation>>, Ptr<TreeNodeNodeObservation>> => pair<u32, Ptr<NodeObservation>>, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<usize, u32>, Ptr<TreeNodeU32UsizeValueType>> => pair<usize, u32>, |this| this.arrow());

rt::leads!(TreeIteratorDefaultForegroundTaskRunner => pair<Ptr<Isolate>, shared_ptr<DefaultForegroundTaskRunner>>, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<Ptr<Isolate>, WasmCompileControls>, Ptr<TreeNodeWasmCompileControls>> => pair<Ptr<Isolate>, WasmCompileControls>, |this| this.arrow());

rt::leads!(__tree_iterator<ValueTypeI32Vector, Ptr<__tree_node<ValueTypeI32Vector, PairLabelConst>>> => PairLabelConst, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<TaggedSmi, u32>, Ptr<TreeNodeU32Smi>> => pair<TaggedSmi, u32>, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<Ptr<BasicBlock>, Ptr<Node>>, Ptr<TreeNodeNodeBasicBlock>> => pair<Ptr<BasicBlock>, Ptr<Node>>, |this| this.arrow());

rt::leads!(__tree_iterator<ValueTypeNode, Ptr<__tree_node<ValueTypeNode, PairCodeAssemblerVariableImplConst>>> => PairCodeAssemblerVariableImplConst, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<Ptr<CodeAssemblerVariableImpl>, Ptr<Node>>, Ptr<TreeNodeNodeCodeAssemblerVariableImpl>> => pair<Ptr<CodeAssemblerVariableImpl>, Ptr<Node>>, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<InstructionOperand, Ptr<Assessment>>, Ptr<TreeNodeAssessment>> => pair<InstructionOperand, Ptr<Assessment>>, |this| this.arrow());

rt::leads!(TreeIteratorMapRefZoneCompactSet => pair<Ptr<Node>, ZoneCompactSet<MapRef>>, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<Ptr<Node>, LoadEliminationFieldInfo>, Ptr<TreeNodeFieldInfo_2>> => pair<Ptr<Node>, LoadEliminationFieldInfo>, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<RpoNumber, Ptr<BlockAssessments>>, Ptr<TreeNodeBlockAssessments>> => pair<RpoNumber, Ptr<BlockAssessments>>, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<OpIndex, usize>, Ptr<TreeNodeUsizeOpIndex>> => pair<OpIndex, usize>, |this| this.arrow());

rt::leads!(__tree_iterator<ValueTypeOpIndex, Ptr<__tree_node<ValueTypeOpIndex, PairOpIndexConst>>> => PairOpIndexConst, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<OpIndex, OpIndex>, Ptr<TreeNodeOpIndex>> => pair<OpIndex, OpIndex>, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<Ptr<ValueNode>, Range>, Ptr<TreeNodeRange>> => pair<Ptr<ValueNode>, Range>, |this| this.arrow());

rt::leads!(__tree_iterator<ValueTypeDisassemblyCollectorImpl, Ptr<__tree_node<ValueTypeDisassemblyCollectorImpl, PairString16ConstDisassemblyCollectorImpl>>> => PairString16ConstDisassemblyCollectorImpl, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<String16, BreakpointInfo>, Ptr<TreeNodeBreakpointInfo>> => pair<String16, BreakpointInfo>, |this| this.arrow());

rt::leads!(__tree_const_iterator<string, Ptr<__tree_node<string, string>>> => string, |this| this.arrow());

rt::leads!(__tree_const_iterator<AddressRegion, Ptr<__tree_node<AddressRegion, AddressRegion>>> => AddressRegion, |this| this.arrow());

impl TreeMeasureUnit {
    #[inline]
    pub unsafe fn __emplace_unique_string_move(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<string>>>,
        __args_3: Ptr<tuple_0>,
    ) -> PairStringValueTypeMeasureUnit {
        __try_key_extraction_string(
            move |__key: Ptr<string>,
                  __args2: Ptr<piecewise_construct_t>,
                  __args2_2: Ptr<tuple_1<Ptr<string>>>,
                  __args2_3: Ptr<tuple_0>|
                  -> PairStringValueTypeMeasureUnit {
                let pair { first: __parent, second: __child } = self.__find_equal_mut_string(__key);
                let mut r = __static_fancy_pointer_cast::<_, TreeNodeMeasureUnit>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeMeasureUnit, __tree_node_destructor<allocator<TreeNodeMeasureUnit>>>, h = self.__construct_node_tuple_2::<tuple_0>(__args2, __args2_2, __args2_3));
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                PairStringValueTypeMeasureUnit::with_u1(
                    __tree_iterator::<__value_type<string, MeasureUnit>, Ptr<TreeNodeMeasureUnit>>::with___tree_node(r),
                    inserted,
                )
            },
            move |__args2: Ptr<piecewise_construct_t>,
                  __args2_2: Ptr<tuple_1<Ptr<string>>>,
                  __args2_3: Ptr<tuple_0>|
                  -> PairStringValueTypeMeasureUnit {
                rt::scoped!(unique_ptr_2<TreeNodeMeasureUnit, __tree_node_destructor<allocator<TreeNodeMeasureUnit>>>, h = self.__construct_node_tuple_2::<tuple_0>(__args2, __args2_2, __args2_3));
                let pair { first: __parent, second: __child } = self.__find_equal_mut(h.__get_value());
                let mut r = __static_fancy_pointer_cast::<_, TreeNodeMeasureUnit>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                PairStringValueTypeMeasureUnit::with_u1(
                    __tree_iterator::<__value_type<string, MeasureUnit>, Ptr<TreeNodeMeasureUnit>>::with___tree_node(r),
                    inserted,
                )
            },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl TreePageMemoryRegion {
    #[inline]
    pub unsafe fn __emplace_unique_page_memory_region(
        &self,
        __args: Ptr<u8>,
        __args_2: Ptr<PageMemoryRegion>,
    ) -> PairStrValueType {
        __try_key_extraction_closure_2::<
            Ptr<u8>,
            Ptr<u8>,
            Ptr<PageMemoryRegion>,
            Ptr<PageMemoryRegion>,
            TreeNodePageMemoryRegion,
            _,
            _,
        >(
            move |__key: Ptr<Ptr<u8>>,
                  __args2: Ptr<Ptr<u8>>,
                  __args2_2: Ptr<Ptr<PageMemoryRegion>>|
                  -> PairStrValueType {
                let pair { first: __parent, second: __child } = self.__find_equal_mut_3(__key);
                let mut r = __static_fancy_pointer_cast::<_, TreeNodePageMemoryRegion>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodePageMemoryRegion, __tree_node_destructor<allocator<TreeNodePageMemoryRegion>>>, h = self.__construct_node_2::<Ptr<u8>, Ptr<Ptr<PageMemoryRegion>>, _, _, TreeNodePageMemoryRegion>(*__args2, *__args2_2));
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                PairStrValueType::with_u1(__tree_iterator::<__value_type<Ptr<u8>, Ptr<PageMemoryRegion>>, Ptr<TreeNodePageMemoryRegion>>::with___tree_node(r), inserted)
            },
            move |__args2: Ptr<u8>, __args2_2: Ptr<PageMemoryRegion>| -> PairStrValueType {
                rt::scoped!(unique_ptr_2<TreeNodePageMemoryRegion, __tree_node_destructor<allocator<TreeNodePageMemoryRegion>>>, h = self.__construct_node_2::<Ptr<u8>, Ptr<Ptr<PageMemoryRegion>>, _, _, TreeNodePageMemoryRegion>(__args2, __args2_2));
                let pair { first: __parent, second: __child } = self.__find_equal_mut_pair_2(h.__get_value());
                let mut r = __static_fancy_pointer_cast::<_, TreeNodePageMemoryRegion>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                PairStrValueType::with_u1(__tree_iterator::<__value_type<Ptr<u8>, Ptr<PageMemoryRegion>>, Ptr<TreeNodePageMemoryRegion>>::with___tree_node(r), inserted)
            },
            __args,
            __args_2,
        )
    }
}

impl TreeI32I32ZoneAllocator {
    #[inline]
    pub unsafe fn __emplace_unique_u32(&self, __args: Ptr<u32>, __args_2: Ptr<i32>) -> PairI32ValueTypeI32 {
        __try_key_extraction_closure_2::<i32, u32, i32, i32, TreeNodeI32I32ValueType, _, _>(
            move |__key: Ptr<i32>, __args2: Ptr<u32>, __args2_2: Ptr<i32>| -> PairI32ValueTypeI32 {
                let pair { first: __parent, second: __child } = self.__find_equal_mut(__key);
                let mut r = __static_fancy_pointer_cast::<_, TreeNodeI32I32ValueType>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<ZoneAllocator<TreeNodeI32I32ValueType>>>, h = self.__construct_node_2::<Ptr<u32>, i32, _, _>(__args2, __args2_2));
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                PairI32ValueTypeI32::with_u1(
                    __tree_iterator::<__value_type<i32, i32>, Ptr<TreeNodeI32I32ValueType>>::with___tree_node(r),
                    inserted,
                )
            },
            move |__args2: Ptr<u32>, __args2_2: Ptr<i32>| -> PairI32ValueTypeI32 {
                rt::scoped!(unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<ZoneAllocator<TreeNodeI32I32ValueType>>>, h = self.__construct_node_2::<Ptr<u32>, i32, _, _>(__args2, __args2_2));
                let pair { first: __parent, second: __child } = self.__find_equal_mut_pair(h.__get_value());
                let mut r = __static_fancy_pointer_cast::<_, TreeNodeI32I32ValueType>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                PairI32ValueTypeI32::with_u1(
                    __tree_iterator::<__value_type<i32, i32>, Ptr<TreeNodeI32I32ValueType>>::with___tree_node(r),
                    inserted,
                )
            },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn __lower_upper_bound_unique_impl_no_lower_bound(&self, __v: Ptr<i32>) -> Ptr<__tree_end_node> {
        let mut rt_ = self.__root::<TreeNodeI32I32ValueType>();
        let mut result = self.__end_node();
        let comp = LazySynthThreeWayComparatorI32I32I32::new(self.value_comp());
        while !rt_.is_null() {
            let comp_res = comp.call_2(*__v, *rt_.__get_value());
            if comp_res.__less_2() {
                result = __static_fancy_pointer_cast::<_, __tree_end_node>(rt_);
                rt_ = __static_fancy_pointer_cast::<_, TreeNodeI32I32ValueType>(rt_.__left);
            } else if comp_res.__greater_2() {
                rt_ = __static_fancy_pointer_cast::<_, TreeNodeI32I32ValueType>(rt_.__right);
            } else {
                return if !rt_.__right.is_null() {
                    __static_fancy_pointer_cast::<_, __tree_end_node>(__tree_min(rt_.__right))
                } else {
                    result
                };
            }
        }
        result
    }

    #[inline]
    pub unsafe fn __lower_upper_bound_unique_impl_lower_bound(&self, __v: Ptr<i32>) -> Ptr<__tree_end_node> {
        let mut rt_ = self.__root::<TreeNodeI32I32ValueType>();
        let mut result = self.__end_node();
        let comp = LazySynthThreeWayComparatorI32I32I32::new(self.value_comp());
        while !rt_.is_null() {
            let comp_res = comp.call_2(*__v, *rt_.__get_value());
            if comp_res.__less_2() {
                result = __static_fancy_pointer_cast::<_, __tree_end_node>(rt_);
                rt_ = __static_fancy_pointer_cast::<_, TreeNodeI32I32ValueType>(rt_.__left);
            } else if comp_res.__greater_2() {
                rt_ = __static_fancy_pointer_cast::<_, TreeNodeI32I32ValueType>(rt_.__right);
            } else {
                return __static_fancy_pointer_cast::<_, __tree_end_node>(rt_);
            }
        }
        result
    }

    #[inline]
    pub unsafe fn __lower_bound_unique_mut(
        &self,
        __v: Ptr<i32>,
    ) -> __tree_iterator<__value_type<i32, i32>, Ptr<TreeNodeI32I32ValueType>> {
        __tree_iterator::with_void(self.__lower_upper_bound_unique_impl_lower_bound(__v))
    }

    #[inline]
    pub unsafe fn __lower_bound_unique(
        &self,
        __v: Ptr<i32>,
    ) -> __tree_const_iterator<__value_type<i32, i32>, Ptr<TreeNodeI32I32ValueType>> {
        __tree_const_iterator::with_void(self.__lower_upper_bound_unique_impl_lower_bound(__v))
    }

    #[inline]
    pub unsafe fn __upper_bound_unique_mut(
        &self,
        __v: Ptr<i32>,
    ) -> __tree_iterator<__value_type<i32, i32>, Ptr<TreeNodeI32I32ValueType>> {
        __tree_iterator::with_void(self.__lower_upper_bound_unique_impl_no_lower_bound(__v))
    }

    #[inline]
    pub unsafe fn __upper_bound_unique(
        &self,
        __v: Ptr<i32>,
    ) -> __tree_const_iterator<__value_type<i32, i32>, Ptr<TreeNodeI32I32ValueType>> {
        __tree_const_iterator::from___tree_iterator(__tree_iterator::<
            __value_type<i32, i32>,
            Ptr<TreeNodeI32I32ValueType>,
        >::with_void(
            self.__lower_upper_bound_unique_impl_no_lower_bound(__v)
        ))
    }
}

impl TreeStringBasicStringString {
    #[inline]
    pub unsafe fn __emplace_unique_string_value_type_2(
        &self,
        __args: Ptr<pair<string, string>>,
    ) -> PairStringValueTypeStringBasicString {
        __try_key_extraction::<
            string,
            pair<string, string>,
            _,
            __value_type<string, string>,
            TreeNodeStringConst,
            Ptr<pair<string, string>>,
        >(
            move |__key: Ptr<string>, __args2: Ptr<pair<string, string>>| -> PairStringValueTypeStringBasicString {
                let pair { first: __parent, second: __child } = self.__find_equal_mut_4::<_, ()>(__key);
                let mut r = __static_fancy_pointer_cast::<_, TreeNodeStringConst>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        UniquePtrStringValueTypeString,
                        h = self.__construct_node_string::<pair<string, string>>(__args2)
                    );
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                PairStringValueTypeStringBasicString::with_u1(
                    __tree_iterator::<__value_type<string, string>, Ptr<TreeNodeStringConst>>::with___tree_node(r),
                    inserted,
                )
            },
            move |__args2: Ptr<pair<string, string>>| -> PairStringValueTypeStringBasicString {
                rt::scoped!(
                    UniquePtrStringValueTypeString,
                    h = self.__construct_node_string::<pair<string, string>>(__args2)
                );
                let pair { first: __parent, second: __child } = self.__find_equal_mut_pair(h.__get_value());
                let mut r = __static_fancy_pointer_cast::<_, TreeNodeStringConst>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                PairStringValueTypeStringBasicString::with_u1(
                    __tree_iterator::<__value_type<string, string>, Ptr<TreeNodeStringConst>>::with___tree_node(r),
                    inserted,
                )
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_string_value_type_3(
        &self,
        __args: Ptr<pair<string, string>>,
    ) -> PairStringValueTypeStringBasicString {
        __try_key_extraction::<
            string,
            pair<string, string>,
            _,
            __value_type<string, string>,
            TreeNodeStringConst,
            Ptr<pair<string, string>>,
        >(
            move |__key: Ptr<string>, __args2: Ptr<pair<string, string>>| -> PairStringValueTypeStringBasicString {
                let pair { first: __parent, second: __child } = self.__find_equal_mut_4::<_, ()>(__key);
                let mut r = __static_fancy_pointer_cast::<_, TreeNodeStringConst>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        UniquePtrStringValueTypeString,
                        h = self.__construct_node_string_value_type_string(__args2)
                    );
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                PairStringValueTypeStringBasicString::with_u1(
                    __tree_iterator::<__value_type<string, string>, Ptr<TreeNodeStringConst>>::with___tree_node(r),
                    inserted,
                )
            },
            move |__args2: Ptr<pair<string, string>>| -> PairStringValueTypeStringBasicString {
                rt::scoped!(
                    UniquePtrStringValueTypeString,
                    h = self.__construct_node_string_value_type_string(__args2)
                );
                let pair { first: __parent, second: __child } = self.__find_equal_mut_pair(h.__get_value());
                let mut r = __static_fancy_pointer_cast::<_, TreeNodeStringConst>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                PairStringValueTypeStringBasicString::with_u1(
                    __tree_iterator::<__value_type<string, string>, Ptr<TreeNodeStringConst>>::with___tree_node(r),
                    inserted,
                )
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __assign_value(__lhs: Ptr<pair<string, string>>, __rhs: Ptr<pair<string, string>>) {
        // This is technically UB, since the object was constructed as `const`.
        // Clang doesn't optimize on this currently though.
        __lhs.first.assign_str_str_2(__rhs.first.p());
        __lhs.second.assign_str_str_2(__rhs.second.p());
    }

    /// This copy construction will always produce a correct red-black-tree assuming the incoming tree is correct, since we
    /// copy the exact structure 1:1. Since this is for copy construction _only_ we know that we get a correct tree. If we
    /// didn't get a correct tree, the invariants of __tree are broken and we have a much bigger problem than an improperly
    /// balanced tree.
    #[inline]
    pub unsafe fn __construct_from_tree_string_map_value_compare(
        &self,
        __src: Ptr<TreeNodeStringConst>,
        __construct: impl Fn(Ptr<pair<string, string>>) -> UniquePtrStringValueTypeString + Copy,
    ) -> Ptr<TreeNodeStringConst> {
        if __src.is_null() {
            return Ptr::null();
        }
        rt::scoped!(UniquePtrStringValueTypeString, new_node = __construct(__src.__get_value()));
        rt::scoped!(unique_ptr_2<TreeNodeStringConst, TreeDeleterStringBasicStringString>, left = <unique_ptr_2<TreeNodeStringConst, TreeDeleterStringBasicStringString>>::with_ptr_move(self.__construct_from_tree_string_map_value_compare(__static_fancy_pointer_cast::<_, TreeNodeStringConst>(__src.__left), __construct), TreeDeleterStringBasicStringString::new(self.__begin_node.p().cast())));
        let right = self.__construct_from_tree_string_map_value_compare(
            __static_fancy_pointer_cast::<_, TreeNodeStringConst>(__src.__right),
            __construct,
        );
        let new_node_ptr = new_node.release();
        new_node_ptr.m().__is_black = __src.__is_black;
        new_node_ptr.m().__left = __static_fancy_pointer_cast::<_, __tree_node_base>(left.release());
        new_node_ptr.m().__right = __static_fancy_pointer_cast::<_, __tree_node_base>(right);
        if !new_node_ptr.__left.is_null() {
            new_node_ptr.__left.m().__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        if !new_node_ptr.__right.is_null() {
            new_node_ptr.__right.m().__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        new_node_ptr
    }

    pub unsafe fn __construct_node_string_value_type_string(
        &self,
        __args: Ptr<pair<string, string>>,
    ) -> UniquePtrStringValueTypeString {
        let na = self.__node_alloc_mut::<allocator<TreeNodeStringConst>>();
        let mut h = UniquePtrStringValueTypeString::new(
            allocator_traits::<allocator<TreeNodeStringConst>>::allocate(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        __construct_at_string_value_type(h.deref(), *na, __args);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl TreeI32SlotKind {
    #[inline]
    pub unsafe fn __emplace_unique_slot_kind(&self, __args: Ptr<PairSlotKindConst>) -> PairSlotKindValueType {
        __try_key_extraction::<
            tuple<SlotKind, i32, Ptr<rt::c_void>>,
            Ptr<PairSlotKindConst>,
            _,
            ValueTypeI32,
            __tree_node<ValueTypeI32, PairSlotKindConst>,
            Ptr<PairSlotKindConst>,
        >(
            move |__key: Ptr<tuple<SlotKind, i32, Ptr<rt::c_void>>>,
                  __args2: Ptr<PairSlotKindConst>|
                  -> PairSlotKindValueType {
                let pair { first: __parent, second: __child } = self.__find_equal_mut_6(__key);
                let mut r = __static_fancy_pointer_cast::<_, __tree_node<ValueTypeI32, PairSlotKindConst>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(UniquePtrSlotKind, h = self.__construct_node_slot_kind(__args2));
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                PairSlotKindValueType::with_u1(__tree_iterator::<ValueTypeI32, Ptr<__tree_node<ValueTypeI32, PairSlotKindConst>>>::with___tree_node(r), inserted)
            },
            move |__args2: Ptr<PairSlotKindConst>| -> PairSlotKindValueType {
                rt::scoped!(UniquePtrSlotKind, h = self.__construct_node_slot_kind(__args2));
                let pair { first: __parent, second: __child } = self.__find_equal_mut_pair_2(h.arrow().__get_value());
                let mut r = __static_fancy_pointer_cast::<_, __tree_node<ValueTypeI32, PairSlotKindConst>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                PairSlotKindValueType::with_u1(__tree_iterator::<ValueTypeI32, Ptr<__tree_node<ValueTypeI32, PairSlotKindConst>>>::with___tree_node(r), inserted)
            },
            __args,
        )
    }

    pub unsafe fn __construct_node_slot_kind(&self, __args: Ptr<PairSlotKindConst>) -> UniquePtrSlotKind {
        let na = self.__node_alloc_mut();
        let mut h = UniquePtrSlotKind::with_ptr_move(
            allocator_traits::<ZoneAllocator<__tree_node<ValueTypeI32, PairSlotKindConst>>>::allocate(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        __construct_at_slot_kind_ref(h.deref(), na, __args);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl TreeUsizeUsizeValueType {
    #[inline]
    pub unsafe fn __emplace_unique_usize(&self, __args: Ptr<usize>, __args_2: Ptr<usize>) -> PairUsizeValueTypeUsize {
        __try_key_extraction_closure::<_, _, usize, TreeNodeUsizeUsize, usize, usize>(
            move |__key: Ptr<usize>, __args2: Ptr<usize>, __args2_2: Ptr<usize>| -> PairUsizeValueTypeUsize {
                let pair { first: __parent, second: __child } = self.__find_equal_mut_5(__key);
                let mut r = __static_fancy_pointer_cast::<_, TreeNodeUsizeUsize>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeUsizeUsize, __tree_node_destructor<allocator<TreeNodeUsizeUsize>>>, h = self.__construct_node_2::<Ptr<usize>, Ptr<usize>, _, _, TreeNodeUsizeUsize>(*__args2, *__args2_2));
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                PairUsizeValueTypeUsize::with_u1(
                    __tree_iterator::<__value_type<usize, usize>, Ptr<TreeNodeUsizeUsize>>::with___tree_node(r),
                    inserted,
                )
            },
            move |__args2: usize, __args2_2: usize| -> PairUsizeValueTypeUsize {
                rt::scoped!(unique_ptr_2<TreeNodeUsizeUsize, __tree_node_destructor<allocator<TreeNodeUsizeUsize>>>, h = self.__construct_node_2::<Ptr<usize>, Ptr<usize>, _, _, TreeNodeUsizeUsize>(__args2, __args2_2));
                let pair { first: __parent, second: __child } = self.__find_equal_mut_pair_3(h.__get_value());
                let mut r = __static_fancy_pointer_cast::<_, TreeNodeUsizeUsize>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                PairUsizeValueTypeUsize::with_u1(
                    __tree_iterator::<__value_type<usize, usize>, Ptr<TreeNodeUsizeUsize>>::with___tree_node(r),
                    inserted,
                )
            },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn __lower_upper_bound_unique_impl_usize_value_type(&self, __v: Ptr<usize>) -> Ptr<__tree_end_node> {
        let mut rt_ = self.__root::<TreeNodeUsizeUsize>();
        let mut result = self.__end_node();
        let comp = LazySynthThreeWayComparatorUsizeUsizeUsize::new(self.value_comp());
        while !rt_.is_null() {
            let comp_res = comp.call_2(*__v, *rt_.__get_value());
            if comp_res.__less_2() {
                result = __static_fancy_pointer_cast::<_, __tree_end_node>(rt_);
                rt_ = __static_fancy_pointer_cast::<_, TreeNodeUsizeUsize>(rt_.__left);
            } else if comp_res.__greater_2() {
                rt_ = __static_fancy_pointer_cast::<_, TreeNodeUsizeUsize>(rt_.__right);
            } else {
                return __static_fancy_pointer_cast::<_, __tree_end_node>(rt_);
            }
        }
        result
    }

    #[inline]
    pub unsafe fn __lower_bound_unique_usize(
        &self,
        __v: Ptr<usize>,
    ) -> __tree_const_iterator<__value_type<usize, usize>, Ptr<TreeNodeUsizeUsize>> {
        __tree_const_iterator::with_void(self.__lower_upper_bound_unique_impl_usize_value_type(__v))
    }
}

impl TreeNodeCodeAssemblerVariableImpl {
    #[inline]
    pub unsafe fn __emplace_unique_code_assembler_variable_impl(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<Ptr<CodeAssemblerVariableImpl>>>>,
        __args_3: Ptr<tuple_0>,
    ) -> PairCodeAssemblerVariableImplValueType {
        __try_key_extraction_tuple::<
            _,
            _,
            _,
            Ptr<Node>,
            TreeNodeNodeCodeAssemblerVariableImpl,
            piecewise_construct_t,
            tuple_1<Ptr<Ptr<CodeAssemblerVariableImpl>>>,
            tuple_0,
        >(
            move |__key: Ptr<Ptr<CodeAssemblerVariableImpl>>,
                  __args2: Ptr<piecewise_construct_t>,
                  __args2_2: Ptr<tuple_1<Ptr<Ptr<CodeAssemblerVariableImpl>>>>,
                  __args2_3: Ptr<tuple_0>|
                  -> PairCodeAssemblerVariableImplValueType {
                let pair { first: __parent, second: __child } = self.__find_equal_mut_10(__key);
                let mut r = __static_fancy_pointer_cast::<_, TreeNodeNodeCodeAssemblerVariableImpl>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeNodeCodeAssemblerVariableImpl, __tree_node_destructor<allocator<TreeNodeNodeCodeAssemblerVariableImpl>>>, h = self.__construct_node_tuple::<tuple_0, TreeNodeNodeCodeAssemblerVariableImpl>(*__args2, *__args2_2, *__args2_3));
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                PairCodeAssemblerVariableImplValueType::with_u1(
                    __tree_iterator::<
                        __value_type<Ptr<CodeAssemblerVariableImpl>, Ptr<Node>>,
                        Ptr<TreeNodeNodeCodeAssemblerVariableImpl>,
                    >::with___tree_node(r),
                    inserted,
                )
            },
            move |__args2: piecewise_construct_t,
                  __args2_2: tuple_1<Ptr<Ptr<CodeAssemblerVariableImpl>>>,
                  __args2_3: tuple_0|
                  -> PairCodeAssemblerVariableImplValueType {
                rt::scoped!(unique_ptr_2<TreeNodeNodeCodeAssemblerVariableImpl, __tree_node_destructor<allocator<TreeNodeNodeCodeAssemblerVariableImpl>>>, h = self.__construct_node_tuple::<tuple_0, TreeNodeNodeCodeAssemblerVariableImpl>(__args2, __args2_2, __args2_3));
                let pair { first: __parent, second: __child } = self.__find_equal_mut_pair_6(h.__get_value());
                let mut r = __static_fancy_pointer_cast::<_, TreeNodeNodeCodeAssemblerVariableImpl>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                PairCodeAssemblerVariableImplValueType::with_u1(
                    __tree_iterator::<
                        __value_type<Ptr<CodeAssemblerVariableImpl>, Ptr<Node>>,
                        Ptr<TreeNodeNodeCodeAssemblerVariableImpl>,
                    >::with___tree_node(r),
                    inserted,
                )
            },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl TreeComputeStateFromManyPredecessorsVote {
    #[inline]
    pub unsafe fn __emplace_unique_top_level_live_range(
        &self,
        __args: Ptr<pair<Ptr<TopLevelLiveRange>, ComputeStateFromManyPredecessorsVote>>,
    ) -> PairTopLevelLiveRangeComputeStateFromManyPredecessorsVote {
        __try_key_extraction::<Ptr<TopLevelLiveRange>, pair<Ptr<TopLevelLiveRange>, ComputeStateFromManyPredecessorsVote>, _, __value_type<Ptr<TopLevelLiveRange>, ComputeStateFromManyPredecessorsVote>, TreeNodeComputeStateFromManyPredecessorsVote, Ptr<pair<Ptr<TopLevelLiveRange>, ComputeStateFromManyPredecessorsVote>>>(move |__key: Ptr<Ptr<TopLevelLiveRange>>, __args2: Ptr<pair<Ptr<TopLevelLiveRange>, ComputeStateFromManyPredecessorsVote>>| -> PairTopLevelLiveRangeComputeStateFromManyPredecessorsVote {
            let pair { first: __parent, second: __child } = self.__find_equal_mut_2(__key);
            let mut r = __static_fancy_pointer_cast::<_, TreeNodeComputeStateFromManyPredecessorsVote>(*__child);
            let mut inserted = false;
            if (*__child).is_null() {
                rt::scoped!(unique_ptr_2<TreeNodeComputeStateFromManyPredecessorsVote, __tree_node_destructor<ZoneAllocator<TreeNodeComputeStateFromManyPredecessorsVote>>>, h = self.__construct_node_top_level_live_range(__args2));
                self.__insert_node_at(__parent, __child, __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()));
                r = h.release();
                inserted = true;
            }
            PairTopLevelLiveRangeComputeStateFromManyPredecessorsVote::with_u1(__tree_iterator::<__value_type<Ptr<TopLevelLiveRange>, ComputeStateFromManyPredecessorsVote>, Ptr<TreeNodeComputeStateFromManyPredecessorsVote>>::with___tree_node(r), inserted)
        }, move |__args2: Ptr<pair<Ptr<TopLevelLiveRange>, ComputeStateFromManyPredecessorsVote>>| -> PairTopLevelLiveRangeComputeStateFromManyPredecessorsVote {
            rt::scoped!(unique_ptr_2<TreeNodeComputeStateFromManyPredecessorsVote, __tree_node_destructor<ZoneAllocator<TreeNodeComputeStateFromManyPredecessorsVote>>>, h = self.__construct_node_top_level_live_range(__args2));
            let pair { first: __parent, second: __child } = self.__find_equal_mut_pair_3(h.__get_value());
            let mut r = __static_fancy_pointer_cast::<_, TreeNodeComputeStateFromManyPredecessorsVote>(*__child);
            let mut inserted = false;
            if (*__child).is_null() {
                self.__insert_node_at(__parent, __child, __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()));
                r = h.release();
                inserted = true;
            }
            PairTopLevelLiveRangeComputeStateFromManyPredecessorsVote::with_u1(__tree_iterator::<__value_type<Ptr<TopLevelLiveRange>, ComputeStateFromManyPredecessorsVote>, Ptr<TreeNodeComputeStateFromManyPredecessorsVote>>::with___tree_node(r), inserted)
        }, __args)
    }

    pub unsafe fn __construct_node_top_level_live_range(
        &self,
        __args: Ptr<pair<Ptr<TopLevelLiveRange>, ComputeStateFromManyPredecessorsVote>>,
    ) -> unique_ptr_2<
        TreeNodeComputeStateFromManyPredecessorsVote,
        __tree_node_destructor<ZoneAllocator<TreeNodeComputeStateFromManyPredecessorsVote>>,
    > {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<
            TreeNodeComputeStateFromManyPredecessorsVote,
            __tree_node_destructor<ZoneAllocator<TreeNodeComputeStateFromManyPredecessorsVote>>,
        >>::with_ptr_move(
            allocator_traits::<ZoneAllocator<TreeNodeComputeStateFromManyPredecessorsVote>>::allocate(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        __construct_at_top_level_live_range(h.deref(), na, __args);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl TreeInlinedAllocationSmallZoneVector {
    #[inline]
    pub unsafe fn __emplace_unique_inlined_allocation(
        &self,
        __args: Ptr<Ptr<InlinedAllocation>>,
        __args_2: Ptr<Ptr<Zone>>,
    ) -> pair<TreeIteratorInlinedAllocation, bool> {
        __try_key_extraction_closure::<
            _,
            _,
            SmallZoneVector<Ptr<InlinedAllocation>, 2>,
            TreeNodeInlinedAllocation,
            Ptr<Ptr<InlinedAllocation>>,
            Ptr<Ptr<Zone>>,
        >(
            move |__key: Ptr<Ptr<InlinedAllocation>>,
                  __args2: Ptr<Ptr<InlinedAllocation>>,
                  __args2_2: Ptr<Ptr<Zone>>|
                  -> pair<TreeIteratorInlinedAllocation, bool> {
                let pair { first: __parent, second: __child } = self.__find_equal_mut(__key);
                let mut r = __static_fancy_pointer_cast::<_, TreeNodeInlinedAllocation>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeInlinedAllocation, __tree_node_destructor<ZoneAllocator<TreeNodeInlinedAllocation>>>, h = self.__construct_node_inlined_allocation(__args2, __args2_2));
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(TreeIteratorInlinedAllocation::with___tree_node(r), inserted)
            },
            move |__args2: Ptr<Ptr<InlinedAllocation>>,
                  __args2_2: Ptr<Ptr<Zone>>|
                  -> pair<TreeIteratorInlinedAllocation, bool> {
                rt::scoped!(unique_ptr_2<TreeNodeInlinedAllocation, __tree_node_destructor<ZoneAllocator<TreeNodeInlinedAllocation>>>, h = self.__construct_node_inlined_allocation(__args2, __args2_2));
                let pair { first: __parent, second: __child } = self.__find_equal_mut_pair(h.__get_value());
                let mut r = __static_fancy_pointer_cast::<_, TreeNodeInlinedAllocation>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(TreeIteratorInlinedAllocation::with___tree_node(r), inserted)
            },
            __args,
            __args_2,
        )
    }

    pub unsafe fn __construct_node_inlined_allocation(
        &self,
        __args: Ptr<Ptr<InlinedAllocation>>,
        __args_2: Ptr<Ptr<Zone>>,
    ) -> unique_ptr_2<TreeNodeInlinedAllocation, __tree_node_destructor<ZoneAllocator<TreeNodeInlinedAllocation>>> {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<
            TreeNodeInlinedAllocation,
            __tree_node_destructor<ZoneAllocator<TreeNodeInlinedAllocation>>,
        >>::with_ptr_move(
            allocator_traits::<ZoneAllocator<TreeNodeInlinedAllocation>>::allocate(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        __construct_at_value_type_ref::<_, _, _, _, _, _, ZoneAllocator<TreeNodeInlinedAllocation>, _>(
            h.deref(),
            na,
            *__args,
            *__args_2,
        );
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl TreeWasmCodePtr {
    #[inline]
    pub unsafe fn __emplace_hint_unique_wasm_code(
        &self,
        __p: __tree_const_iterator<__value_type<usize, Ptr<WasmCode>>, Ptr<TreeNodeWasmCode>>,
        __args: Ptr<usize>,
        __args_2: Ptr<Ptr<WasmCode>>,
    ) -> PairUsizeValueTypeWasmCodePtr {
        __try_key_extraction_closure::<_, _, Ptr<WasmCode>, TreeNodeWasmCode, usize, Ptr<WasmCode>>(
            move |__key: Ptr<usize>,
                  __args2: Ptr<usize>,
                  __args2_2: Ptr<Ptr<WasmCode>>|
                  -> PairUsizeValueTypeWasmCodePtr {
                let mut dummy = Ptr::<__tree_node_base>::null();
                let pair { first: __parent, second: __child } =
                    self.__find_equal_tree_const_iterator(__p, dummy.p(), __key);
                let mut r = __static_fancy_pointer_cast::<_, TreeNodeWasmCode>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeWasmCode, __tree_node_destructor<allocator<TreeNodeWasmCode>>>, h = self.__construct_node_2::<usize, Ptr<Ptr<WasmCode>>, _, _, TreeNodeWasmCode>(*__args2, *__args2_2));
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                PairUsizeValueTypeWasmCodePtr::with_u1(
                    __tree_iterator::<__value_type<usize, Ptr<WasmCode>>, Ptr<TreeNodeWasmCode>>::with___tree_node(r),
                    inserted,
                )
            },
            move |__args2: usize, __args2_2: Ptr<WasmCode>| -> PairUsizeValueTypeWasmCodePtr {
                rt::scoped!(unique_ptr_2<TreeNodeWasmCode, __tree_node_destructor<allocator<TreeNodeWasmCode>>>, h = self.__construct_node_2::<usize, Ptr<Ptr<WasmCode>>, _, _, TreeNodeWasmCode>(__args2, __args2_2));
                let mut dummy = Ptr::<__tree_node_base>::null();
                let pair { first: __parent, second: __child } =
                    self.__find_equal_tree_const_iterator(__p, dummy.p(), h.__get_value());
                let mut r = __static_fancy_pointer_cast::<_, TreeNodeWasmCode>(*__child);
                if (*__child).is_null() {
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                }
                PairUsizeValueTypeWasmCodePtr::with_u1(
                    __tree_iterator::<__value_type<usize, Ptr<WasmCode>>, Ptr<TreeNodeWasmCode>>::with___tree_node(r),
                    (*__child).is_null(),
                )
            },
            __args,
            __args_2,
        )
    }
}

impl TreeJitAllocation {
    #[inline]
    pub unsafe fn __insert_range_unique(&self, __first: MapIteratorJitAllocation, __last: MapIteratorJitAllocation) {
        if eq(__first, __last) {
            return;
        }
        if self.__root::<TreeNodeJitAllocation>().is_null() {
            self.__insert_node_at(self.__end_node_mut(), self.__end_node_mut().__left.p(), __static_fancy_pointer_cast::<_, __tree_node_base>(Ptr::to(&mut rt::scoped(self.__construct_node::<Ptr<pair<usize, JitAllocation>>, _, TreeNodeJitAllocation, StlAllocator<TreeNodeJitAllocation>>(__first.deref())).0).release()));
            __first.inc();
        }
        let mut max_node =
            __static_fancy_pointer_cast::<_, TreeNodeJitAllocation>(__tree_max(__static_fancy_pointer_cast::<
                _,
                __tree_node_base,
            >(
                self.__root::<TreeNodeJitAllocation>(),
            )));
        while ne(__first, __last) {
            __try_key_extraction_closure_closure_2::<_, _, Ptr<pair<usize, JitAllocation>>>(
                {
                    let max_node = max_node.p();
                    move |__key: Ptr<usize>, __val: Ptr<pair<usize, JitAllocation>>| {
                        if self.value_comp_mut().call_value((*max_node).__get_value(), *__key) {
                            // __key > __max_node
                            rt::scoped!(unique_ptr_2<TreeNodeJitAllocation, __tree_node_destructor<StlAllocator<TreeNodeJitAllocation>>>, nd = self.__construct_node::<Ptr<pair<usize, JitAllocation>>, _, TreeNodeJitAllocation, StlAllocator<TreeNodeJitAllocation>>(__val));
                            self.__insert_node_at(
                                __static_fancy_pointer_cast::<_, __tree_end_node>(*max_node),
                                (*max_node).__right.p(),
                                __static_fancy_pointer_cast::<_, __tree_node_base>(nd.get()),
                            );
                            *max_node.m() = nd.release();
                        } else {
                            let pair { first: __parent, second: __child } = self.__find_equal_mut(__key);
                            if (*__child).is_null() {
                                rt::scoped!(unique_ptr_2<TreeNodeJitAllocation, __tree_node_destructor<StlAllocator<TreeNodeJitAllocation>>>, nd = self.__construct_node::<Ptr<pair<usize, JitAllocation>>, _, TreeNodeJitAllocation, StlAllocator<TreeNodeJitAllocation>>(__val));
                                self.__insert_node_at(
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<_, __tree_node_base>(nd.release()),
                                );
                            }
                        }
                    }
                },
                {
                    let max_node = max_node.p();
                    move |__val: Ptr<pair<usize, JitAllocation>>| {
                        rt::scoped!(unique_ptr_2<TreeNodeJitAllocation, __tree_node_destructor<StlAllocator<TreeNodeJitAllocation>>>, nd = self.__construct_node::<Ptr<pair<usize, JitAllocation>>, _, TreeNodeJitAllocation, StlAllocator<TreeNodeJitAllocation>>(__val));
                        if self.value_comp_mut().call((*max_node).__get_value(), nd.__get_value()) {
                            // __node > __max_node
                            self.__insert_node_at(
                                __static_fancy_pointer_cast::<_, __tree_end_node>(*max_node),
                                (*max_node).__right.p(),
                                __static_fancy_pointer_cast::<_, __tree_node_base>(nd.get()),
                            );
                            *max_node.m() = nd.release();
                        } else {
                            let pair { first: __parent, second: __child } =
                                self.__find_equal_mut_pair(nd.__get_value());
                            if (*__child).is_null() {
                                self.__insert_node_at(
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<_, __tree_node_base>(nd.release()),
                                );
                            }
                        }
                    }
                },
                __first.deref(),
            );
            __first.inc();
        }
    }

    #[inline]
    pub unsafe fn __lower_upper_bound_unique_impl_usize_value_type(&self, __v: Ptr<usize>) -> Ptr<__tree_end_node> {
        let mut rt_ = self.__root::<TreeNodeJitAllocation>();
        let mut result = self.__end_node();
        let comp = LazySynthThreeWayComparatorJitAllocationUsize::new(self.value_comp());
        while !rt_.is_null() {
            let comp_res = comp.call::<__default_three_way_comparator<usize>>(*__v, rt_.__get_value());
            if comp_res.__less_2() {
                result = __static_fancy_pointer_cast::<_, __tree_end_node>(rt_);
                rt_ = __static_fancy_pointer_cast::<_, TreeNodeJitAllocation>(rt_.__left);
            } else if comp_res.__greater_2() {
                rt_ = __static_fancy_pointer_cast::<_, TreeNodeJitAllocation>(rt_.__right);
            } else {
                return __static_fancy_pointer_cast::<_, __tree_end_node>(rt_);
            }
        }
        result
    }

    pub unsafe fn __find_equal_tree_const_iterator(
        &self,
        __hint: __tree_const_iterator<__value_type<usize, JitAllocation>, Ptr<TreeNodeJitAllocation>>,
        __dummy: Ptr<Ptr<__tree_node_base>>,
        __v: Ptr<usize>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        if eq_tree_const_iterator(
            __hint,
            __tree_const_iterator::from___tree_iterator(self.end_mut::<TreeNodeJitAllocation>()),
        ) || self.value_comp_mut().call_value_value(*__v, __hint.deref())
        {
            // check before
            // __v < *__hint
            let prior = __hint;
            if eq_tree_const_iterator(
                prior,
                __tree_const_iterator::from___tree_iterator(self.begin_mut::<TreeNodeJitAllocation>()),
            ) || {
                let object = self.value_comp_mut();
                let a = (*prior.dec()).deref();
                object.call_value(a, *__v)
            } {
                // *prev(__hint) < __v < *__hint
                if __hint.__ptr.__left.is_null() {
                    return pair::with_u1(__hint.__ptr, __hint.__ptr.__left.p());
                }
                return pair::with_u1(
                    prior.__ptr,
                    __static_fancy_pointer_cast::<_, TreeNodeJitAllocation>(prior.__ptr).__right.p(),
                );
            }
            // __v <= *prev(__hint)
            return self.__find_equal_mut(__v);
        }
        if self.value_comp_mut().call_value(__hint.deref(), *__v) {
            // check after
            // *__hint < __v
            let next = iterator::next(__hint, 1);
            if eq_tree_const_iterator(
                next,
                __tree_const_iterator::from___tree_iterator(self.end_mut::<TreeNodeJitAllocation>()),
            ) || self.value_comp_mut().call_value_value(*__v, next.deref())
            {
                // *__hint < __v < *std::next(__hint)
                if __hint.__get_np().__right.is_null() {
                    return pair::with_u1(
                        __hint.__ptr,
                        __static_fancy_pointer_cast::<_, TreeNodeJitAllocation>(__hint.__ptr).__right.p(),
                    );
                }
                return pair::with_u1(next.__ptr, next.__ptr.__left.p());
            }
            // *next(__hint) <= __v
            return self.__find_equal_mut(__v);
        }
        // else __v == *__hint
        *__dummy.m() = __static_fancy_pointer_cast::<_, __tree_node_base>(__hint.__ptr);
        pair::with_u1(__hint.__ptr, __dummy)
    }

    pub unsafe fn __node_handle_merge_unique(&self, __source: Ptr<Self>) {
        let i = __source.begin_mut::<TreeNodeJitAllocation>();
        while tree::ne(i, __source.end_mut::<TreeNodeJitAllocation>()) {
            let src_ptr = i.__get_np();
            let pair { first: __parent, second: __child } = self.__find_equal_mut_pair(src_ptr.__get_value());
            i.inc();
            if !(*__child).is_null() {
                continue;
            }
            __source.__remove_node_pointer(src_ptr);
            self.__insert_node_at(__parent, __child, __static_fancy_pointer_cast::<_, __tree_node_base>(src_ptr));
        }
    }
}

impl TreeTree {
    #[inline]
    pub unsafe fn __insert_range_unique(
        &self,
        __first: __map_iterator<TreeIteratorTree>,
        __last: __map_iterator<TreeIteratorTree>,
    ) {
        if eq(__first, __last) {
            return;
        }
        if self.__root::<TreeNodeTree>().is_null() {
            self.__insert_node_at(
                self.__end_node_mut(),
                self.__end_node_mut().__left.p(),
                __static_fancy_pointer_cast::<_, __tree_node_base>(
                    Ptr::to(
                        &mut rt::scoped(self.__construct_node_5::<Ptr<pair<Vector<u32>, Ptr<Tree>>>>(__first.deref()))
                            .0,
                    )
                    .release(),
                ),
            );
            __first.inc();
        }
        let mut max_node =
            __static_fancy_pointer_cast::<_, TreeNodeTree>(__tree_max(__static_fancy_pointer_cast::<
                _,
                __tree_node_base,
            >(self.__root::<TreeNodeTree>())));
        while ne(__first, __last) {
            __try_key_extraction_closure_closure_2::<_, _, Ptr<pair<Vector<u32>, Ptr<Tree>>>>(
                {
                    let max_node = max_node.p();
                    move |__key: Ptr<Vector<u32>>, __val: Ptr<pair<Vector<u32>, Ptr<Tree>>>| {
                        if self.value_comp_mut().call_value((*max_node).__get_value(), *__key) {
                            // __key > __max_node
                            rt::scoped!(unique_ptr_2<TreeNodeTree, __tree_node_destructor<ZoneAllocator<TreeNodeTree>>>, nd = self.__construct_node_5::<Ptr<pair<Vector<u32>, Ptr<Tree>>>>(__val));
                            self.__insert_node_at(
                                __static_fancy_pointer_cast::<_, __tree_end_node>(*max_node),
                                (*max_node).__right.p(),
                                __static_fancy_pointer_cast::<_, __tree_node_base>(nd.get()),
                            );
                            *max_node.m() = nd.release();
                        } else {
                            let pair { first: __parent, second: __child } = self.__find_equal_mut_2(__key);
                            if (*__child).is_null() {
                                rt::scoped!(unique_ptr_2<TreeNodeTree, __tree_node_destructor<ZoneAllocator<TreeNodeTree>>>, nd = self.__construct_node_5::<Ptr<pair<Vector<u32>, Ptr<Tree>>>>(__val));
                                self.__insert_node_at(
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<_, __tree_node_base>(nd.release()),
                                );
                            }
                        }
                    }
                },
                {
                    let max_node = max_node.p();
                    move |__val: Ptr<pair<Vector<u32>, Ptr<Tree>>>| {
                        rt::scoped!(unique_ptr_2<TreeNodeTree, __tree_node_destructor<ZoneAllocator<TreeNodeTree>>>, nd = self.__construct_node_5::<Ptr<pair<Vector<u32>, Ptr<Tree>>>>(__val));
                        if self.value_comp_mut().call((*max_node).__get_value(), nd.__get_value()) {
                            // __node > __max_node
                            self.__insert_node_at(
                                __static_fancy_pointer_cast::<_, __tree_end_node>(*max_node),
                                (*max_node).__right.p(),
                                __static_fancy_pointer_cast::<_, __tree_node_base>(nd.get()),
                            );
                            *max_node.m() = nd.release();
                        } else {
                            let pair { first: __parent, second: __child } =
                                self.__find_equal_mut_pair_3(nd.__get_value());
                            if (*__child).is_null() {
                                self.__insert_node_at(
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<_, __tree_node_base>(nd.release()),
                                );
                            }
                        }
                    }
                },
                __first.deref(),
            );
            __first.inc();
        }
    }
}

impl TreeAssessment {
    #[inline]
    pub unsafe fn __insert_range_unique(
        &self,
        __first: MapConstIteratorAssessment,
        __last: MapConstIteratorAssessment,
    ) {
        if map::eq_tree_const_iterator(__first, __last) {
            return;
        }
        if self.__root::<TreeNodeAssessment>().is_null() {
            self.__insert_node_at(self.__end_node_mut(), self.__end_node_mut().__left.p(), __static_fancy_pointer_cast::<_, __tree_node_base>(Ptr::to(&mut rt::scoped(self.__construct_node::<Ptr<pair<InstructionOperand, Ptr<Assessment>>>, _, TreeNodeAssessment>(__first.deref())).0).release()));
            __first.inc();
        }
        let mut max_node =
            __static_fancy_pointer_cast::<_, TreeNodeAssessment>(__tree_max(__static_fancy_pointer_cast::<
                _,
                __tree_node_base,
            >(
                self.__root::<TreeNodeAssessment>()
            )));
        while ne_tree_const_iterator(__first, __last) {
            __try_key_extraction_closure_closure_2::<_, _, Ptr<pair<InstructionOperand, Ptr<Assessment>>>>(
                {
                    let max_node = max_node.p();
                    move |__key: Ptr<InstructionOperand>, __val: Ptr<pair<InstructionOperand, Ptr<Assessment>>>| {
                        if self.value_comp_mut().call_value((*max_node).__get_value(), __key) {
                            // __key > __max_node
                            rt::scoped!(unique_ptr_2<TreeNodeAssessment, __tree_node_destructor<ZoneAllocator<TreeNodeAssessment>>>, nd = self.__construct_node::<Ptr<pair<InstructionOperand, Ptr<Assessment>>>, _, TreeNodeAssessment>(__val));
                            self.__insert_node_at(
                                __static_fancy_pointer_cast::<_, __tree_end_node>(*max_node),
                                (*max_node).__right.p(),
                                __static_fancy_pointer_cast::<_, __tree_node_base>(nd.get()),
                            );
                            *max_node.m() = nd.release();
                        } else {
                            let pair { first: __parent, second: __child } = self.__find_equal_mut_2(__key);
                            if (*__child).is_null() {
                                rt::scoped!(unique_ptr_2<TreeNodeAssessment, __tree_node_destructor<ZoneAllocator<TreeNodeAssessment>>>, nd = self.__construct_node::<Ptr<pair<InstructionOperand, Ptr<Assessment>>>, _, TreeNodeAssessment>(__val));
                                self.__insert_node_at(
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<_, __tree_node_base>(nd.release()),
                                );
                            }
                        }
                    }
                },
                {
                    let max_node = max_node.p();
                    move |__val: Ptr<pair<InstructionOperand, Ptr<Assessment>>>| {
                        rt::scoped!(unique_ptr_2<TreeNodeAssessment, __tree_node_destructor<ZoneAllocator<TreeNodeAssessment>>>, nd = self.__construct_node::<Ptr<pair<InstructionOperand, Ptr<Assessment>>>, _, TreeNodeAssessment>(__val));
                        if self.value_comp_mut().call((*max_node).__get_value(), nd.__get_value()) {
                            // __node > __max_node
                            self.__insert_node_at(
                                __static_fancy_pointer_cast::<_, __tree_end_node>(*max_node),
                                (*max_node).__right.p(),
                                __static_fancy_pointer_cast::<_, __tree_node_base>(nd.get()),
                            );
                            *max_node.m() = nd.release();
                        } else {
                            let pair { first: __parent, second: __child } =
                                self.__find_equal_mut_pair_3(nd.__get_value());
                            if (*__child).is_null() {
                                self.__insert_node_at(
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<_, __tree_node_base>(nd.release()),
                                );
                            }
                        }
                    }
                },
                __first.deref(),
            );
            __first.inc();
        }
    }
}

impl TreeI8CharTraitsString {
    #[inline]
    pub unsafe fn __insert_range_unique_string_2(&self, mut __first: Ptr<string>, __last: Ptr<string>) {
        if __first == __last {
            return;
        }
        if self.__root::<__tree_node<string, string>>().is_null() {
            self.__insert_node_at(self.__end_node_mut(), self.__end_node_mut().__left.p(), __static_fancy_pointer_cast::<_, __tree_node_base>(Ptr::to(&mut rt::scoped(self.__construct_node::<Ptr<string>, _, __tree_node<string, string>, allocator<__tree_node<string, string>>>(__first)).0).release()));
            __first = __first.add(1);
        }
        let mut max_node =
            __static_fancy_pointer_cast::<_, __tree_node<string, string>>(__tree_max(__static_fancy_pointer_cast::<
                _,
                __tree_node_base,
            >(
                self.__root::<__tree_node<string, string>>(),
            )));
        while __first != __last {
            __try_key_extraction_closure_closure::<_, Ptr<string>>(
                {
                    let max_node = max_node.p();
                    move |__key: Ptr<string>, __val: Ptr<string>| {
                        if self.value_comp_mut().call_string((*max_node).__get_value(), __key) {
                            // __key > __max_node
                            rt::scoped!(UniquePtrStringTreeNode, nd = self.__construct_node::<Ptr<string>, _, __tree_node<string, string>, allocator<__tree_node<string, string>>>(__val));
                            self.__insert_node_at(
                                __static_fancy_pointer_cast::<_, __tree_end_node>(*max_node),
                                (*max_node).__right.p(),
                                __static_fancy_pointer_cast::<_, __tree_node_base>(nd.get()),
                            );
                            *max_node.m() = nd.release();
                        } else {
                            let pair { first: __parent, second: __child } = self.__find_equal_mut_string(__key);
                            if (*__child).is_null() {
                                rt::scoped!(UniquePtrStringTreeNode, nd = self.__construct_node::<Ptr<string>, _, __tree_node<string, string>, allocator<__tree_node<string, string>>>(__val));
                                self.__insert_node_at(
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<_, __tree_node_base>(nd.release()),
                                );
                            }
                        }
                    }
                },
                {
                    let max_node = max_node.p();
                    move |__val: Ptr<string>| {
                        rt::scoped!(UniquePtrStringTreeNode, nd = self.__construct_node::<Ptr<string>, _, __tree_node<string, string>, allocator<__tree_node<string, string>>>(__val));
                        if self.value_comp_mut().call_string((*max_node).__get_value(), nd.arrow().__get_value()) {
                            // __node > __max_node
                            self.__insert_node_at(
                                __static_fancy_pointer_cast::<_, __tree_end_node>(*max_node),
                                (*max_node).__right.p(),
                                __static_fancy_pointer_cast::<_, __tree_node_base>(nd.get()),
                            );
                            *max_node.m() = nd.release();
                        } else {
                            let pair { first: __parent, second: __child } =
                                self.__find_equal_mut_string(nd.arrow().__get_value());
                            if (*__child).is_null() {
                                self.__insert_node_at(
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<_, __tree_node_base>(nd.release()),
                                );
                            }
                        }
                    }
                },
                __first,
            );
            __first = __first.add(1);
        }
    }

    /// FIXME: Make this function const qualified. Unfortunately doing so
    /// breaks existing code which uses non-const callable comparators.
    pub unsafe fn __find_equal_mut_str(
        &self,
        __v: Ptr<Ptr<i8>>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        let mut nd = self.__root::<__tree_node<string, string>>();
        if nd.is_null() {
            let end = self.__end_node_mut();
            return pair::with_u1(end, end.__left.p());
        }
        let mut node_ptr = self.__root_ptr();
        loop {
            let comp_res = __lazy_synth_three_way_comparator::<LessVoid, Ptr<i8>, string>::call::<
                _,
                _,
                __default_three_way_comparator_2<Ptr<i8>, string>,
                (),
            >(*__v, nd.__get_value());
            if comp_res.__less_2() {
                if nd.__left.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__left.p());
                }
                node_ptr = nd.__left.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<string, string>>(nd.__left);
            } else if comp_res.__greater_2() {
                if nd.__right.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__right.p());
                }
                node_ptr = nd.__right.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<string, string>>(nd.__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __count_unique_string_basic_string(&self, __k: Ptr<string>) -> usize {
        let mut rt_ = self.__root::<__tree_node<string, string>>();
        while !rt_.is_null() {
            let comp_res = __lazy_synth_three_way_comparator::<less<string>, string, string>::call::<
                _,
                _,
                __default_three_way_comparator_2<string, string>,
                (),
            >(__k, rt_.__get_value());
            if comp_res.__less_2() {
                rt_ = __static_fancy_pointer_cast::<_, __tree_node<string, string>>(rt_.__left);
            } else if comp_res.__greater_2() {
                rt_ = __static_fancy_pointer_cast::<_, __tree_node<string, string>>(rt_.__right);
            } else {
                return 1;
            }
        }
        0
    }
}

impl TreeI32ValueNode {
    #[inline]
    pub unsafe fn __insert_range_unique_value_node(
        &self,
        __first: TreeConstIteratorValueNode,
        __last: TreeConstIteratorValueNode,
    ) {
        if eq_tree_const_iterator(__first, __last) {
            return;
        }
        if self.__root::<__tree_node<tuple_3<Ptr<ValueNode>>, tuple_3<Ptr<ValueNode>>>>().is_null() {
            self.__insert_node_at(self.__end_node_mut(), self.__end_node_mut().__left.p(), __static_fancy_pointer_cast::<_, __tree_node_base>(Ptr::to(&mut rt::scoped(self.__construct_node::<Ptr<tuple_3<Ptr<ValueNode>>>, _, __tree_node<tuple_3<Ptr<ValueNode>>, tuple_3<Ptr<ValueNode>>>>(__first.deref())).0).release()));
            __first.inc();
        }
        let mut max_node = __static_fancy_pointer_cast::<
            _,
            __tree_node<tuple_3<Ptr<ValueNode>>, tuple_3<Ptr<ValueNode>>>,
        >(__tree_max(__static_fancy_pointer_cast::<_, __tree_node_base>(
            self.__root::<__tree_node<tuple_3<Ptr<ValueNode>>, tuple_3<Ptr<ValueNode>>>>(),
        )));
        while tree::ne_tree_const_iterator(__first, __last) {
            __try_key_extraction_closure_closure::<_, Ptr<tuple_3<Ptr<ValueNode>>>>(
                {
                    let max_node = max_node.p();
                    move |__key: Ptr<tuple_3<Ptr<ValueNode>>>, __val: Ptr<tuple_3<Ptr<ValueNode>>>| {
                        if self.value_comp_mut().call((*max_node).__get_value(), __key) {
                            // __key > __max_node
                            rt::scoped!(UniquePtrValueNodeTuple, nd = self.__construct_node::<Ptr<tuple_3<Ptr<ValueNode>>>, _, __tree_node<tuple_3<Ptr<ValueNode>>, tuple_3<Ptr<ValueNode>>>>(__val));
                            self.__insert_node_at(
                                __static_fancy_pointer_cast::<_, __tree_end_node>(*max_node),
                                (*max_node).__right.p(),
                                __static_fancy_pointer_cast::<_, __tree_node_base>(nd.get()),
                            );
                            *max_node.m() = nd.release();
                        } else {
                            let pair { first: __parent, second: __child } = self.__find_equal_mut_value_node(__key);
                            if (*__child).is_null() {
                                rt::scoped!(UniquePtrValueNodeTuple, nd = self.__construct_node::<Ptr<tuple_3<Ptr<ValueNode>>>, _, __tree_node<tuple_3<Ptr<ValueNode>>, tuple_3<Ptr<ValueNode>>>>(__val));
                                self.__insert_node_at(
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<_, __tree_node_base>(nd.release()),
                                );
                            }
                        }
                    }
                },
                {
                    let max_node = max_node.p();
                    move |__val: Ptr<tuple_3<Ptr<ValueNode>>>| {
                        rt::scoped!(UniquePtrValueNodeTuple, nd = self.__construct_node::<Ptr<tuple_3<Ptr<ValueNode>>>, _, __tree_node<tuple_3<Ptr<ValueNode>>, tuple_3<Ptr<ValueNode>>>>(__val));
                        if self.value_comp_mut().call((*max_node).__get_value(), nd.arrow().__get_value()) {
                            // __node > __max_node
                            self.__insert_node_at(
                                __static_fancy_pointer_cast::<_, __tree_end_node>(*max_node),
                                (*max_node).__right.p(),
                                __static_fancy_pointer_cast::<_, __tree_node_base>(nd.get()),
                            );
                            *max_node.m() = nd.release();
                        } else {
                            let pair { first: __parent, second: __child } =
                                self.__find_equal_mut_value_node(nd.arrow().__get_value());
                            if (*__child).is_null() {
                                self.__insert_node_at(
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<_, __tree_node_base>(nd.release()),
                                );
                            }
                        }
                    }
                },
                __first.deref(),
            );
            __first.inc();
        }
    }

    pub unsafe fn __find_equal_mut_value_node(
        &self,
        __v: Ptr<tuple_3<Ptr<ValueNode>>>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        let mut nd = self.__root::<__tree_node<tuple_3<Ptr<ValueNode>>, tuple_3<Ptr<ValueNode>>>>();
        if nd.is_null() {
            let end = self.__end_node_mut();
            return pair::with_u1(end, end.__left.p());
        }
        let mut node_ptr = self.__root_ptr();
        loop {
            let comp_res = LazySynthThreeWayComparatorValueNode::call::<
                _,
                _,
                __default_three_way_comparator_2<tuple_3<Ptr<ValueNode>>, tuple_3<Ptr<ValueNode>>>,
                _,
            >(__v, nd.__get_value());
            if comp_res.__less_2() {
                if nd.__left.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__left.p());
                }
                node_ptr = nd.__left.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<tuple_3<Ptr<ValueNode>>, tuple_3<Ptr<ValueNode>>>>(
                    nd.__left,
                );
            } else if comp_res.__greater_2() {
                if nd.__right.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__right.p());
                }
                node_ptr = nd.__right.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<tuple_3<Ptr<ValueNode>>, tuple_3<Ptr<ValueNode>>>>(
                    nd.__right,
                );
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }
}

impl TreeInstructionOperand_2 {
    #[inline]
    pub unsafe fn __insert_range_unique(
        &self,
        __first: __tree_const_iterator<InstructionOperand, Ptr<__tree_node<InstructionOperand, InstructionOperand>>>,
        __last: __tree_const_iterator<InstructionOperand, Ptr<__tree_node<InstructionOperand, InstructionOperand>>>,
    ) {
        if eq_tree_const_iterator(__first, __last) {
            return;
        }
        if self.__root::<__tree_node<InstructionOperand, InstructionOperand>>().is_null() {
            self.__insert_node_at(self.__end_node_mut(), self.__end_node_mut().__left.p(), __static_fancy_pointer_cast::<_, __tree_node_base>(Ptr::to(&mut rt::scoped(self.__construct_node::<Ptr<InstructionOperand>, _, __tree_node<InstructionOperand, InstructionOperand>>(__first.deref())).0).release()));
            __first.inc();
        }
        let mut max_node = __static_fancy_pointer_cast::<_, __tree_node<InstructionOperand, InstructionOperand>>(
            __tree_max(__static_fancy_pointer_cast::<_, __tree_node_base>(
                self.__root::<__tree_node<InstructionOperand, InstructionOperand>>(),
            )),
        );
        while tree::ne_tree_const_iterator(__first, __last) {
            __try_key_extraction_closure_closure::<_, Ptr<InstructionOperand>>(
                {
                    let max_node = max_node.p();
                    move |__key: Ptr<InstructionOperand>, __val: Ptr<InstructionOperand>| {
                        if self.value_comp_mut().call((*max_node).__get_value(), __key) {
                            // __key > __max_node
                            rt::scoped!(UniquePtrInstructionOperandZoneAllocator, nd = self.__construct_node::<Ptr<InstructionOperand>, _, __tree_node<InstructionOperand, InstructionOperand>>(__val));
                            self.__insert_node_at(
                                __static_fancy_pointer_cast::<_, __tree_end_node>(*max_node),
                                (*max_node).__right.p(),
                                __static_fancy_pointer_cast::<_, __tree_node_base>(nd.get()),
                            );
                            *max_node.m() = nd.release();
                        } else {
                            let pair { first: __parent, second: __child } = self.__find_equal_mut_3(__key);
                            if (*__child).is_null() {
                                rt::scoped!(UniquePtrInstructionOperandZoneAllocator, nd = self.__construct_node::<Ptr<InstructionOperand>, _, __tree_node<InstructionOperand, InstructionOperand>>(__val));
                                self.__insert_node_at(
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<_, __tree_node_base>(nd.release()),
                                );
                            }
                        }
                    }
                },
                {
                    let max_node = max_node.p();
                    move |__val: Ptr<InstructionOperand>| {
                        rt::scoped!(UniquePtrInstructionOperandZoneAllocator, nd = self.__construct_node::<Ptr<InstructionOperand>, _, __tree_node<InstructionOperand, InstructionOperand>>(__val));
                        if self.value_comp_mut().call((*max_node).__get_value(), nd.arrow().__get_value()) {
                            // __node > __max_node
                            self.__insert_node_at(
                                __static_fancy_pointer_cast::<_, __tree_end_node>(*max_node),
                                (*max_node).__right.p(),
                                __static_fancy_pointer_cast::<_, __tree_node_base>(nd.get()),
                            );
                            *max_node.m() = nd.release();
                        } else {
                            let pair { first: __parent, second: __child } =
                                self.__find_equal_mut_3(nd.arrow().__get_value());
                            if (*__child).is_null() {
                                self.__insert_node_at(
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<_, __tree_node_base>(nd.release()),
                                );
                            }
                        }
                    }
                },
                __first.deref(),
            );
            __first.inc();
        }
    }
}

impl TreeCodeEntryMapInfo {
    #[inline]
    pub unsafe fn __upper_bound_multi(
        &self,
        __v: Ptr<usize>,
    ) -> __tree_iterator<__value_type<usize, CodeEntryMapInfo>, Ptr<TreeNodeCodeEntryMapInfo>> {
        self.__upper_bound_multi_with_root(__v, self.__root::<TreeNodeCodeEntryMapInfo>(), self.__end_node_mut())
    }

    pub unsafe fn __lower_bound_multi(
        &self,
        __v: Ptr<usize>,
        mut __root: Ptr<TreeNodeCodeEntryMapInfo>,
        mut __result: Ptr<__tree_end_node>,
    ) -> __tree_iterator<__value_type<usize, CodeEntryMapInfo>, Ptr<TreeNodeCodeEntryMapInfo>> {
        while !__root.is_null() {
            if !self.value_comp_mut().call_value(__root.__get_value(), *__v) {
                __result = __static_fancy_pointer_cast::<_, __tree_end_node>(__root);
                __root = __static_fancy_pointer_cast::<_, TreeNodeCodeEntryMapInfo>(__root.__left);
            } else {
                __root = __static_fancy_pointer_cast::<_, TreeNodeCodeEntryMapInfo>(__root.__right);
            }
        }
        __tree_iterator::with_void(__result)
    }

    pub unsafe fn __upper_bound_multi_with_root(
        &self,
        __v: Ptr<usize>,
        mut __root: Ptr<TreeNodeCodeEntryMapInfo>,
        mut __result: Ptr<__tree_end_node>,
    ) -> __tree_iterator<__value_type<usize, CodeEntryMapInfo>, Ptr<TreeNodeCodeEntryMapInfo>> {
        while !__root.is_null() {
            if self.value_comp_mut().call_value_value(*__v, __root.__get_value()) {
                __result = __static_fancy_pointer_cast::<_, __tree_end_node>(__root);
                __root = __static_fancy_pointer_cast::<_, TreeNodeCodeEntryMapInfo>(__root.__left);
            } else {
                __root = __static_fancy_pointer_cast::<_, TreeNodeCodeEntryMapInfo>(__root.__right);
            }
        }
        __tree_iterator::with_void(__result)
    }

    pub unsafe fn __equal_range_multi(&self, __k: Ptr<usize>) -> PairUsizeValueTypeUsizeValueType {
        let mut result = self.__end_node_mut();
        let mut rt_ = self.__root::<TreeNodeCodeEntryMapInfo>();
        let comp = LazySynthThreeWayComparatorCodeEntryMapInfo::new(self.value_comp_mut());
        while !rt_.is_null() {
            let comp_res = comp.call::<__default_three_way_comparator<usize>>(*__k, rt_.__get_value());
            if comp_res.__less_2() {
                result = __static_fancy_pointer_cast::<_, __tree_end_node>(rt_);
                rt_ = __static_fancy_pointer_cast::<_, TreeNodeCodeEntryMapInfo>(rt_.__left);
            } else if comp_res.__greater_2() {
                rt_ = __static_fancy_pointer_cast::<_, TreeNodeCodeEntryMapInfo>(rt_.__right);
            } else {
                return PairUsizeValueTypeUsizeValueType::with_u1(
                    self.__lower_bound_multi(
                        __k,
                        __static_fancy_pointer_cast::<_, TreeNodeCodeEntryMapInfo>(rt_.__left),
                        __static_fancy_pointer_cast::<_, __tree_end_node>(rt_),
                    ),
                    self.__upper_bound_multi_with_root(
                        __k,
                        __static_fancy_pointer_cast::<_, TreeNodeCodeEntryMapInfo>(rt_.__right),
                        result,
                    ),
                );
            }
        }
        PairUsizeValueTypeUsizeValueType::with_u1(
            __tree_iterator::<__value_type<usize, CodeEntryMapInfo>, Ptr<TreeNodeCodeEntryMapInfo>>::with_void(result),
            __tree_iterator::<__value_type<usize, CodeEntryMapInfo>, Ptr<TreeNodeCodeEntryMapInfo>>::with_void(result),
        )
    }
}

impl TreeU16 {
    #[inline]
    pub unsafe fn __construct_from_tree_u16(
        &self,
        __src: Ptr<__tree_node_2<u16>>,
        __construct: impl Fn(u16) -> UniquePtrU16Allocator + Copy,
    ) -> Ptr<__tree_node_2<u16>> {
        if __src.is_null() {
            return Ptr::null();
        }
        rt::scoped!(UniquePtrU16Allocator, new_node = __construct(*__src.__get_value()));
        rt::scoped!(
            unique_ptr_2<__tree_node_2<u16>, TreeDeleterU16>,
            left = <unique_ptr_2<__tree_node_2<u16>, TreeDeleterU16>>::with_ptr_move(
                self.__construct_from_tree_u16(
                    __static_fancy_pointer_cast::<_, __tree_node_2<u16>>(__src.__left),
                    __construct
                ),
                TreeDeleterU16::new(self.__begin_node.p().cast())
            )
        );
        let right = self.__construct_from_tree_u16(
            __static_fancy_pointer_cast::<_, __tree_node_2<u16>>(__src.__right),
            __construct,
        );
        let new_node_ptr = new_node.release();
        new_node_ptr.m().__is_black = __src.__is_black;
        new_node_ptr.m().__left = __static_fancy_pointer_cast::<_, __tree_node_base>(left.release());
        new_node_ptr.m().__right = __static_fancy_pointer_cast::<_, __tree_node_base>(right);
        if !new_node_ptr.__left.is_null() {
            new_node_ptr.__left.m().__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        if !new_node_ptr.__right.is_null() {
            new_node_ptr.__right.m().__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        new_node_ptr
    }
}

impl TreeUsizeUsize {
    #[inline]
    pub unsafe fn __construct_from_tree_usize(
        &self,
        __src: Ptr<__tree_node<usize, usize>>,
        __construct: impl Fn(usize) -> UniquePtrUsizeTreeNodeAllocator + Copy,
    ) -> Ptr<__tree_node<usize, usize>> {
        if __src.is_null() {
            return Ptr::null();
        }
        rt::scoped!(UniquePtrUsizeTreeNodeAllocator, new_node = __construct(*__src.__get_value()));
        rt::scoped!(
            unique_ptr_2<__tree_node<usize, usize>, TreeDeleterUsizeUsizeAllocator>,
            left = <unique_ptr_2<__tree_node<usize, usize>, TreeDeleterUsizeUsizeAllocator>>::with_ptr_move(
                self.__construct_from_tree_usize(
                    __static_fancy_pointer_cast::<_, __tree_node<usize, usize>>(__src.__left),
                    __construct
                ),
                TreeDeleterUsizeUsizeAllocator::new(self.__begin_node.p().cast())
            )
        );
        let right = self.__construct_from_tree_usize(
            __static_fancy_pointer_cast::<_, __tree_node<usize, usize>>(__src.__right),
            __construct,
        );
        let new_node_ptr = new_node.release();
        new_node_ptr.m().__is_black = __src.__is_black;
        new_node_ptr.m().__left = __static_fancy_pointer_cast::<_, __tree_node_base>(left.release());
        new_node_ptr.m().__right = __static_fancy_pointer_cast::<_, __tree_node_base>(right);
        if !new_node_ptr.__left.is_null() {
            new_node_ptr.__left.m().__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        if !new_node_ptr.__right.is_null() {
            new_node_ptr.__right.m().__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        new_node_ptr
    }
}

impl TreeSegmentedTableSegment_2 {
    pub unsafe fn swap(&self, __t: Ptr<Self>) {
        swap_mut(self.__begin_node.p(), __t.__begin_node.p());
        swap_mut(self.__end_node.p(), __t.__end_node.p());
        swap_mut(self.__size.p(), __t.__size.p());
        swap_mut_less::<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>>(
            self.__begin_node.p().cast(),
            __t.__begin_node.p().cast(),
        );
        if self.__size == 0 {
            self.m().__begin_node = self.__end_node_mut();
        } else {
            self.__end_node_mut().__left.m().__parent = self.__end_node_mut();
        }
        if __t.__size == 0 {
            __t.m().__begin_node = __t.__end_node_mut();
        } else {
            __t.__end_node_mut().__left.m().__parent = __t.__end_node_mut();
        }
    }

    pub unsafe fn __node_handle_merge_unique(&self, __source: Ptr<Self>) {
        let i = __source.begin_mut::<__tree_node_2<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>>>();
        while tree::ne(
            i,
            __source.end_mut::<__tree_node_2<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>>>(),
        ) {
            let src_ptr = i.__get_np();
            let pair { first: __parent, second: __child } = self.__find_equal_mut_5(src_ptr.__get_value());
            i.inc();
            if !(*__child).is_null() {
                continue;
            }
            __source.__remove_node_pointer(src_ptr);
            self.__insert_node_at(__parent, __child, __static_fancy_pointer_cast::<_, __tree_node_base>(src_ptr));
        }
    }
}

impl TreeSourceTextModuleDescriptorEntryAstRawStringComparer {
    /// Find upper_bound place to insert
    /// Set __parent to parent of null leaf
    /// Return reference to null leaf
    pub unsafe fn __find_leaf_high(
        &self,
        __parent: Ptr<Ptr<__tree_end_node>>,
        __v: Ptr<pair<Ptr<AstRawString>, Ptr<SourceTextModuleDescriptorEntry>>>,
    ) -> Ptr<Ptr<__tree_node_base>> {
        let mut nd = self.__root::<TreeNodeSourceTextModuleDescriptorEntry>();
        if !nd.is_null() {
            loop {
                if self.value_comp_mut().call(*__v, *nd.__get_value()) {
                    if !nd.__left.is_null() {
                        nd = __static_fancy_pointer_cast::<_, TreeNodeSourceTextModuleDescriptorEntry>(nd.__left);
                    } else {
                        *__parent.m() = __static_fancy_pointer_cast::<_, __tree_end_node>(nd);
                        return (*__parent).__left.p();
                    }
                } else if !nd.__right.is_null() {
                    nd = __static_fancy_pointer_cast::<_, TreeNodeSourceTextModuleDescriptorEntry>(nd.__right);
                } else {
                    *__parent.m() = __static_fancy_pointer_cast::<_, __tree_end_node>(nd);
                    return nd.__right.p();
                }
            }
        }
        *__parent.m() = self.__end_node_mut();
        (*__parent).__left.p()
    }

    pub unsafe fn __emplace_multi(
        &self,
        __args: Ptr<Ptr<AstRawString>>,
        __args_2: Ptr<Ptr<SourceTextModuleDescriptorEntry>>,
    ) -> __tree_iterator<
        __value_type<Ptr<AstRawString>, Ptr<SourceTextModuleDescriptorEntry>>,
        Ptr<TreeNodeSourceTextModuleDescriptorEntry>,
    > {
        rt::scoped!(unique_ptr_2<TreeNodeSourceTextModuleDescriptorEntry, __tree_node_destructor<ZoneAllocator<TreeNodeSourceTextModuleDescriptorEntry>>>, h = self.__construct_node_2::<Ptr<Ptr<AstRawString>>, Ptr<Ptr<SourceTextModuleDescriptorEntry>>, _, _>(__args, __args_2));
        let mut parent = Ptr::<__tree_end_node>::null();
        let child = self.__find_leaf_high(parent.p(), h.__get_value());
        self.__insert_node_at(parent, child, __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()));
        __tree_iterator::with___tree_node(__static_fancy_pointer_cast_2(h.release()))
    }
}

impl TreeHeapObjectHeader {
    pub unsafe fn __find_equal_tree_const_iterator(
        &self,
        __hint: __tree_const_iterator<
            Ptr<HeapObjectHeader>,
            Ptr<__tree_node<Ptr<HeapObjectHeader>, Ptr<HeapObjectHeader>>>,
        >,
        __dummy: Ptr<Ptr<__tree_node_base>>,
        __v: Ptr<Ptr<HeapObjectHeader>>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        if eq_tree_const_iterator(
            __hint,
            __tree_const_iterator::from___tree_iterator(
                self.end_mut::<__tree_node<Ptr<HeapObjectHeader>, Ptr<HeapObjectHeader>>>(),
            ),
        ) || self.value_comp_mut().call(*__v, *__hint.deref())
        {
            // check before
            // __v < *__hint
            let prior = __hint;
            if eq_tree_const_iterator(
                prior,
                __tree_const_iterator::from___tree_iterator(
                    self.begin_mut::<__tree_node<Ptr<HeapObjectHeader>, Ptr<HeapObjectHeader>>>(),
                ),
            ) || {
                let object = self.value_comp_mut();
                let p = (*prior.dec()).deref();
                object.call(*p, *__v)
            } {
                // *prev(__hint) < __v < *__hint
                if __hint.__ptr.__left.is_null() {
                    return pair::with_u1(__hint.__ptr, __hint.__ptr.__left.p());
                }
                return pair::with_u1(
                    prior.__ptr,
                    __static_fancy_pointer_cast::<_, __tree_node<Ptr<HeapObjectHeader>, Ptr<HeapObjectHeader>>>(
                        prior.__ptr,
                    )
                    .__right
                    .p(),
                );
            }
            // __v <= *prev(__hint)
            return self.__find_equal_mut(__v);
        }
        if self.value_comp_mut().call(*__hint.deref(), *__v) {
            // check after
            // *__hint < __v
            let next = iterator::next(__hint, 1);
            if eq_tree_const_iterator(
                next,
                __tree_const_iterator::from___tree_iterator(
                    self.end_mut::<__tree_node<Ptr<HeapObjectHeader>, Ptr<HeapObjectHeader>>>(),
                ),
            ) || self.value_comp_mut().call(*__v, *next.deref())
            {
                // *__hint < __v < *std::next(__hint)
                if __hint.__get_np().__right.is_null() {
                    return pair::with_u1(
                        __hint.__ptr,
                        __static_fancy_pointer_cast::<_, __tree_node<Ptr<HeapObjectHeader>, Ptr<HeapObjectHeader>>>(
                            __hint.__ptr,
                        )
                        .__right
                        .p(),
                    );
                }
                return pair::with_u1(next.__ptr, next.__ptr.__left.p());
            }
            // *next(__hint) <= __v
            return self.__find_equal_mut(__v);
        }
        // else __v == *__hint
        *__dummy.m() = __static_fancy_pointer_cast::<_, __tree_node_base>(__hint.__ptr);
        pair::with_u1(__hint.__ptr, __dummy)
    }
}

impl __tree<AddressRegion, StartAddressLess, allocator<AddressRegion>> {
    pub unsafe fn __find_equal_tree_const_iterator(
        &self,
        __hint: __tree_const_iterator<AddressRegion, Ptr<__tree_node<AddressRegion, AddressRegion>>>,
        __dummy: Ptr<Ptr<__tree_node_base>>,
        __v: Ptr<AddressRegion>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        if eq_tree_const_iterator(
            __hint,
            __tree_const_iterator::from___tree_iterator(self.end_mut::<__tree_node<AddressRegion, AddressRegion>>()),
        ) || self.value_comp_mut().call(*__v, *__hint.deref())
        {
            // check before
            // __v < *__hint
            let prior = __hint;
            if eq_tree_const_iterator(
                prior,
                __tree_const_iterator::from___tree_iterator(
                    self.begin_mut::<__tree_node<AddressRegion, AddressRegion>>(),
                ),
            ) || {
                let object = self.value_comp_mut();
                let a = *(*prior.dec()).deref();
                object.call(a, *__v)
            } {
                // *prev(__hint) < __v < *__hint
                if __hint.__ptr.__left.is_null() {
                    return pair::with_u1(__hint.__ptr, __hint.__ptr.__left.p());
                }
                return pair::with_u1(
                    prior.__ptr,
                    __static_fancy_pointer_cast::<_, __tree_node<AddressRegion, AddressRegion>>(prior.__ptr)
                        .__right
                        .p(),
                );
            }
            // __v <= *prev(__hint)
            return self.__find_equal_mut_2(__v);
        }
        if self.value_comp_mut().call(*__hint.deref(), *__v) {
            // check after
            // *__hint < __v
            let next = iterator::next(__hint, 1);
            if eq_tree_const_iterator(
                next,
                __tree_const_iterator::from___tree_iterator(
                    self.end_mut::<__tree_node<AddressRegion, AddressRegion>>(),
                ),
            ) || self.value_comp_mut().call(*__v, *next.deref())
            {
                // *__hint < __v < *std::next(__hint)
                if __hint.__get_np().__right.is_null() {
                    return pair::with_u1(
                        __hint.__ptr,
                        __static_fancy_pointer_cast::<_, __tree_node<AddressRegion, AddressRegion>>(__hint.__ptr)
                            .__right
                            .p(),
                    );
                }
                return pair::with_u1(next.__ptr, next.__ptr.__left.p());
            }
            // *next(__hint) <= __v
            return self.__find_equal_mut_2(__v);
        }
        // else __v == *__hint
        *__dummy.m() = __static_fancy_pointer_cast::<_, __tree_node_base>(__hint.__ptr);
        pair::with_u1(__hint.__ptr, __dummy)
    }
}

impl TreeString16 {
    pub unsafe fn __find_equal_tree_const_iterator(
        &self,
        __hint: __tree_const_iterator<String16, Ptr<__tree_node<String16, String16>>>,
        __dummy: Ptr<Ptr<__tree_node_base>>,
        __v: Ptr<String16>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        if eq_tree_const_iterator(
            __hint,
            __tree_const_iterator::from___tree_iterator(self.end_mut::<__tree_node<String16, String16>>()),
        ) || self.value_comp_mut().call(__v, __hint.deref())
        {
            // check before
            // __v < *__hint
            let prior = __hint;
            if eq_tree_const_iterator(
                prior,
                __tree_const_iterator::from___tree_iterator(self.begin_mut::<__tree_node<String16, String16>>()),
            ) || {
                let object = self.value_comp_mut();
                let a = (*prior.dec()).deref();
                object.call(a, __v)
            } {
                // *prev(__hint) < __v < *__hint
                if __hint.__ptr.__left.is_null() {
                    return pair::with_u1(__hint.__ptr, __hint.__ptr.__left.p());
                }
                return pair::with_u1(
                    prior.__ptr,
                    __static_fancy_pointer_cast::<_, __tree_node<String16, String16>>(prior.__ptr).__right.p(),
                );
            }
            // __v <= *prev(__hint)
            return self.__find_equal_mut(__v);
        }
        if self.value_comp_mut().call(__hint.deref(), __v) {
            // check after
            // *__hint < __v
            let next = iterator::next(__hint, 1);
            if eq_tree_const_iterator(
                next,
                __tree_const_iterator::from___tree_iterator(self.end_mut::<__tree_node<String16, String16>>()),
            ) || self.value_comp_mut().call(__v, next.deref())
            {
                // *__hint < __v < *std::next(__hint)
                if __hint.__get_np().__right.is_null() {
                    return pair::with_u1(
                        __hint.__ptr,
                        __static_fancy_pointer_cast::<_, __tree_node<String16, String16>>(__hint.__ptr).__right.p(),
                    );
                }
                return pair::with_u1(next.__ptr, next.__ptr.__left.p());
            }
            // *next(__hint) <= __v
            return self.__find_equal_mut(__v);
        }
        // else __v == *__hint
        *__dummy.m() = __static_fancy_pointer_cast::<_, __tree_node_base>(__hint.__ptr);
        pair::with_u1(__hint.__ptr, __dummy)
    }
}

impl TreeStringConst {
    pub unsafe fn __construct_node_string_value_type_string_const(
        &self,
        __args: Ptr<pair<Ptr<i8>, Ptr<i8>>>,
    ) -> unique_ptr_2<TreeNodeStringConst, __tree_node_destructor<allocator<TreeNodeStringConst>>> {
        let na = self.__node_alloc_mut::<allocator<TreeNodeStringConst>>();
        let mut h =
            <unique_ptr_2<TreeNodeStringConst, __tree_node_destructor<allocator<TreeNodeStringConst>>>>::with_ptr_move(
                allocator_traits::<allocator<TreeNodeStringConst>>::allocate(na, 1),
                __tree_node_destructor::new(na, false),
            );
        let _h = rt::guard(h.p());
        __construct_at_str_pair(h.deref(), *na, __args);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl TreeOrderedStats {
    pub unsafe fn __construct_node_string_value_type_ordered_stats(
        &self,
        __args: Ptr<pair<string, OrderedStats>>,
    ) -> unique_ptr_2<TreeNodeOrderedStats, __tree_node_destructor<allocator<TreeNodeOrderedStats>>> {
        let na = self.__node_alloc_mut::<allocator<TreeNodeOrderedStats>>();
        let mut h = <unique_ptr_2<TreeNodeOrderedStats, __tree_node_destructor<allocator<TreeNodeOrderedStats>>>>::with_ptr_move(allocator_traits::<allocator<TreeNodeOrderedStats>>::allocate(na, 1), __tree_node_destructor::new(na, false));
        let _h = rt::guard(h.p());
        __construct_at_string_value_type(h.deref(), *na, __args);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl TreePhaseStats {
    pub unsafe fn __construct_node_string_value_type_phase_stats(
        &self,
        __args: Ptr<pair<string, PhaseStats>>,
    ) -> unique_ptr_2<TreeNodePhaseStats, __tree_node_destructor<allocator<TreeNodePhaseStats>>> {
        let na = self.__node_alloc_mut::<allocator<TreeNodePhaseStats>>();
        let mut h =
            <unique_ptr_2<TreeNodePhaseStats, __tree_node_destructor<allocator<TreeNodePhaseStats>>>>::with_ptr_move(
                allocator_traits::<allocator<TreeNodePhaseStats>>::allocate(na, 1),
                __tree_node_destructor::new(na, false),
            );
        let _h = rt::guard(h.p());
        __construct_at_string_pair_2(h.deref(), *na, __args);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl TreeDefaultForegroundTaskRunner {
    pub unsafe fn __construct_node_isolate(
        &self,
        __args: Ptr<pair<Ptr<Isolate>, shared_ptr<DefaultForegroundTaskRunner>>>,
    ) -> unique_ptr_2<
        TreeNodeDefaultForegroundTaskRunner,
        __tree_node_destructor<allocator<TreeNodeDefaultForegroundTaskRunner>>,
    > {
        let na = self.__node_alloc_mut::<allocator<TreeNodeDefaultForegroundTaskRunner>>();
        let mut h = <unique_ptr_2<
            TreeNodeDefaultForegroundTaskRunner,
            __tree_node_destructor<allocator<TreeNodeDefaultForegroundTaskRunner>>,
        >>::with_ptr_move(
            allocator_traits::<allocator<TreeNodeDefaultForegroundTaskRunner>>::allocate(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        __construct_at_isolate_pair(h.deref(), *na, __args);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl TreeI32ZoneIntAllocator {
    pub unsafe fn __count_unique(&self, __k: Ptr<i32>) -> usize {
        let mut rt_ = self.__root::<__tree_node_2<i32>>();
        while !rt_.is_null() {
            let comp_res = __lazy_synth_three_way_comparator::<less<i32>, i32, i32>::call::<
                _,
                _,
                __default_three_way_comparator<i32>,
                _,
            >(*__k, *rt_.__get_value());
            if comp_res.__less_2() {
                rt_ = __static_fancy_pointer_cast::<_, __tree_node_2<i32>>(rt_.__left);
            } else if comp_res.__greater_2() {
                rt_ = __static_fancy_pointer_cast::<_, __tree_node_2<i32>>(rt_.__right);
            } else {
                return 1;
            }
        }
        0
    }
}

impl TreeUsizeOpIndex {
    pub unsafe fn __count_unique(&self, __k: Ptr<OpIndex>) -> usize {
        let mut rt_ = self.__root::<TreeNodeUsizeOpIndex>();
        let comp = LazySynthThreeWayComparatorUsizeOpIndexOpIndex::new(self.value_comp());
        while !rt_.is_null() {
            let comp_res = comp.call(__k, rt_.__get_value());
            if comp_res.__less() {
                rt_ = __static_fancy_pointer_cast::<_, TreeNodeUsizeOpIndex>(rt_.__left);
            } else if comp_res.__greater() {
                rt_ = __static_fancy_pointer_cast::<_, TreeNodeUsizeOpIndex>(rt_.__right);
            } else {
                return 1;
            }
        }
        0
    }
}

impl TreeI8CharTraitsStringView {
    pub unsafe fn __count_unique_string_view(&self, __k: Ptr<string_view>) -> usize {
        let mut rt_ = self.__root::<__tree_node<string_view, string_view>>();
        while !rt_.is_null() {
            let comp_res = __lazy_synth_three_way_comparator::<less<string_view>, string_view, string_view>::call::<
                _,
                _,
                __default_three_way_comparator_2<string_view, string_view>,
                _,
            >(*__k, *rt_.__get_value());
            if comp_res.__less_2() {
                rt_ = __static_fancy_pointer_cast::<_, __tree_node<string_view, string_view>>(rt_.__left);
            } else if comp_res.__greater_2() {
                rt_ = __static_fancy_pointer_cast::<_, __tree_node<string_view, string_view>>(rt_.__right);
            } else {
                return 1;
            }
        }
        0
    }
}

impl TreeI32I32Allocator {
    pub unsafe fn __count_unique_builtin(&self, __k: Ptr<Builtin>) -> usize {
        let mut rt_ = self.__root::<__tree_node_2<i32>>();
        let comp = __lazy_synth_three_way_comparator_2::<less<i32>, Builtin>::new(self.value_comp());
        while !rt_.is_null() {
            let comp_res = comp.call(__k, rt_.__get_value());
            if comp_res.__less_builtin() {
                rt_ = __static_fancy_pointer_cast::<_, __tree_node_2<i32>>(rt_.__left);
            } else if comp_res.__greater_builtin() {
                rt_ = __static_fancy_pointer_cast::<_, __tree_node_2<i32>>(rt_.__right);
            } else {
                return 1;
            }
        }
        0
    }
}

impl TreeOpIndexZoneAllocator {
    pub unsafe fn __count_unique(&self, __k: Ptr<OpIndex>) -> usize {
        let mut rt_ = self.__root::<__tree_node_2<OpIndex>>();
        let comp = __lazy_synth_three_way_comparator_2::<less<OpIndex>, OpIndex>::new(self.value_comp());
        while !rt_.is_null() {
            let comp_res = comp.call(__k, rt_.__get_value());
            if comp_res.__less() {
                rt_ = __static_fancy_pointer_cast::<_, __tree_node_2<OpIndex>>(rt_.__left);
            } else if comp_res.__greater() {
                rt_ = __static_fancy_pointer_cast::<_, __tree_node_2<OpIndex>>(rt_.__right);
            } else {
                return 1;
            }
        }
        0
    }
}
