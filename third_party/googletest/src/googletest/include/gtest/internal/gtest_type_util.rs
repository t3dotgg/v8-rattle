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

use crate::lib::__memory::allocator::allocator;
use crate::lib::__vector::vector::vector_JsType;
use crate::lib::string::basic_string;
use crate::src::compiler::turboshaft::types::{FloatType, WordType};
use crate::src::objects::swiss_hash_table_helpers::{GroupPortableImpl, GroupSse2Impl, GroupSse2Polyfill};
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::SimpleGCed;

/// GetTypeName<T>() returns a human-readable name of type T if and only if
/// RTTI is enabled, otherwise it returns a dummy type name.
/// NB: This function is also used in Google Mock, so don't move it inside of
/// the typed-test-only section below.
pub unsafe fn GetTypeName(ret: *mut basic_string<i8>) {
    <basic_string<i8>>::ctor_0(ret, c"<type>".as_ptr(), rt::zeroed!(allocator<i8>));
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
pub struct internal_Types_d7d49<Head_, Tail_0> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Head_, Tail_0)>,
}

pub type gtest_type_params_MinorGCTestForType_ = internal_Types_d7d49<SimpleGCed<64>, SimpleGCed<131072>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Types_07ba7<Head_, Tail_0, Tail_1, Tail_2, Tail_3, Tail_4> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Head_, Tail_0, Tail_1, Tail_2, Tail_3, Tail_4)>,
}

pub type Types_i32_u32_isize_usize_f32_f64 = internal_Types_07ba7<i32, u32, isize, usize, f32, f64>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Types_34443<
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
> {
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

pub type Types_i32_u32_isize_a525 = internal_Types_34443<i32, u32, isize, usize, i64, u64, i8, u8, i16, u16, f32, f64>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Types_012b3<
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
> {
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

pub type Types_i32_u32_isize_dfe4 =
    internal_Types_012b3<i32, u32, isize, usize, i64, u64, i8, u8, i16, u16, isize, usize>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Types_4b3c1<Head_, Tail_0, Tail_1, Tail_2> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Head_, Tail_0, Tail_1, Tail_2)>,
}

pub type Types_i32_u32_isize_usize = internal_Types_4b3c1<i32, u32, isize, usize>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Types_e7ad7<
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
> {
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

pub type Types_i64_u64_i8_u8_7ba2 = internal_Types_e7ad7<i64, u64, i8, u8, i16, u16, i32, u32, isize, usize, f32, f64>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Types_18225<Head_, Tail_0, Tail_1, Tail_2, Tail_3, Tail_4, Tail_5, Tail_6, Tail_7, Tail_8> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Head_, Tail_0, Tail_1, Tail_2, Tail_3, Tail_4, Tail_5, Tail_6, Tail_7, Tail_8)>,
}

pub type Types_i64_u64_i8_u8_a7f2 = internal_Types_18225<i64, u64, i8, u8, i16, u16, i32, u32, isize, usize>;

pub type Types_isize_usize_f32_f64 = internal_Types_4b3c1<isize, usize, f32, f64>;

pub type Types_isize_usize_i64_0b86 =
    internal_Types_012b3<isize, usize, i64, u64, i8, u8, i16, u16, i32, u32, f32, f64>;

pub type Types_isize_usize_i64_ef7e =
    internal_Types_e7ad7<isize, usize, i64, u64, i8, u8, i16, u16, i32, u32, isize, usize>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Types_eb993<Head_, Tail_0, Tail_1, Tail_2, Tail_3, Tail_4, Tail_5, Tail_6> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Head_, Tail_0, Tail_1, Tail_2, Tail_3, Tail_4, Tail_5, Tail_6)>,
}

pub type Types_i16_u16_i32_u32_3085 = internal_Types_eb993<i16, u16, i32, u32, isize, usize, f32, f64>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Types_042e3<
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
> {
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

pub type Types_i16_u16_i32_u32_af59 =
    internal_Types_042e3<i16, u16, i32, u32, isize, usize, i64, u64, i8, u8, f32, f64>;

pub type Types_i16_u16_i32_u32_00bf =
    internal_Types_34443<i16, u16, i32, u32, isize, usize, i64, u64, i8, u8, isize, usize>;

pub type Types_i16_u16_i32_u32_isize_usize = internal_Types_07ba7<i16, u16, i32, u32, isize, usize>;

pub type Types_i8_u8_i16_u16_156c = internal_Types_18225<i8, u8, i16, u16, i32, u32, isize, usize, f32, f64>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_i8_u8_i16_u16_425d {
    pub _empty: u8,
}

pub type Types_i8_u8_i16_u16_d9f0 =
    internal_Types_042e3<i8, u8, i16, u16, i32, u32, isize, usize, i64, u64, isize, usize>;

pub type Types_i8_u8_i16_u16_05e1 = internal_Types_eb993<i8, u8, i16, u16, i32, u32, isize, usize>;

pub type Types_vector_u8_string = internal_Types_d7d49<vector_JsType, basic_string<i8>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Types_92f3f<Head_, Tail_0, Tail_1, Tail_2, Tail_3, Tail_4, Tail_5, Tail_6, Tail_7> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Head_, Tail_0, Tail_1, Tail_2, Tail_3, Tail_4, Tail_5, Tail_6, Tail_7)>,
}

