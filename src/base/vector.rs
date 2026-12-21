// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/vector.h

use crate::include::v8_maybe::New;
use crate::lib::algorithm::{EqualIterImpl, __equal_to, equal_with_last2, equal_with_last2_ptr};
use crate::lib::array::array;
use crate::lib::functional::__identity;
use crate::lib::fwd::DYNAMIC_EXTENT;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{
    data, data_2, data_mut, data_mut_unique_array, data_mut_vector, data_small_vector, data_zone_vector,
    make_reverse_iterator, reverse_iterator, size, size_array, size_array_2, size_array_4, size_small_vector,
    size_span, size_unique_array, size_vector, size_zone_vector,
};
use crate::lib::memory::allocator;
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::base::unique_array;
use crate::src::base::algorithm::copy;
use crate::src::base::logging::{cmp_ge_impl_i32, v8_fatal};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::unique_array::{Data, UniqueArray};
use crate::src::compiler::backend::register_allocator::UsePosition;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::KnownCondition;
use crate::src::compiler::turboshaft::index::{OpIndex, V};
use crate::src::compiler::turboshaft::layered_hash_map::LayeredHashMapEntry;
use crate::src::compiler::turboshaft::snapshot_table::{LogEntry, NoKeyData, SnapshotTableEntryNoKeyData};
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::copies::lib::iterator::{data_mut_u8_span, data_string, size_string};
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::smi::Smi;
use crate::src::objects::union::Union3;
use crate::src::trap_handler::trap_handler::TrappingInstructionData;
use crate::src::wasm::wasm_serialization::Cast;
use crate::src::wasm::well_known_imports::WellKnownImport;
use crate::src::zone::zone_containers::ZoneVector;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector<T> {
    pub span: span<T>,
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
    pub unsafe fn new() -> Self { Self { span: span::new() } }

    #[inline]
    // DCHECK(length == 0 || data != nullptr);
    pub unsafe fn with_data(data: Ptr<T>, length: usize) -> Self { Self { span: span::with_first(data, length) } }

    #[inline]
    pub unsafe fn from_span(span: span<T>) -> Self { Self { span } }

    #[inline]
    pub unsafe fn from_span_2(span: span<T>) -> Self { Self { span: span::from_span(span) } }

    #[inline]
    pub unsafe fn from_array<const N: usize>(arr: Ptr<array<T, N>>) -> Self { Self { span: span::from_array_mut(arr) } }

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

    pub unsafe fn size_raw(p0: Self) -> usize { p0.size() }

    /// Returns whether or not the vector is empty.
    #[inline]
    pub unsafe fn empty(self) -> bool { self.span.empty() }

    /// Access individual vector elements - checks bounds in debug mode.
    #[inline]
    // DCHECK_LT(index, size());
    pub unsafe fn index(self, index: usize) -> Ptr<T> { self.span.index(index) }

    #[inline]
    pub unsafe fn at(self, index: usize) -> Ptr<T> { self.index(index) }

    #[inline]
    // DCHECK_LT(0, size());
    pub unsafe fn front(self) -> Ptr<T> { self.span.front() }

    #[inline]
    // DCHECK_LT(0, size());
    pub unsafe fn back(self) -> Ptr<T> { self.span.back() }

    #[inline]
    // DCHECK_LE(offset, size());
    // DCHECK(count == std::dynamic_extent || count <= size() - offset);
    pub unsafe fn subspan(self, offset: usize, count: usize) -> Self {
        Self::from_span(self.span.subspan(offset, count))
    }

    /// Returns a pointer to the start of the data in the vector.
    #[inline]
    pub unsafe fn begin(self) -> Ptr<T> { self.span.data() }

    pub unsafe fn begin_raw(p0: Self) -> *const T { p0.begin().raw() }

    #[inline]
    pub unsafe fn cbegin(self) -> Ptr<T> { self.span.data() }

    /// For consistency with other containers, do also provide a {data} accessor.
    #[inline]
    pub unsafe fn data(self) -> Ptr<T> { self.span.data() }

    /// Returns a pointer past the end of the data in the vector.
    #[inline]
    pub unsafe fn end(self) -> Ptr<T> { self.span.data().add(self.span.size()) }

    #[inline]
    pub unsafe fn rbegin(self) -> reverse_iterator<Ptr<T>> { make_reverse_iterator(self.end()) }

    #[inline]
    pub unsafe fn rend(self) -> reverse_iterator<Ptr<T>> { make_reverse_iterator(self.begin()) }

    #[inline]
    pub unsafe fn truncate(&self, length: usize) {
        // DCHECK_LE(length, size());
        self.m().span = self.span.first(length);
    }

    #[inline]
    pub unsafe fn add(self, offset: usize) -> Self { self.sub_vector_from(offset) }

    #[inline]
    pub unsafe fn add_assign(&self, offset: usize) -> Self {
        // DCHECK_LE(offset, size());
        self.m().span = self.span.subspan(offset, DYNAMIC_EXTENT);
        *self
    }

    /// Implicit conversion from Vector<T> to Vector<const U> if
    /// - T* is convertible to const U*, and
    /// - U and T have the same size.
    /// Note that this conversion is only safe for `*const* U`; writes would
    /// violate covariance.
    #[inline]
    pub unsafe fn to_vector(self) -> Self { Self::with_data(self.span.data(), self.span.size()) }

    #[inline]
    pub unsafe fn cast<S: Copy>(input: Vector<S>) -> Self {
        // Casting is potentially dangerous, so be really restrictive here. This
        // might be lifted once we have use cases for that.
        // DCHECK_EQ(0, (input.size() * sizeof(S)) % sizeof(T));
        // DCHECK_EQ(0, reinterpret_cast<uintptr_t>(input.begin()) % alignof(T));
        Self::with_data(input.begin().cast(), input.size().wrapping_mul(size_of::<S>()))
    }

    #[inline]
    pub unsafe fn cast_const<S: Copy>(input: Vector<S>) -> Self {
        // Casting is potentially dangerous, so be really restrictive here. This
        // might be lifted once we have use cases for that.
        // DCHECK_EQ(0, (input.size() * sizeof(S)) % sizeof(T));
        // DCHECK_EQ(0, reinterpret_cast<uintptr_t>(input.begin()) % alignof(T));
        Self::with_data(input.begin().cast(), input.size().wrapping_mul(size_of::<S>()) / size_of::<T>())
    }

    #[inline]
    pub unsafe fn eq_vector(self, other: Self) -> bool {
        equal_with_last2(self.begin(), self.end(), other.begin(), other.end())
    }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool
    where
        Ptr<T>: EqualIterImpl<Ptr<T>, __equal_to, __identity, __equal_to>,
    {
        equal_with_last2_ptr(self.begin(), self.end(), other.begin(), other.end())
    }

    #[inline]
    pub unsafe fn eq_as(self, other: Self) -> bool {
        equal_with_last2(self.begin(), self.end(), other.begin(), other.end())
    }
}

