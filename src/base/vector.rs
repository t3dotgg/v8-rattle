// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/vector.h

use crate::experimental::redline::fast::scope;
use crate::include::v8_local_handle;
use crate::include::v8_isolate::UseCounterFeature;
use crate::lib::algorithm::{EqualImpl, __equal_to, equal_with_last2, equal_with_last2_ptr};
use crate::lib::array::array;
use crate::lib::functional::__identity;
use crate::lib::fwd::DYNAMIC_EXTENT;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{
    Data, Size, Size_2, data, data_2, data_array, data_array_const, data_c, data_small_zone_vector,
    make_reverse_iterator, reverse_iterator, size, size_array, size_array_3, size_small_zone_vector, size_span,
    size_vector, size_vector_2,
};
use crate::lib::span::span;
use crate::lib::type_traits::Invoke;
use crate::lib::utility::pair;
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::base::algorithm::copy;
use crate::src::base::logging::{cmp_ge_impl_i32, v8_fatal};
use crate::src::codegen::label::Label;
use crate::src::codegen::machine_type::MachineType;
use crate::src::compiler::backend::register_allocator::UsePosition;
use crate::src::compiler::bytecode_analysis::LoopInfo;
use crate::src::compiler::heap_refs::MapRef;
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer;
use crate::src::compiler::turboshaft::branch_elimination_reducer::KnownCondition;
use crate::src::compiler::turboshaft::deopt_data::FrameStateDataInstr;
use crate::src::compiler::turboshaft::index::{Any, FloatWithBits, OpIndex, V, WordWithBits};
use crate::src::compiler::turboshaft::late_load_elimination_reducer::KeyData;
use crate::src::compiler::turboshaft::layered_hash_map::LayeredHashMapEntry;
use crate::src::compiler::turboshaft::operations::VariableData;
use crate::src::compiler::turboshaft::representations::{MaybeRegisterRepresentation, RegisterRepresentation};
use crate::src::compiler::turboshaft::snapshot_table::{SnapshotTableLogEntry, SnapshotTableSnapshot};
use crate::src::compiler::turboshaft::store_store_elimination_reducer::{MaybeRedundantStoresKeyData, StoreObservability};
use crate::src::copies::lib::algorithm::equal_machine_type;
use crate::src::copies::lib::iterator::{data_op_index, data_u8, data_value_node};
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::maglev::hamt::HAMT;
use crate::src::maglev::maglev_ir::ValueNode;
use crate::src::maglev::maglev_range::Range;
use crate::src::maglev::maglev_regalloc_node_info::InputLocation;
use crate::src::maglev::turbolev_escape_analysis::ObjectField;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::string::String;
use crate::src::regexp::experimental::experimental_bytecode::Instruction;
use crate::src::regexp::regexp_ast::{CharacterRange, Tree};
use crate::src::trap_handler::trap_handler::TrappingInstructionData;
use crate::src::wasm::canonical_types::CanonicalType;
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::src::wasm::well_known_imports::WellKnownImport;
use crate::src::zone::zone_containers::SmallZoneVector;
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::EmitProjectionReducerBranchEliminationReducerGraphVisitor;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::snapshot_table_unittest::TestBodyKeyData;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector<T> {
    pub span: span<T>,
    pub _of: std::marker::PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstVector<T> {
    pub span: span<T, *const T>,
}

#[cfg(feature = "unittests")]
pub type VectorSnapshotTableSnapshotConst = ConstVector<SnapshotTableSnapshot<bool, TestBodyKeyData>>;

pub type VectorSnapshotTableSnapshotConst_2 = ConstVector<SnapshotTableSnapshot<OpIndex, KeyData>>;

pub type VectorSnapshotTableSnapshotConst_3 = ConstVector<SnapshotTableSnapshot<OpIndex, VariableData>>;

pub type VectorSnapshotTableSnapshotConst_4 =
    ConstVector<SnapshotTableSnapshot<OpIndex, wasm_load_elimination_reducer::KeyData>>;

pub type VectorSnapshotTableSnapshotConst_5 =
    ConstVector<SnapshotTableSnapshot<StoreObservability, MaybeRedundantStoresKeyData>>;

pub type VectorSnapshotTableSnapshotConst_6 = ConstVector<SnapshotTableSnapshot<*mut ValueNode, ObjectField>>;

pub type VectorWord32VConst = ConstVector<V<WordWithBits<32>>>;

pub type VectorValueNodePtrPair = Vector<pair<*mut ValueNode, InputLocation>>;

#[cfg(feature = "unittests")]
pub type VectorLayeredHashMapEntry =
    Vector<LayeredHashMapEntry<KnownCondition<EmitProjectionReducerBranchEliminationReducerGraphVisitor>>>;

pub type VectorSnapshotTableSnapshot = Vector<SnapshotTableSnapshot<OpIndex, KeyData>>;

pub type VectorSnapshotTableSnapshot_2 = Vector<SnapshotTableSnapshot<OpIndex, VariableData>>;

pub type VectorSnapshotTableSnapshot_3 = Vector<SnapshotTableSnapshot<OpIndex, wasm_load_elimination_reducer::KeyData>>;

pub type VectorSnapshotTableSnapshot_4 = Vector<SnapshotTableSnapshot<StoreObservability, MaybeRedundantStoresKeyData>>;

pub type VectorSnapshotTableSnapshot_5 = Vector<SnapshotTableSnapshot<*mut ValueNode, ObjectField>>;

pub type VectorFloat64 = Vector<V<FloatWithBits<64>>>;

pub type VectorWord32V = Vector<V<WordWithBits<32>>>;

pub type VectorWord64 = Vector<V<WordWithBits<64>>>;

pub type VectorValueNodePtrHAMT = Vector<HAMT<*mut ValueNode, Range>>;

impl<T: Copy> Vector<T> {
    #[inline]
    pub unsafe fn new() -> Self { Self { span: <span<T>>::new_2(), _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn with_data(data: *mut T, length: usize) -> Self {
        Self { span: <span<T>>::with_first_ptr(data, length), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_span(span: span<T>) -> Self { Self { span, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn from_array<const N: usize>(arr: *mut array<T, N>) -> Self {
        Self { span: <span<T>>::from_array::<array<T, N>, N>(arr), _of: std::marker::PhantomData }
    }

    /// Returns a vector using the same backing storage as this one,
    /// spanning from and including 'from', to but not including 'to'.
    #[inline]
    pub unsafe fn sub_vector(self, from: usize, to: usize) -> Self { self.subspan(from, to.wrapping_sub(from)) }

    #[inline]
    pub unsafe fn sub_vector_from(self, from: usize) -> Self { self.subspan(from, DYNAMIC_EXTENT) }

    /// Returns the length of the vector. Only use this if you really need an
    /// integer return value. Use {size()} otherwise.
    #[inline]
    pub unsafe fn length(self) -> i32 {
        let _cmp = cmp_ge_impl_i32::<usize>(i32::MAX, self.size());
        rt::check!(_cmp, v8_fatal, c"std::numeric_limits<int>::max() >= size()");
        self.size() as i32
    }

    /// Returns the length of the vector as a size_t.
    #[inline]
    pub unsafe fn size(self) -> usize { self.span.size() }

    /// Returns whether or not the vector is empty.
    #[inline]
    pub unsafe fn empty(self) -> bool { self.span.empty() }

    /// Access individual vector elements - checks bounds in debug mode.
    #[inline]
    pub unsafe fn index(self, index: usize) -> *mut T { self.span.index_2(index) }

    #[inline]
    pub unsafe fn at(self, index: usize) -> *const T { self.index(index) }

    #[inline]
    pub unsafe fn front(self) -> *mut T { self.span.front_2() }

    #[inline]
    pub unsafe fn back(self) -> *mut T { self.span.back() }

    #[inline]
    pub unsafe fn subspan(self, offset: usize, count: usize) -> Self {
        Self::from_span(self.span.subspan_2(offset, count))
    }

    /// Returns a pointer to the start of the data in the vector.
    #[inline]
    pub unsafe fn begin(self) -> *mut T { self.span.data() }

    /// For consistency with other containers, do also provide a {data} accessor.
    #[inline]
    pub unsafe fn data(self) -> *mut T { self.span.data() }

    /// Returns a pointer past the end of the data in the vector.
    #[inline]
    pub unsafe fn end(self) -> *mut T { self.span.data().add(self.span.size()) }

    #[inline]
    pub unsafe fn truncate(this: *mut Self, length: usize) { (*this).span = (*this).span.first(length); }

    #[inline]
    pub unsafe fn add(self, offset: usize) -> Self { self.sub_vector_from(offset) }

    #[inline]
    pub unsafe fn add_assign(this: *mut Self, offset: usize) -> Self {
        (*this).span = (*this).span.subspan_2(offset, DYNAMIC_EXTENT);
        *this
    }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool
    where
        *mut T: EqualImpl<*mut T, __equal_to, __identity>,
    {
        equal_with_last2::<*mut T, *mut T>(self.begin(), self.end(), other.begin(), other.end())
    }

    #[inline]
    pub unsafe fn eq_2(self, other: ConstVector<T>) -> bool
    where
        *mut T: EqualImpl<*const T, __equal_to, __identity>,
    {
        equal_with_last2::<*mut T, *const T>(self.begin(), self.end(), other.begin(), other.end())
    }
}

impl<T: Copy> ConstVector<T> {
    #[inline]
    pub unsafe fn new() -> Self { Self { span: span::<T, *const T>::new() } }

    #[inline]
    pub unsafe fn with_data(data: *const T, length: usize) -> Self {
        Self { span: span::<T, *const T>::with_first(data, length) }
    }

    #[inline]
    pub unsafe fn from_span(span: span<T, *const T>) -> Self { Self { span } }

    #[inline]
    pub unsafe fn from_span_2(span: span<T>) -> Self { Self { span: span::<T, *const T>::from_span(span) } }

    #[inline]
    pub unsafe fn from_array<const N: usize>(arr: *mut array<T, N>) -> Self {
        Self { span: span::<T, *const T>::from_array_2::<N>(arr) }
    }

    #[inline]
    pub unsafe fn sub_vector(self, from: usize, to: usize) -> Self { self.subspan(from, to.wrapping_sub(from)) }

    #[inline]
    pub unsafe fn sub_vector_from(self, from: usize) -> Self { self.subspan(from, DYNAMIC_EXTENT) }

    #[inline]
    pub unsafe fn length(self) -> i32 {
        let _cmp = cmp_ge_impl_i32::<usize>(i32::MAX, self.size());
        rt::check!(_cmp, v8_fatal, c"std::numeric_limits<int>::max() >= size()");
        self.size() as i32
    }

    #[inline]
    pub unsafe fn size(self) -> usize { self.span.size() }

    #[inline]
    pub unsafe fn empty(self) -> bool { self.span.empty() }

    #[inline]
    pub unsafe fn index(self, index: usize) -> *const T { self.span.index(index) }

    #[inline]
    pub unsafe fn at(self, index: usize) -> *const T { self.index(index) }

    #[inline]
    pub unsafe fn front(self) -> *const T { self.span.front() }

    #[inline]
    pub unsafe fn back(self) -> *const T { self.span.back_2() }

    #[inline]
    pub unsafe fn subspan(self, offset: usize, count: usize) -> Self {
        Self::from_span(self.span.subspan(offset, count))
    }

    #[inline]
    pub unsafe fn begin(self) -> *const T { self.span.data() }

    #[inline]
    pub unsafe fn data(self) -> *const T { self.span.data() }

    #[inline]
    pub unsafe fn end(self) -> *const T { self.span.data().add(self.span.size()) }

    #[inline]
    pub unsafe fn rbegin(self) -> reverse_iterator<*const T> { make_reverse_iterator::<*const T>(self.end()) }

    #[inline]
    pub unsafe fn rend(self) -> reverse_iterator<*const T> { make_reverse_iterator::<*const T>(self.begin()) }

    #[inline]
    pub unsafe fn add(self, offset: usize) -> Self { self.sub_vector_from(offset) }

    #[inline]
    pub unsafe fn add_assign(this: *mut Self, offset: usize) -> Self {
        (*this).span = (*this).span.subspan(offset, DYNAMIC_EXTENT);
        *this
    }

    #[inline]
    pub unsafe fn cast<S: Copy>(input: ConstVector<S>) -> Self {
        // Casting is potentially dangerous, so be really restrictive here. This
        // might be lifted once we have use cases for that.
        Self::with_data(input.begin() as *const T, input.size() * size_of::<S>())
    }

    #[inline]
    pub unsafe fn cast_vector<S: Copy>(input: ConstVector<S>) -> Self {
        // Casting is potentially dangerous, so be really restrictive here. This
        // might be lifted once we have use cases for that.
        Self::with_data(input.begin() as *const T, input.size().wrapping_mul(size_of::<S>()) / size_of::<T>())
    }

    #[inline]
    pub unsafe fn cast_u8_vector(input: ConstVector<u8>) -> Self {
        // Casting is potentially dangerous, so be really restrictive here. This
        // might be lifted once we have use cases for that.
        Self::with_data(input.begin() as *const T, input.size() * size_of::<u8>() / size_of::<T>())
    }

    #[inline]
    pub unsafe fn eq_vector(self, other: Self) -> bool
    where
        *const T: EqualImpl<*const T, __equal_to, __identity>,
    {
        equal_with_last2::<*const T, *const T>(self.begin(), self.end(), other.begin(), other.end())
    }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool
    where
        __equal_to: Invoke<T, T, bool, *mut __equal_to, *const T, *const T, 0, 0, 0, 0, 0, 0>,
    {
        equal_with_last2_ptr::<T>(self.begin(), self.end(), other.begin(), other.end())
    }
}

impl Vector<OpIndex> {
    #[inline]
    pub unsafe fn overwrite_with(this: *mut Self, other: ConstVector<OpIndex>) {
        copy::<OpIndex>(other.begin(), other.end(), (*this).begin());
    }

    /// Implicit conversion from Vector<T> to Vector<const U> if
    /// - T* is convertible to const U*, and
    /// - U and T have the same size.
    /// Note that this conversion is only safe for `*const* U`; writes would
    /// violate covariance.
    #[inline]
    pub unsafe fn to_op_index_vector(self) -> ConstVector<OpIndex> {
        ConstVector::<OpIndex>::with_data(self.span.data(), self.span.size())
    }
}

impl Vector<*mut UsePosition> {
    #[inline]
    pub unsafe fn cbegin(self) -> *const *mut UsePosition { self.span.data() }

    #[inline]
    pub unsafe fn cend(self) -> *const *mut UsePosition { self.span.data().add(self.span.size()) }
}

impl<T: Copy, U: Copy, V: Copy> Vector<SnapshotTableLogEntry<T, U, V>> {
    #[inline]
    pub unsafe fn rbegin(self) -> reverse_iterator<*mut SnapshotTableLogEntry<T, U, V>> {
        make_reverse_iterator::<*mut SnapshotTableLogEntry<T, U, V>>(self.end())
    }

    #[inline]
    pub unsafe fn rend(self) -> reverse_iterator<*mut SnapshotTableLogEntry<T, U, V>> {
        make_reverse_iterator::<*mut SnapshotTableLogEntry<T, U, V>>(self.begin())
    }
}

impl Vector<bool> {
    #[inline]
    pub unsafe fn to_bool_vector(self) -> ConstVector<bool> {
        ConstVector::<bool>::with_data(self.span.data(), self.span.size())
    }
}

impl Vector<i8> {
    #[inline]
    pub unsafe fn to_i8_vector(self) -> ConstVector<i8> {
        ConstVector::<i8>::with_data(self.span.data(), self.span.size())
    }
}

impl Vector<*const AstRawString> {
    #[inline]
    pub unsafe fn to_ast_raw_string_ptr_vector(self) -> ConstVector<*const AstRawString> {
        ConstVector::<*const AstRawString>::with_data(self.span.data(), self.span.size())
    }
}

impl<T: Copy> ConstVector<V<T>> {
    #[inline]
    pub unsafe fn to_op_index_vector(self) -> ConstVector<OpIndex> {
        ConstVector::<OpIndex>::with_data(self.span.data() as *const OpIndex, self.span.size())
    }
}

impl Vector<i32> {
    #[inline]
    pub unsafe fn to_i32_vector(self) -> ConstVector<i32> {
        ConstVector::<i32>::with_data(self.span.data(), self.span.size())
    }
}

impl Vector<u8> {
    #[inline]
    pub unsafe fn to_u8_vector(self) -> ConstVector<u8> {
        ConstVector::<u8>::with_data(self.span.data(), self.span.size())
    }

    #[inline]
    pub unsafe fn cast(input: Vector<TrappingInstructionData>) -> Self {
        // Casting is potentially dangerous, so be really restrictive here. This
        // might be lifted once we have use cases for that.
        Self::with_data(input.begin() as *mut u8, input.size().wrapping_mul(size_of::<TrappingInstructionData>()))
    }
}

impl Vector<u32> {
    #[inline]
    pub unsafe fn to_u32_vector(self) -> ConstVector<u32> {
        ConstVector::<u32>::with_data(self.span.data(), self.span.size())
    }
}

impl Vector<usize> {
    #[inline]
    pub unsafe fn to_usize_vector(self) -> ConstVector<usize> {
        ConstVector::<usize>::with_data(self.span.data(), self.span.size())
    }
}

impl Vector<u16> {
    #[inline]
    pub unsafe fn to_u16_vector(self) -> ConstVector<u16> {
        ConstVector::<u16>::with_data(self.span.data(), self.span.size())
    }
}

impl Vector<UseCounterFeature> {
    #[inline]
    pub unsafe fn to_use_counter_feature_vector(self) -> ConstVector<UseCounterFeature> {
        ConstVector::<UseCounterFeature>::with_data(self.span.data(), self.span.size())
    }
}

impl Vector<DirectHandle<Object>> {
    #[inline]
    pub unsafe fn to_object_direct_handle_vector(self) -> ConstVector<DirectHandle<Object>> {
        ConstVector::<DirectHandle<Object>>::with_data(self.span.data(), self.span.size())
    }
}

impl Vector<DirectHandle<String>> {
    #[inline]
    pub unsafe fn to_string_direct_handle_vector(self) -> ConstVector<DirectHandle<String>> {
        ConstVector::<DirectHandle<String>>::with_data(self.span.data(), self.span.size())
    }
}

impl Vector<Handle<Map>> {
    #[inline]
    pub unsafe fn to_map_handle_vector(self) -> ConstVector<Handle<Map>> {
        ConstVector::<Handle<Map>>::with_data(self.span.data(), self.span.size())
    }
}

impl Vector<*mut Label> {
    #[inline]
    pub unsafe fn to_label_ptr_vector(self) -> ConstVector<*mut Label> {
        ConstVector::<*mut Label>::with_data(self.span.data(), self.span.size())
    }
}

impl Vector<MachineType> {
    #[inline]
    pub unsafe fn to_machine_type_vector(self) -> ConstVector<MachineType> {
        ConstVector::<MachineType>::with_data(self.span.data(), self.span.size())
    }

    #[inline]
    pub unsafe fn eq_machine_type(self, other: Self) -> bool {
        equal_machine_type(self.begin(), self.end(), other.begin(), other.end())
    }
}

impl Vector<LoopInfo> {
    #[inline]
    pub unsafe fn to_loop_info_vector(self) -> ConstVector<LoopInfo> {
        ConstVector::<LoopInfo>::with_data(self.span.data(), self.span.size())
    }
}

impl Vector<MapRef> {
    #[inline]
    pub unsafe fn to_map_ref_vector(self) -> ConstVector<MapRef> {
        ConstVector::<MapRef>::with_data(self.span.data(), self.span.size())
    }
}

impl Vector<FrameStateDataInstr> {
    #[inline]
    pub unsafe fn to_frame_state_data_instr_vector(self) -> ConstVector<FrameStateDataInstr> {
        ConstVector::<FrameStateDataInstr>::with_data(self.span.data(), self.span.size())
    }
}

impl Vector<MaybeRegisterRepresentation> {
    #[inline]
    pub unsafe fn to_maybe_register_representation_vector(self) -> ConstVector<MaybeRegisterRepresentation> {
        ConstVector::<MaybeRegisterRepresentation>::with_data(self.span.data(), self.span.size())
    }
}

impl Vector<RegisterRepresentation> {
    #[inline]
    pub unsafe fn to_register_representation_vector(self) -> ConstVector<RegisterRepresentation> {
        ConstVector::<RegisterRepresentation>::with_data(self.span.data(), self.span.size())
    }
}

impl<T: Copy, U: Copy> Vector<SnapshotTableSnapshot<T, U>> {
    #[inline]
    pub unsafe fn to_snapshot_table_snapshot_vector(self) -> ConstVector<SnapshotTableSnapshot<T, U>> {
        ConstVector::<SnapshotTableSnapshot<T, U>>::with_data(self.span.data(), self.span.size())
    }
}

impl Vector<V<Any>> {
    #[inline]
    pub unsafe fn to_any_v_vector(self) -> ConstVector<V<Any>> {
        ConstVector::<V<Any>>::with_data(self.span.data(), self.span.size())
    }
}

impl Vector<*mut ValueNode> {
    #[inline]
    pub unsafe fn to_value_node_ptr_vector(self) -> ConstVector<*mut ValueNode> {
        ConstVector::<*mut ValueNode>::with_data(self.span.data(), self.span.size())
    }
}

impl Vector<CharacterRange> {
    #[inline]
    pub unsafe fn to_character_range_vector(self) -> ConstVector<CharacterRange> {
        ConstVector::<CharacterRange>::with_data(self.span.data(), self.span.size())
    }
}

impl Vector<Instruction> {
    #[inline]
    pub unsafe fn to_instruction_vector(self) -> ConstVector<Instruction> {
        ConstVector::<Instruction>::with_data(self.span.data(), self.span.size())
    }
}

impl Vector<*mut Tree> {
    #[inline]
    pub unsafe fn to_tree_ptr_vector(self) -> ConstVector<*mut Tree> {
        ConstVector::<*mut Tree>::with_data(self.span.data(), self.span.size())
    }
}

impl Vector<CanonicalType> {
    #[inline]
    pub unsafe fn to_canonical_type_vector(self) -> ConstVector<CanonicalType> {
        ConstVector::<CanonicalType>::with_data(self.span.data(), self.span.size())
    }
}

impl Vector<ValueType> {
    #[inline]
    pub unsafe fn to_value_type_vector(self) -> ConstVector<ValueType> {
        ConstVector::<ValueType>::with_data(self.span.data(), self.span.size())
    }
}

impl Vector<*mut WasmCode> {
    #[inline]
    pub unsafe fn to_wasm_code_ptr_vector(self) -> ConstVector<*mut WasmCode> {
        ConstVector::<*mut WasmCode>::with_data(self.span.data(), self.span.size())
    }
}

impl Vector<WellKnownImport> {
    #[inline]
    pub unsafe fn to_well_known_import_vector(self) -> ConstVector<WellKnownImport> {
        ConstVector::<WellKnownImport>::with_data(self.span.data(), self.span.size())
    }
}

impl ConstVector<u8> {
    #[inline]
    pub unsafe fn cast_u8_const(input: Self) -> Self {
        // Casting is potentially dangerous, so be really restrictive here. This
        // might be lifted once we have use cases for that.
        Self::with_data(input.begin(), input.size() * size_of::<u8>())
    }

    #[inline]
    pub unsafe fn cast_vector_2<S: Copy>(input: ConstVector<S>) -> Self {
        // Casting is potentially dangerous, so be really restrictive here. This
        // might be lifted once we have use cases for that.
        Self::with_data(input.begin() as *const u8, input.size().wrapping_mul(size_of::<S>()))
    }
}

impl ConstVector<u16> {
    #[inline]
    pub unsafe fn cast_u16(input: Self) -> Self {
        // Casting is potentially dangerous, so be really restrictive here. This
        // might be lifted once we have use cases for that.
        Self::with_data(input.begin(), input.size().wrapping_mul(size_of::<u16>()) / size_of::<u16>())
    }
}

impl<T: Copy> scope::New for Vector<T> {
    #[inline(always)]
    unsafe fn new() -> Self { Vector::<T>::new() }
}

impl<T: Copy> scope::New for ConstVector<T> {
    #[inline(always)]
    unsafe fn new() -> Self { ConstVector::<T>::new() }
}

pub trait New<T>: Sized {
    unsafe fn new(data: T, length: usize) -> Self;
}

impl<T: Copy> New<*mut T> for Vector<T> {
    #[inline(always)]
    unsafe fn new(data: *mut T, length: usize) -> Self { Vector::<T>::with_data(data, length) }
}

impl<T: Copy> New<*const T> for ConstVector<T> {
    #[inline(always)]
    unsafe fn new(data: *const T, length: usize) -> Self { ConstVector::<T>::with_data(data, length) }
}

pub trait Cast<S>: Sized {
    unsafe fn cast(input: ConstVector<S>) -> Self;
}

impl Cast<u8> for ConstVector<i8> {
    #[inline(always)]
    unsafe fn cast(input: ConstVector<u8>) -> Self { ConstVector::<i8>::cast::<u8>(input) }
}

impl Cast<i8> for ConstVector<u8> {
    #[inline(always)]
    unsafe fn cast(input: ConstVector<i8>) -> Self { ConstVector::<u8>::cast::<i8>(input) }
}

impl Cast<WellKnownImport> for ConstVector<u8> {
    #[inline(always)]
    unsafe fn cast(input: ConstVector<WellKnownImport>) -> Self { ConstVector::<u8>::cast::<WellKnownImport>(input) }
}

impl Cast<u8> for ConstVector<WellKnownImport> {
    #[inline(always)]
    unsafe fn cast(input: ConstVector<u8>) -> Self { ConstVector::<WellKnownImport>::cast::<u8>(input) }
}

impl Cast<u8> for ConstVector<u8> {
    #[inline(always)]
    unsafe fn cast(input: Self) -> Self { ConstVector::<u8>::cast_u8_const(input) }
}

// The vectors returned by {one_byte_vector} or {static_one_byte_vector} do not
// contain a null-termination byte. If you want the null byte, use
// {array_vector}.

/// one_byte_vector is never constexpr because the data pointer is
/// {reinterpret_cast}ed.
#[inline]
pub unsafe fn one_byte_vector_with_length(data: *const i8, length: usize) -> ConstVector<u8> {
    ConstVector::<u8>::with_data(data as *const u8, length)
}

#[inline]
pub unsafe fn one_byte_vector(data: *const i8) -> ConstVector<u8> {
    one_byte_vector_with_length(data, rt::strlen(data))
}

pub unsafe fn static_one_byte_vector<const N: usize>(array: *const [i8; N]) -> ConstVector<u8> {
    one_byte_vector_with_length(array as *const i8, N - 1)
}

/// For string literals, array_vector("foo") returns a vector ['f', 'o', 'o', \0]
/// with length 4 and null-termination.
#[inline]
pub unsafe fn array_vector<T: Copy, const N: usize>(arr: *mut [T; N]) -> Vector<T> {
    Vector::<T>::with_data(arr as *mut T, N)
}

#[inline]
pub unsafe fn array_vector_const<T: Copy, const N: usize>(arr: *const [T; N]) -> ConstVector<T> {
    ConstVector::<T>::with_data(arr as *const T, N)
}

/// Construct a Vector from a start pointer and a size.
#[inline]
pub unsafe fn vector_of_with_size<T: Copy, U: Copy>(start: T, size: usize) -> U
where
    U: New<T>,
{
    <U as New<T>>::new(start, size)
}

/// Construct a Vector from anything compatible with std::data and std::size (ie,
/// an array, or a container providing a {data()} and {size()} accessor).
#[inline]
pub unsafe fn vector_of_2<T: Copy, U: Copy, V: Copy, W: Copy>(c: T) -> U
where
    U: New<V>,
    T: Data<V, W> + Size<W>,
{
    vector_of_with_size::<V, U>(<T as Data<V, W>>::data(c), <T as Size<W>>::size(c))
}

#[inline]
pub unsafe fn vector_of_array<T: Copy, const N: usize>(c: *const array<T, N>) -> ConstVector<T> {
    vector_of_with_size::<*const T, ConstVector<T>>(data_c::<array<T, N>, *const T>(c), size_array::<T, N>(*c))
}

#[inline]
pub unsafe fn vector_of_array_2<T: Copy, const N: usize>(c: *const [T; N]) -> ConstVector<T> {
    vector_of_with_size::<*const T, ConstVector<T>>(data_array_const::<T, N>(c), size_array_3::<T, N>(c))
}

#[inline]
pub unsafe fn vector_of_array_ref<T: Copy, const N: usize>(c: *mut [T; N]) -> Vector<T> {
    vector_of_with_size::<*mut T, Vector<T>>(data_array::<T, N>(c), size_array_3::<T, N>(c))
}

#[inline]
pub unsafe fn vector_of<T: Copy, U: Copy>(c: *mut T) -> Vector<U>
where
    T: v8_local_handle::Data<*mut T, *mut U> + v8_local_handle::Size,
{
    vector_of_with_size::<*mut U, Vector<U>>(data::<T, U>(c), size::<T>(c))
}

#[inline]
pub unsafe fn vector_of_array_ref_2<T: Copy, U: Copy>(c: *mut T) -> Vector<U>
where
    T: v8_local_handle::Data<*mut T, *mut U> + Size_2,
{
    vector_of_with_size::<*mut U, Vector<U>>(data::<T, U>(c), <T as Size_2>::size(*c))
}

#[inline]
pub unsafe fn vector_of_u8(c: span<u8, *const u8>) -> ConstVector<u8> {
    vector_of_with_size::<*const u8, ConstVector<u8>>(data_u8(c), size_span::<u8>(c))
}

#[inline]
pub unsafe fn vector_of_ref<T: Copy, U: Copy, V: Copy>(c: *mut T) -> U
where
    U: New<V>,
    T: v8_local_handle::Data<*const T, V> + v8_local_handle::Size,
{
    vector_of_with_size::<V, U>(data_2::<T, V>(c), size::<T>(c))
}

#[inline]
pub unsafe fn vector_of_op_index(c: ConstVector<OpIndex>) -> ConstVector<OpIndex> {
    vector_of_with_size::<*const OpIndex, ConstVector<OpIndex>>(data_op_index(c), size_vector::<OpIndex>(c))
}

#[inline]
pub unsafe fn vector_of_value_node(c: Vector<*mut ValueNode>) -> Vector<*mut ValueNode> {
    vector_of_with_size::<*mut *mut ValueNode, Vector<*mut ValueNode>>(
        data_value_node(c),
        size_vector_2::<*mut ValueNode>(c),
    )
}

#[inline]
pub unsafe fn vector_of_small_zone_vector_ref<T: Copy, const N: usize>(c: *mut SmallZoneVector<T, N>) -> Vector<T> {
    vector_of_with_size::<*mut T, Vector<T>>(data_small_zone_vector::<T, N>(c), size_small_zone_vector::<T, N>(c))
}

/// Construct a Vector from an initializer list. The vector can obviously only be
/// used as long as the initializer list is live. Valid uses include direct use
/// in parameter lists: F(vector_of({1, 2, 3}));
#[inline]
pub unsafe fn vector_of_initializer_list<T: Copy>(list: initializer_list<T>) -> ConstVector<T> {
    vector_of_with_size::<*const T, ConstVector<T>>(list.begin(), list.size())
}
