// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/macros.h

use crate::include::v8_local_handle::{Local_Context, Local_Promise, MaybeLocal_Promise, MaybeLocal_UnboundScript};
use crate::lib::array::array_i32_4;
use crate::src::base::macros::Use;
use crate::src::compiler::schedule::Schedule;
use crate::src::copies::lib::__utility::pair::pair_cca7;
use crate::src::copies::lib::array::{array_f32_4, array_i8_16, array_isize_2, array_u16_8, array_u8_16};
use crate::src::handles::handles::Handle_Code;
use crate::src::handles::maybe_handles::MaybeHandle_Object;
use crate::test_::unittests::compiler::turboshaft::turboshaft_typer_unittest::{
    Slices_Float32Type, Slices_Float64Type, Slices_Word32Type, Slices_Word64Type,
    turboshaft_FloatTyperTest_Divide_Test_Float32Type_TestBody_Lambda_293_0b44d,
    turboshaft_FloatTyperTest_Divide_Test_Float32Type_TestBody_Lambda_293_97b7c,
    turboshaft_FloatTyperTest_Divide_Test_Float32Type_TestBody_Lambda_293_c4546,
    turboshaft_FloatTyperTest_Divide_Test_Float64Type_TestBody_Lambda_293_1ecb9,
    turboshaft_FloatTyperTest_Divide_Test_Float64Type_TestBody_Lambda_293_a00fa,
    turboshaft_FloatTyperTest_Divide_Test_Float64Type_TestBody_Lambda_293_a7a9f,
    turboshaft_FloatTyperTest_SetWithSpecialsAndOverflow_Test_Float32Type_TestBody_Lambda_343_3ddf0,
    turboshaft_FloatTyperTest_SetWithSpecialsAndOverflow_Test_Float32Type_TestBody_Lambda_343_6db33,
    turboshaft_FloatTyperTest_SetWithSpecialsAndOverflow_Test_Float32Type_TestBody_Lambda_343_aa9b2,
    turboshaft_FloatTyperTest_SetWithSpecialsAndOverflow_Test_Float64Type_TestBody_Lambda_343_927c5,
    turboshaft_FloatTyperTest_SetWithSpecialsAndOverflow_Test_Float64Type_TestBody_Lambda_343_a0108,
    turboshaft_FloatTyperTest_SetWithSpecialsAndOverflow_Test_Float64Type_TestBody_Lambda_343_bd6be,
    turboshaft_WordTyperTest_Add_Test_Word32Type_TestBody_Lambda_77_09bd2,
    turboshaft_WordTyperTest_Add_Test_Word32Type_TestBody_Lambda_77_4a1d7,
    turboshaft_WordTyperTest_Add_Test_Word32Type_TestBody_Lambda_77_f25cf,
    turboshaft_WordTyperTest_Add_Test_Word64Type_TestBody_Lambda_77_0f897,
    turboshaft_WordTyperTest_Add_Test_Word64Type_TestBody_Lambda_77_11a6d,
    turboshaft_WordTyperTest_Add_Test_Word64Type_TestBody_Lambda_77_b266d,
    turboshaft_WordTyperTest_WidenExponential_Test_Word32Type_TestBody_Lambda_193_2ffe6,
    turboshaft_WordTyperTest_WidenExponential_Test_Word32Type_TestBody_Lambda_193_3f9e3,
    turboshaft_WordTyperTest_WidenExponential_Test_Word32Type_TestBody_Lambda_193_c416c,
    turboshaft_WordTyperTest_WidenExponential_Test_Word64Type_TestBody_Lambda_193_1cfa4,
    turboshaft_WordTyperTest_WidenExponential_Test_Word64Type_TestBody_Lambda_193_60181,
    turboshaft_WordTyperTest_WidenExponential_Test_Word64Type_TestBody_Lambda_193_aef8b,
};
use crate::test_::unittests::copies::lib::array::{array_4c83, array_f64_2, array_i16_8, array_u32_4};
use crate::test_::unittests::copies::src::handles::handles::Handle_CppGCManaged_DeleteCounter;
use crate::test_::unittests::heap::cppgc::heap_unittest::Foo;
use crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCedWithInConstructionCallbackWithMember;

