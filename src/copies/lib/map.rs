// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/map

use crate::imports::__libcpp_verbose_abort;
use crate::include::v8_isolate::Isolate;
use crate::lib::algorithm::{UnwrapIterImplFalse, equal_3};
use crate::lib::functional::less;
use crate::lib::iterator::reverse_iterator;
use crate::lib::map::{
    CompilationPriorities, LazySynthThreeWayComparatorAssessment, LazySynthThreeWayComparatorI32I32Void,
    LazySynthThreeWayComparatorPageMemoryRegionVoid, LazySynthThreeWayComparatorWasmCompileControls, MapAstRawString,
    MapBreakpointInfo, MapCalendar, MapCaseClause, MapConstIteratorCaseClause, MapConstIteratorCodeEntryMapInfo,
    MapConstIteratorFieldInfo_2, MapConstIteratorI32I32, MapConstIteratorUsizeUsize, MapDateTimePatternGenerator,
    MapDefaultForegroundTaskRunner, MapDelayedAssessments, MapDisassemblyCollectorImpl, MapF64, MapFieldInfo_2,
    MapHeadAndTailIsolate, MapHeadAndTailVoid, MapI32I32Pair, MapI32I32ZoneAllocator, MapI32Isize, MapI32U32,
    MapI32UnorderedSet, MapI32Vector, MapIteratorAssessment, MapIteratorCalendar, MapIteratorCaseClause,
    MapIteratorCodeEntryMapInfo, MapIteratorDateTimePatternGenerator, MapIteratorDelayedAssessments,
    MapIteratorDisassemblyCollectorImpl, MapIteratorHeadAndTailIsolate, MapIteratorHeadAndTailVoid, MapIteratorI32I32,
    MapIteratorI32U32, MapIteratorI32Usize, MapIteratorNameMap, MapIteratorOpIndex, MapIteratorOrderedStats,
    MapIteratorPhaseStats, MapIteratorRange, MapIteratorRangeStack, MapIteratorSimpleDateFormat,
    MapIteratorStringConst, MapIteratorTask, MapIteratorU32U32, MapIteratorUsizeUsize, MapIteratorUsizeZone,
    MapIteratorWasmCodePointer, MapIteratorWireBytesRef, MapJitAllocation, MapLocation, MapMeasureUnit, MapNameMap,
    MapNativeModule, MapNodeObservation, MapOpIndex, MapOpIndexMap, MapOrderedStats, MapPageMemoryRegion,
    MapPairZoneAllocator, MapPerContextData, MapPhaseStats, MapRange, MapRangeStack, MapScript, MapSimpleDateFormat,
    MapStringBasicStringString, MapStringBasicStringU32, MapStringConst, MapU32PairCallTargetVector, MapU32PairU8,
    MapU32U32, MapU32UsizeAllocator, MapU8, MapUsizeOpIndex, MapUsizePairString, MapUsizePairUsize, MapUsizeString,
    MapUsizeUsize, MapUsizeZone, MapValueCompareAssessment, MapValueComparePageMemoryRegionVoid,
    MapValueCompareSourceTextModuleDescriptorEntryAstRawStringComparer_2, MapValueCompareU32Vector,
    MapValueCompareWasmCompileControlsVoid, MapWasmCodePointer, MapWireBytesRef, MultimapCodeEntryMapInfo, MultimapI32,
    MultimapSourceTextModuleDescriptorEntry, MultimapTask, WasmCompileControlsMap, __map_const_iterator,
    __map_iterator, __map_value_compare, ne_tree_const_iterator,
};
use crate::lib::memory::{__static_fancy_pointer_cast, allocator, default_delete, shared_ptr, unique_ptr};
use crate::lib::stdexcept::__throw_out_of_range_2;
use crate::lib::string::string;
use crate::lib::third_party::icu::source::i18n::unicode::calendar::Calendar;
use crate::lib::third_party::icu::source::i18n::unicode::dtptngen::DateTimePatternGenerator;
use crate::lib::third_party::icu::source::i18n::unicode::measunit::MeasureUnit;
use crate::lib::third_party::icu::source::i18n::unicode::smpdtfmt::SimpleDateFormat;
use crate::lib::tree::{
    TreeAssessment, TreeBreakpointInfo, TreeCalendar, TreeCaseClause, TreeCodeEntryMapInfo,
    TreeConstIteratorAstRawString, TreeDateTimePatternGenerator, TreeDefaultForegroundTaskRunner,
    TreeDelayedAssessments, TreeDisassemblyCollectorImpl, TreeF64I32, TreeHeadAndTailIsolate, TreeHeadAndTailVoid,
    TreeI32I32Pair, TreeI32I32ZoneAllocator, TreeI32Isize, TreeI32U32, TreeI32UnorderedSet, TreeI32Usize,
    TreeI32Vector, TreeIteratorDefaultForegroundTaskRunner, TreeIteratorF64, TreeIteratorI32I32, TreeIteratorI32Isize,
    TreeIteratorUsizePairString, TreeIteratorUsizePairUsize, TreeJitAllocation, TreeMeasureUnit, TreeNameMap,
    TreeNativeModuleWeakPtr, TreeNodeAssessment, TreeNodeBreakpointInfo, TreeNodeCaseClause, TreeNodeCodeEntryMapInfo,
    TreeNodeCompilationPriority, TreeNodeDelayedAssessments, TreeNodeHeadAndTailIsolate, TreeNodeHeadAndTailVoid,
    TreeNodeI32U32, TreeNodeI32UnorderedSet, TreeNodeJitAllocation, TreeNodeMeasureUnit, TreeNodeNameMap,
    TreeNodeObservation, TreeNodeOpIndex, TreeNodeOrderedStats, TreeNodePerContextData, TreeNodePhaseStats,
    TreeNodeRange, TreeNodeRangeStack, TreeNodeScript, TreeNodeStringBasicStringU32, TreeNodeStringConst,
    TreeNodeU32PairCallTargetVector, TreeNodeU32PairU8, TreeNodeU32U32, TreeNodeU32UsizeValueType, TreeNodeU8,
    TreeNodeUsizeString, TreeNodeUsizeUsize, TreeNodeUsizeZone, TreeNodeWasmCodePointer, TreeNodeWasmCompileControls,
    TreeNodeWireBytesRef, TreeOpIndexMap, TreeOpIndexPair, TreeOrderedStats, TreePageMemoryRegion, TreePerContextData,
    TreePhaseStats, TreeRange, TreeRangeStack, TreeSimpleDateFormat,
    TreeSourceTextModuleDescriptorEntryAstRawStringComparer_2, TreeStringBasicStringString, TreeStringBasicStringU32,
    TreeStringConst, TreeTask, TreeU32PairCallTargetVector, TreeU32PairU8, TreeU32U32Pair, TreeUsizeOpIndex,
    TreeUsizePairString, TreeUsizePairUsize, TreeUsizeString, TreeUsizeUsizeValueType, TreeUsizeZone,
    TreeWasmCodePointer, TreeWasmCompileControls, TreeWireBytesRef, __tree_const_iterator, __tree_iterator,
    __tree_node, __tree_node_base,
};
use crate::lib::tuple::{forward_as_tuple, forward_as_tuple_9, forward_as_tuple_move, tuple_1, tuple_1_2};
use crate::lib::unordered_set::UnorderedSetI32EqualTo;
use crate::lib::utility::{
    PIECEWISE_CONSTRUCT_STATIC, PairF64Const, PairLabelConst, PairOpIndexConst,
    PairString16ConstDisassemblyCollectorImpl, PairStringBasicStringCalendar,
    PairStringBasicStringDateTimePatternGenerator, PairStringBasicStringSimpleDateFormat, pair,
};
use crate::lib::vector::{VectorU32PairCallTargetVector, VectorU32PairU8, vector};
use crate::opaque::{
    ValueTypeCalendar, ValueTypeDateTimePatternGenerator, ValueTypeDisassemblyCollectorImpl, ValueTypeI32Vector,
    ValueTypeOpIndex, ValueTypeSimpleDateFormat, ValueTypeTask, __value_type,
};
use crate::src::ast::ast::CaseClause;
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::modules::{AstRawStringComparer, SourceTextModuleDescriptorEntry};
use crate::src::base::small_map::{SmallMapMap, select_equal_key_equal_key};
use crate::src::base::vector::ConstVector;
use crate::src::codegen::label::Label;
use crate::src::common::code_memory_access;
use crate::src::common::code_memory_access::{JitAllocation, StlAllocator};
use crate::src::common::globals::WasmCodePointer;
use crate::src::compiler::backend::instruction::{InstructionOperand, RpoNumber};
use crate::src::compiler::backend::register_allocator_verifier::{Assessment, DelayedAssessments, OperandAsKeyLess};
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::diagnostics::compilation_statistics::{OrderedStats, PhaseStats};
use crate::src::execution::isolate;
use crate::src::execution::futex_emulation::HeadAndTail;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::v8_console_message::V8ConsoleMessageStoragePerContextData;
use crate::src::inspector::v8_debugger_agent_impl::{BreakpointInfo, DisassemblyCollectorImpl};
use crate::src::libplatform::default_foreground_task_runner::DefaultForegroundTaskRunner;
use crate::src::maglev::maglev_ir::ValueNode;
use crate::src::maglev::maglev_range::Range;
use crate::src::profiler::allocation_tracker::RangeStack;
use crate::src::profiler::profile_generator::CodeEntryMapInfo;
use crate::src::regexp::regexp_ast::{CharacterClassStringLess, Tree};
use crate::src::runtime::runtime_test_wasm::WasmCompileControls;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_engine::NativeModuleCacheKey;
use crate::src::wasm::wasm_module::{NameMap, WireBytesRef};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_allocator::ZoneAllocator;

