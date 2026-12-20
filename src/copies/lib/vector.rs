//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/comparison.h, third_party/libc++/src/include/__vector/erase.h, third_party/libc++/src/include/__vector/layout.h, third_party/libc++/src/include/__vector/vector.h, third_party/libc++/src/include/__vector/vector_bool.h

use crate::imports::__libcpp_verbose_abort;
use crate::include::cppgc::heap_statistics::PageStatistics;
use crate::include::v8_context::Context;
use crate::include::v8_inspector::V8StackTraceId;
use crate::include::v8_persistent_handle::Global;
use crate::lib::algorithm::{
    __copy_n, __copy_n_ptr, __copy_n_ptr_2, __copy_n_str, __copy_ptr_3, __copy_ptr_8, copy_n_ptr, fill_n, fill_n_ptr,
    move_backward_ptr, move_backward_ptr_3, move_ptr_2, remove_if_4,
};
use crate::lib::bit_reference::{BitIteratorBool, __bit_const_reference, __bit_reference};
use crate::lib::compare::{CmpUnspecifiedParam, le_2};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{
    __wrap_iter, cmp, distance, distance_4, distance_tree_const_iterator, eq_wrap_iter_ptr, eq_wrap_iter_wrap_iter,
    move_iterator, next, sub_wrap_iter, sub_wrap_iter_ptr_wrap_iter,
};
use crate::lib::memory::{
    AllocatorString16PairDictionaryValue, AllocatorTraitsStringBasicString, AllocatorWorklistLocal,
    UniquePtrAssumptionsJournal, UniquePtrDictionaryValue, UniquePtrPersistentNode, UniquePtrRememberedSetUpdatingItem,
    UniquePtrStackMemory, UniquePtrTask, UniquePtrTraceBufferChunk, UniquePtrUpdatingItem,
    UniquePtrV8InspectorSessionInspectable, UniquePtrWasmCode, __allocate_at_least_ref, __temp_value, allocator,
    allocator_traits, pointer_traits,
};
use crate::lib::regex::sub_match;
use crate::lib::split_buffer::{
    SplitBufferSizeLayoutContextGlobalPairAllocator, SplitBufferSizeLayoutCoverageFunction,
    SplitBufferSizeLayoutEntryInfo, SplitBufferSizeLayoutHeapObjectTaggedUnorderedMapAllocator,
    SplitBufferSizeLayoutI8UniqueArrayAllocator, SplitBufferSizeLayoutLocale, SplitBufferSizeLayoutPageStatistics,
    SplitBufferSizeLayoutPatternData, SplitBufferSizeLayoutPatternItem, SplitBufferSizeLayoutPerClientSafepointData,
    SplitBufferSizeLayoutString16PairAllocator, SplitBufferSizeLayoutU32PairAllocatorCallTargetVector,
    SplitBufferSizeLayoutUnicodeString, SplitBufferSizeLayoutUnpublishedWasmCode, SplitBufferSizeLayoutUpdatingItem,
    SplitBufferSizeLayoutUtf8ExternalStreamingStreamChunk, SplitBufferSizeLayoutV8StackTraceId,
    SplitBufferSizeLayoutWorklistLocal, SplitBufferSsubMatch, SplitBufferString16, SplitBufferUsizeAllocator,
    SplitBufferWorklistLocal, __split_buffer, __split_buffer_2, __split_buffer_size_layout,
    __split_buffer_size_layout_2,
};
use crate::lib::stdexcept::__throw_length_error_2;
use crate::lib::string::basic_string;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::i18n::unicode::measunit::MeasureUnit;
use crate::lib::thread::thread;
use crate::lib::tree::{TreeConstIteratorI32, __tree_node_2};
use crate::lib::unordered_map::UnorderedMapMap;
use crate::lib::utility::{
    PairContextGlobalStr, PairU32CallTargetVector, PairU8SpanDomainDispatcher, PairU8SpanU8,
    __exception_guard_noexceptions, __is_pointer_in_range, __make_exception_guard, pair, swap_ref,
};
use crate::lib::variant::VariantTimedHistogramUpdate;
use crate::lib::vector::{
    VectorAccessorPairHandlePairAllocator, VectorAddressRegion, VectorAllocationProfileAllocation,
    VectorAllocationProfileSample, VectorAsyncCompileJob, VectorBackingStore, VectorBackingStore_2, VectorBasePage,
    VectorBasicBlockPtrAllocator, VectorBasicBlockPtrAllocator_2, VectorBreakLocationAllocator,
    VectorBreakLocationAllocator_2, VectorBuiltinLookupEntry, VectorCaseInfo, VectorCodeEntry,
    VectorCodeEntryAndPosition, VectorCompilationDependency, VectorConstructTransactionAddressRegion,
    VectorConstructTransactionAllocationProfileAllocation, VectorConstructTransactionAllocationProfileSample,
    VectorConstructTransactionBasePage, VectorConstructTransactionBasicBlock,
    VectorConstructTransactionBuiltinLookupEntry, VectorConstructTransactionCachedDebuggingCode,
    VectorConstructTransactionCanonicalTypeIndex, VectorConstructTransactionCaseInfo,
    VectorConstructTransactionCodeEntryAndPosition, VectorConstructTransactionCompilationDependency,
    VectorConstructTransactionContext, VectorConstructTransactionCoverageBlock,
    VectorConstructTransactionCpuProfileDeoptFrame, VectorConstructTransactionCsubMatch,
    VectorConstructTransactionDeoptimizationLiteral, VectorConstructTransactionDeserializationUnit,
    VectorConstructTransactionDisassemblyChunk, VectorConstructTransactionEntryValue,
    VectorConstructTransactionExternalReferenceKind, VectorConstructTransactionF32Allocator,
    VectorConstructTransactionF64Allocator, VectorConstructTransactionFlagAllocator,
    VectorConstructTransactionFnAllocator, VectorConstructTransactionFnPairAllocator,
    VectorConstructTransactionFunctionLiteral, VectorConstructTransactionGlobalHandlesNode,
    VectorConstructTransactionHeapGraphEdge, VectorConstructTransactionHeapObject,
    VectorConstructTransactionHistogramUpdate, VectorConstructTransactionI16Allocator,
    VectorConstructTransactionI32Allocator, VectorConstructTransactionI32PairAllocator,
    VectorConstructTransactionI8Allocator, VectorConstructTransactionI8UniqueArrayAllocator,
    VectorConstructTransactionICInfo, VectorConstructTransactionIsizeAllocator,
    VectorConstructTransactionJSDispatchHandle, VectorConstructTransactionJSMessageObject,
    VectorConstructTransactionLayoutDescription, VectorConstructTransactionLiftoffVarState,
    VectorConstructTransactionLineTick, VectorConstructTransactionMachineRepresentation,
    VectorConstructTransactionMeasureUnit, VectorConstructTransactionMessage,
    VectorConstructTransactionModuleLocalUncheckedAllocator, VectorConstructTransactionModuleTypeIndex,
    VectorConstructTransactionMutablePage, VectorConstructTransactionNameMap,
    VectorConstructTransactionNodePtrAllocator_2, VectorConstructTransactionNodePtrVectorAllocator,
    VectorConstructTransactionObjectDirectHandleUncheckedAllocator, VectorConstructTransactionObjectHandleAllocator,
    VectorConstructTransactionObjectStatsEntry, VectorConstructTransactionOpIndex,
    VectorConstructTransactionPatternItem, VectorConstructTransactionPatternMap,
    VectorConstructTransactionPinnedObjectEntry, VectorConstructTransactionPooledPage,
    VectorConstructTransactionPooledVirtualMemory, VectorConstructTransactionPropertyDescriptor,
    VectorConstructTransactionReadOnlyPage, VectorConstructTransactionRefTypeKind,
    VectorConstructTransactionRehashEntry, VectorConstructTransactionRehashEntry_2,
    VectorConstructTransactionSerializeEmbedderFieldsCallback, VectorConstructTransactionSourceTextModule,
    VectorConstructTransactionSsubMatch, VectorConstructTransactionStackFrame, VectorConstructTransactionStrAllocator,
    VectorConstructTransactionStrTupleAllocatorUsize, VectorConstructTransactionString16,
    VectorConstructTransactionStringAllocator, VectorConstructTransactionStringHandlePairAllocator,
    VectorConstructTransactionStringValueTypeTreeConstIteratorMapConstIteratorAllocatorOrderedStats,
    VectorConstructTransactionStringValueTypeTreeConstIteratorMapConstIteratorAllocatorPhaseStats,
    VectorConstructTransactionStringViewAllocator, VectorConstructTransactionSubgraphBaseVariable,
    VectorConstructTransactionSweepingState, VectorConstructTransactionTaggedImpl, VectorConstructTransactionTask,
    VectorConstructTransactionTraceBufferChunk, VectorConstructTransactionTracedNodeBlock,
    VectorConstructTransactionTranslatedFrameIterator, VectorConstructTransactionTypeAllocator,
    VectorConstructTransactionTypeDefinition, VectorConstructTransactionU16Allocator,
    VectorConstructTransactionU16VectorAllocator, VectorConstructTransactionU32Allocator,
    VectorConstructTransactionU32PairAllocatorU32, VectorConstructTransactionU8SpanPairAllocatorDomainDispatcher,
    VectorConstructTransactionU8SpanPairAllocatorMember, VectorConstructTransactionU8SpanPairAllocatorU8,
    VectorConstructTransactionU8VectorAllocator, VectorConstructTransactionUnicodeString,
    VectorConstructTransactionUnpublishedWasmCode, VectorConstructTransactionUsizePairAllocator,
    VectorConstructTransactionV8InspectorSessionInspectable, VectorConstructTransactionValueGlobalSharedPtrAllocator,
    VectorConstructTransactionValueLocalUncheckedAllocator, VectorConstructTransactionValueTypeAllocator,
    VectorConstructTransactionValueTypeVectorAllocator, VectorConstructTransactionVariableProxy,
    VectorConstructTransactionVoid, VectorConstructTransactionWasmCode, VectorConstructTransactionWasmCompilationUnit,
    VectorConstructTransactionWasmExport, VectorConstructTransactionWasmFunction, VectorConstructTransactionWasmMemory,
    VectorConstructTransactionWasmTagObject, VectorConstructTransactionWasmType,
    VectorConstructTransactionWellKnownImport, VectorConstructTransactionWireBytesRef,
    VectorContextGlobalPairAllocator, VectorContextTaggedAllocator, VectorCoverageBlock, VectorCoverageFunction,
    VectorCpuProfileDeoptFrame, VectorCpuProfileNode, VectorCsubMatch, VectorCustomSectionOffset,
    VectorCustomSpaceBase, VectorCustomSpaceIndex, VectorDebugSideTableEntry_2, VectorDebugSymbolsAllocator,
    VectorDeferredCodeInfo, VectorDeoptimizationLiteral, VectorDeserializationUnit,
    VectorDestroyVectorHeapObjectTaggedUnorderedMapAllocator, VectorDestroyVectorLocale,
    VectorDestroyVectorMeasureUnit, VectorDestroyVectorPatternData, VectorDestroyVectorPatternItem,
    VectorDestroyVectorPatternMap, VectorDestroyVectorThread, VectorDestroyVectorUnicodeString, VectorDomain,
    VectorDomain_2, VectorEdge, VectorElementOfImplCorpusTypeAllocator, VectorElementsKind, VectorEntryInfo,
    VectorEntryMirror, VectorEntryValue, VectorEvacuator, VectorExternalPointerRegistryEntry, VectorF32Allocator,
    VectorF64Allocator, VectorFastIterateArrayEntry, VectorFinalizeUnoptimizedCompilationData,
    VectorFlagPtrTupleAllocator, VectorFnAllocator, VectorFunctionLiteral, VectorGlobalHandlesNodePtrPairAllocator,
    VectorHeapObjectHandleAllocator, VectorHeapObjectTaggedAllocator, VectorHeapObjectTaggedTupleAllocator,
    VectorHeapObjectTaggedUnorderedMapAllocator, VectorHeapStatsUpdate, VectorHistogramUpdate, VectorI16Allocator,
    VectorI32Allocator, VectorI32PairAllocatorI32, VectorI32PairAllocatorLabel, VectorI32PairAllocatorString16,
    VectorI8Allocator, VectorI8ArrayUniquePtrAllocator, VectorI8PtrAllocator, VectorI8StateAllocator,
    VectorI8UniqueArrayAllocator, VectorI8VectorAllocator, VectorInternalPropertyMirror, VectorIsCompiledScope,
    VectorIsizeAllocator, VectorIsolate_2, VectorJSFunctionHandleAllocator, VectorJSTypedArray, VectorLargePage,
    VectorLayoutContextGlobalPairAllocator, VectorLayoutCoverageFunction, VectorLayoutCsubMatch,
    VectorLayoutDescription, VectorLayoutElementOfImplCorpusTypeAllocator, VectorLayoutEntryInfo,
    VectorLayoutHeapObjectTaggedUnorderedMapAllocator, VectorLayoutHistogramUpdate, VectorLayoutI32Allocator,
    VectorLayoutI8UniqueArrayAllocator, VectorLayoutLocale, VectorLayoutMeasureUnit, VectorLayoutNameMap,
    VectorLayoutPageStatistics, VectorLayoutPatternData, VectorLayoutPatternItem, VectorLayoutPatternMap,
    VectorLayoutPerClientSafepointData, VectorLayoutPersistentNode, VectorLayoutSpillSlotInfo, VectorLayoutSsubMatch,
    VectorLayoutStackMemory, VectorLayoutString16PairAllocator, VectorLayoutStringAllocator, VectorLayoutTask,
    VectorLayoutThread, VectorLayoutTraceBufferChunk, VectorLayoutU16Allocator,
    VectorLayoutU32PairAllocatorCallTargetVector, VectorLayoutU8SpanPairAllocatorDomainDispatcher,
    VectorLayoutU8SpanPairAllocatorU8, VectorLayoutU8VectorAllocator, VectorLayoutUnicodeString,
    VectorLayoutUnpublishedWasmCode, VectorLayoutUpdatingItem, VectorLayoutUtf8ExternalStreamingStreamChunk,
    VectorLayoutV8InspectorSessionInspectable, VectorLayoutV8StackTraceId, VectorLayoutValueTypeVectorAllocator,
    VectorLayoutWasmCompilationUnit, VectorLayoutWasmType, VectorLayoutWorklistLocal, VectorLineInfoT, VectorLineTick,
    VectorLocale, VectorLoopHeader, VectorMachineRepresentation, VectorMachineType,
    VectorMapUnionHandleTemplateHashMapEntryPtrAllocator, VectorMarkingItem, VectorMeasureUnit, VectorModuleTypeIndex,
    VectorMoveOperands, VectorMutablePage, VectorNameMap, VectorNativeContext, VectorNativeModuleSharedPtrAllocator,
    VectorNativeModuleSharedPtrPairAllocator, VectorNativeModuleWeakPtrAllocator, VectorNodePtrAllocator_2,
    VectorNormalPage_2, VectorNumberFormatSpan, VectorObjectGlobalAllocator, VectorOpIndex, VectorPageMemoryRegion,
    VectorPageStatistics, VectorParallelWorkItem, VectorPartAllocator, VectorPartVectorAllocator, VectorPatternData,
    VectorPatternItem, VectorPatternMap, VectorPerClientSafepointData, VectorPersistentNode, VectorPinnedObjectEntry,
    VectorPooledPage, VectorPooledVirtualMemory, VectorPosition, VectorPreFinalizer, VectorPrivateMember,
    VectorPrivatePropertyMirror, VectorProfileNodePtrAllocator, VectorPropertyDescriptorAllocator,
    VectorPropertyMirror, VectorPrototypeInfo, VectorRehashEntry, VectorRehashEntry_2, VectorSampler, VectorScavenger,
    VectorScopePtrAllocator_2, VectorScriptGlobalAllocator, VectorScriptHandleAllocator, VectorSearchMatch,
    VectorSearchMatch_2, VectorSegmentedTableSegment, VectorSegmentedTableSegment_2, VectorSegmentedTableSegment_3,
    VectorSegmentedTableSegment_4, VectorSerializeEmbedderFieldsCallback, VectorSharedFunctionInfoAndCount,
    VectorSharedFunctionInfoHandleAllocator, VectorSharedFunctionInfoHandlePairAllocator,
    VectorSharedFunctionInfoTaggedAllocator, VectorSnapshotData, VectorSourcePositionInfo, VectorSpillSlotInfo,
    VectorSsubMatch, VectorStackFrame, VectorStackMemory, VectorStackTraceDebugDetails, VectorStartupData,
    VectorStrAllocator, VectorStrTupleAllocatorUsize, VectorString16Allocator, VectorString16PairAllocator,
    VectorStringAllocator, VectorStringGlobalAllocator, VectorStringPairAllocatorF64,
    VectorStringValueTypeTreeConstIteratorMapConstIteratorAllocatorOrderedStats,
    VectorStringValueTypeTreeConstIteratorMapConstIteratorAllocatorPhaseStats, VectorStringViewAllocator,
    VectorSweepingState, VectorTask, VectorTaskRunner, VectorThread, VectorTraceBufferChunk,
    VectorTranslatedFrameIterator, VectorTrustedPointerRegistryEntry, VectorTurbofanCompilationJob,
    VectorTypeAllocator, VectorU16Allocator, VectorU16VectorAllocator, VectorU32Allocator,
    VectorU32PairAllocatorCallTargetVector, VectorU32PairAllocatorU32, VectorU32TupleAllocatorU32,
    VectorU8SpanPairAllocatorDomainDispatcher, VectorU8SpanPairAllocatorU8, VectorU8VectorAllocator,
    VectorUnicodeString, VectorUnpublishedWasmCode, VectorUpdatingItem, VectorUsizePairAllocatorNormalPage,
    VectorUsizePairAllocatorU32, VectorUsizePairAllocatorUsize, VectorUtf8ExternalStreamingStreamChunk,
    VectorV8DebuggerScriptSharedPtrAllocator, VectorV8DebuggerScriptUniquePtrAllocator,
    VectorV8InspectorSessionInspectable, VectorV8StackFrame, VectorV8StackTraceId, VectorV8URLBreakpoint,
    VectorValueLocalAllocator, VectorValueTypeAllocator, VectorValueTypeVectorAllocator, VectorVariablePtrAllocator_2,
    VectorVariablePtrPairAllocator, VectorVirtualObject_2, VectorVoidPtrPairAllocator, VectorWasmCodePtrAllocator,
    VectorWasmCompilationResult, VectorWasmCompilationUnit, VectorWasmExport, VectorWasmFunctionBuilder,
    VectorWasmInitExpr, VectorWasmType, VectorWeakArrayList, VectorWeakScriptHandle, VectorWellKnownImport,
    VectorWorklistLocal, __vector_layout_2, vector_2,
};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::unique_array::UniqueArray;
use crate::src::copies::base::small_vector::INLINE_SIZE_4;
use crate::src::copies::lib::algorithm::{
    __copy_n_u8_vector_ptr, __copy_n_wasm_compilation_unit, __copy_u8_vector_ptr, equal_string, move_backward,
    move_persistent_node, remove_if_large_page, remove_if_pooled_page, remove_string16,
};
use crate::src::copies::lib::memory::{
    __uninitialized_allocator_copy_u16, __uninitialized_allocator_copy_u8,
    __uninitialized_allocator_copy_unicode_string, __uninitialized_allocator_copy_wasm_compilation_unit,
};
use crate::src::debug::debug_coverage::CoverageFunction;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::base::worklist::{Worklist, WorklistLocal};
use crate::src::heap::heap::StrongRootAllocatorUsize;
use crate::src::heap::large_page::LargePage;
use crate::src::heap::memory_pool::{LargePagePoolImplAddClosure, LargePagePoolImplReleaseUpToClosure, PooledPage};
use crate::src::heap::safepoint::PerClientSafepointData;
use crate::src::inspector::string_16::String16;
use crate::src::maglev::maglev_regalloc::SpillSlotInfo;
use crate::src::objects::js_date_time_format::{PatternData, PatternItem, PatternMap};
use crate::src::objects::tagged::TaggedHeapObject;
use crate::src::parsing::scanner_character_streams::{StreamPosition, Utf8ExternalStreamingStreamChunk};
use crate::src::profiler::heap_snapshot_generator::EntryInfo;
use crate::src::wasm::function_compiler::WasmCompilationUnit;
use crate::src::wasm::wasm_code_manager::{UnpublishedWasmCode, WasmCode};
use crate::src::wasm::wasm_engine::{GetOrCreateScriptClosure, WeakScriptHandle};
use crate::src::wasm::wasm_module::{AdaptiveMap, CallTarget, WireBytesRef};

#[inline]
pub unsafe fn eq(__x: *const VectorStringAllocator, __y: *const VectorStringAllocator) -> bool {
    let sz = VectorStringAllocator::size(__x);
    sz == VectorStringAllocator::size(__y)
        && equal_string(
            VectorStringAllocator::begin_const(__x),
            VectorStringAllocator::end_const(__x),
            VectorStringAllocator::begin_const(__y),
        )
}

#[inline]
pub unsafe fn erase(__c: *mut VectorString16Allocator, __v: *const String16) -> usize {
    let old_size = VectorString16Allocator::size(__c);
    VectorString16Allocator::erase_wrap_iter_ptr___wrap_iter(
        __c,
        __wrap_iter::<*const String16>::from_ptr(remove_string16(
            VectorString16Allocator::begin(__c),
            VectorString16Allocator::end(__c),
            __v,
        )),
        __wrap_iter::<*const String16>::from_ptr(VectorString16Allocator::end(__c)),
    );
    old_size.wrapping_sub(VectorString16Allocator::size(__c))
}

#[inline]
pub unsafe fn erase_if_large_page(__c: *mut VectorLargePage, __pred: LargePagePoolImplAddClosure) -> usize {
    let old_size = VectorLargePage::size(__c);
    VectorLargePage::erase_wrap_iter(
        __c,
        __wrap_iter::<*const *mut LargePage>::from_ptr(remove_if_large_page(
            VectorLargePage::begin(__c),
            VectorLargePage::end(__c),
            __pred,
        )),
        __wrap_iter::<*const *mut LargePage>::from_ptr(VectorLargePage::end(__c)),
    );
    old_size.wrapping_sub(VectorLargePage::size(__c))
}

