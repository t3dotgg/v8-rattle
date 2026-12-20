// Copyright 2019 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// -----------------------------------------------------------------------------
// File: inlined_vector.h
// -----------------------------------------------------------------------------
//
// This header file contains the declaration and definition of an "inlined
// vector" which behaves in an equivalent fashion to a `std::vector`, except
// that storage for small sequences of the vector are provided inline without
// requiring any heap allocation.
//
// An `absl::InlinedVector<T, N>` specifies the default capacity `N` as one of
// its template parameters. Instances where `size() <= N` hold contained
// elements in inline space. Typically `N` is very small so that sequences that
// are expected to be short do not require allocations.
//
// An `absl::InlinedVector` does not usually require a specific allocator. If
// the inlined vector grows beyond its initial constraints, it will need to
// allocate (as any normal `std::vector` would). This is usually performed with
// the default allocator (defined as `std::allocator<T>`). Optionally, a custom
// allocator type may be specified as `A` in `absl::InlinedVector<T, N, A>`.
//
// From third_party/abseil-cpp/absl/container/inlined_vector.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::imports::throw_std_length_error;
use crate::include::v8_local_handle::Data;
use crate::lib::absl::base::internal::hardening::{
    hardening_assert_ge, hardening_assert_lt_payload, hardening_assert_lt_usize,
};
use crate::lib::absl::types::source_location::SourceLocation;
use crate::lib::iterator::distance;
use crate::lib::memory::{allocator, allocator_traits};
use crate::third_party::abseil_cpp::absl::container::internal::inlined_vector::{
    EmplaceBack, GetAllocatedCapacity, GetAllocatedData, GetAllocatedData_2, GetInlinedData, GetInlinedData_2,
    IteratorValueAdapterSourceLocationPtr, Storage, StorageData, StorageDataSourceLocation, StorageSourceLocation,
};
use crate::third_party::abseil_cpp::absl::status::internal::status_internal::Payload;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::inlined_vector::StorageDataU8;
#[cfg(feature = "v8")]
use crate::lib::absl::strings::internal::str_format::arg::FormatArgImpl;

/// -----------------------------------------------------------------------------
/// InlinedVector
/// -----------------------------------------------------------------------------
///
/// An `absl::InlinedVector` is designed to be a drop-in replacement for
/// `std::vector` for use cases where the vector's size is sufficiently small
/// that it can be inlined. If the inlined vector does grow beyond its estimated
/// capacity, it will trigger an initial allocation on the heap, and will behave
/// as a `std::vector`. The API of the `absl::InlinedVector` within this file is
/// designed to cover the same API footprint as covered by `std::vector`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InlinedVector<T, const N: usize, U = StorageData<T, N>> {
    pub storage: Storage<T, N, U>,
    pub _of: std::marker::PhantomData<T>,
}

pub type InlinedVectorSourceLocation = InlinedVector<SourceLocation, 1, StorageDataSourceLocation>;

#[cfg(feature = "v8")]
pub type InlinedVectorFormatArgImpl = InlinedVector<FormatArgImpl, 4, StorageData<FormatArgImpl, 4>>;

#[cfg(feature = "unittests")]
pub type InlinedVectorU8 = InlinedVector<u8, 2048, StorageDataU8>;

impl<T: Copy, U: Copy> InlinedVector<T, 1, U> {
    // ---------------------------------------------------------------------------
    // InlinedVector Constructors and Destructor
    // ---------------------------------------------------------------------------

    /// Creates an empty inlined vector with a value-initialized allocator.
    #[inline]
    pub unsafe fn new() -> Self { Self { storage: Storage::<T, 1, U>::new(), _of: std::marker::PhantomData } }

    // ---------------------------------------------------------------------------
    // InlinedVector Member Accessors
    // ---------------------------------------------------------------------------

    /// `InlinedVector::empty()`
    ///
    /// Returns whether the inlined vector contains no elements.
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }

    /// `InlinedVector::emplace_back(...)`
    ///
    /// Constructs and inserts an element using `args...` in the inlined vector at
    /// `end()`, returning a `reference` to the newly emplaced element.
    #[inline]
    pub unsafe fn emplace_back<V: Copy, Args0: Copy>(this: *mut Self, args: V) -> *mut T
    where
        Storage<T, 1, U>: EmplaceBack<V, T, Args0>,
    {
        if Self::size(this) == Self::max_size(this) {
            throw_std_length_error(c"InlinedVector::emplace_back failed length check".as_ptr());
        }
        <Storage<T, 1, U> as EmplaceBack<V, T, Args0>>::emplace_back(&raw mut (*this).storage, args)
    }
}

