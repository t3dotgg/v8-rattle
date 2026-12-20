//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/comparison.h, third_party/libc++/src/include/__vector/erase.h, third_party/libc++/src/include/__vector/layout.h, third_party/libc++/src/include/__vector/vector.h, third_party/libc++/src/include/__vector/vector_bool.h

use crate::gen_::src::inspector::protocol::Protocol::DictionaryValue;
use crate::imports::__libcpp_verbose_abort;
use crate::include::cppgc::custom_space::CustomSpaceIndex;
use crate::include::libplatform::v8_tracing::TraceBufferChunk;
use crate::include::v8_callbacks::line_info_t;
use crate::include::v8_context::Context;
use crate::include::v8_inspector::{V8StackFrame, V8StackTraceId, V8URLBreakpoint};
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_platform::Task;
use crate::include::v8_profiler::{
    AllocationProfileAllocation, AllocationProfileSample, CpuProfileDeoptFrame, CpuProfileNode, HeapStatsUpdate,
    LineTick,
};
use crate::include::v8_snapshot::StartupData;
use crate::lib::algorithm::{
    __copy_9, __copy_n_ptr, __copy_n_ptr_2, __copy_n_str, copy_n_ptr, fill_n, fill_n_ptr, move__3, move_backward_2,
    move_backward_5,
};
use crate::lib::bit_reference::{__bit_const_reference, __bit_iterator, __bit_reference};
use crate::lib::compare::{CmpUnspecifiedParam, le_2};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{
    MoveIteratorTask, __wrap_iter, cmp, distance, distance_2, distance_tree_const_iterator, eq_wrap_iter_ptr,
    eq_wrap_iter_wrap_iter, next, sub_wrap_iter, sub_wrap_iter_ptr_wrap_iter,
};
use crate::lib::map::{MapConstIteratorOrderedStats, MapConstIteratorPhaseStats};
use crate::lib::memory::{
    AllocatorTraitsContext, AllocatorTraitsStackMemory, AllocatorTraitsUpdatingItem, UniquePtrPersistentNode,
    __allocate_at_least_mut, __temp_value, allocator, allocator_traits, default_delete, pointer_traits, unique_ptr,
};
use crate::lib::regex::{__state, csub_match, ssub_match};
use crate::lib::split_buffer::{
    SplitBufferSizeLayoutContextPair, SplitBufferSizeLayoutI8UniqueArray, SplitBufferSizeLayoutStringPairString,
    SplitBufferSizeLayoutU32PairCallTargetVector, SplitBufferSizeLayoutUpdatingItem,
    SplitBufferSizeLayoutWorklistLocal, SplitBufferUsize, __split_buffer, __split_buffer_2, __split_buffer_size_layout,
    __split_buffer_size_layout_2,
};
use crate::lib::stdexcept::__throw_length_error_2;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::i18n::unicode::measunit::MeasureUnit;
use crate::lib::thread::thread;
use crate::lib::tree::{__tree_const_iterator, __tree_node_2};
use crate::lib::unordered_map::UnorderedMapMap;
use crate::lib::utility::{
    PairString16, PairTaskRunner, PairU8SpanDomainDispatcher, PairU8SpanU8, __exception_guard_noexceptions,
    __is_pointer_in_range, __make_exception_guard, pair, swap_mut,
};
use crate::lib::variant::VariantStatsCounterUpdate;
use crate::lib::vector::{
    FinalizeUnoptimizedCompilationDataList, PinnedObjects, ProfileStackTrace, SpaceStates, VectorAccessorPairHandle,
    VectorAsyncCompileJob, VectorBackingStore, VectorBackingStore_2, VectorConstructTransaction,
    VectorConstructTransactionAddressRegion, VectorConstructTransactionAllocationProfileAllocation,
    VectorConstructTransactionAllocationProfileSample, VectorConstructTransactionBasePage,
    VectorConstructTransactionBasicBlock, VectorConstructTransactionBuiltinLookupEntry,
    VectorConstructTransactionCachedDebuggingCode, VectorConstructTransactionCanonicalTypeIndex,
    VectorConstructTransactionCaseInfo, VectorConstructTransactionCompilationDependency,
    VectorConstructTransactionContext, VectorConstructTransactionCoverageBlock,
    VectorConstructTransactionCpuProfileDeoptFrame, VectorConstructTransactionCsubMatch,
    VectorConstructTransactionDeoptimizationLiteral, VectorConstructTransactionDeserializationUnit,
    VectorConstructTransactionDisassemblyChunk, VectorConstructTransactionEntryValue,
    VectorConstructTransactionExternalReferenceKind, VectorConstructTransactionF32Allocator,
    VectorConstructTransactionF64Allocator, VectorConstructTransactionFlag, VectorConstructTransactionFnAllocator,
    VectorConstructTransactionFnPair, VectorConstructTransactionFunctionLiteral,
    VectorConstructTransactionGlobalHandlesNode, VectorConstructTransactionHeapGraphEdge,
    VectorConstructTransactionHeapObject, VectorConstructTransactionHistogramUpdate,
    VectorConstructTransactionI16Allocator, VectorConstructTransactionI32Allocator, VectorConstructTransactionI32Pair,
    VectorConstructTransactionI8, VectorConstructTransactionI8UniqueArray, VectorConstructTransactionICInfo,
    VectorConstructTransactionIsizeAllocator, VectorConstructTransactionJSDispatchHandle,
    VectorConstructTransactionJSMessageObject, VectorConstructTransactionLayoutDescription,
    VectorConstructTransactionLiftoffVarState, VectorConstructTransactionLineTick,
    VectorConstructTransactionMachineRepresentation, VectorConstructTransactionMeasureUnit,
    VectorConstructTransactionMessage, VectorConstructTransactionModuleLocalUnchecked,
    VectorConstructTransactionModuleTypeIndex, VectorConstructTransactionMutablePage,
    VectorConstructTransactionNameMap, VectorConstructTransactionNodeAllocator_2, VectorConstructTransactionNodeVector,
    VectorConstructTransactionObjectDirectHandleUnchecked, VectorConstructTransactionObjectHandle,
    VectorConstructTransactionObjectStatsEntry, VectorConstructTransactionOpIndex,
    VectorConstructTransactionPatternItem, VectorConstructTransactionPatternMap, VectorConstructTransactionPooledPage,
    VectorConstructTransactionPooledVirtualMemory, VectorConstructTransactionPropertyDescriptor,
    VectorConstructTransactionReadOnlyPage, VectorConstructTransactionRefTypeKind,
    VectorConstructTransactionRehashEntry, VectorConstructTransactionRehashEntry_2,
    VectorConstructTransactionSerializeEmbedderFieldsCallback, VectorConstructTransactionSourceTextModule,
    VectorConstructTransactionSsubMatch, VectorConstructTransactionStackFrame, VectorConstructTransactionStrAllocator,
    VectorConstructTransactionStrTupleUsize, VectorConstructTransactionString16,
    VectorConstructTransactionStringHandle, VectorConstructTransactionStringValueTypeOrderedStats,
    VectorConstructTransactionStringValueTypePhaseStats, VectorConstructTransactionStringViewAllocator,
    VectorConstructTransactionSubgraphBaseVariable, VectorConstructTransactionTaggedImpl,
    VectorConstructTransactionTask, VectorConstructTransactionTraceBufferChunk,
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
    VectorConstructTransactionWasmTagObject, VectorConstructTransactionWasmType,
    VectorConstructTransactionWellKnownImport, VectorConstructTransactionWireBytesRef, VectorContextPair,
    VectorContextTagged, VectorCustomSpaceBase, VectorDestroyVectorHeapObjectUnorderedMap, VectorDestroyVectorLocale,
    VectorDestroyVectorMeasureUnit, VectorDestroyVectorThread, VectorDestroyVectorU8Vector,
    VectorDestroyVectorUnicodeString, VectorDomain, VectorDomain_2, VectorEvacuator, VectorFlagPtr,
    VectorGlobalHandlesNode, VectorHeapObjectHandle, VectorHeapObjectTagged, VectorI32PairI32, VectorI32PairLabel,
    VectorI32PairString16, VectorI8UniqueArray, VectorI8UniquePtr, VectorI8Vector, VectorJSFunctionHandle,
    VectorJSTypedArray, VectorLayoutContextPair, VectorLayoutI8UniqueArray, VectorLayoutStackMemory,
    VectorLayoutStringPairString, VectorLayoutTask, VectorLayoutTraceBufferChunk, VectorLayoutU32PairCallTargetVector,
    VectorLayoutU8Vector, VectorLayoutUpdatingItem, VectorLayoutWorklistLocal, VectorNativeContext,
    VectorNativeModulePair, VectorNativeModuleSharedPtr, VectorNativeModuleWeakPtr, VectorObjectGlobal, VectorOpIndex,
    VectorParallelWorkItem, VectorPart, VectorPrototypeInfo, VectorRehashEntry, VectorRehashEntry_2, VectorScavenger,
    VectorScriptGlobal, VectorScriptHandle, VectorSearchMatch, VectorSearchMatch_2, VectorSegmentedTableSegment,
    VectorSegmentedTableSegment_2, VectorSegmentedTableSegment_3, VectorSegmentedTableSegment_4,
    VectorSharedFunctionInfoHandle, VectorSharedFunctionInfoPair, VectorSharedFunctionInfoTagged, VectorStackFrame,
    VectorStackMemory, VectorStrTuple, VectorStringGlobal, VectorStringPairF64, VectorStringPairString, VectorTask,
    VectorTraceBufferChunk, VectorTurbofanCompilationJob, VectorU16Vector, VectorU32PairCallTargetVector,
    VectorU32PairU32, VectorU32Tuple, VectorU8Vector, VectorUpdatingItem, VectorUsizePairNormalPage,
    VectorUsizePairU32, VectorUsizePairUsize, VectorV8DebuggerScriptSharedPtr, VectorV8DebuggerScriptUniquePtr,
    VectorValueLocal, VectorVariable, VectorVoid, VectorWeakArrayList, VectorWorklistLocal, __vector_layout,
    __vector_layout_2, vector, vector_2,
};
use crate::src::api::api::FastIterateArrayEntry;
use crate::src::ast::ast::FunctionLiteral;
use crate::src::ast::scopes::Scope;
use crate::src::ast::variables::Variable;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::hashmap_entry::TemplateHashMapEntryMap;
use crate::src::base::small_vector::CallTargetVector;
use crate::src::base::unique_array::UniqueArray;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::source_position::SourcePositionInfo;
use crate::src::compiler::backend::instruction::MoveOperands;
use crate::src::compiler::backend::instruction_selector_impl::CaseInfo;
use crate::src::compiler::compilation_dependencies::CompilationDependency;
use crate::src::compiler::node::{Edge, Node};
use crate::src::compiler::raw_machine_assembler::MakeReschedulableLoopHeader;
use crate::src::compiler::schedule::BasicBlock;
use crate::src::compiler::turbofan_types::Type;
use crate::src::copies::lib::algorithm::{
    __copy_n_u8_vector, __copy_n_wasm_compilation_unit, __copy_u8_vector, equal_string, move_backward,
    move_persistent_node, remove_if_large_page, remove_if_pooled_page, remove_if_pooled_virtual_memory,
    remove_if_release_up_to_closure, remove_if_weak_script_handle, remove_string16,
};
use crate::src::copies::lib::memory::{
    __uninitialized_allocator_copy_u16, __uninitialized_allocator_copy_u8_allocator,
    __uninitialized_allocator_copy_u8_vector, __uninitialized_allocator_copy_unicode_string,
    __uninitialized_allocator_copy_wasm_compilation_unit,
};
use crate::src::debug::debug;
use crate::src::debug::debug_coverage::{CoverageBlock, CoverageFunction, SharedFunctionInfoAndCount};
use crate::src::debug::debug_interface::WasmScriptDebugSymbols;
use crate::src::debug::interface_types::BreakLocation;
use crate::src::deoptimizer::translated_state::TranslatedFrameIterator;
use crate::src::diagnostics::objects_printer::StackTraceDebugDetails;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::base::worklist::{Worklist, WorklistLocal};
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::page_memory::PageMemoryRegion;
use crate::src::heap::cppgc_internal::prefinalizer_handler::PreFinalizer;
use crate::src::heap::cppgc_internal::sweeper::SweepingState;
use crate::src::heap::heap::StrongRootAllocatorUsize;
use crate::src::heap::large_page::LargePage;
use crate::src::heap::mark_compact::{RememberedSetUpdatingItem, UpdatingItem};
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
use crate::src::maglev::maglev_ir::VirtualObject;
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
use crate::src::snapshot::snapshot_data::SnapshotData;
use crate::src::wasm::function_compiler::{AssumptionsJournal, WasmCompilationResult, WasmCompilationUnit};
use crate::src::wasm::module_decoder::CustomSectionOffset;
use crate::src::wasm::value_type::{ModuleTypeIndex, ValueType};
use crate::src::wasm::wasm_code_manager::{UnpublishedWasmCode, WasmCode};
use crate::src::wasm::wasm_debug::{DebugSideTableEntry, EntryValue};
use crate::src::wasm::wasm_engine::WeakScriptHandle;
use crate::src::wasm::wasm_init_expr::WasmInitExpr;
use crate::src::wasm::wasm_module::{NameMap, WasmExport};
use crate::src::wasm::wasm_module_builder::WasmFunctionBuilder;
use crate::src::wasm::wasm_serialization::DeserializationUnit;
use crate::src::wasm::well_known_imports::WellKnownImport;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_isolate;

#[inline]
pub unsafe fn eq(__x: *const vector<string, allocator<string>>, __y: *const vector<string, allocator<string>>) -> bool {
    let sz = vector::<string, allocator<string>>::size(__x);
    sz == vector::<string, allocator<string>>::size(__y)
        && equal_string(
            vector::<string, allocator<string>>::begin(__x),
            vector::<string, allocator<string>>::end(__x),
            vector::<string, allocator<string>>::begin(__y),
        )
}

#[inline]
pub unsafe fn erase(__c: *mut vector<String16, allocator<String16>>, __v: *const String16) -> usize {
    let old_size = vector::<String16, allocator<String16>>::size(__c);
    vector::<String16, allocator<String16>>::erase_wrap_iter_ptr___wrap_iter(
        __c,
        __wrap_iter::<*const String16>::from_ptr(remove_string16(
            vector::<String16, allocator<String16>>::begin_mut(__c),
            vector::<String16, allocator<String16>>::end_mut(__c),
            __v,
        )),
        __wrap_iter::<*const String16>::from_ptr(vector::<String16, allocator<String16>>::end_mut(__c)),
    );
    old_size.wrapping_sub(vector::<String16, allocator<String16>>::size(__c))
}

#[inline]
pub unsafe fn erase_if_large_page(
    __c: *mut vector<*mut LargePage, allocator<*mut LargePage>>,
    __pred: impl Fn(*mut LargePage) -> bool + Copy,
) -> usize {
    let old_size = vector::<*mut LargePage, allocator<*mut LargePage>>::size(__c);
    vector::<*mut LargePage, allocator<*mut LargePage>>::erase_wrap_iter(
        __c,
        __wrap_iter::<*const *mut LargePage>::from_ptr(remove_if_large_page(
            vector::<*mut LargePage, allocator<*mut LargePage>>::begin_mut(__c),
            vector::<*mut LargePage, allocator<*mut LargePage>>::end_mut(__c),
            __pred,
        )),
        __wrap_iter::<*const *mut LargePage>::from_ptr(vector::<*mut LargePage, allocator<*mut LargePage>>::end_mut(
            __c,
        )),
    );
    old_size.wrapping_sub(vector::<*mut LargePage, allocator<*mut LargePage>>::size(__c))
}

#[inline]
pub unsafe fn erase_if_pooled_virtual_memory(
    __c: *mut vector<PooledVirtualMemory, allocator<PooledVirtualMemory>>,
    __pred: impl Fn(*mut PooledVirtualMemory) -> bool + Copy,
) -> usize {
    let old_size = vector::<PooledVirtualMemory, allocator<PooledVirtualMemory>>::size(__c);
    vector::<PooledVirtualMemory, allocator<PooledVirtualMemory>>::erase_wrap_iter_ptr___wrap_iter(
        __c,
        __wrap_iter::<*const PooledVirtualMemory>::from_ptr(remove_if_pooled_virtual_memory(
            vector::<PooledVirtualMemory, allocator<PooledVirtualMemory>>::begin_mut(__c),
            vector::<PooledVirtualMemory, allocator<PooledVirtualMemory>>::end_mut(__c),
            __pred,
        )),
        __wrap_iter::<*const PooledVirtualMemory>::from_ptr(vector::<
            PooledVirtualMemory,
            allocator<PooledVirtualMemory>,
        >::end_mut(__c)),
    );
    old_size.wrapping_sub(vector::<PooledVirtualMemory, allocator<PooledVirtualMemory>>::size(__c))
}

#[inline]
pub unsafe fn erase_if_pooled_page(
    __c: *mut vector<PooledPage, allocator<PooledPage>>,
    __pred: impl Fn(*mut PooledPage) -> bool + Copy,
) -> usize {
    let old_size = vector::<PooledPage, allocator<PooledPage>>::size(__c);
    vector::<PooledPage, allocator<PooledPage>>::erase_wrap_iter_ptr___wrap_iter(
        __c,
        __wrap_iter::<*const PooledPage>::from_ptr(remove_if_pooled_page(
            vector::<PooledPage, allocator<PooledPage>>::begin_mut(__c),
            vector::<PooledPage, allocator<PooledPage>>::end_mut(__c),
            __pred,
        )),
        __wrap_iter::<*const PooledPage>::from_ptr(vector::<PooledPage, allocator<PooledPage>>::end_mut(__c)),
    );
    old_size.wrapping_sub(vector::<PooledPage, allocator<PooledPage>>::size(__c))
}

#[inline]
pub unsafe fn erase_if_release_up_to_closure(
    __c: *mut vector<PooledPage, allocator<PooledPage>>,
    __pred: ReleaseUpToClosure,
) -> usize {
    let old_size = vector::<PooledPage, allocator<PooledPage>>::size(__c);
    vector::<PooledPage, allocator<PooledPage>>::erase_wrap_iter_ptr___wrap_iter(
        __c,
        __wrap_iter::<*const PooledPage>::from_ptr(remove_if_release_up_to_closure(
            vector::<PooledPage, allocator<PooledPage>>::begin_mut(__c),
            vector::<PooledPage, allocator<PooledPage>>::end_mut(__c),
            __pred,
        )),
        __wrap_iter::<*const PooledPage>::from_ptr(vector::<PooledPage, allocator<PooledPage>>::end_mut(__c)),
    );
    old_size.wrapping_sub(vector::<PooledPage, allocator<PooledPage>>::size(__c))
}

#[inline]
pub unsafe fn erase_if_weak_script_handle(
    __c: *mut vector<WeakScriptHandle, allocator<WeakScriptHandle>>,
    __pred: impl Fn(*const WeakScriptHandle) -> bool + Copy,
) -> usize {
    let old_size = vector::<WeakScriptHandle, allocator<WeakScriptHandle>>::size(__c);
    vector::<WeakScriptHandle, allocator<WeakScriptHandle>>::erase_wrap_iter_ptr___wrap_iter(
        __c,
        __wrap_iter::<*const WeakScriptHandle>::from_ptr(remove_if_weak_script_handle(
            vector::<WeakScriptHandle, allocator<WeakScriptHandle>>::begin_mut(__c),
            vector::<WeakScriptHandle, allocator<WeakScriptHandle>>::end_mut(__c),
            __pred,
        )),
        __wrap_iter::<*const WeakScriptHandle>::from_ptr(
            vector::<WeakScriptHandle, allocator<WeakScriptHandle>>::end_mut(__c),
        ),
    );
    old_size.wrapping_sub(vector::<WeakScriptHandle, allocator<WeakScriptHandle>>::size(__c))
}