#[inline(always)]
pub unsafe fn bit_cast_f64_u64(source: *const u64) -> f64 {
    crate::test_::unittests::copies::lib::__bit::bit_cast::bit_cast_f64_u64(source)
}

#[inline(always)]
pub unsafe fn bit_cast_array_f64_2_array_u8_16(source: *const array_u8_16) -> array_f64_2 {
    crate::test_::unittests::copies::lib::__bit::bit_cast::bit_cast_array_f64_2_array_u8_16(source)
}

#[inline(always)]
pub unsafe fn bit_cast_array_f32_4_array_u8_16(source: *const array_u8_16) -> array_f32_4 {
    crate::test_::unittests::copies::lib::__bit::bit_cast::bit_cast_array_f32_4_array_u8_16(source)
}

#[inline(always)]
pub unsafe fn bit_cast_array_i16_8_array_u8_16(source: *const array_u8_16) -> array_i16_8 {
    crate::test_::unittests::copies::lib::__bit::bit_cast::bit_cast_array_i16_8_array_u8_16(source)
}

#[inline(always)]
pub unsafe fn bit_cast_array_i8_16_array_f32_4(source: *const array_f32_4) -> array_i8_16 {
    crate::test_::unittests::copies::lib::__bit::bit_cast::bit_cast_array_i8_16_array_f32_4(source)
}

#[inline(always)]
pub unsafe fn bit_cast_array_i8_16_array_i32_4(source: *const array_i32_4) -> array_i8_16 {
    crate::test_::unittests::copies::lib::__bit::bit_cast::bit_cast_array_i8_16_array_i32_4(source)
}

#[inline(always)]
pub unsafe fn bit_cast_array_i8_16_array_isize_2(source: *const array_isize_2) -> array_i8_16 {
    crate::test_::unittests::copies::lib::__bit::bit_cast::bit_cast_array_i8_16_array_isize_2(source)
}

#[inline(always)]
pub unsafe fn bit_cast_array_i8_16_array_i16_8(source: *const array_i16_8) -> array_i8_16 {
    crate::test_::unittests::copies::lib::__bit::bit_cast::bit_cast_array_i8_16_array_i16_8(source)
}

#[inline(always)]
pub unsafe fn bit_cast_array_i8_16_array_i8_16(source: *const array_i8_16) -> array_i8_16 {
    crate::test_::unittests::copies::lib::__bit::bit_cast::bit_cast_array_i8_16_array_i8_16(source)
}

#[inline(always)]
pub unsafe fn bit_cast_array_i8_16_array_u32_4(source: *const array_u32_4) -> array_i8_16 {
    crate::test_::unittests::copies::lib::__bit::bit_cast::bit_cast_array_i8_16_array_u32_4(source)
}

#[inline(always)]
pub unsafe fn bit_cast_array_i8_16_array_u16_8(source: *const array_u16_8) -> array_i8_16 {
    crate::test_::unittests::copies::lib::__bit::bit_cast::bit_cast_array_i8_16_array_u16_8(source)
}

#[inline(always)]
pub unsafe fn bit_cast_array_u8_16_array_f32_4(source: *const array_f32_4) -> array_u8_16 {
    crate::test_::unittests::copies::lib::__bit::bit_cast::bit_cast_array_u8_16_array_f32_4(source)
}

#[inline(always)]
pub unsafe fn bit_cast_array_u8_16_array_i32_4(source: *const array_i32_4) -> array_u8_16 {
    crate::test_::unittests::copies::lib::__bit::bit_cast::bit_cast_array_u8_16_array_i32_4(source)
}

#[inline(always)]
pub unsafe fn bit_cast_array_u8_16_array_i16_8(source: *const array_i16_8) -> array_u8_16 {
    crate::test_::unittests::copies::lib::__bit::bit_cast::bit_cast_array_u8_16_array_i16_8(source)
}

#[inline(always)]
pub unsafe fn bit_cast_u64_i64(source: *const i64) -> u64 {
    crate::test_::unittests::copies::lib::__bit::bit_cast::bit_cast_u64_i64(source)
}

