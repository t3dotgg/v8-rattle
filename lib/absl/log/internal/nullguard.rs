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

use std::marker::PhantomData;
use crate::imports::k_char_null;
use crate::lib::absl::log::internal::log_message::Guard;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullGuard<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

impl<T: Copy> NullGuard<T> {
    #[inline]
    pub unsafe fn guard(v: Ptr<T>) -> Ptr<T> { v }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullGuardI8 {
    pub _empty: u8,
}

impl NullGuardI8 {
    #[inline]
    pub unsafe fn guard(v: Ptr<i8>) -> Ptr<i8> { if !v.is_null() { v } else { k_char_null.p().data() } }
}

rt::forward!(NullGuardI8 as Guard: guard(v: Ptr<i8>) -> Ptr<i8> = Self::guard);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullGuardStr {
    pub _empty: u8,
}

impl NullGuardStr {
    #[inline]
    pub unsafe fn guard(v: Ptr<i8>) -> Ptr<i8> { if !v.is_null() { v } else { k_char_null.p().data() } }
}

rt::forward!(NullGuardStr as Guard: guard(v: Ptr<i8>) -> Ptr<i8> = Self::guard);
