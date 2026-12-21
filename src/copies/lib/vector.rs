//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/erase.h, third_party/libc++/src/include/__vector/layout.h, third_party/libc++/src/include/__vector/vector.h, third_party/libc++/src/include/__vector/vector_bool.h

use crate::imports::__libcpp_verbose_abort;
use crate::include::cppgc::custom_space::CustomSpaceIndex;
use crate::include::v8_callbacks::line_info_t;
use crate::include::v8_inspector::{V8InspectorSessionInspectable, V8StackFrame, V8StackTraceId, V8URLBreakpoint};
use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_platform::Task;
use crate::include::v8_profiler::{
    AllocationProfileAllocation, AllocationProfileSample, CpuProfileDeoptFrame, CpuProfileNode, HeapStatsUpdate,
    LineTick,
};
use crate::include::v8_snapshot::StartupData;
use crate::lib::algorithm::{copy_n_usize, fill_n, move_ptr_2};
use crate::lib::bit_reference::{__bit_const_reference, __bit_iterator, __bit_reference};
use crate::lib::compare::{CmpUnspecifiedParam, le_2};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{
    MoveIteratorTask, __wrap_iter, cmp, distance, eq_wrap_iter, eq_wrap_iter_ptr, next, sub_wrap_iter,
};
use crate::lib::map::{MapConstIteratorOrderedStats, MapConstIteratorPhaseStats};
use crate::lib::memory::{
    UniquePtrPersistentNode, __allocate_at_least_mut, __temp_value, allocator, allocator_traits, default_delete,
    pointer_traits, unique_ptr,
};
use crate::lib::regex::{__state, csub_match, ssub_match};
use crate::lib::split_buffer::{__split_buffer, __split_buffer_2};
use crate::lib::stdexcept::__throw_length_error_2;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::i18n::unicode::measunit::MeasureUnit;
use crate::lib::unordered_map::UnorderedMapMap;
use crate::lib::utility::{PairString16, PairTaskRunner, PairU8SpanDomainDispatcher, __is_pointer_in_range, pair, swap_mut};
use crate::lib::variant::VariantStatsCounterUpdate;
use crate::lib::vector::{
    FinalizeUnoptimizedCompilationDataList, PinnedObjects, ProfileStackTrace, SpaceStates, VectorAccessorPairHandle,
    VectorAsyncCompileJob, VectorBackingStore, VectorBackingStore_2, VectorConstructTransaction,
    VectorConstructTransactionAddressRegion, VectorConstructTransactionAllocationProfileAllocation,
    VectorConstructTransactionAllocationProfileSample, VectorConstructTransactionBasePage,
    VectorConstructTransactionBasicBlock, VectorConstructTransactionBuiltinLookupEntry,
    VectorConstructTransactionCachedDebuggingCode, VectorConstructTransactionCanonicalTypeIndex,
    VectorConstructTransactionCaseInfo, VectorConstructTransactionContext, VectorConstructTransactionCoverageBlock,
    VectorConstructTransactionCpuProfileDeoptFrame, VectorConstructTransactionCsubMatch,
    VectorConstructTransactionDeoptimizationLiteral, VectorConstructTransactionDeserializationUnit,
    VectorConstructTransactionDisassemblyChunk, VectorConstructTransactionEntryValue,
    VectorConstructTransactionExternalReferenceKind, VectorConstructTransactionF32Allocator,
    VectorConstructTransactionF64Allocator, VectorConstructTransactionFlag, VectorConstructTransactionFnAllocator,
    VectorConstructTransactionFnPair, VectorConstructTransactionFreeVariablesReference,
    VectorConstructTransactionFunctionLiteral, VectorConstructTransactionGlobalHandlesNode,
    VectorConstructTransactionHeapGraphEdge, VectorConstructTransactionHeapObject,
    VectorConstructTransactionHistogramUpdate, VectorConstructTransactionI16Allocator,
    VectorConstructTransactionI32Allocator, VectorConstructTransactionI32Pair, VectorConstructTransactionI8,
    VectorConstructTransactionI8Ptr, VectorConstructTransactionI8UniqueArray, VectorConstructTransactionICInfo,
    VectorConstructTransactionIsizeAllocator, VectorConstructTransactionJSDispatchHandle,
    VectorConstructTransactionJSMessageObject, VectorConstructTransactionJsType,
    VectorConstructTransactionLayoutDescription, VectorConstructTransactionLiftoffVarState,
    VectorConstructTransactionLineTick, VectorConstructTransactionMachineRepresentation,
    VectorConstructTransactionMeasureUnit, VectorConstructTransactionMessage,
    VectorConstructTransactionModuleLocalUnchecked, VectorConstructTransactionModuleTypeIndex,
    VectorConstructTransactionMutablePage, VectorConstructTransactionNameMap,
    VectorConstructTransactionNodeAllocator_2, VectorConstructTransactionNodeVector,
    VectorConstructTransactionObjectDirectHandleUnchecked, VectorConstructTransactionObjectHandle,
    VectorConstructTransactionObjectStatsEntry, VectorConstructTransactionOpIndex,
    VectorConstructTransactionPatternItem, VectorConstructTransactionPatternMap, VectorConstructTransactionPooledPage,
    VectorConstructTransactionPooledVirtualMemory, VectorConstructTransactionPropertyDescriptor,
    VectorConstructTransactionReadOnlyPage, VectorConstructTransactionRefTypeKind,
    VectorConstructTransactionRehashEntry, VectorConstructTransactionRehashEntry_2,
    VectorConstructTransactionSerializeEmbedderFieldsCallback, VectorConstructTransactionSourceTextModule,
    VectorConstructTransactionSsubMatch, VectorConstructTransactionStackFrame, VectorConstructTransactionStrTupleUsize,
    VectorConstructTransactionString16, VectorConstructTransactionStringHandle,
    VectorConstructTransactionStringValueTypeOrderedStats, VectorConstructTransactionStringValueTypePhaseStats,
    VectorConstructTransactionStringViewAllocator, VectorConstructTransactionSubgraphBaseVariable,
    VectorConstructTransactionTaggedImpl, VectorConstructTransactionTask, VectorConstructTransactionTraceBufferChunk,
    VectorConstructTransactionTracedNodeBlock, VectorConstructTransactionTranslatedFrameIterator,
    VectorConstructTransactionTypeAllocator, VectorConstructTransactionTypeDefinition, VectorConstructTransactionU16,
    VectorConstructTransactionU16Vector, VectorConstructTransactionU32Allocator, VectorConstructTransactionU32PairU32,
    VectorConstructTransactionU8PairDomainDispatcher, VectorConstructTransactionU8PairMember,
    VectorConstructTransactionU8PairU8, VectorConstructTransactionU8Vector, VectorConstructTransactionUnicodeString,
    VectorConstructTransactionUnpublishedWasmCode, VectorConstructTransactionUsizePair,
    VectorConstructTransactionV8InspectorSessionInspectable, VectorConstructTransactionValueGlobal,
    VectorConstructTransactionValueLocalUnchecked, VectorConstructTransactionValueTypeAllocator,
    VectorConstructTransactionValueTypeVector, VectorConstructTransactionVariableProxy, VectorConstructTransactionVoid,
    VectorConstructTransactionWasmCode, VectorConstructTransactionWasmCompilationUnit,
    VectorConstructTransactionWasmExport, VectorConstructTransactionWasmFunction, VectorConstructTransactionWasmMemory,
    VectorConstructTransactionWasmTagObject, VectorConstructTransactionWellKnownImport,
    VectorConstructTransactionWireBytesRef, VectorContextPair, VectorContextTagged, VectorCustomSpaceBase,
    VectorDomain, VectorDomain_2, VectorEvacuator, VectorFlagPtr, VectorGlobalHandlesNode, VectorHeapObjectHandle,
    VectorHeapObjectTagged, VectorI32PairI32, VectorI32PairLabel, VectorI32PairString16, VectorI8UniquePtr,
    VectorI8Vector, VectorJSFunctionHandle, VectorJSTypedArray, VectorNativeContext, VectorNativeModulePair,
    VectorNativeModuleSharedPtr, VectorNativeModuleWeakPtr, VectorObjectGlobal, VectorOpIndex, VectorParallelWorkItem,
    VectorPart, VectorPrototypeInfo, VectorRehashEntry, VectorRehashEntry_2, VectorScavenger, VectorScriptGlobal,
    VectorScriptHandle, VectorSearchMatch, VectorSearchMatch_2, VectorSegmentedTableSegment,
    VectorSegmentedTableSegment_2, VectorSegmentedTableSegment_3, VectorSegmentedTableSegment_4,
    VectorSharedFunctionInfoHandle, VectorSharedFunctionInfoPair, VectorSharedFunctionInfoTagged, VectorStackFrame,
    VectorStrTupleUsize, VectorStringGlobal, VectorStringPairF64, VectorStringPairString, VectorTask,
    VectorTurbofanCompilationJob, VectorU16Vector, VectorU32PairCallTargetVector, VectorU32PairU32, VectorU32Tuple,
    VectorU8Vector, VectorUpdatingItem, VectorUsizePairNormalPage, VectorUsizePairU32, VectorUsizePairUsize,
    VectorV8DebuggerScriptSharedPtr, VectorV8DebuggerScriptUniquePtr, VectorV8InspectorSessionInspectable,
    VectorValueLocal, VectorVariable, VectorVoid, VectorWeakArrayList, __vector_layout_2, vector, vector_2,
};
use crate::src::api::api::FastIterateArrayEntry;
use crate::src::ast::ast::FunctionLiteral;
use crate::src::ast::scopes::Scope;
use crate::src::ast::variables::Variable;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::hashmap_entry::TemplateHashMapEntryMap;
use crate::src::base::small_vector::CallTargetVector;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::source_position::SourcePositionInfo;
use crate::src::compiler::backend::instruction::MoveOperands;
use crate::src::compiler::backend::instruction_selector_impl::CaseInfo;
use crate::src::compiler::node::{Edge, Node};
use crate::src::compiler::raw_machine_assembler::MakeReschedulableLoopHeader;
use crate::src::compiler::schedule::BasicBlock;
use crate::src::compiler::turbofan_types::Type;
use crate::src::copies::base::small_vector::INLINE_SIZE_4;
use crate::src::copies::lib::algorithm::{fill_n_csub_match, move_, remove_if_release_up_to_closure};
use crate::src::debug::debug;
use crate::src::debug::debug_coverage::{CoverageBlock, SharedFunctionInfoAndCount};
use crate::src::debug::debug_interface::WasmScriptDebugSymbols;
use crate::src::debug::interface_types::{BreakLocation, BreakLocationType};
use crate::src::deoptimizer::translated_state::TranslatedFrameIterator;
use crate::src::diagnostics::objects_printer::StackTraceDebugDetails;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::page_memory::PageMemoryRegion;
use crate::src::heap::cppgc_internal::prefinalizer_handler::PreFinalizer;
use crate::src::heap::cppgc_internal::sweeper::SweepingState;
use crate::src::heap::heap::StrongRootAllocatorUsize;
use crate::src::heap::memory_pool::{PooledPage, PooledVirtualMemory, ReleaseUpToClosure};
use crate::src::heap::minor_mark_sweep::MarkingItem;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::read_only_spaces::{ExternalPointerRegistryEntry, TrustedPointerRegistryEntry};
use crate::src::heap::safepoint::PerClientSafepointData;
use crate::src::heap::scavenger::PinnedObjectEntry;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::value_mirror::{EntryMirror, InternalPropertyMirror, PrivatePropertyMirror, PropertyMirror};
use crate::src::libsampler::sampler::Sampler;
use crate::src::maglev::maglev_basic_block;
use crate::src::maglev::maglev_code_gen_state::DeferredCodeInfo;
use crate::src::maglev::maglev_regalloc::SpillSlotInfo;
use crate::src::objects::deoptimization_data::DeoptimizationLiteral;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::intl_objects::NumberFormatSpan;
use crate::src::objects::js_date_time_format::{PatternData, PatternItem, PatternMap};
use crate::src::objects::js_duration_format::Part;
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::shared_function_info::IsCompiledScope;
use crate::src::objects::tagged::TaggedHeapObject;
use crate::src::parsing::scanner_character_streams::{StreamPosition, Utf8ExternalStreamingStreamChunk};
use crate::src::profiler::heap_snapshot_generator::EntryInfo;
use crate::src::profiler::profile_generator::{CodeEntry, CodeEntryAndPosition, Position, ProfileNode};
use crate::src::runtime::runtime_object::PrivateMember;
use crate::src::snapshot::embedded::embedded_data::{BuiltinLookupEntry, LayoutDescription};
use crate::src::snapshot::serializer_deserializer::SerializeEmbedderFieldsCallback;
use crate::src::snapshot::snapshot::SerializableContext;
use crate::src::snapshot::snapshot_data::SnapshotData;
use crate::src::wasm::function_compiler::{AssumptionsJournal, WasmCompilationResult, WasmCompilationUnit};
use crate::src::wasm::module_compiler::NonblockingPriorityUnit;
use crate::src::wasm::module_decoder::CustomSectionOffset;
use crate::src::wasm::value_type::{ModuleTypeIndex, ValueType};
use crate::src::wasm::wasm_code_manager::{UnpublishedWasmCode, WasmCode};
use crate::src::wasm::wasm_debug::{CachedDebuggingCode, DebugSideTableEntry, EntryValue};
use crate::src::wasm::wasm_init_expr::WasmInitExpr;
use crate::src::wasm::wasm_module::WasmExport;
use crate::src::wasm::wasm_module_builder::WasmFunctionBuilder;
use crate::src::wasm::wasm_serialization::DeserializationUnit;
use crate::src::wasm::well_known_imports::WellKnownImport;
use rt::{Place as _, Ptr, Text as _};
use std::marker::PhantomData;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_isolate;

