// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/unique-array.h

use crate::include::v8_maybe;
use crate::include::v8_maybe::Dtor;
use crate::lib::iterator;
use crate::lib::absl::types::internal::span::Data;
use crate::lib::algorithm::{Equal, equal_with_last2, fill_n};
use crate::lib::iterator::{Rbegin, Rend, __wrap_iter, data, data_2, reverse_iterator, size, size_2};
use crate::lib::memory::{
    DefaultDeleteArray, Release, Reset, ResetWithPtr, UniquePtrArray_2, make_unique_for_overwrite,
    make_unique_for_overwrite_2, make_unique_with_n,
};
use crate::lib::span::span;
use crate::src::base::logging::EqString;
use crate::src::compiler::graph_assembler;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_mutation_helpers::Size;
use std::marker::PhantomData;
#[cfg(feature = "v8")]
use crate::src::base::algorithm::copy;
#[cfg(feature = "v8")]
use crate::src::base::vector::Vector;
#[cfg(feature = "v8")]
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::OptimizingCompileTaskState;
#[cfg(feature = "v8")]
use crate::src::wasm::module_compiler::ValidateFunctionsStreamingJobDataUnit;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::ValueType;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_coverage::WasmCodeRange;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_debug::EntryValue;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_deopt_data::WasmDeoptEntry;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_module::CallSiteFeedback;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::iterator::{data_const, size_array};

/// A dynamically allocated `unique_ptr<T[]>` keeping track of the size. This is
/// analogous to std::dynarray or base::HeapArray in Chromium.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniqueArray<T, U = *mut T> {
    pub data: UniquePtrArray_2<[T; 0], U>,
    pub length: usize,
    pub _of: PhantomData<T>,
}

impl<T: Copy, U: Copy> UniqueArray<T, U> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        UniquePtrArray_2<[T; 0], U>: Reset,
    {
        UniquePtrArray_2::<[T; 0], U>::destroy(&raw mut (*this).data);
    }

    #[inline]
    pub unsafe fn copied_from(ret: *mut Self, that: span<T, *const T>)
    where
        Self: CopiedFrom<T>,
    {
        <Self as CopiedFrom<T>>::copied_from(ret, that.data(), that.size());
    }

    #[inline]
    pub unsafe fn new() -> Self
    where
        UniquePtrArray_2<[T; 0], U>: New<DefaultDeleteArray<[T; 0]>>,
    {
        Self {
            data: <UniquePtrArray_2<[T; 0], U> as New<DefaultDeleteArray<[T; 0]>>>::new(),
            length: 0,
            _of: PhantomData,
        }
    }

    /// Move construction and move assignment from `UniqueArray<U>` to
    /// `UniqueArray<T>`, instantiable if `std::unique_ptr<U[]>` can be converted
    /// to `std::unique_ptr<T[]>`. Can also be used to convert `UniqueArray<T>` to
    /// `UniqueArray<const T>`.
    /// These also function as the standard move construction/assignment operator.
    /// `other` is left as an empty array.
    #[inline]
    pub unsafe fn construct(this: *mut Self, other: *mut Self)
    where
        UniquePtrArray_2<[T; 0], U>: New<DefaultDeleteArray<[T; 0]>> + ResetWithPtr<U> + Release<U>,
    {
        (*this).data = <UniquePtrArray_2<[T; 0], U> as New<DefaultDeleteArray<[T; 0]>>>::new();
        (*this).length = 0;
        Self::assign(this, other);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *mut Self) -> *mut Self
    where
        UniquePtrArray_2<[T; 0], U>: ResetWithPtr<U> + Release<U>,
    {
        UniquePtrArray_2::<[T; 0], U>::assign_move(&raw mut (*this).data, &raw mut (*other).data);
        (*this).length = (*other).length;
        // DCHECK_NULL(other.data);
        (*other).length = 0;
        this
    }

    /// Returns the length of the array as a size_t.
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).length }

    /// Returns whether or not the array is empty.
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).length == 0 }

    #[inline]
    // DCHECK_IMPLIES(length > 0, data != nullptr);
    pub unsafe fn begin(this: *const Self) -> U { (*this).data.get() }

    /// In addition to `begin`, do provide a `data()` accessor for API
    /// compatibility with other sequential containers.
    #[inline]
    pub unsafe fn data(this: *const Self) -> U
    where
        Self: Begin<U>,
    {
        <Self as Begin<U>>::begin(this)
    }

    /// Access individual array elements - checks bounds in debug mode.
    #[inline]
    // DCHECK_LT(index, length);
    pub unsafe fn index(this: *const Self, index: usize) -> U
    where
        UniquePtrArray_2<[T; 0], U>: Index<U>,
    {
        <UniquePtrArray_2<[T; 0], U> as Index<U>>::index((*this).data, index)
    }

    /// Returns a `std::span<T>` view of the data in this array.
    #[inline]
    pub unsafe fn as_span(this: *const Self) -> span<T, U>
    where
        span<T, U>: NewWithFirst<U>,
        Self: Begin<U>,
    {
        <span<T, U> as NewWithFirst<U>>::new(<Self as Begin<U>>::begin(this), Self::size(this))
    }

    #[inline]
    pub unsafe fn subspan(this: *const Self, offset: usize, count: usize) -> span<T, U>
    where
        span<T, U>: NewWithFirst<U> + Subspan,
        Self: Begin<U>,
    {
        <span<T, U> as Subspan>::subspan(Self::as_span(this), offset, count)
    }

    /// Releases the backing data from this array and transfers ownership to the
    /// caller. This array will be empty afterwards.
    #[inline]
    pub unsafe fn release_data(this: *mut Self) -> UniquePtrArray_2<[T; 0], U>
    where
        UniquePtrArray_2<[T; 0], U>: Release<U>,
    {
        (*this).length = 0;
        UniquePtrArray_2::<[T; 0], U>::new_move(&raw mut (*this).data)
    }
}

