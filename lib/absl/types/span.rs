//
// Copyright 2017 The Abseil Authors.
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
// span.h
// -----------------------------------------------------------------------------
//
// This header file defines a `Span<T>` type for holding a reference to existing
// array data. The `Span` object, much like the `absl::string_view` object,
// does not own such data itself, and the data being referenced by the span must
// outlive the span itself. Unlike `view` type references, a span can hold a
// reference to mutable data (and can mutate it for underlying types of
// non-const T.) A span provides a lightweight way to pass a reference to such
// data.
//
// Additionally, this header file defines `MakeSpan()` and `MakeConstSpan()`
// factory functions, for clearly creating spans of type `Span<T>` or read-only
// `Span<const T>` when such types may be difficult to identify due to issues
// with implicit conversion.
//
// The C++20 standard includes a `std::span` type. As of January 2026, the
// differences between `absl::Span` and `std::span` are:
//    * `absl::Span` has `operator==` (which is likely a design bug,
//       per https://abseil.io/blog/20180531-regular-types)
//    * `absl::Span` has the factory functions `MakeSpan()` and
//      `MakeConstSpan()`
//    * bounds-checked access to `absl::Span` is accomplished with `at()`
//      however `std::span` now supports the same as of the draft C++26 standard
//    * `absl::Span` has compiler-provided move and copy constructors and
//      assignment.
//    * `absl::Span` has no `bytes()`, `size_bytes()`, `as_bytes()`, or
//      `as_writable_bytes()` methods
//    * `absl::Span` has no static extent template parameter, nor constructors
//      which exist only because of the static extent parameter.
//    * `absl::Span` has an explicit mutable-reference constructor
//    * `absl::Span::subspan(pos, len)` always truncates `len` to
//      `size() - pos`, whereas `std::span::subspan()` only truncates when the
//      `len` parameter is defaulted.
//
// For more information, see the class comments below.
//
// From third_party/abseil-cpp/absl/types/span.h

use crate::lib::absl::base::internal::hardening::hardening_assert_lt_usize;
use crate::lib::absl::types::internal::span::get_data;
use crate::lib::absl::types::source_location::SourceLocation;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::lib::tuple::tuple_2;
use crate::lib::vector::vector;
use crate::third_party::abseil_cpp::absl::container::inlined_vector::InlinedVectorSourceLocation;
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{AbslHashValue, MixingHashState};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::absl::types::span::absl_hash_value;
#[cfg(feature = "v8")]
use crate::src::utils::boxed_float::Float32;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_opcodes::WasmOpcode;

// ------------------------------------------------------------------------------
// Span
// ------------------------------------------------------------------------------
//
// A `Span` is an "array reference" type for holding a reference of contiguous
// array data; the `Span` object does not and cannot own such data itself. A
// span provides an easy way to provide overloads for anything operating on
// contiguous sequences without needing to manage pointers and array lengths
// manually.