impl MapValueCompareSourceTextModuleDescriptorEntryAstRawStringComparer_2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __x: pair<*const AstRawString, *mut SourceTextModuleDescriptorEntry>,
        __y: pair<*const AstRawString, *mut SourceTextModuleDescriptorEntry>,
    ) -> bool {
        AstRawStringComparer::call(this as *const AstRawStringComparer, __x.first, __y.first)
    }
}

impl __map_value_compare<f64, PairF64Const, less<f64>> {
    #[inline]
    pub unsafe fn call(self, __x: PairF64Const, __y: PairF64Const) -> bool {
        less::<f64> { _empty: 0, _of: std::marker::PhantomData }.call(__x.first, __y.first)
    }
}

impl MapValueCompareU32Vector {
    #[inline]
    pub unsafe fn call(
        self,
        __x: *const pair<ConstVector<u32>, *mut Tree>,
        __y: *const pair<ConstVector<u32>, *mut Tree>,
    ) -> bool {
        CharacterClassStringLess { _empty: 0 }.call((*__x).first, (*__y).first)
    }

    #[inline]
    pub unsafe fn call_y(self, __x: *const pair<ConstVector<u32>, *mut Tree>, __y: ConstVector<u32>) -> bool {
        CharacterClassStringLess { _empty: 0 }.call((*__x).first, __y)
    }
}

impl MapValueCompareAssessment {
    #[inline]
    pub unsafe fn call(
        self,
        __x: *const pair<InstructionOperand, *mut Assessment>,
        __y: *const pair<InstructionOperand, *mut Assessment>,
    ) -> bool {
        OperandAsKeyLess { _empty: 0 }.call(&raw const (*__x).first, &raw const (*__y).first)
    }

    #[inline]
    pub unsafe fn call_y(
        self,
        __x: *const pair<InstructionOperand, *mut Assessment>,
        __y: *const InstructionOperand,
    ) -> bool {
        OperandAsKeyLess { _empty: 0 }.call(&raw const (*__x).first, __y)
    }
}

impl MapStringBasicStringString {
    #[inline]
    pub unsafe fn construct_copy_string(this: *mut Self, __m: *const Self) {
        TreeStringBasicStringString::construct_copy_string(&raw mut (*this).__tree, &raw const (*__m).__tree);
    }