impl __vector_layout<Locale, allocator<Locale>> {
    #[inline]
    pub unsafe fn __relocate_locale(this: *mut Self, __buffer: *mut __split_buffer<Locale>) {
        __split_buffer_size_layout::<__split_buffer<Locale>, Locale>::__relocate_locale(
            __buffer as *mut __split_buffer_size_layout<__split_buffer<Locale>, Locale>,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }
}

impl __vector_layout<UnicodeString, allocator<UnicodeString>> {
    #[inline]
    pub unsafe fn __relocate_unicode_string(this: *mut Self, __buffer: *mut __split_buffer<UnicodeString>) {
        __split_buffer_size_layout::<__split_buffer<UnicodeString>, UnicodeString>::__relocate_unicode_string(
            __buffer as *mut __split_buffer_size_layout<__split_buffer<UnicodeString>, UnicodeString>,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }
}

impl VectorLayoutContextPair {
    #[inline]
    pub unsafe fn __relocate_context(this: *mut Self, __buffer: *mut __split_buffer<pair<Global<Context>, *const i8>>) {
        SplitBufferSizeLayoutContextPair::__relocate_context(
            __buffer as *mut SplitBufferSizeLayoutContextPair,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }
}

impl __vector_layout<UnorderedMapMap, allocator<UnorderedMapMap>> {
    #[inline]
    pub unsafe fn __relocate_heap_object(this: *mut Self, __buffer: *mut __split_buffer<UnorderedMapMap>) {
        __split_buffer_size_layout::<__split_buffer<UnorderedMapMap>, UnorderedMapMap>::__relocate_heap_object(
            __buffer as *mut __split_buffer_size_layout<__split_buffer<UnorderedMapMap>, UnorderedMapMap>,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }
}

impl VectorLayoutI8UniqueArray {
    #[inline]
    pub unsafe fn __relocate_i8(this: *mut Self, __buffer: *mut __split_buffer<UniqueArray<i8>>) {
        SplitBufferSizeLayoutI8UniqueArray::__relocate_i8(
            __buffer as *mut SplitBufferSizeLayoutI8UniqueArray,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }
}

impl __vector_layout<PatternData, allocator<PatternData>> {
    #[inline]
    pub unsafe fn __relocate_pattern_data(this: *mut Self, __buffer: *mut __split_buffer<PatternData>) {
        __split_buffer_size_layout::<__split_buffer<PatternData>, PatternData>::__relocate_pattern_data(
            __buffer as *mut __split_buffer_size_layout<__split_buffer<PatternData>, PatternData>,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }
}

impl __vector_layout<PatternItem, allocator<PatternItem>> {
    #[inline]
    pub unsafe fn __relocate_pattern_item(this: *mut Self, __buffer: *mut __split_buffer<PatternItem>) {
        __split_buffer_size_layout::<__split_buffer<PatternItem>, PatternItem>::__relocate_pattern_item(
            __buffer as *mut __split_buffer_size_layout<__split_buffer<PatternItem>, PatternItem>,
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
        if !__vector_layout::<Locale, allocator<Locale>>::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout).is_null()
        {
            vector::<Locale, allocator<Locale>>::clear_locale((*this).__vec);
            allocator_traits::<allocator<Locale>>::deallocate::<Locale>(
                __vector_layout::<Locale, allocator<Locale>>::__alloc_mut(&raw mut (*(*this).__vec).__layout),
                __vector_layout::<Locale, allocator<Locale>>::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout),
                vector::<Locale, allocator<Locale>>::capacity((*this).__vec),
            );
        }
    }
}

impl VectorDestroyVectorMeasureUnit {
    #[inline]
    pub unsafe fn call_measure_unit(this: *mut Self) {
        if !__vector_layout::<MeasureUnit, allocator<MeasureUnit>>::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout)
            .is_null()
        {
            vector::<MeasureUnit, allocator<MeasureUnit>>::clear_measure_unit((*this).__vec);
            allocator_traits::<allocator<MeasureUnit>>::deallocate::<MeasureUnit>(
                __vector_layout::<MeasureUnit, allocator<MeasureUnit>>::__alloc_mut(&raw mut (*(*this).__vec).__layout),
                __vector_layout::<MeasureUnit, allocator<MeasureUnit>>::__begin_ptr_mut(
                    &raw mut (*(*this).__vec).__layout,
                ),
                vector::<MeasureUnit, allocator<MeasureUnit>>::capacity((*this).__vec),
            );
        }
    }
}

impl VectorDestroyVectorUnicodeString {
    #[inline]
    pub unsafe fn call_unicode_string(this: *mut Self) {
        if !__vector_layout::<UnicodeString, allocator<UnicodeString>>::__begin_ptr_mut(
            &raw mut (*(*this).__vec).__layout,
        )
        .is_null()
        {
            vector::<UnicodeString, allocator<UnicodeString>>::clear_unicode_string((*this).__vec);
            allocator_traits::<allocator<UnicodeString>>::deallocate::<UnicodeString>(
                __vector_layout::<UnicodeString, allocator<UnicodeString>>::__alloc_mut(
                    &raw mut (*(*this).__vec).__layout,
                ),
                __vector_layout::<UnicodeString, allocator<UnicodeString>>::__begin_ptr_mut(
                    &raw mut (*(*this).__vec).__layout,
                ),
                vector::<UnicodeString, allocator<UnicodeString>>::capacity((*this).__vec),
            );
        }
    }
}

impl VectorDestroyVectorThread {
    #[inline]
    pub unsafe fn call_thread(this: *mut Self) {
        if !__vector_layout::<thread, allocator<thread>>::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout).is_null()
        {
            vector::<thread, allocator<thread>>::clear_thread((*this).__vec);
            allocator_traits::<allocator<thread>>::deallocate::<thread>(
                __vector_layout::<thread, allocator<thread>>::__alloc_mut(&raw mut (*(*this).__vec).__layout),
                __vector_layout::<thread, allocator<thread>>::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout),
                vector::<thread, allocator<thread>>::capacity((*this).__vec),
            );
        }
    }
}

impl VectorDestroyVectorHeapObjectUnorderedMap {
    #[inline]
    pub unsafe fn call_heap_object(this: *mut Self) {
        if !__vector_layout::<UnorderedMapMap, allocator<UnorderedMapMap>>::__begin_ptr_mut(
            &raw mut (*(*this).__vec).__layout,
        )
        .is_null()
        {
            vector::<UnorderedMapMap, allocator<UnorderedMapMap>>::clear_heap_object((*this).__vec);
            allocator_traits::<allocator<UnorderedMapMap>>::deallocate::<UnorderedMapMap>(
                __vector_layout::<UnorderedMapMap, allocator<UnorderedMapMap>>::__alloc_mut(
                    &raw mut (*(*this).__vec).__layout,
                ),
                __vector_layout::<UnorderedMapMap, allocator<UnorderedMapMap>>::__begin_ptr_mut(
                    &raw mut (*(*this).__vec).__layout,
                ),
                vector::<UnorderedMapMap, allocator<UnorderedMapMap>>::capacity((*this).__vec),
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

impl rt::Destroy for VectorConstructTransactionI8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI8) { VectorConstructTransactionI8::destroy(this) }
}

impl rt::Destroy for VectorConstructTransactionU16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU16) { VectorConstructTransactionU16::destroy(this) }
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

impl rt::Destroy for VectorConstructTransaction<SweepingState, allocator<SweepingState>, SpaceStates> {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransaction<SweepingState, allocator<SweepingState>, SpaceStates>) {
        VectorConstructTransaction::<SweepingState, allocator<SweepingState>, SpaceStates>::destroy(this)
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

impl rt::Destroy for VectorConstructTransactionStringValueTypeOrderedStats {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringValueTypeOrderedStats) {
        VectorConstructTransactionStringValueTypeOrderedStats::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionStringValueTypePhaseStats {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringValueTypePhaseStats) {
        VectorConstructTransactionStringValueTypePhaseStats::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionCsubMatch {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCsubMatch) {
        VectorConstructTransactionCsubMatch::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionI32Pair {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI32Pair) { VectorConstructTransactionI32Pair::destroy(this) }
}

impl rt::Destroy for VectorConstructTransactionU8PairU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU8PairU8) {
        VectorConstructTransactionU8PairU8::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionU8PairDomainDispatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU8PairDomainDispatcher) {
        VectorConstructTransactionU8PairDomainDispatcher::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionU8PairMember {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU8PairMember) {
        VectorConstructTransactionU8PairMember::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionU32PairU32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU32PairU32) {
        VectorConstructTransactionU32PairU32::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionUsizePair {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionUsizePair) {
        VectorConstructTransactionUsizePair::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionStringHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringHandle) {
        VectorConstructTransactionStringHandle::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionVariableProxy {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionVariableProxy) {
        VectorConstructTransactionVariableProxy::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionFnPair {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionFnPair) { VectorConstructTransactionFnPair::destroy(this) }
}

impl rt::Destroy for VectorConstructTransactionValueGlobal {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionValueGlobal) {
        VectorConstructTransactionValueGlobal::destroy(this)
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

impl rt::Destroy for VectorConstructTransactionStrTupleUsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStrTupleUsize) {
        VectorConstructTransactionStrTupleUsize::destroy(this)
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

impl rt::Destroy for VectorConstructTransactionU8Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU8Vector) {
        VectorConstructTransactionU8Vector::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionU16Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU16Vector) {
        VectorConstructTransactionU16Vector::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionNodeVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionNodeVector) {
        VectorConstructTransactionNodeVector::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionValueTypeVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionValueTypeVector) {
        VectorConstructTransactionValueTypeVector::destroy(this)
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

impl rt::Destroy for VectorConstructTransactionI8UniqueArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI8UniqueArray) {
        VectorConstructTransactionI8UniqueArray::destroy(this)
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

impl rt::Destroy
    for VectorConstructTransaction<CodeEntryAndPosition, allocator<CodeEntryAndPosition>, ProfileStackTrace>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut VectorConstructTransaction<CodeEntryAndPosition, allocator<CodeEntryAndPosition>, ProfileStackTrace>,
    ) {
        VectorConstructTransaction::<CodeEntryAndPosition, allocator<CodeEntryAndPosition>, ProfileStackTrace>::destroy(
            this,
        )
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

impl rt::Destroy for VectorConstructTransactionObjectDirectHandleUnchecked {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionObjectDirectHandleUnchecked) {
        VectorConstructTransactionObjectDirectHandleUnchecked::destroy(this)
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

impl rt::Destroy for VectorConstructTransactionFlag {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionFlag) { VectorConstructTransactionFlag::destroy(this) }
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

impl rt::Destroy for VectorConstructTransactionObjectHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionObjectHandle) {
        VectorConstructTransactionObjectHandle::destroy(this)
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

impl rt::Destroy for VectorConstructTransactionModuleLocalUnchecked {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionModuleLocalUnchecked) {
        VectorConstructTransactionModuleLocalUnchecked::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionValueLocalUnchecked {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionValueLocalUnchecked) {
        VectorConstructTransactionValueLocalUnchecked::destroy(this)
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

impl rt::Destroy for VectorConstructTransaction<PinnedObjectEntry, allocator<PinnedObjectEntry>, PinnedObjects> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut VectorConstructTransaction<PinnedObjectEntry, allocator<PinnedObjectEntry>, PinnedObjects>,
    ) {
        VectorConstructTransaction::<PinnedObjectEntry, allocator<PinnedObjectEntry>, PinnedObjects>::destroy(this)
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

impl rt::Destroy for VectorConstructTransactionNodeAllocator_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionNodeAllocator_2) {
        VectorConstructTransactionNodeAllocator_2::destroy(this)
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
    pub unsafe fn push_back_usize(this: *mut Self, __x: *mut usize) { Self::emplace_back(this, __x); }

    #[inline]
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(!Self::empty(this), __libcpp_verbose_abort(c"%s".as_ptr(), c"vector.h:504: libc++ Hardening assertion !empty() failed: vector::pop_back called on an empty vector\n".as_ptr()));
        __vector_layout_2::<usize, StrongRootAllocatorUsize>::__change_size(&raw mut (*this).__layout, -1);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path(this: *mut Self, __args: *mut usize) -> *mut usize {
        rt::object!(
            v = __split_buffer_2::<usize, StrongRootAllocatorUsize>::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout_2::<usize, StrongRootAllocatorUsize>::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_2::<usize, StrongRootAllocatorUsize>::end(
            v as *mut __split_buffer_size_layout_2<usize, StrongRootAllocatorUsize>,
        );
        allocator_traits::<StrongRootAllocatorUsize>::construct_ref_3::<*mut StrongRootAllocatorUsize, usize>(
            __vector_layout_2::<usize, StrongRootAllocatorUsize>::__alloc_mut(&raw mut (*this).__layout),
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
    pub unsafe fn emplace_back(this: *mut Self, __args: *mut usize) -> *mut usize {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<StrongRootAllocatorUsize>::construct_ref_3::<*mut StrongRootAllocatorUsize, usize>(
                __vector_layout_2::<usize, StrongRootAllocatorUsize>::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout_2::<usize, StrongRootAllocatorUsize>::__end_ptr(&raw mut (*this).__layout),
                *__args,
            );
            __vector_layout_2::<usize, StrongRootAllocatorUsize>::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path(this, __args);
        }
        __vector_layout_2::<usize, StrongRootAllocatorUsize>::__end_ptr(&raw mut (*this).__layout).sub(1)
    }
}

impl vector<i32, allocator<i32>> {
    #[inline]
    pub unsafe fn with_first_first_i32(
        __first: __tree_const_iterator<i32, *mut __tree_node_2<i32>>,
        __last: __tree_const_iterator<i32, *mut __tree_node_2<i32>>,
    ) -> Self {
        let mut this = Self { __layout: __vector_layout::<i32, allocator<i32>>::new(), _of: std::marker::PhantomData };
        let n = distance_tree_const_iterator::<i32, __tree_node_2<i32>>(__first, __last) as usize;
        Self::__init_with_size::<
            __tree_const_iterator<i32, *mut __tree_node_2<i32>>,
            __tree_const_iterator<i32, *mut __tree_node_2<i32>>,
        >(&raw mut this, __first, __last, n);
        this
    }
}

impl vector<Locale, allocator<Locale>> {
    #[inline]
    pub unsafe fn destroy_locale(this: *mut Self) {
        VectorDestroyVectorLocale::call_locale(&mut VectorDestroyVectorLocale::new(this));
    }

    ///
    /// [vector.modifiers], modifiers
    #[inline]
    pub unsafe fn push_back_copy_locale(this: *mut Self, __x: *const Locale) { Self::emplace_back_locale(this, __x); }

    #[inline]
    pub unsafe fn clear_locale(this: *mut Self) {
        Self::__base_destruct_at_end_locale(
            this,
            __vector_layout::<Locale, allocator<Locale>>::__begin_ptr_mut(&raw mut (*this).__layout),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_locale(this: *mut Self, __new_last: *mut Locale) {
        let mut soon_to_be_end = __vector_layout::<Locale, allocator<Locale>>::__end_ptr_mut(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<Locale>>::destroy_locale(
                *__vector_layout::<Locale, allocator<Locale>>::__alloc_mut(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        __vector_layout::<Locale, allocator<Locale>>::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_locale(this: *mut Self, __args: *const Locale) -> *mut Locale {
        rt::scoped!(
            __split_buffer<Locale>,
            v = __split_buffer::<Locale>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::<Locale, allocator<Locale>>::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::<__split_buffer<Locale>, Locale>::end(&raw mut v.base);
        allocator_traits::<allocator<Locale>>::construct_locale(
            *__vector_layout::<Locale, allocator<Locale>>::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<Locale>, Locale>::__set_sentinel(&raw mut v.base, end);
        __vector_layout::<Locale, allocator<Locale>>::__relocate_locale(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_locale(this: *mut Self, __args: *const Locale) -> *mut Locale {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<Locale>>::construct_locale(
                *__vector_layout::<Locale, allocator<Locale>>::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::<Locale, allocator<Locale>>::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::<Locale, allocator<Locale>>::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_locale(this, __args);
        }
        __vector_layout::<Locale, allocator<Locale>>::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

impl vector<MeasureUnit, allocator<MeasureUnit>> {
    #[inline]
    pub unsafe fn destroy_measure_unit(this: *mut Self) {
        VectorDestroyVectorMeasureUnit::call_measure_unit(&mut VectorDestroyVectorMeasureUnit::new(this));
    }

    #[inline]
    pub unsafe fn clear_measure_unit(this: *mut Self) {
        Self::__base_destruct_at_end_measure_unit(
            this,
            __vector_layout::<MeasureUnit, allocator<MeasureUnit>>::__begin_ptr_mut(&raw mut (*this).__layout),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_measure_unit(this: *mut Self, __new_last: *mut MeasureUnit) {
        let mut soon_to_be_end =
            __vector_layout::<MeasureUnit, allocator<MeasureUnit>>::__end_ptr_mut(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<MeasureUnit>>::destroy_measure_unit(
                *__vector_layout::<MeasureUnit, allocator<MeasureUnit>>::__alloc_mut(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        __vector_layout::<MeasureUnit, allocator<MeasureUnit>>::__set_bound_using_pointer(
            &raw mut (*this).__layout,
            __new_last,
        );
    }
}

impl vector<UnicodeString, allocator<UnicodeString>> {
    #[inline]
    pub unsafe fn destroy_unicode_string(this: *mut Self) {
        VectorDestroyVectorUnicodeString::call_unicode_string(&mut VectorDestroyVectorUnicodeString::new(this));
    }

    #[inline]
    pub unsafe fn new_copy_unicode_string(__x: *const Self) -> Self {
        let mut this = Self {
            __layout: __vector_layout::<UnicodeString, allocator<UnicodeString>>::with_a_allocator(
                allocator_traits::<allocator<UnicodeString>>::select_on_container_copy_construction(
                    *__vector_layout::<UnicodeString, allocator<UnicodeString>>::__alloc(&raw const (*__x).__layout),
                ),
            ),
            _of: std::marker::PhantomData,
        };
        Self::__init_with_size_unicode_string(
            &raw mut this,
            __vector_layout::<UnicodeString, allocator<UnicodeString>>::__begin_ptr(&raw const (*__x).__layout),
            __vector_layout::<UnicodeString, allocator<UnicodeString>>::__end_ptr(&raw const (*__x).__layout),
            Self::size(__x),
        );
        this
    }

    #[inline]
    pub unsafe fn push_back_copy_unicode_string(this: *mut Self, __x: *const UnicodeString) {
        Self::emplace_back_unicode_string(this, __x);
    }

    #[inline]
    pub unsafe fn push_back_unicode_string(this: *mut Self, __x: *mut UnicodeString) {
        Self::emplace_back_unicode_string_move(this, __x);
    }

    #[inline]
    pub unsafe fn clear_unicode_string(this: *mut Self) {
        Self::__base_destruct_at_end_unicode_string(
            this,
            __vector_layout::<UnicodeString, allocator<UnicodeString>>::__begin_ptr_mut(&raw mut (*this).__layout),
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
        let mut soon_to_be_end =
            __vector_layout::<UnicodeString, allocator<UnicodeString>>::__end_ptr_mut(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<UnicodeString>>::destroy_unicode_string(
                *__vector_layout::<UnicodeString, allocator<UnicodeString>>::__alloc_mut(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        __vector_layout::<UnicodeString, allocator<UnicodeString>>::__set_bound_using_pointer(
            &raw mut (*this).__layout,
            __new_last,
        );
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
            __vector_layout::<UnicodeString, allocator<UnicodeString>>::__alloc_mut(&raw mut (*this).__layout),
            __first,
            __last,
            tx.__pos,
        );
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_unicode_string(
        this: *mut Self,
        __args: *const UnicodeString,
    ) -> *mut UnicodeString {
        rt::scoped!(
            __split_buffer<UnicodeString>,
            v = __split_buffer::<UnicodeString>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::<UnicodeString, allocator<UnicodeString>>::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::<__split_buffer<UnicodeString>, UnicodeString>::end(&raw mut v.base);
        allocator_traits::<allocator<UnicodeString>>::construct_unicode_string(
            *__vector_layout::<UnicodeString, allocator<UnicodeString>>::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<UnicodeString>, UnicodeString>::__set_sentinel(
            &raw mut v.base,
            end,
        );
        __vector_layout::<UnicodeString, allocator<UnicodeString>>::__relocate_unicode_string(
            &raw mut (*this).__layout,
            &raw mut v,
        );
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_unicode_string_move(
        this: *mut Self,
        __args: *mut UnicodeString,
    ) -> *mut UnicodeString {
        rt::scoped!(
            __split_buffer<UnicodeString>,
            v = __split_buffer::<UnicodeString>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::<UnicodeString, allocator<UnicodeString>>::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::<__split_buffer<UnicodeString>, UnicodeString>::end(&raw mut v.base);
        allocator_traits::<allocator<UnicodeString>>::construct_unicode_string_move(
            *__vector_layout::<UnicodeString, allocator<UnicodeString>>::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<UnicodeString>, UnicodeString>::__set_sentinel(
            &raw mut v.base,
            end,
        );
        __vector_layout::<UnicodeString, allocator<UnicodeString>>::__relocate_unicode_string(
            &raw mut (*this).__layout,
            &raw mut v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_unicode_string(this: *mut Self, __args: *const UnicodeString) -> *mut UnicodeString {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<UnicodeString>>::construct_unicode_string(
                *__vector_layout::<UnicodeString, allocator<UnicodeString>>::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::<UnicodeString, allocator<UnicodeString>>::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::<UnicodeString, allocator<UnicodeString>>::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_unicode_string(this, __args);
        }
        __vector_layout::<UnicodeString, allocator<UnicodeString>>::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_unicode_string_move(this: *mut Self, __args: *mut UnicodeString) -> *mut UnicodeString {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<UnicodeString>>::construct_unicode_string_move(
                *__vector_layout::<UnicodeString, allocator<UnicodeString>>::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::<UnicodeString, allocator<UnicodeString>>::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::<UnicodeString, allocator<UnicodeString>>::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_unicode_string_move(this, __args);
        }
        __vector_layout::<UnicodeString, allocator<UnicodeString>>::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

impl vector<thread, allocator<thread>> {
    #[inline]
    pub unsafe fn destroy_thread(this: *mut Self) {
        VectorDestroyVectorThread::call_thread(&mut VectorDestroyVectorThread::new(this));
    }

    #[inline]
    pub unsafe fn clear_thread(this: *mut Self) {
        Self::__base_destruct_at_end_thread(
            this,
            __vector_layout::<thread, allocator<thread>>::__begin_ptr_mut(&raw mut (*this).__layout),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_thread(this: *mut Self, __new_last: *mut thread) {
        let mut soon_to_be_end = __vector_layout::<thread, allocator<thread>>::__end_ptr_mut(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<thread>>::destroy_thread(
                *__vector_layout::<thread, allocator<thread>>::__alloc_mut(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        __vector_layout::<thread, allocator<thread>>::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }
}

impl vector<UnorderedMapMap, allocator<UnorderedMapMap>> {
    #[inline]
    pub unsafe fn destroy_heap_object(this: *mut Self) {
        VectorDestroyVectorHeapObjectUnorderedMap::call_heap_object(
            &mut VectorDestroyVectorHeapObjectUnorderedMap::new(this),
        );
    }

    #[inline]
    pub unsafe fn clear_heap_object(this: *mut Self) {
        Self::__base_destruct_at_end_heap_object(
            this,
            __vector_layout::<UnorderedMapMap, allocator<UnorderedMapMap>>::__begin_ptr_mut(&raw mut (*this).__layout),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_heap_object(this: *mut Self, __new_last: *mut UnorderedMapMap) {
        let mut soon_to_be_end =
            __vector_layout::<UnorderedMapMap, allocator<UnorderedMapMap>>::__end_ptr_mut(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<UnorderedMapMap>>::destroy_heap_object(
                *__vector_layout::<UnorderedMapMap, allocator<UnorderedMapMap>>::__alloc_mut(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        __vector_layout::<UnorderedMapMap, allocator<UnorderedMapMap>>::__set_bound_using_pointer(
            &raw mut (*this).__layout,
            __new_last,
        );
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_heap_object_unordered_map(
        this: *mut Self,
        __args: *mut UnorderedMapMap,
    ) -> *mut UnorderedMapMap {
        rt::scoped!(
            __split_buffer<UnorderedMapMap>,
            v = __split_buffer::<UnorderedMapMap>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::<UnorderedMapMap, allocator<UnorderedMapMap>>::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end =
            __split_buffer_size_layout::<__split_buffer<UnorderedMapMap>, UnorderedMapMap>::end(&raw mut v.base);
        allocator_traits::<allocator<UnorderedMapMap>>::construct_heap_object(
            *__vector_layout::<UnorderedMapMap, allocator<UnorderedMapMap>>::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<UnorderedMapMap>, UnorderedMapMap>::__set_sentinel(
            &raw mut v.base,
            end,
        );
        __vector_layout::<UnorderedMapMap, allocator<UnorderedMapMap>>::__relocate_heap_object(
            &raw mut (*this).__layout,
            &raw mut v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_heap_object_unordered_map(
        this: *mut Self,
        __args: *mut UnorderedMapMap,
    ) -> *mut UnorderedMapMap {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<UnorderedMapMap>>::construct_heap_object(
                *__vector_layout::<UnorderedMapMap, allocator<UnorderedMapMap>>::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::<UnorderedMapMap, allocator<UnorderedMapMap>>::__end_ptr_mut(
                    &raw mut (*this).__layout,
                ),
                __args,
            );
            __vector_layout::<UnorderedMapMap, allocator<UnorderedMapMap>>::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_heap_object_unordered_map(this, __args);
        }
        __vector_layout::<UnorderedMapMap, allocator<UnorderedMapMap>>::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorU8Vector {
    #[inline]
    pub unsafe fn from_initializer_list_u8(__il: initializer_list<vector<u8, allocator<u8>>>) -> Self {
        let mut this = Self { __layout: VectorLayoutU8Vector::new(), _of: std::marker::PhantomData };
        Self::__init_with_size_u8(&raw mut this, __il.begin(), __il.end(), __il.size());
        this
    }

    #[inline]
    pub unsafe fn assign_first_u8(
        this: *mut Self,
        __first: *const vector<u8, allocator<u8>>,
        __last: *const vector<u8, allocator<u8>>,
    ) {
        Self::__assign_with_size_u8(
            this,
            __first,
            __last,
            distance::<*const vector<u8, allocator<u8>>>(__first, __last),
        );
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, __il: initializer_list<vector<u8, allocator<u8>>>) {
        Self::assign_first_u8(this, __il.begin(), __il.end());
    }

    #[inline]
    pub unsafe fn __init_with_size_u8(
        this: *mut Self,
        __first: *const vector<u8, allocator<u8>>,
        __last: *const vector<u8, allocator<u8>>,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<VectorDestroyVectorU8Vector>);
        __make_exception_guard::<
            __exception_guard_noexceptions<VectorDestroyVectorU8Vector>,
            VectorDestroyVectorU8Vector,
        >(&raw mut guard, VectorDestroyVectorU8Vector::new(this));
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_first_u8_vector(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<VectorDestroyVectorU8Vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __construct_at_end_first_u8_vector(
        this: *mut Self,
        __first: *const vector<u8, allocator<u8>>,
        __last: *const vector<u8, allocator<u8>>,
        __n: usize,
    ) {
        rt::scoped!(VectorConstructTransactionU8Vector, tx = VectorConstructTransactionU8Vector::new(this, __n));
        tx.__pos = __uninitialized_allocator_copy_u8_vector(
            VectorLayoutU8Vector::__alloc_mut(&raw mut (*this).__layout),
            __first,
            __last,
            tx.__pos,
        );
    }

    // The `_Iterator` in `*_with_size` functions can be input-only only if called from `*_range` (since C++23).
    // Otherwise, `_Iterator` is a forward iterator.

    #[inline]
    pub unsafe fn __assign_with_size_u8(
        this: *mut Self,
        __first: *const vector<u8, allocator<u8>>,
        __last: *const vector<u8, allocator<u8>>,
        __n: isize,
    ) {
        let new_size = __n as usize;
        if new_size <= Self::capacity(this) {
            let size = Self::size(this);
            if new_size > size {
                let mid = __copy_n_u8_vector(
                    __first,
                    size as isize,
                    VectorLayoutU8Vector::__begin_ptr_mut(&raw mut (*this).__layout),
                )
                .__in;
                Self::__construct_at_end_first_u8_vector(this, mid, __last, new_size.wrapping_sub(size));
            } else {
                let m =
                    __copy_u8_vector(__first, __last, VectorLayoutU8Vector::__begin_ptr_mut(&raw mut (*this).__layout))
                        .__out;
                Self::__destruct_at_end_ptr(this, m);
            }
        } else {
            Self::__vdeallocate_2(this);
            Self::__vallocate(this, Self::__recommend(this, new_size));
            Self::__construct_at_end_first_u8_vector(this, __first, __last, new_size);
        }
    }
}

impl vector<WasmCompilationUnit, allocator<WasmCompilationUnit>> {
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
            distance_2::<__wrap_iter<*mut WasmCompilationUnit>, *mut WasmCompilationUnit>(__first, __last),
        );
    }

    #[inline]
    pub unsafe fn insert_copy_with_last_wasm_compilation_unit(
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
            distance_2::<__wrap_iter<*mut WasmCompilationUnit>, *mut WasmCompilationUnit>(__first, __last),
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
            *__vector_layout::<WasmCompilationUnit, allocator<WasmCompilationUnit>>::__alloc_mut(
                &raw mut (*this).__layout,
            ),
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
                    __vector_layout::<WasmCompilationUnit, allocator<WasmCompilationUnit>>::__begin_ptr_mut(
                        &raw mut (*this).__layout,
                    ),
                )
                .__in;
                Self::__construct_at_end_first_wasm_compilation_unit(this, mid, __last, new_size.wrapping_sub(size));
            } else {
                let m = __copy_9::<__wrap_iter<*mut WasmCompilationUnit>, WasmCompilationUnit, 7>(
                    __first,
                    __last,
                    __vector_layout::<WasmCompilationUnit, allocator<WasmCompilationUnit>>::__begin_ptr_mut(
                        &raw mut (*this).__layout,
                    ),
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
        let old_last = __vector_layout::<WasmCompilationUnit, allocator<WasmCompilationUnit>>::__end_ptr_mut(
            &raw mut (*this).__layout,
        );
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
                >(
                    *__vector_layout::<WasmCompilationUnit, allocator<WasmCompilationUnit>>::__alloc_mut(
                        &raw mut (*this).__layout,
                    ),
                    pos,
                    *i,
                );
                i = i.add(1);
                pos = pos.add(1);
                tx.__pos = pos;
            }
        }
        move_backward_5::<WasmCompilationUnit, 7>(__from_s, __from_s.offset(n), old_last);
    }

    #[inline]
    pub unsafe fn __insert_with_size_wasm_compilation_unit(
        this: *mut Self,
        __position: __wrap_iter<*const WasmCompilationUnit>,
        __first: __wrap_iter<*mut WasmCompilationUnit>,
        __last: __wrap_iter<*mut WasmCompilationUnit>,
        __n: isize,
    ) -> __wrap_iter<*mut WasmCompilationUnit> {
        let mut p = __vector_layout::<WasmCompilationUnit, allocator<WasmCompilationUnit>>::__begin_ptr_mut(
            &raw mut (*this).__layout,
        )
        .offset(sub_wrap_iter_ptr_wrap_iter::<WasmCompilationUnit>(__position, Self::begin_mut(this)));
        if __n > 0 {
            if __n
                <= __vector_layout::<WasmCompilationUnit, allocator<WasmCompilationUnit>>::__remaining_capacity(
                    &raw const (*this).__layout,
                ) as isize
            {
                let end = __vector_layout::<WasmCompilationUnit, allocator<WasmCompilationUnit>>::__end_ptr_mut(
                    &raw mut (*this).__layout,
                );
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
                rt::scoped!(
                    __split_buffer<WasmCompilationUnit>,
                    v = __split_buffer::<WasmCompilationUnit>::new(
                        Self::__recommend(this, Self::size(this).wrapping_add(__n as usize)),
                        rt::ptr_diff(
                            p,
                            __vector_layout::<WasmCompilationUnit, allocator<WasmCompilationUnit>>::__begin_ptr_mut(
                                &raw mut (*this).__layout
                            )
                        ) as usize,
                        *__vector_layout::<WasmCompilationUnit, allocator<WasmCompilationUnit>>::__alloc_mut(
                            &raw mut (*this).__layout
                        )
                    )
                );
                __split_buffer::<WasmCompilationUnit>::__construct_at_end_with_size_wrap_iter_3(
                    &raw mut v,
                    __first,
                    __n as usize,
                );
                p = __vector_layout::<WasmCompilationUnit, allocator<WasmCompilationUnit>>::__relocate_with_pivot::<
                    __split_buffer<WasmCompilationUnit>,
                >(&raw mut (*this).__layout, &raw mut v, p);
            }
        }
        Self::__make_iter(this, p)
    }
}

impl vector<string, allocator<string>> {
    #[inline]
    pub unsafe fn push_back_copy_string_basic_string_2(this: *mut Self, __x: *const string) {
        Self::emplace_back_10::<*const string>(this, __x);
    }
}

impl vector<PatternData, allocator<PatternData>> {
    #[inline]
    pub unsafe fn push_back_copy_pattern_data(this: *mut Self, __x: *const PatternData) {
        Self::emplace_back_pattern_data(this, __x);
    }

    #[inline]
    pub unsafe fn push_back_pattern_data(this: *mut Self, __x: *mut PatternData) {
        Self::emplace_back_pattern_data_move(this, __x);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_pattern_data(
        this: *mut Self,
        __args: *const PatternData,
    ) -> *mut PatternData {
        rt::scoped!(
            __split_buffer<PatternData>,
            v = __split_buffer::<PatternData>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::<PatternData, allocator<PatternData>>::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::<__split_buffer<PatternData>, PatternData>::end(&raw mut v.base);
        allocator_traits::<allocator<PatternData>>::construct_ref_5::<
            allocator<PatternData>,
            PatternData,
            *const PatternData,
            0,
        >(
            *__vector_layout::<PatternData, allocator<PatternData>>::__alloc_mut(&raw mut (*this).__layout), end, __args
        );
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<PatternData>, PatternData>::__set_sentinel(&raw mut v.base, end);
        __vector_layout::<PatternData, allocator<PatternData>>::__relocate_pattern_data(
            &raw mut (*this).__layout,
            &raw mut v,
        );
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_pattern_data_move(
        this: *mut Self,
        __args: *mut PatternData,
    ) -> *mut PatternData {
        rt::scoped!(
            __split_buffer<PatternData>,
            v = __split_buffer::<PatternData>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::<PatternData, allocator<PatternData>>::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::<__split_buffer<PatternData>, PatternData>::end(&raw mut v.base);
        allocator_traits::<allocator<PatternData>>::construct_allocator_11(
            *__vector_layout::<PatternData, allocator<PatternData>>::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<PatternData>, PatternData>::__set_sentinel(&raw mut v.base, end);
        __vector_layout::<PatternData, allocator<PatternData>>::__relocate_pattern_data(
            &raw mut (*this).__layout,
            &raw mut v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_pattern_data(this: *mut Self, __args: *const PatternData) -> *mut PatternData {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<PatternData>>::construct_ref_5::<
                allocator<PatternData>,
                PatternData,
                *const PatternData,
                0,
            >(
                *__vector_layout::<PatternData, allocator<PatternData>>::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::<PatternData, allocator<PatternData>>::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::<PatternData, allocator<PatternData>>::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_pattern_data(this, __args);
        }
        __vector_layout::<PatternData, allocator<PatternData>>::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_pattern_data_move(this: *mut Self, __args: *mut PatternData) -> *mut PatternData {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<PatternData>>::construct_allocator_11(
                *__vector_layout::<PatternData, allocator<PatternData>>::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::<PatternData, allocator<PatternData>>::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::<PatternData, allocator<PatternData>>::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_pattern_data_move(this, __args);
        }
        __vector_layout::<PatternData, allocator<PatternData>>::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

impl vector<V8StackTraceId, allocator<V8StackTraceId>> {
    #[inline]
    pub unsafe fn push_back_copy_v8_stack_trace_id(this: *mut Self, __x: *const V8StackTraceId) {
        Self::emplace_back_v8_stack_trace_id(this, __x);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_v8_stack_trace_id_allocator(this: *mut Self) -> *mut V8StackTraceId {
        rt::scoped!(
            __split_buffer<V8StackTraceId>,
            v = __split_buffer::<V8StackTraceId>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::<V8StackTraceId, allocator<V8StackTraceId>>::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end =
            __split_buffer_size_layout::<__split_buffer<V8StackTraceId>, V8StackTraceId>::end(&raw mut v.base);
        allocator_traits::<allocator<V8StackTraceId>>::construct_allocator_3(
            *__vector_layout::<V8StackTraceId, allocator<V8StackTraceId>>::__alloc_mut(&raw mut (*this).__layout),
            end,
        );
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<V8StackTraceId>, V8StackTraceId>::__set_sentinel(
            &raw mut v.base,
            end,
        );
        __vector_layout::<V8StackTraceId, allocator<V8StackTraceId>>::__relocate_split_buffer_6(
            &raw mut (*this).__layout,
            &raw mut v,
        );
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_v8_stack_trace_id(
        this: *mut Self,
        __args: *const V8StackTraceId,
    ) -> *mut V8StackTraceId {
        rt::scoped!(
            __split_buffer<V8StackTraceId>,
            v = __split_buffer::<V8StackTraceId>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::<V8StackTraceId, allocator<V8StackTraceId>>::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end =
            __split_buffer_size_layout::<__split_buffer<V8StackTraceId>, V8StackTraceId>::end(&raw mut v.base);
        allocator_traits::<allocator<V8StackTraceId>>::construct_ref_6::<allocator<V8StackTraceId>, V8StackTraceId>(
            *__vector_layout::<V8StackTraceId, allocator<V8StackTraceId>>::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<V8StackTraceId>, V8StackTraceId>::__set_sentinel(
            &raw mut v.base,
            end,
        );
        __vector_layout::<V8StackTraceId, allocator<V8StackTraceId>>::__relocate_split_buffer_6(
            &raw mut (*this).__layout,
            &raw mut v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_v8_stack_trace_id_allocator(this: *mut Self) -> *mut V8StackTraceId {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<V8StackTraceId>>::construct_allocator_3(
                *__vector_layout::<V8StackTraceId, allocator<V8StackTraceId>>::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::<V8StackTraceId, allocator<V8StackTraceId>>::__end_ptr_mut(&raw mut (*this).__layout),
            );
            __vector_layout::<V8StackTraceId, allocator<V8StackTraceId>>::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_v8_stack_trace_id_allocator(this);
        }
        __vector_layout::<V8StackTraceId, allocator<V8StackTraceId>>::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_v8_stack_trace_id(
        this: *mut Self,
        __args: *const V8StackTraceId,
    ) -> *mut V8StackTraceId {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<V8StackTraceId>>::construct_ref_6::<allocator<V8StackTraceId>, V8StackTraceId>(
                *__vector_layout::<V8StackTraceId, allocator<V8StackTraceId>>::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::<V8StackTraceId, allocator<V8StackTraceId>>::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::<V8StackTraceId, allocator<V8StackTraceId>>::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_v8_stack_trace_id(this, __args);
        }
        __vector_layout::<V8StackTraceId, allocator<V8StackTraceId>>::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorStringPairString {
    #[inline]
    pub unsafe fn push_back_string_string_2(this: *mut Self, __x: *mut pair<string, string>) {
        Self::emplace_back_string_pair_string_move_2(this, __x);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_string_pair_string_move_2(
        this: *mut Self,
        __args: *mut pair<string, string>,
    ) -> *mut pair<string, string> {
        rt::scoped!(
            __split_buffer<pair<string, string>>,
            v = __split_buffer::<pair<string, string>>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutStringPairString::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutStringPairString::end(&raw mut v.base);
        allocator_traits::<allocator<pair<string, string>>>::construct_pair_pair(
            *VectorLayoutStringPairString::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutStringPairString::__set_sentinel(&raw mut v.base, end);
        VectorLayoutStringPairString::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_string_pair_string_move_2(
        this: *mut Self,
        __args: *mut pair<string, string>,
    ) -> *mut pair<string, string> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<pair<string, string>>>::construct_pair_pair(
                *VectorLayoutStringPairString::__alloc_mut(&raw mut (*this).__layout),
                VectorLayoutStringPairString::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutStringPairString::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_string_pair_string_move_2(this, __args);
        }
        VectorLayoutStringPairString::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

impl vector<PairString16, allocator<PairString16>> {
    #[inline]
    pub unsafe fn push_back_string16(this: *mut Self, __x: *mut PairString16) {
        Self::emplace_back_string16(this, __x);
    }

    #[inline]
    pub unsafe fn pop_back_string16(this: *mut Self) {
        rt::check!(!Self::empty(this), __libcpp_verbose_abort(c"%s".as_ptr(), c"vector.h:504: libc++ Hardening assertion !empty() failed: vector::pop_back called on an empty vector\n".as_ptr()));
        allocator_traits::<allocator<PairString16>>::destroy_pair::<
            String16,
            unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
        >(
            *__vector_layout::<PairString16, allocator<PairString16>>::__alloc_mut(&raw mut (*this).__layout),
            __vector_layout::<PairString16, allocator<PairString16>>::__end_ptr_mut(&raw mut (*this).__layout).sub(1),
        );
        __vector_layout::<PairString16, allocator<PairString16>>::__change_size(&raw mut (*this).__layout, -1);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_string16(this: *mut Self, __args: *mut PairString16) -> *mut PairString16 {
        rt::scoped!(
            __split_buffer<PairString16>,
            v = __split_buffer::<PairString16>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::<PairString16, allocator<PairString16>>::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::<__split_buffer<PairString16>, PairString16>::end(&raw mut v.base);
        allocator_traits::<allocator<PairString16>>::construct_pair_pair(
            *__vector_layout::<PairString16, allocator<PairString16>>::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<PairString16>, PairString16>::__set_sentinel(&raw mut v.base, end);
        __vector_layout::<PairString16, allocator<PairString16>>::__relocate_pair(
            &raw mut (*this).__layout,
            &raw mut v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_string16(this: *mut Self, __args: *mut PairString16) -> *mut PairString16 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<PairString16>>::construct_pair_pair(
                *__vector_layout::<PairString16, allocator<PairString16>>::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::<PairString16, allocator<PairString16>>::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::<PairString16, allocator<PairString16>>::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_string16(this, __args);
        }
        __vector_layout::<PairString16, allocator<PairString16>>::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

impl vector<usize, allocator<usize>> {
    #[inline]
    pub unsafe fn push_back_usize(this: *mut Self, __x: usize) { Self::emplace_back_usize(this, __x); }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_i32(this: *mut Self, __args: i32) -> *mut usize {
        rt::scoped!(
            SplitBufferUsize,
            v = SplitBufferUsize::new_2(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::<usize, allocator<usize>>::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::<SplitBufferUsize, usize>::end(&raw mut v.base);
        allocator_traits::<allocator<usize>>::construct_usize_allocator(
            *__vector_layout::<usize, allocator<usize>>::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::<SplitBufferUsize, usize>::__set_sentinel(&raw mut v.base, end);
        __vector_layout::<usize, allocator<usize>>::__relocate_usize(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_i32(this: *mut Self, __args: i32) -> *mut usize {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<usize>>::construct_usize_allocator(
                *__vector_layout::<usize, allocator<usize>>::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::<usize, allocator<usize>>::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::<usize, allocator<usize>>::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_i32(this, __args);
        }
        __vector_layout::<usize, allocator<usize>>::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

impl vector<PatternItem, allocator<PatternItem>> {
    #[inline]
    pub unsafe fn push_back_pattern_item(this: *mut Self, __x: *mut PatternItem) {
        Self::emplace_back_pattern_item(this, __x);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_pattern_item(this: *mut Self, __args: *mut PatternItem) -> *mut PatternItem {
        rt::scoped!(
            __split_buffer<PatternItem>,
            v = __split_buffer::<PatternItem>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::<PatternItem, allocator<PatternItem>>::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::<__split_buffer<PatternItem>, PatternItem>::end(&raw mut v.base);
        allocator_traits::<allocator<PatternItem>>::construct_allocator_8(
            *__vector_layout::<PatternItem, allocator<PatternItem>>::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<PatternItem>, PatternItem>::__set_sentinel(&raw mut v.base, end);
        __vector_layout::<PatternItem, allocator<PatternItem>>::__relocate_pattern_item(
            &raw mut (*this).__layout,
            &raw mut v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_pattern_item(this: *mut Self, __args: *mut PatternItem) -> *mut PatternItem {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<PatternItem>>::construct_allocator_8(
                *__vector_layout::<PatternItem, allocator<PatternItem>>::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::<PatternItem, allocator<PatternItem>>::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::<PatternItem, allocator<PatternItem>>::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_pattern_item(this, __args);
        }
        __vector_layout::<PatternItem, allocator<PatternItem>>::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorStackMemory {
    #[inline]
    pub unsafe fn pop_back_stack_memory(this: *mut Self) {
        rt::check!(!Self::empty(this), __libcpp_verbose_abort(c"%s".as_ptr(), c"vector.h:504: libc++ Hardening assertion !empty() failed: vector::pop_back called on an empty vector\n".as_ptr()));
        AllocatorTraitsStackMemory::destroy_unique_ptr_2(
            *VectorLayoutStackMemory::__alloc_mut(&raw mut (*this).__layout),
            VectorLayoutStackMemory::__end_ptr_mut(&raw mut (*this).__layout).sub(1),
        );
        VectorLayoutStackMemory::__change_size(&raw mut (*this).__layout, -1);
    }
}

impl vector<PairU8SpanDomainDispatcher, allocator<PairU8SpanDomainDispatcher>> {
    #[inline]
    pub unsafe fn insert_u8(
        this: *mut Self,
        __position: __wrap_iter<*const PairU8SpanDomainDispatcher>,
        __x: *mut PairU8SpanDomainDispatcher,
    ) -> __wrap_iter<*mut PairU8SpanDomainDispatcher> {
        Self::emplace_u8_span(this, __position, __x)
    }

    #[inline]
    pub unsafe fn __move_range_u8(
        this: *mut Self,
        __from_s: *mut PairU8SpanDomainDispatcher,
        __from_e: *mut PairU8SpanDomainDispatcher,
        __to: *mut PairU8SpanDomainDispatcher,
    ) {
        let old_last =
            __vector_layout::<PairU8SpanDomainDispatcher, allocator<PairU8SpanDomainDispatcher>>::__end_ptr_mut(
                &raw mut (*this).__layout,
            );
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i = __from_s.offset(n);
            rt::scoped!(
                VectorConstructTransactionU8PairDomainDispatcher,
                tx = VectorConstructTransactionU8PairDomainDispatcher::new(this, rt::ptr_diff(__from_e, i) as usize)
            );
            let mut pos = tx.__pos;
            while i < __from_e {
                allocator_traits::<allocator<PairU8SpanDomainDispatcher>>::construct::<
                    PairU8SpanDomainDispatcher,
                    *mut PairU8SpanDomainDispatcher,
                    (),
                    false,
                    (),
                    (),
                    false,
                >(
                    *__vector_layout::<PairU8SpanDomainDispatcher, allocator<PairU8SpanDomainDispatcher>>::__alloc_mut(
                        &raw mut (*this).__layout,
                    ),
                    pos,
                    i,
                );
                i = i.add(1);
                pos = pos.add(1);
                tx.__pos = pos;
            }
        }
        move_backward(__from_s, __from_s.offset(n), old_last);
    }

    #[inline]
    pub unsafe fn emplace_u8_span(
        this: *mut Self,
        __position: __wrap_iter<*const PairU8SpanDomainDispatcher>,
        __args: *mut PairU8SpanDomainDispatcher,
    ) -> __wrap_iter<*mut PairU8SpanDomainDispatcher> {
        let mut p =
            __vector_layout::<PairU8SpanDomainDispatcher, allocator<PairU8SpanDomainDispatcher>>::__begin_ptr_mut(
                &raw mut (*this).__layout,
            )
            .offset(sub_wrap_iter_ptr_wrap_iter::<PairU8SpanDomainDispatcher>(__position, Self::begin_mut(this)));
        if Self::size(this) != Self::capacity(this) {
            let end =
                __vector_layout::<PairU8SpanDomainDispatcher, allocator<PairU8SpanDomainDispatcher>>::__end_ptr_mut(
                    &raw mut (*this).__layout,
                );
            if p == end {
                Self::__emplace_back_assume_capacity(this, __args);
            } else {
                rt::object!(tmp = __temp_value::<PairU8SpanDomainDispatcher>::construct_allocator(__vector_layout::<PairU8SpanDomainDispatcher, allocator<PairU8SpanDomainDispatcher>>::__alloc_mut(&raw mut (*this).__layout), __args));
                Self::__move_range_u8(this, p, end, p.add(1));
                PairU8SpanDomainDispatcher::assign_move_pair_move_2(
                    p,
                    __temp_value::<PairU8SpanDomainDispatcher>::get(tmp),
                );
            }
        } else {
            rt::scoped!(__split_buffer<PairU8SpanDomainDispatcher>, v = __split_buffer::<PairU8SpanDomainDispatcher>::new(Self::__recommend(this, Self::size(this).wrapping_add(1)), rt::ptr_diff(p, __vector_layout::<PairU8SpanDomainDispatcher, allocator<PairU8SpanDomainDispatcher>>::__begin_ptr_mut(&raw mut (*this).__layout)) as usize, *__vector_layout::<PairU8SpanDomainDispatcher, allocator<PairU8SpanDomainDispatcher>>::__alloc_mut(&raw mut (*this).__layout)));
            __split_buffer::<PairU8SpanDomainDispatcher>::emplace_back_u8_span(&raw mut v, __args);
            p = __vector_layout::<PairU8SpanDomainDispatcher, allocator<PairU8SpanDomainDispatcher>>::__relocate_with_pivot::<__split_buffer<PairU8SpanDomainDispatcher>>(&raw mut (*this).__layout, &raw mut v, p);
        }
        Self::__make_iter(this, p)
    }
}

impl vector<u16, allocator<u16>> {
    #[inline]
    pub unsafe fn insert_copy_with_last_i8(
        this: *mut Self,
        __position: __wrap_iter<*const u16>,
        __first: *mut i8,
        __last: *mut i8,
    ) -> __wrap_iter<*mut u16> {
        Self::__insert_with_size_i8(this, __position, __first, __last, distance::<*mut i8>(__first, __last))
    }

    #[inline]
    pub unsafe fn insert_copy_with_last_str_u16(
        this: *mut Self,
        __position: __wrap_iter<*const u16>,
        __first: *const i8,
        __last: *const i8,
    ) -> __wrap_iter<*mut u16> {
        Self::__insert_with_size_str(this, __position, __first, __last, distance::<*const i8>(__first, __last))
    }

    #[inline]
    pub unsafe fn insert_copy_with_last_u16(
        this: *mut Self,
        __position: __wrap_iter<*const u16>,
        __first: *const u16,
        __last: *const u16,
    ) -> __wrap_iter<*mut u16> {
        Self::__insert_with_size_u16(this, __position, __first, __last, distance::<*const u16>(__first, __last))
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked_i8(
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
                        __vector_layout::<u16, allocator<u16>>::__alloc_mut(&raw mut (*this).__layout),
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
        rt::scoped!(VectorConstructTransactionU16, tx = VectorConstructTransactionU16::new(this, __n));
        tx.__pos = __uninitialized_allocator_copy_u16(
            __vector_layout::<u16, allocator<u16>>::__alloc_mut(&raw mut (*this).__layout),
            __first,
            __last,
            tx.__pos,
        );
    }

    #[inline]
    pub unsafe fn __insert_with_size_i8(
        this: *mut Self,
        __position: __wrap_iter<*const u16>,
        __first: *mut i8,
        __last: *mut i8,
        __n: isize,
    ) -> __wrap_iter<*mut u16> {
        let mut p = __vector_layout::<u16, allocator<u16>>::__begin_ptr_mut(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter::<u16>(__position, Self::begin_mut(this)));
        if __n > 0 {
            if __n <= __vector_layout::<u16, allocator<u16>>::__remaining_capacity(&raw const (*this).__layout) as isize
            {
                let end = __vector_layout::<u16, allocator<u16>>::__end_ptr_mut(&raw mut (*this).__layout);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next::<*mut i8>(__first, dx);
                    Self::__construct_at_end_first::<*mut i8, *mut i8>(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__move_range_3(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_i8(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range_3(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_i8(this, __first, __n, p);
                }
            } else {
                rt::scoped!(
                    __split_buffer<u16>,
                    v = __split_buffer::<u16>::new(
                        Self::__recommend(this, Self::size(this).wrapping_add(__n as usize)),
                        rt::ptr_diff(
                            p,
                            __vector_layout::<u16, allocator<u16>>::__begin_ptr_mut(&raw mut (*this).__layout)
                        ) as usize,
                        *__vector_layout::<u16, allocator<u16>>::__alloc_mut(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<u16>::__construct_at_end_with_size_i8(&raw mut v, __first, __n as usize);
                p = __vector_layout::<u16, allocator<u16>>::__relocate_with_pivot::<__split_buffer<u16>>(
                    &raw mut (*this).__layout,
                    &raw mut v,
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
        let mut p = __vector_layout::<u16, allocator<u16>>::__begin_ptr_mut(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter::<u16>(__position, Self::begin_mut(this)));
        if __n > 0 {
            if __n <= __vector_layout::<u16, allocator<u16>>::__remaining_capacity(&raw const (*this).__layout) as isize
            {
                let end = __vector_layout::<u16, allocator<u16>>::__end_ptr_mut(&raw mut (*this).__layout);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next::<*const i8>(__first, dx);
                    Self::__construct_at_end_first_u16(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__move_range_3(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked::<i8>(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range_3(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked::<i8>(this, __first, __n, p);
                }
            } else {
                rt::scoped!(
                    __split_buffer<u16>,
                    v = __split_buffer::<u16>::new(
                        Self::__recommend(this, Self::size(this).wrapping_add(__n as usize)),
                        rt::ptr_diff(
                            p,
                            __vector_layout::<u16, allocator<u16>>::__begin_ptr_mut(&raw mut (*this).__layout)
                        ) as usize,
                        *__vector_layout::<u16, allocator<u16>>::__alloc_mut(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<u16>::__construct_at_end_with_size_str(&raw mut v, __first, __n as usize);
                p = __vector_layout::<u16, allocator<u16>>::__relocate_with_pivot::<__split_buffer<u16>>(
                    &raw mut (*this).__layout,
                    &raw mut v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn __insert_with_size_u16(
        this: *mut Self,
        __position: __wrap_iter<*const u16>,
        __first: *const u16,
        __last: *const u16,
        __n: isize,
    ) -> __wrap_iter<*mut u16> {
        let mut p = __vector_layout::<u16, allocator<u16>>::__begin_ptr_mut(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter::<u16>(__position, Self::begin_mut(this)));
        if __n > 0 {
            if __n <= __vector_layout::<u16, allocator<u16>>::__remaining_capacity(&raw const (*this).__layout) as isize
            {
                let end = __vector_layout::<u16, allocator<u16>>::__end_ptr_mut(&raw mut (*this).__layout);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next::<*const u16>(__first, dx);
                    Self::__construct_at_end_first_ptr(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__move_range_3(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked::<u16>(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range_3(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked::<u16>(this, __first, __n, p);
                }
            } else {
                rt::scoped!(
                    __split_buffer<u16>,
                    v = __split_buffer::<u16>::new(
                        Self::__recommend(this, Self::size(this).wrapping_add(__n as usize)),
                        rt::ptr_diff(
                            p,
                            __vector_layout::<u16, allocator<u16>>::__begin_ptr_mut(&raw mut (*this).__layout)
                        ) as usize,
                        *__vector_layout::<u16, allocator<u16>>::__alloc_mut(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<u16>::__construct_at_end_with_size(&raw mut v, __first, __n as usize);
                p = __vector_layout::<u16, allocator<u16>>::__relocate_with_pivot::<__split_buffer<u16>>(
                    &raw mut (*this).__layout,
                    &raw mut v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }
}

impl vector<PairU8SpanU8, allocator<PairU8SpanU8>> {
    #[inline]
    pub unsafe fn insert_copy_with_last_u8_span(
        this: *mut Self,
        __position: __wrap_iter<*const PairU8SpanU8>,
        __first: __wrap_iter<*const PairU8SpanU8>,
        __last: __wrap_iter<*const PairU8SpanU8>,
    ) -> __wrap_iter<*mut PairU8SpanU8> {
        Self::__insert_with_size_u8_span(
            this,
            __position,
            __first,
            __last,
            distance_2::<__wrap_iter<*const PairU8SpanU8>, *const PairU8SpanU8>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn __move_range_u8(
        this: *mut Self,
        __from_s: *mut PairU8SpanU8,
        __from_e: *mut PairU8SpanU8,
        __to: *mut PairU8SpanU8,
    ) {
        let old_last =
            __vector_layout::<PairU8SpanU8, allocator<PairU8SpanU8>>::__end_ptr_mut(&raw mut (*this).__layout);
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i = __from_s.offset(n);
            rt::scoped!(
                VectorConstructTransactionU8PairU8,
                tx = VectorConstructTransactionU8PairU8::new(this, rt::ptr_diff(__from_e, i) as usize)
            );
            let mut pos = tx.__pos;
            while i < __from_e {
                allocator_traits::<allocator<PairU8SpanU8>>::construct_ref_4::<allocator<PairU8SpanU8>, PairU8SpanU8>(
                    *__vector_layout::<PairU8SpanU8, allocator<PairU8SpanU8>>::__alloc_mut(&raw mut (*this).__layout),
                    pos,
                    i,
                );
                i = i.add(1);
                pos = pos.add(1);
                tx.__pos = pos;
            }
        }
        move_backward_2::<PairU8SpanU8>(__from_s, __from_s.offset(n), old_last);
    }

    #[inline]
    pub unsafe fn __insert_with_size_u8_span(
        this: *mut Self,
        __position: __wrap_iter<*const PairU8SpanU8>,
        __first: __wrap_iter<*const PairU8SpanU8>,
        __last: __wrap_iter<*const PairU8SpanU8>,
        __n: isize,
    ) -> __wrap_iter<*mut PairU8SpanU8> {
        let mut p =
            __vector_layout::<PairU8SpanU8, allocator<PairU8SpanU8>>::__begin_ptr_mut(&raw mut (*this).__layout)
                .offset(sub_wrap_iter_ptr_wrap_iter::<PairU8SpanU8>(__position, Self::begin_mut(this)));
        if __n > 0 {
            if __n
                <= __vector_layout::<PairU8SpanU8, allocator<PairU8SpanU8>>::__remaining_capacity(
                    &raw const (*this).__layout,
                ) as isize
            {
                let end =
                    __vector_layout::<PairU8SpanU8, allocator<PairU8SpanU8>>::__end_ptr_mut(&raw mut (*this).__layout);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next::<__wrap_iter<*const PairU8SpanU8>>(__first, dx);
                    Self::__construct_at_end_first_4::<__wrap_iter<*const PairU8SpanU8>>(
                        this,
                        m,
                        __last,
                        __n.wrapping_sub(dx) as usize,
                    );
                    if dx > 0 {
                        Self::__move_range_u8(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_ptr___wrap_iter(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range_u8(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_ptr___wrap_iter(this, __first, __n, p);
                }
            } else {
                rt::scoped!(
                    __split_buffer<PairU8SpanU8>,
                    v = __split_buffer::<PairU8SpanU8>::new(
                        Self::__recommend(this, Self::size(this).wrapping_add(__n as usize)),
                        rt::ptr_diff(
                            p,
                            __vector_layout::<PairU8SpanU8, allocator<PairU8SpanU8>>::__begin_ptr_mut(
                                &raw mut (*this).__layout
                            )
                        ) as usize,
                        *__vector_layout::<PairU8SpanU8, allocator<PairU8SpanU8>>::__alloc_mut(
                            &raw mut (*this).__layout
                        )
                    )
                );
                __split_buffer::<PairU8SpanU8>::__construct_at_end_with_size_wrap_iter_2(
                    &raw mut v,
                    __first,
                    __n as usize,
                );
                p = __vector_layout::<PairU8SpanU8, allocator<PairU8SpanU8>>::__relocate_with_pivot::<
                    __split_buffer<PairU8SpanU8>,
                >(&raw mut (*this).__layout, &raw mut v, p);
            }
        }
        Self::__make_iter(this, p)
    }
}

impl VectorTask {
    #[inline]
    pub unsafe fn insert_copy_with_last_task(
        this: *mut Self,
        __position: __wrap_iter<*const unique_ptr<Task, default_delete<Task>>>,
        __first: MoveIteratorTask,
        __last: MoveIteratorTask,
    ) -> __wrap_iter<*mut unique_ptr<Task, default_delete<Task>>> {
        Self::__insert_with_size_task(this, __position, __first, __last, distance::<MoveIteratorTask>(__first, __last))
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn __insert_with_size_task(
        this: *mut Self,
        __position: __wrap_iter<*const unique_ptr<Task, default_delete<Task>>>,
        __first: MoveIteratorTask,
        __last: MoveIteratorTask,
        __n: isize,
    ) -> __wrap_iter<*mut unique_ptr<Task, default_delete<Task>>> {
        let mut p = VectorLayoutTask::__begin_ptr_mut(&raw mut (*this).__layout).offset(sub_wrap_iter_ptr_wrap_iter::<
            unique_ptr<Task, default_delete<Task>>,
        >(
            __position,
            Self::begin_mut(this),
        ));
        if __n > 0 {
            if __n <= VectorLayoutTask::__remaining_capacity(&raw const (*this).__layout) as isize {
                let end = VectorLayoutTask::__end_ptr_mut(&raw mut (*this).__layout);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next::<MoveIteratorTask>(__first, dx);
                    Self::__construct_at_end_first::<MoveIteratorTask, MoveIteratorTask>(
                        this,
                        m,
                        __last,
                        __n.wrapping_sub(dx) as usize,
                    );
                    if dx > 0 {
                        Self::__move_range(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_2::<MoveIteratorTask, ()>(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_2::<MoveIteratorTask, ()>(this, __first, __n, p);
                }
            } else {
                rt::scoped!(
                    __split_buffer<unique_ptr<Task, default_delete<Task>>>,
                    v = __split_buffer::<unique_ptr<Task, default_delete<Task>>>::new(
                        Self::__recommend(this, Self::size(this).wrapping_add(__n as usize)),
                        rt::ptr_diff(p, VectorLayoutTask::__begin_ptr_mut(&raw mut (*this).__layout)) as usize,
                        *VectorLayoutTask::__alloc_mut(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<unique_ptr<Task, default_delete<Task>>>::__construct_at_end_with_size_move_iterator::<
                    __wrap_iter<*mut unique_ptr<Task, default_delete<Task>>>,
                >(&raw mut v, __first, __n as usize);
                p = VectorLayoutTask::__relocate_with_pivot::<__split_buffer<unique_ptr<Task, default_delete<Task>>>>(
                    &raw mut (*this).__layout,
                    &raw mut v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }
}

impl vector<VariantStatsCounterUpdate, allocator<VariantStatsCounterUpdate>> {
    #[inline]
    pub unsafe fn insert_copy_with_last_histogram_update(
        this: *mut Self,
        __position: __wrap_iter<*const VariantStatsCounterUpdate>,
        __first: __wrap_iter<*mut VariantStatsCounterUpdate>,
        __last: __wrap_iter<*mut VariantStatsCounterUpdate>,
    ) -> __wrap_iter<*mut VariantStatsCounterUpdate> {
        Self::__insert_with_size_histogram_update(
            this,
            __position,
            __first,
            __last,
            distance_2::<__wrap_iter<*mut VariantStatsCounterUpdate>, *mut VariantStatsCounterUpdate>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn __insert_with_size_histogram_update(
        this: *mut Self,
        __position: __wrap_iter<*const VariantStatsCounterUpdate>,
        __first: __wrap_iter<*mut VariantStatsCounterUpdate>,
        __last: __wrap_iter<*mut VariantStatsCounterUpdate>,
        __n: isize,
    ) -> __wrap_iter<*mut VariantStatsCounterUpdate> {
        let mut p =
            __vector_layout::<VariantStatsCounterUpdate, allocator<VariantStatsCounterUpdate>>::__begin_ptr_mut(
                &raw mut (*this).__layout,
            )
            .offset(sub_wrap_iter_ptr_wrap_iter::<VariantStatsCounterUpdate>(__position, Self::begin_mut(this)));
        if __n > 0 {
            if __n <= __vector_layout::<VariantStatsCounterUpdate, allocator<VariantStatsCounterUpdate>>::__remaining_capacity(&raw const (*this).__layout) as isize {
                let end = __vector_layout::<VariantStatsCounterUpdate, allocator<VariantStatsCounterUpdate>>::__end_ptr_mut(&raw mut (*this).__layout);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next::<__wrap_iter<*mut VariantStatsCounterUpdate>>(__first, dx);
                    Self::__construct_at_end_first_2::<__wrap_iter<*mut VariantStatsCounterUpdate>, *mut VariantStatsCounterUpdate>(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__move_range_6(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_2::<__wrap_iter<*mut VariantStatsCounterUpdate>, *mut VariantStatsCounterUpdate>(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range_6(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_2::<__wrap_iter<*mut VariantStatsCounterUpdate>, *mut VariantStatsCounterUpdate>(this, __first, __n, p);
                }
            } else {
                rt::scoped!(__split_buffer<VariantStatsCounterUpdate>, v = __split_buffer::<VariantStatsCounterUpdate>::new(Self::__recommend(this, Self::size(this).wrapping_add(__n as usize)), rt::ptr_diff(p, __vector_layout::<VariantStatsCounterUpdate, allocator<VariantStatsCounterUpdate>>::__begin_ptr_mut(&raw mut (*this).__layout)) as usize, *__vector_layout::<VariantStatsCounterUpdate, allocator<VariantStatsCounterUpdate>>::__alloc_mut(&raw mut (*this).__layout)));
                __split_buffer::<VariantStatsCounterUpdate>::__construct_at_end_with_size_histogram_update(&raw mut v, __first, __n as usize);
                p = __vector_layout::<VariantStatsCounterUpdate, allocator<VariantStatsCounterUpdate>>::__relocate_with_pivot::<__split_buffer<VariantStatsCounterUpdate>>(&raw mut (*this).__layout, &raw mut v, p);
            }
        }
        Self::__make_iter(this, p)
    }
}

impl vector<u8, allocator<u8>> {
    #[inline]
    pub unsafe fn insert_copy_with_last_str_u8(
        this: *mut Self,
        __position: __wrap_iter<*const u8>,
        __first: *const i8,
        __last: *const i8,
    ) -> __wrap_iter<*mut u8> {
        Self::__insert_with_size_str(this, __position, __first, __last, distance::<*const i8>(__first, __last))
    }

    #[inline]
    pub unsafe fn insert_copy_with_last_str_u8_2(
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
    pub unsafe fn insert_copy_with_last_i8_wrap_iter(
        this: *mut Self,
        __position: __wrap_iter<*const u8>,
        __first: __wrap_iter<*mut i8>,
        __last: __wrap_iter<*mut i8>,
    ) -> __wrap_iter<*mut u8> {
        Self::__insert_with_size_i8_wrap_iter(
            this,
            __position,
            __first,
            __last,
            distance_2::<__wrap_iter<*mut i8>, *mut i8>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn insert_copy_with_last_str_wrap_iter(
        this: *mut Self,
        __position: __wrap_iter<*const u8>,
        __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*mut u8> {
        Self::__insert_with_size_str_wrap_iter(
            this,
            __position,
            __first,
            __last,
            distance_2::<__wrap_iter<*const i8>, *const i8>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn insert_copy_with_last_str_wrap_iter_2(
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
            distance_2::<__wrap_iter<*const u8>, *const u8>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn insert_copy_with_last_u16_wrap_iter(
        this: *mut Self,
        __position: __wrap_iter<*const u8>,
        __first: __wrap_iter<*const u16>,
        __last: __wrap_iter<*const u16>,
    ) -> __wrap_iter<*mut u8> {
        Self::__insert_with_size_u16_wrap_iter(
            this,
            __position,
            __first,
            __last,
            distance_2::<__wrap_iter<*const u16>, *const u16>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn insert_copy_with_last_u8_ptr(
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
        Self::insert_copy_with_last_str_u8_2(this, __position, __il.begin(), __il.end())
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked_i8_wrap_iter(
        this: *mut Self,
        mut __first: __wrap_iter<*mut i8>,
        __n: isize,
        mut __position: *mut u8,
    ) {
        let end_position = __position.offset(__n);
        while __position != end_position {
            {
                rt::local!(
                    tmp = __temp_value::<u8>::construct_u8_allocator(
                        __vector_layout::<u8, allocator<u8>>::__alloc_mut(&raw mut (*this).__layout),
                        *__first.deref()
                    )
                );
                *__position = *__temp_value::<u8>::get(tmp);
            }
            __position = __position.add(1);
            __wrap_iter::<*mut i8>::inc(&raw mut __first);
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
    pub unsafe fn __insert_assign_n_unchecked_str_wrap_iter(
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
        tx.__pos = __uninitialized_allocator_copy_u8_allocator(
            __vector_layout::<u8, allocator<u8>>::__alloc_mut(&raw mut (*this).__layout),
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
        let mut p = __vector_layout::<u8, allocator<u8>>::__begin_ptr_mut(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter::<u8>(__position, Self::begin_mut(this)));
        if __n > 0 {
            if __n <= __vector_layout::<u8, allocator<u8>>::__remaining_capacity(&raw const (*this).__layout) {
                let old_n = __n;
                let end = __vector_layout::<u8, allocator<u8>>::__end_ptr_mut(&raw mut (*this).__layout);
                let old_last = end;
                if __n > rt::ptr_diff(end, p) as usize {
                    let cx = __n.wrapping_sub(rt::ptr_diff(end, p) as usize);
                    Self::__construct_at_end_with_x(this, cx, __x);
                    __n = __n.wrapping_sub(cx);
                }
                if __n > 0 {
                    Self::__move_range_2(this, p, old_last, p.add(old_n));
                    let mut xr = pointer_traits::<*const u8>::pointer_to(__x);
                    if __is_pointer_in_range::<u8>(p, end, __x) {
                        xr = xr.add(old_n);
                    }
                    fill_n::<*mut u8, usize, u8>(p, __n, xr);
                }
            } else {
                rt::scoped!(
                    __split_buffer<u8>,
                    v = __split_buffer::<u8>::new_usize_2(
                        Self::__recommend(this, Self::size(this).wrapping_add(__n)),
                        rt::ptr_diff(
                            p,
                            __vector_layout::<u8, allocator<u8>>::__begin_ptr_mut(&raw mut (*this).__layout)
                        ) as usize,
                        *__vector_layout::<u8, allocator<u8>>::__alloc_mut(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<u8>::__construct_at_end_with_x(&raw mut v, __n, __x);
                p = __vector_layout::<u8, allocator<u8>>::__relocate_with_pivot_split_buffer_ref(
                    &raw mut (*this).__layout,
                    &raw mut v,
                    p,
                );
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
        let mut p = __vector_layout::<u8, allocator<u8>>::__begin_ptr_mut(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter::<u8>(__position, Self::begin_mut(this)));
        if __n > 0 {
            if __n <= __vector_layout::<u8, allocator<u8>>::__remaining_capacity(&raw const (*this).__layout) as isize {
                let end = __vector_layout::<u8, allocator<u8>>::__end_ptr_mut(&raw mut (*this).__layout);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next::<*const i8>(__first, dx);
                    Self::__construct_at_end_first_8::<*const i8>(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__move_range_2(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked::<i8>(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range_2(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked::<i8>(this, __first, __n, p);
                }
            } else {
                rt::scoped!(
                    __split_buffer<u8>,
                    v = __split_buffer::<u8>::new_usize_2(
                        Self::__recommend(this, Self::size(this).wrapping_add(__n as usize)),
                        rt::ptr_diff(
                            p,
                            __vector_layout::<u8, allocator<u8>>::__begin_ptr_mut(&raw mut (*this).__layout)
                        ) as usize,
                        *__vector_layout::<u8, allocator<u8>>::__alloc_mut(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<u8>::__construct_at_end_with_size_str(&raw mut v, __first, __n as usize);
                p = __vector_layout::<u8, allocator<u8>>::__relocate_with_pivot_split_buffer_ref(
                    &raw mut (*this).__layout,
                    &raw mut v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn __insert_with_size_i8_wrap_iter(
        this: *mut Self,
        __position: __wrap_iter<*const u8>,
        __first: __wrap_iter<*mut i8>,
        __last: __wrap_iter<*mut i8>,
        __n: isize,
    ) -> __wrap_iter<*mut u8> {
        let mut p = __vector_layout::<u8, allocator<u8>>::__begin_ptr_mut(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter::<u8>(__position, Self::begin_mut(this)));
        if __n > 0 {
            if __n <= __vector_layout::<u8, allocator<u8>>::__remaining_capacity(&raw const (*this).__layout) as isize {
                let end = __vector_layout::<u8, allocator<u8>>::__end_ptr_mut(&raw mut (*this).__layout);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next::<__wrap_iter<*mut i8>>(__first, dx);
                    Self::__construct_at_end_first::<__wrap_iter<*mut i8>, *mut i8>(
                        this,
                        m,
                        __last,
                        __n.wrapping_sub(dx) as usize,
                    );
                    if dx > 0 {
                        Self::__move_range_2(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_i8_wrap_iter(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range_2(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_i8_wrap_iter(this, __first, __n, p);
                }
            } else {
                rt::scoped!(
                    __split_buffer<u8>,
                    v = __split_buffer::<u8>::new_usize_2(
                        Self::__recommend(this, Self::size(this).wrapping_add(__n as usize)),
                        rt::ptr_diff(
                            p,
                            __vector_layout::<u8, allocator<u8>>::__begin_ptr_mut(&raw mut (*this).__layout)
                        ) as usize,
                        *__vector_layout::<u8, allocator<u8>>::__alloc_mut(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<u8>::__construct_at_end_with_size_i8_wrap_iter(&raw mut v, __first, __n as usize);
                p = __vector_layout::<u8, allocator<u8>>::__relocate_with_pivot_split_buffer_ref(
                    &raw mut (*this).__layout,
                    &raw mut v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn __insert_with_size_str_wrap_iter(
        this: *mut Self,
        __position: __wrap_iter<*const u8>,
        __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
        __n: isize,
    ) -> __wrap_iter<*mut u8> {
        let mut p = __vector_layout::<u8, allocator<u8>>::__begin_ptr_mut(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter::<u8>(__position, Self::begin_mut(this)));
        if __n > 0 {
            if __n <= __vector_layout::<u8, allocator<u8>>::__remaining_capacity(&raw const (*this).__layout) as isize {
                let end = __vector_layout::<u8, allocator<u8>>::__end_ptr_mut(&raw mut (*this).__layout);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next::<__wrap_iter<*const i8>>(__first, dx);
                    Self::__construct_at_end_first_8::<__wrap_iter<*const i8>>(
                        this,
                        m,
                        __last,
                        __n.wrapping_sub(dx) as usize,
                    );
                    if dx > 0 {
                        Self::__move_range_2(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_wrap_iter::<i8>(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range_2(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_wrap_iter::<i8>(this, __first, __n, p);
                }
            } else {
                rt::scoped!(
                    __split_buffer<u8>,
                    v = __split_buffer::<u8>::new_usize_2(
                        Self::__recommend(this, Self::size(this).wrapping_add(__n as usize)),
                        rt::ptr_diff(
                            p,
                            __vector_layout::<u8, allocator<u8>>::__begin_ptr_mut(&raw mut (*this).__layout)
                        ) as usize,
                        *__vector_layout::<u8, allocator<u8>>::__alloc_mut(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<u8>::__construct_at_end_with_size_str_wrap_iter(&raw mut v, __first, __n as usize);
                p = __vector_layout::<u8, allocator<u8>>::__relocate_with_pivot_split_buffer_ref(
                    &raw mut (*this).__layout,
                    &raw mut v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn __insert_with_size_u16_wrap_iter(
        this: *mut Self,
        __position: __wrap_iter<*const u8>,
        __first: __wrap_iter<*const u16>,
        __last: __wrap_iter<*const u16>,
        __n: isize,
    ) -> __wrap_iter<*mut u8> {
        let mut p = __vector_layout::<u8, allocator<u8>>::__begin_ptr_mut(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter::<u8>(__position, Self::begin_mut(this)));
        if __n > 0 {
            if __n <= __vector_layout::<u8, allocator<u8>>::__remaining_capacity(&raw const (*this).__layout) as isize {
                let end = __vector_layout::<u8, allocator<u8>>::__end_ptr_mut(&raw mut (*this).__layout);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next::<__wrap_iter<*const u16>>(__first, dx);
                    Self::__construct_at_end_first_u8(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__move_range_2(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_wrap_iter::<u16>(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range_2(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_wrap_iter::<u16>(this, __first, __n, p);
                }
            } else {
                rt::scoped!(
                    __split_buffer<u8>,
                    v = __split_buffer::<u8>::new_usize_2(
                        Self::__recommend(this, Self::size(this).wrapping_add(__n as usize)),
                        rt::ptr_diff(
                            p,
                            __vector_layout::<u8, allocator<u8>>::__begin_ptr_mut(&raw mut (*this).__layout)
                        ) as usize,
                        *__vector_layout::<u8, allocator<u8>>::__alloc_mut(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<u8>::__construct_at_end_with_size_u16(&raw mut v, __first, __n as usize);
                p = __vector_layout::<u8, allocator<u8>>::__relocate_with_pivot_split_buffer_ref(
                    &raw mut (*this).__layout,
                    &raw mut v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }
}

impl vector<*mut WasmCode, allocator<*mut WasmCode>> {
    #[inline]
    pub unsafe fn insert_copy_with_last_wasm_code(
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

impl vector<UniquePtrPersistentNode, allocator<UniquePtrPersistentNode>> {
    #[inline]
    pub unsafe fn __destruct_at_end_persistent_node(this: *mut Self, __new_last: *mut UniquePtrPersistentNode) {
        Self::__base_destruct_at_end_unique_ptr_2(this, __new_last);
    }

    #[inline]
    pub unsafe fn erase_wrap_iter_persistent_node(
        this: *mut Self,
        __first: __wrap_iter<*const UniquePtrPersistentNode>,
        __last: __wrap_iter<*const UniquePtrPersistentNode>,
    ) -> __wrap_iter<*mut UniquePtrPersistentNode> {
        rt::check!(le_2(cmp::<UniquePtrPersistentNode>(__first, __last), CmpUnspecifiedParam { _empty: 0 }), __libcpp_verbose_abort(c"%s".as_ptr(), c"vector.h:1114: libc++ Hardening assertion __first <= __last failed: vector::erase(first, last) called with invalid range\n".as_ptr()));
        let p = __vector_layout::<UniquePtrPersistentNode, allocator<UniquePtrPersistentNode>>::__begin_ptr_mut(
            &raw mut (*this).__layout,
        )
        .offset(sub_wrap_iter_ptr_wrap_iter::<UniquePtrPersistentNode>(__first, Self::begin_mut(this)));
        if !eq_wrap_iter_wrap_iter::<UniquePtrPersistentNode>(__first, __last) {
            Self::__destruct_at_end_persistent_node(
                this,
                move_persistent_node(
                    p.offset(sub_wrap_iter::<UniquePtrPersistentNode>(__last, __first)),
                    __vector_layout::<UniquePtrPersistentNode, allocator<UniquePtrPersistentNode>>::__end_ptr_mut(
                        &raw mut (*this).__layout,
                    ),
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

impl rt::Destroy for vector<FastIterateArrayEntry, allocator<FastIterateArrayEntry>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<FastIterateArrayEntry, allocator<FastIterateArrayEntry>>) {
        vector::<FastIterateArrayEntry, allocator<FastIterateArrayEntry>>::destroy(this)
    }
}

impl rt::Destroy for VectorRehashEntry_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorRehashEntry_2) { VectorRehashEntry_2::destroy(this) }
}

impl rt::Destroy for vector<MakeReschedulableLoopHeader, allocator<MakeReschedulableLoopHeader>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<MakeReschedulableLoopHeader, allocator<MakeReschedulableLoopHeader>>) {
        vector::<MakeReschedulableLoopHeader, allocator<MakeReschedulableLoopHeader>>::destroy(this)
    }
}

impl rt::Destroy for vector<StackTraceDebugDetails, allocator<StackTraceDebugDetails>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<StackTraceDebugDetails, allocator<StackTraceDebugDetails>>) {
        vector::<StackTraceDebugDetails, allocator<StackTraceDebugDetails>>::destroy_2(this)
    }
}

impl rt::Destroy for vector<*mut i8, allocator<*mut i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut i8, allocator<*mut i8>>) {
        vector::<*mut i8, allocator<*mut i8>>::destroy(this)
    }
}

impl rt::Destroy for vector<i8, allocator<i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<i8, allocator<i8>>) { vector::<i8, allocator<i8>>::destroy(this) }
}

impl rt::Destroy for vector<u16, allocator<u16>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<u16, allocator<u16>>) { vector::<u16, allocator<u16>>::destroy(this) }
}

impl rt::Destroy for vector<*const i8, allocator<*const i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*const i8, allocator<*const i8>>) {
        vector::<*const i8, allocator<*const i8>>::destroy(this)
    }
}

impl rt::Destroy for vector<*const CpuProfileNode, allocator<*const CpuProfileNode>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*const CpuProfileNode, allocator<*const CpuProfileNode>>) {
        vector::<*const CpuProfileNode, allocator<*const CpuProfileNode>>::destroy(this)
    }
}

impl rt::Destroy for vector<*const TemplateHashMapEntryMap, allocator<*const TemplateHashMapEntryMap>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*const TemplateHashMapEntryMap, allocator<*const TemplateHashMapEntryMap>>) {
        vector::<*const TemplateHashMapEntryMap, allocator<*const TemplateHashMapEntryMap>>::destroy(this)
    }
}

impl rt::Destroy for vector<*const ProfileNode, allocator<*const ProfileNode>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*const ProfileNode, allocator<*const ProfileNode>>) {
        vector::<*const ProfileNode, allocator<*const ProfileNode>>::destroy(this)
    }
}

impl rt::Destroy for vector<*const CompilationDependency, allocator<*const CompilationDependency>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*const CompilationDependency, allocator<*const CompilationDependency>>) {
        vector::<*const CompilationDependency, allocator<*const CompilationDependency>>::destroy(this)
    }
}

impl rt::Destroy for vector<CustomSpaceIndex, allocator<CustomSpaceIndex>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<CustomSpaceIndex, allocator<CustomSpaceIndex>>) {
        vector::<CustomSpaceIndex, allocator<CustomSpaceIndex>>::destroy(this)
    }
}

impl rt::Destroy for SpaceStates {
    #[inline(always)]
    unsafe fn destroy(this: *mut SpaceStates) { SpaceStates::destroy_2(this) }
}

impl rt::Destroy for vector<*mut BasePage, allocator<*mut BasePage>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut BasePage, allocator<*mut BasePage>>) {
        vector::<*mut BasePage, allocator<*mut BasePage>>::destroy(this)
    }
}

impl rt::Destroy for vector<*mut PageMemoryRegion, allocator<*mut PageMemoryRegion>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut PageMemoryRegion, allocator<*mut PageMemoryRegion>>) {
        vector::<*mut PageMemoryRegion, allocator<*mut PageMemoryRegion>>::destroy(this)
    }
}

impl rt::Destroy for vector<PreFinalizer, allocator<PreFinalizer>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<PreFinalizer, allocator<PreFinalizer>>) {
        vector::<PreFinalizer, allocator<PreFinalizer>>::destroy(this)
    }
}

impl rt::Destroy for vector<f64, allocator<f64>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<f64, allocator<f64>>) { vector::<f64, allocator<f64>>::destroy(this) }
}

impl rt::Destroy for vector<f32, allocator<f32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<f32, allocator<f32>>) { vector::<f32, allocator<f32>>::destroy(this) }
}

impl rt::Destroy for vector<Locale, allocator<Locale>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Locale, allocator<Locale>>) {
        vector::<Locale, allocator<Locale>>::destroy_locale(this)
    }
}

impl rt::Destroy for vector<MeasureUnit, allocator<MeasureUnit>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<MeasureUnit, allocator<MeasureUnit>>) {
        vector::<MeasureUnit, allocator<MeasureUnit>>::destroy_measure_unit(this)
    }
}

impl rt::Destroy for vector<UnicodeString, allocator<UnicodeString>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<UnicodeString, allocator<UnicodeString>>) {
        vector::<UnicodeString, allocator<UnicodeString>>::destroy_unicode_string(this)
    }
}

impl rt::Destroy for vector<i32, allocator<i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<i32, allocator<i32>>) { vector::<i32, allocator<i32>>::destroy(this) }
}

impl rt::Destroy for vector<isize, allocator<isize>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<isize, allocator<isize>>) { vector::<isize, allocator<isize>>::destroy(this) }
}

impl rt::Destroy for vector<u8, allocator<u8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<u8, allocator<u8>>) { vector::<u8, allocator<u8>>::destroy(this) }
}

impl rt::Destroy for vector<i16, allocator<i16>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<i16, allocator<i16>>) { vector::<i16, allocator<i16>>::destroy(this) }
}

impl rt::Destroy for vector<MapConstIteratorOrderedStats, allocator<MapConstIteratorOrderedStats>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<MapConstIteratorOrderedStats, allocator<MapConstIteratorOrderedStats>>) {
        vector::<MapConstIteratorOrderedStats, allocator<MapConstIteratorOrderedStats>>::destroy(this)
    }
}

impl rt::Destroy for vector<MapConstIteratorPhaseStats, allocator<MapConstIteratorPhaseStats>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<MapConstIteratorPhaseStats, allocator<MapConstIteratorPhaseStats>>) {
        vector::<MapConstIteratorPhaseStats, allocator<MapConstIteratorPhaseStats>>::destroy(this)
    }
}

impl rt::Destroy for vector<__state, allocator<__state>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<__state, allocator<__state>>) {
        vector::<__state, allocator<__state>>::destroy_2(this)
    }
}

impl rt::Destroy for VectorVoid {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorVoid) { VectorVoid::destroy(this) }
}

impl rt::Destroy for VectorI32PairI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI32PairI32) { VectorI32PairI32::destroy(this) }
}

impl rt::Destroy for VectorI32PairLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI32PairLabel) { VectorI32PairLabel::destroy(this) }
}

impl rt::Destroy for VectorI32PairString16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI32PairString16) { VectorI32PairString16::destroy_2(this) }
}

impl rt::Destroy for vector<PairTaskRunner, allocator<PairTaskRunner>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<PairTaskRunner, allocator<PairTaskRunner>>) {
        vector::<PairTaskRunner, allocator<PairTaskRunner>>::destroy_6(this)
    }
}

impl rt::Destroy for VectorNativeModulePair {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorNativeModulePair) { VectorNativeModulePair::destroy_5(this) }
}

impl rt::Destroy for VectorStringPairF64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringPairF64) { VectorStringPairF64::destroy_5(this) }
}

impl rt::Destroy for VectorU32PairU32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorU32PairU32) { VectorU32PairU32::destroy(this) }
}

impl rt::Destroy for VectorUsizePairU32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorUsizePairU32) { VectorUsizePairU32::destroy(this) }
}

impl rt::Destroy for VectorUsizePairUsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorUsizePairUsize) { VectorUsizePairUsize::destroy(this) }
}

impl rt::Destroy for VectorUsizePairNormalPage {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorUsizePairNormalPage) { VectorUsizePairNormalPage::destroy(this) }
}

impl rt::Destroy for VectorContextPair {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorContextPair) { VectorContextPair::destroy_5(this) }
}

impl rt::Destroy for VectorGlobalHandlesNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorGlobalHandlesNode) { VectorGlobalHandlesNode::destroy(this) }
}

impl rt::Destroy for VectorAccessorPairHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorAccessorPairHandle) { VectorAccessorPairHandle::destroy(this) }
}

impl rt::Destroy for VectorSharedFunctionInfoPair {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSharedFunctionInfoPair) { VectorSharedFunctionInfoPair::destroy(this) }
}

impl rt::Destroy for VectorParallelWorkItem {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorParallelWorkItem) { VectorParallelWorkItem::destroy(this) }
}

impl rt::Destroy for VectorVariable {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorVariable) { VectorVariable::destroy(this) }
}

impl rt::Destroy for vector<PairString16, allocator<PairString16>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<PairString16, allocator<PairString16>>) {
        vector::<PairString16, allocator<PairString16>>::destroy_6(this)
    }
}

impl rt::Destroy for VectorBackingStore {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorBackingStore) { VectorBackingStore::destroy_2(this) }
}

impl rt::Destroy for VectorBackingStore_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorBackingStore_2) { VectorBackingStore_2::destroy_2(this) }
}

impl rt::Destroy for VectorNativeModuleSharedPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorNativeModuleSharedPtr) { VectorNativeModuleSharedPtr::destroy_2(this) }
}

impl rt::Destroy for VectorStackFrame {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStackFrame) { VectorStackFrame::destroy_2(this) }
}

impl rt::Destroy for VectorV8DebuggerScriptSharedPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorV8DebuggerScriptSharedPtr) { VectorV8DebuggerScriptSharedPtr::destroy_2(this) }
}

impl rt::Destroy for vector<string_view, allocator<string_view>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<string_view, allocator<string_view>>) {
        vector::<string_view, allocator<string_view>>::destroy(this)
    }
}

impl rt::Destroy for VectorStrTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStrTuple) { VectorStrTuple::destroy(this) }
}

impl rt::Destroy for VectorU32Tuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorU32Tuple) { VectorU32Tuple::destroy(this) }
}

impl rt::Destroy for VectorFlagPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorFlagPtr) { VectorFlagPtr::destroy(this) }
}

impl rt::Destroy for VectorHeapObjectTagged {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorHeapObjectTagged) { VectorHeapObjectTagged::destroy(this) }
}

impl rt::Destroy for VectorI8UniquePtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI8UniquePtr) { VectorI8UniquePtr::destroy_2(this) }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for VectorCustomSpaceBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorCustomSpaceBase) { VectorCustomSpaceBase::destroy_2(this) }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for VectorTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorTask) { VectorTask::destroy_2(this) }
}

impl rt::Destroy for VectorEvacuator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorEvacuator) { VectorEvacuator::destroy_7(this) }
}

impl rt::Destroy for VectorScavenger {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorScavenger) { VectorScavenger::destroy_5(this) }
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
    unsafe fn destroy(this: *mut VectorAsyncCompileJob) { VectorAsyncCompileJob::destroy_5(this) }
}

impl rt::Destroy for VectorV8DebuggerScriptUniquePtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorV8DebuggerScriptUniquePtr) { VectorV8DebuggerScriptUniquePtr::destroy_5(this) }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for VectorSearchMatch {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSearchMatch) { VectorSearchMatch::destroy_2(this) }
}

impl rt::Destroy for VectorSearchMatch_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSearchMatch_2) { VectorSearchMatch_2::destroy_2(this) }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for VectorDomain {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorDomain) { VectorDomain::destroy_2(this) }
}

impl rt::Destroy for VectorDomain_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorDomain_2) { VectorDomain_2::destroy_2(this) }
}

impl rt::Destroy for vector<UnorderedMapMap, allocator<UnorderedMapMap>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<UnorderedMapMap, allocator<UnorderedMapMap>>) {
        vector::<UnorderedMapMap, allocator<UnorderedMapMap>>::destroy_heap_object(this)
    }
}

impl rt::Destroy for vector<VariantStatsCounterUpdate, allocator<VariantStatsCounterUpdate>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<VariantStatsCounterUpdate, allocator<VariantStatsCounterUpdate>>) {
        vector::<VariantStatsCounterUpdate, allocator<VariantStatsCounterUpdate>>::destroy(this)
    }
}

impl rt::Destroy for VectorU16Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorU16Vector) { VectorU16Vector::destroy_2(this) }
}

impl rt::Destroy for VectorPart {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorPart) { VectorPart::destroy_5(this) }
}

impl rt::Destroy for VectorNativeModuleWeakPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorNativeModuleWeakPtr) { VectorNativeModuleWeakPtr::destroy_2(this) }
}

impl rt::Destroy for vector<u32, allocator<u32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<u32, allocator<u32>>) { vector::<u32, allocator<u32>>::destroy(this) }
}

impl rt::Destroy for vector<AllocationProfileAllocation, allocator<AllocationProfileAllocation>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<AllocationProfileAllocation, allocator<AllocationProfileAllocation>>) {
        vector::<AllocationProfileAllocation, allocator<AllocationProfileAllocation>>::destroy(this)
    }
}

impl rt::Destroy for vector<AllocationProfileSample, allocator<AllocationProfileSample>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<AllocationProfileSample, allocator<AllocationProfileSample>>) {
        vector::<AllocationProfileSample, allocator<AllocationProfileSample>>::destroy(this)
    }
}

impl rt::Destroy for vector<CpuProfileDeoptFrame, allocator<CpuProfileDeoptFrame>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<CpuProfileDeoptFrame, allocator<CpuProfileDeoptFrame>>) {
        vector::<CpuProfileDeoptFrame, allocator<CpuProfileDeoptFrame>>::destroy(this)
    }
}

impl rt::Destroy for vector<LineTick, allocator<LineTick>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<LineTick, allocator<LineTick>>) {
        vector::<LineTick, allocator<LineTick>>::destroy(this)
    }
}

impl rt::Destroy for VectorObjectGlobal {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorObjectGlobal) { VectorObjectGlobal::destroy_2(this) }
}

impl rt::Destroy for VectorStringGlobal {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringGlobal) { VectorStringGlobal::destroy_2(this) }
}

impl rt::Destroy for VectorScriptGlobal {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorScriptGlobal) { VectorScriptGlobal::destroy_2(this) }
}

impl rt::Destroy for vector<HeapStatsUpdate, allocator<HeapStatsUpdate>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<HeapStatsUpdate, allocator<HeapStatsUpdate>>) {
        vector::<HeapStatsUpdate, allocator<HeapStatsUpdate>>::destroy(this)
    }
}

impl rt::Destroy for vector<line_info_t, allocator<line_info_t>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<line_info_t, allocator<line_info_t>>) {
        vector::<line_info_t, allocator<line_info_t>>::destroy(this)
    }
}

impl rt::Destroy for VectorValueLocal {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorValueLocal) { VectorValueLocal::destroy(this) }
}

impl rt::Destroy for vector<StartupData, allocator<StartupData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<StartupData, allocator<StartupData>>) {
        vector::<StartupData, allocator<StartupData>>::destroy(this)
    }
}

impl rt::Destroy for vector<AddressRegion, allocator<AddressRegion>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<AddressRegion, allocator<AddressRegion>>) {
        vector::<AddressRegion, allocator<AddressRegion>>::destroy(this)
    }
}

impl rt::Destroy for VectorOpIndex {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorOpIndex) { VectorOpIndex::destroy_2(this) }
}

impl rt::Destroy for VectorI8Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI8Vector) { VectorI8Vector::destroy(this) }
}

impl rt::Destroy for vector<BreakLocation, allocator<BreakLocation>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<BreakLocation, allocator<BreakLocation>>) {
        vector::<BreakLocation, allocator<BreakLocation>>::destroy(this)
    }
}

impl rt::Destroy for vector<WasmScriptDebugSymbols, allocator<WasmScriptDebugSymbols>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<WasmScriptDebugSymbols, allocator<WasmScriptDebugSymbols>>) {
        vector::<WasmScriptDebugSymbols, allocator<WasmScriptDebugSymbols>>::destroy(this)
    }
}

impl rt::Destroy for vector<Part, allocator<Part>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Part, allocator<Part>>) { vector::<Part, allocator<Part>>::destroy_2(this) }
}

impl rt::Destroy for vector<PatternData, allocator<PatternData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<PatternData, allocator<PatternData>>) {
        vector::<PatternData, allocator<PatternData>>::destroy_2(this)
    }
}

impl rt::Destroy for vector<PatternItem, allocator<PatternItem>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<PatternItem, allocator<PatternItem>>) {
        vector::<PatternItem, allocator<PatternItem>>::destroy_2(this)
    }
}

impl rt::Destroy for vector<PatternMap, allocator<PatternMap>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<PatternMap, allocator<PatternMap>>) {
        vector::<PatternMap, allocator<PatternMap>>::destroy_2(this)
    }
}

impl rt::Destroy for vector<SharedFunctionInfoAndCount, allocator<SharedFunctionInfoAndCount>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<SharedFunctionInfoAndCount, allocator<SharedFunctionInfoAndCount>>) {
        vector::<SharedFunctionInfoAndCount, allocator<SharedFunctionInfoAndCount>>::destroy(this)
    }
}

impl rt::Destroy for vector<debug::BreakLocation, allocator<debug::BreakLocation>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<debug::BreakLocation, allocator<debug::BreakLocation>>) {
        vector::<debug::BreakLocation, allocator<debug::BreakLocation>>::destroy(this)
    }
}

impl rt::Destroy for vector<*mut CodeEntry, allocator<*mut CodeEntry>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut CodeEntry, allocator<*mut CodeEntry>>) {
        vector::<*mut CodeEntry, allocator<*mut CodeEntry>>::destroy(this)
    }
}

impl rt::Destroy for ProfileStackTrace {
    #[inline(always)]
    unsafe fn destroy(this: *mut ProfileStackTrace) { ProfileStackTrace::destroy(this) }
}

impl rt::Destroy for vector<CoverageBlock, allocator<CoverageBlock>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<CoverageBlock, allocator<CoverageBlock>>) {
        vector::<CoverageBlock, allocator<CoverageBlock>>::destroy(this)
    }
}

impl rt::Destroy for vector<DeoptimizationLiteral, allocator<DeoptimizationLiteral>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<DeoptimizationLiteral, allocator<DeoptimizationLiteral>>) {
        vector::<DeoptimizationLiteral, allocator<DeoptimizationLiteral>>::destroy(this)
    }
}

impl rt::Destroy for vector<ElementsKind, allocator<ElementsKind>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ElementsKind, allocator<ElementsKind>>) {
        vector::<ElementsKind, allocator<ElementsKind>>::destroy(this)
    }
}

impl rt::Destroy for vector<BuiltinLookupEntry, allocator<BuiltinLookupEntry>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<BuiltinLookupEntry, allocator<BuiltinLookupEntry>>) {
        vector::<BuiltinLookupEntry, allocator<BuiltinLookupEntry>>::destroy(this)
    }
}

impl rt::Destroy for vector<LayoutDescription, allocator<LayoutDescription>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<LayoutDescription, allocator<LayoutDescription>>) {
        vector::<LayoutDescription, allocator<LayoutDescription>>::destroy(this)
    }
}

impl rt::Destroy for FinalizeUnoptimizedCompilationDataList {
    #[inline(always)]
    unsafe fn destroy(this: *mut FinalizeUnoptimizedCompilationDataList) {
        FinalizeUnoptimizedCompilationDataList::destroy(this)
    }
}

impl rt::Destroy for vector<*mut FunctionLiteral, allocator<*mut FunctionLiteral>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut FunctionLiteral, allocator<*mut FunctionLiteral>>) {
        vector::<*mut FunctionLiteral, allocator<*mut FunctionLiteral>>::destroy(this)
    }
}

impl rt::Destroy for VectorHeapObjectHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorHeapObjectHandle) { VectorHeapObjectHandle::destroy(this) }
}

impl rt::Destroy for VectorJSFunctionHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorJSFunctionHandle) { VectorJSFunctionHandle::destroy(this) }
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

impl rt::Destroy for VectorScriptHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorScriptHandle) { VectorScriptHandle::destroy(this) }
}

impl rt::Destroy for VectorSharedFunctionInfoHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSharedFunctionInfoHandle) { VectorSharedFunctionInfoHandle::destroy(this) }
}

impl rt::Destroy for vector<IsCompiledScope, allocator<IsCompiledScope>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<IsCompiledScope, allocator<IsCompiledScope>>) {
        vector::<IsCompiledScope, allocator<IsCompiledScope>>::destroy(this)
    }
}

impl rt::Destroy for vector<*mut Isolate, allocator<*mut Isolate>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut Isolate, allocator<*mut Isolate>>) {
        vector::<*mut Isolate, allocator<*mut Isolate>>::destroy(this)
    }
}

impl rt::Destroy for vector<MachineRepresentation, allocator<MachineRepresentation>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<MachineRepresentation, allocator<MachineRepresentation>>) {
        vector::<MachineRepresentation, allocator<MachineRepresentation>>::destroy(this)
    }
}

impl rt::Destroy for vector<MachineType, allocator<MachineType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<MachineType, allocator<MachineType>>) {
        vector::<MachineType, allocator<MachineType>>::destroy(this)
    }
}

impl rt::Destroy for vector<PooledVirtualMemory, allocator<PooledVirtualMemory>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<PooledVirtualMemory, allocator<PooledVirtualMemory>>) {
        vector::<PooledVirtualMemory, allocator<PooledVirtualMemory>>::destroy_2(this)
    }
}

impl rt::Destroy for vector<*mut MutablePage, allocator<*mut MutablePage>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut MutablePage, allocator<*mut MutablePage>>) {
        vector::<*mut MutablePage, allocator<*mut MutablePage>>::destroy(this)
    }
}

impl rt::Destroy for vector<*mut NormalPage, allocator<*mut NormalPage>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut NormalPage, allocator<*mut NormalPage>>) {
        vector::<*mut NormalPage, allocator<*mut NormalPage>>::destroy(this)
    }
}

impl rt::Destroy for vector<NumberFormatSpan, allocator<NumberFormatSpan>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<NumberFormatSpan, allocator<NumberFormatSpan>>) {
        vector::<NumberFormatSpan, allocator<NumberFormatSpan>>::destroy(this)
    }
}

impl rt::Destroy for vector<PerClientSafepointData, allocator<PerClientSafepointData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<PerClientSafepointData, allocator<PerClientSafepointData>>) {
        vector::<PerClientSafepointData, allocator<PerClientSafepointData>>::destroy_2(this)
    }
}

impl rt::Destroy for PinnedObjects {
    #[inline(always)]
    unsafe fn destroy(this: *mut PinnedObjects) { PinnedObjects::destroy(this) }
}

impl rt::Destroy for vector<PooledPage, allocator<PooledPage>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<PooledPage, allocator<PooledPage>>) {
        vector::<PooledPage, allocator<PooledPage>>::destroy_2(this)
    }
}

impl rt::Destroy for vector<Position, allocator<Position>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Position, allocator<Position>>) {
        vector::<Position, allocator<Position>>::destroy(this)
    }
}

impl rt::Destroy for vector<PrivateMember, allocator<PrivateMember>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<PrivateMember, allocator<PrivateMember>>) {
        vector::<PrivateMember, allocator<PrivateMember>>::destroy(this)
    }
}

impl rt::Destroy for vector<PropertyDescriptor, allocator<PropertyDescriptor>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<PropertyDescriptor, allocator<PropertyDescriptor>>) {
        vector::<PropertyDescriptor, allocator<PropertyDescriptor>>::destroy(this)
    }
}

