// Copyright 2022 The Abseil Authors.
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
// File: log/internal/nullguard.h
// -----------------------------------------------------------------------------
//
// NullGuard exists such that NullGuard<T>::Guard(v) returns v, unless passed a
// nullptr_t, or a null char* or const char*, in which case it returns "(null)".
// This allows streaming NullGuard<T>::Guard(v) to an output stream without
// hitting undefined behavior for null values.
//
// From third_party/abseil-cpp/absl/log/internal/nullguard.h

use crate::imports::kCharNull;
use crate::lib::array::__Cr_array_b7f31;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullGuard<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> NullGuard<T> {
    #[inline]
    pub unsafe fn Guard(v: *const T) -> *const T { v }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullGuard_i8_ptr {
    pub _empty: u8,
}

impl NullGuard_i8_ptr {
    #[inline]
    pub unsafe fn Guard(v: *const i8) -> *const i8 {
        if !v.is_null() { v } else { __Cr_array_b7f31::<i8, 7>::data_const(kCharNull.p()) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullGuard_const_i8_ptr {
    pub _empty: u8,
}

impl NullGuard_const_i8_ptr {
    #[inline]
    pub unsafe fn Guard(v: *const i8) -> *const i8 {
        if !v.is_null() { v } else { __Cr_array_b7f31::<i8, 7>::data_const(kCharNull.p()) }
    }
}