    #[inline]
    pub unsafe fn insert_pair(this: *mut Self, __p: *mut pair<string, string>) -> pair<MapIteratorStringConst, bool> {
        pair::<MapIteratorStringConst, bool>::from_pair::<
            __tree_iterator<__value_type<string, string>, *mut TreeNodeStringConst>,
        >(TreeStringBasicStringString::__emplace_unique_string_value_type_string_2(
            &raw mut (*this).__tree,
            __p,
        ))
    }

    #[inline]
    pub unsafe fn insert_string(this: *mut Self, __v: *mut pair<string, string>) -> pair<MapIteratorStringConst, bool> {
        pair::<MapIteratorStringConst, bool>::from_pair::<
            __tree_iterator<__value_type<string, string>, *mut TreeNodeStringConst>,
        >(TreeStringBasicStringString::__emplace_unique_string_value_type_string(&raw mut (*this).__tree, __v))
    }
}

impl MapMeasureUnit {
    #[inline]
    pub unsafe fn destroy_measure_unit(this: *mut Self) {
        TreeMeasureUnit::destroy_measure_unit(&raw mut (*this).__tree);
    }

    pub unsafe fn index(this: *mut Self, __k: *const string) -> *mut MeasureUnit {
        &raw mut (*__tree_iterator::<__value_type<string, MeasureUnit>, *mut TreeNodeMeasureUnit>::arrow(
            &TreeMeasureUnit::__emplace_unique_string_move(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_move::<*const string, tuple_1<*const string>, string>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl MapCalendar {
    #[inline]
    pub unsafe fn destroy_calendar(this: *mut Self) { TreeCalendar::destroy_calendar(&raw mut (*this).__tree); }

    #[inline]
    pub unsafe fn insert_calendar(
        this: *mut Self,
        __v: *mut PairStringBasicStringCalendar,
    ) -> pair<MapIteratorCalendar, bool> {
        pair::<MapIteratorCalendar, bool>::from_pair::<
            __tree_iterator<ValueTypeCalendar, *mut __tree_node<ValueTypeCalendar, PairStringBasicStringCalendar>>,
        >(TreeCalendar::__emplace_unique_string_value_type_calendar(&raw mut (*this).__tree, __v))
    }

    pub unsafe fn index_copy_calendar(
        this: *mut Self,
        __k: *const string,
    ) -> *mut unique_ptr<Calendar, default_delete<Calendar>> {
        &raw mut (*__tree_iterator::<
            ValueTypeCalendar,
            *mut __tree_node<ValueTypeCalendar, PairStringBasicStringCalendar>,
        >::arrow(
            &TreeCalendar::__emplace_unique_string_tuple_calendar(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_9::<*const string, tuple_1<*const string>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl MapDateTimePatternGenerator {
    #[inline]
    pub unsafe fn destroy_date_time_pattern_generator(this: *mut Self) {
        TreeDateTimePatternGenerator::destroy_date_time_pattern_generator(&raw mut (*this).__tree);
    }

    #[inline]
    pub unsafe fn insert_date_time_pattern_generator(
        this: *mut Self,
        __v: *mut PairStringBasicStringDateTimePatternGenerator,
    ) -> pair<MapIteratorDateTimePatternGenerator, bool> {
        pair::<MapIteratorDateTimePatternGenerator, bool>::from_pair::<
            __tree_iterator<
                ValueTypeDateTimePatternGenerator,
                *mut __tree_node<ValueTypeDateTimePatternGenerator, PairStringBasicStringDateTimePatternGenerator>,
            >,
        >(TreeDateTimePatternGenerator::__emplace_unique_string_value_type_date_time_pattern_generator(
            &raw mut (*this).__tree,
            __v,
        ))
    }

    pub unsafe fn index_copy_date_time_pattern_generator(
        this: *mut Self,
        __k: *const string,
    ) -> *mut unique_ptr<DateTimePatternGenerator, default_delete<DateTimePatternGenerator>> {
        &raw mut (*__tree_iterator::<
            ValueTypeDateTimePatternGenerator,
            *mut __tree_node<ValueTypeDateTimePatternGenerator, PairStringBasicStringDateTimePatternGenerator>,
        >::arrow(
            &TreeDateTimePatternGenerator::__emplace_unique_string_tuple_date_time_pattern_generator(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_9::<*const string, tuple_1<*const string>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl MapSimpleDateFormat {
    #[inline]
    pub unsafe fn destroy_simple_date_format(this: *mut Self) {
        TreeSimpleDateFormat::destroy_simple_date_format(&raw mut (*this).__tree);
    }

    #[inline]
    pub unsafe fn insert_simple_date_format(
        this: *mut Self,
        __v: *mut PairStringBasicStringSimpleDateFormat,
    ) -> pair<MapIteratorSimpleDateFormat, bool> {
        pair::<MapIteratorSimpleDateFormat, bool>::from_pair::<
            __tree_iterator<
                ValueTypeSimpleDateFormat,
                *mut __tree_node<ValueTypeSimpleDateFormat, PairStringBasicStringSimpleDateFormat>,
            >,
        >(TreeSimpleDateFormat::__emplace_unique_string_value_type_simple_date_format(
            &raw mut (*this).__tree,
            __v,
        ))
    }

    pub unsafe fn index_copy_simple_date_format(
        this: *mut Self,
        __k: *const string,
    ) -> *mut unique_ptr<SimpleDateFormat, default_delete<SimpleDateFormat>> {
        &raw mut (*__tree_iterator::<
            ValueTypeSimpleDateFormat,
            *mut __tree_node<ValueTypeSimpleDateFormat, PairStringBasicStringSimpleDateFormat>,
        >::arrow(
            &TreeSimpleDateFormat::__emplace_unique_string_tuple_simple_date_format(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_9::<*const string, tuple_1<*const string>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl MapCaseClause {
    #[inline]
    pub unsafe fn rbegin(this: *const Self) -> reverse_iterator<MapConstIteratorCaseClause> {
        reverse_iterator::<MapConstIteratorCaseClause>::new(Self::end(this))
    }

    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *mut pair<i32, *mut CaseClause>) -> pair<MapIteratorCaseClause, bool> {
        pair::<MapIteratorCaseClause, bool>::from_pair::<
            __tree_iterator<__value_type<i32, *mut CaseClause>, *mut TreeNodeCaseClause>,
        >(TreeCaseClause::__emplace_unique_i32_value_type(&raw mut (*this).__tree, __v))
    }

    #[inline]
    pub unsafe fn contains(this: *const Self, __k: *const i32) -> bool {
        ne_tree_const_iterator::<i32, *mut CaseClause, TreeNodeCaseClause>(Self::find(this, __k), Self::end(this))
    }
}

impl MapAstRawString {
    #[inline]
    pub unsafe fn cbegin(this: *const Self) -> __map_const_iterator<TreeConstIteratorAstRawString> { Self::begin(this) }

    #[inline]
    pub unsafe fn cend(this: *const Self) -> __map_const_iterator<TreeConstIteratorAstRawString> { Self::end(this) }
}

impl MapJitAllocation {
    #[inline]
    pub unsafe fn get_allocator(this: *const Self) -> StlAllocator<pair<usize, JitAllocation>> {
        TreeJitAllocation::__alloc::<StlAllocator<TreeNodeJitAllocation>, TreeNodeJitAllocation>(
            &raw const (*this).__tree,
        )
    }

    #[inline]
    pub unsafe fn merge(this: *mut Self, __source: *mut Self) {
        rt::check!(code_memory_access::eq(Self::get_allocator(__source), Self::get_allocator(this)), __libcpp_verbose_abort(c"%s".as_ptr(), c"map:1358: libc++ Hardening assertion __source.get_allocator() == get_allocator() failed: merging container with incompatible allocator\n".as_ptr()));
        TreeJitAllocation::__node_handle_merge_unique(&raw mut (*this).__tree, &raw mut (*__source).__tree);
    }
}

impl MapStringConst {
    #[inline]
    pub unsafe fn insert_pair(
        this: *mut Self,
        __p: *mut pair<*const i8, *const i8>,
    ) -> pair<MapIteratorStringConst, bool> {
        pair::<MapIteratorStringConst, bool>::from_pair::<
            __tree_iterator<__value_type<string, string>, *mut TreeNodeStringConst>,
        >(TreeStringConst::__emplace_unique_string_value_type_string_const(&raw mut (*this).__tree, __p))
    }
}

impl MapI32Isize {
    #[inline]
    pub unsafe fn insert_pair(
        this: *mut Self,
        __p: *mut pair<pair<isize, isize>, i32>,
    ) -> pair<__map_iterator<TreeIteratorI32Isize>, bool> {
        pair::<__map_iterator<TreeIteratorI32Isize>, bool>::from_pair::<TreeIteratorI32Isize>(
            TreeI32Isize::__emplace_unique_isize_pair(&raw mut (*this).__tree, __p),
        )
    }
}

impl MapOrderedStats {
    #[inline]
    pub unsafe fn insert_pair(
        this: *mut Self,
        __p: *mut pair<string, OrderedStats>,
    ) -> pair<MapIteratorOrderedStats, bool> {
        pair::<MapIteratorOrderedStats, bool>::from_pair::<
            __tree_iterator<__value_type<string, OrderedStats>, *mut TreeNodeOrderedStats>,
        >(TreeOrderedStats::__emplace_unique_string_value_type_ordered_stats(&raw mut (*this).__tree, __p))
    }
}

impl MapPhaseStats {
    #[inline]
    pub unsafe fn insert_pair(
        this: *mut Self,
        __p: *mut pair<string, PhaseStats>,
    ) -> pair<MapIteratorPhaseStats, bool> {
        pair::<MapIteratorPhaseStats, bool>::from_pair::<
            __tree_iterator<__value_type<string, PhaseStats>, *mut TreeNodePhaseStats>,
        >(TreePhaseStats::__emplace_unique_string_value_type_phase_stats(&raw mut (*this).__tree, __p))
    }
}

impl MapI32U32 {
    #[inline]
    pub unsafe fn insert_pair(this: *mut Self, __p: *mut pair<u32, i32>) -> pair<MapIteratorI32U32, bool> {
        pair::<MapIteratorI32U32, bool>::from_pair::<__tree_iterator<__value_type<u32, i32>, *mut TreeNodeI32U32>>(
            TreeI32U32::__emplace_unique_u32_value_type(&raw mut (*this).__tree, __p),
        )
    }
}

impl MapU32U32 {
    #[inline]
    pub unsafe fn insert_pair(this: *mut Self, __p: *mut pair<u32, u32>) -> pair<MapIteratorU32U32, bool> {
        pair::<MapIteratorU32U32, bool>::from_pair::<__tree_iterator<__value_type<u32, u32>, *mut TreeNodeU32U32>>(
            TreeU32U32Pair::__emplace_unique_u32_value_type(&raw mut (*this).__tree, __p),
        )
    }
}

impl MapNameMap {
    #[inline]
    pub unsafe fn insert_pair(this: *mut Self, __p: *mut pair<u32, NameMap>) -> pair<MapIteratorNameMap, bool> {
        pair::<MapIteratorNameMap, bool>::from_pair::<__tree_iterator<__value_type<u32, NameMap>, *mut TreeNodeNameMap>>(
            TreeNameMap::__emplace_unique_u32_value_type(&raw mut (*this).__tree, __p),
        )
    }
}

impl MapWireBytesRef {
    #[inline]
    pub unsafe fn insert_pair(
        this: *mut Self,
        __p: *mut pair<u32, WireBytesRef>,
    ) -> pair<MapIteratorWireBytesRef, bool> {
        pair::<MapIteratorWireBytesRef, bool>::from_pair::<
            __tree_iterator<__value_type<u32, WireBytesRef>, *mut TreeNodeWireBytesRef>,
        >(TreeWireBytesRef::__emplace_unique_u32_value_type(&raw mut (*this).__tree, __p))
    }
}

impl MapUsizePairUsize {
    #[inline]
    pub unsafe fn insert_pair(
        this: *mut Self,
        __p: *mut pair<usize, pair<usize, *mut NativeModule>>,
    ) -> pair<__map_iterator<TreeIteratorUsizePairUsize>, bool> {
        pair::<__map_iterator<TreeIteratorUsizePairUsize>, bool>::from_pair::<TreeIteratorUsizePairUsize>(
            TreeUsizePairUsize::__emplace_unique_usize_value_type(&raw mut (*this).__tree, __p),
        )
    }
}

impl MapDefaultForegroundTaskRunner {
    #[inline]
    pub unsafe fn insert_pair(
        this: *mut Self,
        __p: *mut pair<*mut Isolate, shared_ptr<DefaultForegroundTaskRunner>>,
    ) -> pair<__map_iterator<TreeIteratorDefaultForegroundTaskRunner>, bool> {
        pair::<__map_iterator<TreeIteratorDefaultForegroundTaskRunner>, bool>::from_pair::<
            TreeIteratorDefaultForegroundTaskRunner,
        >(TreeDefaultForegroundTaskRunner::__emplace_unique_isolate_value_type_default_foreground_task_runner(
            &raw mut (*this).__tree,
            __p,
        ))
    }

    pub unsafe fn index_copy_default_foreground_task_runner(
        this: *mut Self,
        __k: *const *mut Isolate,
    ) -> *mut shared_ptr<DefaultForegroundTaskRunner> {
        &raw mut (*TreeIteratorDefaultForegroundTaskRunner::arrow(
            &TreeDefaultForegroundTaskRunner::__emplace_unique_isolate_tuple(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_9::<*const *mut Isolate, tuple_1<*const *mut Isolate>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl MapUsizeZone {
    #[inline]
    pub unsafe fn insert_pair(this: *mut Self, __p: *mut pair<*mut Zone, usize>) -> pair<MapIteratorUsizeZone, bool> {
        pair::<MapIteratorUsizeZone, bool>::from_pair::<
            __tree_iterator<__value_type<*mut Zone, usize>, *mut TreeNodeUsizeZone>,
        >(TreeUsizeZone::__emplace_unique_zone(&raw mut (*this).__tree, __p))
    }
}

impl MapPairZoneAllocator<InstructionOperand, *mut Assessment, OperandAsKeyLess, TreeNodeAssessment> {
    #[inline]
    pub unsafe fn insert_instruction_operand(
        this: *mut Self,
        __v: *const pair<InstructionOperand, *mut Assessment>,
    ) -> pair<MapIteratorAssessment, bool> {
        pair::<MapIteratorAssessment, bool>::from_pair::<
            __tree_iterator<__value_type<InstructionOperand, *mut Assessment>, *mut TreeNodeAssessment>,
        >(TreeAssessment::__emplace_unique(&raw mut (*this).__tree, __v))
    }

    #[inline]
    pub unsafe fn erase_k(this: *mut Self, __k: *const InstructionOperand) -> usize {
        TreeAssessment::__erase_unique_2::<InstructionOperand, LazySynthThreeWayComparatorAssessment, OperandAsKeyLess>(
            &raw mut (*this).__tree,
            __k,
        )
    }
}

impl MapRangeStack {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *mut pair<usize, RangeStack>) -> pair<MapIteratorRangeStack, bool> {
        pair::<MapIteratorRangeStack, bool>::from_pair::<
            __tree_iterator<__value_type<usize, RangeStack>, *mut TreeNodeRangeStack>,
        >(TreeRangeStack::__emplace_unique_usize_value_type(&raw mut (*this).__tree, __v))
    }
}

impl MapWasmCodePointer {
    #[inline]
    pub unsafe fn insert(
        this: *mut Self,
        __v: *mut pair<usize, WasmCodePointer>,
    ) -> pair<MapIteratorWasmCodePointer, bool> {
        pair::<MapIteratorWasmCodePointer, bool>::from_pair::<
            __tree_iterator<__value_type<usize, WasmCodePointer>, *mut TreeNodeWasmCodePointer>,
        >(TreeWasmCodePointer::__emplace_unique_usize_value_type(&raw mut (*this).__tree, __v))
    }
}

impl MapHeadAndTailIsolate {
    #[inline]
    pub unsafe fn insert(
        this: *mut Self,
        __v: *mut pair<*mut isolate::Isolate, HeadAndTail>,
    ) -> pair<MapIteratorHeadAndTailIsolate, bool> {
        pair::<MapIteratorHeadAndTailIsolate, bool>::from_pair::<
            __tree_iterator<__value_type<*mut isolate::Isolate, HeadAndTail>, *mut TreeNodeHeadAndTailIsolate>,
        >(TreeHeadAndTailIsolate::__emplace_unique_isolate_value_type_isolate_move(
            &raw mut (*this).__tree,
            __v,
        ))
    }
}

impl MapOpIndex {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *mut pair<OpIndex, OpIndex>) -> pair<MapIteratorOpIndex, bool> {
        pair::<MapIteratorOpIndex, bool>::from_pair::<
            __tree_iterator<__value_type<OpIndex, OpIndex>, *mut TreeNodeOpIndex>,
        >(TreeOpIndexPair::__emplace_unique_op_index_value_type_move(&raw mut (*this).__tree, __v))
    }
}

impl MapHeadAndTailVoid {
    #[inline]
    pub unsafe fn insert(
        this: *mut Self,
        __v: *mut pair<*mut rt::c_void, HeadAndTail>,
    ) -> pair<MapIteratorHeadAndTailVoid, bool> {
        pair::<MapIteratorHeadAndTailVoid, bool>::from_pair::<
            __tree_iterator<__value_type<*mut rt::c_void, HeadAndTail>, *mut TreeNodeHeadAndTailVoid>,
        >(TreeHeadAndTailVoid::__emplace_unique_void_value_type_head_and_tail_move(
            &raw mut (*this).__tree,
            __v,
        ))
    }
}

impl MapDelayedAssessments {
    #[inline]
    pub unsafe fn try_emplace_rpo_number(
        this: *mut Self,
        __k: *const RpoNumber,
    ) -> pair<MapIteratorDelayedAssessments, bool> {
        pair::<MapIteratorDelayedAssessments, bool>::from_pair::<
            __tree_iterator<__value_type<RpoNumber, *mut DelayedAssessments>, *mut TreeNodeDelayedAssessments>,
        >(TreeDelayedAssessments::__emplace_unique(
            &raw mut (*this).__tree,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_9::<*const RpoNumber, tuple_1<*const RpoNumber>>(__k),
            &mut forward_as_tuple(),
        ))
    }
}

impl MapF64 {
    #[inline]
    pub unsafe fn try_emplace(
        this: *mut Self,
        __k: *mut pair<i32, String16>,
        __args: *mut f64,
    ) -> pair<__map_iterator<TreeIteratorF64>, bool> {
        pair::<__map_iterator<TreeIteratorF64>, bool>::from_pair::<TreeIteratorF64>(
            TreeF64I32::__emplace_unique_i32_pair(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_move::<
                    *mut pair<i32, String16>,
                    tuple_1_2<*mut pair<i32, String16>>,
                    pair<i32, String16>,
                >(__k),
                &mut forward_as_tuple_move::<*mut f64, tuple_1_2<*mut f64>, f64>(__args),
            ),
        )
    }
}

impl MapRange {
    #[inline]
    pub unsafe fn insert_or_assign(
        this: *mut Self,
        __k: *const *mut ValueNode,
        __v: *mut Range,
    ) -> pair<MapIteratorRange, bool> {
        let mut result = TreeRange::__emplace_unique(&raw mut (*this).__tree, __k, __v);
        let parts = &raw mut result;
        let __iter = &raw mut (*parts).first;
        let __inserted = &raw mut (*parts).second;
        if !*__inserted {
            (*__tree_iterator::<__value_type<*mut ValueNode, Range>, *mut TreeNodeRange>::arrow(__iter)).second = *__v;
        }
        pair::<MapIteratorRange, bool>::from_pair::<
            __tree_iterator<__value_type<*mut ValueNode, Range>, *mut TreeNodeRange>,
        >(result)
    }
}

impl MapUsizeUsize {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: MapConstIteratorUsizeUsize) -> MapIteratorUsizeUsize {
        MapIteratorUsizeUsize::from___value_type(TreeUsizeUsizeValueType::erase::<
            TreeNodeUsizeUsize,
            allocator<TreeNodeUsizeUsize>,
        >(&raw mut (*this).__tree, __p.__i))
    }

    #[inline]
    pub unsafe fn lower_bound_usize(this: *const Self, __k: *const usize) -> MapConstIteratorUsizeUsize {
        MapConstIteratorUsizeUsize::from___value_type(TreeUsizeUsizeValueType::__lower_bound_unique_usize(
            &raw const (*this).__tree,
            __k,
        ))
    }
}

impl MapDisassemblyCollectorImpl {
    #[inline]
    pub unsafe fn erase_tree_iterator_string16(
        this: *mut Self,
        __p: MapIteratorDisassemblyCollectorImpl,
    ) -> MapIteratorDisassemblyCollectorImpl {
        MapIteratorDisassemblyCollectorImpl::from___value_type(TreeDisassemblyCollectorImpl::erase_string16(
            &raw mut (*this).__tree,
            __tree_const_iterator::<
                ValueTypeDisassemblyCollectorImpl,
                *mut __tree_node<ValueTypeDisassemblyCollectorImpl, PairString16ConstDisassemblyCollectorImpl>,
            >::from___tree_iterator(__p.__i),
        ))
    }

    pub unsafe fn index_copy_disassembly_collector_impl(
        this: *mut Self,
        __k: *const String16,
    ) -> *mut unique_ptr<DisassemblyCollectorImpl, default_delete<DisassemblyCollectorImpl>> {
        &raw mut (*__tree_iterator::<
            ValueTypeDisassemblyCollectorImpl,
            *mut __tree_node<ValueTypeDisassemblyCollectorImpl, PairString16ConstDisassemblyCollectorImpl>,
        >::arrow(
            &TreeDisassemblyCollectorImpl::__emplace_unique_string16(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_9::<*const String16, tuple_1<*const String16>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl MapPageMemoryRegion {
    #[inline]
    pub unsafe fn erase_k_str(this: *mut Self, __k: *const *const u8) -> usize {
        TreePageMemoryRegion::__erase_unique::<
            *const u8,
            MapValueComparePageMemoryRegionVoid,
            LazySynthThreeWayComparatorPageMemoryRegionVoid,
        >(&raw mut (*this).__tree, __k)
    }
}

impl MapNodeObservation {
    #[inline]
    pub unsafe fn erase_k_u32(this: *mut Self, __k: *const u32) -> usize {
        TreeNodeObservation::__erase_unique_u32(&raw mut (*this).__tree, __k)
    }
}

impl MapNativeModule {
    #[inline]
    pub unsafe fn erase_k_native_module_cache_key(this: *mut Self, __k: *const NativeModuleCacheKey) -> usize {
        TreeNativeModuleWeakPtr::__erase_unique_native_module_cache_key(&raw mut (*this).__tree, __k)
    }
}

impl MapI32I32ZoneAllocator {
    #[inline]
    pub unsafe fn find_mut(this: *mut Self, __k: *const i32) -> MapIteratorI32I32 {
        MapIteratorI32I32::from___value_type(TreeI32I32ZoneAllocator::find_mut::<
            i32,
            LazySynthThreeWayComparatorI32I32Void,
            (),
            (),
        >(&raw mut (*this).__tree, __k))
    }

    #[inline]
    pub unsafe fn lower_bound_mut(this: *mut Self, __k: *const i32) -> MapIteratorI32I32 {
        MapIteratorI32I32::from___value_type(TreeI32I32ZoneAllocator::__lower_bound_unique_mut(
            &raw mut (*this).__tree,
            __k,
        ))
    }

    #[inline]
    pub unsafe fn lower_bound(this: *const Self, __k: *const i32) -> MapConstIteratorI32I32 {
        MapConstIteratorI32I32::from___value_type(TreeI32I32ZoneAllocator::__lower_bound_unique(
            &raw const (*this).__tree,
            __k,
        ))
    }

    #[inline]
    pub unsafe fn upper_bound_mut(this: *mut Self, __k: *const i32) -> MapIteratorI32I32 {
        MapIteratorI32I32::from___value_type(TreeI32I32ZoneAllocator::__upper_bound_unique_mut(
            &raw mut (*this).__tree,
            __k,
        ))
    }

    #[inline]
    pub unsafe fn upper_bound(this: *const Self, __k: *const i32) -> MapConstIteratorI32I32 {
        MapConstIteratorI32I32::from___value_type(TreeI32I32ZoneAllocator::__upper_bound_unique(
            &raw const (*this).__tree,
            __k,
        ))
    }
}

impl MapUsizeOpIndex {
    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const OpIndex) -> usize {
        TreeUsizeOpIndex::__count_unique(&raw const (*this).__tree, __k)
    }
}

impl rt::Destroy for MapMeasureUnit {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapMeasureUnit) { MapMeasureUnit::destroy_measure_unit(this) }
}

impl rt::Destroy for MapI32UnorderedSet {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapI32UnorderedSet) {
        MapI32UnorderedSet::destroy::<TreeNodeI32UnorderedSet, ()>(this)
    }
}

impl rt::Destroy for MapScript {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapScript) { MapScript::destroy_2::<allocator<TreeNodeScript>>(this) }
}

impl rt::Destroy for MapU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapU8) { MapU8::destroy::<TreeNodeU8, ()>(this) }
}

impl rt::Destroy for MapI32U32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapI32U32) { MapI32U32::destroy::<TreeNodeI32U32, ()>(this) }
}

impl rt::Destroy for MapU32PairU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapU32PairU8) { MapU32PairU8::destroy::<TreeNodeU32PairU8, ()>(this) }
}

impl rt::Destroy for MapU32PairCallTargetVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapU32PairCallTargetVector) { MapU32PairCallTargetVector::destroy_8(this) }
}

impl rt::Destroy for MapU32U32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapU32U32) { MapU32U32::destroy::<TreeNodeU32U32, ()>(this) }
}

impl rt::Destroy for CompilationPriorities {
    #[inline(always)]
    unsafe fn destroy(this: *mut CompilationPriorities) {
        CompilationPriorities::destroy::<TreeNodeCompilationPriority, ()>(this)
    }
}

impl rt::Destroy for MapU32UsizeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapU32UsizeAllocator) {
        MapU32UsizeAllocator::destroy_2::<allocator<TreeNodeU32UsizeValueType>>(this)
    }
}

impl rt::Destroy for MapJitAllocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapJitAllocation) {
        MapJitAllocation::destroy_2::<StlAllocator<TreeNodeJitAllocation>>(this)
    }
}

impl rt::Destroy for MapLocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapLocation) { MapLocation::destroy_5(this) }
}

impl MapI32UnorderedSet {
    pub unsafe fn index_copy_i32_unordered_set(this: *mut Self, __k: *const i32) -> *mut UnorderedSetI32EqualTo {
        &raw mut (*__tree_iterator::<__value_type<i32, UnorderedSetI32EqualTo>, *mut TreeNodeI32UnorderedSet>::arrow(
            &TreeI32UnorderedSet::__emplace_unique_i32_tuple_i32_unordered_set(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_9::<*const i32, tuple_1<*const i32>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl MapPerContextData {
    pub unsafe fn index_copy_per_context_data(
        this: *mut Self,
        __k: *const i32,
    ) -> *mut V8ConsoleMessageStoragePerContextData {
        &raw mut (*__tree_iterator::<
            __value_type<i32, V8ConsoleMessageStoragePerContextData>,
            *mut TreeNodePerContextData,
        >::arrow(
            &TreePerContextData::__emplace_unique_i32_tuple_per_context_data(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_9::<*const i32, tuple_1<*const i32>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl MapUsizePairString {
    pub unsafe fn index_copy_usize_pair(this: *mut Self, __k: *const string) -> *mut pair<usize, usize> {
        &raw mut (*TreeIteratorUsizePairString::arrow(
            &TreeUsizePairString::__emplace_unique_string_tuple_usize_pair(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_9::<*const string, tuple_1<*const string>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl MapUsizeString {
    pub unsafe fn index_copy_usize(this: *mut Self, __k: *const string) -> *mut usize {
        &raw mut (*__tree_iterator::<__value_type<string, usize>, *mut TreeNodeUsizeString>::arrow(
            &TreeUsizeString::__emplace_unique_string_tuple_usize(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_9::<*const string, tuple_1<*const string>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl MapStringBasicStringU32 {
    pub unsafe fn index_copy_string_basic_string_u32(this: *mut Self, __k: *const u32) -> *mut string {
        &raw mut (*__tree_iterator::<__value_type<u32, string>, *mut TreeNodeStringBasicStringU32>::arrow(
            &TreeStringBasicStringU32::__emplace_unique_u32_tuple(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_9::<*const u32, tuple_1<*const u32>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl MapU32PairU8 {
    pub unsafe fn index_copy_u32(this: *mut Self, __k: *const u32) -> *mut VectorU32PairU8 {
        &raw mut (*__tree_iterator::<__value_type<u32, VectorU32PairU8>, *mut TreeNodeU32PairU8>::arrow(
            &TreeU32PairU8::__emplace_unique_u32_tuple(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_9::<*const u32, tuple_1<*const u32>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl MapU32PairCallTargetVector {
    pub unsafe fn index_copy_u32(this: *mut Self, __k: *const u32) -> *mut VectorU32PairCallTargetVector {
        &raw mut (*__tree_iterator::<
            __value_type<u32, VectorU32PairCallTargetVector>,
            *mut TreeNodeU32PairCallTargetVector,
        >::arrow(
            &TreeU32PairCallTargetVector::__emplace_unique_u32_tuple(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_9::<*const u32, tuple_1<*const u32>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl MapI32Vector {
    pub unsafe fn index_copy_i32_vector(this: *mut Self, __k: *const *mut Label) -> *mut vector<i32, allocator<i32>> {
        &raw mut (*__tree_iterator::<ValueTypeI32Vector, *mut __tree_node<ValueTypeI32Vector, PairLabelConst>>::arrow(
            &TreeI32Vector::__emplace_unique_label(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_9::<*const *mut Label, tuple_1<*const *mut Label>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl MapOpIndexMap {
    pub unsafe fn index_copy_op_index(
        this: *mut Self,
        __k: *const OpIndex,
    ) -> *mut SmallMapMap<select_equal_key_equal_key<MapOpIndex>, OpIndex> {
        &raw mut (*__tree_iterator::<ValueTypeOpIndex, *mut __tree_node<ValueTypeOpIndex, PairOpIndexConst>>::arrow(
            &TreeOpIndexMap::__emplace_unique_op_index_tuple(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_9::<*const OpIndex, tuple_1<*const OpIndex>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl MapBreakpointInfo {
    pub unsafe fn index_copy_breakpoint_info(this: *mut Self, __k: *const String16) -> *mut BreakpointInfo {
        &raw mut (*__tree_iterator::<__value_type<String16, BreakpointInfo>, *mut TreeNodeBreakpointInfo>::arrow(
            &TreeBreakpointInfo::__emplace_unique_string16(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_9::<*const String16, tuple_1<*const String16>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl MapI32I32Pair {
    pub unsafe fn index_i32(this: *mut Self, __k: *mut pair<i32, String16>) -> *mut i32 {
        &raw mut (*TreeIteratorI32I32::arrow(
            &TreeI32I32Pair::__emplace_unique_i32_pair(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_move::<
                    *mut pair<i32, String16>,
                    tuple_1_2<*mut pair<i32, String16>>,
                    pair<i32, String16>,
                >(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl WasmCompileControlsMap {
    pub unsafe fn at_k(this: *mut Self, __k: *const *mut Isolate) -> *mut WasmCompileControls {
        let __child = TreeWasmCompileControls::__find_equal_mut_2::<
            *mut Isolate,
            MapValueCompareWasmCompileControlsVoid,
            *mut Isolate,
            LazySynthThreeWayComparatorWasmCompileControls,
        >(&raw mut (*this).__tree, __k)
        .second;
        if (*__child).is_null() {
            __throw_out_of_range_2(c"map::at:  key not found".as_ptr());
        }
        &raw mut (*TreeNodeWasmCompileControls::__get_value(__static_fancy_pointer_cast::<
            __tree_node_base,
            TreeNodeWasmCompileControls,
        >(*__child)))
        .second
    }
}

#[inline]
pub unsafe fn eq(__x: *const MapFieldInfo_2, __y: *const MapFieldInfo_2) -> bool {
    MapFieldInfo_2::size(__x) == MapFieldInfo_2::size(__y)
        && equal_3::<
            MapConstIteratorFieldInfo_2,
            MapConstIteratorFieldInfo_2,
            UnwrapIterImplFalse<MapConstIteratorFieldInfo_2>,
        >(MapFieldInfo_2::begin(__x), MapFieldInfo_2::end(__x), MapFieldInfo_2::begin(__y))
}

impl MultimapSourceTextModuleDescriptorEntry {
    #[inline]
    pub unsafe fn construct_with_comp(
        this: *mut Self,
        __comp: AstRawStringComparer,
        __a: ZoneAllocator<pair<*const AstRawString, *mut SourceTextModuleDescriptorEntry>>,
    ) {
        TreeSourceTextModuleDescriptorEntryAstRawStringComparer_2::construct_with_a(
            &raw mut (*this).__tree,
            MapValueCompareSourceTextModuleDescriptorEntryAstRawStringComparer_2::from_c(__comp),
            __a,
        );
    }
}

impl MultimapI32 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __p: pair<usize, i32>) -> MapIteratorI32Usize {
        MapIteratorI32Usize::from___value_type(TreeI32Usize::__emplace_multi(&raw mut (*this).__tree, __p))
    }

    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const usize) -> MapIteratorI32Usize {
        MapIteratorI32Usize::from___value_type(TreeI32Usize::find_mut_4(&raw mut (*this).__tree, __k))
    }
}

#[cfg(not(feature = "libv8.so"))]
impl MultimapTask {
    #[inline]
    pub unsafe fn erase_f64(this: *mut Self, __p: MapIteratorTask) -> MapIteratorTask {
        MapIteratorTask::from___value_type(TreeTask::erase_tree_const_iterator(
            &raw mut (*this).__tree,
            __tree_const_iterator::<ValueTypeTask, *mut __tree_node<ValueTypeTask, PairF64Const>>::from___tree_iterator(
                __p.__i,
            ),
        ))
    }
}

impl MultimapCodeEntryMapInfo {
    #[inline]
    pub unsafe fn erase_usize(
        this: *mut Self,
        __f: MapConstIteratorCodeEntryMapInfo,
        __l: MapConstIteratorCodeEntryMapInfo,
    ) -> MapIteratorCodeEntryMapInfo {
        MapIteratorCodeEntryMapInfo::from___value_type(TreeCodeEntryMapInfo::erase_with_l::<
            pair<usize, CodeEntryMapInfo>,
            allocator<TreeNodeCodeEntryMapInfo>,
        >(&raw mut (*this).__tree, __f.__i, __l.__i))
    }

    #[inline]
    pub unsafe fn upper_bound(this: *mut Self, __k: *const usize) -> MapIteratorCodeEntryMapInfo {
        MapIteratorCodeEntryMapInfo::from___value_type(TreeCodeEntryMapInfo::__upper_bound_multi(
            &raw mut (*this).__tree,
            __k,
        ))
    }

    #[inline]
    pub unsafe fn equal_range(
        this: *mut Self,
        __k: *const usize,
    ) -> pair<MapIteratorCodeEntryMapInfo, MapIteratorCodeEntryMapInfo> {
        pair::<MapIteratorCodeEntryMapInfo, MapIteratorCodeEntryMapInfo>::from_pair_4::<
            __tree_iterator<__value_type<usize, CodeEntryMapInfo>, *mut TreeNodeCodeEntryMapInfo>,
        >(TreeCodeEntryMapInfo::__equal_range_multi(&raw mut (*this).__tree, __k))
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/copies/lib/map.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
