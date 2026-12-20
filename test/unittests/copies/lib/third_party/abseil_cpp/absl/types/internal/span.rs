//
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
// From third_party/abseil-cpp/absl/types/internal/span.h

use crate::lib::__vector::vector::vector_string;
use crate::lib::string::string;
use crate::src::copies::lib::__vector::vector::{vector_u32, vector_u8};
use crate::test_::unittests::copies::lib::__algorithm::equal::equal_const_i32_ptr_const_i32_ptr;
use crate::test_::unittests::copies::lib::__vector::vector::{vector_IRObject, vector_tuple_i32_i32_vector_u8_bool};
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::types::span::Span_const_i32;
use crate::test_::unittests::copies::lib::tuple::tuple_i32_i32_vector_u8_bool;
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;

// Wrappers for access to container data pointers.
#[inline]
pub unsafe fn GetDataImpl_const_vector_IRObject(c: *const vector_IRObject, p2: i8) -> *const IRObject {
    vector_IRObject::data(c)
}

#[inline]
pub unsafe fn GetDataImpl_const_vector_string(c: *const vector_string, p2: i8) -> *const string {
    vector_string::__Cr_data_const_42e31(c)
}

#[inline]
pub unsafe fn GetDataImpl_273c(
    c: *const vector_tuple_i32_i32_vector_u8_bool,
    p2: i8,
) -> *const tuple_i32_i32_vector_u8_bool {
    vector_tuple_i32_i32_vector_u8_bool::data(c)
}

#[inline]
pub unsafe fn GetDataImpl_const_vector_u8(c: *const vector_u8, p2: i8) -> *const u8 { vector_u8::data_const(c) }

#[inline]
pub unsafe fn GetDataImpl_const_vector_u32(c: *const vector_u32, p2: i8) -> *const u32 { vector_u32::data(c) }

#[inline]
pub unsafe fn GetData_const_vector_IRObject(c: *const vector_IRObject) -> *const IRObject {
    GetDataImpl_const_vector_IRObject(c, 0)
}

#[inline]
pub unsafe fn GetData_const_vector_string(c: *const vector_string) -> *const string {
    GetDataImpl_const_vector_string(c, 0)
}

#[inline]
pub unsafe fn GetData_98ff(c: *const vector_tuple_i32_i32_vector_u8_bool) -> *const tuple_i32_i32_vector_u8_bool {
    GetDataImpl_273c(c, 0)
}

#[inline]
pub unsafe fn GetData_const_vector_u8(c: *const vector_u8) -> *const u8 { GetDataImpl_const_vector_u8(c, 0) }

#[inline]
pub unsafe fn GetData_const_vector_u32(c: *const vector_u32) -> *const u32 { GetDataImpl_const_vector_u32(c, 0) }

#[inline]
pub unsafe fn EqualImpl_Span_const_i32(a: Span_const_i32, b: Span_const_i32) -> bool {
    equal_const_i32_ptr_const_i32_ptr(a.begin(), a.end(), b.begin(), b.end())
}