#[inline]
pub unsafe fn erase_if(__c: Ptr<vector<PooledPage, allocator<PooledPage>>>, __pred: ReleaseUpToClosure) -> usize {
    let old_size = __c.size();
    __c.erase_wrap_iter_ptr___wrap_iter(
        __wrap_iter::from_ptr(remove_if_release_up_to_closure(__c.begin_mut(), __c.end_mut(), __pred)),
        __wrap_iter::from_ptr(__c.end_mut()),
    );
    old_size.wrapping_sub(__c.size())
}

impl __vector_layout_2<usize, StrongRootAllocatorUsize> {
    #[inline]
    pub unsafe fn __empty(&self) -> bool { self.__size == 0 }
}

impl rt::Destroy for VectorConstructTransactionRehashEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionRehashEntry) {
        VectorConstructTransactionRehashEntry::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionRehashEntry_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionRehashEntry_2) {
        VectorConstructTransactionRehashEntry_2::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionI8Ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI8Ptr) { VectorConstructTransactionI8Ptr::destroy(&*this) }
}

impl rt::Destroy for VectorConstructTransactionI8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI8) { VectorConstructTransactionI8::destroy(&*this) }
}

impl rt::Destroy for VectorConstructTransactionU16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU16) { VectorConstructTransactionU16::destroy(&*this) }
}