impl rt::Destroy for vector<ExternalPointerRegistryEntry, allocator<ExternalPointerRegistryEntry>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ExternalPointerRegistryEntry, allocator<ExternalPointerRegistryEntry>>) {
        vector::<ExternalPointerRegistryEntry, allocator<ExternalPointerRegistryEntry>>::destroy(this)
    }
}

impl rt::Destroy for vector<TrustedPointerRegistryEntry, allocator<TrustedPointerRegistryEntry>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<TrustedPointerRegistryEntry, allocator<TrustedPointerRegistryEntry>>) {
        vector::<TrustedPointerRegistryEntry, allocator<TrustedPointerRegistryEntry>>::destroy(this)
    }
}

impl rt::Destroy for vector<*mut Scope, allocator<*mut Scope>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut Scope, allocator<*mut Scope>>) {
        vector::<*mut Scope, allocator<*mut Scope>>::destroy(this)
    }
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

impl rt::Destroy for vector<SerializeEmbedderFieldsCallback, allocator<SerializeEmbedderFieldsCallback>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<SerializeEmbedderFieldsCallback, allocator<SerializeEmbedderFieldsCallback>>) {
        vector::<SerializeEmbedderFieldsCallback, allocator<SerializeEmbedderFieldsCallback>>::destroy(this)
    }
}