#[inline]
pub unsafe fn erase_if_pooled_page(__c: *mut VectorPooledPage, __pred: LargePagePoolImplReleaseUpToClosure) -> usize {
    let old_size = VectorPooledPage::size(__c);
    VectorPooledPage::erase_wrap_iter_ptr___wrap_iter(
        __c,
        __wrap_iter::<*const PooledPage>::from_ptr(remove_if_pooled_page(
            VectorPooledPage::begin(__c),
            VectorPooledPage::end(__c),
            __pred,
        )),
        __wrap_iter::<*const PooledPage>::from_ptr(VectorPooledPage::end(__c)),
    );
    old_size.wrapping_sub(VectorPooledPage::size(__c))
}

#[inline]
pub unsafe fn erase_if_weak_script_handle(__c: *mut VectorWeakScriptHandle, __pred: GetOrCreateScriptClosure) -> usize {
    let old_size = VectorWeakScriptHandle::size(__c);
    VectorWeakScriptHandle::erase_wrap_iter_ptr___wrap_iter(
        __c,
        __wrap_iter::<*const WeakScriptHandle>::from_ptr(remove_if_4::<WeakScriptHandle, GetOrCreateScriptClosure>(
            VectorWeakScriptHandle::begin(__c),
            VectorWeakScriptHandle::end(__c),
            __pred,
        )),
        __wrap_iter::<*const WeakScriptHandle>::from_ptr(VectorWeakScriptHandle::end(__c)),
    );
    old_size.wrapping_sub(VectorWeakScriptHandle::size(__c))
}

