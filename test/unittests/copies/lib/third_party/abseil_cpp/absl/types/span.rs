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

use crate::copies::lib::third_party::abseil_cpp::absl::base::internal::hardening::HardeningAssertLT_usize_usize;
use crate::lib::__vector::vector::vector_string;
use crate::lib::initializer_list::initializer_list_string;
use crate::lib::string::string;
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_format::arg::FormatArgImpl;
use crate::src::copies::lib::__vector::vector::{__Cr_vector_u16_afb8d, vector_i32, vector_u32, vector_u8};
use crate::src::copies::lib::initializer_list::initializer_list_u8;
use crate::src::copies::lib::third_party::abseil_cpp::absl::types::span::Span_const_FormatArgImpl;
use crate::src::regexp::regexp_flags::Flag;
use crate::test_::unittests::copies::lib::__vector::vector::{vector_IRObject, vector_tuple_i32_i32_vector_u8_bool};
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::base::internal::hardening::{
    HardeningAssertGE_usize_usize, HardeningAssertGT_usize_usize, HardeningAssertLE_const_Flag_ptr_const_Flag_ptr,
};
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::types::internal::span::{
    EqualImpl_Span_const_i32, GetData_98ff, GetData_const_vector_IRObject, GetData_const_vector_string,
    GetData_const_vector_u32, GetData_const_vector_u8,
};
use crate::test_::unittests::copies::lib::tuple::{
    tuple_WasmOpcode_25df, tuple_WasmOpcode_7741, tuple_WasmOpcode_Float32, tuple_WasmOpcode_Float32_Float32,
    tuple_i32_i32_vector_u8_bool,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{HashStateBase_MixingHashState, MixingHashState};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;

// A span is conceptually a pointer (ptr) and a length (size) into an already
// existing array of contiguous memory; the array it represents references the
// elements "ptr[0] .. ptr[size-1]". Passing a properly-constructed `Span`
// instead of raw pointers avoids many issues related to index out of bounds
// errors.
//
// Spans may also be constructed from containers holding contiguous sequences.
// Such containers must supply `data()` and `size() const` methods (e.g
// `std::vector<T>`, `absl::InlinedVector<T, N>`). All implicit conversions to
// `absl::Span` from such containers will create spans of type `const T`;
// spans which can mutate their values (of type `T`) must use explicit
// constructors.
//
// A `Span<T>` is somewhat analogous to an `absl::string_view`, but for an array
// of elements of type `T`, and unlike an `absl::string_view`, a span can hold a
// reference to mutable data. A user of `Span` must ensure that the data being
// pointed to outlives the `Span` itself.
//
// You can construct a `Span<T>` in several ways:
//
//   * Explicitly from a reference to a container type
//   * Explicitly from a pointer and size
//   * Implicitly from a container type (but only for spans of type `const T`)
//   * Using the `MakeSpan()` or `MakeConstSpan()` factory functions.
//
// Examples:
//
//   // Construct a Span explicitly from a container:
//   std::vector<int> v = {1, 2, 3, 4, 5};
//   auto span = absl::Span<const int>(v);
//
//   // Construct a Span explicitly from a C-style array:
//   int a[5] =  {1, 2, 3, 4, 5};
//   auto span = absl::Span<const int>(a);
//
//   // Construct a Span implicitly from a container
//   void MyRoutine(absl::Span<const int> a) {
//     ...
//   }
//   std::vector v = {1,2,3,4,5};
//   MyRoutine(v)                     // convert to Span<const T>
//
// Note that `Span` objects, in addition to requiring that the memory they
// point to remains alive, must also ensure that such memory does not get
// reallocated. Therefore, to avoid undefined behavior, containers with
// associated spans should not invoke operations that may reallocate memory
// (such as resizing) or invalidate iterators into the container.
//
// One common use for a `Span` is when passing arguments to a routine that can
// accept a variety of array types (e.g. a `std::vector`, `absl::InlinedVector`,
// a C-style array, etc.). Instead of creating overloads for each case, you
// can simply specify a `Span` as the argument to such a routine.
//
// Example:
//
//   void MyRoutine(absl::Span<const int> a) {
//     ...
//   }
//
//   std::vector v = {1,2,3,4,5};
//   MyRoutine(v);
//
//   absl::InlinedVector<int, 4> my_inline_vector;
//   MyRoutine(my_inline_vector);
//
//   // Explicit constructor from pointer,size
//   int* my_array = new int[10];
//   MyRoutine(absl::Span<const int>(my_array, 10));
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Span_i8 {
    pub ptr_: *mut i8,
    pub len_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Span_const_IRObject {
    pub ptr_: *const IRObject,
    pub len_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Span_const_i32 {
    pub ptr_: *const i32,
    pub len_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Span_const_string {
    pub ptr_: *const string,
    pub len_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Span_14a1 {
    pub ptr_: *const tuple_i32_i32_vector_u8_bool,
    pub len_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Span_ece5 {
    pub ptr_: *const tuple_WasmOpcode_7741,
    pub len_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Span_53df {
    pub ptr_: *const tuple_WasmOpcode_Float32_Float32,
    pub len_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Span_const_tuple_WasmOpcode_Float32 {
    pub ptr_: *const tuple_WasmOpcode_Float32,
    pub len_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Span_29dd {
    pub ptr_: *const tuple_WasmOpcode_25df,
    pub len_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Span_const_vector_i32 {
    pub ptr_: *const vector_i32,
    pub len_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Span_const_vector_u8 {
    pub ptr_: *const vector_u8,
    pub len_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Span_const_vector_u16 {
    pub ptr_: *const __Cr_vector_u16_afb8d,
    pub len_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Span_const_u8 {
    pub ptr_: *const u8,
    pub len_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Span_const_u32 {
    pub ptr_: *const u32,
    pub len_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Span_const_Flag {
    pub ptr_: *const Flag,
    pub len_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Span_u8 {
    pub ptr_: *mut u8,
    pub len_: usize,
}

impl Span_const_FormatArgImpl {
    #[inline]
    pub unsafe fn new() -> Self { Self::new_FormatArgImpl_ptr(std::ptr::null::<FormatArgImpl>(), 0) }
}

impl Span_const_IRObject {
    #[inline]
    pub unsafe fn new() -> Self { Self::new_IRObject_ptr(std::ptr::null::<IRObject>(), 0) }
}

impl Span_const_string {
    #[inline]
    pub unsafe fn new() -> Self { Self::new_string_ptr(std::ptr::null::<string>(), 0) }
}

impl Span_const_u8 {
    #[inline]
    pub unsafe fn new() -> Self { Self::new_u8_ptr(std::ptr::null::<u8>(), 0) }
}

impl Span_const_IRObject {
    #[inline]
    pub unsafe fn new_IRObject_ptr(array: *const IRObject, length: usize) -> Self { Self { ptr_: array, len_: length } }
}

impl Span_const_i32 {
    #[inline]
    pub unsafe fn new(array: *const i32, length: usize) -> Self { Self { ptr_: array, len_: length } }
}

impl Span_const_string {
    #[inline]
    pub unsafe fn new_string_ptr(array: *const string, length: usize) -> Self { Self { ptr_: array, len_: length } }
}

impl Span_14a1 {
    #[inline]
    pub unsafe fn new(array: *const tuple_i32_i32_vector_u8_bool, length: usize) -> Self {
        Self { ptr_: array, len_: length }
    }
}

impl Span_ece5 {
    #[inline]
    pub unsafe fn new(array: *const tuple_WasmOpcode_7741, length: usize) -> Self { Self { ptr_: array, len_: length } }
}

impl Span_53df {
    #[inline]
    pub unsafe fn new(array: *const tuple_WasmOpcode_Float32_Float32, length: usize) -> Self {
        Self { ptr_: array, len_: length }
    }
}

impl Span_const_tuple_WasmOpcode_Float32 {
    #[inline]
    pub unsafe fn new(array: *const tuple_WasmOpcode_Float32, length: usize) -> Self {
        Self { ptr_: array, len_: length }
    }
}

impl Span_29dd {
    #[inline]
    pub unsafe fn new(array: *const tuple_WasmOpcode_25df, length: usize) -> Self { Self { ptr_: array, len_: length } }
}

impl Span_const_vector_i32 {
    #[inline]
    pub unsafe fn new(array: *const vector_i32, length: usize) -> Self { Self { ptr_: array, len_: length } }
}

impl Span_const_vector_u8 {
    #[inline]
    pub unsafe fn new(array: *const vector_u8, length: usize) -> Self { Self { ptr_: array, len_: length } }
}

impl Span_const_vector_u16 {
    #[inline]
    pub unsafe fn new(array: *const __Cr_vector_u16_afb8d, length: usize) -> Self { Self { ptr_: array, len_: length } }
}

impl Span_const_u8 {
    #[inline]
    pub unsafe fn new_u8_ptr(array: *const u8, length: usize) -> Self { Self { ptr_: array, len_: length } }
}

impl Span_const_u32 {
    #[inline]
    pub unsafe fn new(array: *const u32, length: usize) -> Self { Self { ptr_: array, len_: length } }
}

impl Span_const_Flag {
    #[inline]
    pub unsafe fn new(array: *const Flag, length: usize) -> Self { Self { ptr_: array, len_: length } }
}

impl Span_u8 {
    #[inline]
    pub unsafe fn new(array: *mut u8, length: usize) -> Self { Self { ptr_: array, len_: length } }
}

impl Span_ece5 {
    // Implicit conversion constructors
    #[inline]
    pub unsafe fn new_2(a: *const [tuple_WasmOpcode_7741; 2]) -> Self {
        Self::new(a as *const tuple_WasmOpcode_7741, 2)
    }
}

impl Span_53df {
    #[inline]
    pub unsafe fn new_10(a: *const [tuple_WasmOpcode_Float32_Float32; 10]) -> Self {
        Self::new(a as *const tuple_WasmOpcode_Float32_Float32, 10)
    }
}

impl Span_const_tuple_WasmOpcode_Float32 {
    #[inline]
    pub unsafe fn new_2(a: *const [tuple_WasmOpcode_Float32; 2]) -> Self {
        Self::new(a as *const tuple_WasmOpcode_Float32, 2)
    }
}

impl Span_29dd {
    #[inline]
    pub unsafe fn new_23(a: *const [tuple_WasmOpcode_25df; 23]) -> Self {
        Self::new(a as *const tuple_WasmOpcode_25df, 23)
    }
}

impl Span_const_IRObject {
    // Implicit reference constructor for a read-only `Span<const T>` type
    #[inline]
    pub unsafe fn new_vector_IRObject_8cb6(v: *const vector_IRObject) -> Self {
        Self::new_IRObject_ptr(GetData_const_vector_IRObject(v), vector_IRObject::size(v))
    }
}

impl Span_const_string {
    #[inline]
    pub unsafe fn new_vector_string_3063(v: *const vector_string) -> Self {
        Self::new_string_ptr(GetData_const_vector_string(v), vector_string::__Cr_size_const_b1cb9(v))
    }
}

impl Span_14a1 {
    #[inline]
    pub unsafe fn new_2599(v: *const vector_tuple_i32_i32_vector_u8_bool) -> Self {
        Self::new(GetData_98ff(v), vector_tuple_i32_i32_vector_u8_bool::size(v))
    }
}

impl Span_const_u8 {
    #[inline]
    pub unsafe fn new_vector_u8_void_vector_u8_i32(v: *const vector_u8) -> Self {
        Self::new_u8_ptr(GetData_const_vector_u8(v), vector_u8::size(v))
    }
}

impl Span_const_u32 {
    #[inline]
    pub unsafe fn new_vector_u32_void_vector_u32_i32(v: *const vector_u32) -> Self {
        Self::new(GetData_const_vector_u32(v), vector_u32::size(v))
    }
}

impl Span_const_string {
    // Implicit constructor from an initializer list, making it possible to pass a
    // brace-enclosed initializer list to a function expecting a `Span`. Such
    // spans constructed from an initializer list must be of type `Span<const T>`.
    //
    //   void Process(absl::Span<const int> x);
    //   Process({1, 2, 3});
    //
    // Note that as always the array referenced by the span must outlive the span.
    // Since an initializer list constructor acts as if it is fed a temporary
    // array (cf. C++ standard [dcl.init.list]/5), it's safe to use this
    // constructor only when the `std::initializer_list` itself outlives the span.
    // In order to meet this requirement it's sufficient to ensure that neither
    // the span nor a copy of it is used outside of the expression in which it's
    // created:
    //
    //   // Assume that this function uses the array directly, not retaining any
    //   // copy of the span or pointer to any of its elements.
    //   void Process(absl::Span<const int> ints);
    //
    //   // Okay: the std::initializer_list<int> will reference a temporary array
    //   // that isn't destroyed until after the call to Process returns.
    //   Process({ 17, 19 });
    //
    //   // Not okay: the storage used by the std::initializer_list<int> is not
    //   // allowed to be referenced after the first line.
    //   absl::Span<const int> ints = { 17, 19 };
    //   Process(ints);
    //
    //   // Not okay for the same reason as above: even when the elements of the
    //   // initializer list expression are not temporaries the underlying array
    //   // is, so the initializer list must still outlive the span.
    //   const int foo = 17;
    //   absl::Span<const int> ints = { foo };
    //   Process(ints);
    //
    #[inline]
    pub unsafe fn new_const_string_const_string(v: initializer_list_string) -> Self {
        Self::new_string_ptr(v.begin(), v.size())
    }
}

impl Span_const_u8 {
    #[inline]
    pub unsafe fn new_const_u8_const_u8(v: initializer_list_u8) -> Self { Self::new_u8_ptr(v.begin(), v.size()) }
}

impl Span_const_IRObject {
    // Span::data()
    //
    // Returns a pointer to the span's underlying array of data (which is held
    // outside the span).
    #[inline]
    pub unsafe fn data(self) -> *const IRObject { self.ptr_ }
}

impl Span_const_i32 {
    #[inline]
    pub unsafe fn data(self) -> *const i32 { self.ptr_ }
}

impl Span_const_string {
    #[inline]
    pub unsafe fn data(self) -> *const string { self.ptr_ }
}

impl Span_14a1 {
    #[inline]
    pub unsafe fn data(self) -> *const tuple_i32_i32_vector_u8_bool { self.ptr_ }
}

impl Span_ece5 {
    #[inline]
    pub unsafe fn data(self) -> *const tuple_WasmOpcode_7741 { self.ptr_ }
}

impl Span_53df {
    #[inline]
    pub unsafe fn data(self) -> *const tuple_WasmOpcode_Float32_Float32 { self.ptr_ }
}

impl Span_const_tuple_WasmOpcode_Float32 {
    #[inline]
    pub unsafe fn data(self) -> *const tuple_WasmOpcode_Float32 { self.ptr_ }
}

impl Span_29dd {
    #[inline]
    pub unsafe fn data(self) -> *const tuple_WasmOpcode_25df { self.ptr_ }
}

impl Span_const_vector_i32 {
    #[inline]
    pub unsafe fn data(self) -> *const vector_i32 { self.ptr_ }
}

impl Span_const_vector_u8 {
    #[inline]
    pub unsafe fn data(self) -> *const vector_u8 { self.ptr_ }
}

impl Span_const_vector_u16 {
    #[inline]
    pub unsafe fn data(self) -> *const __Cr_vector_u16_afb8d { self.ptr_ }
}

impl Span_const_u8 {
    #[inline]
    pub unsafe fn data(self) -> *const u8 { self.ptr_ }
}

impl Span_const_u32 {
    #[inline]
    pub unsafe fn data(self) -> *const u32 { self.ptr_ }
}

impl Span_const_Flag {
    #[inline]
    pub unsafe fn data(self) -> *const Flag { self.ptr_ }
}

impl Span_u8 {
    #[inline]
    pub unsafe fn data(self) -> *mut u8 { self.ptr_ }
}

impl Span_const_IRObject {
    // Span::size()
    //
    // Returns the size of this span.
    #[inline]
    pub unsafe fn size(self) -> usize { self.len_ }
}

impl Span_const_i32 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.len_ }
}

impl Span_const_string {
    #[inline]
    pub unsafe fn size(self) -> usize { self.len_ }
}

impl Span_14a1 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.len_ }
}

impl Span_ece5 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.len_ }
}

impl Span_53df {
    #[inline]
    pub unsafe fn size(self) -> usize { self.len_ }
}

impl Span_const_tuple_WasmOpcode_Float32 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.len_ }
}

impl Span_29dd {
    #[inline]
    pub unsafe fn size(self) -> usize { self.len_ }
}

impl Span_const_vector_i32 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.len_ }
}

impl Span_const_vector_u8 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.len_ }
}

impl Span_const_vector_u16 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.len_ }
}

impl Span_const_u8 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.len_ }
}

