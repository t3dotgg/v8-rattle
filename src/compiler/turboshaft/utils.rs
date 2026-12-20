// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/utils.h

use crate::lib::__utility::integer_sequence::{
    __Cr_integer_sequence_6d1a1, __Cr_integer_sequence_9525d, __Cr_integer_sequence_b668b, integer_sequence_usize_0,
};
use crate::lib::tuple::{
    __Cr___tuple_impl_babb9, __Cr___tuple_impl_eb22b, __Cr_get_T_1086_1438f, __Cr_get_T_1086_b3a4b,
    __Cr_get_T_1086_bca7d, __Cr_get_T_1086_dd313, __Cr_get_T_1086_eaefb,
    __Cr_get_tuple_Kind_ref_Kind_ref_ref_1086_45739, __Cr_get_tuple_Kind_ref_Kind_ref_ref_1086_ef117, __Cr_tuple_273e7,
    __Cr_tuple_39ed7, __Cr_tuple_5e5fd, __Cr_tuple_78ba7, __Cr_tuple_83f8_883f8, tuple_4632, tuple_CmpOp_ref_c30e,
    tuple_Enum_ref_Enum_ref, tuple_InstanceType_ref_4361, tuple_Kind_ref_273b, tuple_Kind_ref_Kind_ref,
    tuple_Kind_ref_Kind_ref_Kind_ref, tuple_abdf, tuple_cfb9, tuple_i32_ref_i32_ref_i32_ref,
};
use crate::src::compiler::turboshaft::loop_unrolling_reducer::StaticCanonicalForLoopMatcher_CmpOp;
use crate::src::compiler::turboshaft::operations::{
    ChangeOp_Assumption, ChangeOp_Kind, ComparisonOp_Kind, ConvertUntaggedToJSPrimitiveOp_JSPrimitiveKind,
    ShiftOp_Kind, TruncateJSPrimitiveToUntaggedOp_UntaggedKind,
};
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MemoryRepresentation, MemoryRepresentation_Enum, MultiSwitch, RegisterRepresentation,
    WordRepresentation, max_value, op_eq_MaybeRegisterRepresentation,
};
use crate::src::copies::lib::tuple::{
    __tuple_impl_0ce5, __tuple_impl_42e2, __tuple_impl_5431, __tuple_impl_54e7, __tuple_impl_960a, __tuple_impl_b6ae,
    __tuple_impl_b8aa, __tuple_impl_dae1, __tuple_impl_fa08, get_0_0b74, get_0_2b17, get_0_3584, get_0_84e3,
    get_0_CmpOp_ref_5943, get_0_Enum_ref_Enum_ref, get_0_Kind_ref_Kind_ref_Kind_ref, get_0_ffdd,
    get_0_i32_ref_i32_ref_i32_ref, get_1_1d20, get_1_2052, get_1_3439, get_1_CmpOp_ref_e47c, get_1_Enum_ref_Enum_ref,
    get_1_Kind_ref_Kind_ref_Kind_ref, get_1_c324, get_1_e716, get_1_i32_ref_i32_ref_i32_ref, get_2_5894, get_2_9d0a,
    get_2_CmpOp_ref_fddc, get_2_Kind_ref_Kind_ref_Kind_ref, get_2_i32_ref_i32_ref_i32_ref, get_3_CmpOp_ref_a7cc,
};
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::shared_function_info::SharedFunctionInfo_Inlineability;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_any_of_da08d<Ts0, T> {
    pub base: __Cr_tuple_5e5fd<*const Ts0, *const Ts0, *const Ts0, T>,
    pub _of: std::marker::PhantomData<Ts0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_any_of_2aecf<Ts0, T> {
    pub base: __Cr_tuple_273e7<*const Ts0, *const Ts0, T>,
    pub _of: std::marker::PhantomData<Ts0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct any_of_Kind {
    pub base: __Cr_tuple_39ed7<*const u8>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_any_of_0a92f<Ts0, T> {
    pub base: __Cr_tuple_78ba7<*const Ts0, *const Ts0, *const Ts0, *const Ts0, T>,
    pub _of: std::marker::PhantomData<Ts0>,
}

impl turboshaft_any_of_da08d<i32, __tuple_impl_b6ae> {
    #[inline]
    pub unsafe fn new(args: *const i32, args_2: *const i32, args_3: *const i32) -> Self {
        Self {
            base: tuple_i32_ref_i32_ref_i32_ref::__Cr_new__And_0_i32_ref_i32_ref_i32_ref_596_2477a(
                args, args_2, args_3,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn Contains_isize_0_1_2(this: *mut Self, value: isize, p2: __Cr_integer_sequence_b668b<usize>) -> bool {
        value == *get_0_i32_ref_i32_ref_i32_ref(this as *mut tuple_i32_ref_i32_ref_i32_ref) as isize
            || (value == *get_1_i32_ref_i32_ref_i32_ref(this as *mut tuple_i32_ref_i32_ref_i32_ref) as isize
                || value == *get_2_i32_ref_i32_ref_i32_ref(this as *mut tuple_i32_ref_i32_ref_i32_ref) as isize)
    }
}

impl turboshaft_any_of_da08d<InstanceType, __tuple_impl_54e7> {
    #[inline]
    pub unsafe fn new_InstanceType_ref(
        args: *const InstanceType,
        args_2: *const InstanceType,
        args_3: *const InstanceType,
    ) -> Self {
        Self {
            base: tuple_InstanceType_ref_4361::new__And_0_InstanceType_ref(args, args_2, args_3),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn Contains_InstanceType_0_1_2(
        this: *mut Self,
        value: InstanceType,
        p2: __Cr_integer_sequence_b668b<usize>,
    ) -> bool {
        value == *get_0_ffdd(this as *mut tuple_InstanceType_ref_4361)
            || (value == *get_1_1d20(this as *mut tuple_InstanceType_ref_4361)
                || value == *get_2_9d0a(this as *mut tuple_InstanceType_ref_4361))
    }
}

impl turboshaft_any_of_2aecf<SharedFunctionInfo_Inlineability, __tuple_impl_960a> {
    #[inline]
    pub unsafe fn new_Inlineability_ref(
        args: *const SharedFunctionInfo_Inlineability,
        args_2: *const SharedFunctionInfo_Inlineability,
    ) -> Self {
        Self { base: __Cr_tuple_83f8_883f8::new__And_0_Inlineability_ref(args, args_2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn Contains_Inlineability_0_1(
        this: *mut Self,
        value: SharedFunctionInfo_Inlineability,
        p2: __Cr_integer_sequence_9525d<usize>,
    ) -> bool {
        value == *get_0_0b74(this as *mut __Cr_tuple_83f8_883f8)
            || value == *get_1_e716(this as *mut __Cr_tuple_83f8_883f8)
    }
}

impl turboshaft_any_of_2aecf<u8, __Cr___tuple_impl_babb9> {
    #[inline]
    pub unsafe fn new_Kind_ref(args: *const u8, args_2: *const u8) -> Self {
        Self {
            base: tuple_Kind_ref_Kind_ref::__Cr_new_Kind_ref_Kind_ref_596_954c7(args, args_2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn Contains(this: *mut Self, value: u8, p2: __Cr_integer_sequence_9525d<usize>) -> bool {
        value == *__Cr_get_tuple_Kind_ref_Kind_ref_ref_1086_ef117(this as *mut tuple_Kind_ref_Kind_ref)
            || value == *__Cr_get_tuple_Kind_ref_Kind_ref_ref_1086_45739(this as *mut tuple_Kind_ref_Kind_ref)
    }
}

impl any_of_Kind {
    #[inline]
    pub unsafe fn new(args: *const ChangeOp_Kind) -> Self {
        Self { base: __Cr_tuple_39ed7::<*const u8>::__Cr_new_T_596_c27a1(args) }
    }

    #[inline]
    pub unsafe fn Contains_Kind_0(this: *mut Self, value: ChangeOp_Kind, p2: integer_sequence_usize_0) -> bool {
        value == *__Cr_get_T_1086_dd313::<*const ChangeOp_Kind>(this as *mut __Cr_tuple_39ed7<*const u8>)
    }
}

impl turboshaft_any_of_0a92f<u8, __Cr___tuple_impl_eb22b> {
    #[inline]
    pub unsafe fn new(args: *const u8, args_2: *const u8, args_3: *const u8, args_4: *const u8) -> Self {
        Self { base: tuple_Kind_ref_273b::new_Kind_ref(args, args_2, args_3, args_4), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn Contains(this: *mut Self, value: u8, p2: __Cr_integer_sequence_6d1a1<usize>) -> bool {
        value == *__Cr_get_T_1086_b3a4b(this as *mut tuple_Kind_ref_273b)
            || (value == *__Cr_get_T_1086_bca7d(this as *mut tuple_Kind_ref_273b)
                || (value == *__Cr_get_T_1086_1438f(this as *mut tuple_Kind_ref_273b)
                    || value == *__Cr_get_T_1086_eaefb(this as *mut tuple_Kind_ref_273b)))
    }
}

impl turboshaft_any_of_da08d<ConvertUntaggedToJSPrimitiveOp_JSPrimitiveKind, __tuple_impl_0ce5> {
    #[inline]
    pub unsafe fn new_JSPrimitiveKind_ref(
        args: *const ConvertUntaggedToJSPrimitiveOp_JSPrimitiveKind,
        args_2: *const ConvertUntaggedToJSPrimitiveOp_JSPrimitiveKind,
        args_3: *const ConvertUntaggedToJSPrimitiveOp_JSPrimitiveKind,
    ) -> Self {
        Self { base: tuple_abdf::new__And_0_JSPrimitiveKind_ref(args, args_2, args_3), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn Contains_JSPrimitiveKind_0_1_2(
        this: *mut Self,
        value: ConvertUntaggedToJSPrimitiveOp_JSPrimitiveKind,
        p2: __Cr_integer_sequence_b668b<usize>,
    ) -> bool {
        value == *get_0_84e3(this as *mut tuple_abdf)
            || (value == *get_1_3439(this as *mut tuple_abdf) || value == *get_2_5894(this as *mut tuple_abdf))
    }
}

impl turboshaft_any_of_2aecf<MemoryRepresentation, __tuple_impl_b8aa> {
    #[inline]
    pub unsafe fn new_MemoryRepresentation_ref(
        args: *const MemoryRepresentation,
        args_2: *const MemoryRepresentation,
    ) -> Self {
        Self { base: tuple_4632::new__And_0_MemoryRepresentation_ref(args, args_2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn Contains_MemoryRepresentation_0_1(
        this: *mut Self,
        value: MemoryRepresentation,
        p2: __Cr_integer_sequence_9525d<usize>,
    ) -> bool {
        crate::src::compiler::turboshaft::representations::op_eq(value, *get_0_2b17(this as *mut tuple_4632))
            || crate::src::compiler::turboshaft::representations::op_eq(value, *get_1_2052(this as *mut tuple_4632))
    }
}

impl turboshaft_any_of_2aecf<MemoryRepresentation_Enum, __tuple_impl_fa08> {
    #[inline]
    pub unsafe fn new(args: *const MemoryRepresentation_Enum, args_2: *const MemoryRepresentation_Enum) -> Self {
        Self { base: tuple_Enum_ref_Enum_ref::new__And_0_Enum_ref(args, args_2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn Contains_Enum_0_1(
        this: *mut Self,
        value: MemoryRepresentation_Enum,
        p2: __Cr_integer_sequence_9525d<usize>,
    ) -> bool {
        value == *get_0_Enum_ref_Enum_ref(this as *mut tuple_Enum_ref_Enum_ref)
            || value == *get_1_Enum_ref_Enum_ref(this as *mut tuple_Enum_ref_Enum_ref)
    }
}

impl turboshaft_any_of_2aecf<RegisterRepresentation, __tuple_impl_dae1> {
    #[inline]
    pub unsafe fn new_RegisterRepresentation_ref(
        args: *const RegisterRepresentation,
        args_2: *const RegisterRepresentation,
    ) -> Self {
        Self { base: tuple_cfb9::new__And_0_RegisterRepresentation_ref(args, args_2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn Contains_RegisterRepresentation_0_1(
        this: *mut Self,
        value: RegisterRepresentation,
        p2: __Cr_integer_sequence_9525d<usize>,
    ) -> bool {
        op_eq_MaybeRegisterRepresentation(value.base, (*get_0_3584(this as *mut tuple_cfb9)).base)
            || op_eq_MaybeRegisterRepresentation(value.base, (*get_1_c324(this as *mut tuple_cfb9)).base)
    }
}

impl turboshaft_any_of_da08d<ShiftOp_Kind, __tuple_impl_42e2> {
    #[inline]
    pub unsafe fn new_Kind_ref(
        args: *const ShiftOp_Kind,
        args_2: *const ShiftOp_Kind,
        args_3: *const ShiftOp_Kind,
    ) -> Self {
        Self {
            base: tuple_Kind_ref_Kind_ref_Kind_ref::new__And_0_Kind_ref(args, args_2, args_3),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn Contains_Kind_0_1_2(
        this: *mut Self,
        value: ShiftOp_Kind,
        p2: __Cr_integer_sequence_b668b<usize>,
    ) -> bool {
        value == *get_0_Kind_ref_Kind_ref_Kind_ref(this as *mut tuple_Kind_ref_Kind_ref_Kind_ref)
            || (value == *get_1_Kind_ref_Kind_ref_Kind_ref(this as *mut tuple_Kind_ref_Kind_ref_Kind_ref)
                || value == *get_2_Kind_ref_Kind_ref_Kind_ref(this as *mut tuple_Kind_ref_Kind_ref_Kind_ref))
    }
}

impl turboshaft_any_of_0a92f<StaticCanonicalForLoopMatcher_CmpOp, __tuple_impl_5431> {
    #[inline]
    pub unsafe fn new_CmpOp_ref(
        args: *const StaticCanonicalForLoopMatcher_CmpOp,
        args_2: *const StaticCanonicalForLoopMatcher_CmpOp,
        args_3: *const StaticCanonicalForLoopMatcher_CmpOp,
        args_4: *const StaticCanonicalForLoopMatcher_CmpOp,
    ) -> Self {
        Self {
            base: tuple_CmpOp_ref_c30e::new__And_0_CmpOp_ref(args, args_2, args_3, args_4),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn Contains_CmpOp_0_1_2_3(
        this: *mut Self,
        value: StaticCanonicalForLoopMatcher_CmpOp,
        p2: __Cr_integer_sequence_6d1a1<usize>,
    ) -> bool {
        value == *get_0_CmpOp_ref_5943(this as *mut tuple_CmpOp_ref_c30e)
            || (value == *get_1_CmpOp_ref_e47c(this as *mut tuple_CmpOp_ref_c30e)
                || (value == *get_2_CmpOp_ref_fddc(this as *mut tuple_CmpOp_ref_c30e)
                    || value == *get_3_CmpOp_ref_a7cc(this as *mut tuple_CmpOp_ref_c30e)))
    }
}

pub unsafe fn op_eq_isize_i32_i32_i32(
    value: isize,
    mut options: turboshaft_any_of_da08d<i32, __tuple_impl_b6ae>,
) -> bool {
    turboshaft_any_of_da08d::<i32, __tuple_impl_b6ae>::Contains_isize_0_1_2(
        &raw mut options,
        value,
        __Cr_integer_sequence_b668b::<usize> { _empty: 0, _of: std::marker::PhantomData },
    )
}

pub unsafe fn op_eq_InstanceType_5380(
    value: InstanceType,
    mut options: turboshaft_any_of_da08d<InstanceType, __tuple_impl_54e7>,
) -> bool {
    turboshaft_any_of_da08d::<InstanceType, __tuple_impl_54e7>::Contains_InstanceType_0_1_2(
        &raw mut options,
        value,
        __Cr_integer_sequence_b668b::<usize> { _empty: 0, _of: std::marker::PhantomData },
    )
}

pub unsafe fn op_eq_Inlineability_3d39(
    value: SharedFunctionInfo_Inlineability,
    mut options: turboshaft_any_of_2aecf<SharedFunctionInfo_Inlineability, __tuple_impl_960a>,
) -> bool {
    turboshaft_any_of_2aecf::<SharedFunctionInfo_Inlineability, __tuple_impl_960a>::Contains_Inlineability_0_1(
        &raw mut options,
        value,
        __Cr_integer_sequence_9525d::<usize> { _empty: 0, _of: std::marker::PhantomData },
    )
}

pub unsafe fn op_eq(value: u8, mut options: turboshaft_any_of_2aecf<u8, __Cr___tuple_impl_babb9>) -> bool {
    turboshaft_any_of_2aecf::<u8, __Cr___tuple_impl_babb9>::Contains(
        &raw mut options,
        value,
        __Cr_integer_sequence_9525d::<usize> { _empty: 0, _of: std::marker::PhantomData },
    )
}

pub unsafe fn op_eq_Kind_Kind(value: ChangeOp_Kind, mut options: any_of_Kind) -> bool {
    any_of_Kind::Contains_Kind_0(&raw mut options, value, integer_sequence_usize_0 { _empty: 0 })
}

pub unsafe fn op_eq_any_of_Kind_Kind_Kind_Kind(
    value: u8,
    mut options: turboshaft_any_of_0a92f<u8, __Cr___tuple_impl_eb22b>,
) -> bool {
    turboshaft_any_of_0a92f::<u8, __Cr___tuple_impl_eb22b>::Contains(
        &raw mut options,
        value,
        __Cr_integer_sequence_6d1a1::<usize> { _empty: 0, _of: std::marker::PhantomData },
    )
}

pub unsafe fn op_eq_JSPrimitiveKind_52d9(
    value: ConvertUntaggedToJSPrimitiveOp_JSPrimitiveKind,
    mut options: turboshaft_any_of_da08d<ConvertUntaggedToJSPrimitiveOp_JSPrimitiveKind, __tuple_impl_0ce5>,
) -> bool {
    turboshaft_any_of_da08d::<ConvertUntaggedToJSPrimitiveOp_JSPrimitiveKind, __tuple_impl_0ce5>::Contains_JSPrimitiveKind_0_1_2(&raw mut options, value, __Cr_integer_sequence_b668b::<usize> { _empty: 0, _of: std::marker::PhantomData })
}

pub unsafe fn op_eq_ab0f(
    value: MemoryRepresentation,
    mut options: turboshaft_any_of_2aecf<MemoryRepresentation, __tuple_impl_b8aa>,
) -> bool {
    turboshaft_any_of_2aecf::<MemoryRepresentation, __tuple_impl_b8aa>::Contains_MemoryRepresentation_0_1(
        &raw mut options,
        value,
        __Cr_integer_sequence_9525d::<usize> { _empty: 0, _of: std::marker::PhantomData },
    )
}

pub unsafe fn op_eq_Enum_Enum_Enum(
    value: MemoryRepresentation_Enum,
    mut options: turboshaft_any_of_2aecf<MemoryRepresentation_Enum, __tuple_impl_fa08>,
) -> bool {
    turboshaft_any_of_2aecf::<MemoryRepresentation_Enum, __tuple_impl_fa08>::Contains_Enum_0_1(
        &raw mut options,
        value,
        __Cr_integer_sequence_9525d::<usize> { _empty: 0, _of: std::marker::PhantomData },
    )
}

pub unsafe fn op_eq_62f8(
    value: RegisterRepresentation,
    mut options: turboshaft_any_of_2aecf<RegisterRepresentation, __tuple_impl_dae1>,
) -> bool {
    turboshaft_any_of_2aecf::<RegisterRepresentation, __tuple_impl_dae1>::Contains_RegisterRepresentation_0_1(
        &raw mut options,
        value,
        __Cr_integer_sequence_9525d::<usize> { _empty: 0, _of: std::marker::PhantomData },
    )
}

pub unsafe fn op_eq_Kind_Kind_Kind_Kind(
    value: ShiftOp_Kind,
    mut options: turboshaft_any_of_da08d<ShiftOp_Kind, __tuple_impl_42e2>,
) -> bool {
    turboshaft_any_of_da08d::<ShiftOp_Kind, __tuple_impl_42e2>::Contains_Kind_0_1_2(
        &raw mut options,
        value,
        __Cr_integer_sequence_b668b::<usize> { _empty: 0, _of: std::marker::PhantomData },
    )
}

pub unsafe fn op_eq_CmpOp_CmpOp_CmpOp_CmpOp_CmpOp(
    value: StaticCanonicalForLoopMatcher_CmpOp,
    mut options: turboshaft_any_of_0a92f<StaticCanonicalForLoopMatcher_CmpOp, __tuple_impl_5431>,
) -> bool {
    turboshaft_any_of_0a92f::<StaticCanonicalForLoopMatcher_CmpOp, __tuple_impl_5431>::Contains_CmpOp_0_1_2_3(
        &raw mut options,
        value,
        __Cr_integer_sequence_6d1a1::<usize> { _empty: 0, _of: std::marker::PhantomData },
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
        Self { base: tuple_cfb9::new__And_0_RegisterRepresentation_ref(args, args_2) }
    }

    #[inline]
    pub unsafe fn AllEqualTo_RegisterRepresentation_0_1(
        this: *mut Self,
        value: RegisterRepresentation,
        p2: __Cr_integer_sequence_9525d<usize>,
    ) -> bool {
        op_eq_MaybeRegisterRepresentation(value.base, (*get_0_3584(this as *mut tuple_cfb9)).base)
            && op_eq_MaybeRegisterRepresentation(value.base, (*get_1_c324(this as *mut tuple_cfb9)).base)
    }
}

pub unsafe fn op_eq_f8e0(mut values: all_of_3d57, target: RegisterRepresentation) -> bool {
    all_of_3d57::AllEqualTo_RegisterRepresentation_0_1(
        &raw mut values,
        target,
        __Cr_integer_sequence_9525d::<usize> { _empty: 0, _of: std::marker::PhantomData },
    )
}

#[inline]
pub unsafe fn ShouldSkipOptimizationStep() -> bool { false }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultiSwitchIntegral<T, const MaxValue: usize> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl MultiSwitchIntegral<bool, 2> {
    pub const turboshaft_max_value_ffdc9: usize = 2;

    #[inline]
    pub unsafe fn encode_bool(value: bool) -> usize {
        let v = value as usize;
        v
    }
}

impl MultiSwitchIntegral<ChangeOp_Kind, 16> {
    pub const turboshaft_max_value_f13f1: usize = 16;
}

impl MultiSwitchIntegral<ComparisonOp_Kind, 8> {
    pub const turboshaft_max_value_a825e: usize = 8;
}

impl<const MaxValue: usize> MultiSwitchIntegral<u8, MaxValue> {
    #[inline]
    pub unsafe fn encode(value: u8) -> usize {
        let v = value as usize;
        v
    }
}

#[inline]
pub unsafe fn multi_encode_bool(value: bool) -> usize { MultiSwitchIntegral::<bool, 2>::encode_bool(value) }

#[inline]
pub unsafe fn multi_encode(value: u8) -> usize { MultiSwitchIntegral::<u8, 4>::encode(value) }

#[inline]
pub unsafe fn multi_encode_RegisterRepresentation(value: RegisterRepresentation) -> usize {
    MultiSwitch::<RegisterRepresentation>::encode_RegisterRepresentation(value)
}

#[inline]
pub unsafe fn multi_encode_bool_Assumption(head: bool, next: ChangeOp_Assumption) -> usize {
    let v = multi_encode(next);
    v.wrapping_mul(MultiSwitchIntegral::<bool, 2>::turboshaft_max_value_ffdc9)
        .wrapping_add(MultiSwitchIntegral::<bool, 2>::encode_bool(head))
}

#[inline]
pub unsafe fn multi_encode_Kind_b5e0(
    head: ChangeOp_Kind,
    next: RegisterRepresentation,
    rest: RegisterRepresentation,
) -> usize {
    let v = multi_encode_e647(next, rest);
    v.wrapping_mul(MultiSwitchIntegral::<ChangeOp_Kind, 16>::turboshaft_max_value_f13f1)
        .wrapping_add(MultiSwitchIntegral::<ChangeOp_Kind, 16>::encode(head))
}

#[inline]
pub unsafe fn multi_encode_Kind_RegisterRepresentation(head: ComparisonOp_Kind, next: RegisterRepresentation) -> usize {
    let v = multi_encode_RegisterRepresentation(next);
    v.wrapping_mul(MultiSwitchIntegral::<ComparisonOp_Kind, 8>::turboshaft_max_value_a825e)
        .wrapping_add(MultiSwitchIntegral::<ComparisonOp_Kind, 8>::encode(head))
}

#[inline]
pub unsafe fn multi_encode_39bf(head: FloatRepresentation, next: WordRepresentation, rest: bool) -> usize {
    let v = multi_encode_WordRepresentation_bool(next, rest);
    v.wrapping_mul(max_value).wrapping_add(MultiSwitch::<FloatRepresentation>::encode_FloatRepresentation(head))
}

#[inline]
pub unsafe fn multi_encode_ff5c(head: RegisterRepresentation, next: bool, rest: ChangeOp_Assumption) -> usize {
    let v = multi_encode_bool_Assumption(next, rest);
    v.wrapping_mul(max_value).wrapping_add(MultiSwitch::<RegisterRepresentation>::encode_RegisterRepresentation(head))
}

#[inline]
pub unsafe fn multi_encode_20c9(
    head: RegisterRepresentation,
    next: RegisterRepresentation,
    rest: bool,
    rest_4: ChangeOp_Assumption,
) -> usize {
    let v = multi_encode_ff5c(next, rest, rest_4);
    v.wrapping_mul(max_value).wrapping_add(MultiSwitch::<RegisterRepresentation>::encode_RegisterRepresentation(head))
}

#[inline]
pub unsafe fn multi_encode_e647(head: RegisterRepresentation, next: RegisterRepresentation) -> usize {
    let v = multi_encode_RegisterRepresentation(next);
    v.wrapping_mul(max_value).wrapping_add(MultiSwitch::<RegisterRepresentation>::encode_RegisterRepresentation(head))
}

#[inline]
pub unsafe fn multi_encode_75a9(
    head: RegisterRepresentation,
    next: TruncateJSPrimitiveToUntaggedOp_UntaggedKind,
) -> usize {
    let v = multi_encode(next);
    v.wrapping_mul(max_value).wrapping_add(MultiSwitch::<RegisterRepresentation>::encode_RegisterRepresentation(head))
}

#[inline]
pub unsafe fn multi_encode_WordRepresentation_bool(head: WordRepresentation, next: bool) -> usize {
    let v = multi_encode_bool(next);
    v.wrapping_mul(max_value).wrapping_add(MultiSwitch::<WordRepresentation>::encode(head))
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