/// A span is conceptually a pointer (ptr) and a length (size) into an already
/// existing array of contiguous memory; the array it represents references the
/// elements "ptr[0] .. ptr[size-1]". Passing a properly-constructed `Span`
/// instead of raw pointers avoids many issues related to index out of bounds
/// errors.
///
/// Spans may also be constructed from containers holding contiguous sequences.
/// Such containers must supply `data()` and `size() const` methods (e.g
/// `std::vector<T>`, `absl::InlinedVector<T, N>`). All implicit conversions to
/// `absl::Span` from such containers will create spans of type `const T`;
/// spans which can mutate their values (of type `T`) must use explicit
/// constructors.
///
/// A `Span<T>` is somewhat analogous to an `absl::string_view`, but for an array
/// of elements of type `T`, and unlike an `absl::string_view`, a span can hold a
/// reference to mutable data. A user of `Span` must ensure that the data being
/// pointed to outlives the `Span` itself.
///
/// You can construct a `Span<T>` in several ways:
///
///   * Explicitly from a reference to a container type
///   * Explicitly from a pointer and size
///   * Implicitly from a container type (but only for spans of type `const T`)
///   * Using the `make_span()` or `MakeConstSpan()` factory functions.
///
/// Examples:
///
///   // Construct a Span explicitly from a container:
///   std::vector<int> v = {1, 2, 3, 4, 5};
///   auto span = absl::Span<const int>(v);
///
///   // Construct a Span explicitly from a C-style array:
///   int a[5] =  {1, 2, 3, 4, 5};
///   auto span = absl::Span<const int>(a);
///
///   // Construct a Span implicitly from a container
///   void MyRoutine(absl::Span<const int> a) {
///     ...
///   }
///   std::vector v = {1,2,3,4,5};
///   MyRoutine(v)                     // convert to Span<const T>
///
/// Note that `Span` objects, in addition to requiring that the memory they
/// point to remains alive, must also ensure that such memory does not get
/// reallocated. Therefore, to avoid undefined behavior, containers with
/// associated spans should not invoke operations that may reallocate memory
/// (such as resizing) or invalidate iterators into the container.
///
/// One common use for a `Span` is when passing arguments to a routine that can
/// accept a variety of array types (e.g. a `std::vector`, `absl::InlinedVector`,
/// a C-style array, etc.). Instead of creating overloads for each case, you
/// can simply specify a `Span` as the argument to such a routine.
///
/// Example:
///
///   void MyRoutine(absl::Span<const int> a) {
///     ...
///   }
///
///   std::vector v = {1,2,3,4,5};
///   MyRoutine(v);
///
///   absl::InlinedVector<int, 4> my_inline_vector;
///   MyRoutine(my_inline_vector);
///
///   // Explicit constructor from pointer,size
///   int* my_array = new int[10];
///   MyRoutine(absl::Span<const int>(my_array, 10));
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Span<T, U = *const T> {
    pub ptr: U,
    pub len: usize,
    pub _of: std::marker::PhantomData<T>,
}

#[cfg(feature = "unittests")]
pub type SpanWasmOpcode = Span<tuple_2<WasmOpcode, Float32>>;

impl Span<SourceLocation, *mut SourceLocation> {
    #[inline]
    pub unsafe fn new_source_location() -> Self { Self::with_array(std::ptr::null_mut::<SourceLocation>(), 0) }
}

impl<T: Copy> Span<T> {
    #[inline]
    pub unsafe fn new() -> Self { Self::with_array(std::ptr::null::<T>(), 0) }

    /// Implicit conversion constructors
    #[inline]
    pub unsafe fn from_wasm_opcode<const N: usize>(a: *const [T; N]) -> Self { Self::with_array(a as *const T, N) }

    /// Implicit reference constructor for a read-only `Span<const T>` type
    #[inline]
    pub unsafe fn from_vector(v: *const vector<T, allocator<T>>) -> Self {
        Self::with_array(get_data::<vector<T, allocator<T>>, T>(v), vector::<T, allocator<T>>::size(v))
    }

    /// Implicit constructor from an initializer list, making it possible to pass a
    /// brace-enclosed initializer list to a function expecting a `Span`. Such
    /// spans constructed from an initializer list must be of type `Span<const T>`.
    ///
    ///   void Process(absl::Span<const int> x);
    ///   Process({1, 2, 3});
    ///
    /// Note that as always the array referenced by the span must outlive the span.
    /// Since an initializer list constructor acts as if it is fed a temporary
    /// array (cf. C++ standard [dcl.init.list]/5), it's safe to use this
    /// constructor only when the `std::initializer_list` itself outlives the span.
    /// In order to meet this requirement it's sufficient to ensure that neither
    /// the span nor a copy of it is used outside of the expression in which it's
    /// created:
    ///
    ///   // Assume that this function uses the array directly, not retaining any
    ///   // copy of the span or pointer to any of its elements.
    ///   void Process(absl::Span<const int> ints);
    ///
    ///   // Okay: the std::initializer_list<int> will reference a temporary array
    ///   // that isn't destroyed until after the call to Process returns.
    ///   Process({ 17, 19 });
    ///
    ///   // Not okay: the storage used by the std::initializer_list<int> is not
    ///   // allowed to be referenced after the first line.
    ///   absl::Span<const int> ints = { 17, 19 };
    ///   Process(ints);
    ///
    ///   // Not okay for the same reason as above: even when the elements of the
    ///   // initializer list expression are not temporaries the underlying array
    ///   // is, so the initializer list must still outlive the span.
    ///   const int foo = 17;
    ///   absl::Span<const int> ints = { foo };
    ///   Process(ints);
    ///
    #[inline]
    pub unsafe fn from_initializer_list(v: initializer_list<T>) -> Self { Self::with_array(v.begin(), v.size()) }

