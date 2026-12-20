// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/unique-array.h

use crate::include::v8_maybe;
use crate::include::v8_maybe::Destroy;
use crate::lib::algorithm::{Equal, EqualImpl, __equal_to, equal_with_last2, fill_n};
use crate::lib::functional::__identity;
use crate::lib::iterator::{Rbegin, Rend, __wrap_iter, data_const, reverse_iterator, size_array_3};
use crate::lib::memory::{
    DefaultDeleteArray, Release, Reset, ResetWithPtr, UniquePtrArray_2, make_unique_for_overwrite,
    make_unique_for_overwrite_2, make_unique_with_n,
};
use crate::lib::span::span;
use crate::src::base::logging::EqString;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_mutation_helpers;
#[cfg(feature = "v8")]
use crate::src::base::algorithm::{copy, copy_str};
#[cfg(feature = "v8")]
use crate::src::copies::base::unique_array;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::ValueType;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_coverage::WasmCodeRange;

/// A dynamically allocated `unique_ptr<T[]>` keeping track of the size. This is
/// analogous to std::dynarray or base::HeapArray in Chromium.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniqueArray<T, U = *mut T> {
    pub data: UniquePtrArray_2<[T; 0], U>,
    pub length: usize,
    pub _of: std::marker::PhantomData<T>,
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
    pub unsafe fn new() -> Self
    where
        UniquePtrArray_2<[T; 0], U>: New<DefaultDeleteArray<[T; 0]>>,
    {
        Self {
            data: <UniquePtrArray_2<[T; 0], U> as New<DefaultDeleteArray<[T; 0]>>>::new(),
            length: 0,
            _of: std::marker::PhantomData,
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
    pub unsafe fn begin(this: *const Self) -> U { (*this).data.get() }

    /// In addition to `begin`, do provide a `data()` accessor for API
    /// compatibility with other sequential containers.
    #[inline]
    pub unsafe fn data(this: *const Self) -> U { Self::begin(this) }

    /// Returns a `std::span<T>` view of the data in this array.
    #[inline]
    pub unsafe fn as_span(this: *const Self) -> span<T, U>
    where
        span<T, U>: NewWithFirst<U>,
    {
        <span<T, U> as NewWithFirst<U>>::new(Self::begin(this), Self::size(this))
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
        UniquePtrArray_2::<[T; 0], *mut T>::destroy_2(&raw mut (*this).data);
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
        Self: rt::Destroy,
    {
        if size == 0 {
            *ret = Self::new();
            return;
        }
        Self::new_for_overwrite(ret, size);
        let _arr = rt::guard(ret);
        fill_n::<*mut T, usize, T>(Self::begin(ret), size, &raw const init);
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
        Self: rt::Destroy,
    {
        Self::new_for_overwrite(ret, size);
        let _result = rt::guard(ret);
        copy_str::<T>(data, data.add(size), Self::begin(ret));
        core::mem::forget(_result);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn copied_from_data_ptr(ret: *mut Self, data: *const T, size: usize)
    where
        UniquePtrArray_2<[T; 0], *mut T>: rt::Destroy,
        Self: rt::Destroy,
    {
        Self::new_for_overwrite(ret, size);
        let _result = rt::guard(ret);
        copy::<T>(data, data.add(size), Self::begin(ret));
        core::mem::forget(_result);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn assign_2(this: *mut Self, other: *mut Self) -> *mut Self
    where
        T: rt::Destroy,
    {
        UniquePtrArray_2::<[T; 0], *mut T>::assign_move_array_unique_ptr_move(
            &raw mut (*this).data,
            &raw mut (*other).data,
        );
        (*this).length = (*other).length;
        (*other).length = 0;
        this
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> *mut T { Self::begin(this).add((*this).length) }

    /// Access individual array elements - checks bounds in debug mode.
    #[inline]
    pub unsafe fn index(this: *const Self, index: usize) -> *mut T { (*this).data.index(index) }

    #[inline]
    pub unsafe fn index_2(this: *const Self, index: usize) -> *mut T {
        UniquePtrArray_2::<[T; 0], *mut T>::index_2(&raw const (*this).data, index)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn subspan(this: *const Self, offset: usize, count: usize) -> span<T> {
        Self::as_span(this).subspan(offset, count)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn with_data(mut data: UniquePtrArray_2<[T; 0], *mut T>, length: usize) -> Self
    where
        UniquePtrArray_2<[T; 0], *mut T>: rt::Destroy,
    {
        let _data = rt::guard(&raw mut data);
        Self {
            data: UniquePtrArray_2::<[T; 0], *mut T>::new_move(&raw mut data),
            length,
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy, U: Copy> Destroy<(), (), (), 0, 0, 0> for UniqueArray<T, U>
where
    UniquePtrArray_2<[T; 0], U>: Reset,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { UniqueArray::<T, U>::destroy(this) }
}

impl<T: Copy> UniqueArray<i32, T> {
    #[inline]
    pub unsafe fn copied_from(ret: *mut Self, that: span<i32, *const i32>)
    where
        Self: CopiedFrom<i32>,
    {
        <Self as CopiedFrom<i32>>::copied_from(ret, that.data(), that.size());
    }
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
        UniquePtrArray_2::<[T; 0], *const T>::assign(&raw mut (*this).data, &raw mut (*other).data);
        (*this).length = (*other).length;
        (*other).length = 0;
        this
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> *const T { Self::begin(this).add((*this).length) }

    #[inline]
    pub unsafe fn index(this: *const Self, index: usize) -> *const T { (*this).data.index(index) }
}

#[cfg(feature = "unittests")]
rt::forward!(UniqueArray<i32, *const i32> as CopiedFrom<i32>: copied_from(ret: *mut Self, data: *const i32, size: usize) = UniqueArray::<i32, *const i32>::copied_from_data);

#[cfg(feature = "v8")]
impl<T: Copy> CopiedFrom<T> for UniqueArray<T>
where
    UniquePtrArray_2<[T; 0], *mut T>: rt::Destroy,
    Self: rt::Destroy,
{
    #[inline(always)]
    unsafe fn copied_from(ret: *mut Self, data: *const T, size: usize) {
        <UniqueArray<T>>::copied_from_data_ptr(ret, data, size)
    }
}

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

impl<T: Copy, U: Copy> container_mutation_helpers::Size for UniqueArray<T, U> {
    #[inline(always)]
    unsafe fn size(this: *const Self) -> usize { UniqueArray::<T, U>::size(this) }
}

impl<T: Copy> End<*mut T> for UniqueArray<T> {
    #[inline(always)]
    unsafe fn end(this: *const Self) -> *mut T { <UniqueArray<T>>::end(this) }
}

impl<T: Copy> End<*const T> for UniqueArray<T, *const T> {
    #[inline(always)]
    unsafe fn end(this: *const Self) -> *const T { UniqueArray::<T, *const T>::end(this) }
}

impl<T: Copy, U: Copy> crate::lib::absl::types::internal::span::Data<*const UniqueArray<T, U>, U>
    for UniqueArray<T, U>
{
    #[inline(always)]
    unsafe fn data(this: *const Self) -> U { UniqueArray::<T, U>::data(this) }
}

#[cfg(feature = "v8")]
rt::forward!(UniqueArray<ValueType> as Rbegin<*mut ValueType>: rbegin(this: *const Self) -> reverse_iterator<*mut ValueType> = <UniqueArray<ValueType>>::rbegin);
#[cfg(feature = "v8")]
rt::forward!(UniqueArray<ValueType> as Rend<*mut ValueType>: rend(this: *const Self) -> reverse_iterator<*mut ValueType> = <UniqueArray<ValueType>>::rend);

pub trait NewWithFirst<_It>: Sized {
    unsafe fn new(__first: _It, __count: usize) -> Self;
}

#[inline]
pub unsafe fn eq<T: Copy>(lhs: *const UniqueArray<T>, rhs: *const UniqueArray<T>) -> bool
where
    *mut T: EqualImpl<*mut T, __equal_to, __identity>,
{
    equal_with_last2::<*mut T, *mut T>(
        <UniqueArray<T>>::begin(lhs),
        <UniqueArray<T>>::end(lhs),
        <UniqueArray<T>>::begin(rhs),
        <UniqueArray<T>>::end(rhs),
    )
}

impl<T: Copy> EqString<T> for *const UniqueArray<T>
where
    *mut T: EqualImpl<*mut T, __equal_to, __identity>,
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
    equal_with_last2::<U, __wrap_iter<*const T>>(
        UniqueArray::<T, U>::begin(lhs),
        <UniqueArray<T, U> as End<U>>::end(lhs),
        rhs.begin(),
        rhs.end(),
    )
}

/// Construct a UniqueArray from a start pointer and a size.
/// The data will be copied.
#[cfg(feature = "v8")]
#[inline]
pub unsafe fn unique_copy_of_with_size<T: Copy>(ret: *mut UniqueArray<T>, data: *const T, size: usize)
where
    UniquePtrArray_2<[T; 0], *mut T>: rt::Destroy,
    UniqueArray<T>: rt::Destroy,
{
    <UniqueArray<T>>::copied_from_data(ret, data, size);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn unique_copy_of_with_size_ptr<T: Copy>(ret: *mut UniqueArray<T>, data: *const T, size: usize)
where
    UniquePtrArray_2<[T; 0], *mut T>: rt::Destroy,
    UniqueArray<T>: rt::Destroy,
{
    <UniqueArray<T>>::copied_from_data_ptr(ret, data, size);
}

#[cfg(feature = "unittests")]
rt::forward!(*mut UniqueArray<i8> as UniqueCopyOf<i8>: unique_copy_of(ret: Self, data: *const i8, size: usize) = unique_copy_of_with_size::<i8>);
#[cfg(feature = "v8")]
rt::forward!(*mut UniqueArray<u8> as UniqueCopyOf<u8>: unique_copy_of(ret: Self, data: *const u8, size: usize) = unique_copy_of_with_size::<u8>);
#[cfg(feature = "v8")]
rt::forward!(*mut UniqueArray<i32> as UniqueCopyOf<i32>: unique_copy_of(ret: Self, data: *const i32, size: usize) = unique_copy_of_with_size_ptr::<i32>);
#[cfg(feature = "v8")]
rt::forward!(*mut UniqueArray<u32> as UniqueCopyOf<u32>: unique_copy_of(ret: Self, data: *const u32, size: usize) = unique_copy_of_with_size_ptr::<u32>);
#[cfg(feature = "v8")]
rt::forward!(*mut UniqueArray<u16> as UniqueCopyOf<u16>: unique_copy_of(ret: Self, data: *const u16, size: usize) = unique_copy_of_with_size_ptr::<u16>);
#[cfg(feature = "v8")]
rt::forward!(*mut UniqueArray<WasmCodeRange> as UniqueCopyOf<WasmCodeRange>: unique_copy_of(ret: Self, data: *const WasmCodeRange, size: usize) = unique_array::unique_copy_of);

pub trait UniqueCopyOf<T>: Sized {
    unsafe fn unique_copy_of(ret: Self, data: *const T, size: usize);
}

/// Construct a UniqueArray from anything compatible with std::data and
/// std::size (e.g. an array, or a container providing a `data()` and `size()`
/// accessor). The data will be copied.
#[inline]
pub unsafe fn unique_copy_of_array<T: Copy, const N: usize>(ret: *mut UniqueArray<T>, c: *const [T; N])
where
    *mut UniqueArray<T>: UniqueCopyOf<T>,
{
    <*mut UniqueArray<T> as UniqueCopyOf<T>>::unique_copy_of(ret, data_const::<T, N>(c), size_array_3::<T, N>(c));
}

#[inline]
pub unsafe fn unique_copy_of<T: Copy, U: Copy, Container: Copy>(ret: *mut UniqueArray<T>, c: U)
where
    *mut UniqueArray<T>: UniqueCopyOf<T>,
    U: Data<*const T, Container> + Size<Container>,
{
    <*mut UniqueArray<T> as UniqueCopyOf<T>>::unique_copy_of(
        ret,
        <U as Data<*const T, Container>>::data(c),
        <U as Size<Container>>::size(c),
    );
}

#[inline]
pub unsafe fn unique_copy_of_2<T: Copy, U: Copy, Container: Copy>(ret: *mut UniqueArray<T>, c: U)
where
    *mut UniqueArray<T>: UniqueCopyOf<T>,
    U: Data<*mut T, Container> + Size<Container>,
{
    <*mut UniqueArray<T> as UniqueCopyOf<T>>::unique_copy_of(
        ret,
        <U as Data<*mut T, Container>>::data(c),
        <U as Size<Container>>::size(c),
    );
}

pub trait Data<T, _Cont>: Sized {
    unsafe fn data(__c: Self) -> T;
}

pub trait Size<_Cont>: Sized {
    unsafe fn size(__c: Self) -> usize;
}