impl rt::Destroy for vector<*mut SnapshotData, allocator<*mut SnapshotData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut SnapshotData, allocator<*mut SnapshotData>>) {
        vector::<*mut SnapshotData, allocator<*mut SnapshotData>>::destroy(this)
    }
}

impl rt::Destroy for vector<SourcePositionInfo, allocator<SourcePositionInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<SourcePositionInfo, allocator<SourcePositionInfo>>) {
        vector::<SourcePositionInfo, allocator<SourcePositionInfo>>::destroy(this)
    }
}

impl rt::Destroy for VectorContextTagged {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorContextTagged) { VectorContextTagged::destroy(this) }
}

impl rt::Destroy for vector<TaggedHeapObject, allocator<TaggedHeapObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<TaggedHeapObject, allocator<TaggedHeapObject>>) {
        vector::<TaggedHeapObject, allocator<TaggedHeapObject>>::destroy(this)
    }
}

impl rt::Destroy for VectorSharedFunctionInfoTagged {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSharedFunctionInfoTagged) { VectorSharedFunctionInfoTagged::destroy(this) }
}

impl rt::Destroy for VectorWeakArrayList {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorWeakArrayList) { VectorWeakArrayList::destroy(this) }
}

impl rt::Destroy for vector<TranslatedFrameIterator, allocator<TranslatedFrameIterator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<TranslatedFrameIterator, allocator<TranslatedFrameIterator>>) {
        vector::<TranslatedFrameIterator, allocator<TranslatedFrameIterator>>::destroy(this)
    }
}