impl Vector<OpIndex> {
    #[inline]
    pub unsafe fn overwrite_with(&self, other: Vector<OpIndex>) {
        // DCHECK_EQ(size(), other.size());
        copy(other.begin(), other.end(), self.begin());
    }
}

impl Vector<Ptr<UsePosition>> {
    #[inline]
    pub unsafe fn cend(self) -> Ptr<Ptr<UsePosition>> { self.span.data().add(self.span.size()) }
}

impl<T: Copy> Vector<V<T>> {
    #[inline]
    pub unsafe fn to_vector_op_index(self) -> Vector<OpIndex> {
        Vector::with_data(self.span.data().cast(), self.span.size())
    }
}

impl Vector<u8> {
    #[inline]
    pub unsafe fn cast_u8(input: Self) -> Self {
        // Casting is potentially dangerous, so be really restrictive here. This
        // might be lifted once we have use cases for that.
        // DCHECK_EQ(0, (input.size() * sizeof(S)) % sizeof(T));
        // DCHECK_EQ(0, reinterpret_cast<uintptr_t>(input.begin()) % alignof(T));
        Self::with_data(input.begin(), input.size().wrapping_mul(size_of::<u8>()))
    }
}

impl Vector<u16> {
    #[inline]
    pub unsafe fn cast_u16(input: Self) -> Self {
        // Casting is potentially dangerous, so be really restrictive here. This
        // might be lifted once we have use cases for that.
        // DCHECK_EQ(0, (input.size() * sizeof(S)) % sizeof(T));
        // DCHECK_EQ(0, reinterpret_cast<uintptr_t>(input.begin()) % alignof(T));
        Self::with_data(input.begin(), input.size().wrapping_mul(size_of::<u16>()) / size_of::<u16>())
    }
}

impl<T: Copy> New for Vector<T> {
    #[inline(always)]
    unsafe fn new() -> Self { Vector::<T>::new() }
}

rt::forward!(Vector<i8> as Cast<u8>: cast(input: Vector<u8>) -> Self = Self::cast::<u8>);

impl Cast<i8> for Vector<u8> {
    #[inline(always)]
    unsafe fn cast(input: Vector<i8>) -> Self { Vector::<u8>::cast::<i8>(input) }
}

rt::forward!(Vector<u8> as Cast<u16>: cast(input: Vector<u16>) -> Self = Self::cast::<u16>);

impl Cast<TrappingInstructionData> for Vector<u8> {
    #[inline(always)]
    unsafe fn cast(input: Vector<TrappingInstructionData>) -> Self {
        Vector::<u8>::cast::<TrappingInstructionData>(input)
    }
}

rt::forward!(Vector<u8> as Cast<WellKnownImport>: cast(input: Vector<WellKnownImport>) -> Self = Self::cast::<WellKnownImport>);
rt::forward!(Vector<WellKnownImport> as Cast<u8>: cast(input: Vector<u8>) -> Self = Self::cast::<u8>);
rt::forward!(Vector<u8> as Cast<u8>: cast(input: Self) -> Self = Self::cast_u8);