impl VectorLayoutLocale {
    #[inline]
    pub unsafe fn __relocate_locale(this: *mut Self, __buffer: *mut __split_buffer<Locale>) {
        SplitBufferSizeLayoutLocale::__relocate_locale(
            __buffer as *mut SplitBufferSizeLayoutLocale,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }
}

impl VectorLayoutUnicodeString {
    #[inline]
    pub unsafe fn __relocate_unicode_string(this: *mut Self, __buffer: *mut __split_buffer<UnicodeString>) {
        SplitBufferSizeLayoutUnicodeString::__relocate_unicode_string(
            __buffer as *mut SplitBufferSizeLayoutUnicodeString,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }
}

impl VectorLayoutContextGlobalPairAllocator {
    #[inline]
    pub unsafe fn __relocate_context(this: *mut Self, __buffer: *mut __split_buffer<PairContextGlobalStr>) {
        SplitBufferSizeLayoutContextGlobalPairAllocator::__relocate_context(
            __buffer as *mut SplitBufferSizeLayoutContextGlobalPairAllocator,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }
}

impl VectorLayoutString16PairAllocator {
    #[inline]
    pub unsafe fn __relocate_string16(this: *mut Self, __buffer: *mut SplitBufferString16) {
        SplitBufferSizeLayoutString16PairAllocator::__relocate_string16(
            __buffer as *mut SplitBufferSizeLayoutString16PairAllocator,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }
}

impl VectorLayoutHeapObjectTaggedUnorderedMapAllocator {
    #[inline]
    pub unsafe fn __relocate_heap_object(this: *mut Self, __buffer: *mut __split_buffer<UnorderedMapMap>) {
        SplitBufferSizeLayoutHeapObjectTaggedUnorderedMapAllocator::__relocate_heap_object(
            __buffer as *mut SplitBufferSizeLayoutHeapObjectTaggedUnorderedMapAllocator,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }
}

impl VectorLayoutI8UniqueArrayAllocator {
    #[inline]
    pub unsafe fn __relocate_i8(this: *mut Self, __buffer: *mut __split_buffer<UniqueArray<i8>>) {
        SplitBufferSizeLayoutI8UniqueArrayAllocator::__relocate_i8(
            __buffer as *mut SplitBufferSizeLayoutI8UniqueArrayAllocator,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }
}

impl VectorLayoutPatternData {
    #[inline]
    pub unsafe fn __relocate_pattern_data(this: *mut Self, __buffer: *mut __split_buffer<PatternData>) {
        SplitBufferSizeLayoutPatternData::__relocate_pattern_data(
            __buffer as *mut SplitBufferSizeLayoutPatternData,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }
}

impl VectorLayoutPatternItem {
    #[inline]
    pub unsafe fn __relocate_pattern_item(this: *mut Self, __buffer: *mut __split_buffer<PatternItem>) {
        SplitBufferSizeLayoutPatternItem::__relocate_pattern_item(
            __buffer as *mut SplitBufferSizeLayoutPatternItem,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }
}

impl __vector_layout_2<usize, StrongRootAllocatorUsize> {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size == 0 }
}

impl VectorDestroyVectorLocale {
    #[inline]
    pub unsafe fn call_locale(this: *mut Self) {
        if !VectorLayoutLocale::__begin_ptr(&raw mut (*(*this).__vec).__layout).is_null() {
            VectorLocale::clear_locale((*this).__vec);
            allocator_traits::<allocator<Locale>>::deallocate::<Locale>(
                VectorLayoutLocale::__alloc(&raw mut (*(*this).__vec).__layout),
                VectorLayoutLocale::__begin_ptr(&raw mut (*(*this).__vec).__layout),
                VectorLocale::capacity((*this).__vec),
            );
        }
    }
}

impl VectorDestroyVectorMeasureUnit {
    #[inline]
    pub unsafe fn call_measure_unit(this: *mut Self) {
        if !VectorLayoutMeasureUnit::__begin_ptr(&raw mut (*(*this).__vec).__layout).is_null() {
            VectorMeasureUnit::clear_measure_unit((*this).__vec);
            allocator_traits::<allocator<MeasureUnit>>::deallocate::<MeasureUnit>(
                VectorLayoutMeasureUnit::__alloc(&raw mut (*(*this).__vec).__layout),
                VectorLayoutMeasureUnit::__begin_ptr(&raw mut (*(*this).__vec).__layout),
                VectorMeasureUnit::capacity((*this).__vec),
            );
        }
    }
}

impl VectorDestroyVectorUnicodeString {
    #[inline]
    pub unsafe fn call_unicode_string(this: *mut Self) {
        if !VectorLayoutUnicodeString::__begin_ptr(&raw mut (*(*this).__vec).__layout).is_null() {
            VectorUnicodeString::clear_unicode_string((*this).__vec);
            allocator_traits::<allocator<UnicodeString>>::deallocate::<UnicodeString>(
                VectorLayoutUnicodeString::__alloc(&raw mut (*(*this).__vec).__layout),
                VectorLayoutUnicodeString::__begin_ptr(&raw mut (*(*this).__vec).__layout),
                VectorUnicodeString::capacity((*this).__vec),
            );
        }
    }
}

impl VectorDestroyVectorThread {
    #[inline]
    pub unsafe fn call_thread(this: *mut Self) {
        if !VectorLayoutThread::__begin_ptr(&raw mut (*(*this).__vec).__layout).is_null() {
            VectorThread::clear_thread((*this).__vec);
            allocator_traits::<allocator<thread>>::deallocate::<thread>(
                VectorLayoutThread::__alloc(&raw mut (*(*this).__vec).__layout),
                VectorLayoutThread::__begin_ptr(&raw mut (*(*this).__vec).__layout),
                VectorThread::capacity((*this).__vec),
            );
        }
    }
}

impl VectorDestroyVectorHeapObjectTaggedUnorderedMapAllocator {
    #[inline]
    pub unsafe fn call_heap_object(this: *mut Self) {
        if !VectorLayoutHeapObjectTaggedUnorderedMapAllocator::__begin_ptr(&raw mut (*(*this).__vec).__layout).is_null()
        {
            VectorHeapObjectTaggedUnorderedMapAllocator::clear_heap_object((*this).__vec);
            allocator_traits::<allocator<UnorderedMapMap>>::deallocate::<UnorderedMapMap>(
                VectorLayoutHeapObjectTaggedUnorderedMapAllocator::__alloc(&raw mut (*(*this).__vec).__layout),
                VectorLayoutHeapObjectTaggedUnorderedMapAllocator::__begin_ptr(&raw mut (*(*this).__vec).__layout),
                VectorHeapObjectTaggedUnorderedMapAllocator::capacity((*this).__vec),
            );
        }
    }
}

impl VectorDestroyVectorPatternData {
    #[inline]
    pub unsafe fn call_pattern_data(this: *mut Self) {
        if !VectorLayoutPatternData::__begin_ptr(&raw mut (*(*this).__vec).__layout).is_null() {
            VectorPatternData::clear_pattern_data((*this).__vec);
            allocator_traits::<allocator<PatternData>>::deallocate::<PatternData>(
                VectorLayoutPatternData::__alloc(&raw mut (*(*this).__vec).__layout),
                VectorLayoutPatternData::__begin_ptr(&raw mut (*(*this).__vec).__layout),
                VectorPatternData::capacity((*this).__vec),
            );
        }
    }
}

impl VectorDestroyVectorPatternItem {
    #[inline]
    pub unsafe fn call_pattern_item(this: *mut Self) {
        if !VectorLayoutPatternItem::__begin_ptr(&raw mut (*(*this).__vec).__layout).is_null() {
            VectorPatternItem::clear_pattern_item((*this).__vec);
            allocator_traits::<allocator<PatternItem>>::deallocate::<PatternItem>(
                VectorLayoutPatternItem::__alloc(&raw mut (*(*this).__vec).__layout),
                VectorLayoutPatternItem::__begin_ptr(&raw mut (*(*this).__vec).__layout),
                VectorPatternItem::capacity((*this).__vec),
            );
        }
    }
}

impl VectorDestroyVectorPatternMap {
    #[inline]
    pub unsafe fn call_pattern_map(this: *mut Self) {
        if !VectorLayoutPatternMap::__begin_ptr(&raw mut (*(*this).__vec).__layout).is_null() {
            VectorPatternMap::clear_pattern_map((*this).__vec);
            allocator_traits::<allocator<PatternMap>>::deallocate::<PatternMap>(
                VectorLayoutPatternMap::__alloc(&raw mut (*(*this).__vec).__layout),
                VectorLayoutPatternMap::__begin_ptr(&raw mut (*(*this).__vec).__layout),
                VectorPatternMap::capacity((*this).__vec),
            );
        }
    }
}

impl rt::Destroy for VectorConstructTransactionRehashEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionRehashEntry) {
        VectorConstructTransactionRehashEntry::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionRehashEntry_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionRehashEntry_2) {
        VectorConstructTransactionRehashEntry_2::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionI8Allocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI8Allocator) {
        VectorConstructTransactionI8Allocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionU16Allocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU16Allocator) {
        VectorConstructTransactionU16Allocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionStrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStrAllocator) {
        VectorConstructTransactionStrAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionCompilationDependency {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCompilationDependency) {
        VectorConstructTransactionCompilationDependency::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionObjectStatsEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionObjectStatsEntry) {
        VectorConstructTransactionObjectStatsEntry::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionSweepingState {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionSweepingState) {
        VectorConstructTransactionSweepingState::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionBasePage {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionBasePage) {
        VectorConstructTransactionBasePage::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionF64Allocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionF64Allocator) {
        VectorConstructTransactionF64Allocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionF32Allocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionF32Allocator) {
        VectorConstructTransactionF32Allocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionMeasureUnit {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionMeasureUnit) {
        VectorConstructTransactionMeasureUnit::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionUnicodeString {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionUnicodeString) {
        VectorConstructTransactionUnicodeString::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionI32Allocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI32Allocator) {
        VectorConstructTransactionI32Allocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionIsizeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionIsizeAllocator) {
        VectorConstructTransactionIsizeAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionWasmType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionWasmType) {
        VectorConstructTransactionWasmType::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionI16Allocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI16Allocator) {
        VectorConstructTransactionI16Allocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionStringValueTypeTreeConstIteratorMapConstIteratorAllocatorOrderedStats {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut VectorConstructTransactionStringValueTypeTreeConstIteratorMapConstIteratorAllocatorOrderedStats,
    ) {
        VectorConstructTransactionStringValueTypeTreeConstIteratorMapConstIteratorAllocatorOrderedStats::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionStringValueTypeTreeConstIteratorMapConstIteratorAllocatorPhaseStats {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut VectorConstructTransactionStringValueTypeTreeConstIteratorMapConstIteratorAllocatorPhaseStats,
    ) {
        VectorConstructTransactionStringValueTypeTreeConstIteratorMapConstIteratorAllocatorPhaseStats::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionCsubMatch {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCsubMatch) {
        VectorConstructTransactionCsubMatch::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionI32PairAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI32PairAllocator) {
        VectorConstructTransactionI32PairAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionU8SpanPairAllocatorU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU8SpanPairAllocatorU8) {
        VectorConstructTransactionU8SpanPairAllocatorU8::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionU8SpanPairAllocatorDomainDispatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU8SpanPairAllocatorDomainDispatcher) {
        VectorConstructTransactionU8SpanPairAllocatorDomainDispatcher::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionU8SpanPairAllocatorMember {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU8SpanPairAllocatorMember) {
        VectorConstructTransactionU8SpanPairAllocatorMember::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionU32PairAllocatorU32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU32PairAllocatorU32) {
        VectorConstructTransactionU32PairAllocatorU32::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionUsizePairAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionUsizePairAllocator) {
        VectorConstructTransactionUsizePairAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionStringHandlePairAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringHandlePairAllocator) {
        VectorConstructTransactionStringHandlePairAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionVariableProxy {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionVariableProxy) {
        VectorConstructTransactionVariableProxy::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionFnPairAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionFnPairAllocator) {
        VectorConstructTransactionFnPairAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionValueGlobalSharedPtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionValueGlobalSharedPtrAllocator) {
        VectorConstructTransactionValueGlobalSharedPtrAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionStackFrame {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStackFrame) {
        VectorConstructTransactionStackFrame::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionSsubMatch {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionSsubMatch) {
        VectorConstructTransactionSsubMatch::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionStringViewAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringViewAllocator) {
        VectorConstructTransactionStringViewAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionStrTupleAllocatorUsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStrTupleAllocatorUsize) {
        VectorConstructTransactionStrTupleAllocatorUsize::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTask) { VectorConstructTransactionTask::destroy(this) }
}

impl rt::Destroy for VectorConstructTransactionTraceBufferChunk {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTraceBufferChunk) {
        VectorConstructTransactionTraceBufferChunk::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionV8InspectorSessionInspectable {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionV8InspectorSessionInspectable) {
        VectorConstructTransactionV8InspectorSessionInspectable::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionHistogramUpdate {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionHistogramUpdate) {
        VectorConstructTransactionHistogramUpdate::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionU8VectorAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU8VectorAllocator) {
        VectorConstructTransactionU8VectorAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionU16VectorAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU16VectorAllocator) {
        VectorConstructTransactionU16VectorAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionNodePtrVectorAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionNodePtrVectorAllocator) {
        VectorConstructTransactionNodePtrVectorAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionValueTypeVectorAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionValueTypeVectorAllocator) {
        VectorConstructTransactionValueTypeVectorAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionU32Allocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU32Allocator) {
        VectorConstructTransactionU32Allocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionAllocationProfileAllocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionAllocationProfileAllocation) {
        VectorConstructTransactionAllocationProfileAllocation::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionAllocationProfileSample {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionAllocationProfileSample) {
        VectorConstructTransactionAllocationProfileSample::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionCpuProfileDeoptFrame {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCpuProfileDeoptFrame) {
        VectorConstructTransactionCpuProfileDeoptFrame::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionLineTick {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionLineTick) {
        VectorConstructTransactionLineTick::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionAddressRegion {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionAddressRegion) {
        VectorConstructTransactionAddressRegion::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionExternalReferenceKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionExternalReferenceKind) {
        VectorConstructTransactionExternalReferenceKind::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionOpIndex {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionOpIndex) { VectorConstructTransactionOpIndex::destroy(this) }
}

impl rt::Destroy for VectorConstructTransactionJSDispatchHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionJSDispatchHandle) {
        VectorConstructTransactionJSDispatchHandle::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionI8UniqueArrayAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI8UniqueArrayAllocator) {
        VectorConstructTransactionI8UniqueArrayAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionPatternItem {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionPatternItem) {
        VectorConstructTransactionPatternItem::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionPatternMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionPatternMap) {
        VectorConstructTransactionPatternMap::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionCodeEntryAndPosition {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCodeEntryAndPosition) {
        VectorConstructTransactionCodeEntryAndPosition::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionCoverageBlock {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCoverageBlock) {
        VectorConstructTransactionCoverageBlock::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionDeoptimizationLiteral {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionDeoptimizationLiteral) {
        VectorConstructTransactionDeoptimizationLiteral::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionJSMessageObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionJSMessageObject) {
        VectorConstructTransactionJSMessageObject::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionObjectDirectHandleUncheckedAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionObjectDirectHandleUncheckedAllocator) {
        VectorConstructTransactionObjectDirectHandleUncheckedAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionSourceTextModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionSourceTextModule) {
        VectorConstructTransactionSourceTextModule::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionWasmTagObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionWasmTagObject) {
        VectorConstructTransactionWasmTagObject::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionBuiltinLookupEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionBuiltinLookupEntry) {
        VectorConstructTransactionBuiltinLookupEntry::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionLayoutDescription {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionLayoutDescription) {
        VectorConstructTransactionLayoutDescription::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionFlagAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionFlagAllocator) {
        VectorConstructTransactionFlagAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionFunctionLiteral {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionFunctionLiteral) {
        VectorConstructTransactionFunctionLiteral::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionGlobalHandlesNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionGlobalHandlesNode) {
        VectorConstructTransactionGlobalHandlesNode::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionObjectHandleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionObjectHandleAllocator) {
        VectorConstructTransactionObjectHandleAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionHeapGraphEdge {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionHeapGraphEdge) {
        VectorConstructTransactionHeapGraphEdge::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionICInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionICInfo) { VectorConstructTransactionICInfo::destroy(this) }
}

impl rt::Destroy for VectorConstructTransactionMessage {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionMessage) { VectorConstructTransactionMessage::destroy(this) }
}

impl rt::Destroy for VectorConstructTransactionModuleLocalUncheckedAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionModuleLocalUncheckedAllocator) {
        VectorConstructTransactionModuleLocalUncheckedAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionValueLocalUncheckedAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionValueLocalUncheckedAllocator) {
        VectorConstructTransactionValueLocalUncheckedAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionMachineRepresentation {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionMachineRepresentation) {
        VectorConstructTransactionMachineRepresentation::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionPooledVirtualMemory {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionPooledVirtualMemory) {
        VectorConstructTransactionPooledVirtualMemory::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionMutablePage {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionMutablePage) {
        VectorConstructTransactionMutablePage::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionPinnedObjectEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionPinnedObjectEntry) {
        VectorConstructTransactionPinnedObjectEntry::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionPooledPage {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionPooledPage) {
        VectorConstructTransactionPooledPage::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionPropertyDescriptor {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionPropertyDescriptor) {
        VectorConstructTransactionPropertyDescriptor::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionReadOnlyPage {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionReadOnlyPage) {
        VectorConstructTransactionReadOnlyPage::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionSerializeEmbedderFieldsCallback {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionSerializeEmbedderFieldsCallback) {
        VectorConstructTransactionSerializeEmbedderFieldsCallback::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionContext) { VectorConstructTransactionContext::destroy(this) }
}

impl rt::Destroy for VectorConstructTransactionHeapObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionHeapObject) {
        VectorConstructTransactionHeapObject::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionTaggedImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTaggedImpl) {
        VectorConstructTransactionTaggedImpl::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionTracedNodeBlock {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTracedNodeBlock) {
        VectorConstructTransactionTracedNodeBlock::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionTranslatedFrameIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTranslatedFrameIterator) {
        VectorConstructTransactionTranslatedFrameIterator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionCaseInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCaseInfo) {
        VectorConstructTransactionCaseInfo::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionNodePtrAllocator_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionNodePtrAllocator_2) {
        VectorConstructTransactionNodePtrAllocator_2::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionTypeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTypeAllocator) {
        VectorConstructTransactionTypeAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionBasicBlock {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionBasicBlock) {
        VectorConstructTransactionBasicBlock::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionSubgraphBaseVariable {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionSubgraphBaseVariable) {
        VectorConstructTransactionSubgraphBaseVariable::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionNameMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionNameMap) { VectorConstructTransactionNameMap::destroy(this) }
}

impl rt::Destroy for VectorConstructTransactionCanonicalTypeIndex {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCanonicalTypeIndex) {
        VectorConstructTransactionCanonicalTypeIndex::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionCachedDebuggingCode {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCachedDebuggingCode) {
        VectorConstructTransactionCachedDebuggingCode::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionEntryValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionEntryValue) {
        VectorConstructTransactionEntryValue::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionDeserializationUnit {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionDeserializationUnit) {
        VectorConstructTransactionDeserializationUnit::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionLiftoffVarState {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionLiftoffVarState) {
        VectorConstructTransactionLiftoffVarState::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionModuleTypeIndex {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionModuleTypeIndex) {
        VectorConstructTransactionModuleTypeIndex::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionRefTypeKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionRefTypeKind) {
        VectorConstructTransactionRefTypeKind::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionTypeDefinition {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTypeDefinition) {
        VectorConstructTransactionTypeDefinition::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionUnpublishedWasmCode {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionUnpublishedWasmCode) {
        VectorConstructTransactionUnpublishedWasmCode::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionValueTypeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionValueTypeAllocator) {
        VectorConstructTransactionValueTypeAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionWasmCode {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionWasmCode) {
        VectorConstructTransactionWasmCode::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionWasmCompilationUnit {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionWasmCompilationUnit) {
        VectorConstructTransactionWasmCompilationUnit::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionWasmExport {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionWasmExport) {
        VectorConstructTransactionWasmExport::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionWasmFunction {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionWasmFunction) {
        VectorConstructTransactionWasmFunction::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionWasmMemory {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionWasmMemory) {
        VectorConstructTransactionWasmMemory::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionWellKnownImport {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionWellKnownImport) {
        VectorConstructTransactionWellKnownImport::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionWireBytesRef {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionWireBytesRef) {
        VectorConstructTransactionWireBytesRef::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionDisassemblyChunk {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionDisassemblyChunk) {
        VectorConstructTransactionDisassemblyChunk::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionString16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionString16) {
        VectorConstructTransactionString16::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionFnAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionFnAllocator) {
        VectorConstructTransactionFnAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionVoid {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionVoid) { VectorConstructTransactionVoid::destroy(this) }
}

impl vector_2<usize, StrongRootAllocatorUsize> {
    #[inline]
    pub unsafe fn new(__a: StrongRootAllocatorUsize) -> Self {
        Self { __layout: __vector_layout_2::<usize, StrongRootAllocatorUsize>::new(__a) }
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __vector_layout_2::<usize, StrongRootAllocatorUsize>::__empty(&raw const (*this).__layout)
    }

    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut usize {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).index(-1)
    }

    #[inline]
    pub unsafe fn push_back_usize(this: *mut Self, __x: *mut usize) { Self::emplace_back_usize(this, __x); }

    #[inline]
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(!Self::empty(this), __libcpp_verbose_abort(c"%s".as_ptr(), c"vector.h:504: libc++ Hardening assertion !empty() failed: vector::pop_back called on an empty vector\n".as_ptr()));
        __vector_layout_2::<usize, StrongRootAllocatorUsize>::__change_size(&raw mut (*this).__layout, -1);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_usize(this: *mut Self, __args: *mut usize) -> *mut usize {
        rt::object!(
            v = __split_buffer_2::<usize, StrongRootAllocatorUsize>::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout_2::<usize, StrongRootAllocatorUsize>::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_2::<usize, StrongRootAllocatorUsize>::end(
            v as *mut __split_buffer_size_layout_2<usize, StrongRootAllocatorUsize>,
        );
        allocator_traits::<StrongRootAllocatorUsize>::construct_ref_3::<*mut StrongRootAllocatorUsize, usize>(
            __vector_layout_2::<usize, StrongRootAllocatorUsize>::__alloc(&raw mut (*this).__layout),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_2::<usize, StrongRootAllocatorUsize>::__set_sentinel(
            v as *mut __split_buffer_size_layout_2<usize, StrongRootAllocatorUsize>,
            end,
        );
        __vector_layout_2::<usize, StrongRootAllocatorUsize>::__relocate(&raw mut (*this).__layout, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_usize(this: *mut Self, __args: *mut usize) -> *mut usize {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<StrongRootAllocatorUsize>::construct_ref_3::<*mut StrongRootAllocatorUsize, usize>(
                __vector_layout_2::<usize, StrongRootAllocatorUsize>::__alloc(&raw mut (*this).__layout),
                __vector_layout_2::<usize, StrongRootAllocatorUsize>::__end_ptr(&raw mut (*this).__layout),
                *__args,
            );
            __vector_layout_2::<usize, StrongRootAllocatorUsize>::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_usize(this, __args);
        }
        __vector_layout_2::<usize, StrongRootAllocatorUsize>::__end_ptr(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorI32Allocator {
    #[inline]
    pub unsafe fn construct_with_first_first_i32(
        this: *mut Self,
        __first: TreeConstIteratorI32,
        __last: TreeConstIteratorI32,
    ) {
        (*this).__layout = VectorLayoutI32Allocator::new();
        let n = distance_tree_const_iterator::<i32, __tree_node_2<i32>>(__first, __last) as usize;
        Self::__init_with_size::<TreeConstIteratorI32, TreeConstIteratorI32, ()>(this, __first, __last, n);
    }
}

impl VectorLocale {
    #[inline]
    pub unsafe fn destroy_locale(this: *mut Self) {
        VectorDestroyVectorLocale::call_locale(&mut VectorDestroyVectorLocale::new(this));
    }

    ///
    /// [vector.modifiers], modifiers
    ///
    #[inline]
    pub unsafe fn push_back_locale(this: *mut Self, __x: *const Locale) { Self::emplace_back_locale(this, __x); }

    #[inline]
    pub unsafe fn clear_locale(this: *mut Self) {
        Self::__base_destruct_at_end_locale(this, VectorLayoutLocale::__begin_ptr(&raw mut (*this).__layout));
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_locale(this: *mut Self, __new_last: *mut Locale) {
        let mut soon_to_be_end = VectorLayoutLocale::__end_ptr(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<Locale>>::destroy_locale(
                *VectorLayoutLocale::__alloc(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        VectorLayoutLocale::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_locale(this: *mut Self, __args: *const Locale) -> *mut Locale {
        rt::object!(
            v = __split_buffer::<Locale>::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutLocale::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutLocale::end(v as *mut SplitBufferSizeLayoutLocale);
        allocator_traits::<allocator<Locale>>::construct_locale_locale(
            *VectorLayoutLocale::__alloc(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutLocale::__set_sentinel(v as *mut SplitBufferSizeLayoutLocale, end);
        VectorLayoutLocale::__relocate_locale(&raw mut (*this).__layout, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_locale(this: *mut Self, __args: *const Locale) -> *mut Locale {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<Locale>>::construct_locale_locale(
                *VectorLayoutLocale::__alloc(&raw mut (*this).__layout),
                VectorLayoutLocale::__end_ptr(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutLocale::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_locale(this, __args);
        }
        VectorLayoutLocale::__end_ptr(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorMeasureUnit {
    #[inline]
    pub unsafe fn destroy_measure_unit(this: *mut Self) {
        VectorDestroyVectorMeasureUnit::call_measure_unit(&mut VectorDestroyVectorMeasureUnit::new(this));
    }

    #[inline]
    pub unsafe fn clear_measure_unit(this: *mut Self) {
        Self::__base_destruct_at_end_measure_unit(
            this,
            VectorLayoutMeasureUnit::__begin_ptr(&raw mut (*this).__layout),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_measure_unit(this: *mut Self, __new_last: *mut MeasureUnit) {
        let mut soon_to_be_end = VectorLayoutMeasureUnit::__end_ptr(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<MeasureUnit>>::destroy_measure_unit(
                *VectorLayoutMeasureUnit::__alloc(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        VectorLayoutMeasureUnit::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }
}

impl VectorUnicodeString {
    #[inline]
    pub unsafe fn destroy_unicode_string(this: *mut Self) {
        VectorDestroyVectorUnicodeString::call_unicode_string(&mut VectorDestroyVectorUnicodeString::new(this));
    }

    #[inline]
    pub unsafe fn construct_copy_unicode_string(this: *mut Self, __x: *const Self) {
        (*this).__layout = VectorLayoutUnicodeString::with_a_allocator(
            allocator_traits::<allocator<UnicodeString>>::select_on_container_copy_construction(
                *VectorLayoutUnicodeString::__alloc_const(&raw const (*__x).__layout),
            ),
        );
        Self::__init_with_size_unicode_string(
            this,
            VectorLayoutUnicodeString::__begin_ptr_const(&raw const (*__x).__layout),
            VectorLayoutUnicodeString::__end_ptr_const(&raw const (*__x).__layout),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn push_back_unicode_string(this: *mut Self, __x: *const UnicodeString) {
        Self::emplace_back_unicode_string_unicode_string(this, __x);
    }

    #[inline]
    pub unsafe fn push_back_move_unicode_string(this: *mut Self, __x: *mut UnicodeString) {
        Self::emplace_back_unicode_string_unicode_string_move(this, __x);
    }

    #[inline]
    pub unsafe fn clear_unicode_string(this: *mut Self) {
        Self::__base_destruct_at_end_unicode_string(
            this,
            VectorLayoutUnicodeString::__begin_ptr(&raw mut (*this).__layout),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_unicode_string(
        this: *mut Self,
        __first: *const UnicodeString,
        __last: *const UnicodeString,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<VectorDestroyVectorUnicodeString>);
        __make_exception_guard::<
            __exception_guard_noexceptions<VectorDestroyVectorUnicodeString>,
            VectorDestroyVectorUnicodeString,
        >(&raw mut guard, VectorDestroyVectorUnicodeString::new(this));
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_first_unicode_string(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<VectorDestroyVectorUnicodeString>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unicode_string(this: *mut Self, __new_last: *mut UnicodeString) {
        let mut soon_to_be_end = VectorLayoutUnicodeString::__end_ptr(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<UnicodeString>>::destroy_unicode_string(
                *VectorLayoutUnicodeString::__alloc(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        VectorLayoutUnicodeString::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_first_unicode_string(
        this: *mut Self,
        __first: *const UnicodeString,
        __last: *const UnicodeString,
        __n: usize,
    ) {
        rt::scoped!(
            VectorConstructTransactionUnicodeString,
            tx = VectorConstructTransactionUnicodeString::new(this, __n)
        );
        tx.__pos = __uninitialized_allocator_copy_unicode_string(
            VectorLayoutUnicodeString::__alloc(&raw mut (*this).__layout),
            __first,
            __last,
            tx.__pos,
        );
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_unicode_string_unicode_string(
        this: *mut Self,
        __args: *const UnicodeString,
    ) -> *mut UnicodeString {
        rt::object!(
            v = __split_buffer::<UnicodeString>::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutUnicodeString::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutUnicodeString::end(v as *mut SplitBufferSizeLayoutUnicodeString);
        allocator_traits::<allocator<UnicodeString>>::construct_unicode_string_unicode_string(
            *VectorLayoutUnicodeString::__alloc(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutUnicodeString::__set_sentinel(v as *mut SplitBufferSizeLayoutUnicodeString, end);
        VectorLayoutUnicodeString::__relocate_unicode_string(&raw mut (*this).__layout, v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_unicode_string_unicode_string_move(
        this: *mut Self,
        __args: *mut UnicodeString,
    ) -> *mut UnicodeString {
        rt::object!(
            v = __split_buffer::<UnicodeString>::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutUnicodeString::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutUnicodeString::end(v as *mut SplitBufferSizeLayoutUnicodeString);
        allocator_traits::<allocator<UnicodeString>>::construct_unicode_string_unicode_string_move(
            *VectorLayoutUnicodeString::__alloc(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutUnicodeString::__set_sentinel(v as *mut SplitBufferSizeLayoutUnicodeString, end);
        VectorLayoutUnicodeString::__relocate_unicode_string(&raw mut (*this).__layout, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_unicode_string_unicode_string(
        this: *mut Self,
        __args: *const UnicodeString,
    ) -> *mut UnicodeString {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<UnicodeString>>::construct_unicode_string_unicode_string(
                *VectorLayoutUnicodeString::__alloc(&raw mut (*this).__layout),
                VectorLayoutUnicodeString::__end_ptr(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutUnicodeString::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_unicode_string_unicode_string(this, __args);
        }
        VectorLayoutUnicodeString::__end_ptr(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_unicode_string_unicode_string_move(
        this: *mut Self,
        __args: *mut UnicodeString,
    ) -> *mut UnicodeString {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<UnicodeString>>::construct_unicode_string_unicode_string_move(
                *VectorLayoutUnicodeString::__alloc(&raw mut (*this).__layout),
                VectorLayoutUnicodeString::__end_ptr(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutUnicodeString::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_unicode_string_unicode_string_move(this, __args);
        }
        VectorLayoutUnicodeString::__end_ptr(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorThread {
    #[inline]
    pub unsafe fn destroy_thread(this: *mut Self) {
        VectorDestroyVectorThread::call_thread(&mut VectorDestroyVectorThread::new(this));
    }

    #[inline]
    pub unsafe fn clear_thread(this: *mut Self) {
        Self::__base_destruct_at_end_thread(this, VectorLayoutThread::__begin_ptr(&raw mut (*this).__layout));
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_thread(this: *mut Self, __new_last: *mut thread) {
        let mut soon_to_be_end = VectorLayoutThread::__end_ptr(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<thread>>::destroy_thread(
                *VectorLayoutThread::__alloc(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        VectorLayoutThread::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }
}

impl VectorHeapObjectTaggedUnorderedMapAllocator {
    #[inline]
    pub unsafe fn destroy_heap_object(this: *mut Self) {
        VectorDestroyVectorHeapObjectTaggedUnorderedMapAllocator::call_heap_object(
            &mut VectorDestroyVectorHeapObjectTaggedUnorderedMapAllocator::new(this),
        );
    }

    #[inline]
    pub unsafe fn clear_heap_object(this: *mut Self) {
        Self::__base_destruct_at_end_heap_object(
            this,
            VectorLayoutHeapObjectTaggedUnorderedMapAllocator::__begin_ptr(&raw mut (*this).__layout),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_heap_object(this: *mut Self, __new_last: *mut UnorderedMapMap) {
        let mut soon_to_be_end =
            VectorLayoutHeapObjectTaggedUnorderedMapAllocator::__end_ptr(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<UnorderedMapMap>>::destroy_heap_object(
                *VectorLayoutHeapObjectTaggedUnorderedMapAllocator::__alloc(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        VectorLayoutHeapObjectTaggedUnorderedMapAllocator::__set_bound_using_pointer(
            &raw mut (*this).__layout,
            __new_last,
        );
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_heap_object_tagged_unordered_map(
        this: *mut Self,
        __args: *mut UnorderedMapMap,
    ) -> *mut UnorderedMapMap {
        rt::object!(
            v = __split_buffer::<UnorderedMapMap>::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutHeapObjectTaggedUnorderedMapAllocator::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutHeapObjectTaggedUnorderedMapAllocator::end(
            v as *mut SplitBufferSizeLayoutHeapObjectTaggedUnorderedMapAllocator,
        );
        allocator_traits::<allocator<UnorderedMapMap>>::construct_heap_object(
            *VectorLayoutHeapObjectTaggedUnorderedMapAllocator::__alloc(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutHeapObjectTaggedUnorderedMapAllocator::__set_sentinel(
            v as *mut SplitBufferSizeLayoutHeapObjectTaggedUnorderedMapAllocator,
            end,
        );
        VectorLayoutHeapObjectTaggedUnorderedMapAllocator::__relocate_heap_object(&raw mut (*this).__layout, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_heap_object_tagged_unordered_map(
        this: *mut Self,
        __args: *mut UnorderedMapMap,
    ) -> *mut UnorderedMapMap {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<UnorderedMapMap>>::construct_heap_object(
                *VectorLayoutHeapObjectTaggedUnorderedMapAllocator::__alloc(&raw mut (*this).__layout),
                VectorLayoutHeapObjectTaggedUnorderedMapAllocator::__end_ptr(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutHeapObjectTaggedUnorderedMapAllocator::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_heap_object_tagged_unordered_map(this, __args);
        }
        VectorLayoutHeapObjectTaggedUnorderedMapAllocator::__end_ptr(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorPatternData {
    #[inline]
    pub unsafe fn destroy_pattern_data(this: *mut Self) {
        VectorDestroyVectorPatternData::call_pattern_data(&mut VectorDestroyVectorPatternData::new(this));
    }

    #[inline]
    pub unsafe fn push_back_pattern_data(this: *mut Self, __x: *const PatternData) {
        Self::emplace_back_pattern_data_pattern_data(this, __x);
    }

    #[inline]
    pub unsafe fn push_back_move_pattern_data(this: *mut Self, __x: *mut PatternData) {
        Self::emplace_back_pattern_data_pattern_data_move(this, __x);
    }

    #[inline]
    pub unsafe fn clear_pattern_data(this: *mut Self) {
        Self::__base_destruct_at_end_pattern_data(
            this,
            VectorLayoutPatternData::__begin_ptr(&raw mut (*this).__layout),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_pattern_data(this: *mut Self, __new_last: *mut PatternData) {
        let mut soon_to_be_end = VectorLayoutPatternData::__end_ptr(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<PatternData>>::destroy_pattern_data(
                *VectorLayoutPatternData::__alloc(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        VectorLayoutPatternData::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_pattern_data_pattern_data(
        this: *mut Self,
        __args: *const PatternData,
    ) -> *mut PatternData {
        rt::object!(
            v = __split_buffer::<PatternData>::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutPatternData::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutPatternData::end(v as *mut SplitBufferSizeLayoutPatternData);
        allocator_traits::<allocator<PatternData>>::construct_ref_4::<
            allocator<PatternData>,
            PatternData,
            *const PatternData,
            0,
            0,
        >(*VectorLayoutPatternData::__alloc(&raw mut (*this).__layout), end, __args);
        end = end.add(1);
        SplitBufferSizeLayoutPatternData::__set_sentinel(v as *mut SplitBufferSizeLayoutPatternData, end);
        VectorLayoutPatternData::__relocate_pattern_data(&raw mut (*this).__layout, v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_pattern_data_pattern_data_move(
        this: *mut Self,
        __args: *mut PatternData,
    ) -> *mut PatternData {
        rt::object!(
            v = __split_buffer::<PatternData>::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutPatternData::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutPatternData::end(v as *mut SplitBufferSizeLayoutPatternData);
        allocator_traits::<allocator<PatternData>>::construct_allocator_ref_7(
            *VectorLayoutPatternData::__alloc(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutPatternData::__set_sentinel(v as *mut SplitBufferSizeLayoutPatternData, end);
        VectorLayoutPatternData::__relocate_pattern_data(&raw mut (*this).__layout, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_pattern_data_pattern_data(
        this: *mut Self,
        __args: *const PatternData,
    ) -> *mut PatternData {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<PatternData>>::construct_ref_4::<
                allocator<PatternData>,
                PatternData,
                *const PatternData,
                0,
                0,
            >(
                *VectorLayoutPatternData::__alloc(&raw mut (*this).__layout),
                VectorLayoutPatternData::__end_ptr(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutPatternData::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_pattern_data_pattern_data(this, __args);
        }
        VectorLayoutPatternData::__end_ptr(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_pattern_data_pattern_data_move(
        this: *mut Self,
        __args: *mut PatternData,
    ) -> *mut PatternData {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<PatternData>>::construct_allocator_ref_7(
                *VectorLayoutPatternData::__alloc(&raw mut (*this).__layout),
                VectorLayoutPatternData::__end_ptr(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutPatternData::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_pattern_data_pattern_data_move(this, __args);
        }
        VectorLayoutPatternData::__end_ptr(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorPatternItem {
    #[inline]
    pub unsafe fn destroy_pattern_item(this: *mut Self) {
        VectorDestroyVectorPatternItem::call_pattern_item(&mut VectorDestroyVectorPatternItem::new(this));
    }

    #[inline]
    pub unsafe fn push_back_move_pattern_item(this: *mut Self, __x: *mut PatternItem) {
        Self::emplace_back_pattern_item(this, __x);
    }

    #[inline]
    pub unsafe fn clear_pattern_item(this: *mut Self) {
        Self::__base_destruct_at_end_pattern_item(
            this,
            VectorLayoutPatternItem::__begin_ptr(&raw mut (*this).__layout),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_pattern_item(this: *mut Self, __new_last: *mut PatternItem) {
        let mut soon_to_be_end = VectorLayoutPatternItem::__end_ptr(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<PatternItem>>::destroy_pattern_item(
                *VectorLayoutPatternItem::__alloc(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        VectorLayoutPatternItem::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_pattern_item(this: *mut Self, __args: *mut PatternItem) -> *mut PatternItem {
        rt::object!(
            v = __split_buffer::<PatternItem>::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutPatternItem::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutPatternItem::end(v as *mut SplitBufferSizeLayoutPatternItem);
        allocator_traits::<allocator<PatternItem>>::construct_allocator_ref_7(
            *VectorLayoutPatternItem::__alloc(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutPatternItem::__set_sentinel(v as *mut SplitBufferSizeLayoutPatternItem, end);
        VectorLayoutPatternItem::__relocate_pattern_item(&raw mut (*this).__layout, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_pattern_item(this: *mut Self, __args: *mut PatternItem) -> *mut PatternItem {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<PatternItem>>::construct_allocator_ref_7(
                *VectorLayoutPatternItem::__alloc(&raw mut (*this).__layout),
                VectorLayoutPatternItem::__end_ptr(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutPatternItem::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_pattern_item(this, __args);
        }
        VectorLayoutPatternItem::__end_ptr(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorPatternMap {
    #[inline]
    pub unsafe fn destroy_pattern_map(this: *mut Self) {
        VectorDestroyVectorPatternMap::call_pattern_map(&mut VectorDestroyVectorPatternMap::new(this));
    }

    #[inline]
    pub unsafe fn clear_pattern_map(this: *mut Self) {
        Self::__base_destruct_at_end_pattern_map(this, VectorLayoutPatternMap::__begin_ptr(&raw mut (*this).__layout));
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_pattern_map(this: *mut Self, __new_last: *mut PatternMap) {
        let mut soon_to_be_end = VectorLayoutPatternMap::__end_ptr(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<PatternMap>>::destroy_pattern_map(
                *VectorLayoutPatternMap::__alloc(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        VectorLayoutPatternMap::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }
}

impl VectorStringAllocator {
    #[inline]
    pub unsafe fn construct_copy_string(this: *mut Self, __x: *const Self) {
        (*this).__layout = VectorLayoutStringAllocator::with_a_allocator(
            AllocatorTraitsStringBasicString::select_on_container_copy_construction(
                *VectorLayoutStringAllocator::__alloc_const(&raw const (*__x).__layout),
            ),
        );
        Self::__init_with_size_7::<*const basic_string<i8>>(
            this,
            VectorLayoutStringAllocator::__begin_ptr_const(&raw const (*__x).__layout),
            VectorLayoutStringAllocator::__end_ptr_const(&raw const (*__x).__layout),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn construct_from_initializer_list_string_basic_string(
        this: *mut Self,
        __il: initializer_list<basic_string<i8>>,
    ) {
        (*this).__layout = VectorLayoutStringAllocator::new();
        Self::__init_with_size_7::<*const basic_string<i8>>(this, __il.begin(), __il.end(), __il.size());
    }

    #[inline]
    pub unsafe fn assign_initializer_list_string(
        this: *mut Self,
        __il: initializer_list<basic_string<i8>>,
    ) -> *mut Self {
        Self::assign_first_string_ptr(this, __il.begin(), __il.end());
        this
    }

    #[inline]
    pub unsafe fn assign_first_string_ptr(
        this: *mut Self,
        __first: *const basic_string<i8>,
        __last: *const basic_string<i8>,
    ) {
        Self::__assign_with_size_string_ptr(
            this,
            __first,
            __last,
            distance::<*const basic_string<i8>>(__first, __last),
        );
    }

    #[inline]
    pub unsafe fn push_back_string_basic_string_2(this: *mut Self, __x: *const basic_string<i8>) {
        Self::emplace_back_string::<*const basic_string<i8>>(this, __x);
    }

    #[inline]
    pub unsafe fn push_back_move_string_basic_string(this: *mut Self, __x: *mut basic_string<i8>) {
        Self::emplace_back_string::<*mut basic_string<i8>>(this, __x);
    }

    #[inline]
    pub unsafe fn assign_x_string_basic_string(this: *mut Self, __x: *const Self) -> *mut Self {
        if this as *const Self != __x {
            Self::assign_first_string_ptr(
                this,
                VectorLayoutStringAllocator::__begin_ptr_const(&raw const (*__x).__layout),
                VectorLayoutStringAllocator::__end_ptr_const(&raw const (*__x).__layout),
            );
        }
        this
    }

    // The `_Iterator` in `*_with_size` functions can be input-only only if called from `*_range` (since C++23).
    // Otherwise, `_Iterator` is a forward iterator.

    #[inline]
    pub unsafe fn __assign_with_size_string_ptr(
        this: *mut Self,
        __first: *const basic_string<i8>,
        __last: *const basic_string<i8>,
        __n: isize,
    ) {
        let new_size = __n as usize;
        if new_size <= Self::capacity(this) {
            let size = Self::size(this);
            if new_size > size {
                let mid = __copy_n::<basic_string<i8>>(
                    __first,
                    size as isize,
                    VectorLayoutStringAllocator::__begin_ptr(&raw mut (*this).__layout),
                )
                .__in;
                Self::__construct_at_end_first_11::<*const basic_string<i8>>(
                    this,
                    mid,
                    __last,
                    new_size.wrapping_sub(size),
                );
            } else {
                let m = __copy_ptr_3::<*const basic_string<i8>, basic_string<i8>>(
                    __first,
                    __last,
                    VectorLayoutStringAllocator::__begin_ptr(&raw mut (*this).__layout),
                )
                .__out;
                Self::__destruct_at_end_ptr(this, m);
            }
        } else {
            Self::__vdeallocate_2(this);
            Self::__vallocate(this, Self::__recommend(this, new_size));
            Self::__construct_at_end_first_11::<*const basic_string<i8>>(this, __first, __last, new_size);
        }
    }

    #[inline]
    pub unsafe fn __move_range_string(
        this: *mut Self,
        __from_s: *mut basic_string<i8>,
        __from_e: *mut basic_string<i8>,
        __to: *mut basic_string<i8>,
    ) {
        let old_last = VectorLayoutStringAllocator::__end_ptr(&raw mut (*this).__layout);
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i = __from_s.offset(n);
            rt::scoped!(
                VectorConstructTransactionStringAllocator,
                tx = VectorConstructTransactionStringAllocator::new(this, rt::ptr_diff(__from_e, i) as usize)
            );
            let mut pos = tx.__pos;
            while i < __from_e {
                AllocatorTraitsStringBasicString::construct_string_string::<*mut basic_string<i8>>(
                    *VectorLayoutStringAllocator::__alloc(&raw mut (*this).__layout),
                    pos,
                    i,
                );
                i = i.add(1);
                pos = pos.add(1);
                tx.__pos = pos;
            }
        }
        move_backward_ptr::<basic_string<i8>>(__from_s, __from_s.offset(n), old_last);
    }
}

impl VectorU8VectorAllocator {
    #[inline]
    pub unsafe fn assign_first_u8(this: *mut Self, __first: *const VectorWasmType, __last: *const VectorWasmType) {
        Self::__assign_with_size_u8(this, __first, __last, distance::<*const VectorWasmType>(__first, __last));
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, __il: initializer_list<VectorWasmType>) {
        Self::assign_first_u8(this, __il.begin(), __il.end());
    }

    #[inline]
    pub unsafe fn __assign_with_size_u8(
        this: *mut Self,
        __first: *const VectorWasmType,
        __last: *const VectorWasmType,
        __n: isize,
    ) {
        let new_size = __n as usize;
        if new_size <= Self::capacity(this) {
            let size = Self::size(this);
            if new_size > size {
                let mid = __copy_n_u8_vector_ptr(
                    __first,
                    size as isize,
                    VectorLayoutU8VectorAllocator::__begin_ptr(&raw mut (*this).__layout),
                )
                .__in;
                Self::__construct_at_end_first_vector_ptr(this, mid, __last, new_size.wrapping_sub(size));
            } else {
                let m = __copy_u8_vector_ptr(
                    __first,
                    __last,
                    VectorLayoutU8VectorAllocator::__begin_ptr(&raw mut (*this).__layout),
                )
                .__out;
                Self::__destruct_at_end_ptr(this, m);
            }
        } else {
            Self::__vdeallocate_2(this);
            Self::__vallocate(this, Self::__recommend(this, new_size));
            Self::__construct_at_end_first_vector_ptr(this, __first, __last, new_size);
        }
    }
}

impl VectorWasmCompilationUnit {
    #[inline]
    pub unsafe fn assign_first_wasm_compilation_unit(
        this: *mut Self,
        __first: __wrap_iter<*mut WasmCompilationUnit>,
        __last: __wrap_iter<*mut WasmCompilationUnit>,
    ) {
        Self::__assign_with_size_wasm_compilation_unit(
            this,
            __first,
            __last,
            distance_4::<__wrap_iter<*mut WasmCompilationUnit>, *mut WasmCompilationUnit>(__first, __last),
        );
    }

    #[inline]
    pub unsafe fn insert_with_last_wasm_compilation_unit(
        this: *mut Self,
        __position: __wrap_iter<*const WasmCompilationUnit>,
        __first: __wrap_iter<*mut WasmCompilationUnit>,
        __last: __wrap_iter<*mut WasmCompilationUnit>,
    ) -> __wrap_iter<*mut WasmCompilationUnit> {
        Self::__insert_with_size_wasm_compilation_unit(
            this,
            __position,
            __first,
            __last,
            distance_4::<__wrap_iter<*mut WasmCompilationUnit>, *mut WasmCompilationUnit>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked_wasm_compilation_unit(
        this: *mut Self,
        __first: __wrap_iter<*mut WasmCompilationUnit>,
        __n: isize,
        __position: *mut WasmCompilationUnit,
    ) {
        __copy_n_wasm_compilation_unit(__first, __n, __position);
    }

    #[inline]
    pub unsafe fn __construct_at_end_first_wasm_compilation_unit(
        this: *mut Self,
        __first: __wrap_iter<*mut WasmCompilationUnit>,
        __last: __wrap_iter<*mut WasmCompilationUnit>,
        __n: usize,
    ) {
        rt::scoped!(
            VectorConstructTransactionWasmCompilationUnit,
            tx = VectorConstructTransactionWasmCompilationUnit::new(this, __n)
        );
        tx.__pos = __uninitialized_allocator_copy_wasm_compilation_unit(
            *VectorLayoutWasmCompilationUnit::__alloc(&raw mut (*this).__layout),
            __first,
            __last,
            tx.__pos,
        );
    }

    #[inline]
    pub unsafe fn __assign_with_size_wasm_compilation_unit(
        this: *mut Self,
        __first: __wrap_iter<*mut WasmCompilationUnit>,
        __last: __wrap_iter<*mut WasmCompilationUnit>,
        __n: isize,
    ) {
        let new_size = __n as usize;
        if new_size <= Self::capacity(this) {
            let size = Self::size(this);
            if new_size > size {
                let mid = __copy_n_wasm_compilation_unit(
                    __first,
                    size as isize,
                    VectorLayoutWasmCompilationUnit::__begin_ptr(&raw mut (*this).__layout),
                )
                .__in;
                Self::__construct_at_end_first_wasm_compilation_unit(this, mid, __last, new_size.wrapping_sub(size));
            } else {
                let m = __copy_ptr_8::<__wrap_iter<*mut WasmCompilationUnit>, WasmCompilationUnit, 7>(
                    __first,
                    __last,
                    VectorLayoutWasmCompilationUnit::__begin_ptr(&raw mut (*this).__layout),
                )
                .__out;
                Self::__destruct_at_end(this, m);
            }
        } else {
            Self::__vdeallocate(this);
            Self::__vallocate(this, Self::__recommend(this, new_size));
            Self::__construct_at_end_first_wasm_compilation_unit(this, __first, __last, new_size);
        }
    }

    #[inline]
    pub unsafe fn __move_range_wasm_compilation_unit(
        this: *mut Self,
        __from_s: *mut WasmCompilationUnit,
        __from_e: *mut WasmCompilationUnit,
        __to: *mut WasmCompilationUnit,
    ) {
        let old_last = VectorLayoutWasmCompilationUnit::__end_ptr(&raw mut (*this).__layout);
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i = __from_s.offset(n);
            rt::scoped!(
                VectorConstructTransactionWasmCompilationUnit,
                tx = VectorConstructTransactionWasmCompilationUnit::new(this, rt::ptr_diff(__from_e, i) as usize)
            );
            let mut pos = tx.__pos;
            while i < __from_e {
                allocator_traits::<allocator<WasmCompilationUnit>>::construct_ref_3::<
                    allocator<WasmCompilationUnit>,
                    WasmCompilationUnit,
                >(*VectorLayoutWasmCompilationUnit::__alloc(&raw mut (*this).__layout), pos, *i);
                i = i.add(1);
                pos = pos.add(1);
                tx.__pos = pos;
            }
        }
        move_backward_ptr_3::<WasmCompilationUnit, 7>(__from_s, __from_s.offset(n), old_last);
    }

    #[inline]
    pub unsafe fn __insert_with_size_wasm_compilation_unit(
        this: *mut Self,
        __position: __wrap_iter<*const WasmCompilationUnit>,
        __first: __wrap_iter<*mut WasmCompilationUnit>,
        __last: __wrap_iter<*mut WasmCompilationUnit>,
        __n: isize,
    ) -> __wrap_iter<*mut WasmCompilationUnit> {
        let mut p = VectorLayoutWasmCompilationUnit::__begin_ptr(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter::<WasmCompilationUnit>(__position, Self::begin(this)));
        if __n > 0 {
            if __n <= VectorLayoutWasmCompilationUnit::__remaining_capacity(&raw const (*this).__layout) as isize {
                let end = VectorLayoutWasmCompilationUnit::__end_ptr(&raw mut (*this).__layout);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next::<__wrap_iter<*mut WasmCompilationUnit>>(__first, dx);
                    Self::__construct_at_end_first_wasm_compilation_unit(
                        this,
                        m,
                        __last,
                        __n.wrapping_sub(dx) as usize,
                    );
                    if dx > 0 {
                        Self::__move_range_wasm_compilation_unit(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_wasm_compilation_unit(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range_wasm_compilation_unit(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_wasm_compilation_unit(this, __first, __n, p);
                }
            } else {
                rt::object!(
                    v = __split_buffer::<WasmCompilationUnit>::construct(
                        Self::__recommend(this, Self::size(this).wrapping_add(__n as usize)),
                        rt::ptr_diff(p, VectorLayoutWasmCompilationUnit::__begin_ptr(&raw mut (*this).__layout))
                            as usize,
                        *VectorLayoutWasmCompilationUnit::__alloc(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<WasmCompilationUnit>::__construct_at_end_with_size_ptr___wrap_iter(
                    v,
                    __first,
                    __n as usize,
                );
                p = VectorLayoutWasmCompilationUnit::__relocate_with_pivot::<__split_buffer<WasmCompilationUnit>>(
                    &raw mut (*this).__layout,
                    v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }
}

impl VectorV8StackTraceId {
    #[inline]
    pub unsafe fn push_back_v8_stack_trace_id(this: *mut Self, __x: *const V8StackTraceId) {
        Self::emplace_back_v8_stack_trace_id_v8_stack_trace_id(this, __x);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_v8_stack_trace_id_v8_stack_trace_id_allocator(
        this: *mut Self,
    ) -> *mut V8StackTraceId {
        rt::object!(
            v = __split_buffer::<V8StackTraceId>::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutV8StackTraceId::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutV8StackTraceId::end(v as *mut SplitBufferSizeLayoutV8StackTraceId);
        allocator_traits::<allocator<V8StackTraceId>>::construct_allocator_ref_2(
            *VectorLayoutV8StackTraceId::__alloc(&raw mut (*this).__layout),
            end,
        );
        end = end.add(1);
        SplitBufferSizeLayoutV8StackTraceId::__set_sentinel(v as *mut SplitBufferSizeLayoutV8StackTraceId, end);
        VectorLayoutV8StackTraceId::__relocate_split_buffer_ref_7(&raw mut (*this).__layout, v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_v8_stack_trace_id_v8_stack_trace_id(
        this: *mut Self,
        __args: *const V8StackTraceId,
    ) -> *mut V8StackTraceId {
        rt::object!(
            v = __split_buffer::<V8StackTraceId>::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutV8StackTraceId::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutV8StackTraceId::end(v as *mut SplitBufferSizeLayoutV8StackTraceId);
        allocator_traits::<allocator<V8StackTraceId>>::construct_ref_6::<allocator<V8StackTraceId>, V8StackTraceId>(
            *VectorLayoutV8StackTraceId::__alloc(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutV8StackTraceId::__set_sentinel(v as *mut SplitBufferSizeLayoutV8StackTraceId, end);
        VectorLayoutV8StackTraceId::__relocate_split_buffer_ref_7(&raw mut (*this).__layout, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_v8_stack_trace_id_v8_stack_trace_id_allocator(this: *mut Self) -> *mut V8StackTraceId {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<V8StackTraceId>>::construct_allocator_ref_2(
                *VectorLayoutV8StackTraceId::__alloc(&raw mut (*this).__layout),
                VectorLayoutV8StackTraceId::__end_ptr(&raw mut (*this).__layout),
            );
            VectorLayoutV8StackTraceId::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_v8_stack_trace_id_v8_stack_trace_id_allocator(this);
        }
        VectorLayoutV8StackTraceId::__end_ptr(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_v8_stack_trace_id_v8_stack_trace_id(
        this: *mut Self,
        __args: *const V8StackTraceId,
    ) -> *mut V8StackTraceId {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<V8StackTraceId>>::construct_ref_6::<allocator<V8StackTraceId>, V8StackTraceId>(
                *VectorLayoutV8StackTraceId::__alloc(&raw mut (*this).__layout),
                VectorLayoutV8StackTraceId::__end_ptr(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutV8StackTraceId::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_v8_stack_trace_id_v8_stack_trace_id(this, __args);
        }
        VectorLayoutV8StackTraceId::__end_ptr(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorString16PairAllocator {
    #[inline]
    pub unsafe fn push_back_move_string16(this: *mut Self, __x: *mut pair<String16, UniquePtrDictionaryValue>) {
        Self::emplace_back_string16(this, __x);
    }

    #[inline]
    pub unsafe fn pop_back_string16(this: *mut Self) {
        rt::check!(!Self::empty(this), __libcpp_verbose_abort(c"%s".as_ptr(), c"vector.h:504: libc++ Hardening assertion !empty() failed: vector::pop_back called on an empty vector\n".as_ptr()));
        allocator_traits::<AllocatorString16PairDictionaryValue>::destroy_pair_5::<String16, UniquePtrDictionaryValue>(
            *VectorLayoutString16PairAllocator::__alloc(&raw mut (*this).__layout),
            VectorLayoutString16PairAllocator::__end_ptr(&raw mut (*this).__layout).sub(1),
        );
        VectorLayoutString16PairAllocator::__change_size(&raw mut (*this).__layout, -1);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_string16(
        this: *mut Self,
        __args: *mut pair<String16, UniquePtrDictionaryValue>,
    ) -> *mut pair<String16, UniquePtrDictionaryValue> {
        rt::object!(
            v = SplitBufferString16::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutString16PairAllocator::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end =
            SplitBufferSizeLayoutString16PairAllocator::end(v as *mut SplitBufferSizeLayoutString16PairAllocator);
        allocator_traits::<AllocatorString16PairDictionaryValue>::construct_pair_move_pair_allocator_ref(
            *VectorLayoutString16PairAllocator::__alloc(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutString16PairAllocator::__set_sentinel(
            v as *mut SplitBufferSizeLayoutString16PairAllocator,
            end,
        );
        VectorLayoutString16PairAllocator::__relocate_string16(&raw mut (*this).__layout, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_string16(
        this: *mut Self,
        __args: *mut pair<String16, UniquePtrDictionaryValue>,
    ) -> *mut pair<String16, UniquePtrDictionaryValue> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<AllocatorString16PairDictionaryValue>::construct_pair_move_pair_allocator_ref(
                *VectorLayoutString16PairAllocator::__alloc(&raw mut (*this).__layout),
                VectorLayoutString16PairAllocator::__end_ptr(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutString16PairAllocator::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_string16(this, __args);
        }
        VectorLayoutString16PairAllocator::__end_ptr(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorElementOfImplCorpusTypeAllocator {
    #[inline]
    pub unsafe fn push_back_move_usize(this: *mut Self, __x: usize) {
        Self::emplace_back_4::<SplitBufferUsizeAllocator>(this, __x);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_i32(this: *mut Self, __args: i32) -> *mut usize {
        rt::object!(
            v = SplitBufferUsizeAllocator::construct_2(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutElementOfImplCorpusTypeAllocator::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::<SplitBufferUsizeAllocator, usize>::end(
            v as *mut __split_buffer_size_layout<SplitBufferUsizeAllocator, usize>,
        );
        allocator_traits::<allocator<usize>>::construct_usize(
            *VectorLayoutElementOfImplCorpusTypeAllocator::__alloc(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::<SplitBufferUsizeAllocator, usize>::__set_sentinel(
            v as *mut __split_buffer_size_layout<SplitBufferUsizeAllocator, usize>,
            end,
        );
        VectorLayoutElementOfImplCorpusTypeAllocator::__relocate_usize(&raw mut (*this).__layout, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_i32(this: *mut Self, __args: i32) -> *mut usize {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<usize>>::construct_usize(
                *VectorLayoutElementOfImplCorpusTypeAllocator::__alloc(&raw mut (*this).__layout),
                VectorLayoutElementOfImplCorpusTypeAllocator::__end_ptr(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutElementOfImplCorpusTypeAllocator::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_i32(this, __args);
        }
        VectorLayoutElementOfImplCorpusTypeAllocator::__end_ptr(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorStackMemory {
    #[inline]
    pub unsafe fn pop_back_stack_memory(this: *mut Self) {
        rt::check!(!Self::empty(this), __libcpp_verbose_abort(c"%s".as_ptr(), c"vector.h:504: libc++ Hardening assertion !empty() failed: vector::pop_back called on an empty vector\n".as_ptr()));
        allocator_traits::<allocator<UniquePtrStackMemory>>::destroy_unique_ptr_3(
            *VectorLayoutStackMemory::__alloc(&raw mut (*this).__layout),
            VectorLayoutStackMemory::__end_ptr(&raw mut (*this).__layout).sub(1),
        );
        VectorLayoutStackMemory::__change_size(&raw mut (*this).__layout, -1);
    }
}

impl VectorValueTypeVectorAllocator {
    #[inline]
    pub unsafe fn pop_back_value_type(this: *mut Self) {
        rt::check!(!Self::empty(this), __libcpp_verbose_abort(c"%s".as_ptr(), c"vector.h:504: libc++ Hardening assertion !empty() failed: vector::pop_back called on an empty vector\n".as_ptr()));
        allocator_traits::<allocator<VectorValueTypeAllocator>>::destroy::<VectorValueTypeAllocator, (), (), 0>(
            *VectorLayoutValueTypeVectorAllocator::__alloc(&raw mut (*this).__layout),
            VectorLayoutValueTypeVectorAllocator::__end_ptr(&raw mut (*this).__layout).sub(1),
        );
        VectorLayoutValueTypeVectorAllocator::__change_size(&raw mut (*this).__layout, -1);
    }
}

impl VectorU8SpanPairAllocatorDomainDispatcher {
    #[inline]
    pub unsafe fn insert_move_u8(
        this: *mut Self,
        __position: __wrap_iter<*const PairU8SpanDomainDispatcher>,
        __x: *mut PairU8SpanDomainDispatcher,
    ) -> __wrap_iter<*mut PairU8SpanDomainDispatcher> {
        Self::emplace_u8_span_pair(this, __position, __x)
    }

    #[inline]
    pub unsafe fn __move_range_u8(
        this: *mut Self,
        __from_s: *mut PairU8SpanDomainDispatcher,
        __from_e: *mut PairU8SpanDomainDispatcher,
        __to: *mut PairU8SpanDomainDispatcher,
    ) {
        let old_last = VectorLayoutU8SpanPairAllocatorDomainDispatcher::__end_ptr(&raw mut (*this).__layout);
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i = __from_s.offset(n);
            rt::scoped!(
                VectorConstructTransactionU8SpanPairAllocatorDomainDispatcher,
                tx = VectorConstructTransactionU8SpanPairAllocatorDomainDispatcher::new(
                    this,
                    rt::ptr_diff(__from_e, i) as usize
                )
            );
            let mut pos = tx.__pos;
            while i < __from_e {
                allocator_traits::<allocator<PairU8SpanDomainDispatcher>>::construct_allocator_ref_6::<
                    PairU8SpanDomainDispatcher,
                    *mut PairU8SpanDomainDispatcher,
                    false,
                >(
                    *VectorLayoutU8SpanPairAllocatorDomainDispatcher::__alloc(&raw mut (*this).__layout), pos, i
                );
                i = i.add(1);
                pos = pos.add(1);
                tx.__pos = pos;
            }
        }
        move_backward(__from_s, __from_s.offset(n), old_last);
    }

    #[inline]
    pub unsafe fn emplace_u8_span_pair(
        this: *mut Self,
        __position: __wrap_iter<*const PairU8SpanDomainDispatcher>,
        __args: *mut PairU8SpanDomainDispatcher,
    ) -> __wrap_iter<*mut PairU8SpanDomainDispatcher> {
        let mut p = VectorLayoutU8SpanPairAllocatorDomainDispatcher::__begin_ptr(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter::<PairU8SpanDomainDispatcher>(__position, Self::begin(this)));
        if Self::size(this) != Self::capacity(this) {
            let end = VectorLayoutU8SpanPairAllocatorDomainDispatcher::__end_ptr(&raw mut (*this).__layout);
            if p == end {
                Self::__emplace_back_assume_capacity(this, __args);
            } else {
                rt::object!(
                    tmp = __temp_value::<PairU8SpanDomainDispatcher>::construct_allocator_ref_2(
                        VectorLayoutU8SpanPairAllocatorDomainDispatcher::__alloc(&raw mut (*this).__layout),
                        __args
                    )
                );
                Self::__move_range_u8(this, p, end, p.add(1));
                PairU8SpanDomainDispatcher::assign_move_pair_move(
                    p,
                    __temp_value::<PairU8SpanDomainDispatcher>::get(tmp),
                );
            }
        } else {
            rt::object!(
                v = __split_buffer::<PairU8SpanDomainDispatcher>::construct(
                    Self::__recommend(this, Self::size(this).wrapping_add(1)),
                    rt::ptr_diff(
                        p,
                        VectorLayoutU8SpanPairAllocatorDomainDispatcher::__begin_ptr(&raw mut (*this).__layout)
                    ) as usize,
                    *VectorLayoutU8SpanPairAllocatorDomainDispatcher::__alloc(&raw mut (*this).__layout)
                )
            );
            __split_buffer::<PairU8SpanDomainDispatcher>::emplace_back_u8_span_pair(v, __args);
            p = VectorLayoutU8SpanPairAllocatorDomainDispatcher::__relocate_with_pivot::<
                __split_buffer<PairU8SpanDomainDispatcher>,
            >(&raw mut (*this).__layout, v, p);
        }
        Self::__make_iter(this, p)
    }
}

impl VectorV8InspectorSessionInspectable {
    #[inline]
    pub unsafe fn insert_move_v8_inspector_session_inspectable(
        this: *mut Self,
        __position: __wrap_iter<*const UniquePtrV8InspectorSessionInspectable>,
        __x: *mut UniquePtrV8InspectorSessionInspectable,
    ) -> __wrap_iter<*mut UniquePtrV8InspectorSessionInspectable> {
        Self::emplace_v8_inspector_session_inspectable(this, __position, __x)
    }

    #[inline]
    pub unsafe fn emplace_v8_inspector_session_inspectable(
        this: *mut Self,
        __position: __wrap_iter<*const UniquePtrV8InspectorSessionInspectable>,
        __args: *mut UniquePtrV8InspectorSessionInspectable,
    ) -> __wrap_iter<*mut UniquePtrV8InspectorSessionInspectable> {
        let mut p = VectorLayoutV8InspectorSessionInspectable::__begin_ptr(&raw mut (*this).__layout).offset(
            sub_wrap_iter_ptr_wrap_iter::<UniquePtrV8InspectorSessionInspectable>(__position, Self::begin(this)),
        );
        if Self::size(this) != Self::capacity(this) {
            let end = VectorLayoutV8InspectorSessionInspectable::__end_ptr(&raw mut (*this).__layout);
            if p == end {
                Self::__emplace_back_assume_capacity(this, __args);
            } else {
                rt::object!(
                    tmp = __temp_value::<UniquePtrV8InspectorSessionInspectable>::construct_allocator_ref_2(
                        VectorLayoutV8InspectorSessionInspectable::__alloc(&raw mut (*this).__layout),
                        __args
                    )
                );
                Self::__move_range_ptr_3(this, p, end, p.add(1));
                UniquePtrV8InspectorSessionInspectable::assign_move::<(), ()>(
                    p,
                    __temp_value::<UniquePtrV8InspectorSessionInspectable>::get(tmp),
                );
            }
        } else {
            rt::object!(
                v = __split_buffer::<UniquePtrV8InspectorSessionInspectable>::construct(
                    Self::__recommend(this, Self::size(this).wrapping_add(1)),
                    rt::ptr_diff(p, VectorLayoutV8InspectorSessionInspectable::__begin_ptr(&raw mut (*this).__layout))
                        as usize,
                    *VectorLayoutV8InspectorSessionInspectable::__alloc(&raw mut (*this).__layout)
                )
            );
            __split_buffer::<UniquePtrV8InspectorSessionInspectable>::emplace_back(v, __args);
            p = VectorLayoutV8InspectorSessionInspectable::__relocate_with_pivot::<
                __split_buffer<UniquePtrV8InspectorSessionInspectable>,
            >(&raw mut (*this).__layout, v, p);
        }
        Self::__make_iter(this, p)
    }
}

impl VectorU16Allocator {
    #[inline]
    pub unsafe fn insert_with_last_i8_ptr(
        this: *mut Self,
        __position: __wrap_iter<*const u16>,
        __first: *mut i8,
        __last: *mut i8,
    ) -> __wrap_iter<*mut u16> {
        Self::__insert_with_size_i8_ptr(this, __position, __first, __last, distance::<*mut i8>(__first, __last))
    }

    #[inline]
    pub unsafe fn insert_with_last_str_u16(
        this: *mut Self,
        __position: __wrap_iter<*const u16>,
        __first: *const i8,
        __last: *const i8,
    ) -> __wrap_iter<*mut u16> {
        Self::__insert_with_size_str(this, __position, __first, __last, distance::<*const i8>(__first, __last))
    }

    #[inline]
    pub unsafe fn insert_with_last_u16_ptr(
        this: *mut Self,
        __position: __wrap_iter<*const u16>,
        __first: *const u16,
        __last: *const u16,
    ) -> __wrap_iter<*mut u16> {
        Self::__insert_with_size_u16_ptr(this, __position, __first, __last, distance::<*const u16>(__first, __last))
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked_i8_ptr(
        this: *mut Self,
        mut __first: *mut i8,
        __n: isize,
        mut __position: *mut u16,
    ) {
        let end_position = __position.offset(__n);
        while __position != end_position {
            {
                rt::local!(
                    tmp = __temp_value::<u16>::construct_u16(
                        VectorLayoutU16Allocator::__alloc(&raw mut (*this).__layout),
                        *__first
                    )
                );
                *__position = *__temp_value::<u16>::get(tmp);
            }
            __position = __position.add(1);
            __first = __first.add(1);
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_first_u16(this: *mut Self, __first: *const i8, __last: *const i8, __n: usize) {
        rt::scoped!(
            VectorConstructTransactionU16Allocator,
            tx = VectorConstructTransactionU16Allocator::new(this, __n)
        );
        tx.__pos = __uninitialized_allocator_copy_u16(
            VectorLayoutU16Allocator::__alloc(&raw mut (*this).__layout),
            __first,
            __last,
            tx.__pos,
        );
    }

    #[inline]
    pub unsafe fn __insert_with_size_i8_ptr(
        this: *mut Self,
        __position: __wrap_iter<*const u16>,
        __first: *mut i8,
        __last: *mut i8,
        __n: isize,
    ) -> __wrap_iter<*mut u16> {
        let mut p = VectorLayoutU16Allocator::__begin_ptr(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter::<u16>(__position, Self::begin(this)));
        if __n > 0 {
            if __n <= VectorLayoutU16Allocator::__remaining_capacity(&raw const (*this).__layout) as isize {
                let end = VectorLayoutU16Allocator::__end_ptr(&raw mut (*this).__layout);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next::<*mut i8>(__first, dx);
                    Self::__construct_at_end_first::<*mut i8, *mut i8, ()>(
                        this,
                        m,
                        __last,
                        __n.wrapping_sub(dx) as usize,
                    );
                    if dx > 0 {
                        Self::__move_range_ptr_2(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_i8_ptr(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range_ptr_2(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_i8_ptr(this, __first, __n, p);
                }
            } else {
                rt::object!(
                    v = __split_buffer::<u16>::construct(
                        Self::__recommend(this, Self::size(this).wrapping_add(__n as usize)),
                        rt::ptr_diff(p, VectorLayoutU16Allocator::__begin_ptr(&raw mut (*this).__layout)) as usize,
                        *VectorLayoutU16Allocator::__alloc(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<u16>::__construct_at_end_with_size_i8_ptr(v, __first, __n as usize);
                p = VectorLayoutU16Allocator::__relocate_with_pivot::<__split_buffer<u16>>(
                    &raw mut (*this).__layout,
                    v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn __insert_with_size_str(
        this: *mut Self,
        __position: __wrap_iter<*const u16>,
        __first: *const i8,
        __last: *const i8,
        __n: isize,
    ) -> __wrap_iter<*mut u16> {
        let mut p = VectorLayoutU16Allocator::__begin_ptr(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter::<u16>(__position, Self::begin(this)));
        if __n > 0 {
            if __n <= VectorLayoutU16Allocator::__remaining_capacity(&raw const (*this).__layout) as isize {
                let end = VectorLayoutU16Allocator::__end_ptr(&raw mut (*this).__layout);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next::<*const i8>(__first, dx);
                    Self::__construct_at_end_first_u16(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__move_range_ptr_2(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked::<i8>(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range_ptr_2(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked::<i8>(this, __first, __n, p);
                }
            } else {
                rt::object!(
                    v = __split_buffer::<u16>::construct(
                        Self::__recommend(this, Self::size(this).wrapping_add(__n as usize)),
                        rt::ptr_diff(p, VectorLayoutU16Allocator::__begin_ptr(&raw mut (*this).__layout)) as usize,
                        *VectorLayoutU16Allocator::__alloc(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<u16>::__construct_at_end_with_size_str(v, __first, __n as usize);
                p = VectorLayoutU16Allocator::__relocate_with_pivot::<__split_buffer<u16>>(
                    &raw mut (*this).__layout,
                    v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn __insert_with_size_u16_ptr(
        this: *mut Self,
        __position: __wrap_iter<*const u16>,
        __first: *const u16,
        __last: *const u16,
        __n: isize,
    ) -> __wrap_iter<*mut u16> {
        let mut p = VectorLayoutU16Allocator::__begin_ptr(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter::<u16>(__position, Self::begin(this)));
        if __n > 0 {
            if __n <= VectorLayoutU16Allocator::__remaining_capacity(&raw const (*this).__layout) as isize {
                let end = VectorLayoutU16Allocator::__end_ptr(&raw mut (*this).__layout);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next::<*const u16>(__first, dx);
                    Self::__construct_at_end_first_ptr(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__move_range_ptr_2(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked::<u16>(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range_ptr_2(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked::<u16>(this, __first, __n, p);
                }
            } else {
                rt::object!(
                    v = __split_buffer::<u16>::construct(
                        Self::__recommend(this, Self::size(this).wrapping_add(__n as usize)),
                        rt::ptr_diff(p, VectorLayoutU16Allocator::__begin_ptr(&raw mut (*this).__layout)) as usize,
                        *VectorLayoutU16Allocator::__alloc(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<u16>::__construct_at_end_with_size(v, __first, __n as usize);
                p = VectorLayoutU16Allocator::__relocate_with_pivot::<__split_buffer<u16>>(
                    &raw mut (*this).__layout,
                    v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }
}

impl VectorU8SpanPairAllocatorU8 {
    #[inline]
    pub unsafe fn insert_with_last_u8_span_pair_ptr___wrap_iter(
        this: *mut Self,
        __position: __wrap_iter<*const PairU8SpanU8>,
        __first: __wrap_iter<*const PairU8SpanU8>,
        __last: __wrap_iter<*const PairU8SpanU8>,
    ) -> __wrap_iter<*mut PairU8SpanU8> {
        Self::__insert_with_size_u8(
            this,
            __position,
            __first,
            __last,
            distance_4::<__wrap_iter<*const PairU8SpanU8>, *const PairU8SpanU8>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn __move_range_u8(
        this: *mut Self,
        __from_s: *mut PairU8SpanU8,
        __from_e: *mut PairU8SpanU8,
        __to: *mut PairU8SpanU8,
    ) {
        let old_last = VectorLayoutU8SpanPairAllocatorU8::__end_ptr(&raw mut (*this).__layout);
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i = __from_s.offset(n);
            rt::scoped!(
                VectorConstructTransactionU8SpanPairAllocatorU8,
                tx = VectorConstructTransactionU8SpanPairAllocatorU8::new(this, rt::ptr_diff(__from_e, i) as usize)
            );
            let mut pos = tx.__pos;
            while i < __from_e {
                allocator_traits::<allocator<PairU8SpanU8>>::construct_ref_5::<allocator<PairU8SpanU8>, PairU8SpanU8>(
                    *VectorLayoutU8SpanPairAllocatorU8::__alloc(&raw mut (*this).__layout),
                    pos,
                    i,
                );
                i = i.add(1);
                pos = pos.add(1);
                tx.__pos = pos;
            }
        }
        move_backward_ptr::<PairU8SpanU8>(__from_s, __from_s.offset(n), old_last);
    }

    #[inline]
    pub unsafe fn __insert_with_size_u8(
        this: *mut Self,
        __position: __wrap_iter<*const PairU8SpanU8>,
        __first: __wrap_iter<*const PairU8SpanU8>,
        __last: __wrap_iter<*const PairU8SpanU8>,
        __n: isize,
    ) -> __wrap_iter<*mut PairU8SpanU8> {
        let mut p = VectorLayoutU8SpanPairAllocatorU8::__begin_ptr(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter::<PairU8SpanU8>(__position, Self::begin(this)));
        if __n > 0 {
            if __n <= VectorLayoutU8SpanPairAllocatorU8::__remaining_capacity(&raw const (*this).__layout) as isize {
                let end = VectorLayoutU8SpanPairAllocatorU8::__end_ptr(&raw mut (*this).__layout);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next::<__wrap_iter<*const PairU8SpanU8>>(__first, dx);
                    Self::__construct_at_end_first_8::<__wrap_iter<*const PairU8SpanU8>>(
                        this,
                        m,
                        __last,
                        __n.wrapping_sub(dx) as usize,
                    );
                    if dx > 0 {
                        Self::__move_range_u8(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_ptr___wrap_iter_2(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range_u8(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_ptr___wrap_iter_2(this, __first, __n, p);
                }
            } else {
                rt::object!(
                    v = __split_buffer::<PairU8SpanU8>::construct(
                        Self::__recommend(this, Self::size(this).wrapping_add(__n as usize)),
                        rt::ptr_diff(p, VectorLayoutU8SpanPairAllocatorU8::__begin_ptr(&raw mut (*this).__layout))
                            as usize,
                        *VectorLayoutU8SpanPairAllocatorU8::__alloc(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<PairU8SpanU8>::__construct_at_end_with_size_ptr___wrap_iter_2(
                    v,
                    __first,
                    __n as usize,
                );
                p = VectorLayoutU8SpanPairAllocatorU8::__relocate_with_pivot::<__split_buffer<PairU8SpanU8>>(
                    &raw mut (*this).__layout,
                    v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }
}

impl VectorTask {
    #[inline]
    pub unsafe fn insert_with_last_task(
        this: *mut Self,
        __position: __wrap_iter<*const UniquePtrTask>,
        __first: move_iterator<__wrap_iter<*mut UniquePtrTask>>,
        __last: move_iterator<__wrap_iter<*mut UniquePtrTask>>,
    ) -> __wrap_iter<*mut UniquePtrTask> {
        Self::__insert_with_size_task(
            this,
            __position,
            __first,
            __last,
            distance::<move_iterator<__wrap_iter<*mut UniquePtrTask>>>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn __insert_with_size_task(
        this: *mut Self,
        __position: __wrap_iter<*const UniquePtrTask>,
        __first: move_iterator<__wrap_iter<*mut UniquePtrTask>>,
        __last: move_iterator<__wrap_iter<*mut UniquePtrTask>>,
        __n: isize,
    ) -> __wrap_iter<*mut UniquePtrTask> {
        let mut p =
            VectorLayoutTask::__begin_ptr(&raw mut (*this).__layout)
                .offset(sub_wrap_iter_ptr_wrap_iter::<UniquePtrTask>(__position, Self::begin(this)));
        if __n > 0 {
            if __n <= VectorLayoutTask::__remaining_capacity(&raw const (*this).__layout) as isize {
                let end = VectorLayoutTask::__end_ptr(&raw mut (*this).__layout);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next::<move_iterator<__wrap_iter<*mut UniquePtrTask>>>(__first, dx);
                    Self::__construct_at_end_first::<
                        move_iterator<__wrap_iter<*mut UniquePtrTask>>,
                        move_iterator<__wrap_iter<*mut UniquePtrTask>>,
                        (),
                    >(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__move_range_ptr_3(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_2::<move_iterator<__wrap_iter<*mut UniquePtrTask>>, ()>(
                            this, __first, dx, p,
                        );
                    }
                } else {
                    Self::__move_range_ptr_3(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_2::<move_iterator<__wrap_iter<*mut UniquePtrTask>>, ()>(
                        this, __first, __n, p,
                    );
                }
            } else {
                rt::object!(
                    v = __split_buffer::<UniquePtrTask>::construct(
                        Self::__recommend(this, Self::size(this).wrapping_add(__n as usize)),
                        rt::ptr_diff(p, VectorLayoutTask::__begin_ptr(&raw mut (*this).__layout)) as usize,
                        *VectorLayoutTask::__alloc(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<UniquePtrTask>::__construct_at_end_with_size_move_iterator::<
                    __wrap_iter<*mut UniquePtrTask>,
                >(v, __first, __n as usize);
                p = VectorLayoutTask::__relocate_with_pivot::<__split_buffer<UniquePtrTask>>(
                    &raw mut (*this).__layout,
                    v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }
}

impl VectorHistogramUpdate {
    #[inline]
    pub unsafe fn insert_with_last_histogram_update(
        this: *mut Self,
        __position: __wrap_iter<*const VariantTimedHistogramUpdate>,
        __first: __wrap_iter<*mut VariantTimedHistogramUpdate>,
        __last: __wrap_iter<*mut VariantTimedHistogramUpdate>,
    ) -> __wrap_iter<*mut VariantTimedHistogramUpdate> {
        Self::__insert_with_size_histogram_update(
            this,
            __position,
            __first,
            __last,
            distance_4::<__wrap_iter<*mut VariantTimedHistogramUpdate>, *mut VariantTimedHistogramUpdate>(
                __first, __last,
            ),
        )
    }

    #[inline]
    pub unsafe fn __insert_with_size_histogram_update(
        this: *mut Self,
        __position: __wrap_iter<*const VariantTimedHistogramUpdate>,
        __first: __wrap_iter<*mut VariantTimedHistogramUpdate>,
        __last: __wrap_iter<*mut VariantTimedHistogramUpdate>,
        __n: isize,
    ) -> __wrap_iter<*mut VariantTimedHistogramUpdate> {
        let mut p = VectorLayoutHistogramUpdate::__begin_ptr(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter::<VariantTimedHistogramUpdate>(__position, Self::begin(this)));
        if __n > 0 {
            if __n <= VectorLayoutHistogramUpdate::__remaining_capacity(&raw const (*this).__layout) as isize {
                let end = VectorLayoutHistogramUpdate::__end_ptr(&raw mut (*this).__layout);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next::<__wrap_iter<*mut VariantTimedHistogramUpdate>>(__first, dx);
                    Self::__construct_at_end_first_2::<
                        __wrap_iter<*mut VariantTimedHistogramUpdate>,
                        *mut VariantTimedHistogramUpdate,
                    >(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__move_range_ptr_6(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_2::<
                            __wrap_iter<*mut VariantTimedHistogramUpdate>,
                            *mut VariantTimedHistogramUpdate,
                        >(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range_ptr_6(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_2::<
                        __wrap_iter<*mut VariantTimedHistogramUpdate>,
                        *mut VariantTimedHistogramUpdate,
                    >(this, __first, __n, p);
                }
            } else {
                rt::object!(
                    v = __split_buffer::<VariantTimedHistogramUpdate>::construct(
                        Self::__recommend(this, Self::size(this).wrapping_add(__n as usize)),
                        rt::ptr_diff(p, VectorLayoutHistogramUpdate::__begin_ptr(&raw mut (*this).__layout)) as usize,
                        *VectorLayoutHistogramUpdate::__alloc(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<VariantTimedHistogramUpdate>::__construct_at_end_with_size_histogram_update(
                    v,
                    __first,
                    __n as usize,
                );
                p = VectorLayoutHistogramUpdate::__relocate_with_pivot::<__split_buffer<VariantTimedHistogramUpdate>>(
                    &raw mut (*this).__layout,
                    v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }
}

impl VectorWasmType {
    #[inline]
    pub unsafe fn insert_with_last_str_u8(
        this: *mut Self,
        __position: __wrap_iter<*const u8>,
        __first: *const i8,
        __last: *const i8,
    ) -> __wrap_iter<*mut u8> {
        Self::__insert_with_size_str(this, __position, __first, __last, distance::<*const i8>(__first, __last))
    }

    #[inline]
    pub unsafe fn insert_with_last_str_u8_2(
        this: *mut Self,
        __position: __wrap_iter<*const u8>,
        __first: *const u8,
        __last: *const u8,
    ) -> __wrap_iter<*mut u8> {
        Self::__insert_with_size_wrap_iter::<*const u8>(
            this,
            __position,
            __first,
            __last,
            distance::<*const u8>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn insert_with_last_i8_ptr___wrap_iter(
        this: *mut Self,
        __position: __wrap_iter<*const u8>,
        __first: __wrap_iter<*mut i8>,
        __last: __wrap_iter<*mut i8>,
    ) -> __wrap_iter<*mut u8> {
        Self::__insert_with_size_i8_ptr___wrap_iter(
            this,
            __position,
            __first,
            __last,
            distance_4::<__wrap_iter<*mut i8>, *mut i8>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn insert_with_last_str___wrap_iter(
        this: *mut Self,
        __position: __wrap_iter<*const u8>,
        __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*mut u8> {
        Self::__insert_with_size_str___wrap_iter(
            this,
            __position,
            __first,
            __last,
            distance_4::<__wrap_iter<*const i8>, *const i8>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn insert_with_last_str___wrap_iter_2(
        this: *mut Self,
        __position: __wrap_iter<*const u8>,
        __first: __wrap_iter<*const u8>,
        __last: __wrap_iter<*const u8>,
    ) -> __wrap_iter<*mut u8> {
        Self::__insert_with_size_wrap_iter::<__wrap_iter<*const u8>>(
            this,
            __position,
            __first,
            __last,
            distance_4::<__wrap_iter<*const u8>, *const u8>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn insert_with_last_u16_ptr___wrap_iter(
        this: *mut Self,
        __position: __wrap_iter<*const u8>,
        __first: __wrap_iter<*const u16>,
        __last: __wrap_iter<*const u16>,
    ) -> __wrap_iter<*mut u8> {
        Self::__insert_with_size_u16_ptr___wrap_iter(
            this,
            __position,
            __first,
            __last,
            distance_4::<__wrap_iter<*const u16>, *const u16>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn insert_with_last_u8_ptr(
        this: *mut Self,
        __position: __wrap_iter<*const u8>,
        __first: *mut u8,
        __last: *mut u8,
    ) -> __wrap_iter<*mut u8> {
        Self::__insert_with_size_wrap_iter::<*mut u8>(
            this,
            __position,
            __first,
            __last,
            distance::<*mut u8>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn insert_str(
        this: *mut Self,
        __position: __wrap_iter<*const u8>,
        __il: initializer_list<u8>,
    ) -> __wrap_iter<*mut u8> {
        Self::insert_with_last_str_u8_2(this, __position, __il.begin(), __il.end())
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked_i8_ptr___wrap_iter(
        this: *mut Self,
        mut __first: __wrap_iter<*mut i8>,
        __n: isize,
        mut __position: *mut u8,
    ) {
        let end_position = __position.offset(__n);
        while __position != end_position {
            {
                rt::local!(
                    tmp = __temp_value::<u8>::construct_u8_allocator_ref(
                        VectorLayoutWasmType::__alloc(&raw mut (*this).__layout),
                        *__first.deref()
                    )
                );
                *__position = *__temp_value::<u8>::get(tmp);
            }
            __position = __position.add(1);
            __wrap_iter::<*mut i8>::inc_2(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked_str(
        this: *mut Self,
        __first: *const u8,
        __n: isize,
        __position: *mut u8,
    ) {
        __copy_n_ptr::<u8>(__first, __n, __position);
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked_str___wrap_iter(
        this: *mut Self,
        __first: __wrap_iter<*const u8>,
        __n: isize,
        __position: *mut u8,
    ) {
        __copy_n_str::<u8>(__first, __n, __position);
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked_u8(this: *mut Self, __first: *mut u8, __n: isize, __position: *mut u8) {
        __copy_n_ptr_2::<u8>(__first, __n, __position);
    }

    #[inline]
    pub unsafe fn __construct_at_end_first_u8(
        this: *mut Self,
        __first: __wrap_iter<*const u16>,
        __last: __wrap_iter<*const u16>,
        __n: usize,
    ) {
        rt::scoped!(VectorConstructTransactionWasmType, tx = VectorConstructTransactionWasmType::new(this, __n));
        tx.__pos = __uninitialized_allocator_copy_u8(
            VectorLayoutWasmType::__alloc(&raw mut (*this).__layout),
            __first,
            __last,
            tx.__pos,
        );
    }

    #[inline]
    pub unsafe fn insert_str_usize(
        this: *mut Self,
        __position: __wrap_iter<*const u8>,
        mut __n: usize,
        __x: *const u8,
    ) -> __wrap_iter<*mut u8> {
        let mut p =
            VectorLayoutWasmType::__begin_ptr(&raw mut (*this).__layout)
                .offset(sub_wrap_iter_ptr_wrap_iter::<u8>(__position, Self::begin(this)));
        if __n > 0 {
            if __n <= VectorLayoutWasmType::__remaining_capacity(&raw const (*this).__layout) {
                let old_n = __n;
                let end = VectorLayoutWasmType::__end_ptr(&raw mut (*this).__layout);
                let old_last = end;
                if __n > rt::ptr_diff(end, p) as usize {
                    let cx = __n.wrapping_sub(rt::ptr_diff(end, p) as usize);
                    Self::__construct_at_end_with_x(this, cx, __x);
                    __n = __n.wrapping_sub(cx);
                }
                if __n > 0 {
                    Self::__move_range(this, p, old_last, p.add(old_n));
                    let mut xr = pointer_traits::<*const u8>::pointer_to(__x);
                    if __is_pointer_in_range::<u8>(p, end, __x) {
                        xr = xr.add(old_n);
                    }
                    fill_n::<*mut u8, usize, u8>(p, __n, xr);
                }
            } else {
                rt::object!(
                    v = __split_buffer::<u8>::construct_usize(
                        Self::__recommend(this, Self::size(this).wrapping_add(__n)),
                        rt::ptr_diff(p, VectorLayoutWasmType::__begin_ptr(&raw mut (*this).__layout)) as usize,
                        *VectorLayoutWasmType::__alloc(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<u8>::__construct_at_end_with_x(v, __n, __x);
                p = VectorLayoutWasmType::__relocate_with_pivot_split_buffer_ref_4(&raw mut (*this).__layout, v, p);
            }
        }
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn __insert_with_size_str(
        this: *mut Self,
        __position: __wrap_iter<*const u8>,
        __first: *const i8,
        __last: *const i8,
        __n: isize,
    ) -> __wrap_iter<*mut u8> {
        let mut p =
            VectorLayoutWasmType::__begin_ptr(&raw mut (*this).__layout)
                .offset(sub_wrap_iter_ptr_wrap_iter::<u8>(__position, Self::begin(this)));
        if __n > 0 {
            if __n <= VectorLayoutWasmType::__remaining_capacity(&raw const (*this).__layout) as isize {
                let end = VectorLayoutWasmType::__end_ptr(&raw mut (*this).__layout);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next::<*const i8>(__first, dx);
                    Self::__construct_at_end_first_9::<*const i8>(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__move_range(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked::<i8>(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked::<i8>(this, __first, __n, p);
                }
            } else {
                rt::object!(
                    v = __split_buffer::<u8>::construct_usize(
                        Self::__recommend(this, Self::size(this).wrapping_add(__n as usize)),
                        rt::ptr_diff(p, VectorLayoutWasmType::__begin_ptr(&raw mut (*this).__layout)) as usize,
                        *VectorLayoutWasmType::__alloc(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<u8>::__construct_at_end_with_size_str(v, __first, __n as usize);
                p = VectorLayoutWasmType::__relocate_with_pivot_split_buffer_ref_4(&raw mut (*this).__layout, v, p);
            }
        }
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn __insert_with_size_i8_ptr___wrap_iter(
        this: *mut Self,
        __position: __wrap_iter<*const u8>,
        __first: __wrap_iter<*mut i8>,
        __last: __wrap_iter<*mut i8>,
        __n: isize,
    ) -> __wrap_iter<*mut u8> {
        let mut p =
            VectorLayoutWasmType::__begin_ptr(&raw mut (*this).__layout)
                .offset(sub_wrap_iter_ptr_wrap_iter::<u8>(__position, Self::begin(this)));
        if __n > 0 {
            if __n <= VectorLayoutWasmType::__remaining_capacity(&raw const (*this).__layout) as isize {
                let end = VectorLayoutWasmType::__end_ptr(&raw mut (*this).__layout);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next::<__wrap_iter<*mut i8>>(__first, dx);
                    Self::__construct_at_end_first::<__wrap_iter<*mut i8>, *mut i8, ()>(
                        this,
                        m,
                        __last,
                        __n.wrapping_sub(dx) as usize,
                    );
                    if dx > 0 {
                        Self::__move_range(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_i8_ptr___wrap_iter(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_i8_ptr___wrap_iter(this, __first, __n, p);
                }
            } else {
                rt::object!(
                    v = __split_buffer::<u8>::construct_usize(
                        Self::__recommend(this, Self::size(this).wrapping_add(__n as usize)),
                        rt::ptr_diff(p, VectorLayoutWasmType::__begin_ptr(&raw mut (*this).__layout)) as usize,
                        *VectorLayoutWasmType::__alloc(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<u8>::__construct_at_end_with_size_i8_ptr___wrap_iter(v, __first, __n as usize);
                p = VectorLayoutWasmType::__relocate_with_pivot_split_buffer_ref_4(&raw mut (*this).__layout, v, p);
            }
        }
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn __insert_with_size_str___wrap_iter(
        this: *mut Self,
        __position: __wrap_iter<*const u8>,
        __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
        __n: isize,
    ) -> __wrap_iter<*mut u8> {
        let mut p =
            VectorLayoutWasmType::__begin_ptr(&raw mut (*this).__layout)
                .offset(sub_wrap_iter_ptr_wrap_iter::<u8>(__position, Self::begin(this)));
        if __n > 0 {
            if __n <= VectorLayoutWasmType::__remaining_capacity(&raw const (*this).__layout) as isize {
                let end = VectorLayoutWasmType::__end_ptr(&raw mut (*this).__layout);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next::<__wrap_iter<*const i8>>(__first, dx);
                    Self::__construct_at_end_first_9::<__wrap_iter<*const i8>>(
                        this,
                        m,
                        __last,
                        __n.wrapping_sub(dx) as usize,
                    );
                    if dx > 0 {
                        Self::__move_range(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_wrap_iter::<i8>(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_wrap_iter::<i8>(this, __first, __n, p);
                }
            } else {
                rt::object!(
                    v = __split_buffer::<u8>::construct_usize(
                        Self::__recommend(this, Self::size(this).wrapping_add(__n as usize)),
                        rt::ptr_diff(p, VectorLayoutWasmType::__begin_ptr(&raw mut (*this).__layout)) as usize,
                        *VectorLayoutWasmType::__alloc(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<u8>::__construct_at_end_with_size_str___wrap_iter(v, __first, __n as usize);
                p = VectorLayoutWasmType::__relocate_with_pivot_split_buffer_ref_4(&raw mut (*this).__layout, v, p);
            }
        }
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn __insert_with_size_u16_ptr___wrap_iter(
        this: *mut Self,
        __position: __wrap_iter<*const u8>,
        __first: __wrap_iter<*const u16>,
        __last: __wrap_iter<*const u16>,
        __n: isize,
    ) -> __wrap_iter<*mut u8> {
        let mut p =
            VectorLayoutWasmType::__begin_ptr(&raw mut (*this).__layout)
                .offset(sub_wrap_iter_ptr_wrap_iter::<u8>(__position, Self::begin(this)));
        if __n > 0 {
            if __n <= VectorLayoutWasmType::__remaining_capacity(&raw const (*this).__layout) as isize {
                let end = VectorLayoutWasmType::__end_ptr(&raw mut (*this).__layout);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next::<__wrap_iter<*const u16>>(__first, dx);
                    Self::__construct_at_end_first_u8(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__move_range(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_wrap_iter::<u16>(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_wrap_iter::<u16>(this, __first, __n, p);
                }
            } else {
                rt::object!(
                    v = __split_buffer::<u8>::construct_usize(
                        Self::__recommend(this, Self::size(this).wrapping_add(__n as usize)),
                        rt::ptr_diff(p, VectorLayoutWasmType::__begin_ptr(&raw mut (*this).__layout)) as usize,
                        *VectorLayoutWasmType::__alloc(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<u8>::__construct_at_end_with_size_u16(v, __first, __n as usize);
                p = VectorLayoutWasmType::__relocate_with_pivot_split_buffer_ref_4(&raw mut (*this).__layout, v, p);
            }
        }
        Self::__make_iter(this, p)
    }
}

impl VectorWasmCodePtrAllocator {
    #[inline]
    pub unsafe fn insert_with_last_wasm_code(
        this: *mut Self,
        __position: __wrap_iter<*const *mut WasmCode>,
        __first: *mut *mut WasmCode,
        __last: *mut *mut WasmCode,
    ) -> __wrap_iter<*mut *mut WasmCode> {
        Self::__insert_with_size::<*mut *mut WasmCode, *mut *mut WasmCode, ()>(
            this,
            __position,
            __first,
            __last,
            distance::<*mut *mut WasmCode>(__first, __last),
        )
    }
}

impl VectorPersistentNode {
    #[inline]
    pub unsafe fn __destruct_at_end_persistent_node(this: *mut Self, __new_last: *mut UniquePtrPersistentNode) {
        Self::__base_destruct_at_end_unique_ptr_ptr_2(this, __new_last);
    }

    #[inline]
    pub unsafe fn erase_wrap_iter_persistent_node(
        this: *mut Self,
        __first: __wrap_iter<*const UniquePtrPersistentNode>,
        __last: __wrap_iter<*const UniquePtrPersistentNode>,
    ) -> __wrap_iter<*mut UniquePtrPersistentNode> {
        rt::check!(le_2(cmp::<UniquePtrPersistentNode>(__first, __last), CmpUnspecifiedParam { _empty: 0 }), __libcpp_verbose_abort(c"%s".as_ptr(), c"vector.h:1114: libc++ Hardening assertion __first <= __last failed: vector::erase(first, last) called with invalid range\n".as_ptr()));
        let p = VectorLayoutPersistentNode::__begin_ptr(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter::<UniquePtrPersistentNode>(__first, Self::begin(this)));
        if !eq_wrap_iter_wrap_iter::<UniquePtrPersistentNode>(__first, __last) {
            Self::__destruct_at_end_persistent_node(
                this,
                move_persistent_node(
                    p.offset(sub_wrap_iter::<UniquePtrPersistentNode>(__last, __first)),
                    VectorLayoutPersistentNode::__end_ptr(&raw mut (*this).__layout),
                    p,
                ),
            );
        }
        Self::__make_iter(this, p)
    }
}

impl rt::Destroy for VectorRehashEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorRehashEntry) { VectorRehashEntry::destroy(this) }
}

impl rt::Destroy for VectorFastIterateArrayEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorFastIterateArrayEntry) { VectorFastIterateArrayEntry::destroy(this) }
}

impl rt::Destroy for VectorRehashEntry_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorRehashEntry_2) { VectorRehashEntry_2::destroy(this) }
}

impl rt::Destroy for VectorLoopHeader {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorLoopHeader) { VectorLoopHeader::destroy(this) }
}

impl rt::Destroy for VectorStackTraceDebugDetails {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStackTraceDebugDetails) { VectorStackTraceDebugDetails::destroy_2(this) }
}

impl rt::Destroy for VectorI8PtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI8PtrAllocator) { VectorI8PtrAllocator::destroy(this) }
}

impl rt::Destroy for VectorI8Allocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI8Allocator) { VectorI8Allocator::destroy(this) }
}

impl rt::Destroy for VectorU16Allocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorU16Allocator) { VectorU16Allocator::destroy(this) }
}

impl rt::Destroy for VectorStrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStrAllocator) { VectorStrAllocator::destroy(this) }
}

impl rt::Destroy for VectorCpuProfileNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorCpuProfileNode) { VectorCpuProfileNode::destroy(this) }
}

impl rt::Destroy for VectorMapUnionHandleTemplateHashMapEntryPtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorMapUnionHandleTemplateHashMapEntryPtrAllocator) {
        VectorMapUnionHandleTemplateHashMapEntryPtrAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorProfileNodePtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorProfileNodePtrAllocator) { VectorProfileNodePtrAllocator::destroy(this) }
}

impl rt::Destroy for VectorCompilationDependency {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorCompilationDependency) { VectorCompilationDependency::destroy(this) }
}

impl rt::Destroy for VectorCustomSpaceIndex {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorCustomSpaceIndex) { VectorCustomSpaceIndex::destroy(this) }
}

impl rt::Destroy for VectorSweepingState {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSweepingState) { VectorSweepingState::destroy_2(this) }
}

impl rt::Destroy for VectorBasePage {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorBasePage) { VectorBasePage::destroy(this) }
}

impl rt::Destroy for VectorPageMemoryRegion {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorPageMemoryRegion) { VectorPageMemoryRegion::destroy(this) }
}

impl rt::Destroy for VectorPreFinalizer {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorPreFinalizer) { VectorPreFinalizer::destroy(this) }
}

impl rt::Destroy for VectorF64Allocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorF64Allocator) { VectorF64Allocator::destroy(this) }
}

impl rt::Destroy for VectorF32Allocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorF32Allocator) { VectorF32Allocator::destroy(this) }
}

impl rt::Destroy for VectorLocale {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorLocale) { VectorLocale::destroy_locale(this) }
}

impl rt::Destroy for VectorMeasureUnit {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorMeasureUnit) { VectorMeasureUnit::destroy_measure_unit(this) }
}

impl rt::Destroy for VectorUnicodeString {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorUnicodeString) { VectorUnicodeString::destroy_unicode_string(this) }
}

impl rt::Destroy for VectorI32Allocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI32Allocator) { VectorI32Allocator::destroy(this) }
}

impl rt::Destroy for VectorIsizeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorIsizeAllocator) { VectorIsizeAllocator::destroy(this) }
}

impl rt::Destroy for VectorWasmType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorWasmType) { VectorWasmType::destroy(this) }
}

impl rt::Destroy for VectorI16Allocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI16Allocator) { VectorI16Allocator::destroy(this) }
}

impl rt::Destroy for VectorStringValueTypeTreeConstIteratorMapConstIteratorAllocatorOrderedStats {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringValueTypeTreeConstIteratorMapConstIteratorAllocatorOrderedStats) {
        VectorStringValueTypeTreeConstIteratorMapConstIteratorAllocatorOrderedStats::destroy(this)
    }
}

impl rt::Destroy for VectorStringValueTypeTreeConstIteratorMapConstIteratorAllocatorPhaseStats {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringValueTypeTreeConstIteratorMapConstIteratorAllocatorPhaseStats) {
        VectorStringValueTypeTreeConstIteratorMapConstIteratorAllocatorPhaseStats::destroy(this)
    }
}

impl rt::Destroy for VectorI8StateAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI8StateAllocator) { VectorI8StateAllocator::destroy_2(this) }
}

impl rt::Destroy for VectorVoidPtrPairAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorVoidPtrPairAllocator) { VectorVoidPtrPairAllocator::destroy(this) }
}

impl rt::Destroy for VectorI32PairAllocatorI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI32PairAllocatorI32) { VectorI32PairAllocatorI32::destroy(this) }
}

impl rt::Destroy for VectorI32PairAllocatorLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI32PairAllocatorLabel) { VectorI32PairAllocatorLabel::destroy(this) }
}

impl rt::Destroy for VectorI32PairAllocatorString16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI32PairAllocatorString16) { VectorI32PairAllocatorString16::destroy_2(this) }
}

impl rt::Destroy for VectorTaskRunner {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorTaskRunner) { VectorTaskRunner::destroy_5(this) }
}

impl rt::Destroy for VectorNativeModuleSharedPtrPairAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorNativeModuleSharedPtrPairAllocator) {
        VectorNativeModuleSharedPtrPairAllocator::destroy_6(this)
    }
}

impl rt::Destroy for VectorStringPairAllocatorF64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringPairAllocatorF64) { VectorStringPairAllocatorF64::destroy_6(this) }
}

impl rt::Destroy for VectorU32PairAllocatorU32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorU32PairAllocatorU32) { VectorU32PairAllocatorU32::destroy(this) }
}

impl rt::Destroy for VectorUsizePairAllocatorU32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorUsizePairAllocatorU32) { VectorUsizePairAllocatorU32::destroy(this) }
}

impl rt::Destroy for VectorUsizePairAllocatorUsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorUsizePairAllocatorUsize) { VectorUsizePairAllocatorUsize::destroy(this) }
}

impl rt::Destroy for VectorUsizePairAllocatorNormalPage {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorUsizePairAllocatorNormalPage) {
        VectorUsizePairAllocatorNormalPage::destroy(this)
    }
}

impl rt::Destroy for VectorContextGlobalPairAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorContextGlobalPairAllocator) { VectorContextGlobalPairAllocator::destroy_6(this) }
}

impl rt::Destroy for VectorGlobalHandlesNodePtrPairAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorGlobalHandlesNodePtrPairAllocator) {
        VectorGlobalHandlesNodePtrPairAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorAccessorPairHandlePairAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorAccessorPairHandlePairAllocator) {
        VectorAccessorPairHandlePairAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorSharedFunctionInfoHandlePairAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSharedFunctionInfoHandlePairAllocator) {
        VectorSharedFunctionInfoHandlePairAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorParallelWorkItem {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorParallelWorkItem) { VectorParallelWorkItem::destroy(this) }
}

impl rt::Destroy for VectorVariablePtrPairAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorVariablePtrPairAllocator) { VectorVariablePtrPairAllocator::destroy(this) }
}

impl rt::Destroy for VectorString16PairAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorString16PairAllocator) { VectorString16PairAllocator::destroy_5(this) }
}

impl rt::Destroy for VectorBackingStore {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorBackingStore) { VectorBackingStore::destroy_2(this) }
}

impl rt::Destroy for VectorBackingStore_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorBackingStore_2) { VectorBackingStore_2::destroy_2(this) }
}

impl rt::Destroy for VectorNativeModuleSharedPtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorNativeModuleSharedPtrAllocator) {
        VectorNativeModuleSharedPtrAllocator::destroy_2(this)
    }
}

impl rt::Destroy for VectorStackFrame {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStackFrame) { VectorStackFrame::destroy_2(this) }
}

impl rt::Destroy for VectorV8DebuggerScriptSharedPtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorV8DebuggerScriptSharedPtrAllocator) {
        VectorV8DebuggerScriptSharedPtrAllocator::destroy_2(this)
    }
}

impl rt::Destroy for VectorStringViewAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringViewAllocator) { VectorStringViewAllocator::destroy(this) }
}

impl rt::Destroy for VectorStrTupleAllocatorUsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStrTupleAllocatorUsize) { VectorStrTupleAllocatorUsize::destroy(this) }
}

impl rt::Destroy for VectorU32TupleAllocatorU32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorU32TupleAllocatorU32) { VectorU32TupleAllocatorU32::destroy(this) }
}

impl rt::Destroy for VectorFlagPtrTupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorFlagPtrTupleAllocator) { VectorFlagPtrTupleAllocator::destroy(this) }
}

impl rt::Destroy for VectorHeapObjectTaggedTupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorHeapObjectTaggedTupleAllocator) {
        VectorHeapObjectTaggedTupleAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorI8ArrayUniquePtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI8ArrayUniquePtrAllocator) { VectorI8ArrayUniquePtrAllocator::destroy_2(this) }
}

impl rt::Destroy for VectorCustomSpaceBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorCustomSpaceBase) { VectorCustomSpaceBase::destroy_2(this) }
}

impl rt::Destroy for VectorTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorTask) { VectorTask::destroy_2(this) }
}

impl rt::Destroy for VectorEvacuator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorEvacuator) { VectorEvacuator::destroy_14(this) }
}

impl rt::Destroy for VectorScavenger {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorScavenger) { VectorScavenger::destroy_12(this) }
}

impl rt::Destroy for VectorTurbofanCompilationJob {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorTurbofanCompilationJob) { VectorTurbofanCompilationJob::destroy_2(this) }
}

impl rt::Destroy for VectorUpdatingItem {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorUpdatingItem) { VectorUpdatingItem::destroy_2(this) }
}

impl rt::Destroy for VectorAsyncCompileJob {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorAsyncCompileJob) { VectorAsyncCompileJob::destroy_12(this) }
}

impl rt::Destroy for VectorV8DebuggerScriptUniquePtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorV8DebuggerScriptUniquePtrAllocator) {
        VectorV8DebuggerScriptUniquePtrAllocator::destroy_12(this)
    }
}

impl rt::Destroy for VectorSearchMatch {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSearchMatch) { VectorSearchMatch::destroy_2(this) }
}

impl rt::Destroy for VectorSearchMatch_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSearchMatch_2) { VectorSearchMatch_2::destroy_2(this) }
}

impl rt::Destroy for VectorDomain {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorDomain) { VectorDomain::destroy_2(this) }
}

impl rt::Destroy for VectorDomain_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorDomain_2) { VectorDomain_2::destroy_2(this) }
}

impl rt::Destroy for VectorHeapObjectTaggedUnorderedMapAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorHeapObjectTaggedUnorderedMapAllocator) {
        VectorHeapObjectTaggedUnorderedMapAllocator::destroy_heap_object(this)
    }
}

impl rt::Destroy for VectorHistogramUpdate {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorHistogramUpdate) { VectorHistogramUpdate::destroy(this) }
}

impl rt::Destroy for VectorU16VectorAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorU16VectorAllocator) { VectorU16VectorAllocator::destroy_2(this) }
}

impl rt::Destroy for VectorPartVectorAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorPartVectorAllocator) { VectorPartVectorAllocator::destroy_16(this) }
}

impl rt::Destroy for VectorNativeModuleWeakPtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorNativeModuleWeakPtrAllocator) {
        VectorNativeModuleWeakPtrAllocator::destroy_2(this)
    }
}

impl rt::Destroy for VectorU32Allocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorU32Allocator) { VectorU32Allocator::destroy(this) }
}

impl rt::Destroy for VectorAllocationProfileAllocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorAllocationProfileAllocation) { VectorAllocationProfileAllocation::destroy(this) }
}

impl rt::Destroy for VectorAllocationProfileSample {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorAllocationProfileSample) { VectorAllocationProfileSample::destroy(this) }
}

impl rt::Destroy for VectorCpuProfileDeoptFrame {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorCpuProfileDeoptFrame) { VectorCpuProfileDeoptFrame::destroy(this) }
}

impl rt::Destroy for VectorLineTick {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorLineTick) { VectorLineTick::destroy(this) }
}

impl rt::Destroy for VectorObjectGlobalAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorObjectGlobalAllocator) { VectorObjectGlobalAllocator::destroy_2(this) }
}

impl rt::Destroy for VectorStringGlobalAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringGlobalAllocator) { VectorStringGlobalAllocator::destroy_2(this) }
}

impl rt::Destroy for VectorScriptGlobalAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorScriptGlobalAllocator) { VectorScriptGlobalAllocator::destroy_2(this) }
}

impl rt::Destroy for VectorHeapStatsUpdate {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorHeapStatsUpdate) { VectorHeapStatsUpdate::destroy(this) }
}

impl rt::Destroy for VectorLineInfoT {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorLineInfoT) { VectorLineInfoT::destroy(this) }
}

impl rt::Destroy for VectorValueLocalAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorValueLocalAllocator) { VectorValueLocalAllocator::destroy(this) }
}

impl rt::Destroy for VectorStartupData {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStartupData) { VectorStartupData::destroy(this) }
}

impl rt::Destroy for VectorAddressRegion {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorAddressRegion) { VectorAddressRegion::destroy(this) }
}

impl rt::Destroy for VectorOpIndex {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorOpIndex) { VectorOpIndex::destroy_2(this) }
}

impl rt::Destroy for VectorI8VectorAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI8VectorAllocator) { VectorI8VectorAllocator::destroy(this) }
}

impl rt::Destroy for VectorBreakLocationAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorBreakLocationAllocator) { VectorBreakLocationAllocator::destroy(this) }
}

impl rt::Destroy for VectorDebugSymbolsAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorDebugSymbolsAllocator) { VectorDebugSymbolsAllocator::destroy(this) }
}

impl rt::Destroy for VectorPartAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorPartAllocator) { VectorPartAllocator::destroy_2(this) }
}

impl rt::Destroy for VectorPatternData {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorPatternData) { VectorPatternData::destroy_pattern_data(this) }
}

impl rt::Destroy for VectorPatternItem {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorPatternItem) { VectorPatternItem::destroy_pattern_item(this) }
}

impl rt::Destroy for VectorPatternMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorPatternMap) { VectorPatternMap::destroy_pattern_map(this) }
}

impl rt::Destroy for VectorSharedFunctionInfoAndCount {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSharedFunctionInfoAndCount) { VectorSharedFunctionInfoAndCount::destroy(this) }
}

impl rt::Destroy for VectorBreakLocationAllocator_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorBreakLocationAllocator_2) { VectorBreakLocationAllocator_2::destroy(this) }
}

impl rt::Destroy for VectorCodeEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorCodeEntry) { VectorCodeEntry::destroy(this) }
}

impl rt::Destroy for VectorCodeEntryAndPosition {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorCodeEntryAndPosition) { VectorCodeEntryAndPosition::destroy(this) }
}

impl rt::Destroy for VectorCoverageBlock {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorCoverageBlock) { VectorCoverageBlock::destroy(this) }
}

impl rt::Destroy for VectorDeoptimizationLiteral {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorDeoptimizationLiteral) { VectorDeoptimizationLiteral::destroy(this) }
}

impl rt::Destroy for VectorElementsKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorElementsKind) { VectorElementsKind::destroy(this) }
}

impl rt::Destroy for VectorBuiltinLookupEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorBuiltinLookupEntry) { VectorBuiltinLookupEntry::destroy(this) }
}

impl rt::Destroy for VectorLayoutDescription {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorLayoutDescription) { VectorLayoutDescription::destroy(this) }
}

impl rt::Destroy for VectorFinalizeUnoptimizedCompilationData {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorFinalizeUnoptimizedCompilationData) {
        VectorFinalizeUnoptimizedCompilationData::destroy(this)
    }
}

impl rt::Destroy for VectorFunctionLiteral {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorFunctionLiteral) { VectorFunctionLiteral::destroy(this) }
}

impl rt::Destroy for VectorHeapObjectHandleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorHeapObjectHandleAllocator) { VectorHeapObjectHandleAllocator::destroy(this) }
}

impl rt::Destroy for VectorJSFunctionHandleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorJSFunctionHandleAllocator) { VectorJSFunctionHandleAllocator::destroy(this) }
}

impl rt::Destroy for VectorJSTypedArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorJSTypedArray) { VectorJSTypedArray::destroy(this) }
}

impl rt::Destroy for VectorNativeContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorNativeContext) { VectorNativeContext::destroy(this) }
}

impl rt::Destroy for VectorPrototypeInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorPrototypeInfo) { VectorPrototypeInfo::destroy(this) }
}

impl rt::Destroy for VectorScriptHandleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorScriptHandleAllocator) { VectorScriptHandleAllocator::destroy(this) }
}

impl rt::Destroy for VectorSharedFunctionInfoHandleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSharedFunctionInfoHandleAllocator) {
        VectorSharedFunctionInfoHandleAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorIsCompiledScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorIsCompiledScope) { VectorIsCompiledScope::destroy(this) }
}

impl rt::Destroy for VectorIsolate_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorIsolate_2) { VectorIsolate_2::destroy(this) }
}

impl rt::Destroy for VectorMachineRepresentation {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorMachineRepresentation) { VectorMachineRepresentation::destroy(this) }
}

impl rt::Destroy for VectorMachineType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorMachineType) { VectorMachineType::destroy(this) }
}

impl rt::Destroy for VectorPooledVirtualMemory {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorPooledVirtualMemory) { VectorPooledVirtualMemory::destroy_2(this) }
}

impl rt::Destroy for VectorMutablePage {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorMutablePage) { VectorMutablePage::destroy(this) }
}

impl rt::Destroy for VectorNormalPage_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorNormalPage_2) { VectorNormalPage_2::destroy(this) }
}

impl rt::Destroy for VectorNumberFormatSpan {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorNumberFormatSpan) { VectorNumberFormatSpan::destroy(this) }
}

impl rt::Destroy for VectorPerClientSafepointData {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorPerClientSafepointData) { VectorPerClientSafepointData::destroy_2(this) }
}

impl rt::Destroy for VectorPinnedObjectEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorPinnedObjectEntry) { VectorPinnedObjectEntry::destroy(this) }
}

impl rt::Destroy for VectorPooledPage {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorPooledPage) { VectorPooledPage::destroy_2(this) }
}

impl rt::Destroy for VectorPosition {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorPosition) { VectorPosition::destroy(this) }
}

impl rt::Destroy for VectorPrivateMember {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorPrivateMember) { VectorPrivateMember::destroy(this) }
}

impl rt::Destroy for VectorPropertyDescriptorAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorPropertyDescriptorAllocator) { VectorPropertyDescriptorAllocator::destroy(this) }
}

impl rt::Destroy for VectorExternalPointerRegistryEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorExternalPointerRegistryEntry) {
        VectorExternalPointerRegistryEntry::destroy(this)
    }
}

impl rt::Destroy for VectorTrustedPointerRegistryEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorTrustedPointerRegistryEntry) { VectorTrustedPointerRegistryEntry::destroy(this) }
}

impl rt::Destroy for VectorScopePtrAllocator_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorScopePtrAllocator_2) { VectorScopePtrAllocator_2::destroy(this) }
}

impl rt::Destroy for VectorSegmentedTableSegment {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSegmentedTableSegment) { VectorSegmentedTableSegment::destroy(this) }
}

impl rt::Destroy for VectorSegmentedTableSegment_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSegmentedTableSegment_2) { VectorSegmentedTableSegment_2::destroy(this) }
}

impl rt::Destroy for VectorSegmentedTableSegment_3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSegmentedTableSegment_3) { VectorSegmentedTableSegment_3::destroy(this) }
}

impl rt::Destroy for VectorSegmentedTableSegment_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSegmentedTableSegment_4) { VectorSegmentedTableSegment_4::destroy(this) }
}

impl rt::Destroy for VectorSerializeEmbedderFieldsCallback {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSerializeEmbedderFieldsCallback) {
        VectorSerializeEmbedderFieldsCallback::destroy(this)
    }
}

impl rt::Destroy for VectorSnapshotData {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSnapshotData) { VectorSnapshotData::destroy(this) }
}

impl rt::Destroy for VectorSourcePositionInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSourcePositionInfo) { VectorSourcePositionInfo::destroy(this) }
}

impl rt::Destroy for VectorContextTaggedAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorContextTaggedAllocator) { VectorContextTaggedAllocator::destroy(this) }
}

impl rt::Destroy for VectorHeapObjectTaggedAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorHeapObjectTaggedAllocator) { VectorHeapObjectTaggedAllocator::destroy(this) }
}

impl rt::Destroy for VectorSharedFunctionInfoTaggedAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSharedFunctionInfoTaggedAllocator) {
        VectorSharedFunctionInfoTaggedAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorWeakArrayList {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorWeakArrayList) { VectorWeakArrayList::destroy(this) }
}

impl rt::Destroy for VectorTranslatedFrameIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorTranslatedFrameIterator) { VectorTranslatedFrameIterator::destroy(this) }
}

impl rt::Destroy for VectorVariablePtrAllocator_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorVariablePtrAllocator_2) { VectorVariablePtrAllocator_2::destroy(this) }
}

impl rt::Destroy for VectorMarkingItem {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorMarkingItem) { VectorMarkingItem::destroy(this) }
}

impl rt::Destroy for VectorBasicBlockPtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorBasicBlockPtrAllocator) { VectorBasicBlockPtrAllocator::destroy(this) }
}

impl rt::Destroy for VectorCaseInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorCaseInfo) { VectorCaseInfo::destroy(this) }
}

impl rt::Destroy for VectorEdge {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorEdge) { VectorEdge::destroy(this) }
}

impl rt::Destroy for VectorMoveOperands {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorMoveOperands) { VectorMoveOperands::destroy(this) }
}

impl rt::Destroy for VectorNodePtrAllocator_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorNodePtrAllocator_2) { VectorNodePtrAllocator_2::destroy(this) }
}

impl rt::Destroy for VectorTypeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorTypeAllocator) { VectorTypeAllocator::destroy(this) }
}

impl rt::Destroy for VectorBasicBlockPtrAllocator_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorBasicBlockPtrAllocator_2) { VectorBasicBlockPtrAllocator_2::destroy(this) }
}

impl rt::Destroy for VectorDeferredCodeInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorDeferredCodeInfo) { VectorDeferredCodeInfo::destroy(this) }
}

impl rt::Destroy for VectorVirtualObject_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorVirtualObject_2) { VectorVirtualObject_2::destroy(this) }
}

impl rt::Destroy for VectorCustomSectionOffset {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorCustomSectionOffset) { VectorCustomSectionOffset::destroy(this) }
}

impl rt::Destroy for VectorDebugSideTableEntry_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorDebugSideTableEntry_2) { VectorDebugSideTableEntry_2::destroy_2(this) }
}

impl rt::Destroy for VectorEntryValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorEntryValue) { VectorEntryValue::destroy(this) }
}

impl rt::Destroy for VectorDeserializationUnit {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorDeserializationUnit) { VectorDeserializationUnit::destroy_2(this) }
}

impl rt::Destroy for VectorModuleTypeIndex {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorModuleTypeIndex) { VectorModuleTypeIndex::destroy(this) }
}

impl rt::Destroy for VectorUnpublishedWasmCode {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorUnpublishedWasmCode) { VectorUnpublishedWasmCode::destroy_2(this) }
}

impl rt::Destroy for VectorValueTypeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorValueTypeAllocator) { VectorValueTypeAllocator::destroy(this) }
}

impl rt::Destroy for VectorWasmCodePtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorWasmCodePtrAllocator) { VectorWasmCodePtrAllocator::destroy(this) }
}

impl rt::Destroy for VectorWasmCompilationResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorWasmCompilationResult) { VectorWasmCompilationResult::destroy_2(this) }
}

impl rt::Destroy for VectorWasmCompilationUnit {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorWasmCompilationUnit) { VectorWasmCompilationUnit::destroy(this) }
}

impl rt::Destroy for VectorWasmExport {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorWasmExport) { VectorWasmExport::destroy(this) }
}

impl rt::Destroy for VectorWasmFunctionBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorWasmFunctionBuilder) { VectorWasmFunctionBuilder::destroy(this) }
}

impl rt::Destroy for VectorWasmInitExpr {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorWasmInitExpr) { VectorWasmInitExpr::destroy(this) }
}

impl rt::Destroy for VectorWellKnownImport {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorWellKnownImport) { VectorWellKnownImport::destroy(this) }
}

impl rt::Destroy for VectorSampler {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSampler) { VectorSampler::destroy(this) }
}

impl rt::Destroy for VectorEntryMirror {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorEntryMirror) { VectorEntryMirror::destroy_2(this) }
}

impl rt::Destroy for VectorInternalPropertyMirror {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorInternalPropertyMirror) { VectorInternalPropertyMirror::destroy_2(this) }
}

impl rt::Destroy for VectorPrivatePropertyMirror {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorPrivatePropertyMirror) { VectorPrivatePropertyMirror::destroy_2(this) }
}

impl rt::Destroy for VectorPropertyMirror {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorPropertyMirror) { VectorPropertyMirror::destroy_2(this) }
}

impl rt::Destroy for VectorString16Allocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorString16Allocator) { VectorString16Allocator::destroy_2(this) }
}

impl rt::Destroy for VectorV8StackFrame {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorV8StackFrame) { VectorV8StackFrame::destroy(this) }
}

impl rt::Destroy for VectorV8URLBreakpoint {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorV8URLBreakpoint) { VectorV8URLBreakpoint::destroy(this) }
}

impl rt::Destroy for VectorFnAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorFnAllocator) { VectorFnAllocator::destroy(this) }
}

impl VectorCsubMatch {
    #[inline]
    pub unsafe fn assign_x_csub_match(this: *mut Self, __x: *const Self) -> *mut Self {
        if this as *const Self != __x {
            Self::assign_first_ptr_4(
                this,
                VectorLayoutCsubMatch::__begin_ptr_const(&raw const (*__x).__layout),
                VectorLayoutCsubMatch::__end_ptr_const(&raw const (*__x).__layout),
            );
        }
        this
    }

    #[inline]
    pub unsafe fn assign_usize_csub_match(this: *mut Self, __n: usize, __u: *const sub_match<*const i8>) {
        if __n <= Self::capacity(this) {
            let s = Self::size(this);
            fill_n_ptr::<sub_match<*const i8>>(
                VectorLayoutCsubMatch::__begin_ptr(&raw mut (*this).__layout),
                __n.min(s),
                __u,
            );
            if __n > s {
                Self::__construct_at_end_with_x_2(this, __n.wrapping_sub(s), __u);
            } else {
                Self::__destruct_at_end(this, VectorLayoutCsubMatch::__begin_ptr(&raw mut (*this).__layout).add(__n));
            }
        } else {
            Self::__vdeallocate(this);
            Self::__vallocate(this, Self::__recommend(this, __n));
            Self::__construct_at_end_with_x_2(this, __n, __u);
        }
    }

    #[inline]
    pub unsafe fn resize_with_x_csub_match(this: *mut Self, __new_size: usize, __x: *const sub_match<*const i8>) {
        let current_size = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__construct_at_end_with_x_2(this, __new_size.wrapping_sub(current_size), __x);
            } else {
                rt::object!(
                    v = __split_buffer::<sub_match<*const i8>>::construct(
                        Self::__recommend(this, __new_size),
                        current_size,
                        *VectorLayoutCsubMatch::__alloc(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<sub_match<*const i8>>::__construct_at_end_with_x_csub_match(
                    v,
                    __new_size.wrapping_sub(current_size),
                    __x,
                );
                VectorLayoutCsubMatch::__relocate_split_buffer_ref_7(&raw mut (*this).__layout, v);
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end(
                this,
                VectorLayoutCsubMatch::__begin_ptr(&raw mut (*this).__layout).add(__new_size),
            );
        }
    }
}

impl VectorPageStatistics {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_page_statistics(this: *mut Self) -> *mut PageStatistics {
        rt::object!(
            v = __split_buffer::<PageStatistics>::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutPageStatistics::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutPageStatistics::end(v as *mut SplitBufferSizeLayoutPageStatistics);
        allocator_traits::<allocator<PageStatistics>>::construct_allocator_ref(
            *VectorLayoutPageStatistics::__alloc(&raw mut (*this).__layout),
            end,
        );
        end = end.add(1);
        SplitBufferSizeLayoutPageStatistics::__set_sentinel(v as *mut SplitBufferSizeLayoutPageStatistics, end);
        VectorLayoutPageStatistics::__relocate_split_buffer_ref_3(&raw mut (*this).__layout, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_page_statistics(this: *mut Self) -> *mut PageStatistics {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<PageStatistics>>::construct_allocator_ref(
                *VectorLayoutPageStatistics::__alloc(&raw mut (*this).__layout),
                VectorLayoutPageStatistics::__end_ptr(&raw mut (*this).__layout),
            );
            VectorLayoutPageStatistics::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_page_statistics(this);
        }
        VectorLayoutPageStatistics::__end_ptr(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorWorklistLocal {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_heap_object_tagged_worklist_ref(
        this: *mut Self,
        __args: *mut Worklist<TaggedHeapObject, 64>,
    ) -> *mut WorklistLocal<TaggedHeapObject, 64> {
        rt::object!(
            v = SplitBufferWorklistLocal::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutWorklistLocal::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutWorklistLocal::end(v as *mut SplitBufferSizeLayoutWorklistLocal);
        allocator_traits::<AllocatorWorklistLocal>::construct_allocator_ref_6::<
            WorklistLocal<TaggedHeapObject, 64>,
            *mut Worklist<TaggedHeapObject, 64>,
            false,
        >(*VectorLayoutWorklistLocal::__alloc(&raw mut (*this).__layout), end, __args);
        end = end.add(1);
        SplitBufferSizeLayoutWorklistLocal::__set_sentinel(v as *mut SplitBufferSizeLayoutWorklistLocal, end);
        VectorLayoutWorklistLocal::__relocate_split_buffer_ref_6(&raw mut (*this).__layout, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_heap_object_tagged_worklist_ref(
        this: *mut Self,
        __args: *mut Worklist<TaggedHeapObject, 64>,
    ) -> *mut WorklistLocal<TaggedHeapObject, 64> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<AllocatorWorklistLocal>::construct_allocator_ref_6::<
                WorklistLocal<TaggedHeapObject, 64>,
                *mut Worklist<TaggedHeapObject, 64>,
                false,
            >(
                *VectorLayoutWorklistLocal::__alloc(&raw mut (*this).__layout),
                VectorLayoutWorklistLocal::__end_ptr(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutWorklistLocal::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_heap_object_tagged_worklist_ref(this, __args);
        }
        VectorLayoutWorklistLocal::__end_ptr(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorU32PairAllocatorCallTargetVector {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_u32(
        this: *mut Self,
        __args: u32,
        __args_2: *mut SmallVector<CallTarget, 4>,
    ) -> *mut PairU32CallTargetVector {
        rt::object!(
            v = __split_buffer::<PairU32CallTargetVector>::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutU32PairAllocatorCallTargetVector::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutU32PairAllocatorCallTargetVector::end(
            v as *mut SplitBufferSizeLayoutU32PairAllocatorCallTargetVector,
        );
        allocator_traits::<allocator<PairU32CallTargetVector>>::construct_u32_pair_ptr::<{ INLINE_SIZE_4 }>(
            *VectorLayoutU32PairAllocatorCallTargetVector::__alloc(&raw mut (*this).__layout),
            end,
            __args,
            __args_2,
        );
        end = end.add(1);
        SplitBufferSizeLayoutU32PairAllocatorCallTargetVector::__set_sentinel(
            v as *mut SplitBufferSizeLayoutU32PairAllocatorCallTargetVector,
            end,
        );
        VectorLayoutU32PairAllocatorCallTargetVector::__relocate_split_buffer_ref_8::<32, { INLINE_SIZE_4 }>(
            &raw mut (*this).__layout,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_u32(
        this: *mut Self,
        __args: u32,
        __args_2: *mut SmallVector<CallTarget, 4>,
    ) -> *mut PairU32CallTargetVector {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<PairU32CallTargetVector>>::construct_u32_pair_ptr::<{ INLINE_SIZE_4 }>(
                *VectorLayoutU32PairAllocatorCallTargetVector::__alloc(&raw mut (*this).__layout),
                VectorLayoutU32PairAllocatorCallTargetVector::__end_ptr(&raw mut (*this).__layout),
                __args,
                __args_2,
            );
            VectorLayoutU32PairAllocatorCallTargetVector::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_u32(this, __args, __args_2);
        }
        VectorLayoutU32PairAllocatorCallTargetVector::__end_ptr(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorContextGlobalPairAllocator {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_context(
        this: *mut Self,
        __args: *mut Global<Context>,
        __args_2: *mut *const i8,
    ) -> *mut PairContextGlobalStr {
        rt::object!(
            v = __split_buffer::<PairContextGlobalStr>::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutContextGlobalPairAllocator::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutContextGlobalPairAllocator::end(
            v as *mut SplitBufferSizeLayoutContextGlobalPairAllocator,
        );
        allocator_traits::<allocator<PairContextGlobalStr>>::construct_pair_ptr_allocator_ref::<
            Global<Context>,
            *const i8,
            *mut Global<Context>,
        >(*VectorLayoutContextGlobalPairAllocator::__alloc(&raw mut (*this).__layout), end, __args, __args_2);
        end = end.add(1);
        SplitBufferSizeLayoutContextGlobalPairAllocator::__set_sentinel(
            v as *mut SplitBufferSizeLayoutContextGlobalPairAllocator,
            end,
        );
        VectorLayoutContextGlobalPairAllocator::__relocate_context(&raw mut (*this).__layout, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_context(
        this: *mut Self,
        __args: *mut Global<Context>,
        __args_2: *mut *const i8,
    ) -> *mut PairContextGlobalStr {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<PairContextGlobalStr>>::construct_pair_ptr_allocator_ref::<
                Global<Context>,
                *const i8,
                *mut Global<Context>,
            >(
                *VectorLayoutContextGlobalPairAllocator::__alloc(&raw mut (*this).__layout),
                VectorLayoutContextGlobalPairAllocator::__end_ptr(&raw mut (*this).__layout),
                __args,
                __args_2,
            );
            VectorLayoutContextGlobalPairAllocator::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_context(this, __args, __args_2);
        }
        VectorLayoutContextGlobalPairAllocator::__end_ptr(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorUpdatingItem {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_remembered_set_updating_item(
        this: *mut Self,
        __args: *mut UniquePtrRememberedSetUpdatingItem,
    ) -> *mut UniquePtrUpdatingItem {
        rt::object!(
            v = __split_buffer::<UniquePtrUpdatingItem>::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutUpdatingItem::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutUpdatingItem::end(v as *mut SplitBufferSizeLayoutUpdatingItem);
        allocator_traits::<allocator<UniquePtrUpdatingItem>>::construct_updating_item(
            *VectorLayoutUpdatingItem::__alloc(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutUpdatingItem::__set_sentinel(v as *mut SplitBufferSizeLayoutUpdatingItem, end);
        VectorLayoutUpdatingItem::__relocate(&raw mut (*this).__layout, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_remembered_set_updating_item(
        this: *mut Self,
        __args: *mut UniquePtrRememberedSetUpdatingItem,
    ) -> *mut UniquePtrUpdatingItem {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<UniquePtrUpdatingItem>>::construct_updating_item(
                *VectorLayoutUpdatingItem::__alloc(&raw mut (*this).__layout),
                VectorLayoutUpdatingItem::__end_ptr(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutUpdatingItem::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_remembered_set_updating_item(this, __args);
        }
        VectorLayoutUpdatingItem::__end_ptr(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorCoverageFunction {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_coverage_function(
        this: *mut Self,
        __args: *mut CoverageFunction,
    ) -> *mut CoverageFunction {
        rt::object!(
            v = __split_buffer::<CoverageFunction>::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutCoverageFunction::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutCoverageFunction::end(v as *mut SplitBufferSizeLayoutCoverageFunction);
        allocator_traits::<allocator<CoverageFunction>>::construct_allocator_ref_7(
            *VectorLayoutCoverageFunction::__alloc(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutCoverageFunction::__set_sentinel(v as *mut SplitBufferSizeLayoutCoverageFunction, end);
        VectorLayoutCoverageFunction::__relocate_split_buffer_ref_3(&raw mut (*this).__layout, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_coverage_function(
        this: *mut Self,
        __args: *mut CoverageFunction,
    ) -> *mut CoverageFunction {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<CoverageFunction>>::construct_allocator_ref_7(
                *VectorLayoutCoverageFunction::__alloc(&raw mut (*this).__layout),
                VectorLayoutCoverageFunction::__end_ptr(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutCoverageFunction::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_coverage_function(this, __args);
        }
        VectorLayoutCoverageFunction::__end_ptr(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorEntryInfo {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_i32(
        this: *mut Self,
        __args: i32,
        __args_2: usize,
        __args_3: i32,
        __args_4: bool,
    ) -> *mut EntryInfo {
        rt::object!(
            v = __split_buffer::<EntryInfo>::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutEntryInfo::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutEntryInfo::end(v as *mut SplitBufferSizeLayoutEntryInfo);
        allocator_traits::<allocator<EntryInfo>>::construct_0_allocator_ref::<
            i32,
            usize,
            i32,
            bool,
            i32,
            *const usize,
            i32,
            bool,
        >(*VectorLayoutEntryInfo::__alloc(&raw mut (*this).__layout), end, __args, __args_2, __args_3, __args_4);
        end = end.add(1);
        SplitBufferSizeLayoutEntryInfo::__set_sentinel(v as *mut SplitBufferSizeLayoutEntryInfo, end);
        VectorLayoutEntryInfo::__relocate(&raw mut (*this).__layout, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_i32(
        this: *mut Self,
        __args: i32,
        __args_2: usize,
        __args_3: i32,
        __args_4: bool,
    ) -> *mut EntryInfo {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<EntryInfo>>::construct_0_allocator_ref::<
                i32,
                usize,
                i32,
                bool,
                i32,
                *const usize,
                i32,
                bool,
            >(
                *VectorLayoutEntryInfo::__alloc(&raw mut (*this).__layout),
                VectorLayoutEntryInfo::__end_ptr(&raw mut (*this).__layout),
                __args,
                __args_2,
                __args_3,
                __args_4,
            );
            VectorLayoutEntryInfo::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_i32(this, __args, __args_2, __args_3, __args_4);
        }
        VectorLayoutEntryInfo::__end_ptr(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorPerClientSafepointData {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_isolate_ptr_ref(
        this: *mut Self,
        __args: *mut Isolate,
    ) -> *mut PerClientSafepointData {
        rt::object!(
            v = __split_buffer::<PerClientSafepointData>::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutPerClientSafepointData::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end =
            SplitBufferSizeLayoutPerClientSafepointData::end(v as *mut SplitBufferSizeLayoutPerClientSafepointData);
        allocator_traits::<allocator<PerClientSafepointData>>::construct_allocator_ref_12::<Isolate>(
            *VectorLayoutPerClientSafepointData::__alloc(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutPerClientSafepointData::__set_sentinel(
            v as *mut SplitBufferSizeLayoutPerClientSafepointData,
            end,
        );
        VectorLayoutPerClientSafepointData::__relocate_split_buffer_ref_8::<0, 0>(&raw mut (*this).__layout, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_isolate_ptr_ref(this: *mut Self, __args: *mut Isolate) -> *mut PerClientSafepointData {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<PerClientSafepointData>>::construct_allocator_ref_12::<Isolate>(
                *VectorLayoutPerClientSafepointData::__alloc(&raw mut (*this).__layout),
                VectorLayoutPerClientSafepointData::__end_ptr(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutPerClientSafepointData::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_isolate_ptr_ref(this, __args);
        }
        VectorLayoutPerClientSafepointData::__end_ptr(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorUtf8ExternalStreamingStreamChunk {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_str_ref(
        this: *mut Self,
        __args: *mut *const u8,
        __args_2: *mut usize,
        __args_3: *mut StreamPosition,
    ) -> *mut Utf8ExternalStreamingStreamChunk {
        rt::object!(
            v = __split_buffer::<Utf8ExternalStreamingStreamChunk>::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutUtf8ExternalStreamingStreamChunk::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutUtf8ExternalStreamingStreamChunk::end(
            v as *mut SplitBufferSizeLayoutUtf8ExternalStreamingStreamChunk,
        );
        allocator_traits::<allocator<Utf8ExternalStreamingStreamChunk>>::construct_ref_8::<
            allocator<Utf8ExternalStreamingStreamChunk>,
            Utf8ExternalStreamingStreamChunk,
            *const u8,
            usize,
            *mut StreamPosition,
            *mut *const u8,
            *mut usize,
            *mut StreamPosition,
        >(
            *VectorLayoutUtf8ExternalStreamingStreamChunk::__alloc(&raw mut (*this).__layout),
            end,
            *__args,
            *__args_2,
            __args_3,
        );
        end = end.add(1);
        SplitBufferSizeLayoutUtf8ExternalStreamingStreamChunk::__set_sentinel(
            v as *mut SplitBufferSizeLayoutUtf8ExternalStreamingStreamChunk,
            end,
        );
        VectorLayoutUtf8ExternalStreamingStreamChunk::__relocate_split_buffer_ref_3(&raw mut (*this).__layout, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_str_ref(
        this: *mut Self,
        __args: *mut *const u8,
        __args_2: *mut usize,
        __args_3: *mut StreamPosition,
    ) -> *mut Utf8ExternalStreamingStreamChunk {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<Utf8ExternalStreamingStreamChunk>>::construct_ref_8::<
                allocator<Utf8ExternalStreamingStreamChunk>,
                Utf8ExternalStreamingStreamChunk,
                *const u8,
                usize,
                *mut StreamPosition,
                *mut *const u8,
                *mut usize,
                *mut StreamPosition,
            >(
                *VectorLayoutUtf8ExternalStreamingStreamChunk::__alloc(&raw mut (*this).__layout),
                VectorLayoutUtf8ExternalStreamingStreamChunk::__end_ptr(&raw mut (*this).__layout),
                *__args,
                *__args_2,
                __args_3,
            );
            VectorLayoutUtf8ExternalStreamingStreamChunk::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_str_ref(this, __args, __args_2, __args_3);
        }
        VectorLayoutUtf8ExternalStreamingStreamChunk::__end_ptr(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorUnpublishedWasmCode {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_wasm_code(
        this: *mut Self,
        __args: *mut UniquePtrWasmCode,
        __args_2: *mut UniquePtrAssumptionsJournal,
    ) -> *mut UnpublishedWasmCode {
        rt::object!(
            v = __split_buffer::<UnpublishedWasmCode>::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutUnpublishedWasmCode::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutUnpublishedWasmCode::end(v as *mut SplitBufferSizeLayoutUnpublishedWasmCode);
        allocator_traits::<allocator<UnpublishedWasmCode>>::construct_ptr_allocator_ref_2::<
            *mut UniquePtrWasmCode,
            UniquePtrAssumptionsJournal,
            UniquePtrWasmCode,
            UniquePtrAssumptionsJournal,
        >(*VectorLayoutUnpublishedWasmCode::__alloc(&raw mut (*this).__layout), end, __args, __args_2);
        end = end.add(1);
        SplitBufferSizeLayoutUnpublishedWasmCode::__set_sentinel(
            v as *mut SplitBufferSizeLayoutUnpublishedWasmCode,
            end,
        );
        VectorLayoutUnpublishedWasmCode::__relocate_split_buffer_ref_3(&raw mut (*this).__layout, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_wasm_code(
        this: *mut Self,
        __args: *mut UniquePtrWasmCode,
        __args_2: *mut UniquePtrAssumptionsJournal,
    ) -> *mut UnpublishedWasmCode {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<UnpublishedWasmCode>>::construct_ptr_allocator_ref_2::<
                *mut UniquePtrWasmCode,
                UniquePtrAssumptionsJournal,
                UniquePtrWasmCode,
                UniquePtrAssumptionsJournal,
            >(
                *VectorLayoutUnpublishedWasmCode::__alloc(&raw mut (*this).__layout),
                VectorLayoutUnpublishedWasmCode::__end_ptr(&raw mut (*this).__layout),
                __args,
                __args_2,
            );
            VectorLayoutUnpublishedWasmCode::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_wasm_code(this, __args, __args_2);
        }
        VectorLayoutUnpublishedWasmCode::__end_ptr(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorSpillSlotInfo {
    #[inline]
    pub unsafe fn erase_spill_slot_info(
        this: *mut Self,
        __position: __wrap_iter<*const SpillSlotInfo>,
    ) -> __wrap_iter<*mut SpillSlotInfo> {
        rt::check!(!eq_wrap_iter_ptr::<SpillSlotInfo>(__position, Self::end(this)), __libcpp_verbose_abort(c"%s".as_ptr(), c"vector.h:1104: libc++ Hardening assertion __position != end() failed: vector::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let ps = sub_wrap_iter::<SpillSlotInfo>(__position, Self::cbegin(this));
        let p = VectorLayoutSpillSlotInfo::__begin_ptr(&raw mut (*this).__layout).offset(ps);
        Self::__destruct_at_end(
            this,
            move_ptr_2::<SpillSlotInfo, 9>(
                p.add(1),
                VectorLayoutSpillSlotInfo::__end_ptr(&raw mut (*this).__layout),
                p,
            ),
        );
        Self::__make_iter(this, p)
    }
}

impl VectorSsubMatch {
    #[inline]
    pub unsafe fn resize_ssub_match(this: *mut Self, __new_size: usize) {
        let current_size = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__construct_at_end(this, __new_size.wrapping_sub(current_size));
            } else {
                rt::object!(
                    v = SplitBufferSsubMatch::construct(
                        Self::__recommend(this, __new_size),
                        current_size,
                        *VectorLayoutSsubMatch::__alloc(&raw mut (*this).__layout)
                    )
                );
                SplitBufferSsubMatch::__construct_at_end(v, __new_size.wrapping_sub(current_size));
                VectorLayoutSsubMatch::__relocate_split_buffer_ref_7(&raw mut (*this).__layout, v);
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end(
                this,
                VectorLayoutSsubMatch::__begin_ptr(&raw mut (*this).__layout).add(__new_size),
            );
        }
    }
}

impl VectorTraceBufferChunk {
    #[inline]
    pub unsafe fn resize_trace_buffer_chunk(this: *mut Self, __new_size: usize) {
        let current_size = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__construct_at_end(this, __new_size.wrapping_sub(current_size));
            } else {
                rt::object!(
                    v = __split_buffer::<UniquePtrTraceBufferChunk>::construct(
                        Self::__recommend(this, __new_size),
                        current_size,
                        *VectorLayoutTraceBufferChunk::__alloc(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<UniquePtrTraceBufferChunk>::__construct_at_end(
                    v,
                    __new_size.wrapping_sub(current_size),
                );
                VectorLayoutTraceBufferChunk::__relocate(&raw mut (*this).__layout, v);
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end_unique_ptr_ptr(
                this,
                VectorLayoutTraceBufferChunk::__begin_ptr(&raw mut (*this).__layout).add(__new_size),
            );
        }
    }
}

impl VectorI8UniqueArrayAllocator {
    #[inline]
    pub unsafe fn resize_i8(this: *mut Self, __new_size: usize) {
        let current_size = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__construct_at_end(this, __new_size.wrapping_sub(current_size));
            } else {
                rt::object!(
                    v = __split_buffer::<UniqueArray<i8>>::construct(
                        Self::__recommend(this, __new_size),
                        current_size,
                        *VectorLayoutI8UniqueArrayAllocator::__alloc(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<UniqueArray<i8>>::__construct_at_end(v, __new_size.wrapping_sub(current_size));
                VectorLayoutI8UniqueArrayAllocator::__relocate_i8(&raw mut (*this).__layout, v);
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end_ptr(
                this,
                VectorLayoutI8UniqueArrayAllocator::__begin_ptr(&raw mut (*this).__layout).add(__new_size),
            );
        }
    }
}

impl VectorNameMap {
    #[inline]
    pub unsafe fn resize_name_map(this: *mut Self, __new_size: usize) {
        let current_size = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__construct_at_end(this, __new_size.wrapping_sub(current_size));
            } else {
                rt::object!(
                    v = __split_buffer::<AdaptiveMap<WireBytesRef>>::construct(
                        Self::__recommend(this, __new_size),
                        current_size,
                        *VectorLayoutNameMap::__alloc(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<AdaptiveMap<WireBytesRef>>::__construct_at_end(
                    v,
                    __new_size.wrapping_sub(current_size),
                );
                VectorLayoutNameMap::__relocate_split_buffer_ref_6(&raw mut (*this).__layout, v);
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end_ptr(
                this,
                VectorLayoutNameMap::__begin_ptr(&raw mut (*this).__layout).add(__new_size),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorBoolAllocator {
    pub __begin: *mut usize,
    pub __size: usize,
    pub __cap: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_destroy_vector {
    pub __vec: *mut VectorBoolAllocator,
}

impl vector_destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut VectorBoolAllocator) -> Self { Self { __vec } }

    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !(*(*this).__vec).__begin.is_null() {
            allocator_traits::<allocator<usize>>::deallocate::<usize>(
                &raw mut (*(*this).__vec).__begin as *mut allocator<usize>,
                (*(*this).__vec).__begin,
                (*(*this).__vec).__cap,
            );
        }
    }
}

impl VectorBoolAllocator {
    #[inline]
    pub unsafe fn __internal_cap_to_external(__n: usize) -> usize { __n.wrapping_mul(64) }

    #[inline]
    pub unsafe fn __external_cap_to_internal(__n: usize) -> usize { if __n > 0 { (__n - 1) / 64 + 1 } else { 0 } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { vector_destroy_vector::call(&mut vector_destroy_vector::new(this)); }

    #[inline]
    pub unsafe fn get_allocator(this: *const Self) -> allocator<bool> {
        allocator::<bool>::new::<usize>(allocator::<usize> { _empty: 0, _of: std::marker::PhantomData })
    }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { Self::__internal_cap_to_external((*this).__cap) }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).__size }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).__size == 0 }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> BitIteratorBool { Self::__make_iter(this, (*this).__size) }

    #[inline]
    pub unsafe fn index(this: *mut Self, __n: usize) -> __bit_reference<Self> {
        rt::check!(__n < Self::size(this), __libcpp_verbose_abort(c"%s".as_ptr(), c"vector_bool.h:296: libc++ Hardening assertion __n < size() failed: vector<bool>::operator[] index out of bounds\n".as_ptr()));
        Self::__make_ref(this, __n)
    }

    #[inline]
    pub unsafe fn index_const(this: *const Self, __n: usize) -> bool {
        rt::check!(__n < Self::size(this), __libcpp_verbose_abort(c"%s".as_ptr(), c"vector_bool.h:301: libc++ Hardening assertion __n < size() failed: vector<bool>::operator[] index out of bounds\n".as_ptr()));
        Self::__make_ref_const(this, __n)
    }

    #[inline]
    pub unsafe fn back(this: *mut Self) -> __bit_reference<Self> {
        rt::check!(!Self::empty(this), __libcpp_verbose_abort(c"%s".as_ptr(), c"vector_bool.h:316: libc++ Hardening assertion !empty() failed: vector<bool>::back() called on an empty vector\n".as_ptr()));
        Self::__make_ref(this, (*this).__size.wrapping_sub(1))
    }

    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __throw_length_error_2(c"vector".as_ptr()) }

    ///  Allocate space for __n objects
    ///  throws length_error if __n > max_size()
    ///  throws (probably bad_alloc) if memory run out
    ///  Precondition:  __begin_ == __end_ == __cap_ == nullptr
    ///  Precondition:  __n > 0
    ///  Postcondition:  capacity() >= __n
    ///  Postcondition:  size() == 0
    #[inline]
    pub unsafe fn __vallocate(this: *mut Self, __n: usize) {
        if __n > Self::max_size(this) {
            Self::__throw_length_error();
        }
        let allocation = __allocate_at_least_ref::<allocator<usize>, usize>(
            &raw mut (*this).__begin as *mut allocator<usize>,
            Self::__external_cap_to_internal(__n),
        );
        (*this).__begin = allocation.ptr;
        (*this).__size = 0;
        (*this).__cap = allocation.count;
    }

    #[inline]
    pub unsafe fn __align_it(__new_size: usize) -> usize { __new_size.wrapping_add((64u32 - 1) as usize) & !(64 - 1) }

    #[inline]
    pub unsafe fn __make_ref(this: *mut Self, __pos: usize) -> __bit_reference<Self> {
        __bit_reference::<Self>::new((*this).__begin.add(__pos / 64), 1 << (__pos % 64))
    }

    #[inline]
    pub unsafe fn __make_ref_const(this: *const Self, __pos: usize) -> bool {
        __bit_const_reference::<Self>::new((*this).__begin.add(__pos / 64), 1 << (__pos % 64)).to_bool()
    }

    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __pos: usize) -> BitIteratorBool {
        BitIteratorBool::new((*this).__begin.add(__pos / 64), (__pos % 64) as u32)
    }

    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        let amax = allocator_traits::<allocator<usize>>::max_size::<allocator<usize>, usize>(allocator::<usize> {
            _empty: 0,
            _of: std::marker::PhantomData,
        });
        let nmax = isize::MAX as usize;
        if nmax / 64 <= amax { nmax } else { Self::__internal_cap_to_external(amax) }
    }

    ///  Precondition:  __new_size > capacity()
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        (2 * cap).max(Self::__align_it(__new_size))
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { __begin: std::ptr::null_mut::<usize>(), __size: 0, __cap: 0 } }

    #[inline]
    pub unsafe fn with_a(__a: allocator<bool>) -> Self {
        let this = Self { __begin: std::ptr::null_mut::<usize>(), __size: 0, __cap: 0 };
        _ = allocator::<usize>::new::<bool>(__a);
        this
    }

    #[inline]
    pub unsafe fn construct_with_x(this: *mut Self, __n: usize, __x: *const bool) {
        (*this).__begin = std::ptr::null_mut::<usize>();
        (*this).__size = 0;
        (*this).__cap = 0;
        if __n > 0 {
            Self::__vallocate(this, __n);
            fill_n::<*mut usize, usize, usize>(
                (*this).__begin,
                Self::__external_cap_to_internal(__n),
                &0usize.wrapping_sub(*__x as usize),
            );
            (*this).__size = __n;
        }
    }

    #[inline]
    pub unsafe fn reserve(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__throw_length_error();
            }
            rt::scoped!(Self, v = Self::with_a(Self::get_allocator(this)));
            Self::__vallocate(&raw mut v, __n);
            v.__size = (*this).__size;
            copy_n_ptr::<*mut usize, usize, ()>(
                (*this).__begin,
                Self::__external_cap_to_internal((*this).__size),
                v.__begin,
            );
            Self::swap(this, &raw mut v);
        }
    }

    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *const bool) {
        if (*this).__size == Self::capacity(this) {
            Self::reserve(this, Self::__recommend(this, (*this).__size.wrapping_add(1)));
        }
        (*this).__size = (*this).__size.wrapping_add(1);
        __bit_reference::<Self>::assign(&mut Self::back(this), *__x);
    }

    #[inline]
    pub unsafe fn swap(this: *mut Self, __x: *mut Self) {
        swap_ref::<*mut usize>(&raw mut (*this).__begin, &raw mut (*__x).__begin);
        swap_ref::<usize>(&raw mut (*this).__size, &raw mut (*__x).__size);
        swap_ref::<usize>(&raw mut (*this).__cap, &raw mut (*__x).__cap);
    }

    #[inline]
    pub unsafe fn resize(this: *mut Self, __new_size: usize, __x: bool) {
        let current_size = Self::size(this);
        if __new_size < current_size {
            (*this).__size = __new_size;
            return;
        }
        Self::reserve(this, __new_size);
        fill_n::<BitIteratorBool, usize, bool>(Self::end(this), __new_size.wrapping_sub(current_size), &raw const __x);
        (*this).__size = __new_size;
    }
}

impl rt::Destroy for VectorBoolAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorBoolAllocator) { VectorBoolAllocator::destroy(this) }
}