impl rt::Destroy for vector<*mut Variable, allocator<*mut Variable>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut Variable, allocator<*mut Variable>>) {
        vector::<*mut Variable, allocator<*mut Variable>>::destroy(this)
    }
}

impl rt::Destroy for vector<MarkingItem, allocator<MarkingItem>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<MarkingItem, allocator<MarkingItem>>) {
        vector::<MarkingItem, allocator<MarkingItem>>::destroy(this)
    }
}

impl rt::Destroy for vector<*mut BasicBlock, allocator<*mut BasicBlock>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut BasicBlock, allocator<*mut BasicBlock>>) {
        vector::<*mut BasicBlock, allocator<*mut BasicBlock>>::destroy(this)
    }
}

impl rt::Destroy for vector<CaseInfo, allocator<CaseInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<CaseInfo, allocator<CaseInfo>>) {
        vector::<CaseInfo, allocator<CaseInfo>>::destroy(this)
    }
}

impl rt::Destroy for vector<Edge, allocator<Edge>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Edge, allocator<Edge>>) { vector::<Edge, allocator<Edge>>::destroy(this) }
}

impl rt::Destroy for vector<*mut MoveOperands, allocator<*mut MoveOperands>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut MoveOperands, allocator<*mut MoveOperands>>) {
        vector::<*mut MoveOperands, allocator<*mut MoveOperands>>::destroy(this)
    }
}