pub type Types_u8_i16_u16_i32_0122 = internal_Types_92f3f<u8, i16, u16, i32, u32, isize, usize, f32, f64>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_u8_i16_u16_i32_a488 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Types_587f9<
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
> {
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

pub type Types_u8_i16_u16_i32_4ba8 =
    internal_Types_587f9<u8, i16, u16, i32, u32, isize, usize, i64, u64, i8, isize, usize>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Types_33b83<Head_, Tail_0, Tail_1, Tail_2, Tail_3, Tail_4, Tail_5> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Head_, Tail_0, Tail_1, Tail_2, Tail_3, Tail_4, Tail_5)>,
}

pub type Types_u8_i16_u16_i32_u32_isize_usize = internal_Types_33b83<u8, i16, u16, i32, u32, isize, usize>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Types_fc36b<Head_, Tail_0, Tail_1, Tail_2, Tail_3> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Head_, Tail_0, Tail_1, Tail_2, Tail_3)>,
}

pub type Types_u32_isize_usize_f32_f64 = internal_Types_fc36b<u32, isize, usize, f32, f64>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Types_7fff3<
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
> {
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

pub type Types_u32_isize_usize_c7ba =
    internal_Types_7fff3<u32, isize, usize, i64, u64, i8, u8, i16, u16, i32, f32, f64>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Types_d6cc7<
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
> {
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

pub type Types_u32_isize_usize_8df7 =
    internal_Types_d6cc7<u32, isize, usize, i64, u64, i8, u8, i16, u16, i32, isize, usize>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Types_c4e85<Head_, Tail_0, Tail_1> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Head_, Tail_0, Tail_1)>,
}

pub type Types_u32_isize_usize = internal_Types_c4e85<u32, isize, usize>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Types_40e03<Head_, Tail_0, Tail_1, Tail_2, Tail_3, Tail_4, Tail_5, Tail_6, Tail_7, Tail_8, Tail_9> {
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

pub type Types_u64_i8_u8_i16_7e9d = internal_Types_40e03<u64, i8, u8, i16, u16, i32, u32, isize, usize, f32, f64>;

pub type Types_u64_i8_u8_i16_f5e0 = internal_Types_92f3f<u64, i8, u8, i16, u16, i32, u32, isize, usize>;

pub type Types_usize_f32_f64 = internal_Types_c4e85<usize, f32, f64>;

pub type Types_usize_i64_u64_i8_2638 =
    internal_Types_d6cc7<usize, i64, u64, i8, u8, i16, u16, i32, u32, isize, f32, f64>;

pub type Types_usize_i64_u64_i8_bf1c = internal_Types_40e03<usize, i64, u64, i8, u8, i16, u16, i32, u32, isize, usize>;

pub type Types_u16_i32_u32_isize_usize_f32_f64 = internal_Types_33b83<u16, i32, u32, isize, usize, f32, f64>;

pub type Types_u16_i32_u32_1762 = internal_Types_587f9<u16, i32, u32, isize, usize, i64, u64, i8, u8, i16, f32, f64>;

pub type Types_u16_i32_u32_43bb =
    internal_Types_7fff3<u16, i32, u32, isize, usize, i64, u64, i8, u8, i16, isize, usize>;

pub type Types_u16_i32_u32_isize_usize = internal_Types_fc36b<u16, i32, u32, isize, usize>;

pub type Types_Float32Type_Float64Type = internal_Types_d7d49<FloatType<32>, FloatType<64>>;

pub type Types_Word32Type_Word64Type = internal_Types_d7d49<WordType<32>, WordType<64>>;

pub type Types_GroupSse2Impl_383c = internal_Types_c4e85<GroupSse2Impl, GroupSse2Polyfill, GroupPortableImpl>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Types_02d3f<Head_> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Head_>,
}