impl rt::Destroy for VectorConstructTransactionObjectStatsEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionObjectStatsEntry) {
        VectorConstructTransactionObjectStatsEntry::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransaction<SweepingState, allocator<SweepingState>, SpaceStates> {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransaction<SweepingState, allocator<SweepingState>, SpaceStates>) {
        VectorConstructTransaction::<SweepingState, allocator<SweepingState>, SpaceStates>::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionBasePage {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionBasePage) {
        VectorConstructTransactionBasePage::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionF64Allocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionF64Allocator) {
        VectorConstructTransactionF64Allocator::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionF32Allocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionF32Allocator) {
        VectorConstructTransactionF32Allocator::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionMeasureUnit {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionMeasureUnit) {
        VectorConstructTransactionMeasureUnit::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionUnicodeString {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionUnicodeString) {
        VectorConstructTransactionUnicodeString::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionI32Allocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI32Allocator) {
        VectorConstructTransactionI32Allocator::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionIsizeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionIsizeAllocator) {
        VectorConstructTransactionIsizeAllocator::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionJsType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionJsType) { VectorConstructTransactionJsType::destroy(&*this) }
}

impl rt::Destroy for VectorConstructTransactionI16Allocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI16Allocator) {
        VectorConstructTransactionI16Allocator::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionStringValueTypeOrderedStats {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringValueTypeOrderedStats) {
        VectorConstructTransactionStringValueTypeOrderedStats::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionStringValueTypePhaseStats {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringValueTypePhaseStats) {
        VectorConstructTransactionStringValueTypePhaseStats::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionCsubMatch {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCsubMatch) {
        VectorConstructTransactionCsubMatch::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionI32Pair {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI32Pair) {
        VectorConstructTransactionI32Pair::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionU8PairU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU8PairU8) {
        VectorConstructTransactionU8PairU8::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionU8PairDomainDispatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU8PairDomainDispatcher) {
        VectorConstructTransactionU8PairDomainDispatcher::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionU8PairMember {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU8PairMember) {
        VectorConstructTransactionU8PairMember::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionU32PairU32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU32PairU32) {
        VectorConstructTransactionU32PairU32::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionUsizePair {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionUsizePair) {
        VectorConstructTransactionUsizePair::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionStringHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringHandle) {
        VectorConstructTransactionStringHandle::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionVariableProxy {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionVariableProxy) {
        VectorConstructTransactionVariableProxy::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionFnPair {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionFnPair) { VectorConstructTransactionFnPair::destroy(&*this) }
}

impl rt::Destroy for VectorConstructTransactionValueGlobal {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionValueGlobal) {
        VectorConstructTransactionValueGlobal::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionStackFrame {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStackFrame) {
        VectorConstructTransactionStackFrame::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionSsubMatch {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionSsubMatch) {
        VectorConstructTransactionSsubMatch::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionStringViewAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringViewAllocator) {
        VectorConstructTransactionStringViewAllocator::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionStrTupleUsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStrTupleUsize) {
        VectorConstructTransactionStrTupleUsize::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTask) { VectorConstructTransactionTask::destroy(&*this) }
}

impl rt::Destroy for VectorConstructTransactionTraceBufferChunk {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTraceBufferChunk) {
        VectorConstructTransactionTraceBufferChunk::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionV8InspectorSessionInspectable {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionV8InspectorSessionInspectable) {
        VectorConstructTransactionV8InspectorSessionInspectable::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionHistogramUpdate {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionHistogramUpdate) {
        VectorConstructTransactionHistogramUpdate::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionU8Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU8Vector) {
        VectorConstructTransactionU8Vector::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionU16Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU16Vector) {
        VectorConstructTransactionU16Vector::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionNodeVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionNodeVector) {
        VectorConstructTransactionNodeVector::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionValueTypeVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionValueTypeVector) {
        VectorConstructTransactionValueTypeVector::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionU32Allocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU32Allocator) {
        VectorConstructTransactionU32Allocator::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionAllocationProfileAllocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionAllocationProfileAllocation) {
        VectorConstructTransactionAllocationProfileAllocation::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionAllocationProfileSample {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionAllocationProfileSample) {
        VectorConstructTransactionAllocationProfileSample::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionCpuProfileDeoptFrame {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCpuProfileDeoptFrame) {
        VectorConstructTransactionCpuProfileDeoptFrame::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionLineTick {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionLineTick) {
        VectorConstructTransactionLineTick::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionAddressRegion {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionAddressRegion) {
        VectorConstructTransactionAddressRegion::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionExternalReferenceKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionExternalReferenceKind) {
        VectorConstructTransactionExternalReferenceKind::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionOpIndex {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionOpIndex) {
        VectorConstructTransactionOpIndex::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionJSDispatchHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionJSDispatchHandle) {
        VectorConstructTransactionJSDispatchHandle::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionI8UniqueArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI8UniqueArray) {
        VectorConstructTransactionI8UniqueArray::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionPatternItem {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionPatternItem) {
        VectorConstructTransactionPatternItem::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionPatternMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionPatternMap) {
        VectorConstructTransactionPatternMap::destroy(&*this)
    }
}

impl rt::Destroy
    for VectorConstructTransaction<CodeEntryAndPosition, allocator<CodeEntryAndPosition>, ProfileStackTrace>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut VectorConstructTransaction<CodeEntryAndPosition, allocator<CodeEntryAndPosition>, ProfileStackTrace>,
    ) {
        VectorConstructTransaction::<CodeEntryAndPosition, allocator<CodeEntryAndPosition>, ProfileStackTrace>::destroy(
            &*this,
        )
    }
}

impl rt::Destroy for VectorConstructTransactionCoverageBlock {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCoverageBlock) {
        VectorConstructTransactionCoverageBlock::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionDeoptimizationLiteral {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionDeoptimizationLiteral) {
        VectorConstructTransactionDeoptimizationLiteral::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionJSMessageObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionJSMessageObject) {
        VectorConstructTransactionJSMessageObject::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionObjectDirectHandleUnchecked {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionObjectDirectHandleUnchecked) {
        VectorConstructTransactionObjectDirectHandleUnchecked::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionSourceTextModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionSourceTextModule) {
        VectorConstructTransactionSourceTextModule::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionWasmTagObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionWasmTagObject) {
        VectorConstructTransactionWasmTagObject::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionBuiltinLookupEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionBuiltinLookupEntry) {
        VectorConstructTransactionBuiltinLookupEntry::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionLayoutDescription {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionLayoutDescription) {
        VectorConstructTransactionLayoutDescription::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionFlag {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionFlag) { VectorConstructTransactionFlag::destroy(&*this) }
}

impl rt::Destroy for VectorConstructTransactionFreeVariablesReference {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionFreeVariablesReference) {
        VectorConstructTransactionFreeVariablesReference::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionFunctionLiteral {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionFunctionLiteral) {
        VectorConstructTransactionFunctionLiteral::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionGlobalHandlesNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionGlobalHandlesNode) {
        VectorConstructTransactionGlobalHandlesNode::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionObjectHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionObjectHandle) {
        VectorConstructTransactionObjectHandle::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionHeapGraphEdge {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionHeapGraphEdge) {
        VectorConstructTransactionHeapGraphEdge::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionICInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionICInfo) { VectorConstructTransactionICInfo::destroy(&*this) }
}

impl rt::Destroy for VectorConstructTransactionMessage {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionMessage) {
        VectorConstructTransactionMessage::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionModuleLocalUnchecked {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionModuleLocalUnchecked) {
        VectorConstructTransactionModuleLocalUnchecked::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionValueLocalUnchecked {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionValueLocalUnchecked) {
        VectorConstructTransactionValueLocalUnchecked::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionMachineRepresentation {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionMachineRepresentation) {
        VectorConstructTransactionMachineRepresentation::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionPooledVirtualMemory {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionPooledVirtualMemory) {
        VectorConstructTransactionPooledVirtualMemory::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionMutablePage {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionMutablePage) {
        VectorConstructTransactionMutablePage::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransaction<PinnedObjectEntry, allocator<PinnedObjectEntry>, PinnedObjects> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut VectorConstructTransaction<PinnedObjectEntry, allocator<PinnedObjectEntry>, PinnedObjects>,
    ) {
        VectorConstructTransaction::<PinnedObjectEntry, allocator<PinnedObjectEntry>, PinnedObjects>::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionPooledPage {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionPooledPage) {
        VectorConstructTransactionPooledPage::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionPropertyDescriptor {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionPropertyDescriptor) {
        VectorConstructTransactionPropertyDescriptor::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionReadOnlyPage {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionReadOnlyPage) {
        VectorConstructTransactionReadOnlyPage::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionSerializeEmbedderFieldsCallback {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionSerializeEmbedderFieldsCallback) {
        VectorConstructTransactionSerializeEmbedderFieldsCallback::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionContext) {
        VectorConstructTransactionContext::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionHeapObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionHeapObject) {
        VectorConstructTransactionHeapObject::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionTaggedImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTaggedImpl) {
        VectorConstructTransactionTaggedImpl::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionTracedNodeBlock {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTracedNodeBlock) {
        VectorConstructTransactionTracedNodeBlock::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionTranslatedFrameIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTranslatedFrameIterator) {
        VectorConstructTransactionTranslatedFrameIterator::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionCaseInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCaseInfo) {
        VectorConstructTransactionCaseInfo::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionNodeAllocator_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionNodeAllocator_2) {
        VectorConstructTransactionNodeAllocator_2::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionTypeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTypeAllocator) {
        VectorConstructTransactionTypeAllocator::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionBasicBlock {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionBasicBlock) {
        VectorConstructTransactionBasicBlock::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionSubgraphBaseVariable {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionSubgraphBaseVariable) {
        VectorConstructTransactionSubgraphBaseVariable::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionNameMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionNameMap) {
        VectorConstructTransactionNameMap::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionCanonicalTypeIndex {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCanonicalTypeIndex) {
        VectorConstructTransactionCanonicalTypeIndex::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionCachedDebuggingCode {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCachedDebuggingCode) {
        VectorConstructTransactionCachedDebuggingCode::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionEntryValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionEntryValue) {
        VectorConstructTransactionEntryValue::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionDeserializationUnit {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionDeserializationUnit) {
        VectorConstructTransactionDeserializationUnit::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionLiftoffVarState {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionLiftoffVarState) {
        VectorConstructTransactionLiftoffVarState::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionModuleTypeIndex {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionModuleTypeIndex) {
        VectorConstructTransactionModuleTypeIndex::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionRefTypeKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionRefTypeKind) {
        VectorConstructTransactionRefTypeKind::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionTypeDefinition {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTypeDefinition) {
        VectorConstructTransactionTypeDefinition::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionUnpublishedWasmCode {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionUnpublishedWasmCode) {
        VectorConstructTransactionUnpublishedWasmCode::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionValueTypeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionValueTypeAllocator) {
        VectorConstructTransactionValueTypeAllocator::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionWasmCode {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionWasmCode) {
        VectorConstructTransactionWasmCode::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionWasmCompilationUnit {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionWasmCompilationUnit) {
        VectorConstructTransactionWasmCompilationUnit::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionWasmExport {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionWasmExport) {
        VectorConstructTransactionWasmExport::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionWasmFunction {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionWasmFunction) {
        VectorConstructTransactionWasmFunction::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionWasmMemory {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionWasmMemory) {
        VectorConstructTransactionWasmMemory::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionWellKnownImport {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionWellKnownImport) {
        VectorConstructTransactionWellKnownImport::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionWireBytesRef {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionWireBytesRef) {
        VectorConstructTransactionWireBytesRef::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionDisassemblyChunk {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionDisassemblyChunk) {
        VectorConstructTransactionDisassemblyChunk::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionString16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionString16) {
        VectorConstructTransactionString16::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionFnAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionFnAllocator) {
        VectorConstructTransactionFnAllocator::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionVoid {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionVoid) { VectorConstructTransactionVoid::destroy(&*this) }
}

impl vector_2<usize, StrongRootAllocatorUsize> {
    #[inline]
    pub unsafe fn new(__a: StrongRootAllocatorUsize) -> Self { Self { __layout: __vector_layout_2::new(__a) } }

    #[inline]
    pub unsafe fn empty(&self) -> bool { self.__layout.__empty() }

    #[inline]
    pub unsafe fn back(&self) -> Ptr<usize> {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n".as_ptr()
                    as *mut i8
            )
        );
        self.end().index(-1)
    }

    #[inline]
    pub unsafe fn push_back_usize(&self, __x: Ptr<usize>) { self.emplace_back::<usize>(__x); }

    #[inline]
    pub unsafe fn pop_back(&self) {
        rt::check!(!self.empty(), __libcpp_verbose_abort(c"%s".as_ptr(), c"vector.h:504: libc++ Hardening assertion !empty() failed: vector::pop_back called on an empty vector\n".as_ptr() as *mut i8));
        self.__layout.__change_size(-1);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path(&self, __args: Ptr<usize>) -> Ptr<usize> {
        rt::object!(
            v = __split_buffer_2::<usize, StrongRootAllocatorUsize>::construct(
                self.__recommend(self.size().wrapping_add(1)),
                self.size(),
                *self.__layout.__alloc_mut()
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = v.end();
        allocator_traits::<StrongRootAllocatorUsize>::construct_with_arg::<_, usize, _, _, 0, 0, false>(
            self.__layout.__alloc_mut(),
            end,
            *__args,
        );
        end = end.add(1);
        v.__set_sentinel(end);
        self.__layout.__relocate(v);
        end
    }
}

impl VectorU8Vector {
    #[inline]
    pub unsafe fn assign(&self, __il: initializer_list<vector<u8, allocator<u8>>>) {
        self.assign_first_ptr(__il.begin(), __il.end());
    }
}

impl vector<V8StackTraceId, allocator<V8StackTraceId>> {
    ///
    /// [vector.modifiers], modifiers
    #[inline]
    pub unsafe fn push_back_copy_v8_stack_trace_id(&self, __x: Ptr<V8StackTraceId>) {
        self.emplace_back_with_arg_9::<Ptr<V8StackTraceId>>(__x);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_v8_stack_trace_id(&self) -> Ptr<V8StackTraceId> {
        rt::scoped!(
            __split_buffer<V8StackTraceId>,
            v = __split_buffer::new(
                self.__recommend(self.size().wrapping_add(1)),
                self.size(),
                *self.__layout.__alloc_mut()
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = v.end();
        allocator_traits::construct_allocator_ref(*self.__layout.__alloc_mut(), end);
        end = end.add(1);
        v.__set_sentinel(end);
        self.__layout.__relocate_split_buffer_ref_2(v.p());
        end
    }
}

impl VectorStringPairString {
    #[inline]
    pub unsafe fn push_back_string(&self, __x: Ptr<pair<string, string>>) {
        self.emplace_back_string_pair_allocator(__x);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_string_pair_allocator(
        &self,
        __args: Ptr<pair<string, string>>,
    ) -> Ptr<pair<string, string>> {
        rt::scoped!(
            __split_buffer<pair<string, string>>,
            v = __split_buffer::new(
                self.__recommend(self.size().wrapping_add(1)),
                self.size(),
                *self.__layout.__alloc_mut()
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = v.end();
        allocator_traits::construct_string_move_string_pair(*self.__layout.__alloc_mut(), end, __args);
        end = end.add(1);
        v.__set_sentinel(end);
        self.__layout.__relocate(v.p());
        end
    }

    #[inline]
    pub unsafe fn emplace_back_string_pair_allocator(
        &self,
        __args: Ptr<pair<string, string>>,
    ) -> Ptr<pair<string, string>> {
        if self.size() != self.capacity() {
            allocator_traits::construct_string_move_string_pair(
                *self.__layout.__alloc_mut(),
                self.__layout.__end_ptr_mut(),
                __args,
            );
            self.__layout.__change_size(1);
        } else {
            self.__emplace_back_slow_path_string_pair_allocator(__args);
        }
        self.__layout.__end_ptr_mut().sub(1)
    }
}

impl vector<usize, allocator<usize>> {
    #[inline]
    pub unsafe fn push_back_usize(&self, __x: usize) { self.emplace_back_with_arg_6::<usize, _>(__x); }
}

impl VectorTask {
    #[inline]
    pub unsafe fn insert_copy_with_last_task(
        &self,
        __position: __wrap_iter<Ptr<unique_ptr<Task, default_delete<Task>>>>,
        __first: MoveIteratorTask,
        __last: MoveIteratorTask,
    ) -> __wrap_iter<Ptr<unique_ptr<Task, default_delete<Task>>>> {
        self.__insert_with_size_task(__position, __first, __last, distance(__first, __last))
    }

    #[inline]
    pub unsafe fn __insert_with_size_task(
        &self,
        __position: __wrap_iter<Ptr<unique_ptr<Task, default_delete<Task>>>>,
        __first: MoveIteratorTask,
        __last: MoveIteratorTask,
        __n: isize,
    ) -> __wrap_iter<Ptr<unique_ptr<Task, default_delete<Task>>>> {
        let mut p = self.__layout.__begin_ptr_mut().offset(sub_wrap_iter(__position, self.begin_mut()));
        if __n > 0 {
            if __n <= self.__layout.__remaining_capacity() as isize {
                let end = self.__layout.__end_ptr_mut();
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next(__first, dx);
                    self.__construct_at_end_first(m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        self.__move_range(p, old_last, p.offset(__n));
                        self.__insert_assign_n_unchecked_2::<_, ()>(__first, dx, p);
                    }
                } else {
                    self.__move_range(p, old_last, p.offset(__n));
                    self.__insert_assign_n_unchecked_2::<_, ()>(__first, __n, p);
                }
            } else {
                rt::scoped!(
                    __split_buffer<unique_ptr<Task, default_delete<Task>>>,
                    v = __split_buffer::new(
                        self.__recommend(self.size().wrapping_add(__n as usize)),
                        rt::ptr_diff(p, self.__layout.__begin_ptr_mut()) as usize,
                        *self.__layout.__alloc_mut()
                    )
                );
                v.__construct_at_end_with_size_move_iterator(__first, __n as usize);
                p = self.__layout.__relocate_with_pivot(v.p(), p);
            }
        }
        self.__make_iter(p)
    }
}

impl vector<WasmCompilationUnit, allocator<WasmCompilationUnit>> {
    #[inline]
    pub unsafe fn insert_copy_with_last_wasm_compilation_unit(
        &self,
        __position: __wrap_iter<Ptr<WasmCompilationUnit>>,
        __first: __wrap_iter<Ptr<WasmCompilationUnit>>,
        __last: __wrap_iter<Ptr<WasmCompilationUnit>>,
    ) -> __wrap_iter<Ptr<WasmCompilationUnit>> {
        self.__insert_with_size_wasm_compilation_unit(__position, __first, __last, distance(__first, __last))
    }

    #[inline]
    pub unsafe fn __insert_with_size_wasm_compilation_unit(
        &self,
        __position: __wrap_iter<Ptr<WasmCompilationUnit>>,
        __first: __wrap_iter<Ptr<WasmCompilationUnit>>,
        __last: __wrap_iter<Ptr<WasmCompilationUnit>>,
        __n: isize,
    ) -> __wrap_iter<Ptr<WasmCompilationUnit>> {
        let mut p = self.__layout.__begin_ptr_mut().offset(sub_wrap_iter(__position, self.begin_mut()));
        if __n > 0 {
            if __n <= self.__layout.__remaining_capacity() as isize {
                let end = self.__layout.__end_ptr_mut();
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next(__first, dx);
                    self.__construct_at_end_first_4::<_, 7>(m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        self.__move_range_2(p, old_last, p.offset(__n));
                        self.__insert_assign_n_unchecked_2::<_, ()>(__first, dx, p);
                    }
                } else {
                    self.__move_range_2(p, old_last, p.offset(__n));
                    self.__insert_assign_n_unchecked_2::<_, ()>(__first, __n, p);
                }
            } else {
                rt::scoped!(
                    __split_buffer<WasmCompilationUnit>,
                    v = __split_buffer::new(
                        self.__recommend(self.size().wrapping_add(__n as usize)),
                        rt::ptr_diff(p, self.__layout.__begin_ptr_mut()) as usize,
                        *self.__layout.__alloc_mut()
                    )
                );
                v.__construct_at_end_with_size_wrap_iter(__first, __n as usize);
                p = self.__layout.__relocate_with_pivot(v.p(), p);
            }
        }
        self.__make_iter(p)
    }
}

impl vector<u8, allocator<u8>> {
    #[inline]
    pub unsafe fn insert_str(
        &self,
        __position: __wrap_iter<Ptr<u8>>,
        __il: initializer_list<u8>,
    ) -> __wrap_iter<Ptr<u8>> {
        self.insert_copy_with_last_str(__position, __il.begin(), __il.end())
    }

    #[inline]
    pub unsafe fn insert_str_usize(
        &self,
        __position: __wrap_iter<Ptr<u8>>,
        mut __n: usize,
        __x: Ptr<u8>,
    ) -> __wrap_iter<Ptr<u8>> {
        let mut p = self.__layout.__begin_ptr_mut().offset(sub_wrap_iter(__position, self.begin_mut()));
        if __n > 0 {
            if __n <= self.__layout.__remaining_capacity() {
                let old_n = __n;
                let end = self.__layout.__end_ptr_mut();
                let old_last = end;
                if __n > rt::ptr_diff(end, p) as usize {
                    let cx = __n.wrapping_sub(rt::ptr_diff(end, p) as usize);
                    self.__construct_at_end_with_value(cx, __x);
                    __n = __n.wrapping_sub(cx);
                }
                if __n > 0 {
                    self.__move_range_2(p, old_last, p.add(old_n));
                    let mut xr = pointer_traits::pointer_to(__x);
                    if __is_pointer_in_range(p, end, __x) {
                        xr = xr.add(old_n);
                    }
                    fill_n(p, __n, xr);
                }
            } else {
                rt::scoped!(
                    __split_buffer<u8>,
                    v = __split_buffer::new(
                        self.__recommend(self.size().wrapping_add(__n)),
                        rt::ptr_diff(p, self.__layout.__begin_ptr_mut()) as usize,
                        *self.__layout.__alloc_mut()
                    )
                );
                v.__construct_at_end_with_value(__n, __x);
                p = self.__layout.__relocate_with_pivot(v.p(), p);
            }
        }
        self.__make_iter(p)
    }
}

impl vector<UniquePtrPersistentNode, allocator<UniquePtrPersistentNode>> {
    #[inline]
    pub unsafe fn __destruct_at_end_persistent_node(&self, __new_last: Ptr<UniquePtrPersistentNode>) {
        self.__base_destruct_at_end_unique_ptr(__new_last);
    }

    #[inline]
    pub unsafe fn erase_wrap_iter_persistent_node(
        &self,
        __first: __wrap_iter<Ptr<UniquePtrPersistentNode>>,
        __last: __wrap_iter<Ptr<UniquePtrPersistentNode>>,
    ) -> __wrap_iter<Ptr<UniquePtrPersistentNode>> {
        rt::check!(le_2(cmp(__first, __last), CmpUnspecifiedParam { _empty: 0 }), __libcpp_verbose_abort(c"%s".as_ptr(), c"vector.h:1114: libc++ Hardening assertion __first <= __last failed: vector::erase(first, last) called with invalid range\n".as_ptr() as *mut i8));
        let p = self.__layout.__begin_ptr_mut().offset(sub_wrap_iter(__first, self.begin_mut()));
        if !eq_wrap_iter(__first, __last) {
            self.__destruct_at_end_persistent_node(move_(
                p.offset(sub_wrap_iter(__last, __first)),
                self.__layout.__end_ptr_mut(),
                p,
            ));
        }
        self.__make_iter(p)
    }
}

impl rt::Destroy for vector<FastIterateArrayEntry, allocator<FastIterateArrayEntry>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<FastIterateArrayEntry, allocator<FastIterateArrayEntry>>) {
        vector::<FastIterateArrayEntry, allocator<FastIterateArrayEntry>>::destroy(&*this)
    }
}

impl rt::Destroy for VectorRehashEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorRehashEntry) { VectorRehashEntry::destroy(&*this) }
}

impl rt::Destroy for VectorRehashEntry_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorRehashEntry_2) { VectorRehashEntry_2::destroy(&*this) }
}

impl rt::Destroy for vector<MakeReschedulableLoopHeader, allocator<MakeReschedulableLoopHeader>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<MakeReschedulableLoopHeader, allocator<MakeReschedulableLoopHeader>>) {
        vector::<MakeReschedulableLoopHeader, allocator<MakeReschedulableLoopHeader>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<StackTraceDebugDetails, allocator<StackTraceDebugDetails>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<StackTraceDebugDetails, allocator<StackTraceDebugDetails>>) {
        vector::<StackTraceDebugDetails, allocator<StackTraceDebugDetails>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<Ptr<i8>, allocator<Ptr<i8>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<i8>, allocator<Ptr<i8>>>) {
        vector::<Ptr<i8>, allocator<Ptr<i8>>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<i8, allocator<i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<i8, allocator<i8>>) { vector::<i8, allocator<i8>>::destroy(&*this) }
}

impl rt::Destroy for vector<u16, allocator<u16>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<u16, allocator<u16>>) { vector::<u16, allocator<u16>>::destroy(&*this) }
}

impl rt::Destroy for vector<Ptr<CpuProfileNode>, allocator<Ptr<CpuProfileNode>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<CpuProfileNode>, allocator<Ptr<CpuProfileNode>>>) {
        vector::<Ptr<CpuProfileNode>, allocator<Ptr<CpuProfileNode>>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Ptr<TemplateHashMapEntryMap>, allocator<Ptr<TemplateHashMapEntryMap>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<TemplateHashMapEntryMap>, allocator<Ptr<TemplateHashMapEntryMap>>>) {
        vector::<Ptr<TemplateHashMapEntryMap>, allocator<Ptr<TemplateHashMapEntryMap>>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Ptr<ProfileNode>, allocator<Ptr<ProfileNode>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<ProfileNode>, allocator<Ptr<ProfileNode>>>) {
        vector::<Ptr<ProfileNode>, allocator<Ptr<ProfileNode>>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<CustomSpaceIndex, allocator<CustomSpaceIndex>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<CustomSpaceIndex, allocator<CustomSpaceIndex>>) {
        vector::<CustomSpaceIndex, allocator<CustomSpaceIndex>>::destroy(&*this)
    }
}

impl rt::Destroy for SpaceStates {
    #[inline(always)]
    unsafe fn destroy(this: *mut SpaceStates) { SpaceStates::destroy_2(&*this) }
}

impl rt::Destroy for vector<Ptr<BasePage>, allocator<Ptr<BasePage>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<BasePage>, allocator<Ptr<BasePage>>>) {
        vector::<Ptr<BasePage>, allocator<Ptr<BasePage>>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Ptr<PageMemoryRegion>, allocator<Ptr<PageMemoryRegion>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<PageMemoryRegion>, allocator<Ptr<PageMemoryRegion>>>) {
        vector::<Ptr<PageMemoryRegion>, allocator<Ptr<PageMemoryRegion>>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<PreFinalizer, allocator<PreFinalizer>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<PreFinalizer, allocator<PreFinalizer>>) {
        vector::<PreFinalizer, allocator<PreFinalizer>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<f64, allocator<f64>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<f64, allocator<f64>>) { vector::<f64, allocator<f64>>::destroy(&*this) }
}

impl rt::Destroy for vector<f32, allocator<f32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<f32, allocator<f32>>) { vector::<f32, allocator<f32>>::destroy(&*this) }
}

impl rt::Destroy for vector<Locale, allocator<Locale>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Locale, allocator<Locale>>) {
        vector::<Locale, allocator<Locale>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<MeasureUnit, allocator<MeasureUnit>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<MeasureUnit, allocator<MeasureUnit>>) {
        vector::<MeasureUnit, allocator<MeasureUnit>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<UnicodeString, allocator<UnicodeString>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<UnicodeString, allocator<UnicodeString>>) {
        vector::<UnicodeString, allocator<UnicodeString>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<i32, allocator<i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<i32, allocator<i32>>) { vector::<i32, allocator<i32>>::destroy(&*this) }
}

impl rt::Destroy for vector<isize, allocator<isize>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<isize, allocator<isize>>) { vector::<isize, allocator<isize>>::destroy(&*this) }
}

impl rt::Destroy for vector<u8, allocator<u8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<u8, allocator<u8>>) { vector::<u8, allocator<u8>>::destroy(&*this) }
}

impl rt::Destroy for vector<i16, allocator<i16>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<i16, allocator<i16>>) { vector::<i16, allocator<i16>>::destroy(&*this) }
}

impl rt::Destroy for vector<MapConstIteratorOrderedStats, allocator<MapConstIteratorOrderedStats>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<MapConstIteratorOrderedStats, allocator<MapConstIteratorOrderedStats>>) {
        vector::<MapConstIteratorOrderedStats, allocator<MapConstIteratorOrderedStats>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<MapConstIteratorPhaseStats, allocator<MapConstIteratorPhaseStats>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<MapConstIteratorPhaseStats, allocator<MapConstIteratorPhaseStats>>) {
        vector::<MapConstIteratorPhaseStats, allocator<MapConstIteratorPhaseStats>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<__state, allocator<__state>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<__state, allocator<__state>>) {
        vector::<__state, allocator<__state>>::destroy_2(&*this)
    }
}

impl rt::Destroy for VectorVoid {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorVoid) { VectorVoid::destroy(&*this) }
}

impl rt::Destroy for VectorI32PairI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI32PairI32) { VectorI32PairI32::destroy(&*this) }
}

impl rt::Destroy for VectorI32PairLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI32PairLabel) { VectorI32PairLabel::destroy(&*this) }
}

impl rt::Destroy for VectorI32PairString16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI32PairString16) { VectorI32PairString16::destroy_2(&*this) }
}

impl rt::Destroy for vector<PairTaskRunner, allocator<PairTaskRunner>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<PairTaskRunner, allocator<PairTaskRunner>>) {
        vector::<PairTaskRunner, allocator<PairTaskRunner>>::destroy_2(&*this)
    }
}

impl rt::Destroy for VectorNativeModulePair {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorNativeModulePair) { VectorNativeModulePair::destroy_2(&*this) }
}

impl rt::Destroy for VectorStringPairF64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringPairF64) { VectorStringPairF64::destroy_2(&*this) }
}

impl rt::Destroy for VectorU32PairU32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorU32PairU32) { VectorU32PairU32::destroy(&*this) }
}

impl rt::Destroy for VectorUsizePairU32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorUsizePairU32) { VectorUsizePairU32::destroy(&*this) }
}

impl rt::Destroy for VectorUsizePairUsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorUsizePairUsize) { VectorUsizePairUsize::destroy(&*this) }
}

impl rt::Destroy for VectorUsizePairNormalPage {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorUsizePairNormalPage) { VectorUsizePairNormalPage::destroy(&*this) }
}

impl rt::Destroy for VectorContextPair {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorContextPair) { VectorContextPair::destroy_2(&*this) }
}

impl rt::Destroy for VectorGlobalHandlesNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorGlobalHandlesNode) { VectorGlobalHandlesNode::destroy(&*this) }
}

impl rt::Destroy for VectorAccessorPairHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorAccessorPairHandle) { VectorAccessorPairHandle::destroy(&*this) }
}

impl rt::Destroy for VectorSharedFunctionInfoPair {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSharedFunctionInfoPair) { VectorSharedFunctionInfoPair::destroy(&*this) }
}