impl rt::Destroy for vector<*mut Node, allocator<*mut Node>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut Node, allocator<*mut Node>>) {
        vector::<*mut Node, allocator<*mut Node>>::destroy(this)
    }
}

impl rt::Destroy for vector<Type, allocator<Type>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Type, allocator<Type>>) { vector::<Type, allocator<Type>>::destroy(this) }
}

impl rt::Destroy for vector<*mut maglev_basic_block::BasicBlock, allocator<*mut maglev_basic_block::BasicBlock>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut vector<*mut maglev_basic_block::BasicBlock, allocator<*mut maglev_basic_block::BasicBlock>>,
    ) {
        vector::<*mut maglev_basic_block::BasicBlock, allocator<*mut maglev_basic_block::BasicBlock>>::destroy(this)
    }
}

impl rt::Destroy for vector<*mut DeferredCodeInfo, allocator<*mut DeferredCodeInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut DeferredCodeInfo, allocator<*mut DeferredCodeInfo>>) {
        vector::<*mut DeferredCodeInfo, allocator<*mut DeferredCodeInfo>>::destroy(this)
    }
}

impl rt::Destroy for vector<*mut VirtualObject, allocator<*mut VirtualObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut VirtualObject, allocator<*mut VirtualObject>>) {
        vector::<*mut VirtualObject, allocator<*mut VirtualObject>>::destroy(this)
    }
}