impl InlinedVector<Payload, 1> {
    /// Creates an inlined vector by copying the contents of `other` using
    /// `other`'s allocator.
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        Self::construct_with_other(
            this,
            other,
            *<Storage<Payload, 1>>::get_allocator_const(&raw const (*other).storage),
        );
    }

    /// Creates an inlined vector by copying the contents of `other` using the
    /// provided `allocator`.
    #[inline]
    pub unsafe fn construct_with_other(this: *mut Self, other: *const Self, allocator: allocator<Payload>) {
        (*this).storage = <Storage<Payload, 1>>::with_allocator(allocator);
        // Fast path: if the other vector is empty, there's nothing for us to do.
        if Self::empty(other) {
            return;
        }
        // Fast path: if the value type is trivially copy constructible, we know the
        // allocator doesn't do anything fancy, and there is nothing on the heap
        // then we know it is legal for us to simply memcpy the other vector's
        // inlined bytes to form our copy of its elements.
        <Storage<Payload, 1>>::init_from(&raw mut (*this).storage, &raw const (*other).storage);
    }

    #[inline]
    pub unsafe fn destroy_payload(this: *mut Self) { <Storage<Payload, 1>>::destroy_payload(&raw mut (*this).storage); }

    /// `InlinedVector::operator[](...)`
    ///
    /// Returns a `reference` to the `i`th element of the inlined vector.
    #[inline]
    pub unsafe fn index(this: *mut Self, i: usize) -> *mut Payload {
        hardening_assert_lt_usize(i, Self::size(this));
        Self::data(this).add(i)
    }

    /// Overload of `InlinedVector::operator[](...)` that returns a
    /// `const_reference` to the `i`th element of the inlined vector.
    #[inline]
    pub unsafe fn index_const(this: *const Self, i: usize) -> *const Payload {
        hardening_assert_lt_usize(i, Self::size(this));
        Self::data_const(this).add(i)
    }

    /// `InlinedVector::begin()`
    ///
    /// Returns an `iterator` to the beginning of the inlined vector.
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut Payload { Self::data(this) }

    /// Overload of `InlinedVector::push_back(...)` for inserting `v` at `end()`
    /// using move semantics.
    #[inline]
    pub unsafe fn push_back_payload(this: *mut Self, v: *mut Payload) {
        Self::emplace_back::<*mut Payload, Payload>(this, v);
    }

    /// `InlinedVector::erase(...)`
    ///
    /// Erases the element at `pos`, returning an `iterator` pointing to where the
    /// erased element was located.
    ///
    /// NOTE: may return `end()`, which is not dereferenceable.
    #[inline]
    pub unsafe fn erase(this: *mut Self, pos: *const Payload) -> *mut Payload {
        hardening_assert_ge::<Payload>(pos, Self::cbegin(this));
        hardening_assert_lt_payload(pos, Self::cend(this));
        // https://gcc.gnu.org/bugzilla/show_bug.cgi?id=102329#c2
        // It appears that GCC thinks that since `pos` is a const pointer and may
        // point to uninitialized memory at this point, a warning should be
        // issued. But `pos` is actually only used to compute an array index to
        // write to.

        <Storage<Payload, 1>>::erase(&raw mut (*this).storage, pos, pos.add(1))
    }
}