impl rt::Destroy for VectorParallelWorkItem {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorParallelWorkItem) { VectorParallelWorkItem::destroy(&*this) }
}

impl rt::Destroy for VectorVariable {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorVariable) { VectorVariable::destroy(&*this) }
}

impl rt::Destroy for vector<PairString16, allocator<PairString16>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<PairString16, allocator<PairString16>>) {
        vector::<PairString16, allocator<PairString16>>::destroy_2(&*this)
    }
}

impl rt::Destroy for VectorBackingStore {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorBackingStore) { VectorBackingStore::destroy_2(&*this) }
}

impl rt::Destroy for VectorBackingStore_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorBackingStore_2) { VectorBackingStore_2::destroy_2(&*this) }
}

impl rt::Destroy for VectorNativeModuleSharedPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorNativeModuleSharedPtr) { VectorNativeModuleSharedPtr::destroy_2(&*this) }
}

impl rt::Destroy for VectorStackFrame {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStackFrame) { VectorStackFrame::destroy_2(&*this) }
}

impl rt::Destroy for VectorV8DebuggerScriptSharedPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorV8DebuggerScriptSharedPtr) { VectorV8DebuggerScriptSharedPtr::destroy_2(&*this) }
}

impl rt::Destroy for vector<string_view, allocator<string_view>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<string_view, allocator<string_view>>) {
        vector::<string_view, allocator<string_view>>::destroy(&*this)
    }
}

impl rt::Destroy for VectorStrTupleUsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStrTupleUsize) { VectorStrTupleUsize::destroy(&*this) }
}

impl rt::Destroy for VectorU32Tuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorU32Tuple) { VectorU32Tuple::destroy(&*this) }
}

impl rt::Destroy for VectorFlagPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorFlagPtr) { VectorFlagPtr::destroy(&*this) }
}

impl rt::Destroy for VectorHeapObjectTagged {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorHeapObjectTagged) { VectorHeapObjectTagged::destroy(&*this) }
}

impl rt::Destroy for VectorI8UniquePtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI8UniquePtr) { VectorI8UniquePtr::destroy_2(&*this) }
}

impl rt::Destroy for VectorCustomSpaceBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorCustomSpaceBase) { VectorCustomSpaceBase::destroy_2(&*this) }
}

impl rt::Destroy for VectorTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorTask) { VectorTask::destroy_2(&*this) }
}

impl rt::Destroy for VectorEvacuator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorEvacuator) { VectorEvacuator::destroy_2(&*this) }
}

impl rt::Destroy for VectorScavenger {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorScavenger) { VectorScavenger::destroy_2(&*this) }
}

impl rt::Destroy for VectorTurbofanCompilationJob {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorTurbofanCompilationJob) { VectorTurbofanCompilationJob::destroy_2(&*this) }
}

impl rt::Destroy for VectorUpdatingItem {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorUpdatingItem) { VectorUpdatingItem::destroy_2(&*this) }
}

impl rt::Destroy for VectorAsyncCompileJob {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorAsyncCompileJob) { VectorAsyncCompileJob::destroy_2(&*this) }
}

impl rt::Destroy for VectorV8DebuggerScriptUniquePtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorV8DebuggerScriptUniquePtr) { VectorV8DebuggerScriptUniquePtr::destroy_2(&*this) }
}

impl rt::Destroy for VectorSearchMatch {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSearchMatch) { VectorSearchMatch::destroy_2(&*this) }
}

impl rt::Destroy for VectorSearchMatch_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSearchMatch_2) { VectorSearchMatch_2::destroy_2(&*this) }
}

impl rt::Destroy for VectorDomain {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorDomain) { VectorDomain::destroy_2(&*this) }
}

impl rt::Destroy for VectorDomain_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorDomain_2) { VectorDomain_2::destroy_2(&*this) }
}

