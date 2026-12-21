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

use std::marker::PhantomData;
use crate::imports::throw_std_length_error;
use crate::lib::absl::base::internal::hardening::{
    hardening_assert_ge, hardening_assert_lt_payload, hardening_assert_lt_usize,
};
use crate::lib::absl::types::source_location::SourceLocation;
use crate::lib::iterator::distance;
use crate::lib::memory::{allocator, allocator_traits};
use crate::third_party::abseil_cpp::absl::container::internal::inlined_vector::{
    IteratorValueAdapter, Storage, StorageData, StorageDataSourceLocation,
};
use crate::third_party::abseil_cpp::absl::status::internal::status_internal::Payload;
#[cfg(feature = "v8")]
use crate::lib::absl::strings::internal::str_format::arg::FormatArgImpl;
use rt::{Place as _, Ptr, Text as _};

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
    pub _of: PhantomData<T>,
}

pub type Payloads = InlinedVector<Payload, 1>;

#[cfg(feature = "v8")]
pub type InlinedVectorFormatArgImpl = InlinedVector<FormatArgImpl, 4, StorageData<FormatArgImpl, 4>>;

impl<T: Copy, U: Copy> InlinedVector<T, 1, U> {
    // ---------------------------------------------------------------------------
    // InlinedVector Constructors and Destructor
    // ---------------------------------------------------------------------------

    /// Creates an empty inlined vector with a value-initialized allocator.
    #[inline]
    pub unsafe fn new() -> Self { Self { storage: Storage::new(), _of: PhantomData } }

    // ---------------------------------------------------------------------------
    // InlinedVector Member Accessors
    // ---------------------------------------------------------------------------

    /// `InlinedVector::empty()`
    ///
    /// Returns whether the inlined vector contains no elements.
    #[inline]
    pub unsafe fn empty(&self) -> bool { self.size() == 0 }

    /// `InlinedVector::emplace_back(...)`
    ///
    /// Constructs and inserts an element using `args...` in the inlined vector at
    /// `end()`, returning a `reference` to the newly emplaced element.
    #[inline]
    pub unsafe fn emplace_back<Args0: Copy>(&self, args: Ptr<T>) -> Ptr<T>
    where
        Storage<T, 1, U>: EmplaceBack<T, Args0>,
    {
        if self.size() == self.max_size() {
            throw_std_length_error(c"InlinedVector::emplace_back failed length check".as_ptr());
        }
        <Storage<T, 1, U> as EmplaceBack<T, Args0>>::emplace_back(&self.storage, args)
    }
}

impl Payloads {
    /// Creates an inlined vector by copying the contents of `other` using
    /// `other`'s allocator.
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        self.construct_with_other(other, *other.storage.get_allocator());
    }

    /// Creates an inlined vector by copying the contents of `other` using the
    /// provided `allocator`.
    #[inline]
    pub unsafe fn construct_with_other(&self, other: Ptr<Self>, allocator: allocator<Payload>) {
        self.m().storage = <Storage<Payload, 1>>::with_allocator(allocator);
        // Fast path: if the other vector is empty, there's nothing for us to do.
        if other.empty() {
            return;
        }
        // Fast path: if the value type is trivially copy constructible, we know the
        // allocator doesn't do anything fancy, and there is nothing on the heap
        // then we know it is legal for us to simply memcpy the other vector's
        // inlined bytes to form our copy of its elements.
        self.storage.init_from(other.storage.p());
    }

    /// `InlinedVector::operator[](...)`
    ///
    /// Returns a `reference` to the `i`th element of the inlined vector.
    #[inline]
    pub unsafe fn index_mut(&self, i: usize) -> Ptr<Payload> {
        hardening_assert_lt_usize(i, self.size());
        self.data_mut().add(i)
    }

    /// Overload of `InlinedVector::operator[](...)` that returns a
    /// `const_reference` to the `i`th element of the inlined vector.
    #[inline]
    pub unsafe fn index(&self, i: usize) -> Ptr<Payload> {
        hardening_assert_lt_usize(i, self.size());
        self.data().add(i)
    }

    /// `InlinedVector::begin()`
    ///
    /// Returns an `iterator` to the beginning of the inlined vector.
    #[inline]
    pub unsafe fn begin_mut(&self) -> Ptr<Payload> { self.data_mut() }

    /// Overload of `InlinedVector::push_back(...)` for inserting `v` at `end()`
    /// using move semantics.
    #[inline]
    pub unsafe fn push_back_payload(&self, v: Ptr<Payload>) { self.emplace_back::<Payload>(v); }

    /// `InlinedVector::erase(...)`
    ///
    /// Erases the element at `pos`, returning an `iterator` pointing to where the
    /// erased element was located.
    ///
    /// NOTE: may return `end()`, which is not dereferenceable.
    #[inline]
    pub unsafe fn erase(&self, pos: Ptr<Payload>) -> Ptr<Payload> {
        hardening_assert_ge(pos, self.cbegin());
        hardening_assert_lt_payload(pos, self.cend());
        // https://gcc.gnu.org/bugzilla/show_bug.cgi?id=102329#c2
        // It appears that GCC thinks that since `pos` is a const pointer and may
        // point to uninitialized memory at this point, a warning should be
        // issued. But `pos` is actually only used to compute an array index to
        // write to.

        self.storage.erase(pos, pos.add(1))
    }
}