impl Span_const_u32 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.len_ }
}

impl Span_const_Flag {
    #[inline]
    pub unsafe fn size(self) -> usize { self.len_ }
}

impl Span_u8 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.len_ }
}

impl Span_const_u8 {
    // Span::empty()
    //
    // Returns a boolean indicating whether or not this span is considered empty.
    #[inline]
    pub unsafe fn empty(self) -> bool { self.size() == 0 }
}

impl Span_const_Flag {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.size() == 0 }
}

impl Span_const_IRObject {
    // Span::operator[]
    //
    // Returns a reference to the i'th element of this span.
    #[inline]
    pub unsafe fn op_index(self, i: usize) -> *const IRObject {
        HardeningAssertLT_usize_usize(i, self.size());
        self.ptr_.add(i)
    }
}

impl Span_const_string {
    #[inline]
    pub unsafe fn op_index(self, i: usize) -> *const string {
        HardeningAssertLT_usize_usize(i, self.size());
        self.ptr_.add(i)
    }
}

impl Span_const_u8 {
    #[inline]
    pub unsafe fn op_index(self, i: usize) -> *const u8 {
        HardeningAssertLT_usize_usize(i, self.size());
        self.ptr_.add(i)
    }
}

impl Span_const_Flag {
    #[inline]
    pub unsafe fn op_index(self, i: usize) -> *const Flag {
        HardeningAssertLT_usize_usize(i, self.size());
        self.ptr_.add(i)
    }
}

