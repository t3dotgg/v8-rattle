// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/utils.h

use crate::lib::__utility::integer_sequence::integer_sequence_usize_0;
use crate::src::compiler::turboshaft::loop_unrolling_reducer::StaticCanonicalForLoopMatcher_CmpOp;
use crate::src::compiler::turboshaft::operations::{
    ChangeOp_Assumption, ChangeOp_Kind, ComparisonOp_Kind, ConstantOp_Kind,
    ConvertUntaggedToJSPrimitiveOp_JSPrimitiveKind, OverflowCheckedBinopOp_Kind, ShiftOp_Kind,
    TruncateJSPrimitiveToUntaggedOp_UntaggedKind, WordBinopOp_Kind,
};
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MemoryRepresentation, MemoryRepresentation_Enum, MultiSwitch_FloatRepresentation,
    MultiSwitch_RegisterRepresentation, MultiSwitch_WordRepresentation, RegisterRepresentation, WordRepresentation,
    op_eq, op_eq_MaybeRegisterRepresentation,
};
use crate::src::copies::lib::__utility::integer_sequence::{
    integer_sequence_usize_0_1, integer_sequence_usize_0_1_2, integer_sequence_usize_0_1_2_3,
};
use crate::src::copies::lib::tuple::{
    __Cr_get_0_Kind_ref_Kind_ref_tuple_Kind_ref_Kind_ref_ref_1086_4053b,
    __Cr_get_0_Kind_ref_Kind_ref_tuple_Kind_ref_Kind_ref_ref_1086_469ea,
    __Cr_get_0_Kind_ref_Kind_ref_tuple_Kind_ref_Kind_ref_ref_1086_79c04,
    __Cr_get_0_Kind_ref_Kind_ref_tuple_Kind_ref_Kind_ref_ref_1086_8a96e,
    __Cr_get_0_Kind_ref_Kind_ref_tuple_Kind_ref_Kind_ref_ref_1086_d4acb,
    __Cr_get_0_Kind_ref_Kind_ref_tuple_Kind_ref_Kind_ref_ref_1086_ec837,
    __Cr_get_1_Kind_ref_Kind_ref_tuple_Kind_ref_Kind_ref_ref_1086_49720,
    __Cr_get_1_Kind_ref_Kind_ref_tuple_Kind_ref_Kind_ref_ref_1086_911f1,
    __Cr_get_1_Kind_ref_Kind_ref_tuple_Kind_ref_Kind_ref_ref_1086_9c22e,
    __Cr_get_1_Kind_ref_Kind_ref_tuple_Kind_ref_Kind_ref_ref_1086_b3850,
    __Cr_get_1_Kind_ref_Kind_ref_tuple_Kind_ref_Kind_ref_ref_1086_c4e03,
    __Cr_get_1_Kind_ref_Kind_ref_tuple_Kind_ref_Kind_ref_ref_1086_c5ee0, __Cr_tuple_Kind_ref_4885b,
    __Cr_tuple_Kind_ref_Kind_ref_2daa3, __Cr_tuple_Kind_ref_Kind_ref_51055, __Cr_tuple_Kind_ref_Kind_ref_5d869,
    __Cr_tuple_Kind_ref_Kind_ref_69e2d, __Cr_tuple_Kind_ref_Kind_ref_79b3a, __Cr_tuple_Kind_ref_Kind_ref_c219b,
    get_0_0b74, get_0_2b17, get_0_3584, get_0_84e3, get_0_CmpOp_ref_5943, get_0_Enum_ref_Enum_ref, get_0_Kind_ref,
    get_0_Kind_ref_1f36, get_0_Kind_ref_97e1, get_0_Kind_ref_Kind_ref_Kind_ref, get_0_ffdd,
    get_0_i32_ref_i32_ref_i32_ref, get_1_1d20, get_1_2052, get_1_3439, get_1_CmpOp_ref_e47c, get_1_Enum_ref_Enum_ref,
    get_1_Kind_ref_Kind_ref_Kind_ref, get_1_Kind_ref_afef, get_1_Kind_ref_ec20, get_1_c324, get_1_e716,
    get_1_i32_ref_i32_ref_i32_ref, get_2_5894, get_2_9d0a, get_2_CmpOp_ref_fddc, get_2_Kind_ref_17cf,
    get_2_Kind_ref_30ba, get_2_Kind_ref_Kind_ref_Kind_ref, get_2_i32_ref_i32_ref_i32_ref, get_3_CmpOp_ref_a7cc,
    get_3_Kind_ref_2812, get_3_Kind_ref_2fb7, tuple_4632, tuple_83f8, tuple_CmpOp_ref_c30e, tuple_Enum_ref_Enum_ref,
    tuple_InstanceType_ref_4361, tuple_Kind_ref_273b, tuple_Kind_ref_3aa9, tuple_Kind_ref_Kind_ref_Kind_ref,
    tuple_abdf, tuple_cfb9, tuple_i32_ref_i32_ref_i32_ref,
};
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::shared_function_info::SharedFunctionInfo_Inlineability;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct any_of_i32_i32_i32 {
    pub base: tuple_i32_ref_i32_ref_i32_ref,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct any_of_InstanceType_f14b {
    pub base: tuple_InstanceType_ref_4361,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct any_of_Inlineability_Inlineability {
    pub base: tuple_83f8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_any_of_Kind_Kind_f3bdb {
    pub base: __Cr_tuple_Kind_ref_Kind_ref_79b3a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct any_of_Kind {
    pub base: __Cr_tuple_Kind_ref_4885b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_any_of_Kind_Kind_Kind_Kind_d330f {
    pub base: tuple_Kind_ref_273b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_any_of_Kind_Kind_3a4e8 {
    pub base: __Cr_tuple_Kind_ref_Kind_ref_2daa3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_any_of_Kind_Kind_b47f9 {
    pub base: __Cr_tuple_Kind_ref_Kind_ref_c219b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct any_of_JSPrimitiveKind_9026 {
    pub base: tuple_abdf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct any_of_0832 {
    pub base: tuple_4632,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct any_of_Enum_Enum {
    pub base: tuple_Enum_ref_Enum_ref,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_any_of_Kind_Kind_2ebf2 {
    pub base: __Cr_tuple_Kind_ref_Kind_ref_5d869,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct any_of_beef {
    pub base: tuple_cfb9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct any_of_Kind_Kind_Kind {
    pub base: tuple_Kind_ref_Kind_ref_Kind_ref,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_any_of_Kind_Kind_f8d86 {
    pub base: __Cr_tuple_Kind_ref_Kind_ref_51055,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct any_of_CmpOp_CmpOp_CmpOp_CmpOp {
    pub base: tuple_CmpOp_ref_c30e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_any_of_Kind_Kind_Kind_Kind_2541b {
    pub base: tuple_Kind_ref_3aa9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_any_of_Kind_Kind_bdbcf {
    pub base: __Cr_tuple_Kind_ref_Kind_ref_69e2d,
}

impl any_of_i32_i32_i32 {
    #[inline]
    pub unsafe fn new(args: *const i32, args_2: *const i32, args_3: *const i32) -> Self {
        Self { base: tuple_i32_ref_i32_ref_i32_ref::new__And_0(args, args_2, args_3) }
    }
}

impl any_of_InstanceType_f14b {
    #[inline]
    pub unsafe fn new(args: *const InstanceType, args_2: *const InstanceType, args_3: *const InstanceType) -> Self {
        Self { base: tuple_InstanceType_ref_4361::new__And_0(args, args_2, args_3) }
    }
}

impl any_of_Inlineability_Inlineability {
    #[inline]
    pub unsafe fn new(
        args: *const SharedFunctionInfo_Inlineability,
        args_2: *const SharedFunctionInfo_Inlineability,
    ) -> Self {
        Self { base: tuple_83f8::new__And_0(args, args_2) }
    }
}

impl turboshaft_any_of_Kind_Kind_f3bdb {
    #[inline]
    pub unsafe fn new(args: *const ChangeOp_Kind, args_2: *const ChangeOp_Kind) -> Self {
        Self { base: __Cr_tuple_Kind_ref_Kind_ref_79b3a::new__And_0(args, args_2) }
    }
}

impl any_of_Kind {
    #[inline]
    pub unsafe fn new(args: *const ChangeOp_Kind) -> Self { Self { base: __Cr_tuple_Kind_ref_4885b::new__And_0(args) } }
}

impl turboshaft_any_of_Kind_Kind_Kind_Kind_d330f {
    #[inline]
    pub unsafe fn new(
        args: *const ComparisonOp_Kind,
        args_2: *const ComparisonOp_Kind,
        args_3: *const ComparisonOp_Kind,
        args_4: *const ComparisonOp_Kind,
    ) -> Self {
        Self { base: tuple_Kind_ref_273b::new__And_0(args, args_2, args_3, args_4) }
    }
}

impl turboshaft_any_of_Kind_Kind_3a4e8 {
    #[inline]
    pub unsafe fn new(args: *const ComparisonOp_Kind, args_2: *const ComparisonOp_Kind) -> Self {
        Self { base: __Cr_tuple_Kind_ref_Kind_ref_2daa3::new__And_0(args, args_2) }
    }
}

impl turboshaft_any_of_Kind_Kind_b47f9 {
    #[inline]
    pub unsafe fn new(args: *const ConstantOp_Kind, args_2: *const ConstantOp_Kind) -> Self {
        Self { base: __Cr_tuple_Kind_ref_Kind_ref_c219b::new__And_0(args, args_2) }
    }
}

impl any_of_JSPrimitiveKind_9026 {
    #[inline]
    pub unsafe fn new(
        args: *const ConvertUntaggedToJSPrimitiveOp_JSPrimitiveKind,
        args_2: *const ConvertUntaggedToJSPrimitiveOp_JSPrimitiveKind,
        args_3: *const ConvertUntaggedToJSPrimitiveOp_JSPrimitiveKind,
    ) -> Self {
        Self { base: tuple_abdf::new__And_0(args, args_2, args_3) }
    }
}

impl any_of_0832 {
    #[inline]
    pub unsafe fn new(args: *const MemoryRepresentation, args_2: *const MemoryRepresentation) -> Self {
        Self { base: tuple_4632::new__And_0(args, args_2) }
    }
}

impl any_of_Enum_Enum {
    #[inline]
    pub unsafe fn new(args: *const MemoryRepresentation_Enum, args_2: *const MemoryRepresentation_Enum) -> Self {
        Self { base: tuple_Enum_ref_Enum_ref::new__And_0(args, args_2) }
    }
}

impl turboshaft_any_of_Kind_Kind_2ebf2 {
    #[inline]
    pub unsafe fn new(args: *const OverflowCheckedBinopOp_Kind, args_2: *const OverflowCheckedBinopOp_Kind) -> Self {
        Self { base: __Cr_tuple_Kind_ref_Kind_ref_5d869::new__And_0(args, args_2) }
    }
}

impl any_of_beef {
    #[inline]
    pub unsafe fn new(args: *const RegisterRepresentation, args_2: *const RegisterRepresentation) -> Self {
        Self { base: tuple_cfb9::new__And_0(args, args_2) }
    }
}

impl any_of_Kind_Kind_Kind {
    #[inline]
    pub unsafe fn new(args: *const ShiftOp_Kind, args_2: *const ShiftOp_Kind, args_3: *const ShiftOp_Kind) -> Self {
        Self { base: tuple_Kind_ref_Kind_ref_Kind_ref::new__And_0(args, args_2, args_3) }
    }
}

impl turboshaft_any_of_Kind_Kind_f8d86 {
    #[inline]
    pub unsafe fn new(args: *const ShiftOp_Kind, args_2: *const ShiftOp_Kind) -> Self {
        Self { base: __Cr_tuple_Kind_ref_Kind_ref_51055::new__And_0(args, args_2) }
    }
}

impl any_of_CmpOp_CmpOp_CmpOp_CmpOp {
    #[inline]
    pub unsafe fn new(
        args: *const StaticCanonicalForLoopMatcher_CmpOp,
        args_2: *const StaticCanonicalForLoopMatcher_CmpOp,
        args_3: *const StaticCanonicalForLoopMatcher_CmpOp,
        args_4: *const StaticCanonicalForLoopMatcher_CmpOp,
    ) -> Self {
        Self { base: tuple_CmpOp_ref_c30e::new__And_0(args, args_2, args_3, args_4) }
    }
}

impl turboshaft_any_of_Kind_Kind_Kind_Kind_2541b {
    #[inline]
    pub unsafe fn new(
        args: *const WordBinopOp_Kind,
        args_2: *const WordBinopOp_Kind,
        args_3: *const WordBinopOp_Kind,
        args_4: *const WordBinopOp_Kind,
    ) -> Self {
        Self { base: tuple_Kind_ref_3aa9::new__And_0(args, args_2, args_3, args_4) }
    }
}

impl turboshaft_any_of_Kind_Kind_bdbcf {
    #[inline]
    pub unsafe fn new(args: *const WordBinopOp_Kind, args_2: *const WordBinopOp_Kind) -> Self {
        Self { base: __Cr_tuple_Kind_ref_Kind_ref_69e2d::new__And_0(args, args_2) }
    }
}

impl any_of_i32_i32_i32 {
    #[inline]
    pub unsafe fn Contains_isize_0_1_2(this: *mut Self, value: isize, p2: integer_sequence_usize_0_1_2) -> bool {
        value == *get_0_i32_ref_i32_ref_i32_ref(this as *mut tuple_i32_ref_i32_ref_i32_ref) as isize
            || (value == *get_1_i32_ref_i32_ref_i32_ref(this as *mut tuple_i32_ref_i32_ref_i32_ref) as isize
                || value == *get_2_i32_ref_i32_ref_i32_ref(this as *mut tuple_i32_ref_i32_ref_i32_ref) as isize)
    }
}

impl any_of_InstanceType_f14b {
    #[inline]
    pub unsafe fn Contains_InstanceType_0_1_2(
        this: *mut Self,
        value: InstanceType,
        p2: integer_sequence_usize_0_1_2,
    ) -> bool {
        value == *get_0_ffdd(this as *mut tuple_InstanceType_ref_4361)
            || (value == *get_1_1d20(this as *mut tuple_InstanceType_ref_4361)
                || value == *get_2_9d0a(this as *mut tuple_InstanceType_ref_4361))
    }
}

impl any_of_Inlineability_Inlineability {
    #[inline]
    pub unsafe fn Contains_Inlineability_0_1(
        this: *mut Self,
        value: SharedFunctionInfo_Inlineability,
        p2: integer_sequence_usize_0_1,
    ) -> bool {
        value as i32 == *get_0_0b74(this as *mut tuple_83f8) as i32
            || value as i32 == *get_1_e716(this as *mut tuple_83f8) as i32
    }
}

impl turboshaft_any_of_Kind_Kind_f3bdb {
    #[inline]
    pub unsafe fn Contains_Kind_0_1(this: *mut Self, value: ChangeOp_Kind, p2: integer_sequence_usize_0_1) -> bool {
        value
            == *__Cr_get_0_Kind_ref_Kind_ref_tuple_Kind_ref_Kind_ref_ref_1086_469ea(
                this as *mut __Cr_tuple_Kind_ref_Kind_ref_79b3a,
            )
            || value
                == *__Cr_get_1_Kind_ref_Kind_ref_tuple_Kind_ref_Kind_ref_ref_1086_c4e03(
                    this as *mut __Cr_tuple_Kind_ref_Kind_ref_79b3a,
                )
    }
}

impl any_of_Kind {
    #[inline]
    pub unsafe fn Contains_Kind_0(this: *mut Self, value: ChangeOp_Kind, p2: integer_sequence_usize_0) -> bool {
        value == *get_0_Kind_ref(this as *mut __Cr_tuple_Kind_ref_4885b)
    }
}

impl turboshaft_any_of_Kind_Kind_Kind_Kind_d330f {
    #[inline]
    pub unsafe fn Contains_Kind_0_1_2_3(
        this: *mut Self,
        value: ComparisonOp_Kind,
        p2: integer_sequence_usize_0_1_2_3,
    ) -> bool {
        value == *get_0_Kind_ref_1f36(this as *mut tuple_Kind_ref_273b)
            || (value == *get_1_Kind_ref_afef(this as *mut tuple_Kind_ref_273b)
                || (value == *get_2_Kind_ref_17cf(this as *mut tuple_Kind_ref_273b)
                    || value == *get_3_Kind_ref_2812(this as *mut tuple_Kind_ref_273b)))
    }
}

impl turboshaft_any_of_Kind_Kind_3a4e8 {
    #[inline]
    pub unsafe fn Contains_Kind_0_1(this: *mut Self, value: ComparisonOp_Kind, p2: integer_sequence_usize_0_1) -> bool {
        value
            == *__Cr_get_0_Kind_ref_Kind_ref_tuple_Kind_ref_Kind_ref_ref_1086_8a96e(
                this as *mut __Cr_tuple_Kind_ref_Kind_ref_2daa3,
            )
            || value
                == *__Cr_get_1_Kind_ref_Kind_ref_tuple_Kind_ref_Kind_ref_ref_1086_b3850(
                    this as *mut __Cr_tuple_Kind_ref_Kind_ref_2daa3,
                )
    }
}

impl turboshaft_any_of_Kind_Kind_b47f9 {
    #[inline]
    pub unsafe fn Contains_Kind_0_1(this: *mut Self, value: ConstantOp_Kind, p2: integer_sequence_usize_0_1) -> bool {
        value
            == *__Cr_get_0_Kind_ref_Kind_ref_tuple_Kind_ref_Kind_ref_ref_1086_ec837(
                this as *mut __Cr_tuple_Kind_ref_Kind_ref_c219b,
            )
            || value
                == *__Cr_get_1_Kind_ref_Kind_ref_tuple_Kind_ref_Kind_ref_ref_1086_c5ee0(
                    this as *mut __Cr_tuple_Kind_ref_Kind_ref_c219b,
                )
    }
}

impl any_of_JSPrimitiveKind_9026 {
    #[inline]
    pub unsafe fn Contains_JSPrimitiveKind_0_1_2(
        this: *mut Self,
        value: ConvertUntaggedToJSPrimitiveOp_JSPrimitiveKind,
        p2: integer_sequence_usize_0_1_2,
    ) -> bool {
        value == *get_0_84e3(this as *mut tuple_abdf)
            || (value == *get_1_3439(this as *mut tuple_abdf) || value == *get_2_5894(this as *mut tuple_abdf))
    }
}

impl any_of_0832 {
    #[inline]
    pub unsafe fn Contains_MemoryRepresentation_0_1(
        this: *mut Self,
        value: MemoryRepresentation,
        p2: integer_sequence_usize_0_1,
    ) -> bool {
        op_eq(value, *get_0_2b17(this as *mut tuple_4632)) || op_eq(value, *get_1_2052(this as *mut tuple_4632))
    }
}

impl any_of_Enum_Enum {
    #[inline]
    pub unsafe fn Contains_Enum_0_1(
        this: *mut Self,
        value: MemoryRepresentation_Enum,
        p2: integer_sequence_usize_0_1,
    ) -> bool {
        value == *get_0_Enum_ref_Enum_ref(this as *mut tuple_Enum_ref_Enum_ref)
            || value == *get_1_Enum_ref_Enum_ref(this as *mut tuple_Enum_ref_Enum_ref)
    }
}

impl turboshaft_any_of_Kind_Kind_2ebf2 {
    #[inline]
    pub unsafe fn Contains_Kind_0_1(
        this: *mut Self,
        value: OverflowCheckedBinopOp_Kind,
        p2: integer_sequence_usize_0_1,
    ) -> bool {
        value
            == *__Cr_get_0_Kind_ref_Kind_ref_tuple_Kind_ref_Kind_ref_ref_1086_d4acb(
                this as *mut __Cr_tuple_Kind_ref_Kind_ref_5d869,
            )
            || value
                == *__Cr_get_1_Kind_ref_Kind_ref_tuple_Kind_ref_Kind_ref_ref_1086_49720(
                    this as *mut __Cr_tuple_Kind_ref_Kind_ref_5d869,
                )
    }
}

impl any_of_beef {
    #[inline]
    pub unsafe fn Contains_RegisterRepresentation_0_1(
        this: *mut Self,
        value: RegisterRepresentation,
        p2: integer_sequence_usize_0_1,
    ) -> bool {
        op_eq_MaybeRegisterRepresentation(value.base, (*get_0_3584(this as *mut tuple_cfb9)).base)
            || op_eq_MaybeRegisterRepresentation(value.base, (*get_1_c324(this as *mut tuple_cfb9)).base)
    }
}

impl any_of_Kind_Kind_Kind {
    #[inline]
    pub unsafe fn Contains_Kind_0_1_2(this: *mut Self, value: ShiftOp_Kind, p2: integer_sequence_usize_0_1_2) -> bool {
        value == *get_0_Kind_ref_Kind_ref_Kind_ref(this as *mut tuple_Kind_ref_Kind_ref_Kind_ref)
            || (value == *get_1_Kind_ref_Kind_ref_Kind_ref(this as *mut tuple_Kind_ref_Kind_ref_Kind_ref)
                || value == *get_2_Kind_ref_Kind_ref_Kind_ref(this as *mut tuple_Kind_ref_Kind_ref_Kind_ref))
    }
}

impl turboshaft_any_of_Kind_Kind_f8d86 {
    #[inline]
    pub unsafe fn Contains_Kind_0_1(this: *mut Self, value: ShiftOp_Kind, p2: integer_sequence_usize_0_1) -> bool {
        value
            == *__Cr_get_0_Kind_ref_Kind_ref_tuple_Kind_ref_Kind_ref_ref_1086_4053b(
                this as *mut __Cr_tuple_Kind_ref_Kind_ref_51055,
            )
            || value
                == *__Cr_get_1_Kind_ref_Kind_ref_tuple_Kind_ref_Kind_ref_ref_1086_911f1(
                    this as *mut __Cr_tuple_Kind_ref_Kind_ref_51055,
                )
    }
}

impl any_of_CmpOp_CmpOp_CmpOp_CmpOp {
    #[inline]
    pub unsafe fn Contains_CmpOp_0_1_2_3(
        this: *mut Self,
        value: StaticCanonicalForLoopMatcher_CmpOp,
        p2: integer_sequence_usize_0_1_2_3,
    ) -> bool {
        value == *get_0_CmpOp_ref_5943(this as *mut tuple_CmpOp_ref_c30e)
            || (value == *get_1_CmpOp_ref_e47c(this as *mut tuple_CmpOp_ref_c30e)
                || (value == *get_2_CmpOp_ref_fddc(this as *mut tuple_CmpOp_ref_c30e)
                    || value == *get_3_CmpOp_ref_a7cc(this as *mut tuple_CmpOp_ref_c30e)))
    }
}

impl turboshaft_any_of_Kind_Kind_Kind_Kind_2541b {
    #[inline]
    pub unsafe fn Contains_Kind_0_1_2_3(
        this: *mut Self,
        value: WordBinopOp_Kind,
        p2: integer_sequence_usize_0_1_2_3,
    ) -> bool {
        value == *get_0_Kind_ref_97e1(this as *mut tuple_Kind_ref_3aa9)
            || (value == *get_1_Kind_ref_ec20(this as *mut tuple_Kind_ref_3aa9)
                || (value == *get_2_Kind_ref_30ba(this as *mut tuple_Kind_ref_3aa9)
                    || value == *get_3_Kind_ref_2fb7(this as *mut tuple_Kind_ref_3aa9)))
    }
}

impl turboshaft_any_of_Kind_Kind_bdbcf {
    #[inline]
    pub unsafe fn Contains_Kind_0_1(this: *mut Self, value: WordBinopOp_Kind, p2: integer_sequence_usize_0_1) -> bool {
        value
            == *__Cr_get_0_Kind_ref_Kind_ref_tuple_Kind_ref_Kind_ref_ref_1086_79c04(
                this as *mut __Cr_tuple_Kind_ref_Kind_ref_69e2d,
            )
            || value
                == *__Cr_get_1_Kind_ref_Kind_ref_tuple_Kind_ref_Kind_ref_ref_1086_9c22e(
                    this as *mut __Cr_tuple_Kind_ref_Kind_ref_69e2d,
                )
    }
}

pub unsafe fn op_eq_isize_i32_i32_i32(value: isize, mut options: any_of_i32_i32_i32) -> bool {
    any_of_i32_i32_i32::Contains_isize_0_1_2(&raw mut options, value, integer_sequence_usize_0_1_2 { _empty: 0 })
}

pub unsafe fn op_eq_InstanceType_5380(value: InstanceType, mut options: any_of_InstanceType_f14b) -> bool {
    any_of_InstanceType_f14b::Contains_InstanceType_0_1_2(
        &raw mut options,
        value,
        integer_sequence_usize_0_1_2 { _empty: 0 },
    )
}

pub unsafe fn op_eq_Inlineability_3d39(
    value: SharedFunctionInfo_Inlineability,
    mut options: any_of_Inlineability_Inlineability,
) -> bool {
    any_of_Inlineability_Inlineability::Contains_Inlineability_0_1(
        &raw mut options,
        value,
        integer_sequence_usize_0_1 { _empty: 0 },
    )
}

pub unsafe fn turboshaft_op_eq_Kind_Kind_Kind_Kind_ref_any_of_Kind_Kind_40_96590(
    value: ChangeOp_Kind,
    mut options: turboshaft_any_of_Kind_Kind_f3bdb,
) -> bool {
    turboshaft_any_of_Kind_Kind_f3bdb::Contains_Kind_0_1(
        &raw mut options,
        value,
        integer_sequence_usize_0_1 { _empty: 0 },
    )
}

pub unsafe fn op_eq_Kind_Kind(value: ChangeOp_Kind, mut options: any_of_Kind) -> bool {
    any_of_Kind::Contains_Kind_0(&raw mut options, value, integer_sequence_usize_0 { _empty: 0 })
}

pub unsafe fn turboshaft_op_eq_Kind_Kind_Kind_Kind_Kind_Kind_ref_any_of_Kind_Kind_Kind_Kind_40_cea17(
    value: ComparisonOp_Kind,
    mut options: turboshaft_any_of_Kind_Kind_Kind_Kind_d330f,
) -> bool {
    turboshaft_any_of_Kind_Kind_Kind_Kind_d330f::Contains_Kind_0_1_2_3(
        &raw mut options,
        value,
        integer_sequence_usize_0_1_2_3 { _empty: 0 },
    )
}

pub unsafe fn turboshaft_op_eq_Kind_Kind_Kind_Kind_ref_any_of_Kind_Kind_40_a225e(
    value: ComparisonOp_Kind,
    mut options: turboshaft_any_of_Kind_Kind_3a4e8,
) -> bool {
    turboshaft_any_of_Kind_Kind_3a4e8::Contains_Kind_0_1(
        &raw mut options,
        value,
        integer_sequence_usize_0_1 { _empty: 0 },
    )
}

pub unsafe fn turboshaft_op_eq_Kind_Kind_Kind_Kind_ref_any_of_Kind_Kind_40_1b674(
    value: ConstantOp_Kind,
    mut options: turboshaft_any_of_Kind_Kind_b47f9,
) -> bool {
    turboshaft_any_of_Kind_Kind_b47f9::Contains_Kind_0_1(
        &raw mut options,
        value,
        integer_sequence_usize_0_1 { _empty: 0 },
    )
}

pub unsafe fn op_eq_JSPrimitiveKind_52d9(
    value: ConvertUntaggedToJSPrimitiveOp_JSPrimitiveKind,
    mut options: any_of_JSPrimitiveKind_9026,
) -> bool {
    any_of_JSPrimitiveKind_9026::Contains_JSPrimitiveKind_0_1_2(
        &raw mut options,
        value,
        integer_sequence_usize_0_1_2 { _empty: 0 },
    )
}

pub unsafe fn op_eq_ab0f(value: MemoryRepresentation, mut options: any_of_0832) -> bool {
    any_of_0832::Contains_MemoryRepresentation_0_1(&raw mut options, value, integer_sequence_usize_0_1 { _empty: 0 })
}

pub unsafe fn op_eq_Enum_Enum_Enum(value: MemoryRepresentation_Enum, mut options: any_of_Enum_Enum) -> bool {
    any_of_Enum_Enum::Contains_Enum_0_1(&raw mut options, value, integer_sequence_usize_0_1 { _empty: 0 })
}

pub unsafe fn turboshaft_op_eq_Kind_Kind_Kind_Kind_ref_any_of_Kind_Kind_40_07a1d(
    value: OverflowCheckedBinopOp_Kind,
    mut options: turboshaft_any_of_Kind_Kind_2ebf2,
) -> bool {
    turboshaft_any_of_Kind_Kind_2ebf2::Contains_Kind_0_1(
        &raw mut options,
        value,
        integer_sequence_usize_0_1 { _empty: 0 },
    )
}

pub unsafe fn op_eq_62f8(value: RegisterRepresentation, mut options: any_of_beef) -> bool {
    any_of_beef::Contains_RegisterRepresentation_0_1(&raw mut options, value, integer_sequence_usize_0_1 { _empty: 0 })
}

pub unsafe fn op_eq_Kind_Kind_Kind_Kind(value: ShiftOp_Kind, mut options: any_of_Kind_Kind_Kind) -> bool {
    any_of_Kind_Kind_Kind::Contains_Kind_0_1_2(&raw mut options, value, integer_sequence_usize_0_1_2 { _empty: 0 })
}

pub unsafe fn turboshaft_op_eq_Kind_Kind_Kind_Kind_ref_any_of_Kind_Kind_40_eff3f(
    value: ShiftOp_Kind,
    mut options: turboshaft_any_of_Kind_Kind_f8d86,
) -> bool {
    turboshaft_any_of_Kind_Kind_f8d86::Contains_Kind_0_1(
        &raw mut options,
        value,
        integer_sequence_usize_0_1 { _empty: 0 },
    )
}

pub unsafe fn op_eq_CmpOp_CmpOp_CmpOp_CmpOp_CmpOp(
    value: StaticCanonicalForLoopMatcher_CmpOp,
    mut options: any_of_CmpOp_CmpOp_CmpOp_CmpOp,
) -> bool {
    any_of_CmpOp_CmpOp_CmpOp_CmpOp::Contains_CmpOp_0_1_2_3(
        &raw mut options,
        value,
        integer_sequence_usize_0_1_2_3 { _empty: 0 },
    )
}

pub unsafe fn turboshaft_op_eq_Kind_Kind_Kind_Kind_Kind_Kind_ref_any_of_Kind_Kind_Kind_Kind_40_b4953(
    value: WordBinopOp_Kind,
    mut options: turboshaft_any_of_Kind_Kind_Kind_Kind_2541b,
) -> bool {
    turboshaft_any_of_Kind_Kind_Kind_Kind_2541b::Contains_Kind_0_1_2_3(
        &raw mut options,
        value,
        integer_sequence_usize_0_1_2_3 { _empty: 0 },
    )
}

pub unsafe fn turboshaft_op_eq_Kind_Kind_Kind_Kind_ref_any_of_Kind_Kind_40_91814(
    value: WordBinopOp_Kind,
    mut options: turboshaft_any_of_Kind_Kind_bdbcf,
) -> bool {
    turboshaft_any_of_Kind_Kind_bdbcf::Contains_Kind_0_1(
        &raw mut options,
        value,
        integer_sequence_usize_0_1 { _empty: 0 },
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct all_of_3d57 {
    pub base: tuple_cfb9,
}

impl all_of_3d57 {
    #[inline]
    pub unsafe fn new(args: *const RegisterRepresentation, args_2: *const RegisterRepresentation) -> Self {
        Self { base: tuple_cfb9::new__And_0(args, args_2) }
    }

    #[inline]
    pub unsafe fn AllEqualTo_RegisterRepresentation_0_1(
        this: *mut Self,
        value: RegisterRepresentation,
        p2: integer_sequence_usize_0_1,
    ) -> bool {
        op_eq_MaybeRegisterRepresentation(value.base, (*get_0_3584(this as *mut tuple_cfb9)).base)
            && op_eq_MaybeRegisterRepresentation(value.base, (*get_1_c324(this as *mut tuple_cfb9)).base)
    }
}

pub unsafe fn op_eq_f8e0(mut values: all_of_3d57, target: RegisterRepresentation) -> bool {
    all_of_3d57::AllEqualTo_RegisterRepresentation_0_1(
        &raw mut values,
        target,
        integer_sequence_usize_0_1 { _empty: 0 },
    )
}

#[inline]
pub unsafe fn ShouldSkipOptimizationStep() -> bool { false }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultiSwitchIntegral_bool_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultiSwitchIntegral_Assumption_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultiSwitchIntegral_Kind_16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultiSwitchIntegral_Kind_8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultiSwitchIntegral_UntaggedKind_4 {
    pub _empty: u8,
}

impl MultiSwitchIntegral_bool_2 {
    pub const max_value: usize = 2;
}

impl MultiSwitchIntegral_Kind_16 {
    pub const max_value: usize = 16;
}

impl MultiSwitchIntegral_Kind_8 {
    pub const max_value: usize = 8;
}

impl MultiSwitchIntegral_bool_2 {
    #[inline]
    pub unsafe fn encode(value: bool) -> usize {
        let v = value as usize;
        v
    }
}

impl MultiSwitchIntegral_Assumption_4 {
    #[inline]
    pub unsafe fn encode(value: ChangeOp_Assumption) -> usize {
        let v = value as usize;
        v
    }
}

impl MultiSwitchIntegral_Kind_16 {
    #[inline]
    pub unsafe fn encode(value: ChangeOp_Kind) -> usize {
        let v = value as usize;
        v
    }
}

impl MultiSwitchIntegral_Kind_8 {
    #[inline]
    pub unsafe fn encode(value: ComparisonOp_Kind) -> usize {
        let v = value as usize;
        v
    }
}

impl MultiSwitchIntegral_UntaggedKind_4 {
    #[inline]
    pub unsafe fn encode(value: TruncateJSPrimitiveToUntaggedOp_UntaggedKind) -> usize {
        let v = value as usize;
        v
    }
}

#[inline]
pub unsafe fn multi_encode_bool(value: bool) -> usize { MultiSwitchIntegral_bool_2::encode(value) }

#[inline]
pub unsafe fn multi_encode_Assumption(value: ChangeOp_Assumption) -> usize {
    MultiSwitchIntegral_Assumption_4::encode(value)
}

#[inline]
pub unsafe fn multi_encode_RegisterRepresentation(value: RegisterRepresentation) -> usize {
    MultiSwitch_RegisterRepresentation::encode(value)
}

#[inline]
pub unsafe fn multi_encode_UntaggedKind(value: TruncateJSPrimitiveToUntaggedOp_UntaggedKind) -> usize {
    MultiSwitchIntegral_UntaggedKind_4::encode(value)
}

#[inline]
pub unsafe fn multi_encode_bool_Assumption(head: bool, next: ChangeOp_Assumption) -> usize {
    let v = multi_encode_Assumption(next);
    v.wrapping_mul(MultiSwitchIntegral_bool_2::max_value).wrapping_add(MultiSwitchIntegral_bool_2::encode(head))
}

#[inline]
pub unsafe fn multi_encode_Kind_b5e0(
    head: ChangeOp_Kind,
    next: RegisterRepresentation,
    rest: RegisterRepresentation,
) -> usize {
    let v = multi_encode_e647(next, rest);
    v.wrapping_mul(MultiSwitchIntegral_Kind_16::max_value).wrapping_add(MultiSwitchIntegral_Kind_16::encode(head))
}

#[inline]
pub unsafe fn multi_encode_Kind_RegisterRepresentation(head: ComparisonOp_Kind, next: RegisterRepresentation) -> usize {
    let v = multi_encode_RegisterRepresentation(next);
    v.wrapping_mul(MultiSwitchIntegral_Kind_8::max_value).wrapping_add(MultiSwitchIntegral_Kind_8::encode(head))
}

#[inline]
pub unsafe fn multi_encode_39bf(head: FloatRepresentation, next: WordRepresentation, rest: bool) -> usize {
    let v = multi_encode_WordRepresentation_bool(next, rest);
    v.wrapping_mul(MultiSwitch_FloatRepresentation::max_value)
        .wrapping_add(MultiSwitch_FloatRepresentation::encode(head))
}

#[inline]
pub unsafe fn multi_encode_ff5c(head: RegisterRepresentation, next: bool, rest: ChangeOp_Assumption) -> usize {
    let v = multi_encode_bool_Assumption(next, rest);
    v.wrapping_mul(MultiSwitch_RegisterRepresentation::max_value)
        .wrapping_add(MultiSwitch_RegisterRepresentation::encode(head))
}

#[inline]
pub unsafe fn multi_encode_20c9(
    head: RegisterRepresentation,
    next: RegisterRepresentation,
    rest: bool,
    rest_4: ChangeOp_Assumption,
) -> usize {
    let v = multi_encode_ff5c(next, rest, rest_4);
    v.wrapping_mul(MultiSwitch_RegisterRepresentation::max_value)
        .wrapping_add(MultiSwitch_RegisterRepresentation::encode(head))
}

#[inline]
pub unsafe fn multi_encode_e647(head: RegisterRepresentation, next: RegisterRepresentation) -> usize {
    let v = multi_encode_RegisterRepresentation(next);
    v.wrapping_mul(MultiSwitch_RegisterRepresentation::max_value)
        .wrapping_add(MultiSwitch_RegisterRepresentation::encode(head))
}

#[inline]
pub unsafe fn multi_encode_75a9(
    head: RegisterRepresentation,
    next: TruncateJSPrimitiveToUntaggedOp_UntaggedKind,
) -> usize {
    let v = multi_encode_UntaggedKind(next);
    v.wrapping_mul(MultiSwitch_RegisterRepresentation::max_value)
        .wrapping_add(MultiSwitch_RegisterRepresentation::encode(head))
}

#[inline]
pub unsafe fn multi_encode_WordRepresentation_bool(head: WordRepresentation, next: bool) -> usize {
    let v = multi_encode_bool(next);
    v.wrapping_mul(MultiSwitch_WordRepresentation::max_value).wrapping_add(MultiSwitch_WordRepresentation::encode(head))
}

#[inline]
pub unsafe fn multi_Kind_cbd3(
    values: ChangeOp_Kind,
    values_2: RegisterRepresentation,
    values_3: RegisterRepresentation,
) -> usize {
    multi_encode_Kind_b5e0(values, values_2, values_3)
}

#[inline]
pub unsafe fn multi_Kind_RegisterRepresentation(values: ComparisonOp_Kind, values_2: RegisterRepresentation) -> usize {
    multi_encode_Kind_RegisterRepresentation(values, values_2)
}

#[inline]
pub unsafe fn multi_69c5(values: FloatRepresentation, values_2: WordRepresentation, values_3: bool) -> usize {
    multi_encode_39bf(values, values_2, values_3)
}

#[inline]
pub unsafe fn multi_7462(
    values: RegisterRepresentation,
    values_2: RegisterRepresentation,
    values_3: bool,
    values_4: ChangeOp_Assumption,
) -> usize {
    multi_encode_20c9(values, values_2, values_3, values_4)
}

#[inline]
pub unsafe fn multi_a9f8(values: RegisterRepresentation, values_2: RegisterRepresentation) -> usize {
    multi_encode_e647(values, values_2)
}

#[inline]
pub unsafe fn multi_c3bb(
    values: RegisterRepresentation,
    values_2: TruncateJSPrimitiveToUntaggedOp_UntaggedKind,
) -> usize {
    multi_encode_75a9(values, values_2)
}