impl<T: Copy> UniqueArray<T> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        T: rt::Destroy,
    {
        UniquePtrArray_2::destroy_2(&raw mut (*this).data);
    }

    /// Allocates a new array of the specified size via the default allocator.
    /// Elements in the new array are value-initialized.
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn make(ret: *mut Self, size: usize)
    where
        UniquePtrArray_2<[T; 0], *mut T>: rt::Destroy,
    {
        if size == 0 {
            *ret = Self::new();
            return;
        }
        *ret = Self::with_data(make_unique_with_n::<T>(size), size);
    }

    /// Allocates a new array of the specified size via the default allocator and
    /// initializes all elements by assigning from `init`.
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn make_with_init(ret: *mut Self, size: usize, init: T)
    where
        UniquePtrArray_2<[T; 0], *mut T>: rt::Destroy,
        Self: rt::Destroy + Begin<*mut T>,
    {
        if size == 0 {
            *ret = Self::new();
            return;
        }
        Self::new_for_overwrite(ret, size);
        let _arr = rt::guard(ret);
        fill_n(<Self as Begin<*mut T>>::begin(ret), size, &raw const init);
        core::mem::forget(_arr);
    }

    /// Allocates a new array of the specified size via the default allocator.
    /// Elements in the new array are default-initialized.
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn new_for_overwrite(ret: *mut Self, size: usize)
    where
        UniquePtrArray_2<[T; 0], *mut T>: rt::Destroy,
    {
        if size == 0 {
            *ret = Self::new();
            return;
        }
        *ret = Self::with_data(make_unique_for_overwrite::<T>(size), size);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn new_for_overwrite_usize(ret: *mut Self, size: usize)
    where
        UniquePtrArray_2<[T; 0], *mut T>: rt::Destroy,
        T: v8_maybe::New,
    {
        if size == 0 {
            *ret = Self::new();
            return;
        }
        *ret = Self::with_data(make_unique_for_overwrite_2::<T>(size), size);
    }

    /// Allocates a new array containing the specified collection of values.
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn copied_from_data(ret: *mut Self, data: *const T, size: usize)
    where
        UniquePtrArray_2<[T; 0], *mut T>: rt::Destroy,
        Self: rt::Destroy + Begin<*mut T>,
    {
        Self::new_for_overwrite(ret, size);
        let _result = rt::guard(ret);
        copy(data, data.add(size), <Self as Begin<*mut T>>::begin(ret));
        core::mem::forget(_result);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn assign_2(this: *mut Self, other: *mut Self) -> *mut Self
    where
        T: rt::Destroy,
    {
        UniquePtrArray_2::assign_move_array_unique_ptr_move(&raw mut (*this).data, &raw mut (*other).data);
        (*this).length = (*other).length;
        // DCHECK_NULL(other.data);
        (*other).length = 0;
        this
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> *mut T
    where
        Self: Begin<*mut T>,
    {
        <Self as Begin<*mut T>>::begin(this).add((*this).length)
    }

    #[inline]
    // DCHECK_LT(index, length);
    pub unsafe fn index_2(this: *const Self, index: usize) -> *mut T {
        UniquePtrArray_2::index_2(&raw const (*this).data, index)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn with_data(mut data: UniquePtrArray_2<[T; 0], *mut T>, length: usize) -> Self
    where
        UniquePtrArray_2<[T; 0], *mut T>: rt::Destroy,
    {
        let _data = rt::guard(&raw mut data);
        // DCHECK_IMPLIES(length > 0, data != nullptr);
        Self { data: UniquePtrArray_2::new_move(&raw mut data), length, _of: PhantomData }
    }
}

impl<T: Copy, U: Copy> Dtor<(), (), (), 0, 0, 0> for UniqueArray<T, U>
where
    UniquePtrArray_2<[T; 0], U>: Reset,
{
    #[inline(always)]
    unsafe fn dtor(this: *mut Self) { UniqueArray::<T, U>::destroy(this) }
}

impl<T: Copy> UniqueArray<T, *const T> {
    #[inline]
    pub unsafe fn construct_2(this: *mut Self, other: *mut UniqueArray<T>) {
        (*this).data = UniquePtrArray_2::<[T; 0], *const T>::new();
        (*this).length = 0;
        Self::assign_2(this, other);
    }

    #[inline]
    pub unsafe fn assign_2(this: *mut Self, other: *mut UniqueArray<T>) -> *mut Self {
        UniquePtrArray_2::assign(&raw mut (*this).data, &raw mut (*other).data);
        (*this).length = (*other).length;
        // DCHECK_NULL(other.data);
        (*other).length = 0;
        this
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> *const T { Self::begin(this).add((*this).length) }
}

pub trait Begin<T>: Sized {
    unsafe fn begin(this: *const Self) -> T;
}

#[cfg(feature = "v8")]
impl<T: Copy> CopiedFrom<T> for UniqueArray<T>
where
    UniquePtrArray_2<[T; 0], *mut T>: rt::Destroy,
    Self: rt::Destroy + Begin<*mut T>,
{
    #[inline(always)]
    unsafe fn copied_from(ret: *mut Self, data: *const T, size: usize) {
        <UniqueArray<T>>::copied_from_data(ret, data, size)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(UniqueArray<i32, *const i32> as CopiedFrom<i32>: copied_from(ret: *mut Self, data: *const i32, size: usize) = Self::copied_from_data);

pub trait CopiedFrom<T>: Sized {
    unsafe fn copied_from(ret: *mut Self, data: *const T, size: usize);
}

pub trait New<_Deleter>: Sized {
    unsafe fn new() -> Self;
}

impl<T: Copy, U: Copy> v8_maybe::New for UniqueArray<T, U>
where
    UniquePtrArray_2<[T; 0], U>: New<DefaultDeleteArray<[T; 0]>>,
{
    #[inline(always)]
    unsafe fn new() -> Self { UniqueArray::<T, U>::new() }
}

impl<T: Copy, U: Copy> Size for UniqueArray<T, U> {
    #[inline(always)]
    unsafe fn size(this: *const Self) -> usize { UniqueArray::<T, U>::size(this) }
}

rt::forward!(UniqueArray<*mut i8> as Begin<*mut *mut i8>: begin(this: *const Self) -> *mut *mut i8 = <UniqueArray<*mut i8>>::begin);

impl<T: Copy> Begin<*const T> for UniqueArray<T, *const T> {
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> *const T { UniqueArray::<T, *const T>::begin(this) }
}

rt::forward!(UniqueArray<i32> as Begin<*mut i32>: begin(this: *const Self) -> *mut i32 = <UniqueArray<i32>>::begin);
rt::forward!(UniqueArray<u32> as Begin<*mut u32>: begin(this: *const Self) -> *mut u32 = <UniqueArray<u32>>::begin);
rt::forward!(UniqueArray<u16> as Begin<*mut u16>: begin(this: *const Self) -> *mut u16 = <UniqueArray<u16>>::begin);
#[cfg(feature = "v8")]
rt::forward!(UniqueArray<OptimizingCompileTaskState> as Begin<*mut OptimizingCompileTaskState>: begin(this: *const Self) -> *mut OptimizingCompileTaskState = <UniqueArray<OptimizingCompileTaskState>>::begin);
#[cfg(feature = "v8")]
rt::forward!(UniqueArray<CallSiteFeedback> as Begin<*mut CallSiteFeedback>: begin(this: *const Self) -> *mut CallSiteFeedback = <UniqueArray<CallSiteFeedback>>::begin);
#[cfg(feature = "v8")]
rt::forward!(UniqueArray<EntryValue> as Begin<*mut EntryValue>: begin(this: *const Self) -> *mut EntryValue = <UniqueArray<EntryValue>>::begin);
#[cfg(feature = "v8")]
rt::forward!(UniqueArray<ValidateFunctionsStreamingJobDataUnit> as Begin<*mut ValidateFunctionsStreamingJobDataUnit>: begin(this: *const Self) -> *mut ValidateFunctionsStreamingJobDataUnit = <UniqueArray<ValidateFunctionsStreamingJobDataUnit>>::begin);
#[cfg(feature = "v8")]
rt::forward!(UniqueArray<ValueType> as Begin<*mut ValueType>: begin(this: *const Self) -> *mut ValueType = <UniqueArray<ValueType>>::begin);
#[cfg(feature = "v8")]
rt::forward!(UniqueArray<WasmCodeRange> as Begin<*mut WasmCodeRange>: begin(this: *const Self) -> *mut WasmCodeRange = <UniqueArray<WasmCodeRange>>::begin);
#[cfg(feature = "v8")]
rt::forward!(UniqueArray<WasmDeoptEntry> as Begin<*mut WasmDeoptEntry>: begin(this: *const Self) -> *mut WasmDeoptEntry = <UniqueArray<WasmDeoptEntry>>::begin);
#[cfg(feature = "v8")]
rt::forward!(UniqueArray<i8> as Begin<*mut i8>: begin(this: *const Self) -> *mut i8 = Self::begin_i8);
#[cfg(feature = "v8")]
rt::forward!(UniqueArray<u8> as Begin<*mut u8>: begin(this: *const Self) -> *mut u8 = Self::begin_u8);

impl<T: Copy> End<*mut T> for UniqueArray<T>
where
    Self: Begin<*mut T>,
{
    #[inline(always)]
    unsafe fn end(this: *const Self) -> *mut T { <UniqueArray<T>>::end(this) }
}

impl<T: Copy> End<*const T> for UniqueArray<T, *const T> {
    #[inline(always)]
    unsafe fn end(this: *const Self) -> *const T { UniqueArray::<T, *const T>::end(this) }
}

impl<T: Copy, U: Copy> Data<*const UniqueArray<T, U>, U> for UniqueArray<T, U>
where
    Self: Begin<U>,
{
    #[inline(always)]
    unsafe fn data(this: *const Self) -> U { UniqueArray::<T, U>::data(this) }
}

#[cfg(feature = "v8")]
rt::forward!(UniqueArray<ValueType> as Rbegin<*mut ValueType>: rbegin(this: *const Self) -> reverse_iterator<*mut ValueType> = Self::rbegin);
#[cfg(feature = "v8")]
rt::forward!(UniqueArray<ValueType> as Rend<*mut ValueType>: rend(this: *const Self) -> reverse_iterator<*mut ValueType> = Self::rend);

pub trait Index<T>: Sized {
    unsafe fn index(this: Self, __i: usize) -> T;
}

pub trait NewWithFirst<_It>: Sized {
    unsafe fn new(__first: _It, __count: usize) -> Self;
}

pub trait Subspan: Sized {
    unsafe fn subspan(this: Self, __offset: usize, __count: usize) -> Self;
}

#[inline]
pub unsafe fn eq<T: Copy>(lhs: *const UniqueArray<T>, rhs: *const UniqueArray<T>) -> bool
where
    UniqueArray<T>: Begin<*mut T>,
{
    equal_with_last2(
        UniqueArray::begin(lhs),
        <UniqueArray<T>>::end(lhs),
        UniqueArray::begin(rhs),
        <UniqueArray<T>>::end(rhs),
    )
}

impl<T: Copy> EqString<T> for *const UniqueArray<T>
where
    UniqueArray<T>: Begin<*mut T>,
{
    #[inline(always)]
    unsafe fn eq(lhs: Self, rhs: Self) -> bool { eq::<T>(lhs, rhs) }
}

pub trait End<T>: Sized {
    unsafe fn end(this: *const Self) -> T;
}

#[inline]
pub unsafe fn eq_span<T: Copy, U: Copy>(lhs: *const UniqueArray<T, U>, rhs: span<T, *const T>) -> bool
where
    U: Equal<__wrap_iter<*const T>>,
    UniqueArray<T, U>: End<U>,
{
    equal_with_last2(UniqueArray::begin(lhs), <UniqueArray<T, U> as End<U>>::end(lhs), rhs.begin(), rhs.end())
}

/// Construct a UniqueArray from a start pointer and a size.
/// The data will be copied.
#[cfg(feature = "v8")]
#[inline]
pub unsafe fn unique_copy_of_with_size<T: Copy>(ret: *mut UniqueArray<T>, data: *const T, size: usize)
where
    UniquePtrArray_2<[T; 0], *mut T>: rt::Destroy,
    UniqueArray<T>: rt::Destroy + Begin<*mut T>,
{
    <UniqueArray<T>>::copied_from_data(ret, data, size);
}

/// Construct a UniqueArray from anything compatible with std::data and
/// std::size (e.g. an array, or a container providing a `data()` and `size()`
/// accessor). The data will be copied.
#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn unique_copy_of_array<T: Copy, const N: usize>(ret: *mut UniqueArray<T>, c: *const [T; N])
where
    UniquePtrArray_2<[T; 0], *mut T>: rt::Destroy,
    UniqueArray<T>: rt::Destroy + Begin<*mut T>,
{
    unique_copy_of_with_size(ret, data_const(c), size_array(c));
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn unique_copy_of<Container: Copy, T: Copy>(ret: *mut UniqueArray<T>, c: Container)
where
    UniquePtrArray_2<[T; 0], *mut T>: rt::Destroy,
    UniqueArray<T>: rt::Destroy + Begin<*mut T>,
    Container: iterator::Data<*const T> + graph_assembler::Size,
{
    unique_copy_of_with_size(ret, data_2::<_, *const T>(c), size(c));
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn unique_copy_of_2<Container: Copy>(ret: *mut UniqueArray<u8>, c: *const Container)
where
    Container: Data<*const Container, *const u8> + Size,
{
    unique_copy_of_with_size(ret, data::<_, *const u8>(c), size_2(c));
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn unique_copy_of_vector<T: Copy>(ret: *mut UniqueArray<T>, c: Vector<T>)
where
    UniquePtrArray_2<[T; 0], *mut T>: rt::Destroy,
    UniqueArray<T>: rt::Destroy + Begin<*mut T>,
{
    unique_copy_of_with_size(ret, data_2::<_, *mut T>(c), size(c));
}