impl Span_u8 {
    #[inline]
    pub unsafe fn op_index(self, i: usize) -> *mut u8 {
        HardeningAssertLT_usize_usize(i, self.size());
        self.ptr_.add(i)
    }
}

impl Span_const_IRObject {
    // Span::front()
    //
    // Returns a reference to the first element of this span. The span must not
    // be empty.
    #[inline]
    pub unsafe fn front(self) -> *const IRObject {
        HardeningAssertGT_usize_usize(self.size(), 0);
        self.data()
    }

    // Span::begin()
    //
    // Returns an iterator pointing to the first element of this span, or `end()`
    // if the span is empty.
    #[inline]
    pub unsafe fn begin(self) -> *const IRObject { self.data() }
}

impl Span_const_i32 {
    #[inline]
    pub unsafe fn begin(self) -> *const i32 { self.data() }
}

impl Span_const_string {
    #[inline]
    pub unsafe fn begin(self) -> *const string { self.data() }
}

impl Span_14a1 {
    #[inline]
    pub unsafe fn begin(self) -> *const tuple_i32_i32_vector_u8_bool { self.data() }
}

impl Span_ece5 {
    #[inline]
    pub unsafe fn begin(self) -> *const tuple_WasmOpcode_7741 { self.data() }
}

impl Span_53df {
    #[inline]
    pub unsafe fn begin(self) -> *const tuple_WasmOpcode_Float32_Float32 { self.data() }
}

