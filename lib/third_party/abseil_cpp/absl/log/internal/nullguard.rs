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
use crate::lib::__filesystem::path::path;
use crate::lib::string::string;
use crate::test_::unittests::copies::lib::array::array_i8_7;
use crate::third_party::re2::src::re2::prefilter::Prefilter_Op;
use crate::third_party::re2::src::re2::prog::InstOp;
use crate::third_party::re2::src::re2::re2::{RE2_Anchor, RE2_Options_Encoding};
use crate::third_party::re2::src::re2::regexp::RegexpOp;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullGuard_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullGuard_isize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullGuard_InstOp {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullGuard_Op {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullGuard_Anchor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullGuard_Encoding {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullGuard_RegexpOp {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullGuard_path {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullGuard_string_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullGuard_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullGuard_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullGuard_u16 {
    pub _empty: u8,
}

impl NullGuard_i32 {
    #[inline]
    pub unsafe fn Guard(v: *const i32) -> *const i32 { v }
}

impl NullGuard_isize {
    #[inline]
    pub unsafe fn Guard(v: *const isize) -> *const isize { v }
}

impl NullGuard_InstOp {
    #[inline]
    pub unsafe fn Guard(v: *const InstOp) -> *const InstOp { v }
}

impl NullGuard_Op {
    #[inline]
    pub unsafe fn Guard(v: *const Prefilter_Op) -> *const Prefilter_Op { v }
}

impl NullGuard_Anchor {
    #[inline]
    pub unsafe fn Guard(v: *const RE2_Anchor) -> *const RE2_Anchor { v }
}

impl NullGuard_Encoding {
    #[inline]
    pub unsafe fn Guard(v: *const RE2_Options_Encoding) -> *const RE2_Options_Encoding { v }
}

impl NullGuard_RegexpOp {
    #[inline]
    pub unsafe fn Guard(v: *const RegexpOp) -> *const RegexpOp { v }
}

impl NullGuard_path {
    #[inline]
    pub unsafe fn Guard(v: *const path) -> *const path { v }
}

impl NullGuard_string_ptr {
    #[inline]
    pub unsafe fn Guard(v: *const *mut string) -> *const *mut string { v }
}

impl NullGuard_u8 {
    #[inline]
    pub unsafe fn Guard(v: *const u8) -> *const u8 { v }
}

impl NullGuard_usize {
    #[inline]
    pub unsafe fn Guard(v: *const usize) -> *const usize { v }
}

impl NullGuard_u16 {
    #[inline]
    pub unsafe fn Guard(v: *const u16) -> *const u16 { v }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullGuard_i8_ptr {
    pub _empty: u8,
}

impl NullGuard_i8_ptr {
    #[inline]
    pub unsafe fn Guard(v: *const i8) -> *const i8 { if !v.is_null() { v } else { array_i8_7::data(kCharNull.p()) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullGuard_const_i8_ptr {
    pub _empty: u8,
}

impl NullGuard_const_i8_ptr {
    #[inline]
    pub unsafe fn Guard(v: *const i8) -> *const i8 { if !v.is_null() { v } else { array_i8_7::data(kCharNull.p()) } }
}