// The vectors returned by {one_byte_vector} or {static_one_byte_vector} do not
// contain a null-termination byte. If you want the null byte, use
// {array_vector}.

/// one_byte_vector is never constexpr because the data pointer is
/// {reinterpret_cast}ed.
#[inline]
pub unsafe fn one_byte_vector_with_length(data: Ptr<i8>, length: usize) -> Vector<u8> {
    Vector::with_data(data.cast(), length)
}

#[inline]
pub unsafe fn one_byte_vector(data: Ptr<i8>) -> Vector<u8> { one_byte_vector_with_length(data, rt::strlen(data)) }

pub unsafe fn static_one_byte_vector<const N: usize>(array: Ptr<[i8; N]>) -> Vector<u8> {
    one_byte_vector_with_length(array.cast(), N - 1)
}

/// For string literals, array_vector("foo") returns a vector ['f', 'o', 'o', \0]
/// with length 4 and null-termination.
#[inline]
pub unsafe fn array_vector<T: Copy, const N: usize>(arr: Ptr<[T; N]>) -> Vector<T> { Vector::with_data(arr.cast(), N) }

/// Construct a Vector from a start pointer and a size.
#[inline]
pub unsafe fn vector_of_with_size<T: Copy>(start: Ptr<T>, size: usize) -> Vector<T> { Vector::with_data(start, size) }

/// Construct a Vector from anything compatible with std::data and std::size (ie,
/// an array, or a container providing a {data()} and {size()} accessor).
#[inline]
pub unsafe fn vector_of<T: Copy, U: Copy, V: Copy>(c: T) -> Vector<U>
where
    T: Data<U, V> + unique_array::Size<V>,
{
    vector_of_with_size(<T as Data<U, V>>::data(c), <T as unique_array::Size<V>>::size(c))
}

#[inline]
pub unsafe fn vector_of_3<T: Copy, U: Copy>(c: Ptr<T>) -> Vector<U>
where
    Ptr<T>: Data<U, T>,
    T: Size,
{
    vector_of_with_size(<Ptr<T> as Data<U, T>>::data(c), <T as Size>::size(*c))
}

#[inline]
pub unsafe fn vector_of_string(c: Ptr<string>) -> Vector<i8> { vector_of_with_size(data_string(c), size_string(c)) }

#[inline]
pub unsafe fn vector_of_vector_2<T: Copy>(c: Ptr<vector<T, allocator<T>>>) -> Vector<T> {
    vector_of_with_size(data(c), size_vector(c))
}

#[inline]
pub unsafe fn vector_of_2<T: Copy, const N: usize>(c: Ptr<[T; N]>) -> Vector<T> {
    vector_of_with_size(data_2(c), size_array_4(c))
}

#[inline]
pub unsafe fn vector_of_small_vector<T: Copy, const N: usize>(c: Ptr<SmallVector<T, N>>) -> Vector<T> {
    vector_of_with_size(data_small_vector(c), size_small_vector(c))
}

#[inline]
pub unsafe fn vector_of_zone_vector<T: Copy>(c: Ptr<ZoneVector<T>>) -> Vector<T> {
    vector_of_with_size(data_zone_vector(c), size_zone_vector(c))
}

#[inline]
pub unsafe fn vector_of_array<T: Copy, const N: usize>(c: Ptr<array<T, N>>) -> Vector<T> {
    vector_of_with_size(data_mut(c), size_array(c))
}

#[inline]
pub unsafe fn vector_of_object<const N: usize>(
    c: Ptr<array<DirectHandle<Object, Handle<Object>>, N>>,
) -> Vector<DirectHandle<Object, Handle<Object>>> {
    vector_of_with_size(data_mut(c), size_array_2(*c))
}

#[inline]
pub unsafe fn vector_of_u8(c: span<u8>) -> Vector<u8> { vector_of_with_size(data_mut_u8_span(c), size_span(c)) }

#[inline]
pub unsafe fn vector_of_unique_array<T: Copy>(c: Ptr<UniqueArray<T>>) -> Vector<T> {
    vector_of_with_size(data_mut_unique_array(c), size_unique_array(c))
}

#[inline]
pub unsafe fn vector_of_vector<T: Copy>(c: Vector<T>) -> Vector<T> { vector_of_with_size(data_mut_vector(c), size(c)) }

pub trait Size: Sized {
    unsafe fn size(__c: Self) -> usize;
}

/// Construct a Vector from an initializer list. The vector can obviously only be
/// used as long as the initializer list is live. Valid uses include direct use
/// in parameter lists: F(vector_of({1, 2, 3}));
#[inline]
pub unsafe fn vector_of_initializer_list<T: Copy>(list: initializer_list<T>) -> Vector<T> {
    vector_of_with_size(list.begin(), list.size())
}
