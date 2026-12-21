// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/access.h, third_party/libc++/src/include/__iterator/advance.h, third_party/libc++/src/include/__iterator/back_insert_iterator.h, third_party/libc++/src/include/__iterator/data.h, third_party/libc++/src/include/__iterator/distance.h, third_party/libc++/src/include/__iterator/erase_if_container.h, third_party/libc++/src/include/__iterator/insert_iterator.h, third_party/libc++/src/include/__iterator/istreambuf_iterator.h, third_party/libc++/src/include/__iterator/iter_move.h, third_party/libc++/src/include/__iterator/iter_swap.h, third_party/libc++/src/include/__iterator/iterator_traits.h, third_party/libc++/src/include/__iterator/move_iterator.h, third_party/libc++/src/include/__iterator/next.h, third_party/libc++/src/include/__iterator/ostreambuf_iterator.h, third_party/libc++/src/include/__iterator/prev.h, third_party/libc++/src/include/__iterator/reverse_access.h, third_party/libc++/src/include/__iterator/reverse_iterator.h, third_party/libc++/src/include/__iterator/size.h, third_party/libc++/src/include/__iterator/wrap_iter.h

use crate::copies::lib::istream::istream;
use crate::include::v8_maybe::New;
use crate::include::v8_platform::Task;
use crate::lib::{algorithm, map};
use crate::lib::algorithm::{AssignWithValue, CallWithFirstBitset, EqI8, __in_out_result};
use crate::lib::array::{array, array_0};
use crate::lib::compare::strong_ordering;
use crate::lib::deque::__deque_iterator;
use crate::lib::functional::less;
use crate::lib::hash_table::{__hash_const_iterator, __hash_node, ne_hash_const_iterator};
use crate::lib::initializer_list::initializer_list;
use crate::lib::ios::ios;
use crate::lib::list::__list_iterator;
use crate::lib::map::__map_iterator;
use crate::lib::memory::{
    ConstructAtChunkSourceChunk, DefaultDeleteArray, UniquePtrArray, allocator, default_delete, unique_ptr,
};
use crate::lib::ostream::ostream;
use crate::lib::set::set;
use crate::lib::span::span;
use crate::lib::split_buffer::{Inc, __split_buffer};
use crate::lib::streambuf::streambuf;
use crate::lib::string::{BasicStringShortI8, CharTraitsI8, basic_string, string};
use crate::lib::string_view::string_view;
use crate::lib::tree::{__tree, __tree_const_iterator, __tree_iterator, __tree_node, __tree_node_2, ne_tree_const_iterator};
use crate::lib::unordered_set::UnorderedSetString;
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::opaque::__value_type;
use crate::src::base::hashing::{Begin, End};
use crate::src::base::iterator::{Rbegin, RbeginOpIndexIterator, Rend, RendOpIndexIterator, iterator_range};
use crate::src::base::logging::EqUsize;
use crate::src::base::small_vector::SmallVector;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{ne_2, raw_hash_set_iterator};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "redline")]
use crate::experimental::redline::copies::lib::iterator::__distance_const_iterator;
#[cfg(feature = "shell")]
use crate::lib::hash_table::HashNodeCounter;
#[cfg(feature = "testing")]
use crate::lib::variant::UnionWasmValuePrintSymbol;
#[cfg(feature = "testing")]
use crate::test_::common::wasm::fuzzer_common::PrintSymbol;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::ParameterizedTestSuiteInfoTestInfo;
#[cfg(feature = "torque_base")]
use crate::lib::map::{MapIteratorSymbol, MapSymbolString};
#[cfg(feature = "unittests")]
use crate::lib::absl::algorithm::container;
#[cfg(feature = "unittests")]
use crate::src::maglev::maglev_kna_map::KnaMap_2;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::backend::turboshaft_instruction_selector_unittest::TurboshaftInstructionSelectorTestWithParam;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::base::small_vector_unittest::NonTrivial;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::iterator::{
    __distance_sparse_bit_vector_iterator, begin_string, begin_string_view, begin_u8, end_string, end_string_view,
    end_u8, size_i32,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::maglev::maglev_kna_map_unittest::KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_5;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
#[cfg(feature = "v8")]
use crate::include::v8_isolate::Isolate;
#[cfg(feature = "v8")]
use crate::include::v8_local_handle::{Local, LocalVector};
#[cfg(feature = "v8")]
use crate::include::v8_primitive::String;
#[cfg(feature = "v8")]
use crate::include::v8_value::Value;
#[cfg(feature = "v8")]
use crate::lib::concepts;
#[cfg(feature = "v8")]
use crate::lib::concepts::SWAP;
#[cfg(feature = "v8")]
use crate::lib::map::MapConstIteratorPageMemoryRegion;
#[cfg(feature = "v8")]
use crate::lib::ranges::{eq_iterator, transform_view_iterator};
#[cfg(feature = "v8")]
use crate::lib::set::SetHeapObjectHeader;
#[cfg(feature = "v8")]
use crate::lib::utility::PairDefaultForegroundTaskRunnerNestability;
#[cfg(feature = "v8")]
use crate::src::ast::variables::Variable;
#[cfg(feature = "v8")]
use crate::src::base::container_utils;
#[cfg(feature = "v8")]
use crate::src::base::container_utils::{BeginF64, EndF64};
#[cfg(feature = "v8")]
use crate::src::base::iterator::DerefPtrIterator;
#[cfg(feature = "v8")]
use crate::src::base::threaded_list::ThreadedListBaseIterator;
#[cfg(feature = "v8")]
use crate::src::base::unique_array::{Data, Size, UniqueArray};
#[cfg(feature = "v8")]
use crate::src::base::vector::Vector;
#[cfg(feature = "v8")]
use crate::src::codegen::handler_table::LookupReturnIterator;
#[cfg(feature = "v8")]
use crate::src::codegen::reglist_base::{RegListBase, RegListBaseReverseIterator};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator::{
    DoubleEndedSplitVector, UseInterval, UseIntervalVector, UsePosition, UsePositionVector,
};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::simd_shuffle::CanonicalShuffle;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::graph::{Block, OperationIterator};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_revec_reducer::ShufflePackNode;
#[cfg(feature = "v8")]
use crate::src::copies::lib::iterator;
#[cfg(feature = "v8")]
use crate::src::copies::lib::iterator::{
    __advance_value_random_access_iterator_tag_default_foreground_task_runner_nestability,
    __advance_value_random_access_iterator_tag_lookup_return_iterator, __advance_value_str, __advance_value_u32,
    __distance_first_const_page_iterator, __distance_first_threaded_list_base_iterator, begin_mut_bool,
    begin_shuffle_pack_node, data_mut_object, data_mut_string, data_mut_u8_resizable_buffer,
    data_mut_use_position_vector, data_mut_value, data_string_view, data_use_interval_vector,
    end_value_shuffle_pack_node, rbegin_mut_graph, rbegin_mut_liftoff_var_state, rbegin_mut_register_repeat_iterator,
    rbegin_mut_value_type, rend_mut_graph, rend_mut_liftoff_var_state, rend_mut_register_repeat_iterator,
    rend_mut_value_type, size_object, size_string, size_string_view, size_u8, size_value, size_zone_buffer,
};
#[cfg(feature = "v8")]
use crate::src::handles::handles::{DirectHandle, DirectHandleSmallVector, DirectHandleVector, Handle, Handle_2};
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
#[cfg(feature = "v8")]
use crate::src::heap::spaces::ConstPageIterator;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_assembler::RepeatIterator;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_basic_block::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph::Graph;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::Input;
#[cfg(feature = "v8")]
use crate::src::maglev::x64::maglev_assembler_x64::Deref;
#[cfg(feature = "v8")]
use crate::src::objects::abstract_code::AbstractCode;
#[cfg(feature = "v8")]
use crate::src::objects::contexts::NativeContext;
#[cfg(feature = "v8")]
use crate::src::objects::module::{InState2, ModuleStatus};
#[cfg(feature = "v8")]
use crate::src::objects::objects::Object;
#[cfg(feature = "v8")]
use crate::src::objects::shared_function_info::SharedFunctionInfo;
#[cfg(feature = "v8")]
use crate::src::objects::source_text_module::SourceTextModule;
#[cfg(feature = "v8")]
use crate::src::objects::struct_::AccessorPair;
#[cfg(feature = "v8")]
use crate::src::profiler::profile_generator::CpuProfile;
#[cfg(feature = "v8")]
use crate::src::sandbox::segmented_table::{SegmentedTableSegment, WriteIterator};
#[cfg(feature = "v8")]
use crate::src::strings::uri::ResizableBuffer;
#[cfg(feature = "v8")]
use crate::src::wasm::baseline::liftoff_varstate::LiftoffVarState;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::ValueType;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_module_builder::ZoneBuffer;
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::{SmallZoneVector, ZoneVector};
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::btree::btree_iterator;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::algorithm::AssignWithValueString;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::array::{array_0_2, array_0_3};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::hash_table::__hash_iterator;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::map::MapI32I32Allocator;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{DestroyAt, shared_ptr};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::unordered_map::__hash_map_iterator;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::raw_hash_set_const_iterator;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_persistent_handle::Global;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_profiler::EmbedderGraph;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_script::Module;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::lib::bit_reference::__bit_iterator;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::lib::variant::{UnionGenericKind, __traits_2, variant_3};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::machine_type::MachineType;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::x64::register_x64::Register;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::snapshot_table::{LogEntry, NoKeyData, SnapshotTableEntryNoKeyData};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::copies::lib::vector::VectorBool;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::utils::sparse_bit_vector::SparseBitVectorIterator;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::value_type::GenericKind;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::wasm_value::WasmValue;

#[inline]
pub unsafe fn begin<_Tp: Copy, const NP: usize>(__array: Ptr<[_Tp; NP]>) -> Ptr<_Tp> { __array.cast() }

#[inline]
pub unsafe fn end<_Tp: Copy, const NP: usize>(__array: Ptr<[_Tp; NP]>) -> Ptr<_Tp> { __array.cast::<_Tp>().add(NP) }

#[inline]
pub unsafe fn begin_mut_u8(__c: span<u8>) -> __wrap_iter<Ptr<u8>> {
    // --------
    __c.begin()
}

#[inline]
pub unsafe fn begin_mut<T: Copy>(__c: Ptr<vector<T, allocator<T>>>) -> __wrap_iter<Ptr<T>> {
    // --------
    __c.begin_mut()
}

#[inline]
pub unsafe fn begin_mut_small_vector<T: Copy, const N: usize>(__c: Ptr<SmallVector<T, N>>) -> Ptr<T> {
    // --------
    __c.begin_mut()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn begin_mut_vector<T: Copy>(__c: Vector<T>) -> Ptr<T> {
    // --------
    __c.begin()
}

#[inline]
pub unsafe fn begin_mut_iterator_range<T: Copy>(__c: Ptr<iterator_range<T>>) -> T {
    // --------
    __c.begin()
}

impl Begin<__wrap_iter<Ptr<u8>>> for span<u8> {
    #[inline(always)]
    unsafe fn begin(__c: Self) -> __wrap_iter<Ptr<u8>> { begin_mut_u8(__c) }
}

#[cfg(feature = "v8")]
impl<T: Copy> BeginF64<__wrap_iter<Ptr<T>>> for Ptr<vector<T, allocator<T>>> {
    #[inline(always)]
    unsafe fn begin(__c: Self) -> __wrap_iter<Ptr<T>> { begin_mut::<T>(__c) }
}

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize> BeginF64<Ptr<T>> for Ptr<SmallVector<T, N>> {
    #[inline(always)]
    unsafe fn begin(__c: Self) -> Ptr<T> { begin_mut_small_vector::<T, N>(__c) }
}

#[cfg(feature = "v8")]
impl<T: Copy> Begin<Ptr<T>> for Vector<T> {
    #[inline(always)]
    unsafe fn begin(__c: Self) -> Ptr<T> { begin_mut_vector::<T>(__c) }
}

#[cfg(feature = "v8")]
rt::forward!(iterator_range<Ptr<bool>> as Begin<Ptr<bool>>: begin(__c: Self) -> Ptr<bool> = begin_mut_bool);

#[inline]
pub unsafe fn begin_array<T: Copy, const N: usize>(__c: Ptr<array<T, N>>) -> __wrap_iter<Ptr<T>> {
    // --------
    __c.begin()
}

#[inline]
pub unsafe fn begin_initializer_list<T: Copy>(__c: initializer_list<T>) -> Ptr<T> {
    // --------
    __c.begin()
}

#[inline]
pub unsafe fn begin_vector<T: Copy>(__c: Ptr<vector<T, allocator<T>>>) -> __wrap_iter<Ptr<T>> {
    // --------
    __c.begin()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn begin_basic_block<const N: usize>(__c: Ptr<SmallVector<Ptr<BasicBlock>, N>>) -> Ptr<Ptr<BasicBlock>> {
    // --------
    __c.begin()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn begin_2<T: Copy>(__c: Vector<T>) -> Ptr<T> {
    // --------
    __c.begin()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn begin_small_zone_vector<T: Copy, const N: usize>(__c: Ptr<SmallZoneVector<T, N>>) -> Ptr<T> {
    // --------
    __c.begin()
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: usize> container_utils::Begin<__wrap_iter<Ptr<T>>, array<T, N>> for Ptr<array<T, N>> {
    #[inline(always)]
    unsafe fn begin(__c: Self) -> __wrap_iter<Ptr<T>> { begin_array::<T, N>(__c) }
}

#[cfg(feature = "unittests")]
rt::forward!(array_0<u8, 1> as container_utils::Begin<__wrap_iter<Ptr<u8>>, array_0<u8, 1>>: begin(__c: Self) -> __wrap_iter<Ptr<u8>> = begin_u8);

#[cfg(feature = "tests")]
impl<T: Copy> container_utils::Begin<Ptr<T>, initializer_list<T>> for initializer_list<T> {
    #[inline(always)]
    unsafe fn begin(__c: Self) -> Ptr<T> { begin_initializer_list::<T>(__c) }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<string> as container::Begin<string>: begin(__c: Self) -> __wrap_iter<Ptr<i8>> = begin_string);
#[cfg(feature = "unittests")]
rt::forward!(string_view as container::Begin<string_view>: begin(__c: Self) -> __wrap_iter<Ptr<i8>> = begin_string_view);

#[cfg(feature = "testing")]
impl<T: Copy> container_utils::Begin<__wrap_iter<Ptr<T>>, vector<T, allocator<T>>> for Ptr<vector<T, allocator<T>>> {
    #[inline(always)]
    unsafe fn begin(__c: Self) -> __wrap_iter<Ptr<T>> { begin_vector::<T>(__c) }
}

#[cfg(feature = "v8")]
impl<T: Copy> container_utils::Begin<Ptr<T>, Vector<T>> for Vector<T> {
    #[inline(always)]
    unsafe fn begin(__c: Self) -> Ptr<T> { begin_2::<T>(__c) }
}

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize> container_utils::Begin<Ptr<T>, SmallZoneVector<T, N>> for Ptr<SmallZoneVector<T, N>> {
    #[inline(always)]
    unsafe fn begin(__c: Self) -> Ptr<T> { begin_small_zone_vector::<T, N>(__c) }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<ZoneVector<Ptr<ShufflePackNode>>> as container_utils::Begin<Ptr<Ptr<ShufflePackNode>>, ZoneVector<Ptr<ShufflePackNode>>>: begin(__c: Self) -> Ptr<Ptr<ShufflePackNode>> = begin_shuffle_pack_node);

#[inline]
pub unsafe fn end_mut_u8(__c: span<u8>) -> __wrap_iter<Ptr<u8>> {
    // --------
    __c.end()
}

#[inline]
pub unsafe fn end_mut<T: Copy>(__c: Ptr<vector<T, allocator<T>>>) -> __wrap_iter<Ptr<T>> {
    // --------
    __c.end_mut()
}

#[inline]
pub unsafe fn end_mut_small_vector<T: Copy, const N: usize>(__c: Ptr<SmallVector<T, N>>) -> Ptr<T> {
    // --------
    __c.end_mut()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn end_mut_vector<T: Copy>(__c: Vector<T>) -> Ptr<T> {
    // --------
    __c.end()
}

#[inline]
pub unsafe fn end_mut_iterator_range<T: Copy>(__c: Ptr<iterator_range<T>>) -> T {
    // --------
    __c.end()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn end_mut_zone_vector<T: Copy>(__c: Ptr<ZoneVector<T>>) -> Ptr<T> {
    // --------
    __c.end_mut()
}

impl End<__wrap_iter<Ptr<u8>>> for span<u8> {
    #[inline(always)]
    unsafe fn end(__c: Self) -> __wrap_iter<Ptr<u8>> { end_mut_u8(__c) }
}

#[cfg(feature = "v8")]
impl<T: Copy> EndF64<__wrap_iter<Ptr<T>>> for Ptr<vector<T, allocator<T>>> {
    #[inline(always)]
    unsafe fn end(__c: Self) -> __wrap_iter<Ptr<T>> { end_mut::<T>(__c) }
}

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize> EndF64<Ptr<T>> for Ptr<SmallVector<T, N>> {
    #[inline(always)]
    unsafe fn end(__c: Self) -> Ptr<T> { end_mut_small_vector::<T, N>(__c) }
}

#[cfg(feature = "v8")]
impl<T: Copy> End<Ptr<T>> for Vector<T> {
    #[inline(always)]
    unsafe fn end(__c: Self) -> Ptr<T> { end_mut_vector::<T>(__c) }
}

#[cfg(feature = "v8")]
rt::forward!(iterator_range<Ptr<bool>> as End<Ptr<bool>>: end(__c: Self) -> Ptr<bool> = iterator::end);

#[inline]
pub unsafe fn end_array<T: Copy, const N: usize>(__c: Ptr<array<T, N>>) -> __wrap_iter<Ptr<T>> {
    // --------
    __c.end()
}

#[inline]
pub unsafe fn end_initializer_list<T: Copy>(__c: initializer_list<T>) -> Ptr<T> {
    // --------
    __c.end()
}

#[inline]
pub unsafe fn end_vector<T: Copy>(__c: Ptr<vector<T, allocator<T>>>) -> __wrap_iter<Ptr<T>> {
    // --------
    __c.end()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn end_basic_block<const N: usize>(__c: Ptr<SmallVector<Ptr<BasicBlock>, N>>) -> Ptr<Ptr<BasicBlock>> {
    // --------
    __c.end()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn end_2<T: Copy>(__c: Vector<T>) -> Ptr<T> {
    // --------
    __c.end()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn end_small_zone_vector<T: Copy, const N: usize>(__c: Ptr<SmallZoneVector<T, N>>) -> Ptr<T> {
    // --------
    __c.end()
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: usize> container_utils::End<__wrap_iter<Ptr<T>>, array<T, N>> for Ptr<array<T, N>> {
    #[inline(always)]
    unsafe fn end(__c: Self) -> __wrap_iter<Ptr<T>> { end_array::<T, N>(__c) }
}

#[cfg(feature = "unittests")]
rt::forward!(array_0<u8, 1> as container_utils::End<__wrap_iter<Ptr<u8>>, array_0<u8, 1>>: end(__c: Self) -> __wrap_iter<Ptr<u8>> = end_u8);

#[cfg(feature = "tests")]
impl<T: Copy> container_utils::End<Ptr<T>, initializer_list<T>> for initializer_list<T> {
    #[inline(always)]
    unsafe fn end(__c: Self) -> Ptr<T> { end_initializer_list::<T>(__c) }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<string> as container::End<string>: end(__c: Self) -> __wrap_iter<Ptr<i8>> = end_string);
#[cfg(feature = "unittests")]
rt::forward!(string_view as container::End<string_view>: end(__c: Self) -> __wrap_iter<Ptr<i8>> = end_string_view);

#[cfg(feature = "testing")]
impl<T: Copy> container_utils::End<__wrap_iter<Ptr<T>>, vector<T, allocator<T>>> for Ptr<vector<T, allocator<T>>> {
    #[inline(always)]
    unsafe fn end(__c: Self) -> __wrap_iter<Ptr<T>> { end_vector::<T>(__c) }
}

#[cfg(feature = "v8")]
impl<T: Copy> container_utils::End<Ptr<T>, Vector<T>> for Vector<T> {
    #[inline(always)]
    unsafe fn end(__c: Self) -> Ptr<T> { end_2::<T>(__c) }
}

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize> container_utils::End<Ptr<T>, SmallZoneVector<T, N>> for Ptr<SmallZoneVector<T, N>> {
    #[inline(always)]
    unsafe fn end(__c: Self) -> Ptr<T> { end_small_zone_vector::<T, N>(__c) }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<ZoneVector<Ptr<ShufflePackNode>>> as container_utils::End<Ptr<Ptr<ShufflePackNode>>, ZoneVector<Ptr<ShufflePackNode>>>: end(__c: Self) -> Ptr<Ptr<ShufflePackNode>> = end_value_shuffle_pack_node);

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn cbegin<T: Copy>(__c: Vector<T>) -> Ptr<T> { begin_2(__c) }

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn cend<T: Copy>(__c: Vector<T>) -> Ptr<T> { end_2(__c) }

#[inline]
pub unsafe fn __advance<T: Copy>(__i: Ptr<__list_iterator<T>>, mut __n: isize, p3: bidirectional_iterator_tag) {
    if __n >= 0 {
        while __n > 0 {
            __i.inc();
            __n -= 1;
        }
    } else {
        while __n < 0 {
            __i.dec();
            __n += 1;
        }
    }
}

#[inline]
pub unsafe fn __advance_tree_const_iterator<T: Copy, U: Copy>(
    __i: Ptr<__tree_const_iterator<T, Ptr<U>>>,
    mut __n: isize,
    p3: bidirectional_iterator_tag,
) {
    if __n >= 0 {
        while __n > 0 {
            __i.inc();
            __n -= 1;
        }
    } else {
        while __n < 0 {
            __i.dec();
            __n += 1;
        }
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __advance_write_iterator<T: Copy, const N: usize>(
    __i: Ptr<WriteIterator<T, N>>,
    mut __n: isize,
    p3: bidirectional_iterator_tag,
) {
    if __n >= 0 {
        while __n > 0 {
            __i.inc();
            __n -= 1;
        }
    } else {
        while __n < 0 {
            __i.dec();
            __n += 1;
        }
    }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<btree_iterator> as Advance<bidirectional_iterator_tag>: __advance(__i: Self, __n: isize, p3: bidirectional_iterator_tag) = __advance_value_u32);

impl<T: Copy> Advance<bidirectional_iterator_tag> for Ptr<__list_iterator<T>> {
    #[inline(always)]
    unsafe fn __advance(__i: Self, __n: isize, p3: bidirectional_iterator_tag) { __advance::<T>(__i, __n, p3) }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<MapConstIteratorPageMemoryRegion> as Advance<bidirectional_iterator_tag>: __advance(__i: Self, __n: isize, p3: bidirectional_iterator_tag) = __advance_value_str);

impl<T: Copy, U: Copy> Advance<bidirectional_iterator_tag> for Ptr<__tree_const_iterator<T, Ptr<U>>> {
    #[inline(always)]
    unsafe fn __advance(__i: Self, __n: isize, p3: bidirectional_iterator_tag) {
        __advance_tree_const_iterator::<T, U>(__i, __n, p3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize> Advance<bidirectional_iterator_tag> for Ptr<WriteIterator<T, N>> {
    #[inline(always)]
    unsafe fn __advance(__i: Self, __n: isize, p3: bidirectional_iterator_tag) {
        __advance_write_iterator::<T, N>(__i, __n, p3)
    }
}

#[inline]
pub unsafe fn __advance_random_access_iterator_tag<T: Copy>(
    __i: Ptr<Ptr<T>>,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    *__i.m() = (*__i).offset(__n);
}

#[inline]
pub unsafe fn __advance_random_access_iterator_tag_wrap_iter<T: Copy>(
    __i: Ptr<__wrap_iter<Ptr<T>>>,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    __i.add_assign(__n);
}

#[inline]
pub unsafe fn __advance_random_access_iterator_tag_ptr<T: Copy>(
    __i: Ptr<move_iterator<__wrap_iter<Ptr<T>>>>,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    __i.add_assign(__n);
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<LookupReturnIterator> as Advance<random_access_iterator_tag>: __advance(__i: Self, __n: isize, p3: random_access_iterator_tag) = __advance_value_random_access_iterator_tag_lookup_return_iterator);

impl<T: Copy> Advance<random_access_iterator_tag> for Ptr<Ptr<T>> {
    #[inline(always)]
    unsafe fn __advance(__i: Self, __n: isize, p3: random_access_iterator_tag) {
        __advance_random_access_iterator_tag::<T>(__i, __n, p3)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<__deque_iterator<PairDefaultForegroundTaskRunnerNestability>> as Advance<random_access_iterator_tag>: __advance(__i: Self, __n: isize, p3: random_access_iterator_tag) = __advance_value_random_access_iterator_tag_default_foreground_task_runner_nestability);

impl<T: Copy> Advance<random_access_iterator_tag> for Ptr<__wrap_iter<Ptr<T>>> {
    #[inline(always)]
    unsafe fn __advance(__i: Self, __n: isize, p3: random_access_iterator_tag) {
        __advance_random_access_iterator_tag_wrap_iter::<T>(__i, __n, p3)
    }
}

impl<T: Copy> Advance<random_access_iterator_tag> for Ptr<move_iterator<__wrap_iter<Ptr<T>>>> {
    #[inline(always)]
    unsafe fn __advance(__i: Self, __n: isize, p3: random_access_iterator_tag) {
        __advance_random_access_iterator_tag_ptr::<T>(__i, __n, p3)
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(Ptr<reverse_iterator<__wrap_iter<Ptr<string>>>> as Advance<random_access_iterator_tag>: __advance(__i: Self, __n: isize, p3: random_access_iterator_tag) = crate::src::torque::copies::lib::iterator::__advance);

pub trait Advance<T>: Sized {
    unsafe fn __advance(__i: Self, __n: isize, p3: T);
}

#[inline]
pub unsafe fn advance<_InputIter: Copy, T: Copy>(__i: Ptr<_InputIter>, __orig_n: isize)
where
    Ptr<_InputIter>: Advance<T>,
{
    let n = __orig_n;
    <Ptr<_InputIter> as Advance<T>>::__advance(__i, n, rt::zeroed::<T>());
}

// [range.iter.op.advance]

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __advance {
    pub _empty: u8,
}

impl __advance {
    /// Preconditions: Either `assignable_from<I&, S> || sized_sentinel_for<S, I>` is modeled, or [i, bound_sentinel)
    /// denotes a range.
    #[inline]
    pub unsafe fn call_ptr<T: Copy>(self, __i: Ptr<Ptr<T>>, __bound_sentinel: Ptr<T>) {
        // If `I` and `S` model `assignable_from<I&, S>`, equivalent to `i = std::move(bound_sentinel)`.
        // Otherwise, if `S` and `I` model `sized_sentinel_for<S, I>`, equivalent to `ranges::advance(i, bound_sentinel -
        // i)`.
        *__i.m() = __bound_sentinel;
    }
}

pub const ADVANCE: __advance = __advance { _empty: 0 };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct back_insert_iterator<_Container> {
    pub container: Ptr<_Container>,
}

impl<_Container: Copy> back_insert_iterator<_Container> {
    #[inline]
    pub unsafe fn new(__x: Ptr<_Container>) -> Self { Self { container: __x } }

    #[inline]
    pub unsafe fn deref(&self) -> Ptr<Self> { self.p() }

    #[inline]
    pub unsafe fn post_inc(&self, p1: i32) -> Self { *self }
}

impl back_insert_iterator<string> {
    #[inline]
    pub unsafe fn assign_copy(&self, __value: i8) -> Ptr<Self> {
        self.container.push_back(__value);
        self.p()
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> back_insert_iterator<vector<T, allocator<T>>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn assign_copy(&self, __value: T) -> Ptr<Self>
    where
        __split_buffer<T>: rt::Destroy,
        Ptr<T>: ConstructAtChunkSourceChunk<T, Ptr<T>, 0, 0, false>,
    {
        self.container.push_back_copy(__value);
        self.p()
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn assign(&self, __value: Ptr<T>) -> Ptr<Self>
    where
        __split_buffer<T>: rt::Destroy,
        Ptr<T>: ConstructAtChunkSourceChunk<Ptr<T>, T, 0, 0, false> + DestroyAt<()>,
    {
        self.container.push_back_move_2(__value);
        self.p()
    }
}

impl AssignWithValue<i8> for back_insert_iterator<string> {
    #[inline(always)]
    unsafe fn assign(&self, __value: i8) -> Ptr<back_insert_iterator<string>> {
        back_insert_iterator::<string>::assign_copy(self, __value)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy> AssignWithValue<T> for back_insert_iterator<vector<T, allocator<T>>>
where
    __split_buffer<T>: rt::Destroy,
    Ptr<T>: ConstructAtChunkSourceChunk<T, Ptr<T>, 0, 0, false>,
{
    #[inline(always)]
    unsafe fn assign(&self, __value: T) -> Ptr<back_insert_iterator<vector<T, allocator<T>>>> {
        back_insert_iterator::<vector<T, allocator<T>>>::assign_copy(self, __value)
    }
}

#[inline]
pub unsafe fn back_inserter<_Container: Copy>(__x: Ptr<_Container>) -> back_insert_iterator<_Container> {
    back_insert_iterator::new(__x)
}

#[inline]
pub unsafe fn data_mut<T: Copy, const N: usize>(__c: Ptr<array<T, N>>) -> Ptr<T> { __c.data_mut() }

#[inline]
pub unsafe fn data_mut_vector_2<T: Copy>(__c: Ptr<vector<T, allocator<T>>>) -> Ptr<T> { __c.data_mut() }

#[inline]
pub unsafe fn data_mut_small_vector<T: Copy, const N: usize>(__c: Ptr<SmallVector<T, N>>) -> Ptr<T> { __c.data_mut() }

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn data_mut_unique_array<T: Copy>(__c: Ptr<UniqueArray<T>>) -> Ptr<T> { __c.data() }

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn data_mut_vector<T: Copy>(__c: Vector<T>) -> Ptr<T> { __c.data() }

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn data_mut_direct_handle_small_vector<T: Copy, const N: usize, U: Copy>(
    __c: Ptr<DirectHandleSmallVector<T, N, U>>,
) -> Ptr<DirectHandle<T, U>> {
    __c.data()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn data_mut_small_zone_vector<T: Copy, const N: usize>(__c: Ptr<SmallZoneVector<T, N>>) -> Ptr<T> {
    __c.data()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn data_mut_zone_vector<T: Copy>(__c: Ptr<ZoneVector<T>>) -> Ptr<T> { __c.data_mut() }

#[cfg(feature = "unittests")]
rt::forward!(Ptr<array_0_3<NonTrivial, 8>> as Data<NonTrivial, array_0_3<NonTrivial, 8>>: data(__c: Self) -> Ptr<NonTrivial> = crate::test_::unittests::copies::lib::iterator::data);
#[cfg(feature = "tests")]
rt::forward!(Ptr<array_0_2<DirectHandle<Object, Handle<Object>>>> as Data<DirectHandle<Object, Handle<Object>>, array_0_2<DirectHandle<Object, Handle<Object>>>>: data(__c: Self) -> Ptr<DirectHandle<Object, Handle<Object>>> = crate::test_::shared::copies::lib::iterator::data);
#[cfg(feature = "v8")]
rt::forward!(Ptr<string> as Data<i8, string>: data(__c: Self) -> Ptr<i8> = data_mut_string);

#[cfg(feature = "v8")]
impl<T: Copy> Data<T, vector<T, allocator<T>>> for Ptr<vector<T, allocator<T>>> {
    #[inline(always)]
    unsafe fn data(__c: Self) -> Ptr<T> { data_mut_vector_2::<T>(__c) }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<LocalVector<Value>> as Data<Local<Value>, LocalVector<Value>>: data(__c: Self) -> Ptr<Local<Value>> = data_mut_value);

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize> Data<T, SmallVector<T, N>> for Ptr<SmallVector<T, N>> {
    #[inline(always)]
    unsafe fn data(__c: Self) -> Ptr<T> { data_mut_small_vector::<T, N>(__c) }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<ResizableBuffer> as Data<u8, ResizableBuffer>: data(__c: Self) -> Ptr<u8> = data_mut_u8_resizable_buffer);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, const N: usize> Data<DirectHandle<T, U>, DirectHandleSmallVector<T, N, U>>
    for Ptr<DirectHandleSmallVector<T, N, U>>
{
    #[inline(always)]
    unsafe fn data(__c: Self) -> Ptr<DirectHandle<T, U>> { data_mut_direct_handle_small_vector::<T, N, U>(__c) }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<DirectHandleVector<Object, Handle<Object>>> as Data<DirectHandle<Object, Handle<Object>>, DirectHandleVector<Object, Handle<Object>>>: data(__c: Self) -> Ptr<DirectHandle<Object, Handle<Object>>> = data_mut_object);

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize> Data<T, SmallZoneVector<T, N>> for Ptr<SmallZoneVector<T, N>> {
    #[inline(always)]
    unsafe fn data(__c: Self) -> Ptr<T> { data_mut_small_zone_vector::<T, N>(__c) }
}

#[cfg(feature = "v8")]
impl<T: Copy> Data<T, ZoneVector<T>> for Ptr<ZoneVector<T>> {
    #[inline(always)]
    unsafe fn data(__c: Self) -> Ptr<T> { data_mut_zone_vector::<T>(__c) }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<UsePositionVector> as Data<Ptr<UsePosition>, UsePositionVector>: data(__c: Self) -> Ptr<Ptr<UsePosition>> = data_mut_use_position_vector);
#[cfg(feature = "testing")]
rt::forward!(Ptr<ZoneBuffer> as Data<u8, ZoneBuffer>: data(__c: Self) -> Ptr<u8> = crate::test_::common::copies::lib::iterator::data);

#[inline]
pub unsafe fn data_array_2<T: Copy>(__c: array_0<T, 1>) -> Ptr<T> { __c.data() }

#[inline]
pub unsafe fn data_array<T: Copy, const N: usize>(__c: Ptr<array<T, N>>) -> Ptr<T> { __c.data() }

#[inline]
pub unsafe fn data_span<T: Copy>(__c: span<T>) -> Ptr<T> { __c.data() }

#[inline]
pub unsafe fn data<T: Copy>(__c: Ptr<vector<T, allocator<T>>>) -> Ptr<T> { __c.data() }

#[inline]
pub unsafe fn data_small_vector<T: Copy, const N: usize>(__c: Ptr<SmallVector<T, N>>) -> Ptr<T> { __c.data() }

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn data_unique_array<T: Copy>(__c: Ptr<UniqueArray<T>>) -> Ptr<T> { __c.data() }

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn data_vector<T: Copy>(__c: Vector<T>) -> Ptr<T> { __c.data() }

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn data_zone_vector<T: Copy>(__c: Ptr<ZoneVector<T>>) -> Ptr<T> { __c.data() }

#[cfg(feature = "v8")]
impl<T: Copy> Data<T, array_0<T, 1>> for array_0<T, 1> {
    #[inline(always)]
    unsafe fn data(__c: Self) -> Ptr<T> { data_array_2::<T>(__c) }
}

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize> Data<T, array<T, N>> for Ptr<array<T, N>> {
    #[inline(always)]
    unsafe fn data(__c: Self) -> Ptr<T> { data_array::<T, N>(__c) }
}

#[cfg(feature = "v8")]
impl<T: Copy> Data<T, span<T>> for span<T> {
    #[inline(always)]
    unsafe fn data(__c: Self) -> Ptr<T> { data_span::<T>(__c) }
}

#[cfg(feature = "v8")]
rt::forward!(string_view as Data<i8, string_view>: data(__c: Self) -> Ptr<i8> = data_string_view);

#[cfg(feature = "v8")]
impl<T: Copy> Data<T, UniqueArray<T>> for Ptr<UniqueArray<T>> {
    #[inline(always)]
    unsafe fn data(__c: Self) -> Ptr<T> { data_unique_array::<T>(__c) }
}

#[cfg(feature = "v8")]
impl<T: Copy> Data<T, Vector<T>> for Vector<T> {
    #[inline(always)]
    unsafe fn data(__c: Self) -> Ptr<T> { data_vector::<T>(__c) }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<UseIntervalVector> as Data<UseInterval, UseIntervalVector>: data(__c: Self) -> Ptr<UseInterval> = data_use_interval_vector);

#[inline]
pub unsafe fn data_2<_Tp: Copy, const SZ: usize>(__array: Ptr<[_Tp; SZ]>) -> Ptr<_Tp> { __array.cast() }

#[inline]
pub unsafe fn __distance_2<T: Copy>(__first: Ptr<T>, __last: Ptr<T>) -> isize { rt::ptr_diff(__last, __first) }

#[inline]
pub unsafe fn __distance<_RandIter: Copy, T: Copy>(__first: _RandIter, __last: _RandIter) -> isize
where
    _RandIter: SubWrapIter<T>,
{
    <_RandIter as SubWrapIter<T>>::sub(__last, __first)
}

#[inline]
pub unsafe fn __distance_move_iterator<T: Copy>(__first: move_iterator<T>, __last: move_iterator<T>) -> isize
where
    Ptr<move_iterator<T>>: Sub,
{
    <Ptr<move_iterator<T>> as Sub>::sub(__last.p(), __first.p())
}

pub trait Sub: Sized {
    unsafe fn sub(__x: Self, __y: Self) -> isize;
}

pub trait SubWrapIter<_Iter>: Sized {
    unsafe fn sub(__x: Self, __y: Self) -> isize;
}

#[cfg(feature = "v8")]
rt::forward!(LookupReturnIterator as Distance: __distance(__first: Self, __last: Self) -> isize = iterator::__distance);

impl<T: Copy> Distance for Ptr<T> {
    #[inline(always)]
    unsafe fn __distance(__first: Self, __last: Self) -> isize { __distance_2::<T>(__first, __last) }
}

#[cfg(feature = "unittests")]
rt::forward!(__bit_iterator<VectorBool, true> as Distance: __distance(__first: Self, __last: Self) -> isize = crate::test_::unittests::copies::lib::iterator::__distance);
#[cfg(feature = "redline")]
rt::forward!(__deque_iterator<string> as Distance: __distance(__first: Self, __last: Self) -> isize = crate::experimental::redline::copies::lib::iterator::__distance);

impl<T: Copy> Distance for __wrap_iter<Ptr<T>> {
    #[inline(always)]
    unsafe fn __distance(__first: Self, __last: Self) -> isize {
        __distance::<__wrap_iter<Ptr<T>>, Ptr<T>>(__first, __last)
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(reverse_iterator<__wrap_iter<Ptr<string>>> as Distance: __distance(__first: Self, __last: Self) -> isize = __distance::<reverse_iterator<__wrap_iter<Ptr<string>>>, __wrap_iter<Ptr<string>>>);

impl<T: Copy> Distance for move_iterator<T>
where
    Ptr<Self>: Sub,
{
    #[inline(always)]
    unsafe fn __distance(__first: Self, __last: Self) -> isize { __distance_move_iterator::<T>(__first, __last) }
}

#[inline]
pub unsafe fn __distance_3<T: Copy>(
    __first: raw_hash_set_iterator<FlatHashSetPolicy<T>, T>,
    __last: raw_hash_set_iterator<FlatHashSetPolicy<T>, T>,
) -> isize {
    let mut r: isize = 0;
    while ne_2(__first.p(), __last.p()) {
        r = r.wrapping_add(1);
        __first.inc();
    }
    r
}

#[inline]
pub unsafe fn __distance_usize(
    __first: __hash_const_iterator<Ptr<__hash_node<usize, usize>>>,
    __last: __hash_const_iterator<Ptr<__hash_node<usize, usize>>>,
) -> isize {
    let mut r: isize = 0;
    while ne_hash_const_iterator(__first, __last) {
        r = r.wrapping_add(1);
        __first.inc();
    }
    r
}

#[inline]
pub unsafe fn __distance_value_type<T: Copy, U: Copy, V: Copy>(
    __first: __map_iterator<__tree_iterator<__value_type<T, U>, Ptr<V>>>,
    __last: __map_iterator<__tree_iterator<__value_type<T, U>, Ptr<V>>>,
) -> isize {
    let mut r: isize = 0;
    while map::ne(__first, __last) {
        r = r.wrapping_add(1);
        __first.inc();
    }
    r
}

#[inline]
pub unsafe fn __distance_tree_const_iterator<T: Copy, U: Copy>(
    __first: __tree_const_iterator<T, Ptr<U>>,
    __last: __tree_const_iterator<T, Ptr<U>>,
) -> isize {
    let mut r: isize = 0;
    while ne_tree_const_iterator(__first, __last) {
        r = r.wrapping_add(1);
        __first.inc();
    }
    r
}

impl<T: Copy> DistanceRawHashSetIterator for raw_hash_set_iterator<FlatHashSetPolicy<T>, T> {
    #[inline(always)]
    unsafe fn __distance(__first: Self, __last: Self) -> isize { __distance_3::<T>(__first, __last) }
}

#[cfg(feature = "redline")]
rt::forward!(raw_hash_set_const_iterator<FlatHashSetPolicy<string_view>, string_view> as DistanceRawHashSetIterator: __distance(__first: Self, __last: Self) -> isize = __distance_const_iterator);
rt::forward!(__hash_const_iterator<Ptr<__hash_node<usize, usize>>> as DistanceRawHashSetIterator: __distance(__first: Self, __last: Self) -> isize = __distance_usize);
#[cfg(feature = "shell")]
rt::forward!(__hash_map_iterator<__hash_iterator<Ptr<HashNodeCounter>>> as DistanceRawHashSetIterator: __distance(__first: Self, __last: Self) -> isize = crate::src::d8::copies::lib::iterator::__distance);

impl<T: Copy, U: Copy, V: Copy> DistanceRawHashSetIterator
    for __map_iterator<__tree_iterator<__value_type<T, U>, Ptr<V>>>
{
    #[inline(always)]
    unsafe fn __distance(__first: Self, __last: Self) -> isize { __distance_value_type::<T, U, V>(__first, __last) }
}

impl<T: Copy, U: Copy> DistanceRawHashSetIterator for __tree_const_iterator<T, Ptr<U>> {
    #[inline(always)]
    unsafe fn __distance(__first: Self, __last: Self) -> isize {
        __distance_tree_const_iterator::<T, U>(__first, __last)
    }
}

#[cfg(feature = "v8")]
rt::forward!(ThreadedListBaseIterator<Variable> as DistanceRawHashSetIterator: __distance(__first: Self, __last: Self) -> isize = __distance_first_threaded_list_base_iterator);
#[cfg(feature = "v8")]
rt::forward!(ConstPageIterator as DistanceRawHashSetIterator: __distance(__first: Self, __last: Self) -> isize = __distance_first_const_page_iterator);
#[cfg(feature = "unittests")]
rt::forward!(SparseBitVectorIterator as DistanceRawHashSetIterator: __distance(__first: Self, __last: Self) -> isize = __distance_sparse_bit_vector_iterator);

pub trait Distance: Sized {
    unsafe fn __distance(__first: Self, __last: Self) -> isize;
}

pub trait DistanceRawHashSetIterator: Sized {
    unsafe fn __distance(__first: Self, __last: Self) -> isize;
}

#[inline]
pub unsafe fn distance<_InputIter: Copy>(__first: _InputIter, __last: _InputIter) -> isize
where
    _InputIter: Distance,
{
    <_InputIter as Distance>::__distance(__first, __last)
}

#[inline]
pub unsafe fn distance_2<_InputIter: Copy>(__first: _InputIter, __last: _InputIter) -> isize
where
    _InputIter: DistanceRawHashSetIterator,
{
    <_InputIter as DistanceRawHashSetIterator>::__distance(__first, __last)
}

// [range.iter.op.distance]

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __distance {
    pub _empty: u8,
}

pub const DISTANCE: __distance = __distance { _empty: 0 };

#[cfg(feature = "unittests")]
pub unsafe fn __libcpp_erase_if_container<const N: usize, const M: usize>(
    __c: Ptr<MapI32I32Allocator>,
    __pred: Ptr<KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_5<KnaMap_2<i32, i32, N, M>>>,
) -> usize {
    let old_size = __c.size();
    let last = __c.end_mut_3();
    let mut iter = __c.begin_mut_2();
    while map::ne(iter, last) {
        if __pred.call(iter.deref()) {
            iter = __c.erase_tree_iterator_2(iter);
        } else {
            iter.inc();
        }
    }
    old_size.wrapping_sub(__c.size())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct insert_iterator<_Container, T = __wrap_iter<Ptr<basic_string<i8, CharTraitsI8, BasicStringShortI8>>>> {
    pub container: Ptr<_Container>,
    pub iter: T,
}

#[cfg(feature = "v8")]
pub type InsertIteratorHeapObjectHeader = insert_iterator<
    SetHeapObjectHeader,
    __tree_const_iterator<Ptr<HeapObjectHeader>, Ptr<__tree_node<Ptr<HeapObjectHeader>, Ptr<HeapObjectHeader>>>>,
>;

pub type InsertIteratorString =
    insert_iterator<UnorderedSetString, __hash_const_iterator<Ptr<__hash_node<string, string>>>>;

impl<_Container: Copy, T: Copy> insert_iterator<_Container, T> {
    #[inline]
    pub unsafe fn new(__x: Ptr<_Container>, __i: T) -> Self { Self { container: __x, iter: __i } }

    #[inline]
    pub unsafe fn deref(&self) -> Ptr<Self> { self.p() }
}

#[cfg(feature = "testing")]
rt::forward!(InsertIteratorString as AssignWithValueString: assign(&self, __value: Ptr<string>) -> Ptr<InsertIteratorString> = Self::assign_string);
#[cfg(feature = "testing")]
rt::forward!(insert_iterator<vector<string, allocator<string>>> as AssignWithValueString: assign(&self, __value: Ptr<string>) -> Ptr<insert_iterator<vector<string, allocator<string>>>> = Self::assign_string);

#[inline]
pub unsafe fn inserter<_Container: Copy, T: Copy>(__x: Ptr<_Container>, __i: T) -> insert_iterator<_Container, T> {
    insert_iterator::new(__x, __i)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct istreambuf_iterator {
    pub __sbuf: Ptr<streambuf>,
}

impl istreambuf_iterator {
    #[inline]
    pub unsafe fn __test_for_eof(&self) -> bool {
        if !self.__sbuf.is_null() && CharTraitsI8::eq_int_type(self.__sbuf.sgetc(), CharTraitsI8::eof()) {
            self.m().__sbuf = Ptr::null();
        }
        self.__sbuf.is_null()
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { __sbuf: Ptr::null() } }

    #[inline]
    pub unsafe fn from_istream(__s: Ptr<istream>) -> Self {
        Self { __sbuf: rt::virtual_base::<istream, ios>(__s, -3).rdbuf() }
    }

    #[inline]
    pub unsafe fn deref(&self) -> i8 { self.__sbuf.sgetc() as i8 }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        self.__sbuf.sbumpc();
        self.p()
    }

    #[inline]
    pub unsafe fn equal(&self, __b: Ptr<Self>) -> bool { self.__test_for_eof() == __b.__test_for_eof() }
}

#[inline]
pub unsafe fn eq(__a: Ptr<istreambuf_iterator>, __b: Ptr<istreambuf_iterator>) -> bool { __a.equal(__b) }

// [iterator.cust.move]

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __fn {
    pub _empty: u8,
}

impl __fn {
    // NOLINTEND(libcpp-robust-against-adl)

    #[inline]
    pub unsafe fn call<T: Copy>(self, __i: Ptr<T>) -> Ptr<T> { __i }

    #[inline]
    pub unsafe fn call_ptr___wrap_iter<T: Copy>(self, __i: __wrap_iter<Ptr<T>>) -> Ptr<T> { __i.deref() }
}

impl<T: Copy, U: Copy> Call<Ptr<T>, T, Ptr<U>> for __fn {
    #[inline(always)]
    unsafe fn call(&self, __i: Ptr<T>) -> Ptr<T> { __fn::call::<T>(*self, __i) }
}

impl<T: Copy> Call<__wrap_iter<Ptr<T>>, T, Ptr<__wrap_iter<Ptr<T>>>> for __fn {
    #[inline(always)]
    unsafe fn call(&self, __i: __wrap_iter<Ptr<T>>) -> Ptr<T> { __fn::call_ptr___wrap_iter::<T>(*self, __i) }
}

pub const ITER_MOVE: __fn = __fn { _empty: 0 };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IterSwapFn {
    pub _empty: u8,
}

impl IterSwapFn {
    // NOLINTEND(libcpp-robust-against-adl)

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call<T: Copy>(self, __x: Ptr<T>, __y: Ptr<T>)
    where
        concepts::__fn: CallWithValue<T>,
    {
        <concepts::__fn as CallWithValue<T>>::call(&SWAP, __x, __y);
    }
}

pub trait CallWithValue<_Tp>: Sized {
    unsafe fn call(&self, __x: Ptr<_Tp>, __y: Ptr<_Tp>);
}

pub const ITER_SWAP: IterSwapFn = IterSwapFn { _empty: 0 };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct input_iterator_tag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct forward_iterator_tag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bidirectional_iterator_tag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct random_access_iterator_tag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator<_Iter> {
    pub __current: _Iter,
}

pub type MoveIteratorTask = move_iterator<__wrap_iter<Ptr<unique_ptr<Task, default_delete<Task>>>>>;

#[cfg(feature = "v8")]
pub type MoveIteratorSourceTextModule = move_iterator<
    Ptr<
        Ptr<
            Handle_2<
                InState2<
                    SourceTextModule,
                    { ModuleStatus::EvaluatingAsync as i32 },
                    { ModuleStatus::Evaluated as i32 },
                >,
            >,
        >,
    >,
>;

impl<_Iter: Copy> move_iterator<_Iter> {
    #[inline]
    pub unsafe fn new(__i: _Iter) -> Self { Self { __current: __i } }

    #[inline]
    pub unsafe fn base(&self) -> Ptr<_Iter> { self.__current.p() }

    #[inline]
    pub unsafe fn deref<T: Copy>(&self) -> Ptr<T>
    where
        __fn: Call<_Iter, T, Ptr<_Iter>>,
    {
        <__fn as Call<_Iter, T, Ptr<_Iter>>>::call(&ITER_MOVE, self.__current)
    }
}

impl<T: Copy> move_iterator<Ptr<T>> {
    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        self.m().__current = self.__current.add(1);
        self.p()
    }
}

impl<T: Copy> move_iterator<__wrap_iter<Ptr<T>>> {
    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        self.__current.inc();
        self.p()
    }

    #[inline]
    pub unsafe fn add(self, __n: isize) -> Self { Self::new(self.__current.add(__n)) }

    #[inline]
    pub unsafe fn add_assign(&self, __n: isize) -> Ptr<Self> {
        self.__current.add_assign(__n);
        self.p()
    }
}

impl<T: Copy> Inc for move_iterator<Ptr<T>> {
    #[inline(always)]
    unsafe fn inc(&self) -> Ptr<move_iterator<Ptr<T>>> { move_iterator::<Ptr<T>>::inc(self) }
}

impl<T: Copy> Inc for move_iterator<__wrap_iter<Ptr<T>>> {
    #[inline(always)]
    unsafe fn inc(&self) -> Ptr<move_iterator<__wrap_iter<Ptr<T>>>> { move_iterator::<__wrap_iter<Ptr<T>>>::inc(self) }
}

pub trait Call<T, U, _Ip>: Sized {
    unsafe fn call(&self, __i: T) -> Ptr<U>;
}

#[inline]
pub unsafe fn eq_ptr<T: Copy>(
    __x: Ptr<move_iterator<__wrap_iter<Ptr<T>>>>,
    __y: Ptr<move_iterator<__wrap_iter<Ptr<T>>>>,
) -> bool {
    eq_wrap_iter(*__x.base(), *__y.base())
}

#[inline]
pub unsafe fn sub<T: Copy>(__x: Ptr<move_iterator<Ptr<T>>>, __y: Ptr<move_iterator<Ptr<T>>>) -> isize {
    rt::ptr_diff(*__x.base(), *__y.base())
}

#[inline]
pub unsafe fn sub_ptr___wrap_iter<T: Copy>(
    __x: Ptr<move_iterator<__wrap_iter<Ptr<T>>>>,
    __y: Ptr<move_iterator<__wrap_iter<Ptr<T>>>>,
) -> isize {
    sub_wrap_iter(*__x.base(), *__y.base())
}

impl<T: Copy> Sub for Ptr<move_iterator<Ptr<T>>> {
    #[inline(always)]
    unsafe fn sub(__x: Self, __y: Self) -> isize { sub::<T>(__x, __y) }
}

impl<T: Copy> Sub for Ptr<move_iterator<__wrap_iter<Ptr<T>>>> {
    #[inline(always)]
    unsafe fn sub(__x: Self, __y: Self) -> isize { sub_ptr___wrap_iter::<T>(__x, __y) }
}

#[inline]
pub unsafe fn make_move_iterator<T: Copy>(__i: __wrap_iter<Ptr<T>>) -> move_iterator<__wrap_iter<Ptr<T>>> {
    move_iterator::new(__i)
}

#[inline]
pub unsafe fn next<_InputIter: Copy, T: Copy>(mut __x: _InputIter, __n: isize) -> _InputIter
where
    Ptr<_InputIter>: Advance<T>,
{
    advance::<_, T>(__x.p(), __n);
    __x
}

// [range.iter.op.next]

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __next {
    pub _empty: u8,
}

impl __next {
    #[inline]
    pub unsafe fn call<T: Copy>(self, mut __x: Ptr<T>, __bound_sentinel: Ptr<T>) -> Ptr<T> {
        ADVANCE.call_ptr(__x.p(), __bound_sentinel);
        __x
    }
}

pub const NEXT: __next = __next { _empty: 0 };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ostreambuf_iterator {
    pub __sbuf: Ptr<streambuf>,
}

impl ostreambuf_iterator {
    #[inline]
    pub unsafe fn new(__s: Ptr<ostream>) -> Self { Self { __sbuf: rt::virtual_base::<ostream, ios>(__s, -3).rdbuf() } }

    #[inline]
    pub unsafe fn failed(self) -> bool { self.__sbuf.is_null() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpecializedAlgorithmStr {
    pub _empty: u8,
}

impl SpecializedAlgorithmStr {
    #[inline]
    pub unsafe fn call(
        __first: Ptr<i8>,
        __last: Ptr<i8>,
        mut __result: ostreambuf_iterator,
    ) -> __in_out_result<Ptr<i8>, ostreambuf_iterator> {
        let size: isize = rt::ptr_diff(__last, __first);
        if !__result.__sbuf.is_null() && size > 0 {
            if __result.__sbuf.sputn(__first, rt::ptr_diff(__last, __first)) != size {
                __result.__sbuf = Ptr::null();
            }
        }
        __in_out_result::<Ptr<i8>, ostreambuf_iterator> { __in: __last, __out: __result }
    }
}

impl CallWithFirstBitset<Ptr<i8>, ostreambuf_iterator> for SpecializedAlgorithmStr {
    #[inline(always)]
    unsafe fn call(
        __first: Ptr<i8>,
        __last: Ptr<i8>,
        __result: ostreambuf_iterator,
    ) -> __in_out_result<Ptr<i8>, ostreambuf_iterator> {
        SpecializedAlgorithmStr::call(__first, __last, __result)
    }
}

#[inline]
pub unsafe fn prev_with_n<_InputIter: Copy, T: Copy>(mut __x: _InputIter, __n: isize) -> _InputIter
where
    Ptr<_InputIter>: Advance<T>,
{
    advance::<_, T>(__x.p(), __n.wrapping_neg());
    __x
}

/// LWG 3197
/// It is unclear what the implications of "BidirectionalIterator" in the standard are.
/// However, calling std::prev(non-bidi-iterator) is obviously an error and we should catch it at compile time.
#[inline]
pub unsafe fn prev<_InputIter: Copy, T: Copy>(__it: _InputIter) -> _InputIter
where
    Ptr<_InputIter>: Advance<T>,
{
    prev_with_n::<_, T>(__it, 1)
}

#[inline]
pub unsafe fn rbegin<_Tp: Copy>(__array: Ptr<[_Tp; 6]>) -> reverse_iterator<Ptr<_Tp>> {
    reverse_iterator::new(__array.cast::<_Tp>().add(6))
}

#[inline]
pub unsafe fn rend<_Tp: Copy>(__array: Ptr<[_Tp; 6]>) -> reverse_iterator<Ptr<_Tp>> {
    reverse_iterator::<Ptr<_Tp>>::new(__array.cast())
}

#[cfg(feature = "builtins")]
rt::forward!(initializer_list<Register> as Rbegin<reverse_iterator<Ptr<Register>>, Register>: rbegin(__il: Self) -> reverse_iterator<Ptr<Register>> = crate::src::builtins::copies::lib::iterator::rbegin);
#[cfg(feature = "builtins")]
rt::forward!(initializer_list<Register> as Rend<reverse_iterator<Ptr<Register>>, Register>: rend(__il: Self) -> reverse_iterator<Ptr<Register>> = crate::src::builtins::copies::lib::iterator::rend);

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn rbegin_mut_segmented_table_segment<T: Copy, const N: usize>(
    __c: Ptr<
        set<
            SegmentedTableSegment<T, N>,
            less<SegmentedTableSegment<T, N>>,
            allocator<SegmentedTableSegment<T, N>>,
            __tree<
                SegmentedTableSegment<T, N>,
                less<SegmentedTableSegment<T, N>>,
                allocator<SegmentedTableSegment<T, N>>,
            >,
        >,
    >,
) -> reverse_iterator<__tree_const_iterator<SegmentedTableSegment<T, N>, Ptr<__tree_node_2<SegmentedTableSegment<T, N>>>>>
{
    // --------
    __c.rbegin_mut()
}

#[inline]
pub unsafe fn rbegin_mut_vector_2<T: Copy>(__c: Ptr<vector<T, allocator<T>>>) -> reverse_iterator<__wrap_iter<Ptr<T>>> {
    // --------
    __c.rbegin_mut()
}

#[inline]
pub unsafe fn rbegin_mut_small_vector<T: Copy, const N: usize>(
    __c: Ptr<SmallVector<T, N>>,
) -> reverse_iterator<Ptr<T>> {
    // --------
    __c.rbegin_mut()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn rbegin_mut_vector<T: Copy>(__c: Vector<T>) -> reverse_iterator<Ptr<T>> {
    // --------
    __c.rbegin()
}

#[inline]
pub unsafe fn rbegin_mut_iterator_range<T: Copy>(__c: Ptr<iterator_range<T>>) -> reverse_iterator<T> {
    // --------
    __c.rbegin()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn rbegin_mut<T: Copy>(__c: Ptr<ZoneVector<T>>) -> reverse_iterator<Ptr<T>> {
    // --------
    __c.rbegin_mut()
}

#[cfg(feature = "torque_base")]
rt::forward!(Ptr<MapSymbolString> as Rbegin<reverse_iterator<MapIteratorSymbol>, MapSymbolString>: rbegin(__c: Self) -> reverse_iterator<MapIteratorSymbol> = crate::src::torque::copies::lib::iterator::rbegin);

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize>
    Rbegin<
        reverse_iterator<
            __tree_const_iterator<SegmentedTableSegment<T, N>, Ptr<__tree_node_2<SegmentedTableSegment<T, N>>>>,
        >,
        set<
            SegmentedTableSegment<T, N>,
            less<SegmentedTableSegment<T, N>>,
            allocator<SegmentedTableSegment<T, N>>,
            __tree<
                SegmentedTableSegment<T, N>,
                less<SegmentedTableSegment<T, N>>,
                allocator<SegmentedTableSegment<T, N>>,
            >,
        >,
    >
    for Ptr<
        set<
            SegmentedTableSegment<T, N>,
            less<SegmentedTableSegment<T, N>>,
            allocator<SegmentedTableSegment<T, N>>,
            __tree<
                SegmentedTableSegment<T, N>,
                less<SegmentedTableSegment<T, N>>,
                allocator<SegmentedTableSegment<T, N>>,
            >,
        >,
    >
{
    #[inline(always)]
    unsafe fn rbegin(
        __c: Self,
    ) -> reverse_iterator<
        __tree_const_iterator<SegmentedTableSegment<T, N>, Ptr<__tree_node_2<SegmentedTableSegment<T, N>>>>,
    > {
        rbegin_mut_segmented_table_segment::<T, N>(__c)
    }
}

impl<T: Copy> Rbegin<reverse_iterator<__wrap_iter<Ptr<T>>>, vector<T, allocator<T>>> for Ptr<vector<T, allocator<T>>> {
    #[inline(always)]
    unsafe fn rbegin(__c: Self) -> reverse_iterator<__wrap_iter<Ptr<T>>> { rbegin_mut_vector_2::<T>(__c) }
}

impl<T: Copy, const N: usize> Rbegin<reverse_iterator<Ptr<T>>, SmallVector<T, N>> for Ptr<SmallVector<T, N>> {
    #[inline(always)]
    unsafe fn rbegin(__c: Self) -> reverse_iterator<Ptr<T>> { rbegin_mut_small_vector::<T, N>(__c) }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<UniqueArray<ValueType>> as Rbegin<reverse_iterator<Ptr<ValueType>>, UniqueArray<ValueType>>: rbegin(__c: Self) -> reverse_iterator<Ptr<ValueType>> = rbegin_mut_value_type);

#[cfg(feature = "v8")]
impl<T: Copy> Rbegin<reverse_iterator<Ptr<T>>, Vector<T>> for Vector<T> {
    #[inline(always)]
    unsafe fn rbegin(__c: Self) -> reverse_iterator<Ptr<T>> { rbegin_mut_vector::<T>(__c) }
}

impl<T: Copy> Rbegin<reverse_iterator<T>, iterator_range<T>> for Ptr<iterator_range<T>> {
    #[inline(always)]
    unsafe fn rbegin(__c: Self) -> reverse_iterator<T> { rbegin_mut_iterator_range::<T>(__c) }
}

#[cfg(feature = "v8")]
rt::forward!(iterator_range<RepeatIterator> as Rbegin<reverse_iterator<RepeatIterator>, iterator_range<RepeatIterator>>: rbegin(__c: Self) -> reverse_iterator<RepeatIterator> = rbegin_mut_register_repeat_iterator);
#[cfg(feature = "v8")]
rt::forward!(Ptr<SmallZoneVector<LiftoffVarState, 16>> as Rbegin<reverse_iterator<Ptr<LiftoffVarState>>, SmallZoneVector<LiftoffVarState, 16>>: rbegin(__c: Self) -> reverse_iterator<Ptr<LiftoffVarState>> = rbegin_mut_liftoff_var_state);

#[cfg(feature = "v8")]
impl<T: Copy> Rbegin<reverse_iterator<Ptr<T>>, ZoneVector<T>> for Ptr<ZoneVector<T>> {
    #[inline(always)]
    unsafe fn rbegin(__c: Self) -> reverse_iterator<Ptr<T>> { rbegin_mut::<T>(__c) }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<Graph> as Rbegin<reverse_iterator<Ptr<Ptr<BasicBlock>>>, Graph>: rbegin(__c: Self) -> reverse_iterator<Ptr<Ptr<BasicBlock>>> = rbegin_mut_graph);

#[inline]
pub unsafe fn rbegin_value<T: Copy>(__c: Ptr<vector<T, allocator<T>>>) -> reverse_iterator<__wrap_iter<Ptr<T>>> {
    // --------
    __c.rbegin()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn rbegin_value_block(__c: iterator_range<DerefPtrIterator>) -> reverse_iterator<DerefPtrIterator> {
    // --------
    __c.rbegin_2()
}

#[inline]
pub unsafe fn rbegin_value_iterator_range<T: Copy>(__c: Ptr<iterator_range<T>>) -> reverse_iterator<T> {
    // --------
    __c.rbegin()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn rbegin_value_reg_list_base<T: Copy>(__c: RegListBase<T>) -> RegListBaseReverseIterator<T> {
    // --------
    __c.rbegin()
}

#[cfg(feature = "v8")]
impl RbeginOpIndexIterator<DerefPtrIterator, iterator_range<DerefPtrIterator>> for iterator_range<DerefPtrIterator> {
    #[inline(always)]
    unsafe fn rbegin(__c: Self) -> reverse_iterator<DerefPtrIterator> { rbegin_value_block(__c) }
}

impl<T: Copy> RbeginOpIndexIterator<T, iterator_range<T>> for Ptr<iterator_range<T>> {
    #[inline(always)]
    unsafe fn rbegin(__c: Self) -> reverse_iterator<T> { rbegin_value_iterator_range::<T>(__c) }
}

#[cfg(feature = "v8")]
impl<T: Copy> Rbegin<RegListBaseReverseIterator<T>, RegListBase<T>> for RegListBase<T> {
    #[inline(always)]
    unsafe fn rbegin(__c: Self) -> RegListBaseReverseIterator<T> { rbegin_value_reg_list_base::<T>(__c) }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn rend_mut_segmented_table_segment<T: Copy, const N: usize>(
    __c: Ptr<
        set<
            SegmentedTableSegment<T, N>,
            less<SegmentedTableSegment<T, N>>,
            allocator<SegmentedTableSegment<T, N>>,
            __tree<
                SegmentedTableSegment<T, N>,
                less<SegmentedTableSegment<T, N>>,
                allocator<SegmentedTableSegment<T, N>>,
            >,
        >,
    >,
) -> reverse_iterator<__tree_const_iterator<SegmentedTableSegment<T, N>, Ptr<__tree_node_2<SegmentedTableSegment<T, N>>>>>
{
    // --------
    __c.rend_mut()
}

#[inline]
pub unsafe fn rend_mut_vector_2<T: Copy>(__c: Ptr<vector<T, allocator<T>>>) -> reverse_iterator<__wrap_iter<Ptr<T>>> {
    // --------
    __c.rend_mut()
}

#[inline]
pub unsafe fn rend_mut_small_vector<T: Copy, const N: usize>(__c: Ptr<SmallVector<T, N>>) -> reverse_iterator<Ptr<T>> {
    // --------
    __c.rend_mut()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn rend_mut_vector<T: Copy>(__c: Vector<T>) -> reverse_iterator<Ptr<T>> {
    // --------
    __c.rend()
}

#[inline]
pub unsafe fn rend_mut_iterator_range<T: Copy>(__c: Ptr<iterator_range<T>>) -> reverse_iterator<T> {
    // --------
    __c.rend()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn rend_mut<T: Copy>(__c: Ptr<ZoneVector<T>>) -> reverse_iterator<Ptr<T>> {
    // --------
    __c.rend_mut()
}

#[cfg(feature = "torque_base")]
rt::forward!(Ptr<MapSymbolString> as Rend<reverse_iterator<MapIteratorSymbol>, MapSymbolString>: rend(__c: Self) -> reverse_iterator<MapIteratorSymbol> = crate::src::torque::copies::lib::iterator::rend);

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize>
    Rend<
        reverse_iterator<
            __tree_const_iterator<SegmentedTableSegment<T, N>, Ptr<__tree_node_2<SegmentedTableSegment<T, N>>>>,
        >,
        set<
            SegmentedTableSegment<T, N>,
            less<SegmentedTableSegment<T, N>>,
            allocator<SegmentedTableSegment<T, N>>,
            __tree<
                SegmentedTableSegment<T, N>,
                less<SegmentedTableSegment<T, N>>,
                allocator<SegmentedTableSegment<T, N>>,
            >,
        >,
    >
    for Ptr<
        set<
            SegmentedTableSegment<T, N>,
            less<SegmentedTableSegment<T, N>>,
            allocator<SegmentedTableSegment<T, N>>,
            __tree<
                SegmentedTableSegment<T, N>,
                less<SegmentedTableSegment<T, N>>,
                allocator<SegmentedTableSegment<T, N>>,
            >,
        >,
    >
{
    #[inline(always)]
    unsafe fn rend(
        __c: Self,
    ) -> reverse_iterator<
        __tree_const_iterator<SegmentedTableSegment<T, N>, Ptr<__tree_node_2<SegmentedTableSegment<T, N>>>>,
    > {
        rend_mut_segmented_table_segment::<T, N>(__c)
    }
}

impl<T: Copy> Rend<reverse_iterator<__wrap_iter<Ptr<T>>>, vector<T, allocator<T>>> for Ptr<vector<T, allocator<T>>> {
    #[inline(always)]
    unsafe fn rend(__c: Self) -> reverse_iterator<__wrap_iter<Ptr<T>>> { rend_mut_vector_2::<T>(__c) }
}

impl<T: Copy, const N: usize> Rend<reverse_iterator<Ptr<T>>, SmallVector<T, N>> for Ptr<SmallVector<T, N>> {
    #[inline(always)]
    unsafe fn rend(__c: Self) -> reverse_iterator<Ptr<T>> { rend_mut_small_vector::<T, N>(__c) }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<UniqueArray<ValueType>> as Rend<reverse_iterator<Ptr<ValueType>>, UniqueArray<ValueType>>: rend(__c: Self) -> reverse_iterator<Ptr<ValueType>> = rend_mut_value_type);

#[cfg(feature = "v8")]
impl<T: Copy> Rend<reverse_iterator<Ptr<T>>, Vector<T>> for Vector<T> {
    #[inline(always)]
    unsafe fn rend(__c: Self) -> reverse_iterator<Ptr<T>> { rend_mut_vector::<T>(__c) }
}

impl<T: Copy> Rend<reverse_iterator<T>, iterator_range<T>> for Ptr<iterator_range<T>> {
    #[inline(always)]
    unsafe fn rend(__c: Self) -> reverse_iterator<T> { rend_mut_iterator_range::<T>(__c) }
}

#[cfg(feature = "v8")]
rt::forward!(iterator_range<RepeatIterator> as Rend<reverse_iterator<RepeatIterator>, iterator_range<RepeatIterator>>: rend(__c: Self) -> reverse_iterator<RepeatIterator> = rend_mut_register_repeat_iterator);
#[cfg(feature = "v8")]
rt::forward!(Ptr<SmallZoneVector<LiftoffVarState, 16>> as Rend<reverse_iterator<Ptr<LiftoffVarState>>, SmallZoneVector<LiftoffVarState, 16>>: rend(__c: Self) -> reverse_iterator<Ptr<LiftoffVarState>> = rend_mut_liftoff_var_state);

#[cfg(feature = "v8")]
impl<T: Copy> Rend<reverse_iterator<Ptr<T>>, ZoneVector<T>> for Ptr<ZoneVector<T>> {
    #[inline(always)]
    unsafe fn rend(__c: Self) -> reverse_iterator<Ptr<T>> { rend_mut::<T>(__c) }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<Graph> as Rend<reverse_iterator<Ptr<Ptr<BasicBlock>>>, Graph>: rend(__c: Self) -> reverse_iterator<Ptr<Ptr<BasicBlock>>> = rend_mut_graph);

#[inline]
pub unsafe fn rend_value<T: Copy>(__c: Ptr<vector<T, allocator<T>>>) -> reverse_iterator<__wrap_iter<Ptr<T>>> {
    // --------
    __c.rend()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn rend_value_block(__c: iterator_range<DerefPtrIterator>) -> reverse_iterator<DerefPtrIterator> {
    // --------
    __c.rend_2()
}

#[inline]
pub unsafe fn rend_value_iterator_range<T: Copy>(__c: Ptr<iterator_range<T>>) -> reverse_iterator<T> {
    // --------
    __c.rend()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn rend_value_reg_list_base<T: Copy>(__c: RegListBase<T>) -> RegListBaseReverseIterator<T> {
    // --------
    __c.rend()
}

#[cfg(feature = "v8")]
impl RendOpIndexIterator<DerefPtrIterator, iterator_range<DerefPtrIterator>> for iterator_range<DerefPtrIterator> {
    #[inline(always)]
    unsafe fn rend(__c: Self) -> reverse_iterator<DerefPtrIterator> { rend_value_block(__c) }
}

impl<T: Copy> RendOpIndexIterator<T, iterator_range<T>> for Ptr<iterator_range<T>> {
    #[inline(always)]
    unsafe fn rend(__c: Self) -> reverse_iterator<T> { rend_value_iterator_range::<T>(__c) }
}

#[cfg(feature = "v8")]
impl<T: Copy> Rend<RegListBaseReverseIterator<T>, RegListBase<T>> for RegListBase<T> {
    #[inline(always)]
    unsafe fn rend(__c: Self) -> RegListBaseReverseIterator<T> { rend_value_reg_list_base::<T>(__c) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator<_Iter> {
    pub current: _Iter,
}

#[cfg(feature = "v8")]
pub type ReverseIteratorCpuProfile =
    reverse_iterator<__wrap_iter<Ptr<unique_ptr<CpuProfile, default_delete<CpuProfile>>>>>;

pub type ReverseIteratorI32 = reverse_iterator<__wrap_iter<Ptr<vector<i32, allocator<i32>>>>>;

pub type ReverseIteratorU8 = reverse_iterator<Ptr<pair<span<u8>, span<u8>>>>;

#[cfg(feature = "unittests")]
pub type ReverseIteratorLogEntry = reverse_iterator<Ptr<LogEntry<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>>>;

impl<_Iter: Copy> reverse_iterator<_Iter> {
    #[inline]
    pub unsafe fn new(__x: _Iter) -> Self { Self { current: __x } }

    #[inline]
    pub unsafe fn base(self) -> _Iter { self.current }
}

impl<T: Copy> reverse_iterator<Ptr<T>> {
    #[inline]
    pub unsafe fn deref(self) -> Ptr<T> {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }

    #[inline]
    pub unsafe fn arrow(self) -> Ptr<T> {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        self.m().current = self.current.sub(1);
        self.p()
    }

    #[inline]
    pub unsafe fn dec(&self) -> Ptr<Self> {
        self.m().current = self.current.add(1);
        self.p()
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize>
    reverse_iterator<
        __tree_const_iterator<SegmentedTableSegment<T, N>, Ptr<__tree_node_2<SegmentedTableSegment<T, N>>>>,
    >
{
    #[inline]
    pub unsafe fn deref(self) -> Ptr<SegmentedTableSegment<T, N>> {
        let tmp = self.current;
        (*tmp.dec()).deref()
    }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        self.current.dec();
        self.p()
    }
}

impl<T: Copy> reverse_iterator<__wrap_iter<Ptr<T>>> {
    #[inline]
    pub unsafe fn deref(self) -> Ptr<T> {
        let tmp = self.current;
        (*tmp.dec()).deref()
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn arrow(self) -> Ptr<T> {
        let tmp = self.current;
        tmp.dec();
        tmp.arrow()
    }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        self.current.dec();
        self.p()
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> reverse_iterator<transform_view_iterator<T>> {
    #[inline]
    pub unsafe fn deref(self) -> Input
    where
        transform_view_iterator<T>: Deref,
    {
        let tmp = self.current;
        <transform_view_iterator<T> as Deref>::deref(&(*tmp.dec()))
    }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        self.current.dec();
        self.p()
    }
}

#[cfg(feature = "v8")]
impl reverse_iterator<DerefPtrIterator> {
    #[inline]
    pub unsafe fn deref(self) -> Ptr<Block> {
        let tmp = self.current;
        (*tmp.dec()).deref()
    }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        self.current.dec();
        self.p()
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize> reverse_iterator<WriteIterator<T, N>> {
    #[inline]
    pub unsafe fn arrow(self) -> Ptr<T> {
        let tmp = self.current;
        tmp.dec();
        tmp.arrow()
    }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        self.current.dec();
        self.p()
    }
}

#[cfg(feature = "v8")]
impl reverse_iterator<OperationIterator> {
    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        self.current.dec();
        self.p()
    }
}

impl<T: Copy> algorithm::Deref<T> for reverse_iterator<Ptr<T>> {
    #[inline(always)]
    unsafe fn deref(&self) -> Ptr<T> { reverse_iterator::<Ptr<T>>::deref(*self) }
}

impl<T: Copy> algorithm::Deref<T> for reverse_iterator<__wrap_iter<Ptr<T>>> {
    #[inline(always)]
    unsafe fn deref(&self) -> Ptr<T> { reverse_iterator::<__wrap_iter<Ptr<T>>>::deref(*self) }
}

impl<T: Copy> algorithm::Inc for reverse_iterator<Ptr<T>> {
    #[inline(always)]
    unsafe fn inc(&self) -> Ptr<reverse_iterator<Ptr<T>>> { reverse_iterator::<Ptr<T>>::inc(self) }
}

impl<T: Copy> algorithm::Inc for reverse_iterator<__wrap_iter<Ptr<T>>> {
    #[inline(always)]
    unsafe fn inc(&self) -> Ptr<reverse_iterator<__wrap_iter<Ptr<T>>>> {
        reverse_iterator::<__wrap_iter<Ptr<T>>>::inc(self)
    }
}

#[inline]
pub unsafe fn eq_reverse_iterator_ptr<T: Copy>(__x: reverse_iterator<Ptr<T>>, __y: reverse_iterator<Ptr<T>>) -> bool {
    __x.base() == __y.base()
}

#[inline]
pub unsafe fn eq_reverse_iterator<T: Copy>(
    __x: reverse_iterator<__wrap_iter<Ptr<T>>>,
    __y: reverse_iterator<__wrap_iter<Ptr<T>>>,
) -> bool {
    eq_wrap_iter::<T>(__x.base(), __y.base())
}

impl<T: Copy> EqI8 for reverse_iterator<Ptr<T>> {
    #[inline(always)]
    unsafe fn eq(__x: Self, __y: Self) -> bool { eq_reverse_iterator_ptr::<T>(__x, __y) }
}

impl<T: Copy> EqI8 for reverse_iterator<__wrap_iter<Ptr<T>>> {
    #[inline(always)]
    unsafe fn eq(__x: Self, __y: Self) -> bool { eq_reverse_iterator::<T>(__x, __y) }
}

#[inline]
pub unsafe fn ne<T: Copy>(__x: reverse_iterator<Ptr<T>>, __y: reverse_iterator<Ptr<T>>) -> bool {
    __x.base() != __y.base()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn ne_segmented_table_segment<T: Copy, const N: usize>(
    __x: reverse_iterator<
        __tree_const_iterator<SegmentedTableSegment<T, N>, Ptr<__tree_node_2<SegmentedTableSegment<T, N>>>>,
    >,
    __y: reverse_iterator<
        __tree_const_iterator<SegmentedTableSegment<T, N>, Ptr<__tree_node_2<SegmentedTableSegment<T, N>>>>,
    >,
) -> bool {
    ne_tree_const_iterator(__x.base(), __y.base())
}

#[inline]
pub unsafe fn ne_ptr___wrap_iter<T: Copy>(
    __x: reverse_iterator<__wrap_iter<Ptr<T>>>,
    __y: reverse_iterator<__wrap_iter<Ptr<T>>>,
) -> bool {
    !eq_wrap_iter::<T>(__x.base(), __y.base())
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn ne_iterator<T: Copy>(
    __x: reverse_iterator<transform_view_iterator<T>>,
    __y: reverse_iterator<transform_view_iterator<T>>,
) -> bool {
    !eq_iterator(__x.base(), __y.base())
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn ne_block(__x: reverse_iterator<DerefPtrIterator>, __y: reverse_iterator<DerefPtrIterator>) -> bool {
    !__x.base().eq(__y.base())
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn ne_write_iterator<T: Copy, const N: usize>(
    __x: reverse_iterator<WriteIterator<T, N>>,
    __y: reverse_iterator<WriteIterator<T, N>>,
) -> bool {
    __x.base().ne(__y.base())
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn ne_operation(__x: reverse_iterator<OperationIterator>, __y: reverse_iterator<OperationIterator>) -> bool {
    __x.base().ne(__y.base())
}

#[cfg(feature = "torque_base")]
rt::forward!(reverse_iterator<__wrap_iter<Ptr<string>>> as SubWrapIter<__wrap_iter<Ptr<string>>>: sub(__x: Self, __y: Self) -> isize = crate::src::torque::copies::lib::iterator::sub);

#[inline]
pub unsafe fn make_reverse_iterator<_Iter: Copy>(__i: _Iter) -> reverse_iterator<_Iter> { reverse_iterator::new(__i) }

#[inline]
pub unsafe fn size_array<T: Copy, const N: usize>(__c: Ptr<array<T, N>>) -> usize { __c.size_2() }

#[inline]
pub unsafe fn size_array_2<T: Copy, const N: usize>(__c: array<T, N>) -> usize { __c.size() }

#[inline]
pub unsafe fn size_array_3<T: Copy>(__c: array_0<T, 1>) -> usize { __c.size() }

#[inline]
pub unsafe fn size_span<T: Copy>(__c: span<T>) -> usize { __c.size() }

#[inline]
pub unsafe fn size_vector<T: Copy>(__c: Ptr<vector<T, allocator<T>>>) -> usize { __c.size() }

#[inline]
pub unsafe fn size_small_vector<T: Copy, const N: usize>(__c: Ptr<SmallVector<T, N>>) -> usize { __c.size() }

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn size_unique_array<T: Copy>(__c: Ptr<UniqueArray<T>>) -> usize { __c.size() }

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn size<T: Copy>(__c: Vector<T>) -> usize { __c.size() }

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn size_direct_handle_small_vector<T: Copy, const N: usize, U: Copy>(
    __c: Ptr<DirectHandleSmallVector<T, N, U>>,
) -> usize {
    __c.size()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn size_small_zone_vector<T: Copy, const N: usize>(__c: Ptr<SmallZoneVector<T, N>>) -> usize { __c.size() }

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn size_zone_vector<T: Copy>(__c: Ptr<ZoneVector<T>>) -> usize { __c.size() }

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn size_double_ended_split_vector<T: Copy>(__c: Ptr<DoubleEndedSplitVector<T>>) -> usize { __c.size() }

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize> Size<array<T, N>> for Ptr<array<T, N>> {
    #[inline(always)]
    unsafe fn size(__c: Self) -> usize { size_array::<T, N>(__c) }
}

#[cfg(feature = "unittests")]
rt::forward!(array_0_3<NonTrivial, 8> as crate::src::base::vector::Size: size(__c: Self) -> usize = size_i32);
#[cfg(feature = "tests")]
rt::forward!(array_0_2<DirectHandle<Object, Handle<Object>>> as crate::src::base::vector::Size: size(__c: Self) -> usize = crate::test_::shared::copies::lib::iterator::size);

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize> crate::src::base::vector::Size for array<T, N> {
    #[inline(always)]
    unsafe fn size(__c: Self) -> usize { size_array_2::<T, N>(__c) }
}

#[cfg(feature = "v8")]
impl<T: Copy> Size<array_0<T, 1>> for array_0<T, 1> {
    #[inline(always)]
    unsafe fn size(__c: Self) -> usize { size_array_3::<T>(__c) }
}

#[cfg(feature = "v8")]
impl<T: Copy> Size<span<T>> for span<T> {
    #[inline(always)]
    unsafe fn size(__c: Self) -> usize { size_span::<T>(__c) }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<string> as Size<string>: size(__c: Self) -> usize = size_string);
#[cfg(feature = "v8")]
rt::forward!(string_view as Size<string_view>: size(__c: Self) -> usize = size_string_view);

#[cfg(feature = "v8")]
impl<T: Copy> Size<vector<T, allocator<T>>> for Ptr<vector<T, allocator<T>>> {
    #[inline(always)]
    unsafe fn size(__c: Self) -> usize { size_vector::<T>(__c) }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<LocalVector<Value>> as Size<LocalVector<Value>>: size(__c: Self) -> usize = size_value);

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize> Size<SmallVector<T, N>> for Ptr<SmallVector<T, N>> {
    #[inline(always)]
    unsafe fn size(__c: Self) -> usize { size_small_vector::<T, N>(__c) }
}

#[cfg(feature = "v8")]
impl<T: Copy> Size<UniqueArray<T>> for Ptr<UniqueArray<T>> {
    #[inline(always)]
    unsafe fn size(__c: Self) -> usize { size_unique_array::<T>(__c) }
}

#[cfg(feature = "v8")]
impl<T: Copy> Size<Vector<T>> for Vector<T> {
    #[inline(always)]
    unsafe fn size(__c: Self) -> usize { size::<T>(__c) }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<ResizableBuffer> as Size<ResizableBuffer>: size(__c: Self) -> usize = size_u8);

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize, U: Copy> Size<DirectHandleSmallVector<T, N, U>>
    for Ptr<DirectHandleSmallVector<T, N, U>>
{
    #[inline(always)]
    unsafe fn size(__c: Self) -> usize { size_direct_handle_small_vector::<T, N, U>(__c) }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<DirectHandleVector<Object, Handle<Object>>> as Size<DirectHandleVector<Object, Handle<Object>>>: size(__c: Self) -> usize = size_object);

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize> Size<SmallZoneVector<T, N>> for Ptr<SmallZoneVector<T, N>> {
    #[inline(always)]
    unsafe fn size(__c: Self) -> usize { size_small_zone_vector::<T, N>(__c) }
}

#[cfg(feature = "v8")]
impl<T: Copy> Size<ZoneVector<T>> for Ptr<ZoneVector<T>> {
    #[inline(always)]
    unsafe fn size(__c: Self) -> usize { size_zone_vector::<T>(__c) }
}

#[cfg(feature = "v8")]
impl<T: Copy> Size<DoubleEndedSplitVector<T>> for Ptr<DoubleEndedSplitVector<T>> {
    #[inline(always)]
    unsafe fn size(__c: Self) -> usize { size_double_ended_split_vector::<T>(__c) }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<ZoneBuffer> as Size<ZoneBuffer>: size(__c: Self) -> usize = size_zone_buffer);

#[inline]
pub unsafe fn size_array_4<_Tp: Copy, const SZ: usize>(p1: Ptr<[_Tp; SZ]>) -> usize { SZ }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter<_Iter> {
    pub __i: _Iter,
}

#[cfg(feature = "unittests")]
pub type WrapIterI32 = __wrap_iter<Ptr<DictionaryEntry<vector<i32, allocator<i32>>>>>;

#[cfg(feature = "unittests")]
pub type WrapIterU8Vector = __wrap_iter<Ptr<DictionaryEntry<vector<u8, allocator<u8>>>>>;

#[cfg(feature = "unittests")]
pub type WrapIterU16 = __wrap_iter<Ptr<DictionaryEntry<vector<u16, allocator<u16>>>>>;

#[cfg(feature = "v8")]
pub type WrapIterU8ArrayPair = __wrap_iter<Ptr<pair<array<u8, 16>, CanonicalShuffle>>>;

pub type WrapIterU8Span = __wrap_iter<Ptr<pair<span<u8>, span<u8>>>>;

#[cfg(feature = "unittests")]
pub type WrapIterCanonicalShuffle = __wrap_iter<Ptr<pair<CanonicalShuffle, array<u8, 16>>>>;

#[cfg(feature = "unittests")]
pub type WrapIterCanonicalShuffle_2 = __wrap_iter<Ptr<pair<CanonicalShuffle, array<u8, 8>>>>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type WrapIterFn =
    __wrap_iter<Ptr<pair<Option<unsafe fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)>, Ptr<rt::c_void>>>>;

#[cfg(feature = "unittests")]
pub type WrapIterGenericKind = __wrap_iter<Ptr<variant_3<__traits_2<GenericKind, u32>, UnionGenericKind>>>;

#[cfg(feature = "shell")]
pub type WrapIterStringGlobal = __wrap_iter<Ptr<pair<Global<String>, Global<Module>>>>;

#[cfg(feature = "v8")]
pub type WrapIterAccessorPair = __wrap_iter<Ptr<pair<Handle_2<AccessorPair>, Handle_2<NativeContext>>>>;

#[cfg(feature = "v8")]
pub type WrapIterObject = __wrap_iter<Ptr<pair<Handle<Object>, Handle<Object>>>>;

#[cfg(feature = "v8")]
pub type WrapIterSharedFunctionInfo = __wrap_iter<Ptr<pair<Handle_2<SharedFunctionInfo>, Handle_2<AbstractCode>>>>;

#[cfg(feature = "v8")]
pub type WrapIterStringHandle = __wrap_iter<Ptr<pair<Handle_2<crate::src::objects::string::String>, Handle<Object>>>>;

#[cfg(feature = "unittests")]
pub type WrapIterTestInfo = __wrap_iter<
    Ptr<
        shared_ptr<
            ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorTestWithParam<MachineType>, MachineType>,
        >,
    >,
>;

pub type WrapIterU8ArrayUniquePtr = __wrap_iter<Ptr<UniquePtrArray<DefaultDeleteArray<[u8; 0]>, u8>>>;

#[cfg(feature = "testing")]
pub type WrapIterWasmValue = __wrap_iter<Ptr<variant_3<__traits_2<WasmValue, PrintSymbol>, UnionWasmValuePrintSymbol>>>;

impl<T: Copy> __wrap_iter<Ptr<T>> {
    #[inline]
    pub unsafe fn from_ptr(__u: Self) -> Self { Self { __i: __u.__i } }

    #[inline]
    pub unsafe fn deref(self) -> Ptr<T> { self.__i }

    #[inline]
    pub unsafe fn arrow(self) -> Ptr<T> { self.__i }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        self.m().__i = self.__i.add(1);
        self.p()
    }

    #[inline]
    pub unsafe fn post_inc(&self, p1: i32) -> Self {
        let tmp = *self;
        self.inc();
        tmp
    }

    #[inline]
    pub unsafe fn dec(&self) -> Ptr<Self> {
        self.m().__i = self.__i.sub(1);
        self.p()
    }

    #[inline]
    pub unsafe fn add(self, __n: isize) -> Self {
        let w = self;
        w.add_assign(__n);
        w
    }

    #[inline]
    pub unsafe fn add_assign(&self, __n: isize) -> Ptr<Self> {
        self.m().__i = self.__i.offset(__n);
        self.p()
    }

    #[inline]
    pub unsafe fn sub(self, __n: isize) -> Self { self.add(__n.wrapping_neg()) }

    #[inline]
    pub unsafe fn index(self, __n: isize) -> Ptr<T> { self.__i.offset(__n) }

    #[inline]
    pub unsafe fn with_value(__x: Ptr<T>) -> Self { Self { __i: __x } }
}

#[inline]
pub unsafe fn eq_wrap_iter<T: Copy>(p1: __wrap_iter<Ptr<T>>, p2: __wrap_iter<Ptr<T>>) -> bool { p1.__i == p2.__i }

#[inline]
pub unsafe fn eq_wrap_iter_ptr<T: Copy>(__x: __wrap_iter<Ptr<T>>, __y: __wrap_iter<Ptr<T>>) -> bool {
    __x.__i == __y.__i
}

#[inline]
pub unsafe fn cmp<T: Copy>(__x: __wrap_iter<Ptr<T>>, __y: __wrap_iter<Ptr<T>>) -> strong_ordering {
    if __x.__i < __y.__i {
        strong_ordering::LESS
    } else if __x.__i > __y.__i {
        strong_ordering::GREATER
    } else {
        strong_ordering::EQUAL
    }
}

#[inline]
pub unsafe fn sub_wrap_iter<T: Copy>(__x: __wrap_iter<Ptr<T>>, __y: __wrap_iter<Ptr<T>>) -> isize {
    rt::ptr_diff(__x.__i, __y.__i)
}

rt::leads!([T: Copy] __wrap_iter<Ptr<T>> => T, |this| this.arrow());

#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<Ptr<i8>> as New: new() -> Self = Self::new);

impl<T: Copy> EqUsize<Ptr<T>> for __wrap_iter<Ptr<T>> {
    #[inline(always)]
    unsafe fn eq(p1: Self, p2: Self) -> bool { eq_wrap_iter::<T>(p1, p2) }
}

impl<T: Copy> SubWrapIter<Ptr<T>> for __wrap_iter<Ptr<T>> {
    #[inline(always)]
    unsafe fn sub(__x: Self, __y: __wrap_iter<Ptr<T>>) -> isize { sub_wrap_iter::<T>(__x, __y) }
}

#[cfg(feature = "libv8.so")]
#[path = "../embed/lib/iterator.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
