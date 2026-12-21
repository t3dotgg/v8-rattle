//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/align.h, third_party/libc++/src/include/__memory/allocate_at_least.h, third_party/libc++/src/include/__memory/allocation_guard.h, third_party/libc++/src/include/__memory/allocator.h, third_party/libc++/src/include/__memory/allocator_destructor.h, third_party/libc++/src/include/__memory/allocator_traits.h, third_party/libc++/src/include/__memory/array_cookie.h, third_party/libc++/src/include/__memory/assume_aligned.h, third_party/libc++/src/include/__memory/construct_at.h, third_party/libc++/src/include/__memory/destroy.h, third_party/libc++/src/include/__memory/destruct_n.h, third_party/libc++/src/include/__memory/is_sufficiently_aligned.h, third_party/libc++/src/include/__memory/pointer_traits.h, third_party/libc++/src/include/__memory/shared_count.h, third_party/libc++/src/include/__memory/shared_ptr.h, third_party/libc++/src/include/__memory/temp_value.h, third_party/libc++/src/include/__memory/uninitialized_algorithms.h, third_party/libc++/src/include/__memory/unique_ptr.h, third_party/libc++/src/include/__memory/unique_temporary_buffer.h, third_party/libc++/src/include/__memory/valid_range.h
// What libv8.so has in another form than lib/memory.rs, or alone.

use super::*;
use crate::include::v8_platform::{PageAllocatorSharedMemoryVtable, VirtualAddressSpaceVtable};
use crate::lib::absl::types::source_location::SourceLocation;
use crate::lib::algorithm::{__rewrap_iter_2, __unwrap_iter_fn, __unwrap_range_fn, copy_fn};
use crate::lib::iterator::WrapIterFnPtr;
use crate::lib::new::{__libcpp_allocate_fn, __libcpp_deallocate_fn};
use crate::lib::utility::{PairFn, pair_2};
use crate::src::base::page_allocator::{SharedMemoryMappingVtable, SharedMemoryVtable};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::AlignedType;
#[cfg(feature = "v8")]
use crate::include::v8_source_location;
#[cfg(feature = "v8")]
use crate::include::v8_callbacks::{GCCallbackFlags, GCType};
#[cfg(feature = "v8")]
use crate::include::v8_profiler::HeapStatsUpdate;
#[cfg(feature = "v8")]
use crate::src::baseline::baseline_batch_compiler::BaselineCompilerTask;
#[cfg(feature = "v8")]
use crate::src::codegen::jump_table_info::JumpTableInfoEntry;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::deopt_data::FrameStateDataInstr;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::representations::{MemoryRepresentation, RegisterRepresentation};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::{
    DeinterleaveLoadCandidate, DotCandidate, NarrowShuffleCandidate,
};
#[cfg(feature = "v8")]
use crate::src::compiler::wasm_inlining_into_js::WasmIntoJSInlinerImplValue;
#[cfg(feature = "v8")]
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::container_memory::AlignedType4;
#[cfg(feature = "v8")]
use crate::src::debug::debug_coverage::SharedFunctionInfoAndCount;
#[cfg(feature = "v8")]
use crate::src::debug::interface_types::Location;
#[cfg(feature = "v8")]
use crate::src::deoptimizer::translated_state::TranslatedValue;
#[cfg(feature = "v8")]
use crate::src::handles::traced_handles::ParallelWeakHandlesProcessorJobVtable;
#[cfg(feature = "v8")]
use crate::src::heap::gc_callbacks::{
    GCCallbacksCallbackData, GCCallbacksInSafepointCallbackData, GCCallbacksInSafepointGCType,
};
#[cfg(feature = "v8")]
use crate::src::heap::minor_mark_sweep::MarkingItem;
#[cfg(feature = "v8")]
use crate::src::heap::read_only_spaces::{ExternalPointerRegistryEntry, TrustedPointerRegistryEntry};
#[cfg(feature = "v8")]
use crate::src::heap::sweeper::{ConcurrentMajorSweeper, ConcurrentMinorSweeper};
#[cfg(feature = "v8")]
use crate::src::json::json_parser::JsonProperty;
#[cfg(feature = "v8")]
use crate::src::json::json_stringifier::ContinuationRecord;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_code_generator::ExceptionHandlerTrampolineBuilderMove;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_interpreter_frame_state::PhiMaps;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_phi_representation_selector::UntaggingKind;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_pre_regalloc_codegen_processors::{LoopUsedNodes, UsedNode};
#[cfg(feature = "v8")]
use crate::src::maglev::turbolev_branch_threading::PendingPhi;
#[cfg(feature = "v8")]
use crate::src::parsing::func_name_inferrer::FuncNameInferrerName;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_ast::CharacterRange;
#[cfg(feature = "v8")]
use crate::src::runtime::runtime_regexp::ReplacementPart;
#[cfg(feature = "v8")]
use crate::src::sandbox::external_pointer_table::SegmentsIteratorStream;
#[cfg(feature = "v8")]
use crate::src::wasm::turboshaft_graph_interface;
#[cfg(feature = "v8")]
use crate::src::wasm::baseline::liftoff_assembler::LiftoffStackSlotsSlot;
#[cfg(feature = "v8")]
use crate::src::wasm::baseline::liftoff_varstate::LiftoffVarState;
#[cfg(feature = "v8")]
use crate::src::wasm::constant_expression_interface::ConstantExpressionInterfaceValue;
#[cfg(feature = "v8")]
use crate::src::wasm::function_body_decoder_impl::DecodedLocalEntry;
#[cfg(feature = "v8")]
use crate::src::wasm::module_compiler::{BigUnit, NonblockingPriorityUnit};
#[cfg(feature = "v8")]
use crate::src::wasm::string_builder_multiline::MultiLineStringBuilderLine;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_module::{CallTarget, WasmTag};

pub type AllocationResultFnPair =
    __allocation_result<Ptr<PairFn<Option<unsafe extern "C" fn(*mut rt::c_void, usize, usize) -> usize>>>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationResultFnPtr {
    pub ptr: Ptr<Option<unsafe extern "C" fn(*mut Isolate)>>,
    pub count: usize,
}