impl rt::Destroy for vector<CustomSectionOffset, allocator<CustomSectionOffset>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<CustomSectionOffset, allocator<CustomSectionOffset>>) {
        vector::<CustomSectionOffset, allocator<CustomSectionOffset>>::destroy(this)
    }
}

impl rt::Destroy for vector<DebugSideTableEntry, allocator<DebugSideTableEntry>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<DebugSideTableEntry, allocator<DebugSideTableEntry>>) {
        vector::<DebugSideTableEntry, allocator<DebugSideTableEntry>>::destroy_2(this)
    }
}

impl rt::Destroy for vector<EntryValue, allocator<EntryValue>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<EntryValue, allocator<EntryValue>>) {
        vector::<EntryValue, allocator<EntryValue>>::destroy(this)
    }
}

impl rt::Destroy for vector<DeserializationUnit, allocator<DeserializationUnit>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<DeserializationUnit, allocator<DeserializationUnit>>) {
        vector::<DeserializationUnit, allocator<DeserializationUnit>>::destroy_2(this)
    }
}

impl rt::Destroy for vector<ModuleTypeIndex, allocator<ModuleTypeIndex>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>) {
        vector::<ModuleTypeIndex, allocator<ModuleTypeIndex>>::destroy(this)
    }
}

impl rt::Destroy for vector<UnpublishedWasmCode, allocator<UnpublishedWasmCode>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<UnpublishedWasmCode, allocator<UnpublishedWasmCode>>) {
        vector::<UnpublishedWasmCode, allocator<UnpublishedWasmCode>>::destroy_2(this)
    }
}

impl rt::Destroy for vector<ValueType, allocator<ValueType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ValueType, allocator<ValueType>>) {
        vector::<ValueType, allocator<ValueType>>::destroy(this)
    }
}

impl rt::Destroy for vector<*mut WasmCode, allocator<*mut WasmCode>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut WasmCode, allocator<*mut WasmCode>>) {
        vector::<*mut WasmCode, allocator<*mut WasmCode>>::destroy(this)
    }
}

impl rt::Destroy for vector<WasmCompilationResult, allocator<WasmCompilationResult>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<WasmCompilationResult, allocator<WasmCompilationResult>>) {
        vector::<WasmCompilationResult, allocator<WasmCompilationResult>>::destroy_2(this)
    }
}

impl rt::Destroy for vector<WasmCompilationUnit, allocator<WasmCompilationUnit>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<WasmCompilationUnit, allocator<WasmCompilationUnit>>) {
        vector::<WasmCompilationUnit, allocator<WasmCompilationUnit>>::destroy(this)
    }
}

impl rt::Destroy for vector<WasmExport, allocator<WasmExport>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<WasmExport, allocator<WasmExport>>) {
        vector::<WasmExport, allocator<WasmExport>>::destroy(this)
    }
}

impl rt::Destroy for vector<*mut WasmFunctionBuilder, allocator<*mut WasmFunctionBuilder>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut WasmFunctionBuilder, allocator<*mut WasmFunctionBuilder>>) {
        vector::<*mut WasmFunctionBuilder, allocator<*mut WasmFunctionBuilder>>::destroy(this)
    }
}

impl rt::Destroy for vector<WasmInitExpr, allocator<WasmInitExpr>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<WasmInitExpr, allocator<WasmInitExpr>>) {
        vector::<WasmInitExpr, allocator<WasmInitExpr>>::destroy(this)
    }
}

impl rt::Destroy for vector<WellKnownImport, allocator<WellKnownImport>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<WellKnownImport, allocator<WellKnownImport>>) {
        vector::<WellKnownImport, allocator<WellKnownImport>>::destroy(this)
    }
}

impl rt::Destroy for vector<*mut Sampler, allocator<*mut Sampler>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut Sampler, allocator<*mut Sampler>>) {
        vector::<*mut Sampler, allocator<*mut Sampler>>::destroy(this)
    }
}

impl rt::Destroy for vector<EntryMirror, allocator<EntryMirror>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<EntryMirror, allocator<EntryMirror>>) {
        vector::<EntryMirror, allocator<EntryMirror>>::destroy_2(this)
    }
}

impl rt::Destroy for vector<InternalPropertyMirror, allocator<InternalPropertyMirror>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<InternalPropertyMirror, allocator<InternalPropertyMirror>>) {
        vector::<InternalPropertyMirror, allocator<InternalPropertyMirror>>::destroy_2(this)
    }
}

impl rt::Destroy for vector<PrivatePropertyMirror, allocator<PrivatePropertyMirror>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<PrivatePropertyMirror, allocator<PrivatePropertyMirror>>) {
        vector::<PrivatePropertyMirror, allocator<PrivatePropertyMirror>>::destroy_2(this)
    }
}

impl rt::Destroy for vector<PropertyMirror, allocator<PropertyMirror>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<PropertyMirror, allocator<PropertyMirror>>) {
        vector::<PropertyMirror, allocator<PropertyMirror>>::destroy_2(this)
    }
}

impl rt::Destroy for vector<String16, allocator<String16>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<String16, allocator<String16>>) {
        vector::<String16, allocator<String16>>::destroy_2(this)
    }
}

impl rt::Destroy for vector<V8StackFrame, allocator<V8StackFrame>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<V8StackFrame, allocator<V8StackFrame>>) {
        vector::<V8StackFrame, allocator<V8StackFrame>>::destroy(this)
    }
}

impl rt::Destroy for vector<V8URLBreakpoint, allocator<V8URLBreakpoint>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<V8URLBreakpoint, allocator<V8URLBreakpoint>>) {
        vector::<V8URLBreakpoint, allocator<V8URLBreakpoint>>::destroy(this)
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
        vector::<Option<unsafe fn(*mut v8_isolate::Isolate)>, allocator<Option<unsafe fn(*mut v8_isolate::Isolate)>>>::destroy(this)
    }
}

impl vector<csub_match, allocator<csub_match>> {
    #[inline]
    pub unsafe fn assign_x_csub_match(this: *mut Self, __x: *const Self) -> *mut Self {
        if this as *const Self != __x {
            Self::assign_first_ptr_4(
                this,
                __vector_layout::<csub_match, allocator<csub_match>>::__begin_ptr(&raw const (*__x).__layout),
                __vector_layout::<csub_match, allocator<csub_match>>::__end_ptr(&raw const (*__x).__layout),
            );
        }
        this
    }

    #[inline]
    pub unsafe fn assign_usize_csub_match(this: *mut Self, __n: usize, __u: *const csub_match) {
        if __n <= Self::capacity(this) {
            let s = Self::size(this);
            fill_n_ptr::<csub_match>(
                __vector_layout::<csub_match, allocator<csub_match>>::__begin_ptr_mut(&raw mut (*this).__layout),
                __n.min(s),
                __u,
            );
            if __n > s {
                Self::__construct_at_end_with_x_2(this, __n.wrapping_sub(s), __u);
            } else {
                Self::__destruct_at_end(
                    this,
                    __vector_layout::<csub_match, allocator<csub_match>>::__begin_ptr_mut(&raw mut (*this).__layout)
                        .add(__n),
                );
            }
        } else {
            Self::__vdeallocate(this);
            Self::__vallocate(this, Self::__recommend(this, __n));
            Self::__construct_at_end_with_x_2(this, __n, __u);
        }
    }

