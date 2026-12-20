// Copyright 2008 Google Inc.
// All Rights Reserved.
//
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
// notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
// copyright notice, this list of conditions and the following disclaimer
// in the documentation and/or other materials provided with the
// distribution.
//     * Neither the name of Google Inc. nor the names of its
// contributors may be used to endorse or promote products derived from
// this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From third_party/googletest/src/googletest/include/gtest/internal/gtest-type-util.h

use crate::lib::memory::allocator;
use crate::lib::string::basic_string;
use crate::lib::vector::VectorWasmType;
use crate::src::compiler::turboshaft::types::{FloatType, WordType};
use crate::src::objects::swiss_hash_table_helpers::{GroupPortableImpl, GroupSse2Impl, GroupSse2Polyfill};
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::SimpleGCedVtable;

/// get_type_name<T>() returns a human-readable name of type T if and only if
/// RTTI is enabled, otherwise it returns a dummy type name.
/// NB: This function is also used in Google Mock, so don't move it inside of
/// the typed-test-only section below.
pub unsafe fn get_type_name(ret: *mut basic_string<i8>) {
    <basic_string<i8>>::construct_with_s(ret, c"<type>".as_ptr(), rt::zeroed!(allocator<i8>));
}

/// The template "selector" struct TemplateSel<Tmpl> is used to
/// represent Tmpl, which must be a class template with one type
/// parameter, as a type.  TemplateSel<Tmpl>::Bind<T>::type is defined
/// as the type Tmpl<T>.  This allows us to actually instantiate the
/// template "selected" by TemplateSel<Tmpl>.
///
/// This trick is necessary for simulating typedef for class templates,
/// which C++ doesn't support directly.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateSel {
    pub _empty: u8,
}

/// Tuple-like type lists
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types<Head_, Tail_0> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Head_, Tail_0)>,
}

pub type TypesLarge = Types<SimpleGCedVtable<64>, SimpleGCedVtable<131072>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_12<Head_, Tail_0, Tail_1, Tail_2, Tail_3, Tail_4> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Head_, Tail_0, Tail_1, Tail_2, Tail_3, Tail_4)>,
}

pub type TypesU32F32 = Types_12<i32, u32, isize, usize, f32, f64>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_5<Head_, Tail_0, Tail_1, Tail_2, Tail_3, Tail_4, Tail_5, Tail_6, Tail_7, Tail_8, Tail_13, Tail_14> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(
        Head_,
        Tail_0,
        Tail_1,
        Tail_2,
        Tail_3,
        Tail_4,
        Tail_5,
        Tail_6,
        Tail_7,
        Tail_8,
        Tail_13,
        Tail_14,
    )>,
}

pub type TypesU32I64F32 = Types_5<i32, u32, isize, usize, i64, u64, i8, u8, i16, u16, f32, f64>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_6<Head_, Tail_0, Tail_1, Tail_2, Tail_3, Tail_4, Tail_5, Tail_6, Tail_7, Tail_8, Tail_11, Tail_12> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(
        Head_,
        Tail_0,
        Tail_1,
        Tail_2,
        Tail_3,
        Tail_4,
        Tail_5,
        Tail_6,
        Tail_7,
        Tail_8,
        Tail_11,
        Tail_12,
    )>,
}

pub type TypesU32I64 = Types_6<i32, u32, isize, usize, i64, u64, i8, u8, i16, u16, isize, usize>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_13<Head_, Tail_0, Tail_1, Tail_2> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Head_, Tail_0, Tail_1, Tail_2)>,
}

pub type TypesU32 = Types_13<i32, u32, isize, usize>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_4<Head_, Tail_0, Tail_1, Tail_2, Tail_3, Tail_4, Tail_5, Tail_6, Tail_7, Tail_8, Tail_9, Tail_10> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(
        Head_,
        Tail_0,
        Tail_1,
        Tail_2,
        Tail_3,
        Tail_4,
        Tail_5,
        Tail_6,
        Tail_7,
        Tail_8,
        Tail_9,
        Tail_10,
    )>,
}

pub type TypesU64F32 = Types_4<i64, u64, i8, u8, i16, u16, i32, u32, isize, usize, f32, f64>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_14<Head_, Tail_0, Tail_1, Tail_2, Tail_3, Tail_4, Tail_5, Tail_6, Tail_7, Tail_8> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Head_, Tail_0, Tail_1, Tail_2, Tail_3, Tail_4, Tail_5, Tail_6, Tail_7, Tail_8)>,
}

pub type TypesU64 = Types_14<i64, u64, i8, u8, i16, u16, i32, u32, isize, usize>;

pub type TypesUsizeF32 = Types_13<isize, usize, f32, f64>;

pub type TypesUsizeI64F32 = Types_6<isize, usize, i64, u64, i8, u8, i16, u16, i32, u32, f32, f64>;

pub type TypesUsizeI64 = Types_4<isize, usize, i64, u64, i8, u8, i16, u16, i32, u32, isize, usize>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_15<Head_, Tail_0, Tail_1, Tail_2, Tail_3, Tail_4, Tail_5, Tail_6> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Head_, Tail_0, Tail_1, Tail_2, Tail_3, Tail_4, Tail_5, Tail_6)>,
}

pub type TypesU16F32 = Types_15<i16, u16, i32, u32, isize, usize, f32, f64>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_2<Head_, Tail_0, Tail_1, Tail_2, Tail_3, Tail_4, Tail_5, Tail_6, Tail_7, Tail_8, Tail_15, Tail_16> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(
        Head_,
        Tail_0,
        Tail_1,
        Tail_2,
        Tail_3,
        Tail_4,
        Tail_5,
        Tail_6,
        Tail_7,
        Tail_8,
        Tail_15,
        Tail_16,
    )>,
}

