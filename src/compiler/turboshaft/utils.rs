// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/utils.h

use crate::lib::tuple::{
    TupleCmpOp, TupleComparisonOpKind, TupleI32I32I32_2, TupleInstanceTypeInstanceType, TupleJSPrimitiveKind,
    TupleShiftOpKind, TupleWordBinopOpKind, get_0, get_0_4, get_0_tuple_ref_2, get_0_tuple_ref_6, get_1_3,
    get_1_tuple_ref_2, get_1_tuple_ref_5, get_2_3, get_2_tuple_ref_3, get_3_tuple_ref_3, tuple, tuple_2, tuple_3,
    tuple_4,
};
use crate::lib::utility::{IntegerSequence0, IntegerSequence0_2, IntegerSequenceUsize, integer_sequence_2};
use crate::src::compiler::turboshaft::representations;
use crate::src::compiler::turboshaft::loop_unrolling_reducer::CmpOp;
use crate::src::compiler::turboshaft::operations::{
    ChangeOpAssumption, ChangeOpKind, ComparisonOpKind, ConstantOpKind, ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
    OverflowCheckedBinopOpKind, ShiftOpKind, TruncateJSPrimitiveToUntaggedOpUntaggedKind, WordBinopOpKind,
};
use crate::src::compiler::turboshaft::representations::{
    Encode, MemoryRepresentation, MemoryRepresentationEnum, MultiSwitch, RegisterRepresentation,
    eq_memory_representation,
};
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::shared_function_info::SharedFunctionInfoInlineability;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct any_of_3<Ts0> {
    pub base: tuple_3<*const Ts0, *const Ts0, *const Ts0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct any_of<Ts0> {
    pub base: tuple_2<*const Ts0, *const Ts0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnyOfChangeOpKind {
    pub base: tuple<*const ChangeOpKind>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct any_of_2<Ts0> {
    pub base: tuple_4<*const Ts0, *const Ts0, *const Ts0, *const Ts0>,
}

impl<Ts0: Copy> any_of_3<Ts0> {
    #[inline]
    pub unsafe fn new(args: *const Ts0, args_2: *const Ts0, args_3: *const Ts0) -> Self {
        Self { base: tuple_3::<*const Ts0, *const Ts0, *const Ts0>::with_t(args, args_2, args_3) }
    }
}

impl<Ts0: Copy> any_of<Ts0> {
    #[inline]
    pub unsafe fn new(args: *const Ts0, args_2: *const Ts0) -> Self {
        Self { base: tuple_2::<*const Ts0, *const Ts0>::with_t(args, args_2) }
    }
}

impl AnyOfChangeOpKind {
    #[inline]
    pub unsafe fn new(args: *const ChangeOpKind) -> Self { Self { base: tuple::<*const ChangeOpKind>::from_t(args) } }

    #[inline]
    pub unsafe fn contains(this: *mut Self, value: ChangeOpKind, p2: IntegerSequenceUsize) -> bool {
        value == *get_0::<*const ChangeOpKind>(this as *mut tuple<*const ChangeOpKind>)
    }
}

impl<Ts0: Copy> any_of_2<Ts0> {
    #[inline]
    pub unsafe fn new(args: *const Ts0, args_2: *const Ts0, args_3: *const Ts0, args_4: *const Ts0) -> Self {
        Self { base: tuple_4::<*const Ts0, *const Ts0, *const Ts0, *const Ts0>::with_t(args, args_2, args_3, args_4) }
    }
}

impl any_of_3<i32> {
    #[inline]
    pub unsafe fn contains(this: *mut Self, value: isize, p2: integer_sequence_2<usize>) -> bool {
        value == *get_0_4::<*const i32, *const i32, *const i32>(this as *mut TupleI32I32I32_2) as isize
            || (value == *get_1_3::<*const i32, *const i32, *const i32>(this as *mut TupleI32I32I32_2) as isize
                || value == *get_2_3::<*const i32, *const i32, *const i32>(this as *mut TupleI32I32I32_2) as isize)
    }
}

impl any_of_3<InstanceType> {
    #[inline]
    pub unsafe fn contains(this: *mut Self, value: InstanceType, p2: integer_sequence_2<usize>) -> bool {
        value
            == *get_0_4::<*const InstanceType, *const InstanceType, *const InstanceType>(
                this as *mut TupleInstanceTypeInstanceType,
            )
            || (value
                == *get_1_3::<*const InstanceType, *const InstanceType, *const InstanceType>(
                    this as *mut TupleInstanceTypeInstanceType,
                )
                || value
                    == *get_2_3::<*const InstanceType, *const InstanceType, *const InstanceType>(
                        this as *mut TupleInstanceTypeInstanceType,
                    ))
    }
}

impl any_of<SharedFunctionInfoInlineability> {
    #[inline]
    pub unsafe fn contains(
        this: *mut Self,
        value: SharedFunctionInfoInlineability,
        p2: IntegerSequence0<usize>,
    ) -> bool {
        value
            == *get_0_tuple_ref_2::<*const SharedFunctionInfoInlineability, *const SharedFunctionInfoInlineability>(
                this as *mut tuple_2<*const SharedFunctionInfoInlineability, *const SharedFunctionInfoInlineability>,
            )
            || value
                == *get_1_tuple_ref_2::<*const SharedFunctionInfoInlineability, *const SharedFunctionInfoInlineability>(
                    this as *mut tuple_2<
                        *const SharedFunctionInfoInlineability,
                        *const SharedFunctionInfoInlineability,
                    >,
                )
    }
}

impl any_of<ChangeOpKind> {
    #[inline]
    pub unsafe fn contains(this: *mut Self, value: ChangeOpKind, p2: IntegerSequence0<usize>) -> bool {
        value
            == *get_0_tuple_ref_2::<*const ChangeOpKind, *const ChangeOpKind>(
                this as *mut tuple_2<*const ChangeOpKind, *const ChangeOpKind>,
            )
            || value
                == *get_1_tuple_ref_2::<*const ChangeOpKind, *const ChangeOpKind>(
                    this as *mut tuple_2<*const ChangeOpKind, *const ChangeOpKind>,
                )
    }
}

impl any_of_2<ComparisonOpKind> {
    #[inline]
    pub unsafe fn contains(this: *mut Self, value: ComparisonOpKind, p2: IntegerSequence0_2<usize>) -> bool {
        value
            == *get_0_tuple_ref_6::<
                *const ComparisonOpKind,
                *const ComparisonOpKind,
                *const ComparisonOpKind,
                *const ComparisonOpKind,
            >(this as *mut TupleComparisonOpKind)
            || (value
                == *get_1_tuple_ref_5::<
                    *const ComparisonOpKind,
                    *const ComparisonOpKind,
                    *const ComparisonOpKind,
                    *const ComparisonOpKind,
                >(this as *mut TupleComparisonOpKind)
                || (value
                    == *get_2_tuple_ref_3::<
                        *const ComparisonOpKind,
                        *const ComparisonOpKind,
                        *const ComparisonOpKind,
                        *const ComparisonOpKind,
                    >(this as *mut TupleComparisonOpKind)
                    || value
                        == *get_3_tuple_ref_3::<
                            *const ComparisonOpKind,
                            *const ComparisonOpKind,
                            *const ComparisonOpKind,
                            *const ComparisonOpKind,
                        >(this as *mut TupleComparisonOpKind)))
    }
}

impl any_of<ComparisonOpKind> {
    #[inline]
    pub unsafe fn contains(this: *mut Self, value: ComparisonOpKind, p2: IntegerSequence0<usize>) -> bool {
        value
            == *get_0_tuple_ref_2::<*const ComparisonOpKind, *const ComparisonOpKind>(
                this as *mut tuple_2<*const ComparisonOpKind, *const ComparisonOpKind>,
            )
            || value
                == *get_1_tuple_ref_2::<*const ComparisonOpKind, *const ComparisonOpKind>(
                    this as *mut tuple_2<*const ComparisonOpKind, *const ComparisonOpKind>,
                )
    }
}

impl any_of<ConstantOpKind> {
    #[inline]
    pub unsafe fn contains(this: *mut Self, value: ConstantOpKind, p2: IntegerSequence0<usize>) -> bool {
        value
            == *get_0_tuple_ref_2::<*const ConstantOpKind, *const ConstantOpKind>(
                this as *mut tuple_2<*const ConstantOpKind, *const ConstantOpKind>,
            )
            || value
                == *get_1_tuple_ref_2::<*const ConstantOpKind, *const ConstantOpKind>(
                    this as *mut tuple_2<*const ConstantOpKind, *const ConstantOpKind>,
                )
    }
}

impl any_of_3<ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind> {
    #[inline]
    pub unsafe fn contains(
        this: *mut Self,
        value: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        p2: integer_sequence_2<usize>,
    ) -> bool {
        value
            == *get_0_4::<
                *const ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
                *const ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
                *const ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
            >(this as *mut TupleJSPrimitiveKind)
            || (value
                == *get_1_3::<
                    *const ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
                    *const ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
                    *const ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
                >(this as *mut TupleJSPrimitiveKind)
                || value
                    == *get_2_3::<
                        *const ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
                        *const ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
                        *const ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
                    >(this as *mut TupleJSPrimitiveKind))
    }
}

impl any_of<MemoryRepresentation> {
    #[inline]
    pub unsafe fn contains(this: *mut Self, value: MemoryRepresentation, p2: IntegerSequence0<usize>) -> bool {
        eq_memory_representation(
            value,
            *get_0_tuple_ref_2::<*const MemoryRepresentation, *const MemoryRepresentation>(
                this as *mut tuple_2<*const MemoryRepresentation, *const MemoryRepresentation>,
            ),
        ) || eq_memory_representation(
            value,
            *get_1_tuple_ref_2::<*const MemoryRepresentation, *const MemoryRepresentation>(
                this as *mut tuple_2<*const MemoryRepresentation, *const MemoryRepresentation>,
            ),
        )
    }
}

impl any_of<MemoryRepresentationEnum> {
    #[inline]
    pub unsafe fn contains(this: *mut Self, value: MemoryRepresentationEnum, p2: IntegerSequence0<usize>) -> bool {
        value
            == *get_0_tuple_ref_2::<*const MemoryRepresentationEnum, *const MemoryRepresentationEnum>(
                this as *mut tuple_2<*const MemoryRepresentationEnum, *const MemoryRepresentationEnum>,
            )
            || value
                == *get_1_tuple_ref_2::<*const MemoryRepresentationEnum, *const MemoryRepresentationEnum>(
                    this as *mut tuple_2<*const MemoryRepresentationEnum, *const MemoryRepresentationEnum>,
                )
    }
}

impl any_of<OverflowCheckedBinopOpKind> {
    #[inline]
    pub unsafe fn contains(this: *mut Self, value: OverflowCheckedBinopOpKind, p2: IntegerSequence0<usize>) -> bool {
        value
            == *get_0_tuple_ref_2::<*const OverflowCheckedBinopOpKind, *const OverflowCheckedBinopOpKind>(
                this as *mut tuple_2<*const OverflowCheckedBinopOpKind, *const OverflowCheckedBinopOpKind>,
            )
            || value
                == *get_1_tuple_ref_2::<*const OverflowCheckedBinopOpKind, *const OverflowCheckedBinopOpKind>(
                    this as *mut tuple_2<*const OverflowCheckedBinopOpKind, *const OverflowCheckedBinopOpKind>,
                )
    }
}

impl any_of<RegisterRepresentation> {
    #[inline]
    pub unsafe fn contains(this: *mut Self, value: RegisterRepresentation, p2: IntegerSequence0<usize>) -> bool {
        representations::eq(
            value.base,
            (*get_0_tuple_ref_2::<*const RegisterRepresentation, *const RegisterRepresentation>(
                this as *mut tuple_2<*const RegisterRepresentation, *const RegisterRepresentation>,
            ))
            .base,
        ) || representations::eq(
            value.base,
            (*get_1_tuple_ref_2::<*const RegisterRepresentation, *const RegisterRepresentation>(
                this as *mut tuple_2<*const RegisterRepresentation, *const RegisterRepresentation>,
            ))
            .base,
        )
    }
}

impl any_of_3<ShiftOpKind> {
    #[inline]
    pub unsafe fn contains(this: *mut Self, value: ShiftOpKind, p2: integer_sequence_2<usize>) -> bool {
        value == *get_0_4::<*const ShiftOpKind, *const ShiftOpKind, *const ShiftOpKind>(this as *mut TupleShiftOpKind)
            || (value
                == *get_1_3::<*const ShiftOpKind, *const ShiftOpKind, *const ShiftOpKind>(
                    this as *mut TupleShiftOpKind,
                )
                || value
                    == *get_2_3::<*const ShiftOpKind, *const ShiftOpKind, *const ShiftOpKind>(
                        this as *mut TupleShiftOpKind,
                    ))
    }
}

impl any_of<ShiftOpKind> {
    #[inline]
    pub unsafe fn contains(this: *mut Self, value: ShiftOpKind, p2: IntegerSequence0<usize>) -> bool {
        value
            == *get_0_tuple_ref_2::<*const ShiftOpKind, *const ShiftOpKind>(
                this as *mut tuple_2<*const ShiftOpKind, *const ShiftOpKind>,
            )
            || value
                == *get_1_tuple_ref_2::<*const ShiftOpKind, *const ShiftOpKind>(
                    this as *mut tuple_2<*const ShiftOpKind, *const ShiftOpKind>,
                )
    }
}

impl any_of_2<CmpOp> {
    #[inline]
    pub unsafe fn contains(this: *mut Self, value: CmpOp, p2: IntegerSequence0_2<usize>) -> bool {
        value == *get_0_tuple_ref_6::<*const CmpOp, *const CmpOp, *const CmpOp, *const CmpOp>(this as *mut TupleCmpOp)
            || (value
                == *get_1_tuple_ref_5::<*const CmpOp, *const CmpOp, *const CmpOp, *const CmpOp>(
                    this as *mut TupleCmpOp,
                )
                || (value
                    == *get_2_tuple_ref_3::<*const CmpOp, *const CmpOp, *const CmpOp, *const CmpOp>(
                        this as *mut TupleCmpOp,
                    )
                    || value
                        == *get_3_tuple_ref_3::<*const CmpOp, *const CmpOp, *const CmpOp, *const CmpOp>(
                            this as *mut TupleCmpOp,
                        )))
    }
}

impl any_of_2<WordBinopOpKind> {
    #[inline]
    pub unsafe fn contains(this: *mut Self, value: WordBinopOpKind, p2: IntegerSequence0_2<usize>) -> bool {
        value
            == *get_0_tuple_ref_6::<
                *const WordBinopOpKind,
                *const WordBinopOpKind,
                *const WordBinopOpKind,
                *const WordBinopOpKind,
            >(this as *mut TupleWordBinopOpKind)
            || (value
                == *get_1_tuple_ref_5::<
                    *const WordBinopOpKind,
                    *const WordBinopOpKind,
                    *const WordBinopOpKind,
                    *const WordBinopOpKind,
                >(this as *mut TupleWordBinopOpKind)
                || (value
                    == *get_2_tuple_ref_3::<
                        *const WordBinopOpKind,
                        *const WordBinopOpKind,
                        *const WordBinopOpKind,
                        *const WordBinopOpKind,
                    >(this as *mut TupleWordBinopOpKind)
                    || value
                        == *get_3_tuple_ref_3::<
                            *const WordBinopOpKind,
                            *const WordBinopOpKind,
                            *const WordBinopOpKind,
                            *const WordBinopOpKind,
                        >(this as *mut TupleWordBinopOpKind)))
    }
}

impl any_of<WordBinopOpKind> {
    #[inline]
    pub unsafe fn contains(this: *mut Self, value: WordBinopOpKind, p2: IntegerSequence0<usize>) -> bool {
        value
            == *get_0_tuple_ref_2::<*const WordBinopOpKind, *const WordBinopOpKind>(
                this as *mut tuple_2<*const WordBinopOpKind, *const WordBinopOpKind>,
            )
            || value
                == *get_1_tuple_ref_2::<*const WordBinopOpKind, *const WordBinopOpKind>(
                    this as *mut tuple_2<*const WordBinopOpKind, *const WordBinopOpKind>,
                )
    }
}

pub trait Contains_2<T>: Sized {
    unsafe fn contains(this: *mut Self, value: T, p2: integer_sequence_2<usize>) -> bool;
}

pub trait Contains<Ts0>: Sized {
    unsafe fn contains(this: *mut Self, value: Ts0, p2: IntegerSequence0<usize>) -> bool;
}

pub trait Contains_3<Ts0>: Sized {
    unsafe fn contains(this: *mut Self, value: Ts0, p2: IntegerSequence0_2<usize>) -> bool;
}

impl Contains_2<isize> for any_of_3<i32> {
    #[inline(always)]
    unsafe fn contains(this: *mut Self, value: isize, p2: integer_sequence_2<usize>) -> bool {
        any_of_3::<i32>::contains(this, value, p2)
    }
}

impl Contains_2<InstanceType> for any_of_3<InstanceType> {
    #[inline(always)]
    unsafe fn contains(this: *mut Self, value: InstanceType, p2: integer_sequence_2<usize>) -> bool {
        any_of_3::<InstanceType>::contains(this, value, p2)
    }
}

impl Contains<SharedFunctionInfoInlineability> for any_of<SharedFunctionInfoInlineability> {
    #[inline(always)]
    unsafe fn contains(this: *mut Self, value: SharedFunctionInfoInlineability, p2: IntegerSequence0<usize>) -> bool {
        any_of::<SharedFunctionInfoInlineability>::contains(this, value, p2)
    }
}

impl Contains<ChangeOpKind> for any_of<ChangeOpKind> {
    #[inline(always)]
    unsafe fn contains(this: *mut Self, value: ChangeOpKind, p2: IntegerSequence0<usize>) -> bool {
        any_of::<ChangeOpKind>::contains(this, value, p2)
    }
}

impl Contains_3<ComparisonOpKind> for any_of_2<ComparisonOpKind> {
    #[inline(always)]
    unsafe fn contains(this: *mut Self, value: ComparisonOpKind, p2: IntegerSequence0_2<usize>) -> bool {
        any_of_2::<ComparisonOpKind>::contains(this, value, p2)
    }
}

impl Contains<ComparisonOpKind> for any_of<ComparisonOpKind> {
    #[inline(always)]
    unsafe fn contains(this: *mut Self, value: ComparisonOpKind, p2: IntegerSequence0<usize>) -> bool {
        any_of::<ComparisonOpKind>::contains(this, value, p2)
    }
}

impl Contains<ConstantOpKind> for any_of<ConstantOpKind> {
    #[inline(always)]
    unsafe fn contains(this: *mut Self, value: ConstantOpKind, p2: IntegerSequence0<usize>) -> bool {
        any_of::<ConstantOpKind>::contains(this, value, p2)
    }
}

impl Contains_2<ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind>
    for any_of_3<ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind>
{
    #[inline(always)]
    unsafe fn contains(
        this: *mut Self,
        value: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        p2: integer_sequence_2<usize>,
    ) -> bool {
        any_of_3::<ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind>::contains(this, value, p2)
    }
}

impl Contains<MemoryRepresentation> for any_of<MemoryRepresentation> {
    #[inline(always)]
    unsafe fn contains(this: *mut Self, value: MemoryRepresentation, p2: IntegerSequence0<usize>) -> bool {
        any_of::<MemoryRepresentation>::contains(this, value, p2)
    }
}

impl Contains<MemoryRepresentationEnum> for any_of<MemoryRepresentationEnum> {
    #[inline(always)]
    unsafe fn contains(this: *mut Self, value: MemoryRepresentationEnum, p2: IntegerSequence0<usize>) -> bool {
        any_of::<MemoryRepresentationEnum>::contains(this, value, p2)
    }
}

impl Contains<OverflowCheckedBinopOpKind> for any_of<OverflowCheckedBinopOpKind> {
    #[inline(always)]
    unsafe fn contains(this: *mut Self, value: OverflowCheckedBinopOpKind, p2: IntegerSequence0<usize>) -> bool {
        any_of::<OverflowCheckedBinopOpKind>::contains(this, value, p2)
    }
}

impl Contains<RegisterRepresentation> for any_of<RegisterRepresentation> {
    #[inline(always)]
    unsafe fn contains(this: *mut Self, value: RegisterRepresentation, p2: IntegerSequence0<usize>) -> bool {
        any_of::<RegisterRepresentation>::contains(this, value, p2)
    }
}

impl Contains_2<ShiftOpKind> for any_of_3<ShiftOpKind> {
    #[inline(always)]
    unsafe fn contains(this: *mut Self, value: ShiftOpKind, p2: integer_sequence_2<usize>) -> bool {
        any_of_3::<ShiftOpKind>::contains(this, value, p2)
    }
}

impl Contains<ShiftOpKind> for any_of<ShiftOpKind> {
    #[inline(always)]
    unsafe fn contains(this: *mut Self, value: ShiftOpKind, p2: IntegerSequence0<usize>) -> bool {
        any_of::<ShiftOpKind>::contains(this, value, p2)
    }
}

impl Contains_3<CmpOp> for any_of_2<CmpOp> {
    #[inline(always)]
    unsafe fn contains(this: *mut Self, value: CmpOp, p2: IntegerSequence0_2<usize>) -> bool {
        any_of_2::<CmpOp>::contains(this, value, p2)
    }
}

impl Contains_3<WordBinopOpKind> for any_of_2<WordBinopOpKind> {
    #[inline(always)]
    unsafe fn contains(this: *mut Self, value: WordBinopOpKind, p2: IntegerSequence0_2<usize>) -> bool {
        any_of_2::<WordBinopOpKind>::contains(this, value, p2)
    }
}

impl Contains<WordBinopOpKind> for any_of<WordBinopOpKind> {
    #[inline(always)]
    unsafe fn contains(this: *mut Self, value: WordBinopOpKind, p2: IntegerSequence0<usize>) -> bool {
        any_of::<WordBinopOpKind>::contains(this, value, p2)
    }
}

pub unsafe fn eq_4<T: Copy, Ts0: Copy>(value: T, mut options: any_of_3<Ts0>) -> bool
where
    any_of_3<Ts0>: Contains_2<T>,
{
    <any_of_3<Ts0> as Contains_2<T>>::contains(
        &raw mut options,
        value,
        integer_sequence_2::<usize> { _empty: 0, _of: std::marker::PhantomData },
    )
}

pub unsafe fn eq<T: Copy>(value: T, mut options: any_of<T>) -> bool
where
    any_of<T>: Contains<T>,
{
    <any_of<T> as Contains<T>>::contains(
        &raw mut options,
        value,
        IntegerSequence0::<usize> { _empty: 0, _of: std::marker::PhantomData },
    )
}

pub unsafe fn eq_2(value: ChangeOpKind, mut options: AnyOfChangeOpKind) -> bool {
    AnyOfChangeOpKind::contains(&raw mut options, value, IntegerSequenceUsize { _empty: 0 })
}

pub unsafe fn eq_3<T: Copy>(value: T, mut options: any_of_2<T>) -> bool
where
    any_of_2<T>: Contains_3<T>,
{
    <any_of_2<T> as Contains_3<T>>::contains(
        &raw mut options,
        value,
        IntegerSequence0_2::<usize> { _empty: 0, _of: std::marker::PhantomData },
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct all_of {
    pub base: tuple_2<*const RegisterRepresentation, *const RegisterRepresentation>,
}

impl all_of {
    #[inline]
    pub unsafe fn new(args: *const RegisterRepresentation, args_2: *const RegisterRepresentation) -> Self {
        Self { base: tuple_2::<*const RegisterRepresentation, *const RegisterRepresentation>::with_t(args, args_2) }
    }

    #[inline]
    pub unsafe fn all_equal_to(this: *mut Self, value: RegisterRepresentation, p2: IntegerSequence0<usize>) -> bool {
        representations::eq(
            value.base,
            (*get_0_tuple_ref_2::<*const RegisterRepresentation, *const RegisterRepresentation>(
                this as *mut tuple_2<*const RegisterRepresentation, *const RegisterRepresentation>,
            ))
            .base,
        ) && representations::eq(
            value.base,
            (*get_1_tuple_ref_2::<*const RegisterRepresentation, *const RegisterRepresentation>(
                this as *mut tuple_2<*const RegisterRepresentation, *const RegisterRepresentation>,
            ))
            .base,
        )
    }
}

pub unsafe fn eq_register_representation(mut values: all_of, target: RegisterRepresentation) -> bool {
    all_of::all_equal_to(
        &raw mut values,
        target,
        IntegerSequence0::<usize> { _empty: 0, _of: std::marker::PhantomData },
    )
}

#[inline]
pub unsafe fn should_skip_optimization_step() -> bool { false }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultiSwitchIntegral<T, const MAX_VALUE: usize> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl MultiSwitchIntegral<bool, 2> {
    pub const MAX_VALUE: usize = 2;

    #[inline]
    pub unsafe fn encode(value: bool) -> usize {
        let v = value as usize;
        v
    }
}

impl MultiSwitchIntegral<ChangeOpKind, 16> {
    pub const MAX_VALUE: usize = 16;

    #[inline]
    pub unsafe fn encode(value: ChangeOpKind) -> usize {
        let v = value as usize;
        v
    }
}

impl MultiSwitchIntegral<ComparisonOpKind, 8> {
    pub const MAX_VALUE: usize = 8;

    #[inline]
    pub unsafe fn encode(value: ComparisonOpKind) -> usize {
        let v = value as usize;
        v
    }
}

impl MultiSwitchIntegral<ChangeOpAssumption, 4> {
    #[inline]
    pub unsafe fn encode(value: ChangeOpAssumption) -> usize {
        let v = value as usize;
        v
    }
}

impl MultiSwitchIntegral<TruncateJSPrimitiveToUntaggedOpUntaggedKind, 4> {
    #[inline]
    pub unsafe fn encode(value: TruncateJSPrimitiveToUntaggedOpUntaggedKind) -> usize {
        let v = value as usize;
        v
    }
}

impl Encode<bool> for MultiSwitchIntegral<bool, 2> {
    #[inline(always)]
    unsafe fn encode(value: bool) -> usize { MultiSwitchIntegral::<bool, 2>::encode(value) }
}

impl Encode<ChangeOpAssumption> for MultiSwitchIntegral<ChangeOpAssumption, 4> {
    #[inline(always)]
    unsafe fn encode(value: ChangeOpAssumption) -> usize { MultiSwitchIntegral::<ChangeOpAssumption, 4>::encode(value) }
}

impl Encode<ChangeOpKind> for MultiSwitchIntegral<ChangeOpKind, 16> {
    #[inline(always)]
    unsafe fn encode(value: ChangeOpKind) -> usize { MultiSwitchIntegral::<ChangeOpKind, 16>::encode(value) }
}

impl Encode<ComparisonOpKind> for MultiSwitchIntegral<ComparisonOpKind, 8> {
    #[inline(always)]
    unsafe fn encode(value: ComparisonOpKind) -> usize { MultiSwitchIntegral::<ComparisonOpKind, 8>::encode(value) }
}

impl Encode<TruncateJSPrimitiveToUntaggedOpUntaggedKind>
    for MultiSwitchIntegral<TruncateJSPrimitiveToUntaggedOpUntaggedKind, 4>
{
    #[inline(always)]
    unsafe fn encode(value: TruncateJSPrimitiveToUntaggedOpUntaggedKind) -> usize {
        MultiSwitchIntegral::<TruncateJSPrimitiveToUntaggedOpUntaggedKind, 4>::encode(value)
    }
}

#[inline]
pub unsafe fn multi_encode<T: Copy, U: Copy>(value: T) -> usize
where
    U: Encode<T>,
{
    <U as Encode<T>>::encode(value)
}

#[inline]
pub unsafe fn multi_encode_with_next<Head: Copy, Next: Copy, T: Copy, const N: usize, U: Copy>(
    head: Head,
    next: Next,
) -> usize
where
    T: Encode<Next>,
    U: Encode<Head>,
{
    let v = multi_encode::<Next, T>(next);
    v.wrapping_mul(N).wrapping_add(<U as Encode<Head>>::encode(head))
}

#[inline]
pub unsafe fn multi_encode_with_next_2<
    Head: Copy,
    Next: Copy,
    Rest0: Copy,
    T: Copy,
    const N: usize,
    U: Copy,
    const M: usize,
    V: Copy,
>(
    head: Head,
    next: Next,
    rest: Rest0,
) -> usize
where
    T: Encode<Rest0>,
    U: Encode<Next>,
    V: Encode<Head>,
{
    let v = multi_encode_with_next::<Next, Rest0, T, N, U>(next, rest);
    v.wrapping_mul(M).wrapping_add(<V as Encode<Head>>::encode(head))
}

#[inline]
pub unsafe fn multi_encode_with_next_bool(
    head: RegisterRepresentation,
    next: RegisterRepresentation,
    rest: bool,
    rest_4: ChangeOpAssumption,
) -> usize {
    let v = multi_encode_with_next_2::<
        RegisterRepresentation,
        bool,
        ChangeOpAssumption,
        MultiSwitchIntegral<ChangeOpAssumption, 4>,
        { MultiSwitchIntegral::<bool, 2>::MAX_VALUE },
        MultiSwitchIntegral<bool, 2>,
        { representations::MAX_VALUE },
        MultiSwitch<RegisterRepresentation>,
    >(next, rest, rest_4);
    v.wrapping_mul(representations::MAX_VALUE).wrapping_add(MultiSwitch::<RegisterRepresentation>::encode(head))
}

#[inline]
pub unsafe fn multi<Ts0: Copy, Ts1: Copy, Ts2: Copy, T: Copy, const N: usize, U: Copy>(
    values: Ts0,
    values_2: Ts1,
    values_3: Ts2,
) -> usize
where
    T: Encode<Ts2>,
    MultiSwitch<Ts1>: Encode<Ts1>,
    U: Encode<Ts0>,
{
    multi_encode_with_next_2::<Ts0, Ts1, Ts2, T, { representations::MAX_VALUE }, MultiSwitch<Ts1>, N, U>(
        values, values_2, values_3,
    )
}

#[inline]
pub unsafe fn multi_2<Ts0: Copy, Ts1: Copy, T: Copy, const N: usize, U: Copy>(values: Ts0, values_2: Ts1) -> usize
where
    T: Encode<Ts1>,
    U: Encode<Ts0>,
{
    multi_encode_with_next::<Ts0, Ts1, T, N, U>(values, values_2)
}

#[inline]
pub unsafe fn multi_bool(
    values: RegisterRepresentation,
    values_2: RegisterRepresentation,
    values_3: bool,
    values_4: ChangeOpAssumption,
) -> usize {
    multi_encode_with_next_bool(values, values_2, values_3, values_4)
}