    #[inline]
    pub unsafe fn resize_with_x_csub_match(this: *mut Self, __new_size: usize, __x: *const csub_match) {
        let current_size = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__construct_at_end_with_x_2(this, __new_size.wrapping_sub(current_size), __x);
            } else {
                rt::scoped!(
                    __split_buffer<csub_match>,
                    v = __split_buffer::<csub_match>::new(
                        Self::__recommend(this, __new_size),
                        current_size,
                        *__vector_layout::<csub_match, allocator<csub_match>>::__alloc_mut(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<csub_match>::__construct_at_end_with_x_csub_match(
                    &raw mut v,
                    __new_size.wrapping_sub(current_size),
                    __x,
                );
                __vector_layout::<csub_match, allocator<csub_match>>::__relocate_split_buffer_6(
                    &raw mut (*this).__layout,
                    &raw mut v,
                );
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end(
                this,
                __vector_layout::<csub_match, allocator<csub_match>>::__begin_ptr_mut(&raw mut (*this).__layout)
                    .add(__new_size),
            );
        }
    }
}

impl VectorWorklistLocal {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_heap_object_worklist(
        this: *mut Self,
        __args: *mut Worklist<TaggedHeapObject, 64>,
    ) -> *mut WorklistLocal<TaggedHeapObject, 64> {
        rt::scoped!(
            __split_buffer<WorklistLocal<TaggedHeapObject, 64>>,
            v = __split_buffer::<WorklistLocal<TaggedHeapObject, 64>>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutWorklistLocal::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutWorklistLocal::end(&raw mut v.base);
        allocator_traits::<allocator<WorklistLocal<TaggedHeapObject, 64>>>::construct::<
            WorklistLocal<TaggedHeapObject, 64>,
            *mut Worklist<TaggedHeapObject, 64>,
            (),
            false,
            (),
            (),
            false,
        >(*VectorLayoutWorklistLocal::__alloc_mut(&raw mut (*this).__layout), end, __args);
        end = end.add(1);
        SplitBufferSizeLayoutWorklistLocal::__set_sentinel(&raw mut v.base, end);
        VectorLayoutWorklistLocal::__relocate_split_buffer_4(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_heap_object_worklist(
        this: *mut Self,
        __args: *mut Worklist<TaggedHeapObject, 64>,
    ) -> *mut WorklistLocal<TaggedHeapObject, 64> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<WorklistLocal<TaggedHeapObject, 64>>>::construct::<
                WorklistLocal<TaggedHeapObject, 64>,
                *mut Worklist<TaggedHeapObject, 64>,
                (),
                false,
                (),
                (),
                false,
            >(
                *VectorLayoutWorklistLocal::__alloc_mut(&raw mut (*this).__layout),
                VectorLayoutWorklistLocal::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutWorklistLocal::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_heap_object_worklist(this, __args);
        }
        VectorLayoutWorklistLocal::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorU32PairCallTargetVector {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_u32(
        this: *mut Self,
        __args: u32,
        __args_2: *mut CallTargetVector,
    ) -> *mut pair<u32, CallTargetVector> {
        rt::scoped!(
            __split_buffer<pair<u32, CallTargetVector>>,
            v = __split_buffer::<pair<u32, CallTargetVector>>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutU32PairCallTargetVector::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutU32PairCallTargetVector::end(&raw mut v.base);
        allocator_traits::<allocator<pair<u32, CallTargetVector>>>::construct_ptr_ref::<
            allocator<pair<u32, CallTargetVector>>,
            pair<u32, CallTargetVector>,
            u32,
            *mut CallTargetVector,
            *mut u32,
            *mut CallTargetVector,
        >(*VectorLayoutU32PairCallTargetVector::__alloc_mut(&raw mut (*this).__layout), end, __args, __args_2);
        end = end.add(1);
        SplitBufferSizeLayoutU32PairCallTargetVector::__set_sentinel(&raw mut v.base, end);
        VectorLayoutU32PairCallTargetVector::__relocate_split_buffer_10::<32>(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_u32(
        this: *mut Self,
        __args: u32,
        __args_2: *mut CallTargetVector,
    ) -> *mut pair<u32, CallTargetVector> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<pair<u32, CallTargetVector>>>::construct_ptr_ref::<
                allocator<pair<u32, CallTargetVector>>,
                pair<u32, CallTargetVector>,
                u32,
                *mut CallTargetVector,
                *mut u32,
                *mut CallTargetVector,
            >(
                *VectorLayoutU32PairCallTargetVector::__alloc_mut(&raw mut (*this).__layout),
                VectorLayoutU32PairCallTargetVector::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
                __args_2,
            );
            VectorLayoutU32PairCallTargetVector::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_u32(this, __args, __args_2);
        }
        VectorLayoutU32PairCallTargetVector::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorContextPair {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_context(
        this: *mut Self,
        __args: *mut Global<Context>,
        __args_2: *mut *const i8,
    ) -> *mut pair<Global<Context>, *const i8> {
        rt::scoped!(
            __split_buffer<pair<Global<Context>, *const i8>>,
            v = __split_buffer::<pair<Global<Context>, *const i8>>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutContextPair::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutContextPair::end(&raw mut v.base);
        AllocatorTraitsContext::construct_ptr_ref::<
            allocator<pair<Global<Context>, *const i8>>,
            pair<Global<Context>, *const i8>,
            *mut Global<Context>,
            *mut *const i8,
            Global<Context>,
            *mut *const i8,
        >(*VectorLayoutContextPair::__alloc_mut(&raw mut (*this).__layout), end, __args, __args_2);
        end = end.add(1);
        SplitBufferSizeLayoutContextPair::__set_sentinel(&raw mut v.base, end);
        VectorLayoutContextPair::__relocate_context(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_context(
        this: *mut Self,
        __args: *mut Global<Context>,
        __args_2: *mut *const i8,
    ) -> *mut pair<Global<Context>, *const i8> {
        if Self::size(this) != Self::capacity(this) {
            AllocatorTraitsContext::construct_ptr_ref::<
                allocator<pair<Global<Context>, *const i8>>,
                pair<Global<Context>, *const i8>,
                *mut Global<Context>,
                *mut *const i8,
                Global<Context>,
                *mut *const i8,
            >(
                *VectorLayoutContextPair::__alloc_mut(&raw mut (*this).__layout),
                VectorLayoutContextPair::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
                __args_2,
            );
            VectorLayoutContextPair::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_context(this, __args, __args_2);
        }
        VectorLayoutContextPair::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorUpdatingItem {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_remembered_set_updating_item(
        this: *mut Self,
        __args: *mut unique_ptr<RememberedSetUpdatingItem, default_delete<RememberedSetUpdatingItem>>,
    ) -> *mut unique_ptr<UpdatingItem, default_delete<UpdatingItem>> {
        rt::scoped!(
            __split_buffer<unique_ptr<UpdatingItem, default_delete<UpdatingItem>>>,
            v = __split_buffer::<unique_ptr<UpdatingItem, default_delete<UpdatingItem>>>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutUpdatingItem::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutUpdatingItem::end(&raw mut v.base);
        AllocatorTraitsUpdatingItem::construct_updating_item(
            *VectorLayoutUpdatingItem::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutUpdatingItem::__set_sentinel(&raw mut v.base, end);
        VectorLayoutUpdatingItem::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_remembered_set_updating_item(
        this: *mut Self,
        __args: *mut unique_ptr<RememberedSetUpdatingItem, default_delete<RememberedSetUpdatingItem>>,
    ) -> *mut unique_ptr<UpdatingItem, default_delete<UpdatingItem>> {
        if Self::size(this) != Self::capacity(this) {
            AllocatorTraitsUpdatingItem::construct_updating_item(
                *VectorLayoutUpdatingItem::__alloc_mut(&raw mut (*this).__layout),
                VectorLayoutUpdatingItem::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutUpdatingItem::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_remembered_set_updating_item(this, __args);
        }
        VectorLayoutUpdatingItem::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

impl vector<CoverageFunction, allocator<CoverageFunction>> {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_coverage_function(
        this: *mut Self,
        __args: *mut CoverageFunction,
    ) -> *mut CoverageFunction {
        rt::scoped!(
            __split_buffer<CoverageFunction>,
            v = __split_buffer::<CoverageFunction>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::<CoverageFunction, allocator<CoverageFunction>>::__alloc_mut(
                    &raw mut (*this).__layout
                )
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end =
            __split_buffer_size_layout::<__split_buffer<CoverageFunction>, CoverageFunction>::end(&raw mut v.base);
        allocator_traits::<allocator<CoverageFunction>>::construct_allocator_8(
            *__vector_layout::<CoverageFunction, allocator<CoverageFunction>>::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<CoverageFunction>, CoverageFunction>::__set_sentinel(
            &raw mut v.base,
            end,
        );
        __vector_layout::<CoverageFunction, allocator<CoverageFunction>>::__relocate_split_buffer(
            &raw mut (*this).__layout,
            &raw mut v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_coverage_function(
        this: *mut Self,
        __args: *mut CoverageFunction,
    ) -> *mut CoverageFunction {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<CoverageFunction>>::construct_allocator_8(
                *__vector_layout::<CoverageFunction, allocator<CoverageFunction>>::__alloc_mut(
                    &raw mut (*this).__layout,
                ),
                __vector_layout::<CoverageFunction, allocator<CoverageFunction>>::__end_ptr_mut(
                    &raw mut (*this).__layout,
                ),
                __args,
            );
            __vector_layout::<CoverageFunction, allocator<CoverageFunction>>::__change_size(
                &raw mut (*this).__layout,
                1,
            );
        } else {
            Self::__emplace_back_slow_path_coverage_function(this, __args);
        }
        __vector_layout::<CoverageFunction, allocator<CoverageFunction>>::__end_ptr_mut(&raw mut (*this).__layout)
            .sub(1)
    }
}

impl vector<EntryInfo, allocator<EntryInfo>> {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_i32(
        this: *mut Self,
        __args: i32,
        __args_2: usize,
        __args_3: i32,
        __args_4: bool,
    ) -> *mut EntryInfo {
        rt::scoped!(
            __split_buffer<EntryInfo>,
            v = __split_buffer::<EntryInfo>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::<EntryInfo, allocator<EntryInfo>>::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::<__split_buffer<EntryInfo>, EntryInfo>::end(&raw mut v.base);
        allocator_traits::<allocator<EntryInfo>>::construct_0_allocator::<
            i32,
            usize,
            i32,
            bool,
            i32,
            *const usize,
            i32,
            bool,
        >(
            *__vector_layout::<EntryInfo, allocator<EntryInfo>>::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
            __args_2,
            __args_3,
            __args_4,
        );
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<EntryInfo>, EntryInfo>::__set_sentinel(&raw mut v.base, end);
        __vector_layout::<EntryInfo, allocator<EntryInfo>>::__relocate(&raw mut (*this).__layout, &raw mut v);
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
            allocator_traits::<allocator<EntryInfo>>::construct_0_allocator::<
                i32,
                usize,
                i32,
                bool,
                i32,
                *const usize,
                i32,
                bool,
            >(
                *__vector_layout::<EntryInfo, allocator<EntryInfo>>::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::<EntryInfo, allocator<EntryInfo>>::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
                __args_2,
                __args_3,
                __args_4,
            );
            __vector_layout::<EntryInfo, allocator<EntryInfo>>::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_i32(this, __args, __args_2, __args_3, __args_4);
        }
        __vector_layout::<EntryInfo, allocator<EntryInfo>>::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

impl vector<PerClientSafepointData, allocator<PerClientSafepointData>> {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_isolate_ref_per_client_safepoint_data(
        this: *mut Self,
        __args: *mut Isolate,
    ) -> *mut PerClientSafepointData {
        rt::scoped!(
            __split_buffer<PerClientSafepointData>,
            v = __split_buffer::<PerClientSafepointData>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::<PerClientSafepointData, allocator<PerClientSafepointData>>::__alloc_mut(
                    &raw mut (*this).__layout
                )
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::<__split_buffer<PerClientSafepointData>, PerClientSafepointData>::end(
            &raw mut v.base,
        );
        allocator_traits::<allocator<PerClientSafepointData>>::construct_allocator_15::<Isolate>(
            *__vector_layout::<PerClientSafepointData, allocator<PerClientSafepointData>>::__alloc_mut(
                &raw mut (*this).__layout,
            ),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<PerClientSafepointData>, PerClientSafepointData>::__set_sentinel(
            &raw mut v.base,
            end,
        );
        __vector_layout::<PerClientSafepointData, allocator<PerClientSafepointData>>::__relocate_split_buffer_10::<0>(
            &raw mut (*this).__layout,
            &raw mut v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_isolate_ref(this: *mut Self, __args: *mut Isolate) -> *mut PerClientSafepointData {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<PerClientSafepointData>>::construct_allocator_15::<Isolate>(
                *__vector_layout::<PerClientSafepointData, allocator<PerClientSafepointData>>::__alloc_mut(
                    &raw mut (*this).__layout,
                ),
                __vector_layout::<PerClientSafepointData, allocator<PerClientSafepointData>>::__end_ptr_mut(
                    &raw mut (*this).__layout,
                ),
                __args,
            );
            __vector_layout::<PerClientSafepointData, allocator<PerClientSafepointData>>::__change_size(
                &raw mut (*this).__layout,
                1,
            );
        } else {
            Self::__emplace_back_slow_path_isolate_ref_per_client_safepoint_data(this, __args);
        }
        __vector_layout::<PerClientSafepointData, allocator<PerClientSafepointData>>::__end_ptr_mut(
            &raw mut (*this).__layout,
        )
        .sub(1)
    }
}

impl vector<Utf8ExternalStreamingStreamChunk, allocator<Utf8ExternalStreamingStreamChunk>> {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_str(
        this: *mut Self,
        __args: *mut *const u8,
        __args_2: *mut usize,
        __args_3: *mut StreamPosition,
    ) -> *mut Utf8ExternalStreamingStreamChunk {
        rt::scoped!(__split_buffer<Utf8ExternalStreamingStreamChunk>, v = __split_buffer::<Utf8ExternalStreamingStreamChunk>::new(Self::__recommend(this, Self::size(this).wrapping_add(1)), Self::size(this), *__vector_layout::<Utf8ExternalStreamingStreamChunk, allocator<Utf8ExternalStreamingStreamChunk>>::__alloc_mut(&raw mut (*this).__layout)));
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::<
            __split_buffer<Utf8ExternalStreamingStreamChunk>,
            Utf8ExternalStreamingStreamChunk,
        >::end(&raw mut v.base);
        allocator_traits::<allocator<Utf8ExternalStreamingStreamChunk>>::construct_ref_7::<allocator<Utf8ExternalStreamingStreamChunk>, Utf8ExternalStreamingStreamChunk, *const u8, usize, *mut StreamPosition, *mut *const u8, *mut usize, *mut StreamPosition, (), 0>(*__vector_layout::<Utf8ExternalStreamingStreamChunk, allocator<Utf8ExternalStreamingStreamChunk>>::__alloc_mut(&raw mut (*this).__layout), end, *__args, *__args_2, __args_3);
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<Utf8ExternalStreamingStreamChunk>, Utf8ExternalStreamingStreamChunk>::__set_sentinel(&raw mut v.base, end);
        __vector_layout::<Utf8ExternalStreamingStreamChunk, allocator<Utf8ExternalStreamingStreamChunk>>::__relocate_split_buffer(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_str(
        this: *mut Self,
        __args: *mut *const u8,
        __args_2: *mut usize,
        __args_3: *mut StreamPosition,
    ) -> *mut Utf8ExternalStreamingStreamChunk {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<Utf8ExternalStreamingStreamChunk>>::construct_ref_7::<allocator<Utf8ExternalStreamingStreamChunk>, Utf8ExternalStreamingStreamChunk, *const u8, usize, *mut StreamPosition, *mut *const u8, *mut usize, *mut StreamPosition, (), 0>(*__vector_layout::<Utf8ExternalStreamingStreamChunk, allocator<Utf8ExternalStreamingStreamChunk>>::__alloc_mut(&raw mut (*this).__layout), __vector_layout::<Utf8ExternalStreamingStreamChunk, allocator<Utf8ExternalStreamingStreamChunk>>::__end_ptr_mut(&raw mut (*this).__layout), *__args, *__args_2, __args_3);
            __vector_layout::<Utf8ExternalStreamingStreamChunk, allocator<Utf8ExternalStreamingStreamChunk>>::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_str(this, __args, __args_2, __args_3);
        }
        __vector_layout::<Utf8ExternalStreamingStreamChunk, allocator<Utf8ExternalStreamingStreamChunk>>::__end_ptr_mut(
            &raw mut (*this).__layout,
        )
        .sub(1)
    }
}

impl vector<UnpublishedWasmCode, allocator<UnpublishedWasmCode>> {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_wasm_code(
        this: *mut Self,
        __args: *mut unique_ptr<WasmCode, default_delete<WasmCode>>,
        __args_2: *mut unique_ptr<AssumptionsJournal, default_delete<AssumptionsJournal>>,
    ) -> *mut UnpublishedWasmCode {
        rt::scoped!(
            __split_buffer<UnpublishedWasmCode>,
            v = __split_buffer::<UnpublishedWasmCode>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::<UnpublishedWasmCode, allocator<UnpublishedWasmCode>>::__alloc_mut(
                    &raw mut (*this).__layout
                )
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::<__split_buffer<UnpublishedWasmCode>, UnpublishedWasmCode>::end(
            &raw mut v.base,
        );
        allocator_traits::<allocator<UnpublishedWasmCode>>::construct_ptr_allocator::<
            *mut unique_ptr<WasmCode, default_delete<WasmCode>>,
            unique_ptr<AssumptionsJournal, default_delete<AssumptionsJournal>>,
            unique_ptr<WasmCode, default_delete<WasmCode>>,
            unique_ptr<AssumptionsJournal, default_delete<AssumptionsJournal>>,
        >(
            *__vector_layout::<UnpublishedWasmCode, allocator<UnpublishedWasmCode>>::__alloc_mut(
                &raw mut (*this).__layout,
            ),
            end,
            __args,
            __args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<UnpublishedWasmCode>, UnpublishedWasmCode>::__set_sentinel(
            &raw mut v.base,
            end,
        );
        __vector_layout::<UnpublishedWasmCode, allocator<UnpublishedWasmCode>>::__relocate_split_buffer(
            &raw mut (*this).__layout,
            &raw mut v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_wasm_code(
        this: *mut Self,
        __args: *mut unique_ptr<WasmCode, default_delete<WasmCode>>,
        __args_2: *mut unique_ptr<AssumptionsJournal, default_delete<AssumptionsJournal>>,
    ) -> *mut UnpublishedWasmCode {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<UnpublishedWasmCode>>::construct_ptr_allocator::<
                *mut unique_ptr<WasmCode, default_delete<WasmCode>>,
                unique_ptr<AssumptionsJournal, default_delete<AssumptionsJournal>>,
                unique_ptr<WasmCode, default_delete<WasmCode>>,
                unique_ptr<AssumptionsJournal, default_delete<AssumptionsJournal>>,
            >(
                *__vector_layout::<UnpublishedWasmCode, allocator<UnpublishedWasmCode>>::__alloc_mut(
                    &raw mut (*this).__layout,
                ),
                __vector_layout::<UnpublishedWasmCode, allocator<UnpublishedWasmCode>>::__end_ptr_mut(
                    &raw mut (*this).__layout,
                ),
                __args,
                __args_2,
            );
            __vector_layout::<UnpublishedWasmCode, allocator<UnpublishedWasmCode>>::__change_size(
                &raw mut (*this).__layout,
                1,
            );
        } else {
            Self::__emplace_back_slow_path_wasm_code(this, __args, __args_2);
        }
        __vector_layout::<UnpublishedWasmCode, allocator<UnpublishedWasmCode>>::__end_ptr_mut(&raw mut (*this).__layout)
            .sub(1)
    }
}

impl vector<SpillSlotInfo, allocator<SpillSlotInfo>> {
    #[inline]
    pub unsafe fn erase_spill_slot_info(
        this: *mut Self,
        __position: __wrap_iter<*const SpillSlotInfo>,
    ) -> __wrap_iter<*mut SpillSlotInfo> {
        rt::check!(!eq_wrap_iter_ptr::<SpillSlotInfo>(__position, Self::end_mut(this)), __libcpp_verbose_abort(c"%s".as_ptr(), c"vector.h:1104: libc++ Hardening assertion __position != end() failed: vector::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let ps = sub_wrap_iter::<SpillSlotInfo>(__position, Self::cbegin(this));
        let p = __vector_layout::<SpillSlotInfo, allocator<SpillSlotInfo>>::__begin_ptr_mut(&raw mut (*this).__layout)
            .offset(ps);
        Self::__destruct_at_end(
            this,
            move__3::<SpillSlotInfo, 9>(
                p.add(1),
                __vector_layout::<SpillSlotInfo, allocator<SpillSlotInfo>>::__end_ptr_mut(&raw mut (*this).__layout),
                p,
            ),
        );
        Self::__make_iter(this, p)
    }
}

impl vector<ssub_match, allocator<ssub_match>> {
    #[inline]
    pub unsafe fn resize_ssub_match(this: *mut Self, __new_size: usize) {
        let current_size = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__construct_at_end(this, __new_size.wrapping_sub(current_size));
            } else {
                rt::scoped!(
                    __split_buffer<ssub_match>,
                    v = __split_buffer::<ssub_match>::new(
                        Self::__recommend(this, __new_size),
                        current_size,
                        *__vector_layout::<ssub_match, allocator<ssub_match>>::__alloc_mut(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<ssub_match>::__construct_at_end(&raw mut v, __new_size.wrapping_sub(current_size));
                __vector_layout::<ssub_match, allocator<ssub_match>>::__relocate_split_buffer_6(
                    &raw mut (*this).__layout,
                    &raw mut v,
                );
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end(
                this,
                __vector_layout::<ssub_match, allocator<ssub_match>>::__begin_ptr_mut(&raw mut (*this).__layout)
                    .add(__new_size),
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
                rt::scoped!(
                    __split_buffer<unique_ptr<TraceBufferChunk, default_delete<TraceBufferChunk>>>,
                    v = __split_buffer::<unique_ptr<TraceBufferChunk, default_delete<TraceBufferChunk>>>::new(
                        Self::__recommend(this, __new_size),
                        current_size,
                        *VectorLayoutTraceBufferChunk::__alloc_mut(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<unique_ptr<TraceBufferChunk, default_delete<TraceBufferChunk>>>::__construct_at_end(
                    &raw mut v,
                    __new_size.wrapping_sub(current_size),
                );
                VectorLayoutTraceBufferChunk::__relocate(&raw mut (*this).__layout, &raw mut v);
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end_unique_ptr(
                this,
                VectorLayoutTraceBufferChunk::__begin_ptr_mut(&raw mut (*this).__layout).add(__new_size),
            );
        }
    }
}

impl VectorI8UniqueArray {
    #[inline]
    pub unsafe fn resize_i8(this: *mut Self, __new_size: usize) {
        let current_size = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__construct_at_end(this, __new_size.wrapping_sub(current_size));
            } else {
                rt::scoped!(
                    __split_buffer<UniqueArray<i8>>,
                    v = __split_buffer::<UniqueArray<i8>>::new(
                        Self::__recommend(this, __new_size),
                        current_size,
                        *VectorLayoutI8UniqueArray::__alloc_mut(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<UniqueArray<i8>>::__construct_at_end(
                    &raw mut v,
                    __new_size.wrapping_sub(current_size),
                );
                VectorLayoutI8UniqueArray::__relocate_i8(&raw mut (*this).__layout, &raw mut v);
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end_ptr(
                this,
                VectorLayoutI8UniqueArray::__begin_ptr_mut(&raw mut (*this).__layout).add(__new_size),
            );
        }
    }
}

impl vector<NameMap, allocator<NameMap>> {
    #[inline]
    pub unsafe fn resize_name_map(this: *mut Self, __new_size: usize) {
        let current_size = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__construct_at_end(this, __new_size.wrapping_sub(current_size));
            } else {
                rt::scoped!(
                    __split_buffer<NameMap>,
                    v = __split_buffer::<NameMap>::new(
                        Self::__recommend(this, __new_size),
                        current_size,
                        *__vector_layout::<NameMap, allocator<NameMap>>::__alloc_mut(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<NameMap>::__construct_at_end(&raw mut v, __new_size.wrapping_sub(current_size));
                __vector_layout::<NameMap, allocator<NameMap>>::__relocate_split_buffer_4(
                    &raw mut (*this).__layout,
                    &raw mut v,
                );
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end_ptr(
                this,
                __vector_layout::<NameMap, allocator<NameMap>>::__begin_ptr_mut(&raw mut (*this).__layout)
                    .add(__new_size),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorBool {
    pub __begin: *mut usize,
    pub __size: usize,
    pub __cap: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_destroy_vector {
    pub __vec: *mut VectorBool,
}

impl vector_destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut VectorBool) -> Self { Self { __vec } }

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

impl VectorBool {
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
    pub unsafe fn end_mut(this: *mut Self) -> __bit_iterator<Self, false, *mut usize> {
        Self::__make_iter_mut(this, (*this).__size)
    }

    #[inline]
    pub unsafe fn index_mut(this: *mut Self, __n: usize) -> __bit_reference<Self> {
        rt::check!(__n < Self::size(this), __libcpp_verbose_abort(c"%s".as_ptr(), c"vector_bool.h:296: libc++ Hardening assertion __n < size() failed: vector<bool>::operator[] index out of bounds\n".as_ptr()));
        Self::__make_ref_mut(this, __n)
    }

    #[inline]
    pub unsafe fn index(this: *const Self, __n: usize) -> bool {
        rt::check!(__n < Self::size(this), __libcpp_verbose_abort(c"%s".as_ptr(), c"vector_bool.h:301: libc++ Hardening assertion __n < size() failed: vector<bool>::operator[] index out of bounds\n".as_ptr()));
        Self::__make_ref(this, __n)
    }

    #[inline]
    pub unsafe fn back(this: *mut Self) -> __bit_reference<Self> {
        rt::check!(!Self::empty(this), __libcpp_verbose_abort(c"%s".as_ptr(), c"vector_bool.h:316: libc++ Hardening assertion !empty() failed: vector<bool>::back() called on an empty vector\n".as_ptr()));
        Self::__make_ref_mut(this, (*this).__size.wrapping_sub(1))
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
        let allocation = __allocate_at_least_mut::<allocator<usize>, usize>(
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
    pub unsafe fn __make_ref_mut(this: *mut Self, __pos: usize) -> __bit_reference<Self> {
        __bit_reference::<Self>::new((*this).__begin.add(__pos / 64), 1 << (__pos % 64))
    }

    #[inline]
    pub unsafe fn __make_ref(this: *const Self, __pos: usize) -> bool {
        __bit_const_reference::<Self>::new((*this).__begin.add(__pos / 64), 1 << (__pos % 64)).to_bool()
    }

    #[inline]
    pub unsafe fn __make_iter_mut(this: *mut Self, __pos: usize) -> __bit_iterator<Self, false, *mut usize> {
        __bit_iterator::<Self, false, *mut usize>::new((*this).__begin.add(__pos / 64), (__pos % 64) as u32)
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
        swap_mut::<*mut usize>(&raw mut (*this).__begin, &raw mut (*__x).__begin);
        swap_mut::<usize>(&raw mut (*this).__size, &raw mut (*__x).__size);
        swap_mut::<usize>(&raw mut (*this).__cap, &raw mut (*__x).__cap);
    }

    #[inline]
    pub unsafe fn resize(this: *mut Self, __new_size: usize, __x: bool) {
        let current_size = Self::size(this);
        if __new_size < current_size {
            (*this).__size = __new_size;
            return;
        }
        Self::reserve(this, __new_size);
        fill_n::<__bit_iterator<Self, false, *mut usize>, usize, bool>(
            Self::end_mut(this),
            __new_size.wrapping_sub(current_size),
            &raw const __x,
        );
        (*this).__size = __new_size;
    }
}

impl rt::Destroy for VectorBool {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorBool) { VectorBool::destroy(this) }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/copies/lib/vector.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