impl<T: Copy, const N: usize, U: Copy> InlinedVector<T, N, U> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        Storage<T, N, U>: Destroy,
    {
        <Storage<T, N, U> as Destroy>::destroy(&self.storage);
    }

    /// `InlinedVector::size()`
    ///
    /// Returns the number of elements in the inlined vector.
    #[inline]
    pub unsafe fn size(&self) -> usize { self.storage.get_size() }

    /// `InlinedVector::max_size()`
    ///
    /// Returns the maximum number of elements the inlined vector can hold.
    #[inline]
    pub unsafe fn max_size(&self) -> usize {
        // One bit of the size storage is used to indicate whether the inlined
        // vector contains allocated memory. As a result, the maximum size that the
        // inlined vector can express is the minimum of the limit of how many
        // objects we can allocate and std::numeric_limits<size_type>::max() / 2.
        allocator_traits::<allocator<T>>::max_size::<_, T>(*self.storage.get_allocator()).min(usize::MAX / 2)
    }

    /// `InlinedVector::data()`
    ///
    /// Returns a `pointer` to the elements of the inlined vector. This pointer
    /// can be used to access and modify the contained elements.
    ///
    /// NOTE: only elements within [`data()`, `data() + size()`) are valid.
    #[inline]
    pub unsafe fn data_mut(&self) -> Ptr<T>
    where
        Storage<T, N, U>: GetAllocatedData<T> + GetInlinedData_2<T>,
    {
        if self.storage.get_is_allocated() {
            <Storage<T, N, U> as GetAllocatedData<T>>::get_allocated_data(&self.storage)
        } else {
            <Storage<T, N, U> as GetInlinedData_2<T>>::get_inlined_data(&self.storage)
        }
    }

    /// Overload of `InlinedVector::data()` that returns a `const_pointer` to the
    /// elements of the inlined vector. This pointer can be used to access but not
    /// modify the contained elements.
    ///
    /// NOTE: only elements within [`data()`, `data() + size()`) are valid.
    #[inline]
    pub unsafe fn data(&self) -> Ptr<T>
    where
        Storage<T, N, U>: GetAllocatedData_2<T> + GetInlinedData<T>,
    {
        if self.storage.get_is_allocated() {
            <Storage<T, N, U> as GetAllocatedData_2<T>>::get_allocated_data(&self.storage)
        } else {
            <Storage<T, N, U> as GetInlinedData<T>>::get_inlined_data(&self.storage)
        }
    }

    /// Overload of `InlinedVector::begin()` that returns a `const_iterator` to
    /// the beginning of the inlined vector.
    #[inline]
    pub unsafe fn begin(&self) -> Ptr<T>
    where
        Storage<T, N, U>: GetAllocatedData_2<T> + GetInlinedData<T>,
    {
        self.data()
    }

    /// Overload of `InlinedVector::end()` that returns a `const_iterator` to the
    /// end of the inlined vector.
    #[inline]
    pub unsafe fn end(&self) -> Ptr<T>
    where
        Storage<T, N, U>: GetAllocatedData_2<T> + GetInlinedData<T>,
    {
        self.data().add(self.size())
    }

    /// `InlinedVector::cbegin()`
    ///
    /// Returns a `const_iterator` to the beginning of the inlined vector.
    #[inline]
    pub unsafe fn cbegin(&self) -> Ptr<T>
    where
        Storage<T, N, U>: GetAllocatedData_2<T> + GetInlinedData<T>,
    {
        self.begin()
    }

    /// `InlinedVector::cend()`
    ///
    /// Returns a `const_iterator` to the end of the inlined vector.
    #[inline]
    pub unsafe fn cend(&self) -> Ptr<T>
    where
        Storage<T, N, U>: GetAllocatedData_2<T> + GetInlinedData<T>,
    {
        self.end()
    }
}

impl InlinedVector<SourceLocation, 1, StorageDataSourceLocation> {
    /// Overload of `InlinedVector::operator=(...)` that replaces the elements of
    /// the inlined vector with copies of the elements of `other`.
    #[inline]
    pub unsafe fn assign_inlined_vector(&self, other: Ptr<Self>) -> Ptr<Self> {
        if self.p() != other {
            let other_data = other.data();
            self.assign(other_data, other_data.add(other.size()));
        }
        self.p()
    }

    /// Overload of `InlinedVector::assign(...)` to replace the contents of the
    /// inlined vector with the range [`first`, `last`).
    ///
    /// NOTE: this overload is for iterators that are "forward" category or better.
    #[inline]
    pub unsafe fn assign(&self, first: Ptr<SourceLocation>, last: Ptr<SourceLocation>) {
        let s = distance(first, last) as usize;
        if s > self.max_size() {
            throw_std_length_error(c"InlinedVector::assign failed length check".as_ptr());
        }
        self.storage.assign(IteratorValueAdapter::new(first), s);
    }

    /// `InlinedVector::push_back(...)`
    ///
    /// Inserts a copy of `v` in the inlined vector at `end()`.
    #[inline]
    pub unsafe fn push_back(&self, v: Ptr<SourceLocation>) { self.emplace_back::<Ptr<SourceLocation>>(v); }
}

impl<T: Copy, const N: usize, U: Copy> rt::Destroy for InlinedVector<T, N, U>
where
    Storage<T, N, U>: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut InlinedVector<T, N, U>) { InlinedVector::<T, N, U>::destroy(&*this) }
}

pub trait Destroy: Sized {
    unsafe fn destroy(&self);
}

pub trait GetAllocatedData<T>: Sized {
    unsafe fn get_allocated_data(&self) -> Ptr<T>;
}

pub trait GetInlinedData_2<T>: Sized {
    unsafe fn get_inlined_data(&self) -> Ptr<T>;
}

pub trait GetAllocatedData_2<T>: Sized {
    unsafe fn get_allocated_data(&self) -> Ptr<T>;
}

pub trait GetInlinedData<T>: Sized {
    unsafe fn get_inlined_data(&self) -> Ptr<T>;
}

pub trait EmplaceBack<T, Args0>: Sized {
    unsafe fn emplace_back(&self, args: Ptr<T>) -> Ptr<T>;
}
