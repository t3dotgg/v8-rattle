// Copyright 2020 The Abseil Authors.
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
// From third_party/abseil-cpp/absl/base/fast_type_id.h

use crate::src::codegen::external_reference::Eq;
use crate::src::common::globals::AbslHashValue;
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{HashStateBase, MixingHashState};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastTypeTag {
    pub _empty: u8,
}

pub const DUMMY_VAR: i8 = 0;

pub static DUMMY_VAR_DURATION_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_BOOL_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_2_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_3_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_4_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_5_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_6_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_7_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_8_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_9_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_10_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_11_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_12_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_13_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_14_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_15_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_16_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_17_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_18_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_19_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_20_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_21_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_22_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_23_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_24_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_25_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_TIME_BUDGET_TYPE_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_26_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_27_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_28_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_29_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_30_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_31_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_32_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_33_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_34_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_35_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_36_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_37_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_38_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_39_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_40_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_41_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_42_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_43_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_44_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_45_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_46_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_47_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_48_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_49_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_50_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_51_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_52_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_53_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_54_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_55_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_56_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_57_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_58_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_59_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_60_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_61_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_62_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_63_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_64_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_65_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_BOOL_OPTIONAL_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_STRING_OPTIONAL_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_USIZE_OPTIONAL_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_STRING_BASIC_STRING_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_66_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_67_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_68_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_69_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_70_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_71_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_72_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_73_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_74_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_75_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_76_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_77_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_78_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_79_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_80_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_81_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_82_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_83_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_84_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_85_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_86_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_87_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_88_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_89_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_90_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_91_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_92_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_93_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_94_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_95_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_96_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_97_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_98_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_99_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_100_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_101_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_USIZE_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_102_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_103_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_104_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_105_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_106_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_107_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_108_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_109_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

pub static DUMMY_VAR_FN_110_STATIC: rt::Const<i8> = rt::Const::new(DUMMY_VAR);

/// The type returned by `absl::fast_type_id<T>()`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastTypeIdType {
    pub ptr: *const rt::c_void,
}

#[inline]
pub unsafe fn absl_hash_value(h: MixingHashState, x: FastTypeIdType) -> MixingHashState {
    HashStateBase::combine_with_value_3::<*const rt::c_void, MixingHashState, *const rt::c_void>(h, x.ptr)
}

#[inline]
pub unsafe fn eq(a: FastTypeIdType, b: FastTypeIdType) -> bool { a.ptr == b.ptr }

impl FastTypeIdType {
    #[inline]
    pub unsafe fn new(ptr: *const rt::c_void) -> Self { Self { ptr } }
}

impl AbslHashValue<FastTypeIdType> for MixingHashState {
    #[inline(always)]
    unsafe fn absl_hash_value(h: Self, x: FastTypeIdType) -> Self { absl_hash_value(h, x) }
}

impl Eq for FastTypeIdType {
    #[inline(always)]
    unsafe fn eq(a: Self, b: Self) -> bool { eq(a, b) }
}

/// `fast_type_id<T>()` is the generator method for FastTypeIdType values.
/// `absl::fast_type_id<Type>()` evaluates at compile-time to a unique id for the
/// passed-in type. These are meant to be good match for keys into maps or
/// straight up comparisons.
#[inline]
pub unsafe fn fast_type_id_duration() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_DURATION_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn() -> FastTypeIdType { FastTypeIdType::new(DUMMY_VAR_FN_STATIC.p() as *const rt::c_void) }

#[inline]
pub unsafe fn fast_type_id_bool() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_BOOL_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_2() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_2_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_3() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_3_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_4() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_4_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_5() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_5_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_6() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_6_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_7() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_7_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_8() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_8_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_9() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_9_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_10() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_10_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_11() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_11_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_12() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_12_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_13() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_13_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_14() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_14_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_15() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_15_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_16() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_16_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_17() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_17_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_18() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_18_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_19() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_19_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_20() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_20_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_21() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_21_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_22() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_22_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_23() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_23_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_24() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_24_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_25() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_25_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_time_budget_type() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_TIME_BUDGET_TYPE_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_26() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_26_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_27() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_27_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_28() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_28_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_29() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_29_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_30() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_30_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_31() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_31_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_32() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_32_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_33() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_33_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_34() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_34_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_35() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_35_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_36() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_36_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_37() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_37_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_38() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_38_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_39() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_39_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_40() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_40_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_41() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_41_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_42() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_42_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_43() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_43_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_44() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_44_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_45() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_45_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_46() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_46_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_47() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_47_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_48() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_48_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_49() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_49_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_50() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_50_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_51() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_51_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_52() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_52_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_53() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_53_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_54() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_54_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_55() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_55_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_56() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_56_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_57() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_57_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_58() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_58_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_59() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_59_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_60() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_60_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_61() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_61_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_62() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_62_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_63() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_63_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_64() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_64_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_65() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_65_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_bool_optional() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_BOOL_OPTIONAL_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_string_optional() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_STRING_OPTIONAL_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_usize_optional() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_USIZE_OPTIONAL_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_string_basic_string() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_STRING_BASIC_STRING_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_66() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_66_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_67() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_67_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_68() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_68_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_69() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_69_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_70() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_70_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_71() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_71_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_72() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_72_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_73() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_73_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_74() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_74_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_75() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_75_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_76() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_76_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_77() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_77_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_78() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_78_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_79() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_79_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_80() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_80_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_81() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_81_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_82() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_82_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_83() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_83_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_84() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_84_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_85() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_85_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_86() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_86_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_87() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_87_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_88() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_88_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_89() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_89_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_90() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_90_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_91() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_91_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_92() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_92_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_93() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_93_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_94() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_94_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_95() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_95_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_96() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_96_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_97() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_97_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_98() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_98_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_99() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_99_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_100() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_100_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_101() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_101_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_usize() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_USIZE_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_102() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_102_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_103() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_103_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_104() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_104_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_105() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_105_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_106() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_106_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_107() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_107_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_108() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_108_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_109() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_109_STATIC.p() as *const rt::c_void)
}

#[inline]
pub unsafe fn fast_type_id_fn_110() -> FastTypeIdType {
    FastTypeIdType::new(DUMMY_VAR_FN_110_STATIC.p() as *const rt::c_void)
}