#[inline(always)]
pub unsafe fn bit_cast_u16_i16(source: *const i16) -> u16 {
    crate::test_::unittests::copies::lib::__bit::bit_cast::bit_cast_u16_i16(source)
}

impl Use {
    #[inline]
    pub unsafe fn base_new_Lambda_ref_Lambda_ref_334_49212(
        p1: *mut turboshaft_WordTyperTest_WidenExponential_Test_Word64Type_TestBody_Lambda_193_60181,
    ) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_ref_Lambda_ref_334_7085e(
        p1: *mut turboshaft_WordTyperTest_WidenExponential_Test_Word32Type_TestBody_Lambda_193_3f9e3,
    ) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_ref_Lambda_ref_334_2421e(
        p1: *mut turboshaft_WordTyperTest_WidenExponential_Test_Word64Type_TestBody_Lambda_193_1cfa4,
    ) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_ref_Lambda_ref_334_bfe08(
        p1: *mut turboshaft_WordTyperTest_WidenExponential_Test_Word32Type_TestBody_Lambda_193_c416c,
    ) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_ref_Lambda_ref_334_c3807(
        p1: *mut turboshaft_WordTyperTest_WidenExponential_Test_Word64Type_TestBody_Lambda_193_aef8b,
    ) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_ref_Lambda_ref_334_b1327(
        p1: *mut turboshaft_WordTyperTest_WidenExponential_Test_Word32Type_TestBody_Lambda_193_2ffe6,
    ) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_ref_Lambda_ref_334_0ad20(
        p1: *mut turboshaft_FloatTyperTest_Divide_Test_Float32Type_TestBody_Lambda_293_c4546,
    ) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_ref_Lambda_ref_334_47907(
        p1: *mut turboshaft_FloatTyperTest_Divide_Test_Float64Type_TestBody_Lambda_293_1ecb9,
    ) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_ref_Lambda_ref_334_27452(
        p1: *mut turboshaft_FloatTyperTest_Divide_Test_Float32Type_TestBody_Lambda_293_97b7c,
    ) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_ref_Lambda_ref_334_82f9b(
        p1: *mut turboshaft_FloatTyperTest_Divide_Test_Float32Type_TestBody_Lambda_293_0b44d,
    ) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_ref_Lambda_ref_334_d6096(
        p1: *mut turboshaft_FloatTyperTest_Divide_Test_Float64Type_TestBody_Lambda_293_a7a9f,
    ) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_ref_Lambda_ref_334_94f64(
        p1: *mut turboshaft_FloatTyperTest_Divide_Test_Float64Type_TestBody_Lambda_293_a00fa,
    ) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_ref_Lambda_ref_334_160c1(
        p1: *mut turboshaft_FloatTyperTest_SetWithSpecialsAndOverflow_Test_Float32Type_TestBody_Lambda_343_aa9b2,
    ) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_ref_Lambda_ref_334_d6bfe(
        p1: *mut turboshaft_FloatTyperTest_SetWithSpecialsAndOverflow_Test_Float32Type_TestBody_Lambda_343_6db33,
    ) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_ref_Lambda_ref_334_20ae2(
        p1: *mut turboshaft_FloatTyperTest_SetWithSpecialsAndOverflow_Test_Float64Type_TestBody_Lambda_343_a0108,
    ) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_ref_Lambda_ref_334_25b28(
        p1: *mut turboshaft_FloatTyperTest_SetWithSpecialsAndOverflow_Test_Float32Type_TestBody_Lambda_343_3ddf0,
    ) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_ref_Lambda_ref_334_f89b5(
        p1: *mut turboshaft_FloatTyperTest_SetWithSpecialsAndOverflow_Test_Float64Type_TestBody_Lambda_343_927c5,
    ) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_ref_Lambda_ref_334_242e1(
        p1: *mut turboshaft_FloatTyperTest_SetWithSpecialsAndOverflow_Test_Float64Type_TestBody_Lambda_343_bd6be,
    ) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_ref_Lambda_ref_334_f4ba7(
        p1: *mut turboshaft_WordTyperTest_Add_Test_Word32Type_TestBody_Lambda_77_09bd2,
    ) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_ref_Lambda_ref_334_6986e(
        p1: *mut turboshaft_WordTyperTest_Add_Test_Word64Type_TestBody_Lambda_77_0f897,
    ) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_ref_Lambda_ref_334_284ee(
        p1: *mut turboshaft_WordTyperTest_Add_Test_Word64Type_TestBody_Lambda_77_b266d,
    ) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_ref_Lambda_ref_334_7eab7(
        p1: *mut turboshaft_WordTyperTest_Add_Test_Word64Type_TestBody_Lambda_77_11a6d,
    ) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_ref_Lambda_ref_334_5b791(
        p1: *mut turboshaft_WordTyperTest_Add_Test_Word32Type_TestBody_Lambda_77_f25cf,
    ) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_ref_Lambda_ref_334_f3e7c(
        p1: *mut turboshaft_WordTyperTest_Add_Test_Word32Type_TestBody_Lambda_77_4a1d7,
    ) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_f32x4_ref(p1: *mut rt::x86::__m128) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_Foo_ptr_ref(p1: *mut *mut Foo) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_632a(p1: *mut *mut GCedWithInConstructionCallbackWithMember) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_i32_ptr_ref(p1: *mut *mut i32) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_i32(p1: *mut i32) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_1c36(p1: *mut pair_cca7) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_Local_Context(p1: *mut Local_Context) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_Local_Promise(p1: *mut Local_Promise) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_MaybeLocal_Promise(p1: *mut MaybeLocal_Promise) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_MaybeLocal_UnboundScript(p1: *mut MaybeLocal_UnboundScript) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_Handle_Code(p1: *mut Handle_Code) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_96bc(p1: *mut Handle_CppGCManaged_DeleteCounter) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_MaybeHandle_Object(p1: *mut MaybeHandle_Object) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_Schedule_ptr(p1: *mut *mut Schedule) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_Slices_Float32Type(p1: *mut Slices_Float32Type) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_Slices_Float64Type(p1: *mut Slices_Float64Type) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_Slices_Word32Type(p1: *mut Slices_Word32Type) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_Slices_Word64Type(p1: *mut Slices_Word64Type) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_9b15(p1: *mut array_4c83) -> Self { Self { _empty: 0 } }
}