impl rt::Destroy for vector<UnorderedMapMap, allocator<UnorderedMapMap>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<UnorderedMapMap, allocator<UnorderedMapMap>>) {
        vector::<UnorderedMapMap, allocator<UnorderedMapMap>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<VariantStatsCounterUpdate, allocator<VariantStatsCounterUpdate>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<VariantStatsCounterUpdate, allocator<VariantStatsCounterUpdate>>) {
        vector::<VariantStatsCounterUpdate, allocator<VariantStatsCounterUpdate>>::destroy(&*this)
    }
}

impl rt::Destroy for VectorU16Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorU16Vector) { VectorU16Vector::destroy_2(&*this) }
}

impl rt::Destroy for VectorPart {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorPart) { VectorPart::destroy_2(&*this) }
}

impl rt::Destroy for VectorNativeModuleWeakPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorNativeModuleWeakPtr) { VectorNativeModuleWeakPtr::destroy_2(&*this) }
}

impl rt::Destroy for vector<u32, allocator<u32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<u32, allocator<u32>>) { vector::<u32, allocator<u32>>::destroy(&*this) }
}

impl rt::Destroy for vector<AllocationProfileAllocation, allocator<AllocationProfileAllocation>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<AllocationProfileAllocation, allocator<AllocationProfileAllocation>>) {
        vector::<AllocationProfileAllocation, allocator<AllocationProfileAllocation>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<AllocationProfileSample, allocator<AllocationProfileSample>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<AllocationProfileSample, allocator<AllocationProfileSample>>) {
        vector::<AllocationProfileSample, allocator<AllocationProfileSample>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<CpuProfileDeoptFrame, allocator<CpuProfileDeoptFrame>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<CpuProfileDeoptFrame, allocator<CpuProfileDeoptFrame>>) {
        vector::<CpuProfileDeoptFrame, allocator<CpuProfileDeoptFrame>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<LineTick, allocator<LineTick>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<LineTick, allocator<LineTick>>) {
        vector::<LineTick, allocator<LineTick>>::destroy(&*this)
    }
}

impl rt::Destroy for VectorObjectGlobal {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorObjectGlobal) { VectorObjectGlobal::destroy_2(&*this) }
}

impl rt::Destroy for VectorStringGlobal {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringGlobal) { VectorStringGlobal::destroy_2(&*this) }
}

impl rt::Destroy for VectorScriptGlobal {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorScriptGlobal) { VectorScriptGlobal::destroy_2(&*this) }
}

impl rt::Destroy for vector<HeapStatsUpdate, allocator<HeapStatsUpdate>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<HeapStatsUpdate, allocator<HeapStatsUpdate>>) {
        vector::<HeapStatsUpdate, allocator<HeapStatsUpdate>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<UseCounterFeature, allocator<UseCounterFeature>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<UseCounterFeature, allocator<UseCounterFeature>>) {
        vector::<UseCounterFeature, allocator<UseCounterFeature>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<line_info_t, allocator<line_info_t>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<line_info_t, allocator<line_info_t>>) {
        vector::<line_info_t, allocator<line_info_t>>::destroy(&*this)
    }
}

impl rt::Destroy for VectorValueLocal {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorValueLocal) { VectorValueLocal::destroy(&*this) }
}

impl rt::Destroy for vector<StartupData, allocator<StartupData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<StartupData, allocator<StartupData>>) {
        vector::<StartupData, allocator<StartupData>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<AddressRegion, allocator<AddressRegion>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<AddressRegion, allocator<AddressRegion>>) {
        vector::<AddressRegion, allocator<AddressRegion>>::destroy(&*this)
    }
}

impl rt::Destroy for VectorOpIndex {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorOpIndex) { VectorOpIndex::destroy_2(&*this) }
}

impl rt::Destroy for VectorI8Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI8Vector) { VectorI8Vector::destroy(&*this) }
}

impl rt::Destroy for vector<BreakLocation, allocator<BreakLocation>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<BreakLocation, allocator<BreakLocation>>) {
        vector::<BreakLocation, allocator<BreakLocation>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<WasmScriptDebugSymbols, allocator<WasmScriptDebugSymbols>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<WasmScriptDebugSymbols, allocator<WasmScriptDebugSymbols>>) {
        vector::<WasmScriptDebugSymbols, allocator<WasmScriptDebugSymbols>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Part, allocator<Part>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Part, allocator<Part>>) { vector::<Part, allocator<Part>>::destroy_2(&*this) }
}

impl rt::Destroy for vector<PatternData, allocator<PatternData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<PatternData, allocator<PatternData>>) {
        vector::<PatternData, allocator<PatternData>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<PatternItem, allocator<PatternItem>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<PatternItem, allocator<PatternItem>>) {
        vector::<PatternItem, allocator<PatternItem>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<PatternMap, allocator<PatternMap>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<PatternMap, allocator<PatternMap>>) {
        vector::<PatternMap, allocator<PatternMap>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<SharedFunctionInfoAndCount, allocator<SharedFunctionInfoAndCount>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<SharedFunctionInfoAndCount, allocator<SharedFunctionInfoAndCount>>) {
        vector::<SharedFunctionInfoAndCount, allocator<SharedFunctionInfoAndCount>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<debug::BreakLocation, allocator<debug::BreakLocation>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<debug::BreakLocation, allocator<debug::BreakLocation>>) {
        vector::<debug::BreakLocation, allocator<debug::BreakLocation>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Ptr<CodeEntry>, allocator<Ptr<CodeEntry>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<CodeEntry>, allocator<Ptr<CodeEntry>>>) {
        vector::<Ptr<CodeEntry>, allocator<Ptr<CodeEntry>>>::destroy(&*this)
    }
}

impl rt::Destroy for ProfileStackTrace {
    #[inline(always)]
    unsafe fn destroy(this: *mut ProfileStackTrace) { ProfileStackTrace::destroy(&*this) }
}

impl rt::Destroy for vector<CoverageBlock, allocator<CoverageBlock>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<CoverageBlock, allocator<CoverageBlock>>) {
        vector::<CoverageBlock, allocator<CoverageBlock>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<DeoptimizationLiteral, allocator<DeoptimizationLiteral>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<DeoptimizationLiteral, allocator<DeoptimizationLiteral>>) {
        vector::<DeoptimizationLiteral, allocator<DeoptimizationLiteral>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<ElementsKind, allocator<ElementsKind>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ElementsKind, allocator<ElementsKind>>) {
        vector::<ElementsKind, allocator<ElementsKind>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<BuiltinLookupEntry, allocator<BuiltinLookupEntry>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<BuiltinLookupEntry, allocator<BuiltinLookupEntry>>) {
        vector::<BuiltinLookupEntry, allocator<BuiltinLookupEntry>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<LayoutDescription, allocator<LayoutDescription>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<LayoutDescription, allocator<LayoutDescription>>) {
        vector::<LayoutDescription, allocator<LayoutDescription>>::destroy(&*this)
    }
}

impl rt::Destroy for FinalizeUnoptimizedCompilationDataList {
    #[inline(always)]
    unsafe fn destroy(this: *mut FinalizeUnoptimizedCompilationDataList) {
        FinalizeUnoptimizedCompilationDataList::destroy(&*this)
    }
}

impl rt::Destroy for vector<Ptr<FunctionLiteral>, allocator<Ptr<FunctionLiteral>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<FunctionLiteral>, allocator<Ptr<FunctionLiteral>>>) {
        vector::<Ptr<FunctionLiteral>, allocator<Ptr<FunctionLiteral>>>::destroy(&*this)
    }
}

impl rt::Destroy for VectorHeapObjectHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorHeapObjectHandle) { VectorHeapObjectHandle::destroy(&*this) }
}

impl rt::Destroy for VectorJSFunctionHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorJSFunctionHandle) { VectorJSFunctionHandle::destroy(&*this) }
}

impl rt::Destroy for VectorJSTypedArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorJSTypedArray) { VectorJSTypedArray::destroy(&*this) }
}

impl rt::Destroy for VectorNativeContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorNativeContext) { VectorNativeContext::destroy(&*this) }
}

impl rt::Destroy for VectorPrototypeInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorPrototypeInfo) { VectorPrototypeInfo::destroy(&*this) }
}

impl rt::Destroy for VectorScriptHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorScriptHandle) { VectorScriptHandle::destroy(&*this) }
}

impl rt::Destroy for VectorSharedFunctionInfoHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSharedFunctionInfoHandle) { VectorSharedFunctionInfoHandle::destroy(&*this) }
}

impl rt::Destroy for vector<IsCompiledScope, allocator<IsCompiledScope>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<IsCompiledScope, allocator<IsCompiledScope>>) {
        vector::<IsCompiledScope, allocator<IsCompiledScope>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Ptr<Isolate>, allocator<Ptr<Isolate>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<Isolate>, allocator<Ptr<Isolate>>>) {
        vector::<Ptr<Isolate>, allocator<Ptr<Isolate>>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<MachineRepresentation, allocator<MachineRepresentation>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<MachineRepresentation, allocator<MachineRepresentation>>) {
        vector::<MachineRepresentation, allocator<MachineRepresentation>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<MachineType, allocator<MachineType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<MachineType, allocator<MachineType>>) {
        vector::<MachineType, allocator<MachineType>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<PooledVirtualMemory, allocator<PooledVirtualMemory>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<PooledVirtualMemory, allocator<PooledVirtualMemory>>) {
        vector::<PooledVirtualMemory, allocator<PooledVirtualMemory>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<Ptr<MutablePage>, allocator<Ptr<MutablePage>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<MutablePage>, allocator<Ptr<MutablePage>>>) {
        vector::<Ptr<MutablePage>, allocator<Ptr<MutablePage>>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Ptr<NormalPage>, allocator<Ptr<NormalPage>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<NormalPage>, allocator<Ptr<NormalPage>>>) {
        vector::<Ptr<NormalPage>, allocator<Ptr<NormalPage>>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<NumberFormatSpan, allocator<NumberFormatSpan>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<NumberFormatSpan, allocator<NumberFormatSpan>>) {
        vector::<NumberFormatSpan, allocator<NumberFormatSpan>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<PerClientSafepointData, allocator<PerClientSafepointData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<PerClientSafepointData, allocator<PerClientSafepointData>>) {
        vector::<PerClientSafepointData, allocator<PerClientSafepointData>>::destroy_2(&*this)
    }
}

impl rt::Destroy for PinnedObjects {
    #[inline(always)]
    unsafe fn destroy(this: *mut PinnedObjects) { PinnedObjects::destroy(&*this) }
}

impl rt::Destroy for vector<PooledPage, allocator<PooledPage>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<PooledPage, allocator<PooledPage>>) {
        vector::<PooledPage, allocator<PooledPage>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<Position, allocator<Position>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Position, allocator<Position>>) {
        vector::<Position, allocator<Position>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<PrivateMember, allocator<PrivateMember>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<PrivateMember, allocator<PrivateMember>>) {
        vector::<PrivateMember, allocator<PrivateMember>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<PropertyDescriptor, allocator<PropertyDescriptor>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<PropertyDescriptor, allocator<PropertyDescriptor>>) {
        vector::<PropertyDescriptor, allocator<PropertyDescriptor>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<ExternalPointerRegistryEntry, allocator<ExternalPointerRegistryEntry>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ExternalPointerRegistryEntry, allocator<ExternalPointerRegistryEntry>>) {
        vector::<ExternalPointerRegistryEntry, allocator<ExternalPointerRegistryEntry>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<TrustedPointerRegistryEntry, allocator<TrustedPointerRegistryEntry>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<TrustedPointerRegistryEntry, allocator<TrustedPointerRegistryEntry>>) {
        vector::<TrustedPointerRegistryEntry, allocator<TrustedPointerRegistryEntry>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Ptr<Scope>, allocator<Ptr<Scope>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<Scope>, allocator<Ptr<Scope>>>) {
        vector::<Ptr<Scope>, allocator<Ptr<Scope>>>::destroy(&*this)
    }
}

impl rt::Destroy for VectorSegmentedTableSegment {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSegmentedTableSegment) { VectorSegmentedTableSegment::destroy(&*this) }
}

impl rt::Destroy for VectorSegmentedTableSegment_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSegmentedTableSegment_2) { VectorSegmentedTableSegment_2::destroy(&*this) }
}

impl rt::Destroy for VectorSegmentedTableSegment_3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSegmentedTableSegment_3) { VectorSegmentedTableSegment_3::destroy(&*this) }
}

impl rt::Destroy for VectorSegmentedTableSegment_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSegmentedTableSegment_4) { VectorSegmentedTableSegment_4::destroy(&*this) }
}

impl rt::Destroy for vector<SerializeEmbedderFieldsCallback, allocator<SerializeEmbedderFieldsCallback>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<SerializeEmbedderFieldsCallback, allocator<SerializeEmbedderFieldsCallback>>) {
        vector::<SerializeEmbedderFieldsCallback, allocator<SerializeEmbedderFieldsCallback>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Ptr<SnapshotData>, allocator<Ptr<SnapshotData>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<SnapshotData>, allocator<Ptr<SnapshotData>>>) {
        vector::<Ptr<SnapshotData>, allocator<Ptr<SnapshotData>>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<SourcePositionInfo, allocator<SourcePositionInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<SourcePositionInfo, allocator<SourcePositionInfo>>) {
        vector::<SourcePositionInfo, allocator<SourcePositionInfo>>::destroy(&*this)
    }
}

