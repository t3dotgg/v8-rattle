//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/in_place.h

use crate::lib::__utility::pair::pair;
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::string::string;
use crate::lib::tuple::{__Cr_tuple_273e7, __Cr_tuple_39ed7};
use crate::opaque::SharedFlagTag;
use crate::src::base::flags::Flags;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
#[cfg(feature = "unittests")]
use crate::lib::json::value::Value;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::{__tuple_impl_2842, __tuple_impl_d752};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
#[cfg(feature = "v8")]
use crate::lib::variant::{__Cr_variant_38731, __union_0_0_ElementOfImplCorpusType_i32};
#[cfg(feature = "v8")]
use crate::src::base::strong_alias::StrongAlias;
#[cfg(feature = "v8")]
use crate::src::common::simd128::Simd128;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_t {
    pub _empty: u8,
}

pub const in_place: in_place_t = in_place_t { _empty: 0 };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t<_Tp> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_Tp>,
}

pub type in_place_type_t_array_i32_4 = in_place_type_t<__Cr_array_b7f31<i32, 4>>;

pub type in_place_type_t_array_u8_16 = in_place_type_t<__Cr_array_b7f31<u8, 16>>;

#[cfg(feature = "unittests")]
pub type in_place_type_t_array_Simd128_2 = in_place_type_t<__Cr_array_b7f31<Simd128, 2>>;

#[cfg(feature = "unittests")]
pub type in_place_type_t_array_Simd128_3 = in_place_type_t<__Cr_array_b7f31<Simd128, 3>>;

#[cfg(feature = "unittests")]
pub type in_place_type_t_array_Simd128_4 = in_place_type_t<__Cr_array_b7f31<Simd128, 4>>;

#[cfg(feature = "unittests")]
pub type in_place_type_t_pair_string_Value = in_place_type_t<pair<string, Value>>;

#[cfg(feature = "unittests")]
pub type in_place_type_t_tuple_CopyableAny_CopyableAny =
    in_place_type_t<__Cr_tuple_273e7<CopyableAny, CopyableAny, __tuple_impl_d752>>;

#[cfg(feature = "unittests")]
pub type in_place_type_t_tuple_tuple_CopyableAny = in_place_type_t<__Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>>;

pub type in_place_type_t_c315 = in_place_type_t<__Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>>;

#[cfg(feature = "unittests")]
pub type in_place_type_t_tuple_u8_ElementOfImplCorpusType =
    in_place_type_t<__Cr_tuple_273e7<u8, ElementOfImplCorpusType, __tuple_impl_2842>>;

#[cfg(feature = "unittests")]
pub type in_place_type_t_8362 =
    in_place_type_t<__Cr_variant_38731<ElementOfImplCorpusType, i32, __union_0_0_ElementOfImplCorpusType_i32>>;

pub type in_place_type_t_Flags = in_place_type_t<Flags<i32, i32>>;

#[cfg(feature = "unittests")]
pub type in_place_type_t_SharedFlag = in_place_type_t<StrongAlias<SharedFlagTag, bool>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_index_t<const _Idx: usize> {
    pub _empty: u8,
}