// Bounds checks for float to integer conversions, which does truncation. Hence,
// the range of legal values is (min - 1, max + 1).
pub unsafe fn is_inbounds_i32_f64_isize(v: f64) -> bool {
    let kLowerBound: f64 = -2147483649.0;
    let kUpperBound: f64 = 2147483648.0;
    let kLowerBoundIsMin: bool = false;
    let kUpperBoundIsMax: bool = false;
    (if kLowerBoundIsMin { kLowerBound <= v } else { kLowerBound < v })
        && if kUpperBoundIsMax { v <= kUpperBound } else { v < kUpperBound }
}

pub unsafe fn is_inbounds_i32_f32_isize(v: f32) -> bool {
    let kLowerBound: f32 = -2.1474836e09;
    let kUpperBound: f32 = 2.1474836e09;
    let kLowerBoundIsMin: bool = true;
    let kUpperBoundIsMax: bool = false;
    (if kLowerBoundIsMin { kLowerBound <= v } else { kLowerBound < v })
        && if kUpperBoundIsMax { v <= kUpperBound } else { v < kUpperBound }
}

pub unsafe fn is_inbounds_u32_f64_isize(v: f64) -> bool {
    let kLowerBound: f64 = -1.0;
    let kUpperBound: f64 = 4294967296.0;
    let kLowerBoundIsMin: bool = false;
    let kUpperBoundIsMax: bool = false;
    (if kLowerBoundIsMin { kLowerBound <= v } else { kLowerBound < v })
        && if kUpperBoundIsMax { v <= kUpperBound } else { v < kUpperBound }
}

pub unsafe fn is_inbounds_u32_f32_isize(v: f32) -> bool {
    let kLowerBound: f32 = -1.0;
    let kUpperBound: f32 = 4.2949673e09;
    let kLowerBoundIsMin: bool = false;
    let kUpperBoundIsMax: bool = false;
    (if kLowerBoundIsMin { kLowerBound <= v } else { kLowerBound < v })
        && if kUpperBoundIsMax { v <= kUpperBound } else { v < kUpperBound }
}
