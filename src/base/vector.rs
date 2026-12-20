// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/vector.h

use crate::include::v8_maybe;
use crate::lib::algorithm::{CallWithLhs, __equal_to, equal_with_last2, equal_with_last2_ptr};
use crate::lib::array::array;
use crate::lib::fwd::DYNAMIC_EXTENT;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{
    Data, Rbegin_2, Rend_2, data, data_2, data_3, data_const, data_mut, data_mut_2, data_mut_3,
    data_mut_small_zone_vector, make_reverse_iterator, reverse_iterator, size, size_2, size_array,
    size_small_zone_vector,
};
use crate::lib::memory::allocator;
use crate::lib::span::span;
use crate::lib::vector::vector;
use crate::src::base::algorithm::copy;
use crate::src::base::flags::Eq;
use crate::src::base::hashing::{Begin, End};
use crate::src::base::logging::{cmp_ge_impl_i32, v8_fatal};
use crate::src::codegen::machine_type::MachineType;
use crate::src::compiler::backend::register_allocator::UsePosition;
use crate::src::compiler::graph_assembler::Size;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::KnownCondition;
use crate::src::compiler::turboshaft::index::{OpIndex, V};
use crate::src::compiler::turboshaft::layered_hash_map::LayeredHashMapEntry;
use crate::src::compiler::turboshaft::snapshot_table::{LogEntry, NoKeyData, SnapshotTableEntryNoKeyData};
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::copies::lib::algorithm::equal_machine_type;
use crate::src::copies::lib::iterator::{size_u32, size_wasm_code};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::smi::Smi;
use crate::src::objects::union::Union3;
use crate::src::trap_handler::trap_handler::TrappingInstructionData;
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::src::wasm::wasm_serialization::Cast;
use crate::src::wasm::well_known_imports::WellKnownImport;
use crate::src::zone::zone_containers::SmallZoneVector;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_mutation_helpers;
use std::marker::PhantomData;
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector<T> {
    pub span: span<T>,
    pub _of: PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstVector<T> {
    pub span: span<T, *const T>,
}

pub type VectorLayeredHashMapEntry = Vector<
    LayeredHashMapEntry<
        KnownCondition<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            >,
        >,
    >,
>;

pub type VectorLayeredHashMapEntry_2 = Vector<
    LayeredHashMapEntry<
        KnownCondition<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
            >,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type VectorLayeredHashMapEntry_3 = Vector<
    LayeredHashMapEntry<
        KnownCondition<
            MachineOptimizationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
            >,
        >,
    >,
>;

pub type VectorLogEntry = Vector<LogEntry<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>>;

pub type VectorSmi = Vector<V<Union3<Smi, HeapNumber, Undefined>>>;

impl<T: Copy> Vector<T> {
    #[inline]
    pub unsafe fn new() -> Self { Self { span: <span<T>>::new(), _of: PhantomData } }

    #[inline]
    // DCHECK(length == 0 || data != nullptr);
    pub unsafe fn with_data(data: *mut T, length: usize) -> Self {
        Self { span: <span<T>>::with_first(data, length), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_span(span: span<T>) -> Self { Self { span, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_array<const N: usize>(arr: *mut array<T, N>) -> Self {
        Self { span: <span<T>>::from_array_mut::<N, _>(arr), _of: PhantomData }
    }

    /// Returns a vector using the same backing storage as this one,
    /// spanning from and including 'from', to but not including 'to'.
    #[inline]
    // DCHECK_LE(from, to);
    pub unsafe fn sub_vector(self, from: usize, to: usize) -> Self { self.subspan(from, to.wrapping_sub(from)) }

    #[inline]
    pub unsafe fn sub_vector_from(self, from: usize) -> Self { self.subspan(from, DYNAMIC_EXTENT) }

    /// Returns the length of the vector. Only use this if you really need an
    /// integer return value. Use {size()} otherwise.
    #[inline]
    pub unsafe fn length(self) -> i32 {
        let _cmp = cmp_ge_impl_i32(i32::MAX, self.size());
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
    // DCHECK_LT(index, size());
    pub unsafe fn index(self, index: usize) -> *mut T { self.span.index(index) }

    #[inline]
    pub unsafe fn at(self, index: usize) -> *const T { self.index(index) }

    #[inline]
    // DCHECK_LT(0, size());
    pub unsafe fn front(self) -> *mut T { self.span.front() }

    #[inline]
    // DCHECK_LT(0, size());
    pub unsafe fn back(self) -> *mut T { self.span.back() }

    #[inline]
    // DCHECK_LE(offset, size());
    // DCHECK(count == std::dynamic_extent || count <= size() - offset);
    pub unsafe fn subspan(self, offset: usize, count: usize) -> Self {
        Self::from_span(self.span.subspan(offset, count))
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
    pub unsafe fn truncate(this: *mut Self, length: usize) {
        // DCHECK_LE(length, size());
        (*this).span = (*this).span.first(length);
    }

    #[inline]
    pub unsafe fn add(self, offset: usize) -> Self { self.sub_vector_from(offset) }

    #[inline]
    pub unsafe fn add_assign(this: *mut Self, offset: usize) -> Self {
        // DCHECK_LE(offset, size());
        (*this).span = (*this).span.subspan(offset, DYNAMIC_EXTENT);
        *this
    }

    /// Implicit conversion from Vector<T> to Vector<const U> if
    /// - T* is convertible to const U*, and
    /// - U and T have the same size.
    /// Note that this conversion is only safe for `*const* U`; writes would
    /// violate covariance.
    #[inline]
    pub unsafe fn to_vector(self) -> ConstVector<T> { ConstVector::with_data(self.span.data(), self.span.size()) }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool {
        equal_with_last2(self.begin(), self.end(), other.begin(), other.end())
    }

    #[inline]
    pub unsafe fn eq_as(self, other: ConstVector<T>) -> bool {
        equal_with_last2(self.begin(), self.end(), other.begin(), other.end())
    }
}

impl<T: Copy> ConstVector<T> {
    #[inline]
    pub unsafe fn new() -> Self { Self { span: span::<T, *const T>::new() } }

    #[inline]
    // DCHECK(length == 0 || data != nullptr);
    pub unsafe fn with_data(data: *const T, length: usize) -> Self {
        Self { span: span::<T, *const T>::with_first(data, length) }
    }

    #[inline]
    pub unsafe fn from_span(span: span<T, *const T>) -> Self { Self { span } }

    #[inline]
    pub unsafe fn from_span_2(span: span<T>) -> Self { Self { span: span::from_span(span) } }

    #[inline]
    pub unsafe fn from_array<const N: usize>(arr: *mut array<T, N>) -> Self {
        Self { span: span::<T, *const T>::from_array_mut(arr) }
    }

    #[inline]
    // DCHECK_LE(from, to);
    pub unsafe fn sub_vector(self, from: usize, to: usize) -> Self { self.subspan(from, to.wrapping_sub(from)) }

    #[inline]
    pub unsafe fn sub_vector_from(self, from: usize) -> Self { self.subspan(from, DYNAMIC_EXTENT) }

    #[inline]
    pub unsafe fn length(self) -> i32 {
        let _cmp = cmp_ge_impl_i32(i32::MAX, self.size());
        rt::check!(_cmp, v8_fatal, c"std::numeric_limits<int>::max() >= size()");
        self.size() as i32
    }

    #[inline]
    pub unsafe fn size(self) -> usize { self.span.size() }

    #[inline]
    pub unsafe fn empty(self) -> bool { self.span.empty() }

    #[inline]
    // DCHECK_LT(index, size());
    pub unsafe fn index(self, index: usize) -> *const T { self.span.index(index) }

    #[inline]
    pub unsafe fn at(self, index: usize) -> *const T { self.index(index) }

    #[inline]
    // DCHECK_LT(0, size());
    pub unsafe fn front(self) -> *const T { self.span.front() }

    #[inline]
    // DCHECK_LT(0, size());
    pub unsafe fn back(self) -> *const T { self.span.back() }

    #[inline]
    // DCHECK_LE(offset, size());
    // DCHECK(count == std::dynamic_extent || count <= size() - offset);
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
    pub unsafe fn rbegin(self) -> reverse_iterator<*const T> { make_reverse_iterator(self.end()) }

    #[inline]
    pub unsafe fn rend(self) -> reverse_iterator<*const T> { make_reverse_iterator(self.begin()) }

    #[inline]
    pub unsafe fn add(self, offset: usize) -> Self { self.sub_vector_from(offset) }

    #[inline]
    pub unsafe fn add_assign(this: *mut Self, offset: usize) -> Self {
        // DCHECK_LE(offset, size());
        (*this).span = (*this).span.subspan(offset, DYNAMIC_EXTENT);
        *this
    }

    #[inline]
    pub unsafe fn cast<S: Copy>(input: ConstVector<S>) -> Self {
        // Casting is potentially dangerous, so be really restrictive here. This
        // might be lifted once we have use cases for that.
        // DCHECK_EQ(0, (input.size() * sizeof(S)) % sizeof(T));
        // DCHECK_EQ(0, reinterpret_cast<uintptr_t>(input.begin()) % alignof(T));
        Self::with_data(input.begin() as *const T, input.size().wrapping_mul(size_of::<S>()))
    }

    #[inline]
    pub unsafe fn cast_const<S: Copy>(input: ConstVector<S>) -> Self {
        // Casting is potentially dangerous, so be really restrictive here. This
        // might be lifted once we have use cases for that.
        // DCHECK_EQ(0, (input.size() * sizeof(S)) % sizeof(T));
        // DCHECK_EQ(0, reinterpret_cast<uintptr_t>(input.begin()) % alignof(T));
        Self::with_data(input.begin() as *const T, input.size().wrapping_mul(size_of::<S>()) / size_of::<T>())
    }

    #[inline]
    pub unsafe fn eq_vector(self, other: Self) -> bool {
        equal_with_last2(self.begin(), self.end(), other.begin(), other.end())
    }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool
    where
        __equal_to: CallWithLhs<T, T, bool, T, T>,
    {
        equal_with_last2_ptr(self.begin(), self.end(), other.begin(), other.end())
    }
}

impl Vector<OpIndex> {
    #[inline]
    pub unsafe fn overwrite_with(this: *mut Self, other: ConstVector<OpIndex>) {
        // DCHECK_EQ(size(), other.size());
        copy(other.begin(), other.end(), (*this).begin());
    }
}

impl Vector<*mut UsePosition> {
    #[inline]
    pub unsafe fn cbegin(self) -> *const *mut UsePosition { self.span.data() }

    #[inline]
    pub unsafe fn cend(self) -> *const *mut UsePosition { self.span.data().add(self.span.size()) }
}

impl<T: Copy, U: Copy, V: Copy> Vector<LogEntry<T, U, V>> {
    #[inline]
    pub unsafe fn rbegin(self) -> reverse_iterator<*mut LogEntry<T, U, V>> { make_reverse_iterator(self.end()) }

    #[inline]
    pub unsafe fn rend(self) -> reverse_iterator<*mut LogEntry<T, U, V>> { make_reverse_iterator(self.begin()) }
}

impl<T: Copy> ConstVector<V<T>> {
    #[inline]
    pub unsafe fn to_vector(self) -> ConstVector<OpIndex> {
        ConstVector::with_data(self.span.data() as *const OpIndex, self.span.size())
    }
}

impl ConstVector<u8> {
    #[inline]
    pub unsafe fn cast_u8(input: Self) -> Self {
        // Casting is potentially dangerous, so be really restrictive here. This
        // might be lifted once we have use cases for that.
        // DCHECK_EQ(0, (input.size() * sizeof(S)) % sizeof(T));
        // DCHECK_EQ(0, reinterpret_cast<uintptr_t>(input.begin()) % alignof(T));
        Self::with_data(input.begin(), input.size().wrapping_mul(size_of::<u8>()))
    }
}

impl ConstVector<u16> {
    #[inline]
    pub unsafe fn cast_u16(input: Self) -> Self {
        // Casting is potentially dangerous, so be really restrictive here. This
        // might be lifted once we have use cases for that.
        // DCHECK_EQ(0, (input.size() * sizeof(S)) % sizeof(T));
        // DCHECK_EQ(0, reinterpret_cast<uintptr_t>(input.begin()) % alignof(T));
        Self::with_data(input.begin(), input.size().wrapping_mul(size_of::<u16>()) / size_of::<u16>())
    }
}

impl Vector<u8> {
    #[inline]
    pub unsafe fn cast(input: Vector<TrappingInstructionData>) -> Self {
        // Casting is potentially dangerous, so be really restrictive here. This
        // might be lifted once we have use cases for that.
        // DCHECK_EQ(0, (input.size() * sizeof(S)) % sizeof(T));
        // DCHECK_EQ(0, reinterpret_cast<uintptr_t>(input.begin()) % alignof(T));
        Self::with_data(input.begin() as *mut u8, input.size().wrapping_mul(size_of::<TrappingInstructionData>()))
    }
}

impl Vector<MachineType> {
    #[inline]
    pub unsafe fn eq_machine_type(self, other: Self) -> bool {
        equal_machine_type(self.begin(), self.end(), other.begin(), other.end())
    }
}

impl<T: Copy> v8_maybe::New for Vector<T> {
    #[inline(always)]
    unsafe fn new() -> Self { Vector::<T>::new() }
}

impl<T: Copy> v8_maybe::New for ConstVector<T> {
    #[inline(always)]
    unsafe fn new() -> Self { ConstVector::<T>::new() }
}

impl<T: Copy> New<*mut T> for Vector<T> {
    #[inline(always)]
    unsafe fn new(data: *mut T, length: usize) -> Self { Vector::<T>::with_data(data, length) }
}

impl<T: Copy> New<*const T> for ConstVector<T> {
    #[inline(always)]
    unsafe fn new(data: *const T, length: usize) -> Self { ConstVector::<T>::with_data(data, length) }
}

impl<T: Copy> Size for Vector<T> {
    #[inline(always)]
    unsafe fn size(this: Self) -> usize { Vector::<T>::size(this) }
}

impl<T: Copy> Size for ConstVector<T> {
    #[inline(always)]
    unsafe fn size(this: Self) -> usize { ConstVector::<T>::size(this) }
}

impl<T: Copy> Begin<*mut T> for Vector<T> {
    #[inline(always)]
    unsafe fn begin(this: Self) -> *mut T { Vector::<T>::begin(this) }
}

impl<T: Copy> Begin<*const T> for ConstVector<T> {
    #[inline(always)]
    unsafe fn begin(this: Self) -> *const T { ConstVector::<T>::begin(this) }
}

impl<T: Copy> Data<*mut T> for Vector<T> {
    #[inline(always)]
    unsafe fn data(this: Self) -> *mut T { Vector::<T>::data(this) }
}

impl<T: Copy> Data<*const T> for ConstVector<T> {
    #[inline(always)]
    unsafe fn data(this: Self) -> *const T { ConstVector::<T>::data(this) }
}

impl<T: Copy> End<*mut T> for Vector<T> {
    #[inline(always)]
    unsafe fn end(this: Self) -> *mut T { Vector::<T>::end(this) }
}

impl<T: Copy> End<*const T> for ConstVector<T> {
    #[inline(always)]
    unsafe fn end(this: Self) -> *const T { ConstVector::<T>::end(this) }
}

impl<T: Copy> Rbegin_2<reverse_iterator<*const T>> for ConstVector<T> {
    #[inline(always)]
    unsafe fn rbegin(this: Self) -> reverse_iterator<*const T> { ConstVector::<T>::rbegin(this) }
}

impl<T: Copy, U: Copy, V: Copy> Rbegin_2<reverse_iterator<*mut LogEntry<T, U, V>>> for Vector<LogEntry<T, U, V>> {
    #[inline(always)]
    unsafe fn rbegin(this: Self) -> reverse_iterator<*mut LogEntry<T, U, V>> {
        Vector::<LogEntry<T, U, V>>::rbegin(this)
    }
}

impl<T: Copy> Rend_2<reverse_iterator<*const T>> for ConstVector<T> {
    #[inline(always)]
    unsafe fn rend(this: Self) -> reverse_iterator<*const T> { ConstVector::<T>::rend(this) }
}

impl<T: Copy, U: Copy, V: Copy> Rend_2<reverse_iterator<*mut LogEntry<T, U, V>>> for Vector<LogEntry<T, U, V>> {
    #[inline(always)]
    unsafe fn rend(this: Self) -> reverse_iterator<*mut LogEntry<T, U, V>> { Vector::<LogEntry<T, U, V>>::rend(this) }
}

rt::forward!(ConstVector<i8> as Cast<u8>: cast(input: ConstVector<u8>) -> Self = Self::cast::<u8>);

impl Cast<i8> for ConstVector<u8> {
    #[inline(always)]
    unsafe fn cast(input: ConstVector<i8>) -> Self { ConstVector::<u8>::cast::<i8>(input) }
}

rt::forward!(ConstVector<u8> as Cast<u16>: cast(input: ConstVector<u16>) -> Self = Self::cast::<u16>);
rt::forward!(ConstVector<u8> as Cast<TrappingInstructionData>: cast(input: ConstVector<TrappingInstructionData>) -> Self = Self::cast::<TrappingInstructionData>);
rt::forward!(ConstVector<u8> as Cast<WellKnownImport>: cast(input: ConstVector<WellKnownImport>) -> Self = Self::cast::<WellKnownImport>);
rt::forward!(ConstVector<WellKnownImport> as Cast<u8>: cast(input: ConstVector<u8>) -> Self = Self::cast::<u8>);
rt::forward!(ConstVector<u8> as Cast<u8>: cast(input: Self) -> Self = Self::cast_u8);

impl<T: Copy> Eq<Vector<T>> for Vector<T> {
    #[inline(always)]
    unsafe fn eq(this: Self, other: Self) -> bool { Vector::<T>::eq(this, other) }
}

impl<T: Copy> Eq<ConstVector<T>> for ConstVector<T> {
    #[inline(always)]
    unsafe fn eq(this: Self, other: Self) -> bool { ConstVector::<T>::eq_vector(this, other) }
}

// The vectors returned by {one_byte_vector} or {static_one_byte_vector} do not
// contain a null-termination byte. If you want the null byte, use
// {array_vector}.

/// one_byte_vector is never constexpr because the data pointer is
/// {reinterpret_cast}ed.
#[inline]
pub unsafe fn one_byte_vector_with_length(data: *const i8, length: usize) -> ConstVector<u8> {
    ConstVector::with_data(data as *const u8, length)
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
    Vector::with_data(arr as *mut T, N)
}

#[inline]
pub unsafe fn array_vector_const<T: Copy, const N: usize>(arr: *const [T; N]) -> ConstVector<T> {
    ConstVector::with_data(arr as *const T, N)
}

pub trait New<T>: Sized {
    unsafe fn new(data: T, length: usize) -> Self;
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
pub unsafe fn vector_of_3<T: Copy, U: Copy, V: Copy>(c: T) -> U
where
    U: New<V>,
    T: Data<V> + Size,
{
    vector_of_with_size(data_2::<_, V>(c), size(c))
}

#[inline]
pub unsafe fn vector_of_array<T: Copy, const N: usize>(c: *const array<T, N>) -> ConstVector<T> {
    vector_of_with_size::<*const T, _>(data(c), size(*c))
}

#[inline]
pub unsafe fn vector_of_2<T: Copy, U: Copy, V: Copy>(c: *const T) -> U
where
    U: New<V>,
    T: crate::lib::absl::types::internal::span::Data<*const T, V> + container_mutation_helpers::Size,
{
    vector_of_with_size(data::<_, V>(c), size_2(c))
}

#[inline]
pub unsafe fn vector_of_u32(c: *const vector<u32, allocator<u32>>) -> ConstVector<u32> {
    vector_of_with_size::<*const u32, _>(data(c), size_u32(c))
}

#[inline]
pub unsafe fn vector_of_wasm_code(
    c: *const vector<*mut WasmCode, allocator<*mut WasmCode>>,
) -> ConstVector<*mut WasmCode> {
    vector_of_with_size::<*const *mut WasmCode, _>(data(c), size_wasm_code(c))
}

#[inline]
pub unsafe fn vector_of_array_2<T: Copy, const N: usize>(c: *const [T; N]) -> ConstVector<T> {
    vector_of_with_size(data_const(c), size_array(c))
}

#[inline]
pub unsafe fn vector_of_array_ref<T: Copy, const N: usize>(c: *mut [T; N]) -> Vector<T> {
    vector_of_with_size(data_3(c), size_array(c))
}

#[inline]
pub unsafe fn vector_of<T: Copy, U: Copy>(c: *mut T) -> Vector<U>
where
    T: crate::lib::absl::types::internal::span::Data<*mut T, *mut U> + container_mutation_helpers::Size,
{
    vector_of_with_size(data_mut::<_, U>(c), size_2(c))
}

#[inline]
pub unsafe fn vector_of_array_ref_2<T: Copy, U: Copy>(c: *mut T) -> Vector<U>
where
    T: crate::lib::absl::types::internal::span::Data<*mut T, *mut U> + Size,
{
    vector_of_with_size(data_mut::<_, U>(c), size(*c))
}

#[inline]
pub unsafe fn vector_of_ref_2<T: Copy, U: Copy, V: Copy>(c: T) -> U
where
    U: New<V>,
    T: Data<V> + Size,
{
    vector_of_with_size(data_mut_3::<_, V>(c), size(c))
}

#[inline]
pub unsafe fn vector_of_wasm_code_ref(
    c: *mut vector<*mut WasmCode, allocator<*mut WasmCode>>,
) -> Vector<*mut WasmCode> {
    vector_of_with_size::<*mut *mut WasmCode, _>(data_mut(c), size_wasm_code(c))
}

#[inline]
pub unsafe fn vector_of_ref<T: Copy, U: Copy, V: Copy>(c: *mut T) -> U
where
    U: New<V>,
    T: crate::lib::absl::types::internal::span::Data<*const T, V> + container_mutation_helpers::Size,
{
    vector_of_with_size(data_mut_2::<_, V>(c), size_2(c))
}

#[inline]
pub unsafe fn vector_of_small_zone_vector<T: Copy, const N: usize>(c: *mut SmallZoneVector<T, N>) -> Vector<T> {
    vector_of_with_size(data_mut_small_zone_vector(c), size_small_zone_vector(c))
}

/// Construct a Vector from an initializer list. The vector can obviously only be
/// used as long as the initializer list is live. Valid uses include direct use
/// in parameter lists: F(vector_of({1, 2, 3}));
#[inline]
pub unsafe fn vector_of_initializer_list<T: Copy>(list: initializer_list<T>) -> ConstVector<T> {
    vector_of_with_size(list.begin(), list.size())
}