impl Span_const_tuple_WasmOpcode_Float32 {
    #[inline]
    pub unsafe fn begin(self) -> *const tuple_WasmOpcode_Float32 { self.data() }
}

impl Span_29dd {
    #[inline]
    pub unsafe fn begin(self) -> *const tuple_WasmOpcode_25df { self.data() }
}

impl Span_const_vector_i32 {
    #[inline]
    pub unsafe fn begin(self) -> *const vector_i32 { self.data() }
}

impl Span_const_vector_u8 {
    #[inline]
    pub unsafe fn begin(self) -> *const vector_u8 { self.data() }
}

impl Span_const_vector_u16 {
    #[inline]
    pub unsafe fn begin(self) -> *const __Cr_vector_u16_afb8d { self.data() }
}

impl Span_const_u8 {
    #[inline]
    pub unsafe fn begin(self) -> *const u8 { self.data() }
}

impl Span_const_Flag {
    #[inline]
    pub unsafe fn begin(self) -> *const Flag { self.data() }
}

impl Span_const_IRObject {
    // Span::end()
    //
    // Returns an iterator pointing just beyond the last element at the
    // end of this span. This iterator acts as a placeholder; attempting to
    // access it results in undefined behavior.
    #[inline]
    pub unsafe fn end(self) -> *const IRObject { self.data().add(self.size()) }
}