impl AllocationResultFnPtr {
    #[inline]
    pub unsafe fn new(__ptr: Ptr<Option<unsafe extern "C" fn(*mut Isolate)>>, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl<T: Copy> NewWithPtr<T> for __allocation_result<Ptr<T>> {
    #[inline(always)]
    unsafe fn new(__ptr: Ptr<T>, __count: usize) -> Self { __allocation_result::<Ptr<T>>::new(__ptr, __count) }
}

rt::forward!(AllocationResultFnPtr as NewWithPtr<Option<unsafe extern "C" fn(*mut Isolate)>>: new(__ptr: Ptr<Option<unsafe extern "C" fn(*mut Isolate)>>, __count: usize) -> Self = Self::new);

pub trait NewWithPtr<T>: Sized {
    unsafe fn new(__ptr: Ptr<T>, __count: usize) -> Self;
}

#[inline]
pub unsafe fn __allocate_at_least_mut<T: Copy, U: Copy>(__alloc: Ptr<allocator<T>>, __n: usize) -> U
where
    U: NewWithPtr<T>,
    allocator<T>: Allocate<T>,
{
    <U as NewWithPtr<T>>::new(<allocator<T> as Allocate<T>>::allocate(&__alloc, __n), __n)
}

pub trait Allocate<_Tp>: Sized {
    unsafe fn allocate(&self, __n: usize) -> Ptr<_Tp>;
}

impl<U: Copy, T: Copy> AllocateAtLeast<U, allocator_traits<allocator<T>>> for Ptr<allocator<T>>
where
    U: NewWithPtr<T>,
    allocator<T>: Allocate<T>,
{
    #[inline(always)]
    unsafe fn __allocate_at_least(__alloc: Self, __n: usize) -> U { __allocate_at_least_mut::<T, U>(__alloc, __n) }
}

impl<_Alloc: Copy, T: Copy> __allocation_guard<_Alloc, T> {
    #[inline]
    pub unsafe fn construct(&self, __alloc: _Alloc, __n: usize)
    where
        allocator_traits<_Alloc>: container_memory::Allocate<_Alloc, T>,
    {
        self.m().__n = __n;
        self.m().__ptr =
            <allocator_traits<_Alloc> as container_memory::Allocate<_Alloc, T>>::allocate(self.__alloc.p(), self.__n);
    }

    #[inline]
    pub unsafe fn construct_2(&self, __alloc: _Alloc, __n: usize)
    where
        allocator_traits<_Alloc>: container_memory::Allocate<_Alloc, T>,
    {
        self.m().__alloc = __alloc;
        self.m().__n = __n;
        self.m().__ptr =
            <allocator_traits<_Alloc> as container_memory::Allocate<_Alloc, T>>::allocate(self.__alloc.p(), self.__n);
    }
}

pub type AllocatorFnPair = allocator<PairFn<Option<unsafe extern "C" fn(*mut rt::c_void, usize, usize) -> usize>>>;

impl allocator<Option<unsafe extern "C" fn(*mut Isolate)>> {
    #[inline]
    pub unsafe fn allocate_fn(&self, __n: usize) -> Ptr<Option<unsafe extern "C" fn(*mut Isolate)>> {
        if __n > allocator_traits::<allocator<Option<unsafe extern "C" fn(*mut Isolate)>>>::max_size_fn(*self) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_fn(__n, align_of::<Option<unsafe extern "C" fn(*mut Isolate)>>())
    }

    #[inline]
    pub unsafe fn deallocate_fn(&self, __p: Ptr<Option<unsafe extern "C" fn(*mut Isolate)>>, __n: usize) {
        __libcpp_deallocate_fn(__p, __n, align_of::<Option<unsafe extern "C" fn(*mut Isolate)>>());
    }
}

rt::forward!(allocator<ChunkSourceChunk> as Allocate<ChunkSourceChunk>: allocate(&self, __n: usize) -> Ptr<ChunkSourceChunk> = Self::allocate);

impl<T: Copy> Allocate<DecodedLocalEntry<T>> for allocator<DecodedLocalEntry<T>> {
    #[inline(always)]
    unsafe fn allocate(&self, __n: usize) -> Ptr<DecodedLocalEntry<T>> {
        allocator::<DecodedLocalEntry<T>>::allocate(self, __n)
    }
}

rt::forward!(allocator<FastIterateArrayEntry> as Allocate<FastIterateArrayEntry>: allocate(&self, __n: usize) -> Ptr<FastIterateArrayEntry> = Self::allocate);

impl<T: Copy> Allocate<RehashEntry<T>> for allocator<RehashEntry<T>> {
    #[inline(always)]
    unsafe fn allocate(&self, __n: usize) -> Ptr<RehashEntry<T>> { allocator::<RehashEntry<T>>::allocate(self, __n) }
}

rt::forward!(allocator<MakeReschedulableLoopHeader> as Allocate<MakeReschedulableLoopHeader>: allocate(&self, __n: usize) -> Ptr<MakeReschedulableLoopHeader> = Self::allocate);

rt::forward!(allocator<PhiMaps> as Allocate<PhiMaps>: allocate(&self, __n: usize) -> Ptr<PhiMaps> = Self::allocate);

rt::forward!(allocator<LogOutstandingCodesForIsolateScriptData> as Allocate<LogOutstandingCodesForIsolateScriptData>: allocate(&self, __n: usize) -> Ptr<LogOutstandingCodesForIsolateScriptData> = Self::allocate);

impl<T: Copy> Allocate<Ptr<T>> for allocator<Ptr<T>> {
    #[inline(always)]
    unsafe fn allocate(&self, __n: usize) -> Ptr<Ptr<T>> { allocator::<Ptr<T>>::allocate(self, __n) }
}

rt::forward!(allocator<FormatterState> as Allocate<FormatterState>: allocate(&self, __n: usize) -> Ptr<FormatterState> = Self::allocate);

rt::forward!(allocator<StackTraceDebugDetails> as Allocate<StackTraceDebugDetails>: allocate(&self, __n: usize) -> Ptr<StackTraceDebugDetails> = Self::allocate);

rt::forward!(allocator<SourceLocation> as Allocate<SourceLocation>: allocate(&self, __n: usize) -> Ptr<SourceLocation> = Self::allocate);

impl<const N: usize, T: Copy> Allocate<AlignedType<N, T>> for allocator<AlignedType<N, T>> {
    #[inline(always)]
    unsafe fn allocate(&self, __n: usize) -> Ptr<AlignedType<N, T>> {
        allocator::<AlignedType<N, T>>::allocate(self, __n)
    }
}

rt::forward!(allocator<AlignedType4> as Allocate<AlignedType4>: allocate(&self, __n: usize) -> Ptr<AlignedType4> = Self::allocate);

rt::forward!(allocator<Payload> as Allocate<Payload>: allocate(&self, __n: usize) -> Ptr<Payload> = Self::allocate);

rt::forward!(allocator<FormatArgImpl> as Allocate<FormatArgImpl>: allocate(&self, __n: usize) -> Ptr<FormatArgImpl> = Self::allocate);

rt::forward!(allocator<bool> as Allocate<bool>: allocate(&self, __n: usize) -> Ptr<bool> = Self::allocate);

impl Allocate<u16> for allocator<u16> {
    #[inline(always)]
    unsafe fn allocate(&self, __n: usize) -> Ptr<u16> { allocator::<u16>::allocate(self, __n) }
}

impl Allocate<i8> for allocator<i8> {
    #[inline(always)]
    unsafe fn allocate(&self, __n: usize) -> Ptr<i8> { allocator::<i8>::allocate(self, __n) }
}

rt::forward!(allocator<ObjectStatsEntry> as Allocate<ObjectStatsEntry>: allocate(&self, __n: usize) -> Ptr<ObjectStatsEntry> = Self::allocate);

rt::forward!(allocator<PageStatistics> as Allocate<PageStatistics>: allocate(&self, __n: usize) -> Ptr<PageStatistics> = Self::allocate);

rt::forward!(allocator<SpaceStatistics> as Allocate<SpaceStatistics>: allocate(&self, __n: usize) -> Ptr<SpaceStatistics> = Self::allocate);

rt::forward!(allocator<SweptPageState> as Allocate<SweptPageState>: allocate(&self, __n: usize) -> Ptr<SweptPageState> = Self::allocate);

rt::forward!(allocator<SweepingState> as Allocate<SweepingState>: allocate(&self, __n: usize) -> Ptr<SweepingState> = Self::allocate);

impl<T: Copy, U: Copy> Allocate<BasicPersistent<T, U>> for allocator<BasicPersistent<T, U>> {
    #[inline(always)]
    unsafe fn allocate(&self, __n: usize) -> Ptr<BasicPersistent<T, U>> {
        allocator::<BasicPersistent<T, U>>::allocate(self, __n)
    }
}

rt::forward!(allocator<FreeListBlock> as Allocate<FreeListBlock>: allocate(&self, __n: usize) -> Ptr<FreeListBlock> = Self::allocate);

rt::forward!(allocator<PreFinalizer> as Allocate<PreFinalizer>: allocate(&self, __n: usize) -> Ptr<PreFinalizer> = Self::allocate);

rt::forward!(allocator<f64> as Allocate<f64>: allocate(&self, __n: usize) -> Ptr<f64> = Self::allocate);

rt::forward!(allocator<f32> as Allocate<f32>: allocate(&self, __n: usize) -> Ptr<f32> = Self::allocate);

impl Allocate<usize> for allocator<usize> {
    #[inline(always)]
    unsafe fn allocate(&self, __n: usize) -> Ptr<usize> { allocator::<usize>::allocate(self, __n) }
}

rt::forward!(allocator<WorklistLocal<TaggedHeapObject, 64>> as Allocate<WorklistLocal<TaggedHeapObject, 64>>: allocate(&self, __n: usize) -> Ptr<WorklistLocal<TaggedHeapObject, 64>> = Self::allocate);

rt::forward!(allocator<Locale> as Allocate<Locale>: allocate(&self, __n: usize) -> Ptr<Locale> = Self::allocate);

rt::forward!(allocator<MeasureUnit> as Allocate<MeasureUnit>: allocate(&self, __n: usize) -> Ptr<MeasureUnit> = Self::allocate);

rt::forward!(allocator<UnicodeString> as Allocate<UnicodeString>: allocate(&self, __n: usize) -> Ptr<UnicodeString> = Self::allocate);

impl Allocate<i32> for allocator<i32> {
    #[inline(always)]
    unsafe fn allocate(&self, __n: usize) -> Ptr<i32> { allocator::<i32>::allocate(self, __n) }
}

rt::forward!(allocator<isize> as Allocate<isize>: allocate(&self, __n: usize) -> Ptr<isize> = Self::allocate);

impl Allocate<u8> for allocator<u8> {
    #[inline(always)]
    unsafe fn allocate(&self, __n: usize) -> Ptr<u8> { allocator::<u8>::allocate(self, __n) }
}

rt::forward!(allocator<i16> as Allocate<i16>: allocate(&self, __n: usize) -> Ptr<i16> = Self::allocate);

impl<T: Copy> Allocate<__forward_list_node<T>> for allocator<__forward_list_node<T>> {
    #[inline(always)]
    unsafe fn allocate(&self, __n: usize) -> Ptr<__forward_list_node<T>> {
        allocator::<__forward_list_node<T>>::allocate(self, __n)
    }
}

impl<T: Copy, U: Copy> Allocate<__hash_node<T, U>> for allocator<__hash_node<T, U>> {
    #[inline(always)]
    unsafe fn allocate(&self, __n: usize) -> Ptr<__hash_node<T, U>> {
        allocator::<__hash_node<T, U>>::allocate(self, __n)
    }
}

impl<T: Copy> Allocate<__list_node<T>> for allocator<__list_node<T>> {
    #[inline(always)]
    unsafe fn allocate(&self, __n: usize) -> Ptr<__list_node<T>> { allocator::<__list_node<T>>::allocate(self, __n) }
}

impl<T: Copy>
    Allocate<
        __map_const_iterator<
            __tree_const_iterator<
                __value_type<crate::lib::string::string, T>,
                Ptr<__tree_node<__value_type<crate::lib::string::string, T>, pair<crate::lib::string::string, T>>>,
            >,
        >,
    >
    for allocator<
        __map_const_iterator<
            __tree_const_iterator<
                __value_type<crate::lib::string::string, T>,
                Ptr<__tree_node<__value_type<crate::lib::string::string, T>, pair<crate::lib::string::string, T>>>,
            >,
        >,
    >
{
    #[inline(always)]
    unsafe fn allocate(
        &self,
        __n: usize,
    ) -> Ptr<
        __map_const_iterator<
            __tree_const_iterator<
                __value_type<crate::lib::string::string, T>,
                Ptr<__tree_node<__value_type<crate::lib::string::string, T>, pair<crate::lib::string::string, T>>>,
            >,
        >,
    > {
        allocator::<
            __map_const_iterator<
                __tree_const_iterator<
                    __value_type<crate::lib::string::string, T>,
                    Ptr<__tree_node<__value_type<crate::lib::string::string, T>, pair<crate::lib::string::string, T>>>,
                >,
            >,
        >::allocate(self, __n)
    }
}

impl<T: Copy> Allocate<__shared_ptr_emplace<T>> for allocator<__shared_ptr_emplace<T>> {
    #[inline(always)]
    unsafe fn allocate(&self, __n: usize) -> Ptr<__shared_ptr_emplace<T>> {
        allocator::<__shared_ptr_emplace<T>>::allocate(self, __n)
    }
}

rt::forward!(allocator<__state> as Allocate<__state>: allocate(&self, __n: usize) -> Ptr<__state> = Self::allocate);

impl<T: Copy, U: Copy> Allocate<__tree_node_2<T, U>> for allocator<__tree_node_2<T, U>> {
    #[inline(always)]
    unsafe fn allocate(&self, __n: usize) -> Ptr<__tree_node_2<T, U>> {
        allocator::<__tree_node_2<T, U>>::allocate(self, __n)
    }
}

impl<T: Copy, U: Copy> Allocate<__tree_node<T, U>> for allocator<__tree_node<T, U>> {
    #[inline(always)]
    unsafe fn allocate(&self, __n: usize) -> Ptr<__tree_node<T, U>> {
        allocator::<__tree_node<T, U>>::allocate(self, __n)
    }
}

impl<T: Copy, const N: usize> Allocate<array<T, N>> for allocator<array<T, N>> {
    #[inline(always)]
    unsafe fn allocate(&self, __n: usize) -> Ptr<array<T, N>> { allocator::<array<T, N>>::allocate(self, __n) }
}

impl<T: Copy> Allocate<sub_match<T>> for allocator<sub_match<T>> {
    #[inline(always)]
    unsafe fn allocate(&self, __n: usize) -> Ptr<sub_match<T>> { allocator::<sub_match<T>>::allocate(self, __n) }
}

impl<T: Copy> Allocate<list<T, allocator<T>>> for allocator<list<T, allocator<T>>> {
    #[inline(always)]
    unsafe fn allocate(&self, __n: usize) -> Ptr<list<T, allocator<T>>> {
        allocator::<list<T, allocator<T>>>::allocate(self, __n)
    }
}

rt::forward!(allocator<MapI32I32Allocator> as Allocate<MapI32I32Allocator>: allocate(&self, __n: usize) -> Ptr<MapI32I32Allocator> = Self::allocate);

rt::forward!(allocator<optional_2<i32>> as Allocate<optional_2<i32>>: allocate(&self, __n: usize) -> Ptr<optional_2<i32>> = Self::allocate);

impl<T: Copy, U: Copy> Allocate<pair<T, U>> for allocator<pair<T, U>> {
    #[inline(always)]
    unsafe fn allocate(&self, __n: usize) -> Ptr<pair<T, U>> { allocator::<pair<T, U>>::allocate(self, __n) }
}

impl<T: Copy> Allocate<PairFn<Option<T>>> for allocator<PairFn<Option<T>>> {
    #[inline(always)]
    unsafe fn allocate(&self, __n: usize) -> Ptr<PairFn<Option<T>>> {
        allocator::<PairFn<Option<T>>>::allocate(self, __n)
    }
}

impl<T: Copy> Allocate<shared_ptr<T>> for allocator<shared_ptr<T>> {
    #[inline(always)]
    unsafe fn allocate(&self, __n: usize) -> Ptr<shared_ptr<T>> { allocator::<shared_ptr<T>>::allocate(self, __n) }
}

rt::forward!(allocator<span<i8>> as Allocate<span<i8>>: allocate(&self, __n: usize) -> Ptr<span<i8>> = Self::allocate);

rt::forward!(allocator<crate::lib::string::string> as Allocate<crate::lib::string::string>: allocate(&self, __n: usize) -> Ptr<crate::lib::string::string> = Self::allocate);

rt::forward!(allocator<string_view> as Allocate<string_view>: allocate(&self, __n: usize) -> Ptr<string_view> = Self::allocate);

rt::forward!(allocator<thread> as Allocate<thread>: allocate(&self, __n: usize) -> Ptr<thread> = Self::allocate);

rt::forward!(allocator<tuple_3<Ptr<i8>>> as Allocate<tuple_3<Ptr<i8>>>: allocate(&self, __n: usize) -> Ptr<tuple_3<Ptr<i8>>> = Self::allocate);

impl<T: Copy, U: Copy, V: Copy> Allocate<tuple<T, U, V>> for allocator<tuple<T, U, V>> {
    #[inline(always)]
    unsafe fn allocate(&self, __n: usize) -> Ptr<tuple<T, U, V>> { allocator::<tuple<T, U, V>>::allocate(self, __n) }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> Allocate<tuple_4<T, U, V, W>> for allocator<tuple_4<T, U, V, W>> {
    #[inline(always)]
    unsafe fn allocate(&self, __n: usize) -> Ptr<tuple_4<T, U, V, W>> {
        allocator::<tuple_4<T, U, V, W>>::allocate(self, __n)
    }
}

rt::forward!(allocator<tuple_13<ElementOfImplCorpusType, u8, bool>> as Allocate<tuple_13<ElementOfImplCorpusType, u8, bool>>: allocate(&self, __n: usize) -> Ptr<tuple_13<ElementOfImplCorpusType, u8, bool>> = Self::allocate);

rt::forward!(allocator<tuple_1_3> as Allocate<tuple_1_3>: allocate(&self, __n: usize) -> Ptr<tuple_1_3> = Self::allocate);

rt::forward!(allocator<tuple_1_2> as Allocate<tuple_1_2>: allocate(&self, __n: usize) -> Ptr<tuple_1_2> = Self::allocate);

rt::forward!(allocator<TupleArray<array<i32, 4>>> as Allocate<TupleArray<array<i32, 4>>>: allocate(&self, __n: usize) -> Ptr<TupleArray<array<i32, 4>>> = Self::allocate);

impl<T: Copy> Allocate<TupleList<list<T, allocator<T>>>> for allocator<TupleList<list<T, allocator<T>>>> {
    #[inline(always)]
    unsafe fn allocate(&self, __n: usize) -> Ptr<TupleList<list<T, allocator<T>>>> {
        allocator::<TupleList<list<T, allocator<T>>>>::allocate(self, __n)
    }
}

impl<T: Copy> Allocate<TupleListList<list<T, allocator<T>>>> for allocator<TupleListList<list<T, allocator<T>>>> {
    #[inline(always)]
    unsafe fn allocate(&self, __n: usize) -> Ptr<TupleListList<list<T, allocator<T>>>> {
        allocator::<TupleListList<list<T, allocator<T>>>>::allocate(self, __n)
    }
}

impl<T: Copy> Allocate<TupleTuple<T>> for allocator<TupleTuple<T>> {
    #[inline(always)]
    unsafe fn allocate(&self, __n: usize) -> Ptr<TupleTuple<T>> { allocator::<TupleTuple<T>>::allocate(self, __n) }
}

rt::forward!(allocator<tuple_1_4> as Allocate<tuple_1_4>: allocate(&self, __n: usize) -> Ptr<tuple_1_4> = Self::allocate);

rt::forward!(allocator<tuple_2<Ptr<flags_impl::Flag>, Ptr<flags_impl::Flag>>> as Allocate<tuple_2<Ptr<flags_impl::Flag>, Ptr<flags_impl::Flag>>>: allocate(&self, __n: usize) -> Ptr<tuple_2<Ptr<flags_impl::Flag>, Ptr<flags_impl::Flag>>> = Self::allocate);

impl<T: Copy> Allocate<unique_ptr<T, default_delete<T>>> for allocator<unique_ptr<T, default_delete<T>>> {
    #[inline(always)]
    unsafe fn allocate(&self, __n: usize) -> Ptr<unique_ptr<T, default_delete<T>>> {
        allocator::<unique_ptr<T, default_delete<T>>>::allocate(self, __n)
    }
}

impl<T: Copy> Allocate<UniquePtrArray<DefaultDeleteArray<[T; 0]>, T>>
    for allocator<UniquePtrArray<DefaultDeleteArray<[T; 0]>, T>>
{
    #[inline(always)]
    unsafe fn allocate(&self, __n: usize) -> Ptr<UniquePtrArray<DefaultDeleteArray<[T; 0]>, T>> {
        allocator::<UniquePtrArray<DefaultDeleteArray<[T; 0]>, T>>::allocate(self, __n)
    }
}

rt::forward!(allocator<UnorderedMapMap> as Allocate<UnorderedMapMap>: allocate(&self, __n: usize) -> Ptr<UnorderedMapMap> = Self::allocate);

impl<T: Copy, U: Copy> Allocate<variant_3<T, U>> for allocator<variant_3<T, U>> {
    #[inline(always)]
    unsafe fn allocate(&self, __n: usize) -> Ptr<variant_3<T, U>> { allocator::<variant_3<T, U>>::allocate(self, __n) }
}

impl<T: Copy> Allocate<vector<T, allocator<T>>> for allocator<vector<T, allocator<T>>> {
    #[inline(always)]
    unsafe fn allocate(&self, __n: usize) -> Ptr<vector<T, allocator<T>>> {
        allocator::<vector<T, allocator<T>>>::allocate(self, __n)
    }
}

rt::forward!(allocator<weak_ptr<NativeModule>> as Allocate<weak_ptr<NativeModule>>: allocate(&self, __n: usize) -> Ptr<weak_ptr<NativeModule>> = Self::allocate);

rt::forward!(allocator<TestProperty> as Allocate<TestProperty>: allocate(&self, __n: usize) -> Ptr<TestProperty> = Self::allocate);

impl Allocate<u32> for allocator<u32> {
    #[inline(always)]
    unsafe fn allocate(&self, __n: usize) -> Ptr<u32> { allocator::<u32>::allocate(self, __n) }
}

rt::forward!(allocator<AllocationProfileAllocation> as Allocate<AllocationProfileAllocation>: allocate(&self, __n: usize) -> Ptr<AllocationProfileAllocation> = Self::allocate);

rt::forward!(allocator<AllocationProfileNode> as Allocate<AllocationProfileNode>: allocate(&self, __n: usize) -> Ptr<AllocationProfileNode> = Self::allocate);

rt::forward!(allocator<AllocationProfileSample> as Allocate<AllocationProfileSample>: allocate(&self, __n: usize) -> Ptr<AllocationProfileSample> = Self::allocate);

rt::forward!(allocator<CompiledWasmModule> as Allocate<CompiledWasmModule>: allocate(&self, __n: usize) -> Ptr<CompiledWasmModule> = Self::allocate);

rt::forward!(allocator<CpuProfileDeoptFrame> as Allocate<CpuProfileDeoptFrame>: allocate(&self, __n: usize) -> Ptr<CpuProfileDeoptFrame> = Self::allocate);

rt::forward!(allocator<CpuProfileDeoptInfo> as Allocate<CpuProfileDeoptInfo>: allocate(&self, __n: usize) -> Ptr<CpuProfileDeoptInfo> = Self::allocate);

rt::forward!(allocator<LineTick> as Allocate<LineTick>: allocate(&self, __n: usize) -> Ptr<LineTick> = Self::allocate);

impl<T: Copy> Allocate<Global<T>> for allocator<Global<T>> {
    #[inline(always)]
    unsafe fn allocate(&self, __n: usize) -> Ptr<Global<T>> { allocator::<Global<T>>::allocate(self, __n) }
}

rt::forward!(allocator<HeapStatsUpdate> as Allocate<HeapStatsUpdate>: allocate(&self, __n: usize) -> Ptr<HeapStatsUpdate> = Self::allocate);

rt::forward!(allocator<UseCounterFeature> as Allocate<UseCounterFeature>: allocate(&self, __n: usize) -> Ptr<UseCounterFeature> = Self::allocate);

rt::forward!(allocator<line_info_t> as Allocate<line_info_t>: allocate(&self, __n: usize) -> Ptr<line_info_t> = Self::allocate);

impl<T: Copy> Allocate<Local<T>> for allocator<Local<T>> {
    #[inline(always)]
    unsafe fn allocate(&self, __n: usize) -> Ptr<Local<T>> { allocator::<Local<T>>::allocate(self, __n) }
}

rt::forward!(allocator<MemoryRange> as Allocate<MemoryRange>: allocate(&self, __n: usize) -> Ptr<MemoryRange> = Self::allocate);

rt::forward!(allocator<FlexibleExternalSourceStreamChunk> as Allocate<FlexibleExternalSourceStreamChunk>: allocate(&self, __n: usize) -> Ptr<FlexibleExternalSourceStreamChunk> = Self::allocate);

rt::forward!(allocator<StartupData> as Allocate<StartupData>: allocate(&self, __n: usize) -> Ptr<StartupData> = Self::allocate);

rt::forward!(allocator<AddressRegion> as Allocate<AddressRegion>: allocate(&self, __n: usize) -> Ptr<AddressRegion> = Self::allocate);

rt::forward!(allocator<DiscriminatedUnionExternalReferenceKind> as Allocate<DiscriminatedUnionExternalReferenceKind>: allocate(&self, __n: usize) -> Ptr<DiscriminatedUnionExternalReferenceKind> = Self::allocate);

rt::forward!(allocator<MemoryRegion> as Allocate<MemoryRegion>: allocate(&self, __n: usize) -> Ptr<MemoryRegion> = Self::allocate);

rt::forward!(allocator<SharedLibraryAddress> as Allocate<SharedLibraryAddress>: allocate(&self, __n: usize) -> Ptr<SharedLibraryAddress> = Self::allocate);

rt::forward!(allocator<SmallVector<OpIndex, 2>> as Allocate<SmallVector<OpIndex, 2>>: allocate(&self, __n: usize) -> Ptr<SmallVector<OpIndex, 2>> = Self::allocate);

impl<T: Copy, U: Copy> Allocate<StrongAlias<T, U>> for allocator<StrongAlias<T, U>> {
    #[inline(always)]
    unsafe fn allocate(&self, __n: usize) -> Ptr<StrongAlias<T, U>> {
        allocator::<StrongAlias<T, U>>::allocate(self, __n)
    }
}

rt::forward!(allocator<ThreadId> as Allocate<ThreadId>: allocate(&self, __n: usize) -> Ptr<ThreadId> = Self::allocate);

rt::forward!(allocator<UniqueArray<i8>> as Allocate<UniqueArray<i8>>: allocate(&self, __n: usize) -> Ptr<UniqueArray<i8>> = Self::allocate);

impl<T: Copy> Allocate<Vector<T>> for allocator<Vector<T>> {
    #[inline(always)]
    unsafe fn allocate(&self, __n: usize) -> Ptr<Vector<T>> { allocator::<Vector<T>>::allocate(self, __n) }
}

rt::forward!(allocator<BreakLocation> as Allocate<BreakLocation>: allocate(&self, __n: usize) -> Ptr<BreakLocation> = Self::allocate);

rt::forward!(allocator<WasmScriptDebugSymbols> as Allocate<WasmScriptDebugSymbols>: allocate(&self, __n: usize) -> Ptr<WasmScriptDebugSymbols> = Self::allocate);

rt::forward!(allocator<Part> as Allocate<Part>: allocate(&self, __n: usize) -> Ptr<Part> = Self::allocate);

rt::forward!(allocator<PatternData> as Allocate<PatternData>: allocate(&self, __n: usize) -> Ptr<PatternData> = Self::allocate);

rt::forward!(allocator<PatternItem> as Allocate<PatternItem>: allocate(&self, __n: usize) -> Ptr<PatternItem> = Self::allocate);

rt::forward!(allocator<PatternMap> as Allocate<PatternMap>: allocate(&self, __n: usize) -> Ptr<PatternMap> = Self::allocate);

rt::forward!(allocator<SharedFunctionInfoAndCount> as Allocate<SharedFunctionInfoAndCount>: allocate(&self, __n: usize) -> Ptr<SharedFunctionInfoAndCount> = Self::allocate);

rt::forward!(allocator<AllocationObserverCounter> as Allocate<AllocationObserverCounter>: allocate(&self, __n: usize) -> Ptr<AllocationObserverCounter> = Self::allocate);

rt::forward!(allocator<NewCompiledDataForCachedSfi> as Allocate<NewCompiledDataForCachedSfi>: allocate(&self, __n: usize) -> Ptr<NewCompiledDataForCachedSfi> = Self::allocate);

rt::forward!(allocator<debug::BreakLocation> as Allocate<debug::BreakLocation>: allocate(&self, __n: usize) -> Ptr<debug::BreakLocation> = Self::allocate);

rt::forward!(allocator<BuiltinDensitySlot> as Allocate<BuiltinDensitySlot>: allocate(&self, __n: usize) -> Ptr<BuiltinDensitySlot> = Self::allocate);

impl<T: Copy> Allocate<ChunkedStreamChunk<T>> for allocator<ChunkedStreamChunk<T>> {
    #[inline(always)]
    unsafe fn allocate(&self, __n: usize) -> Ptr<ChunkedStreamChunk<T>> {
        allocator::<ChunkedStreamChunk<T>>::allocate(self, __n)
    }
}

rt::forward!(allocator<CodeCommentEntry> as Allocate<CodeCommentEntry>: allocate(&self, __n: usize) -> Ptr<CodeCommentEntry> = Self::allocate);

rt::forward!(allocator<CodeEntryAndPosition> as Allocate<CodeEntryAndPosition>: allocate(&self, __n: usize) -> Ptr<CodeEntryAndPosition> = Self::allocate);

rt::forward!(allocator<ReplacementPart> as Allocate<ReplacementPart>: allocate(&self, __n: usize) -> Ptr<ReplacementPart> = Self::allocate);

rt::forward!(allocator<ContextWorklistPair> as Allocate<ContextWorklistPair>: allocate(&self, __n: usize) -> Ptr<ContextWorklistPair> = Self::allocate);

rt::forward!(allocator<ContinuationRecord> as Allocate<ContinuationRecord>: allocate(&self, __n: usize) -> Ptr<ContinuationRecord> = Self::allocate);

rt::forward!(allocator<CoverageBlock> as Allocate<CoverageBlock>: allocate(&self, __n: usize) -> Ptr<CoverageBlock> = Self::allocate);

rt::forward!(allocator<CoverageFunction> as Allocate<CoverageFunction>: allocate(&self, __n: usize) -> Ptr<CoverageFunction> = Self::allocate);

rt::forward!(allocator<CoverageScript> as Allocate<CoverageScript>: allocate(&self, __n: usize) -> Ptr<CoverageScript> = Self::allocate);

rt::forward!(allocator<CpuProfileSampleInfo> as Allocate<CpuProfileSampleInfo>: allocate(&self, __n: usize) -> Ptr<CpuProfileSampleInfo> = Self::allocate);

rt::forward!(allocator<ContextChainElement> as Allocate<ContextChainElement>: allocate(&self, __n: usize) -> Ptr<ContextChainElement> = Self::allocate);

rt::forward!(allocator<DeferredFinalizationJobData> as Allocate<DeferredFinalizationJobData>: allocate(&self, __n: usize) -> Ptr<DeferredFinalizationJobData> = Self::allocate);

rt::forward!(allocator<DeoptimizationLiteral> as Allocate<DeoptimizationLiteral>: allocate(&self, __n: usize) -> Ptr<DeoptimizationLiteral> = Self::allocate);

rt::forward!(allocator<ValueToMaterialize> as Allocate<ValueToMaterialize>: allocate(&self, __n: usize) -> Ptr<ValueToMaterialize> = Self::allocate);

impl<T: Copy> Allocate<UnresolvedForwardRef<T>> for allocator<UnresolvedForwardRef<T>> {
    #[inline(always)]
    unsafe fn allocate(&self, __n: usize) -> Ptr<UnresolvedForwardRef<T>> {
        allocator::<UnresolvedForwardRef<T>>::allocate(self, __n)
    }
}

impl<T: Copy, U: Copy> Allocate<DirectHandleUnchecked<T, U>> for allocator<DirectHandleUnchecked<T, U>> {
    #[inline(always)]
    unsafe fn allocate(&self, __n: usize) -> Ptr<DirectHandleUnchecked<T, U>> {
        allocator::<DirectHandleUnchecked<T, U>>::allocate(self, __n)
    }
}

rt::forward!(allocator<ElementsKind> as Allocate<ElementsKind>: allocate(&self, __n: usize) -> Ptr<ElementsKind> = Self::allocate);

rt::forward!(allocator<BuiltinLookupEntry> as Allocate<BuiltinLookupEntry>: allocate(&self, __n: usize) -> Ptr<BuiltinLookupEntry> = Self::allocate);

rt::forward!(allocator<LayoutDescription> as Allocate<LayoutDescription>: allocate(&self, __n: usize) -> Ptr<LayoutDescription> = Self::allocate);

rt::forward!(allocator<EmbedderGraphImplEdge> as Allocate<EmbedderGraphImplEdge>: allocate(&self, __n: usize) -> Ptr<EmbedderGraphImplEdge> = Self::allocate);

rt::forward!(allocator<EntrySourceLocation> as Allocate<EntrySourceLocation>: allocate(&self, __n: usize) -> Ptr<EntrySourceLocation> = Self::allocate);

rt::forward!(allocator<ExternalPointerSlot> as Allocate<ExternalPointerSlot>: allocate(&self, __n: usize) -> Ptr<ExternalPointerSlot> = Self::allocate);

rt::forward!(allocator<FinalizeUnoptimizedCompilationData> as Allocate<FinalizeUnoptimizedCompilationData>: allocate(&self, __n: usize) -> Ptr<FinalizeUnoptimizedCompilationData> = Self::allocate);

rt::forward!(allocator<flags_impl::Flag> as Allocate<flags_impl::Flag>: allocate(&self, __n: usize) -> Ptr<flags_impl::Flag> = Self::allocate);

rt::forward!(allocator<FrameSummary> as Allocate<FrameSummary>: allocate(&self, __n: usize) -> Ptr<FrameSummary> = Self::allocate);

rt::forward!(allocator<FreeVariablesReference> as Allocate<FreeVariablesReference>: allocate(&self, __n: usize) -> Ptr<FreeVariablesReference> = Self::allocate);

rt::forward!(allocator<FuncNameInferrerName> as Allocate<FuncNameInferrerName>: allocate(&self, __n: usize) -> Ptr<FuncNameInferrerName> = Self::allocate);

rt::forward!(allocator<FunctionScoutFunction> as Allocate<FunctionScoutFunction>: allocate(&self, __n: usize) -> Ptr<FunctionScoutFunction> = Self::allocate);

rt::forward!(allocator<GCCallbacksCallbackData> as Allocate<GCCallbacksCallbackData>: allocate(&self, __n: usize) -> Ptr<GCCallbacksCallbackData> = Self::allocate);

rt::forward!(allocator<GCCallbacksInSafepointCallbackData> as Allocate<GCCallbacksInSafepointCallbackData>: allocate(&self, __n: usize) -> Ptr<GCCallbacksInSafepointCallbackData> = Self::allocate);

rt::forward!(allocator<PendingPhantomCallback> as Allocate<PendingPhantomCallback>: allocate(&self, __n: usize) -> Ptr<PendingPhantomCallback> = Self::allocate);

impl<T: Copy> Allocate<Handle_2<T>> for allocator<Handle_2<T>> {
    #[inline(always)]
    unsafe fn allocate(&self, __n: usize) -> Ptr<Handle_2<T>> { allocator::<Handle_2<T>>::allocate(self, __n) }
}

impl<T: Copy> Allocate<Handle<T>> for allocator<Handle<T>> {
    #[inline(always)]
    unsafe fn allocate(&self, __n: usize) -> Ptr<Handle<T>> { allocator::<Handle<T>>::allocate(self, __n) }
}

rt::forward!(allocator<HeapEntry> as Allocate<HeapEntry>: allocate(&self, __n: usize) -> Ptr<HeapEntry> = Self::allocate);

rt::forward!(allocator<HeapGraphEdge> as Allocate<HeapGraphEdge>: allocate(&self, __n: usize) -> Ptr<HeapGraphEdge> = Self::allocate);

rt::forward!(allocator<HeapObjectReferenceType> as Allocate<HeapObjectReferenceType>: allocate(&self, __n: usize) -> Ptr<HeapObjectReferenceType> = Self::allocate);

rt::forward!(allocator<EntryInfo> as Allocate<EntryInfo>: allocate(&self, __n: usize) -> Ptr<EntryInfo> = Self::allocate);

rt::forward!(allocator<TimeInterval> as Allocate<TimeInterval>: allocate(&self, __n: usize) -> Ptr<TimeInterval> = Self::allocate);

rt::forward!(allocator<ICInfo> as Allocate<ICInfo>: allocate(&self, __n: usize) -> Ptr<ICInfo> = Self::allocate);

rt::forward!(allocator<IsCompiledScope> as Allocate<IsCompiledScope>: allocate(&self, __n: usize) -> Ptr<IsCompiledScope> = Self::allocate);

impl<T: Copy> Allocate<JsonContinuation<T>> for allocator<JsonContinuation<T>> {
    #[inline(always)]
    unsafe fn allocate(&self, __n: usize) -> Ptr<JsonContinuation<T>> {
        allocator::<JsonContinuation<T>>::allocate(self, __n)
    }
}

rt::forward!(allocator<JsonProperty> as Allocate<JsonProperty>: allocate(&self, __n: usize) -> Ptr<JsonProperty> = Self::allocate);

rt::forward!(allocator<JumpInfo> as Allocate<JumpInfo>: allocate(&self, __n: usize) -> Ptr<JumpInfo> = Self::allocate);

rt::forward!(allocator<JumpTableInfoEntry> as Allocate<JumpTableInfoEntry>: allocate(&self, __n: usize) -> Ptr<JumpTableInfoEntry> = Self::allocate);

impl<T: Copy> Allocate<LocalUnchecked<T>> for allocator<LocalUnchecked<T>> {
    #[inline(always)]
    unsafe fn allocate(&self, __n: usize) -> Ptr<LocalUnchecked<T>> {
        allocator::<LocalUnchecked<T>>::allocate(self, __n)
    }
}

rt::forward!(allocator<MachineRepresentation> as Allocate<MachineRepresentation>: allocate(&self, __n: usize) -> Ptr<MachineRepresentation> = Self::allocate);

rt::forward!(allocator<MachineType> as Allocate<MachineType>: allocate(&self, __n: usize) -> Ptr<MachineType> = Self::allocate);

rt::forward!(allocator<PooledVirtualMemory> as Allocate<PooledVirtualMemory>: allocate(&self, __n: usize) -> Ptr<PooledVirtualMemory> = Self::allocate);

rt::forward!(allocator<NumberFormatSpan> as Allocate<NumberFormatSpan>: allocate(&self, __n: usize) -> Ptr<NumberFormatSpan> = Self::allocate);

rt::forward!(allocator<ObjectStatsObjectData> as Allocate<ObjectStatsObjectData>: allocate(&self, __n: usize) -> Ptr<ObjectStatsObjectData> = Self::allocate);

rt::forward!(allocator<InlinedFunctionHolder> as Allocate<InlinedFunctionHolder>: allocate(&self, __n: usize) -> Ptr<InlinedFunctionHolder> = Self::allocate);

impl<T: Copy, U: Copy> Allocate<DeclarationParsingResultDeclaration<T, U>>
    for allocator<DeclarationParsingResultDeclaration<T, U>>
{
    #[inline(always)]
    unsafe fn allocate(&self, __n: usize) -> Ptr<DeclarationParsingResultDeclaration<T, U>> {
        allocator::<DeclarationParsingResultDeclaration<T, U>>::allocate(self, __n)
    }
}

rt::forward!(allocator<PerClientSafepointData> as Allocate<PerClientSafepointData>: allocate(&self, __n: usize) -> Ptr<PerClientSafepointData> = Self::allocate);

rt::forward!(allocator<PinnedObjectEntry> as Allocate<PinnedObjectEntry>: allocate(&self, __n: usize) -> Ptr<PinnedObjectEntry> = Self::allocate);

rt::forward!(allocator<PooledPage> as Allocate<PooledPage>: allocate(&self, __n: usize) -> Ptr<PooledPage> = Self::allocate);

rt::forward!(allocator<Position> as Allocate<Position>: allocate(&self, __n: usize) -> Ptr<Position> = Self::allocate);

rt::forward!(allocator<PrivateMember> as Allocate<PrivateMember>: allocate(&self, __n: usize) -> Ptr<PrivateMember> = Self::allocate);

rt::forward!(allocator<PropertyDescriptor> as Allocate<PropertyDescriptor>: allocate(&self, __n: usize) -> Ptr<PropertyDescriptor> = Self::allocate);

rt::forward!(allocator<ExternalPointerRegistryEntry> as Allocate<ExternalPointerRegistryEntry>: allocate(&self, __n: usize) -> Ptr<ExternalPointerRegistryEntry> = Self::allocate);

rt::forward!(allocator<TrustedPointerRegistryEntry> as Allocate<TrustedPointerRegistryEntry>: allocate(&self, __n: usize) -> Ptr<TrustedPointerRegistryEntry> = Self::allocate);

impl<T: Copy, const N: usize> Allocate<SegmentedTableSegment<T, N>> for allocator<SegmentedTableSegment<T, N>> {
    #[inline(always)]
    unsafe fn allocate(&self, __n: usize) -> Ptr<SegmentedTableSegment<T, N>> {
        allocator::<SegmentedTableSegment<T, N>>::allocate(self, __n)
    }
}

rt::forward!(allocator<SegmentsIteratorStream> as Allocate<SegmentsIteratorStream>: allocate(&self, __n: usize) -> Ptr<SegmentsIteratorStream> = Self::allocate);

rt::forward!(allocator<SerializeEmbedderFieldsCallback> as Allocate<SerializeEmbedderFieldsCallback>: allocate(&self, __n: usize) -> Ptr<SerializeEmbedderFieldsCallback> = Self::allocate);

rt::forward!(allocator<BackrefLocation> as Allocate<BackrefLocation>: allocate(&self, __n: usize) -> Ptr<BackrefLocation> = Self::allocate);

rt::forward!(allocator<SerializableContext> as Allocate<SerializableContext>: allocate(&self, __n: usize) -> Ptr<SerializableContext> = Self::allocate);

rt::forward!(allocator<SourcePositionInfo> as Allocate<SourcePositionInfo>: allocate(&self, __n: usize) -> Ptr<SourcePositionInfo> = Self::allocate);

rt::forward!(allocator<SourcePositionTuple> as Allocate<SourcePositionTuple>: allocate(&self, __n: usize) -> Ptr<SourcePositionTuple> = Self::allocate);

rt::forward!(allocator<SourceScopeInfo> as Allocate<SourceScopeInfo>: allocate(&self, __n: usize) -> Ptr<SourceScopeInfo> = Self::allocate);

rt::forward!(allocator<SourceScopeUse> as Allocate<SourceScopeUse>: allocate(&self, __n: usize) -> Ptr<SourceScopeUse> = Self::allocate);

rt::forward!(allocator<ConcurrentMajorSweeper> as Allocate<ConcurrentMajorSweeper>: allocate(&self, __n: usize) -> Ptr<ConcurrentMajorSweeper> = Self::allocate);

rt::forward!(allocator<ConcurrentMinorSweeper> as Allocate<ConcurrentMinorSweeper>: allocate(&self, __n: usize) -> Ptr<ConcurrentMinorSweeper> = Self::allocate);

impl<T: Copy> Allocate<Tagged<T>> for allocator<Tagged<T>> {
    #[inline(always)]
    unsafe fn allocate(&self, __n: usize) -> Ptr<Tagged<T>> { allocator::<Tagged<T>>::allocate(self, __n) }
}

rt::forward!(allocator<TaggedHeapObject> as Allocate<TaggedHeapObject>: allocate(&self, __n: usize) -> Ptr<TaggedHeapObject> = Self::allocate);

rt::forward!(allocator<TaggedObject> as Allocate<TaggedObject>: allocate(&self, __n: usize) -> Ptr<TaggedObject> = Self::allocate);

rt::forward!(allocator<TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>> as Allocate<TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>>: allocate(&self, __n: usize) -> Ptr<TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>> = Self::allocate);

rt::forward!(allocator<TranslatedFrameIterator> as Allocate<TranslatedFrameIterator>: allocate(&self, __n: usize) -> Ptr<TranslatedFrameIterator> = Self::allocate);

rt::forward!(allocator<TranslatedFrame> as Allocate<TranslatedFrame>: allocate(&self, __n: usize) -> Ptr<TranslatedFrame> = Self::allocate);

rt::forward!(allocator<ObjectPosition> as Allocate<ObjectPosition>: allocate(&self, __n: usize) -> Ptr<ObjectPosition> = Self::allocate);

rt::forward!(allocator<TranslatedValue> as Allocate<TranslatedValue>: allocate(&self, __n: usize) -> Ptr<TranslatedValue> = Self::allocate);

rt::forward!(allocator<TypedSlot> as Allocate<TypedSlot>: allocate(&self, __n: usize) -> Ptr<TypedSlot> = Self::allocate);

rt::forward!(allocator<Utf8ExternalStreamingStreamChunk> as Allocate<Utf8ExternalStreamingStreamChunk>: allocate(&self, __n: usize) -> Ptr<Utf8ExternalStreamingStreamChunk> = Self::allocate);

rt::forward!(allocator<VirtualMemory> as Allocate<VirtualMemory>: allocate(&self, __n: usize) -> Ptr<VirtualMemory> = Self::allocate);

rt::forward!(allocator<WasmCodePointer> as Allocate<WasmCodePointer>: allocate(&self, __n: usize) -> Ptr<WasmCodePointer> = Self::allocate);

rt::forward!(allocator<MarkingItem> as Allocate<MarkingItem>: allocate(&self, __n: usize) -> Ptr<MarkingItem> = Self::allocate);

rt::forward!(allocator<BaselineCompilerTask> as Allocate<BaselineCompilerTask>: allocate(&self, __n: usize) -> Ptr<BaselineCompilerTask> = Self::allocate);

rt::forward!(allocator<WasmIntoJSInlinerImplValue> as Allocate<WasmIntoJSInlinerImplValue>: allocate(&self, __n: usize) -> Ptr<WasmIntoJSInlinerImplValue> = Self::allocate);

rt::forward!(allocator<CaseInfo> as Allocate<CaseInfo>: allocate(&self, __n: usize) -> Ptr<CaseInfo> = Self::allocate);

rt::forward!(allocator<Edge> as Allocate<Edge>: allocate(&self, __n: usize) -> Ptr<Edge> = Self::allocate);

rt::forward!(allocator<InstructionOperand> as Allocate<InstructionOperand>: allocate(&self, __n: usize) -> Ptr<InstructionOperand> = Self::allocate);

rt::forward!(allocator<MapRef> as Allocate<MapRef>: allocate(&self, __n: usize) -> Ptr<MapRef> = Self::allocate);

rt::forward!(allocator<Type> as Allocate<Type>: allocate(&self, __n: usize) -> Ptr<Type> = Self::allocate);

rt::forward!(allocator<FrameStateDataInstr> as Allocate<FrameStateDataInstr>: allocate(&self, __n: usize) -> Ptr<FrameStateDataInstr> = Self::allocate);

rt::forward!(allocator<GeneratorSplitEdge> as Allocate<GeneratorSplitEdge>: allocate(&self, __n: usize) -> Ptr<GeneratorSplitEdge> = Self::allocate);

rt::forward!(allocator<MemoryRepresentation> as Allocate<MemoryRepresentation>: allocate(&self, __n: usize) -> Ptr<MemoryRepresentation> = Self::allocate);

rt::forward!(allocator<OpIndex> as Allocate<OpIndex>: allocate(&self, __n: usize) -> Ptr<OpIndex> = Self::allocate);

rt::forward!(allocator<RegisterRepresentation> as Allocate<RegisterRepresentation>: allocate(&self, __n: usize) -> Ptr<RegisterRepresentation> = Self::allocate);

impl<T: Copy, U: Copy> Allocate<SnapshotTableSnapshot<T, U>> for allocator<SnapshotTableSnapshot<T, U>> {
    #[inline(always)]
    unsafe fn allocate(&self, __n: usize) -> Ptr<SnapshotTableSnapshot<T, U>> {
        allocator::<SnapshotTableSnapshot<T, U>>::allocate(self, __n)
    }
}

rt::forward!(allocator<SwitchOpCase> as Allocate<SwitchOpCase>: allocate(&self, __n: usize) -> Ptr<SwitchOpCase> = Self::allocate);

rt::forward!(allocator<types::Type> as Allocate<types::Type>: allocate(&self, __n: usize) -> Ptr<types::Type> = Self::allocate);

impl<T: Copy> Allocate<V<T>> for allocator<V<T>> {
    #[inline(always)]
    unsafe fn allocate(&self, __n: usize) -> Ptr<V<T>> { allocator::<V<T>>::allocate(self, __n) }
}

rt::forward!(allocator<DeinterleaveLoadCandidate> as Allocate<DeinterleaveLoadCandidate>: allocate(&self, __n: usize) -> Ptr<DeinterleaveLoadCandidate> = Self::allocate);

rt::forward!(allocator<DotCandidate> as Allocate<DotCandidate>: allocate(&self, __n: usize) -> Ptr<DotCandidate> = Self::allocate);

rt::forward!(allocator<NarrowShuffleCandidate> as Allocate<NarrowShuffleCandidate>: allocate(&self, __n: usize) -> Ptr<NarrowShuffleCandidate> = Self::allocate);

rt::forward!(allocator<ExceptionHandlerTrampolineBuilderMove> as Allocate<ExceptionHandlerTrampolineBuilderMove>: allocate(&self, __n: usize) -> Ptr<ExceptionHandlerTrampolineBuilderMove> = Self::allocate);

rt::forward!(allocator<PendingPhi> as Allocate<PendingPhi>: allocate(&self, __n: usize) -> Ptr<PendingPhi> = Self::allocate);

impl<T: Copy, U: Copy> Allocate<IteratorStackEntry<T, U>> for allocator<IteratorStackEntry<T, U>> {
    #[inline(always)]
    unsafe fn allocate(&self, __n: usize) -> Ptr<IteratorStackEntry<T, U>> {
        allocator::<IteratorStackEntry<T, U>>::allocate(self, __n)
    }
}

rt::forward!(allocator<LoopUsedNodes> as Allocate<LoopUsedNodes>: allocate(&self, __n: usize) -> Ptr<LoopUsedNodes> = Self::allocate);

rt::forward!(allocator<UsedNode> as Allocate<UsedNode>: allocate(&self, __n: usize) -> Ptr<UsedNode> = Self::allocate);

rt::forward!(allocator<UntaggingKind> as Allocate<UntaggingKind>: allocate(&self, __n: usize) -> Ptr<UntaggingKind> = Self::allocate);

rt::forward!(allocator<SpillSlotInfo> as Allocate<SpillSlotInfo>: allocate(&self, __n: usize) -> Ptr<SpillSlotInfo> = Self::allocate);

rt::forward!(allocator<BytecodeArgument> as Allocate<BytecodeArgument>: allocate(&self, __n: usize) -> Ptr<BytecodeArgument> = Self::allocate);

rt::forward!(allocator<BytecodeArgumentCheck> as Allocate<BytecodeArgumentCheck>: allocate(&self, __n: usize) -> Ptr<BytecodeArgumentCheck> = Self::allocate);

rt::forward!(allocator<BytecodeArgumentMapping> as Allocate<BytecodeArgumentMapping>: allocate(&self, __n: usize) -> Ptr<BytecodeArgumentMapping> = Self::allocate);

rt::forward!(allocator<CharacterRange> as Allocate<CharacterRange>: allocate(&self, __n: usize) -> Ptr<CharacterRange> = Self::allocate);

rt::forward!(allocator<BigUnit> as Allocate<BigUnit>: allocate(&self, __n: usize) -> Ptr<BigUnit> = Self::allocate);

rt::forward!(allocator<NonblockingPriorityUnit> as Allocate<NonblockingPriorityUnit>: allocate(&self, __n: usize) -> Ptr<NonblockingPriorityUnit> = Self::allocate);

rt::forward!(allocator<DebugSideTableBuilderEntryBuilder> as Allocate<DebugSideTableBuilderEntryBuilder>: allocate(&self, __n: usize) -> Ptr<DebugSideTableBuilderEntryBuilder> = Self::allocate);

rt::forward!(allocator<turboshaft_graph_interface::Value> as Allocate<turboshaft_graph_interface::Value>: allocate(&self, __n: usize) -> Ptr<turboshaft_graph_interface::Value> = Self::allocate);

rt::forward!(allocator<WeakScriptHandle> as Allocate<WeakScriptHandle>: allocate(&self, __n: usize) -> Ptr<WeakScriptHandle> = Self::allocate);

rt::forward!(allocator<NameMap> as Allocate<NameMap>: allocate(&self, __n: usize) -> Ptr<NameMap> = Self::allocate);

rt::forward!(allocator<CallTarget> as Allocate<CallTarget>: allocate(&self, __n: usize) -> Ptr<CallTarget> = Self::allocate);

rt::forward!(allocator<CanonicalTypeIndex> as Allocate<CanonicalTypeIndex>: allocate(&self, __n: usize) -> Ptr<CanonicalTypeIndex> = Self::allocate);

rt::forward!(allocator<ConstantExpressionInterfaceValue> as Allocate<ConstantExpressionInterfaceValue>: allocate(&self, __n: usize) -> Ptr<ConstantExpressionInterfaceValue> = Self::allocate);

rt::forward!(allocator<CustomSectionOffset> as Allocate<CustomSectionOffset>: allocate(&self, __n: usize) -> Ptr<CustomSectionOffset> = Self::allocate);

rt::forward!(allocator<CachedDebuggingCode> as Allocate<CachedDebuggingCode>: allocate(&self, __n: usize) -> Ptr<CachedDebuggingCode> = Self::allocate);

rt::forward!(allocator<EntryValue> as Allocate<EntryValue>: allocate(&self, __n: usize) -> Ptr<EntryValue> = Self::allocate);

rt::forward!(allocator<wasm_debug::DebugSideTableEntry> as Allocate<wasm_debug::DebugSideTableEntry>: allocate(&self, __n: usize) -> Ptr<wasm_debug::DebugSideTableEntry> = Self::allocate);

rt::forward!(allocator<DeserializationUnit> as Allocate<DeserializationUnit>: allocate(&self, __n: usize) -> Ptr<DeserializationUnit> = Self::allocate);

rt::forward!(allocator<GlobalTraceEntry> as Allocate<GlobalTraceEntry>: allocate(&self, __n: usize) -> Ptr<GlobalTraceEntry> = Self::allocate);

rt::forward!(allocator<LabelInfo> as Allocate<LabelInfo>: allocate(&self, __n: usize) -> Ptr<LabelInfo> = Self::allocate);

rt::forward!(allocator<LiftoffRegister> as Allocate<LiftoffRegister>: allocate(&self, __n: usize) -> Ptr<LiftoffRegister> = Self::allocate);

rt::forward!(allocator<LiftoffStackSlotsSlot> as Allocate<LiftoffStackSlotsSlot>: allocate(&self, __n: usize) -> Ptr<LiftoffStackSlotsSlot> = Self::allocate);

rt::forward!(allocator<LiftoffVarState> as Allocate<LiftoffVarState>: allocate(&self, __n: usize) -> Ptr<LiftoffVarState> = Self::allocate);

rt::forward!(allocator<MemoryTraceEntry> as Allocate<MemoryTraceEntry>: allocate(&self, __n: usize) -> Ptr<MemoryTraceEntry> = Self::allocate);

rt::forward!(allocator<ModuleTypeIndex> as Allocate<ModuleTypeIndex>: allocate(&self, __n: usize) -> Ptr<ModuleTypeIndex> = Self::allocate);

rt::forward!(allocator<MultiLineStringBuilderLine> as Allocate<MultiLineStringBuilderLine>: allocate(&self, __n: usize) -> Ptr<MultiLineStringBuilderLine> = Self::allocate);

rt::forward!(allocator<CodeSpaceData> as Allocate<CodeSpaceData>: allocate(&self, __n: usize) -> Ptr<CodeSpaceData> = Self::allocate);

rt::forward!(allocator<OffsetsProviderRecGroup> as Allocate<OffsetsProviderRecGroup>: allocate(&self, __n: usize) -> Ptr<OffsetsProviderRecGroup> = Self::allocate);

rt::forward!(allocator<RefTypeKind> as Allocate<RefTypeKind>: allocate(&self, __n: usize) -> Ptr<RefTypeKind> = Self::allocate);

rt::forward!(allocator<TypeDefinition> as Allocate<TypeDefinition>: allocate(&self, __n: usize) -> Ptr<TypeDefinition> = Self::allocate);

rt::forward!(allocator<UnpublishedWasmCode> as Allocate<UnpublishedWasmCode>: allocate(&self, __n: usize) -> Ptr<UnpublishedWasmCode> = Self::allocate);

rt::forward!(allocator<ValueType> as Allocate<ValueType>: allocate(&self, __n: usize) -> Ptr<ValueType> = Self::allocate);

rt::forward!(allocator<WasmCompilationResult> as Allocate<WasmCompilationResult>: allocate(&self, __n: usize) -> Ptr<WasmCompilationResult> = Self::allocate);

rt::forward!(allocator<WasmCompilationUnit> as Allocate<WasmCompilationUnit>: allocate(&self, __n: usize) -> Ptr<WasmCompilationUnit> = Self::allocate);

rt::forward!(allocator<WasmDataSegment> as Allocate<WasmDataSegment>: allocate(&self, __n: usize) -> Ptr<WasmDataSegment> = Self::allocate);

rt::forward!(allocator<WasmElemSegment> as Allocate<WasmElemSegment>: allocate(&self, __n: usize) -> Ptr<WasmElemSegment> = Self::allocate);

rt::forward!(allocator<WasmExport> as Allocate<WasmExport>: allocate(&self, __n: usize) -> Ptr<WasmExport> = Self::allocate);

rt::forward!(allocator<WasmFunction> as Allocate<WasmFunction>: allocate(&self, __n: usize) -> Ptr<WasmFunction> = Self::allocate);

rt::forward!(allocator<WasmGlobal> as Allocate<WasmGlobal>: allocate(&self, __n: usize) -> Ptr<WasmGlobal> = Self::allocate);

rt::forward!(allocator<WasmImport> as Allocate<WasmImport>: allocate(&self, __n: usize) -> Ptr<WasmImport> = Self::allocate);

rt::forward!(allocator<WasmInitExpr> as Allocate<WasmInitExpr>: allocate(&self, __n: usize) -> Ptr<WasmInitExpr> = Self::allocate);

rt::forward!(allocator<WasmMemory> as Allocate<WasmMemory>: allocate(&self, __n: usize) -> Ptr<WasmMemory> = Self::allocate);

rt::forward!(allocator<WasmStringRefLiteral> as Allocate<WasmStringRefLiteral>: allocate(&self, __n: usize) -> Ptr<WasmStringRefLiteral> = Self::allocate);

rt::forward!(allocator<WasmTable> as Allocate<WasmTable>: allocate(&self, __n: usize) -> Ptr<WasmTable> = Self::allocate);

rt::forward!(allocator<WasmTag> as Allocate<WasmTag>: allocate(&self, __n: usize) -> Ptr<WasmTag> = Self::allocate);

rt::forward!(allocator<WellKnownImport> as Allocate<WellKnownImport>: allocate(&self, __n: usize) -> Ptr<WellKnownImport> = Self::allocate);

rt::forward!(allocator<WireBytesRef> as Allocate<WireBytesRef>: allocate(&self, __n: usize) -> Ptr<WireBytesRef> = Self::allocate);

rt::forward!(allocator<ExportData> as Allocate<ExportData>: allocate(&self, __n: usize) -> Ptr<ExportData> = Self::allocate);

rt::forward!(allocator<GarbageCollectionFullMainThreadIncrementalMark> as Allocate<GarbageCollectionFullMainThreadIncrementalMark>: allocate(&self, __n: usize) -> Ptr<GarbageCollectionFullMainThreadIncrementalMark> = Self::allocate);

rt::forward!(allocator<GarbageCollectionFullMainThreadIncrementalSweep> as Allocate<GarbageCollectionFullMainThreadIncrementalSweep>: allocate(&self, __n: usize) -> Ptr<GarbageCollectionFullMainThreadIncrementalSweep> = Self::allocate);

rt::forward!(allocator<DelayedEntry> as Allocate<DelayedEntry>: allocate(&self, __n: usize) -> Ptr<DelayedEntry> = Self::allocate);

rt::forward!(allocator<ErrorSupportSegment> as Allocate<ErrorSupportSegment>: allocate(&self, __n: usize) -> Ptr<ErrorSupportSegment> = Self::allocate);

rt::forward!(allocator<EnvelopeEncoder> as Allocate<EnvelopeEncoder>: allocate(&self, __n: usize) -> Ptr<EnvelopeEncoder> = Self::allocate);

rt::forward!(allocator<State> as Allocate<State>: allocate(&self, __n: usize) -> Ptr<State> = Self::allocate);

rt::forward!(allocator<EntryMirror> as Allocate<EntryMirror>: allocate(&self, __n: usize) -> Ptr<EntryMirror> = Self::allocate);

rt::forward!(allocator<DisassemblyChunk> as Allocate<DisassemblyChunk>: allocate(&self, __n: usize) -> Ptr<DisassemblyChunk> = Self::allocate);

rt::forward!(allocator<InternalPropertyMirror> as Allocate<InternalPropertyMirror>: allocate(&self, __n: usize) -> Ptr<InternalPropertyMirror> = Self::allocate);

rt::forward!(allocator<PrivatePropertyMirror> as Allocate<PrivatePropertyMirror>: allocate(&self, __n: usize) -> Ptr<PrivatePropertyMirror> = Self::allocate);

rt::forward!(allocator<PropertyMirror> as Allocate<PropertyMirror>: allocate(&self, __n: usize) -> Ptr<PropertyMirror> = Self::allocate);

rt::forward!(allocator<String16> as Allocate<String16>: allocate(&self, __n: usize) -> Ptr<String16> = Self::allocate);

rt::forward!(allocator<CachedScript> as Allocate<CachedScript>: allocate(&self, __n: usize) -> Ptr<CachedScript> = Self::allocate);

rt::forward!(allocator<ProfileDescriptor> as Allocate<ProfileDescriptor>: allocate(&self, __n: usize) -> Ptr<ProfileDescriptor> = Self::allocate);

rt::forward!(allocator<V8StackFrame> as Allocate<V8StackFrame>: allocate(&self, __n: usize) -> Ptr<V8StackFrame> = Self::allocate);

rt::forward!(allocator<V8StackTraceId> as Allocate<V8StackTraceId>: allocate(&self, __n: usize) -> Ptr<V8StackTraceId> = Self::allocate);

rt::forward!(allocator<ContainerState> as Allocate<ContainerState>: allocate(&self, __n: usize) -> Ptr<ContainerState> = Self::allocate);

rt::forward!(allocator<Option<unsafe extern "C" fn(*mut Isolate)>> as Allocate<Option<unsafe extern "C" fn(*mut Isolate)>>: allocate(&self, __n: usize) -> Ptr<Option<unsafe extern "C" fn(*mut Isolate)>> = Self::allocate_fn);

pub type AllocatorTraitsStringPair =
    allocator_traits<allocator<pair<crate::lib::string::string, pair_2<Option<unsafe extern "C" fn()>>>>>;

pub type AllocatorTraitsFnPair = allocator_traits<
    allocator<PairFn<Option<unsafe extern "C" fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)>>>,
>;

pub type AllocatorTraitsBreakLocation =
    allocator_traits<allocator<unique_ptr<Debugger::BreakLocation, default_delete<Debugger::BreakLocation>>>>;

pub type AllocatorTraitsLocation =
    allocator_traits<allocator<unique_ptr<Debugger::Location, default_delete<Debugger::Location>>>>;

pub type AllocatorTraitsScope =
    allocator_traits<allocator<unique_ptr<Debugger::Scope, default_delete<Debugger::Scope>>>>;

pub type AllocatorTraitsPropertyDescriptor =
    allocator_traits<allocator<unique_ptr<Runtime::PropertyDescriptor, default_delete<Runtime::PropertyDescriptor>>>>;

impl<T: Copy> allocator_traits<StlAllocator<__tree_node<__value_type<usize, T>, pair<usize, T>>>> {
    #[inline]
    pub unsafe fn allocate(
        __a: Ptr<StlAllocator<__tree_node<__value_type<usize, T>, pair<usize, T>>>>,
        __n: usize,
    ) -> Ptr<__tree_node<__value_type<usize, T>, pair<usize, T>>>
    where
        StlAllocator<__tree_node<__value_type<usize, T>, pair<usize, T>>>: AllocateWithN<T>,
    {
        <StlAllocator<__tree_node<__value_type<usize, T>, pair<usize, T>>> as AllocateWithN<T>>::allocate(&__a, __n)
    }

    #[inline]
    pub unsafe fn deallocate(
        __a: Ptr<StlAllocator<__tree_node<__value_type<usize, T>, pair<usize, T>>>>,
        __p: Ptr<__tree_node<__value_type<usize, T>, pair<usize, T>>>,
        __n: usize,
    ) where
        StlAllocator<__tree_node<__value_type<usize, T>, pair<usize, T>>>: Deallocate_2<T>,
    {
        <StlAllocator<__tree_node<__value_type<usize, T>, pair<usize, T>>> as Deallocate_2<T>>::deallocate(
            &__a, __p, __n,
        );
    }
}

impl allocator_traits<allocator<Option<unsafe extern "C" fn(*mut Isolate)>>> {
    #[inline]
    pub unsafe fn deallocate_fn(
        __a: Ptr<allocator<Option<unsafe extern "C" fn(*mut Isolate)>>>,
        __p: Ptr<Option<unsafe extern "C" fn(*mut Isolate)>>,
        __n: usize,
    ) {
        __a.deallocate_fn(__p, __n);
    }

    #[inline]
    pub unsafe fn construct_fn_allocator(
        p1: allocator<Option<unsafe extern "C" fn(*mut Isolate)>>,
        __p: Ptr<Option<unsafe extern "C" fn(*mut Isolate)>>,
        __args: Option<unsafe extern "C" fn(*mut Isolate)>,
    ) {
        __construct_at_fn_2(__p, __args);
    }

    #[inline]
    pub unsafe fn max_size_fn(p1: allocator<Option<unsafe extern "C" fn(*mut Isolate)>>) -> usize {
        usize::MAX / size_of::<Option<unsafe extern "C" fn(*mut Isolate)>>()
    }
}

impl<_Alloc: Copy> allocator_traits<_Alloc> {
    #[inline]
    pub unsafe fn construct_with_3_args<_Tp: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
        p1: T,
        __p: Ptr<_Tp>,
        __args: U,
        __args_2: V,
        __args_3: W,
    ) where
        _Tp: NewWith3Values<U, V, W>,
    {
        __construct_at_with_3_args_3::<_, _, V, _>(__p, __args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn construct_with_2_args_ref<_Tp: Copy, T: Copy, U: Copy, V: Copy>(
        p1: T,
        __p: Ptr<_Tp>,
        __args: U,
        __args_2: V,
    ) where
        _Tp: NewWithObject<U, V>,
    {
        __construct_at_with_2_args_2(__p, __args, __args_2);
    }

    #[inline]
    pub unsafe fn construct_with_2_args<_Tp: Copy, _Args0: Copy, _Args1: Copy, T: Copy, U: Copy, V: Copy>(
        p1: T,
        __p: Ptr<_Tp>,
        __args: U,
        __args_2: V,
    ) where
        _Tp: iterator::New<U, V, _Args0, _Args1>,
    {
        __construct_at_with_2_args_5::<_, _Args0, _Args1, _, V>(__p, __args, __args_2);
    }

    #[inline]
    pub unsafe fn construct_with_4_args<_Tp: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        p1: T,
        __p: Ptr<_Tp>,
        __args: U,
        __args_2: V,
        __args_3: W,
        __args_4: X,
    ) where
        _Tp: NewWithIsolateAndState<U, V, W, X>,
    {
        __construct_at_with_4_args_3(__p, __args, __args_2, __args_3, __args_4);
    }
}

impl allocator_traits<allocator<GCCallbacksCallbackData>> {
    #[inline]
    pub unsafe fn construct_0_callback_data(
        p1: allocator<GCCallbacksCallbackData>,
        __p: Ptr<GCCallbacksCallbackData>,
        __args: Option<unsafe extern "C" fn(*mut Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        __args_2: Ptr<Isolate>,
        __args_3: GCType,
        __args_4: Ptr<rt::c_void>,
    ) {
        __construct_at_void(__p, __args, __args_2, __args_3, __args_4);
    }
}

impl allocator_traits<allocator<GCCallbacksInSafepointCallbackData>> {
    #[inline]
    pub unsafe fn construct_callback_data(
        p1: allocator<GCCallbacksInSafepointCallbackData>,
        __p: Ptr<GCCallbacksInSafepointCallbackData>,
        __args: Option<unsafe extern "C" fn(*mut rt::c_void)>,
        __args_2: Ptr<rt::c_void>,
        __args_3: GCCallbacksInSafepointGCType,
    ) {
        __construct_at_callback_data(__p, __args, __args_2, __args_3);
    }
}

impl allocator_traits<allocator<ManagedData>> {
    #[inline]
    pub unsafe fn construct_managed_data(
        p1: allocator<ManagedData>,
        __p: Ptr<ManagedData>,
        __args: Ptr<rt::c_void>,
        __args_2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
    ) {
        __construct_at_managed_data(__p, __args, __args_2);
    }
}

pub trait AllocateWithN<T>: Sized {
    unsafe fn allocate(&self, n: usize) -> Ptr<__tree_node<__value_type<usize, T>, pair<usize, T>>>;
}

impl<T: Copy> container_memory::Allocate<allocator<T>, T> for allocator_traits<allocator<T>> {
    #[inline(always)]
    unsafe fn allocate(__a: Ptr<allocator<T>>, __n: usize) -> Ptr<T> {
        allocator_traits::<allocator<T>>::allocate(__a, __n)
    }
}

impl<T: Copy> container_memory::Allocate<RecyclingZoneAllocator<T>, T> for allocator_traits<RecyclingZoneAllocator<T>> {
    #[inline(always)]
    unsafe fn allocate(__a: Ptr<RecyclingZoneAllocator<T>>, __n: usize) -> Ptr<T> {
        allocator_traits::<RecyclingZoneAllocator<T>>::allocate(__a, __n)
    }
}

impl<T: Copy>
    container_memory::Allocate<
        StlAllocator<__tree_node<__value_type<usize, T>, pair<usize, T>>>,
        __tree_node<__value_type<usize, T>, pair<usize, T>>,
    > for allocator_traits<StlAllocator<__tree_node<__value_type<usize, T>, pair<usize, T>>>>
where
    StlAllocator<__tree_node<__value_type<usize, T>, pair<usize, T>>>: AllocateWithN<T>,
{
    #[inline(always)]
    unsafe fn allocate(
        __a: Ptr<StlAllocator<__tree_node<__value_type<usize, T>, pair<usize, T>>>>,
        __n: usize,
    ) -> Ptr<__tree_node<__value_type<usize, T>, pair<usize, T>>> {
        allocator_traits::<StlAllocator<__tree_node<__value_type<usize, T>, pair<usize, T>>>>::allocate(__a, __n)
    }
}

impl<T: Copy> container_memory::Allocate<ZoneAllocator<T>, T> for allocator_traits<ZoneAllocator<T>> {
    #[inline(always)]
    unsafe fn allocate(__a: Ptr<ZoneAllocator<T>>, __n: usize) -> Ptr<T> {
        allocator_traits::<ZoneAllocator<T>>::allocate(__a, __n)
    }
}

pub trait Deallocate_2<T>: Sized {
    unsafe fn deallocate(&self, ptr: Ptr<__tree_node<__value_type<usize, T>, pair<usize, T>>>, n: usize);
}

impl<T: Copy>
    Deallocate<
        StlAllocator<__tree_node<__value_type<usize, T>, pair<usize, T>>>,
        __tree_node<__value_type<usize, T>, pair<usize, T>>,
    > for allocator_traits<StlAllocator<__tree_node<__value_type<usize, T>, pair<usize, T>>>>
where
    StlAllocator<__tree_node<__value_type<usize, T>, pair<usize, T>>>: Deallocate_2<T>,
{
    #[inline(always)]
    unsafe fn deallocate(
        __a: Ptr<StlAllocator<__tree_node<__value_type<usize, T>, pair<usize, T>>>>,
        __p: Ptr<__tree_node<__value_type<usize, T>, pair<usize, T>>>,
        __n: usize,
    ) {
        allocator_traits::<StlAllocator<__tree_node<__value_type<usize, T>, pair<usize, T>>>>::deallocate(__a, __p, __n)
    }
}

rt::forward!(allocator_traits<allocator<BreakLocation>> as crate::lib::vector::Construct<BreakLocation, i32, u32, BreakLocationType, i32, Ptr<u32>, BreakLocationType>: construct(p1: allocator<BreakLocation>, __p: Ptr<BreakLocation>, __args: i32, __args_2: u32, __args_3: BreakLocationType) = Self::construct_break_location);

#[inline]
pub unsafe fn construct_at_with_value_fn(
    __location: Ptr<Option<unsafe extern "C" fn(*mut Isolate)>>,
    value: Option<unsafe extern "C" fn(*mut Isolate)>,
) -> Ptr<Option<unsafe extern "C" fn(*mut Isolate)>> {
    rt::new_at(__location, value)
}

rt::forward!(Ptr<BreakLocation> as ConstructAtStr<i32, i32, BreakLocationType, (), (), (), false>: construct_at(__location: Self, line_number: i32, column_number: i32, type_: BreakLocationType) -> Self = construct_at_break_location);

pub trait NewWithLoc: Sized {
    unsafe fn new(loc: v8_source_location::SourceLocation) -> Self;
}

#[inline]
pub unsafe fn __construct_at_with_arg<_Tp: Copy>(__location: Ptr<_Tp>, __args: _Tp) -> Ptr<_Tp> {
    construct_at_with_value(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_with_arg_vector<T: Copy>(
    __location: Ptr<vector<T, allocator<T>>>,
    __args: Ptr<vector<T, allocator<T>>>,
) -> Ptr<vector<T, allocator<T>>>
where
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    allocator<T>: Allocate<T>,
{
    construct_at_with_value(__location, vector::<T, allocator<T>>::new_copy(__args))
}

#[inline]
pub unsafe fn __construct_at_void(
    __location: Ptr<GCCallbacksCallbackData>,
    __args: Option<unsafe extern "C" fn(*mut Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
    __args_2: Ptr<Isolate>,
    __args_3: GCType,
    __args_4: Ptr<rt::c_void>,
) -> Ptr<GCCallbacksCallbackData> {
    construct_at_with_value(__location, GCCallbacksCallbackData::new(__args, __args_2, __args_3, __args_4))
}

#[inline]
pub unsafe fn __construct_at_callback_data(
    __location: Ptr<GCCallbacksInSafepointCallbackData>,
    __args: Option<unsafe extern "C" fn(*mut rt::c_void)>,
    __args_2: Ptr<rt::c_void>,
    __args_3: GCCallbacksInSafepointGCType,
) -> Ptr<GCCallbacksInSafepointCallbackData> {
    construct_at_with_value(__location, GCCallbacksInSafepointCallbackData::new(__args, __args_2, __args_3))
}

#[inline]
pub unsafe fn __construct_at_fn_2(
    __location: Ptr<Option<unsafe extern "C" fn(*mut Isolate)>>,
    __args: Option<unsafe extern "C" fn(*mut Isolate)>,
) -> Ptr<Option<unsafe extern "C" fn(*mut Isolate)>> {
    construct_at_with_value_fn(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_managed_data(
    __location: Ptr<ManagedData>,
    __args: Ptr<rt::c_void>,
    __args_2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) -> Ptr<ManagedData> {
    construct_at_with_value(__location, ManagedData::new(__args, __args_2))
}

impl<T: Copy> ConstructAtChunkSourceChunk<SourceLocation, T, 0, 0, false> for Ptr<SourceLocation> {
    #[inline(always)]
    unsafe fn __construct_at(__location: Self, __args: SourceLocation) -> Self {
        __construct_at_with_arg::<SourceLocation>(__location, __args)
    }
}

impl<T: Copy, U: Copy> ConstructAtChunkSourceChunk<PairFn<Option<T>>, U, 0, 0, false> for Ptr<PairFn<Option<T>>> {
    #[inline(always)]
    unsafe fn __construct_at(__location: Self, __args: PairFn<Option<T>>) -> Self {
        __construct_at_with_arg::<PairFn<Option<T>>>(__location, __args)
    }
}

impl<T: Copy>
    ConstructAtChunkSourceChunk<
        Ptr<PairFn<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>>>,
        Ptr<T>,
        0,
        0,
        false,
    > for Ptr<Ptr<PairFn<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>>>>
{
    #[inline(always)]
    unsafe fn __construct_at(
        __location: Self,
        __args: Ptr<PairFn<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>>>,
    ) -> Self {
        __construct_at_with_arg::<Ptr<PairFn<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>>>>(
            __location, __args,
        )
    }
}

rt::forward!(Ptr<BreakLocation> as ConstructAtChunkSourceChunk<BreakLocation, Ptr<BreakLocation>, 0, 0, false>: __construct_at(__location: Self, __args: BreakLocation) -> Self = __construct_at_with_arg::<BreakLocation>);

impl<T: Copy> ConstructAtChunkSourceChunk<Type, T, 0, 0, false> for Ptr<Type> {
    #[inline(always)]
    unsafe fn __construct_at(__location: Self, __args: Type) -> Self {
        __construct_at_with_arg::<Type>(__location, __args)
    }
}

rt::forward!(Ptr<pair<crate::lib::string::string, pair_2<Option<unsafe extern "C" fn()>>>> as ConstructAtChunkSourceChunk<Ptr<pair<crate::lib::string::string, pair_2<Option<unsafe extern "C" fn()>>>>, pair<crate::lib::string::string, pair_2<Option<unsafe extern "C" fn()>>>, 0, 0, false>: __construct_at(__location: Self, __args: Self) -> Self = __construct_at_with_arg_2::<pair<crate::lib::string::string, pair_2<Option<unsafe extern "C" fn()>>>, Ptr<pair<crate::lib::string::string, pair_2<Option<unsafe extern "C" fn()>>>>, false>);

rt::forward!(Ptr<unique_ptr<Debugger::BreakLocation, default_delete<Debugger::BreakLocation>>> as ConstructAtChunkSourceChunk<Ptr<unique_ptr<Debugger::BreakLocation, default_delete<Debugger::BreakLocation>>>, unique_ptr<Debugger::BreakLocation, default_delete<Debugger::BreakLocation>>, 0, 0, false>: __construct_at(__location: Self, __args: Self) -> Self = __construct_at_with_arg_2::<unique_ptr<Debugger::BreakLocation, default_delete<Debugger::BreakLocation>>, Ptr<unique_ptr<Debugger::BreakLocation, default_delete<Debugger::BreakLocation>>>, false>);

rt::forward!(Ptr<unique_ptr<Debugger::Location, default_delete<Debugger::Location>>> as ConstructAtChunkSourceChunk<Ptr<unique_ptr<Debugger::Location, default_delete<Debugger::Location>>>, unique_ptr<Debugger::Location, default_delete<Debugger::Location>>, 0, 0, false>: __construct_at(__location: Self, __args: Self) -> Self = __construct_at_with_arg_2::<unique_ptr<Debugger::Location, default_delete<Debugger::Location>>, Ptr<unique_ptr<Debugger::Location, default_delete<Debugger::Location>>>, false>);

rt::forward!(Ptr<unique_ptr<Debugger::Scope, default_delete<Debugger::Scope>>> as ConstructAtChunkSourceChunk<Ptr<unique_ptr<Debugger::Scope, default_delete<Debugger::Scope>>>, unique_ptr<Debugger::Scope, default_delete<Debugger::Scope>>, 0, 0, false>: __construct_at(__location: Self, __args: Self) -> Self = __construct_at_with_arg_2::<unique_ptr<Debugger::Scope, default_delete<Debugger::Scope>>, Ptr<unique_ptr<Debugger::Scope, default_delete<Debugger::Scope>>>, false>);

rt::forward!(Ptr<unique_ptr<Runtime::PropertyDescriptor, default_delete<Runtime::PropertyDescriptor>>> as ConstructAtChunkSourceChunk<Ptr<unique_ptr<Runtime::PropertyDescriptor, default_delete<Runtime::PropertyDescriptor>>>, unique_ptr<Runtime::PropertyDescriptor, default_delete<Runtime::PropertyDescriptor>>, 0, 0, false>: __construct_at(__location: Self, __args: Self) -> Self = __construct_at_with_arg_2::<unique_ptr<Runtime::PropertyDescriptor, default_delete<Runtime::PropertyDescriptor>>, Ptr<unique_ptr<Runtime::PropertyDescriptor, default_delete<Runtime::PropertyDescriptor>>>, false>);

rt::forward!(Ptr<PropertyDescriptor> as ConstructAt: __construct_at(__location: Self) -> Self = __construct_at::<PropertyDescriptor>);

#[inline]
pub unsafe fn __to_address_fn(__p: WrapIterFnPtr) -> Ptr<Option<unsafe extern "C" fn(*mut Isolate)>> { __p.arrow() }

pub unsafe fn __allocate_shared_impl_managed_data(
    __alloc: allocator<ManagedData>,
    __args: Ptr<rt::c_void>,
    __args_2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) -> shared_ptr<ManagedData> {
    rt::object!(guard = AllocationGuardManagedData::construct_allocator(__alloc, 1));
    guard.__get().construct(__alloc, __args, __args_2);
    let control_block = guard.__release_ptr();
    shared_ptr::__create_with_control_block(control_block.__get_elem(), control_block)
}

pub unsafe fn allocate_shared_void(
    __a: allocator<ManagedData>,
    __args: Ptr<rt::c_void>,
    __args_2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) -> shared_ptr<ManagedData> {
    __allocate_shared_impl_managed_data(__a, __args, __args_2)
}

pub unsafe fn make_shared_void(
    __args: Ptr<rt::c_void>,
    __args_2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) -> shared_ptr<ManagedData> {
    allocate_shared_void(rt::zeroed!(allocator<ManagedData>), __args, __args_2)
}

pub type AllocatorDestroyRangeReverseFn = AllocatorDestroyRangeReverse<
    allocator<PairFn<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>>>,
    Ptr<PairFn<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>>>,
>;

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_0_fn(
    p1: allocator<Option<unsafe extern "C" fn(*mut Isolate)>>,
    __first1: Ptr<Option<unsafe extern "C" fn(*mut Isolate)>>,
    __last1: Ptr<Option<unsafe extern "C" fn(*mut Isolate)>>,
    __first2: Ptr<Option<unsafe extern "C" fn(*mut Isolate)>>,
) -> Ptr<Option<unsafe extern "C" fn(*mut Isolate)>> {
    copy_fn(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_fn(
    __alloc: allocator<Option<unsafe extern "C" fn(*mut Isolate)>>,
    __first1: Ptr<Option<unsafe extern "C" fn(*mut Isolate)>>,
    __last1: Ptr<Option<unsafe extern "C" fn(*mut Isolate)>>,
    __first2: Ptr<Option<unsafe extern "C" fn(*mut Isolate)>>,
) -> Ptr<Option<unsafe extern "C" fn(*mut Isolate)>> {
    let unwrapped_range = __unwrap_range_fn(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_0_fn(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_fn(__first2),
    );
    __rewrap_iter_2(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_fn(
    __alloc: Ptr<allocator<Option<unsafe extern "C" fn(*mut Isolate)>>>,
    __first: Ptr<Option<unsafe extern "C" fn(*mut Isolate)>>,
    __last: Ptr<Option<unsafe extern "C" fn(*mut Isolate)>>,
    __result: Ptr<Option<unsafe extern "C" fn(*mut Isolate)>>,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __result.cast::<rt::c_void>(),
        __first.cast::<rt::c_void>(),
        size_of::<Option<unsafe extern "C" fn(*mut Isolate)>>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_2<_Tp> {
    pub _empty: u8,
    pub _of: PhantomData<_Tp>,
}

impl default_delete<PageAllocatorSharedMemory> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<PageAllocatorSharedMemory>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<PageAllocatorSharedMemoryVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<VirtualAddressSpace> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<VirtualAddressSpace>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<VirtualAddressSpaceVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<SharedMemory> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<SharedMemory>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<SharedMemoryVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<SharedMemoryMapping> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<SharedMemoryMapping>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<SharedMemoryMappingVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<ParallelWeakHandlesProcessorJob<ClearWeaknessProcessor>> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ParallelWeakHandlesProcessorJob<ClearWeaknessProcessor>>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<ParallelWeakHandlesProcessorJobVtable<ClearWeaknessProcessor>>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<ParallelWeakHandlesProcessorJob<ComputeWeaknessProcessor>> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ParallelWeakHandlesProcessorJob<ComputeWeaknessProcessor>>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<ParallelWeakHandlesProcessorJobVtable<ComputeWeaknessProcessor>>>()).delete)(
                __ptr.raw(),
            );
        }
    }
}

rt::forward!(default_delete<ParallelWeakHandlesProcessorJob<ClearWeaknessProcessor>> as Call<ParallelWeakHandlesProcessorJob<ClearWeaknessProcessor>, (), (), ()>: call(self, __ptr: Ptr<ParallelWeakHandlesProcessorJob<ClearWeaknessProcessor>>) = Self::call);

rt::forward!(default_delete<ParallelWeakHandlesProcessorJob<ComputeWeaknessProcessor>> as Call<ParallelWeakHandlesProcessorJob<ComputeWeaknessProcessor>, (), (), ()>: call(self, __ptr: Ptr<ParallelWeakHandlesProcessorJob<ComputeWeaknessProcessor>>) = Self::call);

rt::forward!(default_delete<OffsetsProvider> as Call<OffsetsProvider, (), (), ()>: call(self, __ptr: Ptr<OffsetsProvider>) = Self::call_offsets_provider);

rt::forward!(default_delete<Debugger::BreakLocation> as Call<Debugger::BreakLocation, (), (), ()>: call(self, __ptr: Ptr<Debugger::BreakLocation>) = Self::call_break_location);

rt::forward!(default_delete<Debugger::Location> as Call<Debugger::Location, (), (), ()>: call(self, __ptr: Ptr<Debugger::Location>) = Self::call_location);

rt::forward!(default_delete<Debugger::Scope> as Call<Debugger::Scope, (), (), ()>: call(self, __ptr: Ptr<Debugger::Scope>) = Self::call_scope);

rt::forward!(default_delete<Runtime::PropertyDescriptor> as Call<Runtime::PropertyDescriptor, (), (), ()>: call(self, __ptr: Ptr<Runtime::PropertyDescriptor>) = Self::call_property_descriptor);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniquePtrDefaultDelete<_Tp> {
    pub __ptr: Ptr<_Tp>,
}

pub type UniquePtrFnPair = unique_ptr_2<
    Ptr<PairFn<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>>>,
    __allocator_destructor<allocator<PairFn<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>>>>,
    PairFn<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>>,
>;

impl<_Tp: Copy> UniquePtrDefaultDelete<_Tp> {
    #[inline]
    pub unsafe fn new(__p: Ptr<_Tp>) -> Self { Self { __ptr: __p } }
}

#[inline]
pub unsafe fn __assume_valid_range_fn(
    __first: Ptr<Ptr<Option<unsafe extern "C" fn(*mut Isolate)>>>,
    __last: Ptr<Ptr<Option<unsafe extern "C" fn(*mut Isolate)>>>,
) {
    std::convert::identity((*__first).raw());
    std::convert::identity((*__last).raw());
}