impl rt::Destroy for VectorContextTagged {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorContextTagged) { VectorContextTagged::destroy(&*this) }
}

impl rt::Destroy for vector<TaggedHeapObject, allocator<TaggedHeapObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<TaggedHeapObject, allocator<TaggedHeapObject>>) {
        vector::<TaggedHeapObject, allocator<TaggedHeapObject>>::destroy(&*this)
    }
}

impl rt::Destroy for VectorSharedFunctionInfoTagged {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSharedFunctionInfoTagged) { VectorSharedFunctionInfoTagged::destroy(&*this) }
}

impl rt::Destroy for VectorWeakArrayList {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorWeakArrayList) { VectorWeakArrayList::destroy(&*this) }
}

impl rt::Destroy for vector<TranslatedFrameIterator, allocator<TranslatedFrameIterator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<TranslatedFrameIterator, allocator<TranslatedFrameIterator>>) {
        vector::<TranslatedFrameIterator, allocator<TranslatedFrameIterator>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Ptr<Variable>, allocator<Ptr<Variable>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<Variable>, allocator<Ptr<Variable>>>) {
        vector::<Ptr<Variable>, allocator<Ptr<Variable>>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<MarkingItem, allocator<MarkingItem>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<MarkingItem, allocator<MarkingItem>>) {
        vector::<MarkingItem, allocator<MarkingItem>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Ptr<BasicBlock>, allocator<Ptr<BasicBlock>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<BasicBlock>, allocator<Ptr<BasicBlock>>>) {
        vector::<Ptr<BasicBlock>, allocator<Ptr<BasicBlock>>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<CaseInfo, allocator<CaseInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<CaseInfo, allocator<CaseInfo>>) {
        vector::<CaseInfo, allocator<CaseInfo>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Edge, allocator<Edge>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Edge, allocator<Edge>>) { vector::<Edge, allocator<Edge>>::destroy(&*this) }
}

impl rt::Destroy for vector<Ptr<MoveOperands>, allocator<Ptr<MoveOperands>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<MoveOperands>, allocator<Ptr<MoveOperands>>>) {
        vector::<Ptr<MoveOperands>, allocator<Ptr<MoveOperands>>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Ptr<Node>, allocator<Ptr<Node>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<Node>, allocator<Ptr<Node>>>) {
        vector::<Ptr<Node>, allocator<Ptr<Node>>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Type, allocator<Type>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Type, allocator<Type>>) { vector::<Type, allocator<Type>>::destroy(&*this) }
}

impl rt::Destroy for vector<Ptr<maglev_basic_block::BasicBlock>, allocator<Ptr<maglev_basic_block::BasicBlock>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut vector<Ptr<maglev_basic_block::BasicBlock>, allocator<Ptr<maglev_basic_block::BasicBlock>>>,
    ) {
        vector::<Ptr<maglev_basic_block::BasicBlock>, allocator<Ptr<maglev_basic_block::BasicBlock>>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Ptr<DeferredCodeInfo>, allocator<Ptr<DeferredCodeInfo>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<DeferredCodeInfo>, allocator<Ptr<DeferredCodeInfo>>>) {
        vector::<Ptr<DeferredCodeInfo>, allocator<Ptr<DeferredCodeInfo>>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<CustomSectionOffset, allocator<CustomSectionOffset>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<CustomSectionOffset, allocator<CustomSectionOffset>>) {
        vector::<CustomSectionOffset, allocator<CustomSectionOffset>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<DebugSideTableEntry, allocator<DebugSideTableEntry>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<DebugSideTableEntry, allocator<DebugSideTableEntry>>) {
        vector::<DebugSideTableEntry, allocator<DebugSideTableEntry>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<EntryValue, allocator<EntryValue>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<EntryValue, allocator<EntryValue>>) {
        vector::<EntryValue, allocator<EntryValue>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<DeserializationUnit, allocator<DeserializationUnit>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<DeserializationUnit, allocator<DeserializationUnit>>) {
        vector::<DeserializationUnit, allocator<DeserializationUnit>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<ModuleTypeIndex, allocator<ModuleTypeIndex>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>) {
        vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<UnpublishedWasmCode, allocator<UnpublishedWasmCode>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<UnpublishedWasmCode, allocator<UnpublishedWasmCode>>) {
        vector::<UnpublishedWasmCode, allocator<UnpublishedWasmCode>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<ValueType, allocator<ValueType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ValueType, allocator<ValueType>>) {
        vector::<ValueType, allocator<ValueType>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Ptr<WasmCode>, allocator<Ptr<WasmCode>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<WasmCode>, allocator<Ptr<WasmCode>>>) {
        vector::<Ptr<WasmCode>, allocator<Ptr<WasmCode>>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<WasmCompilationResult, allocator<WasmCompilationResult>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<WasmCompilationResult, allocator<WasmCompilationResult>>) {
        vector::<WasmCompilationResult, allocator<WasmCompilationResult>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<WasmCompilationUnit, allocator<WasmCompilationUnit>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<WasmCompilationUnit, allocator<WasmCompilationUnit>>) {
        vector::<WasmCompilationUnit, allocator<WasmCompilationUnit>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<WasmExport, allocator<WasmExport>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<WasmExport, allocator<WasmExport>>) {
        vector::<WasmExport, allocator<WasmExport>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Ptr<WasmFunctionBuilder>, allocator<Ptr<WasmFunctionBuilder>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<WasmFunctionBuilder>, allocator<Ptr<WasmFunctionBuilder>>>) {
        vector::<Ptr<WasmFunctionBuilder>, allocator<Ptr<WasmFunctionBuilder>>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<WasmInitExpr, allocator<WasmInitExpr>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<WasmInitExpr, allocator<WasmInitExpr>>) {
        vector::<WasmInitExpr, allocator<WasmInitExpr>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<WellKnownImport, allocator<WellKnownImport>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<WellKnownImport, allocator<WellKnownImport>>) {
        vector::<WellKnownImport, allocator<WellKnownImport>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Ptr<Sampler>, allocator<Ptr<Sampler>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<Sampler>, allocator<Ptr<Sampler>>>) {
        vector::<Ptr<Sampler>, allocator<Ptr<Sampler>>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<EntryMirror, allocator<EntryMirror>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<EntryMirror, allocator<EntryMirror>>) {
        vector::<EntryMirror, allocator<EntryMirror>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<InternalPropertyMirror, allocator<InternalPropertyMirror>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<InternalPropertyMirror, allocator<InternalPropertyMirror>>) {
        vector::<InternalPropertyMirror, allocator<InternalPropertyMirror>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<PrivatePropertyMirror, allocator<PrivatePropertyMirror>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<PrivatePropertyMirror, allocator<PrivatePropertyMirror>>) {
        vector::<PrivatePropertyMirror, allocator<PrivatePropertyMirror>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<PropertyMirror, allocator<PropertyMirror>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<PropertyMirror, allocator<PropertyMirror>>) {
        vector::<PropertyMirror, allocator<PropertyMirror>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<String16, allocator<String16>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<String16, allocator<String16>>) {
        vector::<String16, allocator<String16>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<V8StackFrame, allocator<V8StackFrame>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<V8StackFrame, allocator<V8StackFrame>>) {
        vector::<V8StackFrame, allocator<V8StackFrame>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<V8URLBreakpoint, allocator<V8URLBreakpoint>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<V8URLBreakpoint, allocator<V8URLBreakpoint>>) {
        vector::<V8URLBreakpoint, allocator<V8URLBreakpoint>>::destroy(&*this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy
    for vector<Option<unsafe fn(*mut v8_isolate::Isolate)>, allocator<Option<unsafe fn(*mut v8_isolate::Isolate)>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut vector<
            Option<unsafe fn(*mut v8_isolate::Isolate)>,
            allocator<Option<unsafe fn(*mut v8_isolate::Isolate)>>,
        >,
    ) {
        vector::<Option<unsafe fn(*mut v8_isolate::Isolate)>, allocator<Option<unsafe fn(*mut v8_isolate::Isolate)>>>::destroy(&*this)
    }
}

impl vector<csub_match, allocator<csub_match>> {
    #[inline]
    pub unsafe fn assign_value_csub_match(&self, __x: Ptr<Self>) -> Ptr<Self> {
        if self.p() != __x {
            self.assign_first_ptr_3(__x.__layout.__begin_ptr(), __x.__layout.__end_ptr());
        }
        self.p()
    }

    #[inline]
    pub unsafe fn assign_usize_csub_match(&self, __n: usize, __u: Ptr<csub_match>) {
        if __n <= self.capacity() {
            let s = self.size();
            fill_n_csub_match(self.__layout.__begin_ptr_mut(), __n.min(s), __u);
            if __n > s {
                self.__construct_at_end_with_value_2(__n.wrapping_sub(s), __u);
            } else {
                self.__destruct_at_end(self.__layout.__begin_ptr_mut().add(__n));
            }
        } else {
            self.__vdeallocate();
            self.__vallocate(self.__recommend(__n));
            self.__construct_at_end_with_value_2(__n, __u);
        }
    }

    #[inline]
    pub unsafe fn resize_with_value_csub_match(&self, __new_size: usize, __x: Ptr<csub_match>) {
        let current_size = self.size();
        if current_size < __new_size {
            if __new_size <= self.capacity() {
                self.__construct_at_end_with_value_2(__new_size.wrapping_sub(current_size), __x);
            } else {
                rt::scoped!(
                    __split_buffer<csub_match>,
                    v = __split_buffer::new(self.__recommend(__new_size), current_size, *self.__layout.__alloc_mut())
                );
                v.__construct_at_end_with_value_csub_match(__new_size.wrapping_sub(current_size), __x);
                self.__layout.__relocate_split_buffer_ref_2(v.p());
            }
        } else if current_size > __new_size {
            self.__destruct_at_end(self.__layout.__begin_ptr_mut().add(__new_size));
        }
    }
}