impl Span_const_i32 {
    #[inline]
    pub unsafe fn end(self) -> *const i32 { self.data().add(self.size()) }
}

impl Span_const_string {
    #[inline]
    pub unsafe fn end(self) -> *const string { self.data().add(self.size()) }
}

impl Span_14a1 {
    #[inline]
    pub unsafe fn end(self) -> *const tuple_i32_i32_vector_u8_bool { self.data().add(self.size()) }
}

impl Span_ece5 {
    #[inline]
    pub unsafe fn end(self) -> *const tuple_WasmOpcode_7741 { self.data().add(self.size()) }
}

impl Span_53df {
    #[inline]
    pub unsafe fn end(self) -> *const tuple_WasmOpcode_Float32_Float32 { self.data().add(self.size()) }
}

impl Span_const_tuple_WasmOpcode_Float32 {
    #[inline]
    pub unsafe fn end(self) -> *const tuple_WasmOpcode_Float32 { self.data().add(self.size()) }
}

impl Span_29dd {
    #[inline]
    pub unsafe fn end(self) -> *const tuple_WasmOpcode_25df { self.data().add(self.size()) }
}

impl Span_const_vector_i32 {
    #[inline]
    pub unsafe fn end(self) -> *const vector_i32 { self.data().add(self.size()) }
}