    /// Span::empty()
    ///
    /// Returns a boolean indicating whether or not this span is considered empty.
    #[inline]
    pub unsafe fn empty(self) -> bool { self.size() == 0 }

    /// Span::operator[]
    ///
    /// Returns a reference to the i'th element of this span.
    #[inline]
    pub unsafe fn index(self, i: usize) -> *const T {
        hardening_assert_lt_usize(i, self.size());
        self.ptr.add(i)
    }

    /// Span::begin()
    ///
    /// Returns an iterator pointing to the first element of this span, or `end()`
    /// if the span is empty.
    #[inline]
    pub unsafe fn begin(self) -> *const T { self.data() }

    /// Span::end()
    ///
    /// Returns an iterator pointing just beyond the last element at the
    /// end of this span. This iterator acts as a placeholder; attempting to
    /// access it results in undefined behavior.
    #[inline]
    pub unsafe fn end(self) -> *const T { self.data().add(self.size()) }
}

impl<T: Copy, U: Copy> Span<T, U> {
    #[inline]
    pub unsafe fn with_array(array: U, length: usize) -> Self {
        Self { ptr: array, len: length, _of: std::marker::PhantomData }
    }

    // Accessors

    /// Span::data()
    ///
    /// Returns a pointer to the span's underlying array of data (which is held
    /// outside the span).
    #[inline]
    pub unsafe fn data(self) -> U { self.ptr }

    /// Span::size()
    ///
    /// Returns the size of this span.
    #[inline]
    pub unsafe fn size(self) -> usize { self.len }
}

#[cfg(feature = "unittests")]
impl AbslHashValue<Span<i32>, i32, MixingHashState> for MixingHashState {
    #[inline(always)]
    unsafe fn absl_hash_value(h: Self, v: Span<i32>) -> Self { absl_hash_value(h, v) }
}

/// make_span()
///
/// Constructs a mutable `Span<T>`, deducing `T` automatically from either a
/// container or pointer+size.
///
/// Because a read-only `Span<const T>` is implicitly constructed from container
/// types regardless of whether the container itself is a const container,
/// constructing mutable spans of type `Span<T>` from containers requires
/// explicit constructors. The container-accepting version of `make_span()`
/// deduces the type of `T` by the constness of the pointer received from the
/// container's `data()` member. Similarly, the pointer-accepting version returns
/// a `Span<const T>` if `T` is `const`, and a `Span<T>` otherwise.
///
/// Examples:
///
///   void MyRoutine(absl::Span<MyComplicatedType> a) {
///     ...
///   };
///   // my_vector is a container of non-const types
///   std::vector<MyComplicatedType> my_vector;
///
///   // Constructing a Span implicitly attempts to create a Span of type
///   // `Span<const T>`
///   MyRoutine(my_vector);                // error, type mismatch
///
///   // Explicitly constructing the Span is verbose
///   MyRoutine(absl::Span<MyComplicatedType>(my_vector));
///
///   // Use make_span() to make an absl::Span<T>
///   MyRoutine(absl::make_span(my_vector));
///
///   // Construct a span from an array ptr+size
///   absl::Span<T> my_span() {
///     return absl::make_span(&array[0], num_elements);
///   }
///
/// NOTE: To avoid undefined behavior if the container is empty, use `.data()`
/// or pass the container directly instead of using `&v[0]` or `&v[v.size()]`.
///
#[inline]
pub unsafe fn make_span_ptr(ptr: *const SourceLocation, size: usize) -> Span<SourceLocation> {
    <Span<SourceLocation>>::with_array(ptr, size)
}

#[inline]
pub unsafe fn make_span(c: *const InlinedVectorSourceLocation) -> Span<SourceLocation> {
    make_span_ptr(get_data::<InlinedVectorSourceLocation, SourceLocation>(c), InlinedVectorSourceLocation::size(c))
}