impl<T: Copy, const N: usize, U: Copy> InlinedVector<T, N, U> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        Storage<T, N, U>: GetAllocatedData<T> + GetAllocatedCapacity,
    {
        Storage::<T, N, U>::destroy(&raw mut (*this).storage);
    }

    /// `InlinedVector::size()`
    ///
    /// Returns the number of elements in the inlined vector.
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { Storage::<T, N, U>::get_size(&raw const (*this).storage) }

    /// `InlinedVector::max_size()`
    ///
    /// Returns the maximum number of elements the inlined vector can hold.
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        // One bit of the size storage is used to indicate whether the inlined
        // vector contains allocated memory. As a result, the maximum size that the
        // inlined vector can express is the minimum of the limit of how many
        // objects we can allocate and std::numeric_limits<size_type>::max() / 2.
        allocator_traits::<allocator<T>>::max_size::<allocator<T>, T>(*Storage::<T, N, U>::get_allocator_const(
            &raw const (*this).storage,
        ))
        .min(usize::MAX / 2)
    }

    /// `InlinedVector::data()`
    ///
    /// Returns a `pointer` to the elements of the inlined vector. This pointer
    /// can be used to access and modify the contained elements.
    ///
    /// NOTE: only elements within [`data()`, `data() + size()`) are valid.
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut T
    where
        Storage<T, N, U>: GetAllocatedData<T> + GetInlinedData_2<T>,
    {
        if Storage::<T, N, U>::get_is_allocated(&raw const (*this).storage) {
            <Storage<T, N, U> as GetAllocatedData<T>>::get_allocated_data(&raw mut (*this).storage)
        } else {
            <Storage<T, N, U> as GetInlinedData_2<T>>::get_inlined_data(&raw mut (*this).storage)
        }
    }

    /// Overload of `InlinedVector::data()` that returns a `const_pointer` to the
    /// elements of the inlined vector. This pointer can be used to access but not
    /// modify the contained elements.
    ///
    /// NOTE: only elements within [`data()`, `data() + size()`) are valid.
    #[inline]
    pub unsafe fn data_const(this: *const Self) -> *const T
    where
        Storage<T, N, U>: GetAllocatedData_2<T> + GetInlinedData<T>,
    {
        if Storage::<T, N, U>::get_is_allocated(&raw const (*this).storage) {
            <Storage<T, N, U> as GetAllocatedData_2<T>>::get_allocated_data(&raw const (*this).storage)
        } else {
            <Storage<T, N, U> as GetInlinedData<T>>::get_inlined_data(&raw const (*this).storage)
        }
    }

    /// Overload of `InlinedVector::begin()` that returns a `const_iterator` to
    /// the beginning of the inlined vector.
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> *const T
    where
        Storage<T, N, U>: GetAllocatedData_2<T> + GetInlinedData<T>,
    {
        Self::data_const(this)
    }

    /// Overload of `InlinedVector::end()` that returns a `const_iterator` to the
    /// end of the inlined vector.
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> *const T
    where
        Storage<T, N, U>: GetAllocatedData_2<T> + GetInlinedData<T>,
    {
        Self::data_const(this).add(Self::size(this))
    }

    /// `InlinedVector::cbegin()`
    ///
    /// Returns a `const_iterator` to the beginning of the inlined vector.
    #[inline]
    pub unsafe fn cbegin(this: *const Self) -> *const T
    where
        Storage<T, N, U>: GetAllocatedData_2<T> + GetInlinedData<T>,
    {
        Self::begin_const(this)
    }

    /// `InlinedVector::cend()`
    ///
    /// Returns a `const_iterator` to the end of the inlined vector.
    #[inline]
    pub unsafe fn cend(this: *const Self) -> *const T
    where
        Storage<T, N, U>: GetAllocatedData_2<T> + GetInlinedData<T>,
    {
        Self::end_const(this)
    }
}

impl InlinedVectorSourceLocation {
    /// Overload of `InlinedVector::operator=(...)` that replaces the elements of
    /// the inlined vector with copies of the elements of `other`.
    #[inline]
    pub unsafe fn assign_inlined_vector(this: *mut Self, other: *const Self) -> *mut Self {
        if this as *const Self != other {
            let other_data = Self::data_const(other);
            Self::assign(this, other_data, other_data.add(Self::size(other)));
        }
        this
    }

    /// Overload of `InlinedVector::assign(...)` to replace the contents of the
    /// inlined vector with the range [`first`, `last`).
    ///
    /// NOTE: this overload is for iterators that are "forward" category or better.
    #[inline]
    pub unsafe fn assign(this: *mut Self, first: *const SourceLocation, last: *const SourceLocation) {
        let s = distance::<*const SourceLocation>(first, last) as usize;
        if s > Self::max_size(this) {
            throw_std_length_error(c"InlinedVector::assign failed length check".as_ptr());
        }
        StorageSourceLocation::assign(&raw mut (*this).storage, IteratorValueAdapterSourceLocationPtr::new(first), s);
    }

    /// `InlinedVector::push_back(...)`
    ///
    /// Inserts a copy of `v` in the inlined vector at `end()`.
    #[inline]
    pub unsafe fn push_back(this: *mut Self, v: *const SourceLocation) {
        Self::emplace_back::<*const SourceLocation, *const SourceLocation>(this, v);
    }
}

impl rt::Destroy for InlinedVector<Payload, 1> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InlinedVector<Payload, 1>) { <InlinedVector<Payload, 1>>::destroy_payload(this) }
}

impl Destroy<(), (), (), 0, 0, 0> for InlinedVector<Payload, 1> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { <InlinedVector<Payload, 1>>::destroy_payload(this) }
}

impl<T: Copy, const N: usize, U: Copy> Data<*const InlinedVector<T, N, U>, *const T> for InlinedVector<T, N, U>
where
    Storage<T, N, U>: GetAllocatedData_2<T> + GetInlinedData<T>,
{
    #[inline(always)]
    unsafe fn data(this: *const Self) -> *const T { InlinedVector::<T, N, U>::data_const(this) }
}