impl Span_const_vector_u8 {
    #[inline]
    pub unsafe fn end(self) -> *const vector_u8 { self.data().add(self.size()) }
}

impl Span_const_vector_u16 {
    #[inline]
    pub unsafe fn end(self) -> *const __Cr_vector_u16_afb8d { self.data().add(self.size()) }
}

impl Span_const_u8 {
    #[inline]
    pub unsafe fn end(self) -> *const u8 { self.data().add(self.size()) }
}

impl Span_const_Flag {
    #[inline]
    pub unsafe fn end(self) -> *const Flag { self.data().add(self.size()) }
}

impl Span_const_u8 {
    // Span::remove_prefix()
    //
    // Removes the first `n` elements from the span.
    #[inline]
    pub unsafe fn remove_prefix(this: *mut Self, n: usize) {
        HardeningAssertGE_usize_usize((*this).size(), n);
        (*this).ptr_ = (*this).ptr_.add(n);
        (*this).len_ = (*this).len_.wrapping_sub(n);
    }
}

// Support for absl::Hash.
#[inline]
pub unsafe fn AbslHashValue_MixingHashState(h: MixingHashState, v: Span_const_i32) -> MixingHashState {
    HashStateBase_MixingHashState::combine_contiguous_i32(h, v.data(), v.size())
}

// operator==
#[inline]
pub unsafe fn op_eq_const_i32(a: Span_const_i32, b: Span_const_i32) -> bool { EqualImpl_Span_const_i32(a, b) }

pub unsafe fn MakeSpan_const_Flag(begin: *const Flag, end: *const Flag) -> Span_const_Flag {
    HardeningAssertLE_const_Flag_ptr_const_Flag_ptr(begin, end);
    Span_const_Flag::new(begin, rt::ptr_diff(end, begin) as usize)
}