impl VectorU32PairCallTargetVector {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_u32(
        &self,
        __args: u32,
        __args_2: Ptr<CallTargetVector>,
    ) -> Ptr<pair<u32, CallTargetVector>> {
        rt::scoped!(
            __split_buffer<pair<u32, CallTargetVector>>,
            v = __split_buffer::new(
                self.__recommend(self.size().wrapping_add(1)),
                self.size(),
                *self.__layout.__alloc_mut()
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = v.end();
        allocator_traits::<allocator<pair<u32, CallTargetVector>>>::construct_with_2_args_ref_2::<
            _,
            _,
            _,
            _,
            Ptr<u32>,
            Ptr<CallTargetVector>,
        >(*self.__layout.__alloc_mut(), end, __args, __args_2);
        end = end.add(1);
        v.__set_sentinel(end);
        self.__layout.__relocate_split_buffer_ref_5::<{ INLINE_SIZE_4 }, 32>(v.p());
        end
    }

    #[inline]
    pub unsafe fn emplace_back_u32(
        &self,
        __args: u32,
        __args_2: Ptr<CallTargetVector>,
    ) -> Ptr<pair<u32, CallTargetVector>> {
        if self.size() != self.capacity() {
            allocator_traits::<allocator<pair<u32, CallTargetVector>>>::construct_with_2_args_ref_2::<
                _,
                _,
                _,
                _,
                Ptr<u32>,
                Ptr<CallTargetVector>,
            >(*self.__layout.__alloc_mut(), self.__layout.__end_ptr_mut(), __args, __args_2);
            self.__layout.__change_size(1);
        } else {
            self.__emplace_back_slow_path_u32(__args, __args_2);
        }
        self.__layout.__end_ptr_mut().sub(1)
    }
}

impl vector<BreakLocation, allocator<BreakLocation>> {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_break_location_type(
        &self,
        __args: i32,
        __args_2: i32,
        __args_3: BreakLocationType,
    ) -> Ptr<BreakLocation> {
        rt::scoped!(
            __split_buffer<BreakLocation>,
            v = __split_buffer::new(
                self.__recommend(self.size().wrapping_add(1)),
                self.size(),
                *self.__layout.__alloc_mut()
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = v.end();
        allocator_traits::construct_with_3_args_allocator_ref(
            *self.__layout.__alloc_mut(),
            end,
            __args,
            __args_2,
            __args_3,
        );
        end = end.add(1);
        v.__set_sentinel(end);
        self.__layout.__relocate(v.p());
        end
    }

    #[inline]
    pub unsafe fn emplace_back_break_location_type(
        &self,
        __args: i32,
        __args_2: i32,
        __args_3: BreakLocationType,
    ) -> Ptr<BreakLocation> {
        if self.size() != self.capacity() {
            allocator_traits::construct_with_3_args_allocator_ref(
                *self.__layout.__alloc_mut(),
                self.__layout.__end_ptr_mut(),
                __args,
                __args_2,
                __args_3,
            );
            self.__layout.__change_size(1);
        } else {
            self.__emplace_back_slow_path_break_location_type(__args, __args_2, __args_3);
        }
        self.__layout.__end_ptr_mut().sub(1)
    }
}

impl vector<EntryInfo, allocator<EntryInfo>> {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_i32(
        &self,
        __args: i32,
        __args_2: usize,
        __args_3: i32,
        __args_4: bool,
    ) -> Ptr<EntryInfo> {
        rt::scoped!(
            __split_buffer<EntryInfo>,
            v = __split_buffer::new(
                self.__recommend(self.size().wrapping_add(1)),
                self.size(),
                *self.__layout.__alloc_mut()
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = v.end();
        allocator_traits::<allocator<EntryInfo>>::construct_with_4_args_allocator_ref::<
            i32,
            Ptr<usize>,
            i32,
            bool,
            i32,
            usize,
            i32,
            bool,
        >(*self.__layout.__alloc_mut(), end, __args, __args_2, __args_3, __args_4);
        end = end.add(1);
        v.__set_sentinel(end);
        self.__layout.__relocate(v.p());
        end
    }

    #[inline]
    pub unsafe fn emplace_back_i32(
        &self,
        __args: i32,
        __args_2: usize,
        __args_3: i32,
        __args_4: bool,
    ) -> Ptr<EntryInfo> {
        if self.size() != self.capacity() {
            allocator_traits::<allocator<EntryInfo>>::construct_with_4_args_allocator_ref::<
                i32,
                Ptr<usize>,
                i32,
                bool,
                i32,
                usize,
                i32,
                bool,
            >(
                *self.__layout.__alloc_mut(), self.__layout.__end_ptr_mut(), __args, __args_2, __args_3, __args_4
            );
            self.__layout.__change_size(1);
        } else {
            self.__emplace_back_slow_path_i32(__args, __args_2, __args_3, __args_4);
        }
        self.__layout.__end_ptr_mut().sub(1)
    }
}

impl vector<PerClientSafepointData, allocator<PerClientSafepointData>> {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_per_client_safepoint_data(
        &self,
        __args: Ptr<Isolate>,
    ) -> Ptr<PerClientSafepointData> {
        rt::scoped!(
            __split_buffer<PerClientSafepointData>,
            v = __split_buffer::new(
                self.__recommend(self.size().wrapping_add(1)),
                self.size(),
                *self.__layout.__alloc_mut()
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = v.end();
        allocator_traits::<allocator<PerClientSafepointData>>::construct_with_arg::<
            _,
            Ptr<Ptr<Isolate>>,
            _,
            _,
            0,
            0,
            false,
        >(*self.__layout.__alloc_mut(), end, __args);
        end = end.add(1);
        v.__set_sentinel(end);
        self.__layout.__relocate_split_buffer_ref_5::<0, 0>(v.p());
        end
    }

    #[inline]
    pub unsafe fn emplace_back_per_client_safepoint_data(&self, __args: Ptr<Isolate>) -> Ptr<PerClientSafepointData> {
        if self.size() != self.capacity() {
            allocator_traits::<allocator<PerClientSafepointData>>::construct_with_arg::<
                _,
                Ptr<Ptr<Isolate>>,
                _,
                _,
                0,
                0,
                false,
            >(*self.__layout.__alloc_mut(), self.__layout.__end_ptr_mut(), __args);
            self.__layout.__change_size(1);
        } else {
            self.__emplace_back_slow_path_per_client_safepoint_data(__args);
        }
        self.__layout.__end_ptr_mut().sub(1)
    }
}

impl vector<SerializableContext, allocator<SerializableContext>> {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_serializable_context(
        &self,
        __args: Ptr<usize>,
        __args_2: Ptr<SerializeEmbedderFieldsCallback>,
    ) -> Ptr<SerializableContext> {
        rt::scoped!(
            __split_buffer<SerializableContext>,
            v = __split_buffer::new(
                self.__recommend(self.size().wrapping_add(1)),
                self.size(),
                *self.__layout.__alloc_mut()
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = v.end();
        allocator_traits::<allocator<SerializableContext>>::construct_serializable_context(
            *self.__layout.__alloc_mut(),
            end,
            __args,
            __args_2,
        );
        end = end.add(1);
        v.__set_sentinel(end);
        self.__layout.__relocate(v.p());
        end
    }

    #[inline]
    pub unsafe fn emplace_back_serializable_context(
        &self,
        __args: Ptr<usize>,
        __args_2: Ptr<SerializeEmbedderFieldsCallback>,
    ) -> Ptr<SerializableContext> {
        if self.size() != self.capacity() {
            allocator_traits::<allocator<SerializableContext>>::construct_serializable_context(
                *self.__layout.__alloc_mut(),
                self.__layout.__end_ptr_mut(),
                __args,
                __args_2,
            );
            self.__layout.__change_size(1);
        } else {
            self.__emplace_back_slow_path_serializable_context(__args, __args_2);
        }
        self.__layout.__end_ptr_mut().sub(1)
    }
}

impl vector<Utf8ExternalStreamingStreamChunk, allocator<Utf8ExternalStreamingStreamChunk>> {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_stream_position(
        &self,
        __args: Ptr<Ptr<u8>>,
        __args_2: Ptr<usize>,
        __args_3: Ptr<StreamPosition>,
    ) -> Ptr<Utf8ExternalStreamingStreamChunk> {
        rt::scoped!(
            __split_buffer<Utf8ExternalStreamingStreamChunk>,
            v = __split_buffer::new(
                self.__recommend(self.size().wrapping_add(1)),
                self.size(),
                *self.__layout.__alloc_mut()
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = v.end();
        allocator_traits::<allocator<Utf8ExternalStreamingStreamChunk>>::construct_utf8_external_streaming_stream_chunk(
            *self.__layout.__alloc_mut(),
            end,
            *__args,
            *__args_2,
            __args_3,
        );
        end = end.add(1);
        v.__set_sentinel(end);
        self.__layout.__relocate_split_buffer_ref(v.p());
        end
    }

    #[inline]
    pub unsafe fn emplace_back_stream_position(
        &self,
        __args: Ptr<Ptr<u8>>,
        __args_2: Ptr<usize>,
        __args_3: Ptr<StreamPosition>,
    ) -> Ptr<Utf8ExternalStreamingStreamChunk> {
        if self.size() != self.capacity() {
            allocator_traits::<allocator<Utf8ExternalStreamingStreamChunk>>::construct_utf8_external_streaming_stream_chunk(*self.__layout.__alloc_mut(), self.__layout.__end_ptr_mut(), *__args, *__args_2, __args_3);
            self.__layout.__change_size(1);
        } else {
            self.__emplace_back_slow_path_stream_position(__args, __args_2, __args_3);
        }
        self.__layout.__end_ptr_mut().sub(1)
    }
}

impl vector<NonblockingPriorityUnit, allocator<NonblockingPriorityUnit>> {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_nonblocking_priority_unit(
        &self,
        __args: usize,
        __args_2: WasmCompilationUnit,
    ) -> Ptr<NonblockingPriorityUnit> {
        rt::scoped!(
            __split_buffer<NonblockingPriorityUnit>,
            v = __split_buffer::new(
                self.__recommend(self.size().wrapping_add(1)),
                self.size(),
                *self.__layout.__alloc_mut()
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = v.end();
        allocator_traits::<allocator<NonblockingPriorityUnit>>::construct_nonblocking_priority_unit(
            *self.__layout.__alloc_mut(),
            end,
            __args,
            __args_2,
        );
        end = end.add(1);
        v.__set_sentinel(end);
        self.__layout.__relocate(v.p());
        end
    }

    #[inline]
    pub unsafe fn emplace_back_nonblocking_priority_unit(
        &self,
        __args: usize,
        __args_2: WasmCompilationUnit,
    ) -> Ptr<NonblockingPriorityUnit> {
        if self.size() != self.capacity() {
            allocator_traits::<allocator<NonblockingPriorityUnit>>::construct_nonblocking_priority_unit(
                *self.__layout.__alloc_mut(),
                self.__layout.__end_ptr_mut(),
                __args,
                __args_2,
            );
            self.__layout.__change_size(1);
        } else {
            self.__emplace_back_slow_path_nonblocking_priority_unit(__args, __args_2);
        }
        self.__layout.__end_ptr_mut().sub(1)
    }
}

impl vector<UnpublishedWasmCode, allocator<UnpublishedWasmCode>> {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_unpublished_wasm_code(
        &self,
        __args: Ptr<unique_ptr<WasmCode, default_delete<WasmCode>>>,
        __args_2: Ptr<unique_ptr<AssumptionsJournal, default_delete<AssumptionsJournal>>>,
    ) -> Ptr<UnpublishedWasmCode> {
        rt::scoped!(
            __split_buffer<UnpublishedWasmCode>,
            v = __split_buffer::new(
                self.__recommend(self.size().wrapping_add(1)),
                self.size(),
                *self.__layout.__alloc_mut()
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = v.end();
        allocator_traits::construct_with_2_args_allocator(*self.__layout.__alloc_mut(), end, __args, __args_2);
        end = end.add(1);
        v.__set_sentinel(end);
        self.__layout.__relocate_split_buffer_ref(v.p());
        end
    }

    #[inline]
    pub unsafe fn emplace_back_unpublished_wasm_code(
        &self,
        __args: Ptr<unique_ptr<WasmCode, default_delete<WasmCode>>>,
        __args_2: Ptr<unique_ptr<AssumptionsJournal, default_delete<AssumptionsJournal>>>,
    ) -> Ptr<UnpublishedWasmCode> {
        if self.size() != self.capacity() {
            allocator_traits::construct_with_2_args_allocator(
                *self.__layout.__alloc_mut(),
                self.__layout.__end_ptr_mut(),
                __args,
                __args_2,
            );
            self.__layout.__change_size(1);
        } else {
            self.__emplace_back_slow_path_unpublished_wasm_code(__args, __args_2);
        }
        self.__layout.__end_ptr_mut().sub(1)
    }
}

impl vector<String16, allocator<String16>> {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_string16(
        &self,
        __args: Ptr<Ptr<i8>>,
        __args_2: Ptr<usize>,
    ) -> Ptr<String16> {
        rt::scoped!(
            __split_buffer<String16>,
            v = __split_buffer::new(
                self.__recommend(self.size().wrapping_add(1)),
                self.size(),
                *self.__layout.__alloc_mut()
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = v.end();
        allocator_traits::<allocator<String16>>::construct_with_2_args_ref_2(
            *self.__layout.__alloc_mut(),
            end,
            *__args,
            *__args_2,
        );
        end = end.add(1);
        v.__set_sentinel(end);
        self.__layout.__relocate_split_buffer_ref(v.p());
        end
    }

    #[inline]
    pub unsafe fn emplace_back_string16(&self, __args: Ptr<Ptr<i8>>, __args_2: Ptr<usize>) -> Ptr<String16> {
        if self.size() != self.capacity() {
            allocator_traits::<allocator<String16>>::construct_with_2_args_ref_2(
                *self.__layout.__alloc_mut(),
                self.__layout.__end_ptr_mut(),
                *__args,
                *__args_2,
            );
            self.__layout.__change_size(1);
        } else {
            self.__emplace_back_slow_path_string16(__args, __args_2);
        }
        self.__layout.__end_ptr_mut().sub(1)
    }
}

impl vector<SpillSlotInfo, allocator<SpillSlotInfo>> {
    #[inline]
    pub unsafe fn erase_spill_slot_info(
        &self,
        __position: __wrap_iter<Ptr<SpillSlotInfo>>,
    ) -> __wrap_iter<Ptr<SpillSlotInfo>> {
        rt::check!(!eq_wrap_iter_ptr(__position, self.end_mut()), __libcpp_verbose_abort(c"%s".as_ptr(), c"vector.h:1104: libc++ Hardening assertion __position != end() failed: vector::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr() as *mut i8));
        let ps = sub_wrap_iter(__position, self.cbegin());
        let p = self.__layout.__begin_ptr_mut().offset(ps);
        self.__destruct_at_end(move_ptr_2::<_, 9>(p.add(1), self.__layout.__end_ptr_mut(), p));
        self.__make_iter(p)
    }
}

impl vector<PairU8SpanDomainDispatcher, allocator<PairU8SpanDomainDispatcher>> {
    #[inline]
    pub unsafe fn emplace_u8(
        &self,
        __position: __wrap_iter<Ptr<PairU8SpanDomainDispatcher>>,
        __args: Ptr<PairU8SpanDomainDispatcher>,
    ) -> __wrap_iter<Ptr<PairU8SpanDomainDispatcher>> {
        let mut p = self.__layout.__begin_ptr_mut().offset(sub_wrap_iter(__position, self.begin_mut()));
        if self.size() != self.capacity() {
            let end = self.__layout.__end_ptr_mut();
            if p == end {
                self.__emplace_back_assume_capacity(__args);
            } else {
                rt::object!(
                    __temp_value<PairU8SpanDomainDispatcher>,
                    tmp = __temp_value::<PairU8SpanDomainDispatcher>::construct::<
                        PairU8SpanDomainDispatcher,
                        Ptr<PairU8SpanDomainDispatcher>,
                    >(self.__layout.__alloc_mut(), __args)
                );
                self.__move_range(p, end, p.add(1));
                p.assign_move_pair_move(tmp.get());
            }
        } else {
            rt::scoped!(
                __split_buffer<PairU8SpanDomainDispatcher>,
                v = __split_buffer::new(
                    self.__recommend(self.size().wrapping_add(1)),
                    rt::ptr_diff(p, self.__layout.__begin_ptr_mut()) as usize,
                    *self.__layout.__alloc_mut()
                )
            );
            v.emplace_back(__args);
            p = self.__layout.__relocate_with_pivot(v.p(), p);
        }
        self.__make_iter(p)
    }
}

impl VectorV8InspectorSessionInspectable {
    #[inline]
    pub unsafe fn emplace_v8_inspector_session_inspectable(
        &self,
        __position: __wrap_iter<
            Ptr<unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>>,
        >,
        __args: Ptr<unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>>,
    ) -> __wrap_iter<Ptr<unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>>>
    {
        let mut p = self.__layout.__begin_ptr_mut().offset(sub_wrap_iter(__position, self.begin_mut()));
        if self.size() != self.capacity() {
            let end = self.__layout.__end_ptr_mut();
            if p == end {
                self.__emplace_back_assume_capacity(__args);
            } else {
                rt::object!(
                    __temp_value<
                        unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
                    >,
                    tmp = __temp_value::<
                        unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
                    >::construct::<
                        unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
                        Ptr<unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>>,
                    >(self.__layout.__alloc_mut(), __args)
                );
                self.__move_range(p, end, p.add(1));
                p.assign_move::<(), (), ()>(tmp.get());
            }
        } else {
            rt::scoped!(
                __split_buffer<
                    unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
                >,
                v = __split_buffer::new(
                    self.__recommend(self.size().wrapping_add(1)),
                    rt::ptr_diff(p, self.__layout.__begin_ptr_mut()) as usize,
                    *self.__layout.__alloc_mut()
                )
            );
            v.emplace_back(__args);
            p = self.__layout.__relocate_with_pivot(v.p(), p);
        }
        self.__make_iter(p)
    }
}

impl vector<CachedDebuggingCode, allocator<CachedDebuggingCode>> {
    #[inline]
    pub unsafe fn emplace_cached_debugging_code(
        &self,
        __position: __wrap_iter<Ptr<CachedDebuggingCode>>,
        __args: Ptr<CachedDebuggingCode>,
    ) -> __wrap_iter<Ptr<CachedDebuggingCode>> {
        let mut p = self.__layout.__begin_ptr_mut().offset(sub_wrap_iter(__position, self.begin_mut()));
        if self.size() != self.capacity() {
            let end = self.__layout.__end_ptr_mut();
            if p == end {
                self.__emplace_back_assume_capacity(__args);
            } else {
                rt::object!(
                    __temp_value<CachedDebuggingCode>,
                    tmp = __temp_value::<CachedDebuggingCode>::construct::<CachedDebuggingCode, Ptr<CachedDebuggingCode>>(
                        self.__layout.__alloc_mut(),
                        __args
                    )
                );
                self.__move_range(p, end, p.add(1));
                p.assign_move(tmp.get());
            }
        } else {
            rt::scoped!(
                __split_buffer<CachedDebuggingCode>,
                v = __split_buffer::new(
                    self.__recommend(self.size().wrapping_add(1)),
                    rt::ptr_diff(p, self.__layout.__begin_ptr_mut()) as usize,
                    *self.__layout.__alloc_mut()
                )
            );
            v.emplace_back(__args);
            p = self.__layout.__relocate_with_pivot_split_buffer_ref(v.p(), p);
        }
        self.__make_iter(p)
    }
}

impl vector<ssub_match, allocator<ssub_match>> {
    #[inline]
    pub unsafe fn resize_ssub_match(&self, __new_size: usize) {
        let current_size = self.size();
        if current_size < __new_size {
            if __new_size <= self.capacity() {
                self.__construct_at_end(__new_size.wrapping_sub(current_size));
            } else {
                rt::scoped!(
                    __split_buffer<ssub_match>,
                    v = __split_buffer::new(self.__recommend(__new_size), current_size, *self.__layout.__alloc_mut())
                );
                v.__construct_at_end(__new_size.wrapping_sub(current_size));
                self.__layout.__relocate_split_buffer_ref_2(v.p());
            }
        } else if current_size > __new_size {
            self.__destruct_at_end(self.__layout.__begin_ptr_mut().add(__new_size));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorBool {
    pub __begin: Ptr<usize>,
    pub __size: usize,
    pub __cap: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_destroy_vector {
    pub __vec: Ptr<VectorBool>,
}

impl vector_destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: Ptr<VectorBool>) -> Self { Self { __vec } }

    #[inline]
    pub unsafe fn call(&self) {
        if !self.__vec.__begin.is_null() {
            allocator_traits::<allocator<usize>>::deallocate(
                self.__vec.__begin.p().cast(),
                self.__vec.__begin,
                self.__vec.__cap,
            );
        }
    }
}

impl VectorBool {
    #[inline]
    pub unsafe fn __internal_cap_to_external(__n: usize) -> usize { __n.wrapping_mul(64) }

    #[inline]
    pub unsafe fn __external_cap_to_internal(__n: usize) -> usize {
        if __n > 0 { ((__n - 1) / 64).wrapping_add(1) } else { 0 }
    }

    #[inline]
    pub unsafe fn destroy(&self) { Ptr::to(&mut vector_destroy_vector::new(self.p())).call(); }

    #[inline]
    pub unsafe fn get_allocator(&self) -> allocator<bool> {
        allocator::new(allocator::<usize> { _empty: 0, _of: PhantomData })
    }

    #[inline]
    pub unsafe fn capacity(&self) -> usize { Self::__internal_cap_to_external(self.__cap) }

    #[inline]
    pub unsafe fn size(&self) -> usize { self.__size }

    #[inline]
    pub unsafe fn empty(&self) -> bool { self.__size == 0 }

    #[inline]
    pub unsafe fn end_mut(&self) -> __bit_iterator<Self, false> { self.__make_iter_mut(self.__size) }

    #[inline]
    pub unsafe fn index_mut(&self, __n: usize) -> __bit_reference<Self> {
        rt::check!(__n < self.size(), __libcpp_verbose_abort(c"%s".as_ptr(), c"vector_bool.h:296: libc++ Hardening assertion __n < size() failed: vector<bool>::operator[] index out of bounds\n".as_ptr() as *mut i8));
        self.__make_ref_mut(__n)
    }

    #[inline]
    pub unsafe fn index(&self, __n: usize) -> bool {
        rt::check!(__n < self.size(), __libcpp_verbose_abort(c"%s".as_ptr(), c"vector_bool.h:301: libc++ Hardening assertion __n < size() failed: vector<bool>::operator[] index out of bounds\n".as_ptr() as *mut i8));
        self.__make_ref(__n)
    }

    #[inline]
    pub unsafe fn back(&self) -> __bit_reference<Self> {
        rt::check!(!self.empty(), __libcpp_verbose_abort(c"%s".as_ptr(), c"vector_bool.h:316: libc++ Hardening assertion !empty() failed: vector<bool>::back() called on an empty vector\n".as_ptr() as *mut i8));
        self.__make_ref_mut(self.__size.wrapping_sub(1))
    }

    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __throw_length_error_2(c"vector".p()) }

    #[cfg(not(feature = "libv8.so"))]
    ///  Allocate space for __n objects
    ///  throws length_error if __n > max_size()
    ///  throws (probably bad_alloc) if memory run out
    ///  Precondition:  __begin_ == __end_ == __cap_ == nullptr
    ///  Precondition:  __n > 0
    ///  Postcondition:  capacity() >= __n
    ///  Postcondition:  size() == 0
    #[inline]
    pub unsafe fn __vallocate(&self, __n: usize) {
        if __n > self.max_size() {
            Self::__throw_length_error();
        }
        let allocation =
            __allocate_at_least_mut::<usize>(self.__begin.p().cast(), Self::__external_cap_to_internal(__n));
        self.m().__begin = allocation.ptr;
        self.m().__size = 0;
        self.m().__cap = allocation.count;
    }

    #[inline]
    pub unsafe fn __align_it(__new_size: usize) -> usize { __new_size.wrapping_add((64u32 - 1) as usize) & !(64 - 1) }

    #[inline]
    pub unsafe fn __make_ref_mut(&self, __pos: usize) -> __bit_reference<Self> {
        __bit_reference::new(self.__begin.add(__pos / 64), 1usize.wrapping_shl((__pos % 64) as u32))
    }

    #[inline]
    pub unsafe fn __make_ref(&self, __pos: usize) -> bool {
        __bit_const_reference::<Self>::new(self.__begin.add(__pos / 64), 1usize.wrapping_shl((__pos % 64) as u32))
            .to_bool()
    }

    #[inline]
    pub unsafe fn __make_iter_mut(&self, __pos: usize) -> __bit_iterator<Self, false> {
        __bit_iterator::new(self.__begin.add(__pos / 64), (__pos % 64) as u32)
    }

    #[inline]
    pub unsafe fn max_size(&self) -> usize {
        let amax = allocator_traits::<allocator<usize>>::max_size::<_, usize>(allocator::<usize> {
            _empty: 0,
            _of: PhantomData,
        });
        let nmax = isize::MAX as usize;
        if nmax / 64 <= amax { nmax } else { Self::__internal_cap_to_external(amax) }
    }

    ///  Precondition:  __new_size > capacity()
    #[inline]
    pub unsafe fn __recommend(&self, __new_size: usize) -> usize {
        let ms = self.max_size();
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = self.capacity();
        if cap >= ms / 2 {
            return ms;
        }
        (2 * cap).max(Self::__align_it(__new_size))
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { __begin: Ptr::null(), __size: 0, __cap: 0 } }

    #[inline]
    pub unsafe fn with_bool(__a: allocator<bool>) -> Self {
        let this = Self { __begin: Ptr::null(), __size: 0, __cap: 0 };
        _ = allocator::<usize>::new(__a);
        this
    }

    #[inline]
    pub unsafe fn construct_with_bool(&self, __n: usize, __x: Ptr<bool>) {
        self.m().__begin = Ptr::null();
        self.m().__size = 0;
        self.m().__cap = 0;
        if __n > 0 {
            self.__vallocate(__n);
            fill_n(
                self.__begin,
                Self::__external_cap_to_internal(__n),
                Ptr::to(&mut 0usize.wrapping_sub(*__x as usize)),
            );
            self.m().__size = __n;
        }
    }

    #[inline]
    pub unsafe fn reserve(&self, __n: usize) {
        if __n > self.capacity() {
            if __n > self.max_size() {
                Self::__throw_length_error();
            }
            rt::scoped!(Self, v = Self::with_bool(self.get_allocator()));
            v.__vallocate(__n);
            v.__size = self.__size;
            copy_n_usize(self.__begin, Self::__external_cap_to_internal(self.__size), v.__begin);
            self.swap(v.p());
        }
    }

    #[inline]
    pub unsafe fn push_back(&self, __x: Ptr<bool>) {
        if self.__size == self.capacity() {
            self.reserve(self.__recommend(self.__size.wrapping_add(1)));
        }
        self.m().__size = self.__size.wrapping_add(1);
        Ptr::to(&mut self.back()).assign(*__x);
    }

    #[inline]
    pub unsafe fn swap(&self, __x: Ptr<Self>) {
        swap_mut(self.__begin.p(), __x.__begin.p());
        swap_mut(self.__size.p(), __x.__size.p());
        swap_mut(self.__cap.p(), __x.__cap.p());
    }

    #[inline]
    pub unsafe fn resize(&self, __new_size: usize, __x: bool) {
        let current_size = self.size();
        if __new_size < current_size {
            self.m().__size = __new_size;
            return;
        }
        self.reserve(__new_size);
        fill_n(self.end_mut(), __new_size.wrapping_sub(current_size), __x.p());
        self.m().__size = __new_size;
    }
}

impl rt::Destroy for VectorBool {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorBool) { VectorBool::destroy(&*this) }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/copies/lib/vector.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