pub type TypesU16I64F32 = Types_2<i16, u16, i32, u32, isize, usize, i64, u64, i8, u8, f32, f64>;

pub type TypesU16I64 = Types_5<i16, u16, i32, u32, isize, usize, i64, u64, i8, u8, isize, usize>;

pub type TypesU16 = Types_12<i16, u16, i32, u32, isize, usize>;

pub type TypesU8F32 = Types_14<i8, u8, i16, u16, i32, u32, isize, usize, f32, f64>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesU8I64F32 {
    pub _empty: u8,
}

pub type TypesU8I64 = Types_2<i8, u8, i16, u16, i32, u32, isize, usize, i64, u64, isize, usize>;

pub type TypesU8 = Types_15<i8, u8, i16, u16, i32, u32, isize, usize>;

pub type TypesString = Types<VectorWasmType, basic_string<i8>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_16<Head_, Tail_0, Tail_1, Tail_2, Tail_3, Tail_4, Tail_5, Tail_6, Tail_7> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Head_, Tail_0, Tail_1, Tail_2, Tail_3, Tail_4, Tail_5, Tail_6, Tail_7)>,
}

pub type TypesI16F32 = Types_16<u8, i16, u16, i32, u32, isize, usize, f32, f64>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesI16I64F32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_3<Head_, Tail_0, Tail_1, Tail_2, Tail_3, Tail_4, Tail_5, Tail_6, Tail_7, Tail_8, Tail_14, Tail_15> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(
        Head_,
        Tail_0,
        Tail_1,
        Tail_2,
        Tail_3,
        Tail_4,
        Tail_5,
        Tail_6,
        Tail_7,
        Tail_8,
        Tail_14,
        Tail_15,
    )>,
}

pub type TypesI16I64 = Types_3<u8, i16, u16, i32, u32, isize, usize, i64, u64, i8, isize, usize>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_17<Head_, Tail_0, Tail_1, Tail_2, Tail_3, Tail_4, Tail_5> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Head_, Tail_0, Tail_1, Tail_2, Tail_3, Tail_4, Tail_5)>,
}

pub type TypesI16 = Types_17<u8, i16, u16, i32, u32, isize, usize>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_18<Head_, Tail_0, Tail_1, Tail_2, Tail_3> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Head_, Tail_0, Tail_1, Tail_2, Tail_3)>,
}

pub type TypesIsizeF32 = Types_18<u32, isize, usize, f32, f64>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_7<Head_, Tail_0, Tail_1, Tail_2, Tail_3, Tail_4, Tail_5, Tail_6, Tail_7, Tail_8, Tail_12, Tail_13> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(
        Head_,
        Tail_0,
        Tail_1,
        Tail_2,
        Tail_3,
        Tail_4,
        Tail_5,
        Tail_6,
        Tail_7,
        Tail_8,
        Tail_12,
        Tail_13,
    )>,
}

pub type TypesIsizeI64F32 = Types_7<u32, isize, usize, i64, u64, i8, u8, i16, u16, i32, f32, f64>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_8<Head_, Tail_0, Tail_1, Tail_2, Tail_3, Tail_4, Tail_5, Tail_6, Tail_7, Tail_8, Tail_10, Tail_11> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(
        Head_,
        Tail_0,
        Tail_1,
        Tail_2,
        Tail_3,
        Tail_4,
        Tail_5,
        Tail_6,
        Tail_7,
        Tail_8,
        Tail_10,
        Tail_11,
    )>,
}

pub type TypesIsizeI64 = Types_8<u32, isize, usize, i64, u64, i8, u8, i16, u16, i32, isize, usize>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_10<Head_, Tail_0, Tail_1> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Head_, Tail_0, Tail_1)>,
}

pub type TypesIsize = Types_10<u32, isize, usize>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_11<Head_, Tail_0, Tail_1, Tail_2, Tail_3, Tail_4, Tail_5, Tail_6, Tail_7, Tail_8, Tail_9> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(
        Head_,
        Tail_0,
        Tail_1,
        Tail_2,
        Tail_3,
        Tail_4,
        Tail_5,
        Tail_6,
        Tail_7,
        Tail_8,
        Tail_9,
    )>,
}

pub type TypesI8F32 = Types_11<u64, i8, u8, i16, u16, i32, u32, isize, usize, f32, f64>;

pub type TypesI8 = Types_16<u64, i8, u8, i16, u16, i32, u32, isize, usize>;

pub type TypesF32 = Types_10<usize, f32, f64>;

pub type TypesI64F32 = Types_8<usize, i64, u64, i8, u8, i16, u16, i32, u32, isize, f32, f64>;

pub type TypesI64 = Types_11<usize, i64, u64, i8, u8, i16, u16, i32, u32, isize, usize>;

pub type TypesI32F32 = Types_17<u16, i32, u32, isize, usize, f32, f64>;

pub type TypesI32I64F32 = Types_3<u16, i32, u32, isize, usize, i64, u64, i8, u8, i16, f32, f64>;

pub type TypesI32I64 = Types_7<u16, i32, u32, isize, usize, i64, u64, i8, u8, i16, isize, usize>;

pub type TypesI32 = Types_18<u16, i32, u32, isize, usize>;

pub type TypesFloat64Type = Types<FloatType<32>, FloatType<64>>;

pub type TypesWord64Type = Types<WordType<32>, WordType<64>>;

pub type TypesGroupSse2Polyfill = Types_10<GroupSse2Impl, GroupSse2Polyfill, GroupPortableImpl>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_9<Head_> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Head_>,
}
