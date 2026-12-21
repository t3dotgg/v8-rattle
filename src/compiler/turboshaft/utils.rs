// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/utils.h

use std::marker::PhantomData;
use crate::lib::tuple::{
    get_mut_0_2, get_mut_0_4, get_mut_0_tuple_2, get_mut_1_2, get_mut_1_4, get_mut_1_tuple_2, get_mut_2_4,
    get_mut_2_tuple_2, get_mut_3_tuple_2, get_mut_tuple_ref_2, tuple, tuple_1, tuple_2, tuple_4,
};
use crate::lib::utility::{integer_sequence_1, integer_sequence_2, integer_sequence_3, integer_sequence_4};
use crate::src::compiler::turboshaft::representations;
use crate::src::compiler::turboshaft::loop_unrolling_reducer::CmpOp;
use crate::src::compiler::turboshaft::operations::{
    ChangeOpAssumption, ChangeOpKind, ComparisonOpKind, ConstantOpKind, ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
    FloatBinopOpKind, FloatUnaryOpKind, OverflowCheckedBinopOpKind, ShiftOpKind,
    TruncateJSPrimitiveToUntaggedOpUntaggedKind, WordBinopOpKind,
};
use crate::src::compiler::turboshaft::representations::{
    MemoryRepresentation, MemoryRepresentationEnum, MultiSwitch, RegisterRepresentation, eq_memory_representation,
};
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::shared_function_info::SharedFunctionInfoInlineability;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct any_of<T> {
    pub base: T,
}

rt::derives!([T: Copy] any_of<T>, base: T);

pub type AnyOfComparisonOpKind =
    any_of<tuple_4<Ptr<ComparisonOpKind>, Ptr<ComparisonOpKind>, Ptr<ComparisonOpKind>, Ptr<ComparisonOpKind>>>;

pub type AnyOfFloatBinopOpKind =
    any_of<tuple_4<Ptr<FloatBinopOpKind>, Ptr<FloatBinopOpKind>, Ptr<FloatBinopOpKind>, Ptr<FloatBinopOpKind>>>;

pub type AnyOfCmpOp = any_of<tuple_4<Ptr<CmpOp>, Ptr<CmpOp>, Ptr<CmpOp>, Ptr<CmpOp>>>;

pub type AnyOfWordBinopOpKind =
    any_of<tuple_4<Ptr<WordBinopOpKind>, Ptr<WordBinopOpKind>, Ptr<WordBinopOpKind>, Ptr<WordBinopOpKind>>>;

impl<Ts0: Copy> any_of<tuple<Ptr<Ts0>, Ptr<Ts0>, Ptr<Ts0>>> {
    #[inline]
    pub unsafe fn new(args: Ptr<Ts0>, args_2: Ptr<Ts0>, args_3: Ptr<Ts0>) -> Self {
        Self { base: tuple::with_3_values(args, args_2, args_3) }
    }
}

impl<Ts0: Copy> any_of<tuple_2<Ptr<Ts0>, Ptr<Ts0>>> {
    #[inline]
    pub unsafe fn new(args: Ptr<Ts0>, args_2: Ptr<Ts0>) -> Self { Self { base: tuple_2::new(args, args_2) } }
}

impl any_of<tuple_1<Ptr<ChangeOpKind>>> {
    #[inline]
    pub unsafe fn new(args: Ptr<ChangeOpKind>) -> Self { Self { base: tuple_1::new(args) } }

    #[inline]
    pub unsafe fn contains(&self, value: ChangeOpKind, p2: integer_sequence_1) -> bool {
        value == *get_mut_tuple_ref_2::<ChangeOpKind>(self.p().cast())
    }
}

impl<Ts0: Copy> any_of<tuple_4<Ptr<Ts0>, Ptr<Ts0>, Ptr<Ts0>, Ptr<Ts0>>> {
    #[inline]
    pub unsafe fn new(args: Ptr<Ts0>, args_2: Ptr<Ts0>, args_3: Ptr<Ts0>, args_4: Ptr<Ts0>) -> Self {
        Self { base: tuple_4::with_4_values(args, args_2, args_3, args_4) }
    }
}

impl any_of<tuple<Ptr<i32>, Ptr<i32>, Ptr<i32>>> {
    #[inline]
    pub unsafe fn contains(&self, value: isize, p2: integer_sequence_3<usize>) -> bool {
        value == *get_mut_0_4::<i32, i32, i32>(self.p().cast()) as isize
            || (value == *get_mut_1_4::<i32, i32, i32>(self.p().cast()) as isize
                || value == *get_mut_2_4::<i32, i32, i32>(self.p().cast()) as isize)
    }
}

impl any_of<tuple<Ptr<InstanceType>, Ptr<InstanceType>, Ptr<InstanceType>>> {
    #[inline]
    pub unsafe fn contains(&self, value: InstanceType, p2: integer_sequence_3<usize>) -> bool {
        value == *get_mut_0_4::<InstanceType, InstanceType, InstanceType>(self.p().cast())
            || (value == *get_mut_1_4::<InstanceType, InstanceType, InstanceType>(self.p().cast())
                || value == *get_mut_2_4::<InstanceType, InstanceType, InstanceType>(self.p().cast()))
    }
}

impl any_of<tuple_2<Ptr<SharedFunctionInfoInlineability>, Ptr<SharedFunctionInfoInlineability>>> {
    #[inline]
    pub unsafe fn contains(&self, value: SharedFunctionInfoInlineability, p2: integer_sequence_2<usize>) -> bool {
        value == *get_mut_0_2::<SharedFunctionInfoInlineability, SharedFunctionInfoInlineability>(self.p().cast())
            || value
                == *get_mut_1_2::<SharedFunctionInfoInlineability, SharedFunctionInfoInlineability>(self.p().cast())
    }
}

impl any_of<tuple<Ptr<ChangeOpKind>, Ptr<ChangeOpKind>, Ptr<ChangeOpKind>>> {
    #[inline]
    pub unsafe fn contains(&self, value: ChangeOpKind, p2: integer_sequence_3<usize>) -> bool {
        value == *get_mut_0_4::<ChangeOpKind, ChangeOpKind, ChangeOpKind>(self.p().cast())
            || (value == *get_mut_1_4::<ChangeOpKind, ChangeOpKind, ChangeOpKind>(self.p().cast())
                || value == *get_mut_2_4::<ChangeOpKind, ChangeOpKind, ChangeOpKind>(self.p().cast()))
    }
}

impl any_of<tuple_2<Ptr<ChangeOpKind>, Ptr<ChangeOpKind>>> {
    #[inline]
    pub unsafe fn contains(&self, value: ChangeOpKind, p2: integer_sequence_2<usize>) -> bool {
        value == *get_mut_0_2::<ChangeOpKind, ChangeOpKind>(self.p().cast())
            || value == *get_mut_1_2::<ChangeOpKind, ChangeOpKind>(self.p().cast())
    }
}

impl AnyOfComparisonOpKind {
    #[inline]
    pub unsafe fn contains(&self, value: ComparisonOpKind, p2: integer_sequence_4<usize>) -> bool {
        value
            == *get_mut_0_tuple_2::<ComparisonOpKind, ComparisonOpKind, ComparisonOpKind, ComparisonOpKind>(
                self.p().cast(),
            )
            || (value
                == *get_mut_1_tuple_2::<ComparisonOpKind, ComparisonOpKind, ComparisonOpKind, ComparisonOpKind>(
                    self.p().cast(),
                )
                || (value
                    == *get_mut_2_tuple_2::<ComparisonOpKind, ComparisonOpKind, ComparisonOpKind, ComparisonOpKind>(
                        self.p().cast(),
                    )
                    || value
                        == *get_mut_3_tuple_2::<ComparisonOpKind, ComparisonOpKind, ComparisonOpKind, ComparisonOpKind>(
                            self.p().cast(),
                        )))
    }
}

impl any_of<tuple_2<Ptr<ComparisonOpKind>, Ptr<ComparisonOpKind>>> {
    #[inline]
    pub unsafe fn contains(&self, value: ComparisonOpKind, p2: integer_sequence_2<usize>) -> bool {
        value == *get_mut_0_2::<ComparisonOpKind, ComparisonOpKind>(self.p().cast())
            || value == *get_mut_1_2::<ComparisonOpKind, ComparisonOpKind>(self.p().cast())
    }
}

impl any_of<tuple_2<Ptr<ConstantOpKind>, Ptr<ConstantOpKind>>> {
    #[inline]
    pub unsafe fn contains(&self, value: ConstantOpKind, p2: integer_sequence_2<usize>) -> bool {
        value == *get_mut_0_2::<ConstantOpKind, ConstantOpKind>(self.p().cast())
            || value == *get_mut_1_2::<ConstantOpKind, ConstantOpKind>(self.p().cast())
    }
}

impl
    any_of<
        tuple<
            Ptr<ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind>,
            Ptr<ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind>,
            Ptr<ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind>,
        >,
    >
{
    #[inline]
    pub unsafe fn contains(
        &self,
        value: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        p2: integer_sequence_3<usize>,
    ) -> bool {
        value
            == *get_mut_0_4::<
                ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
                ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
                ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
            >(self.p().cast())
            || (value
                == *get_mut_1_4::<
                    ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
                    ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
                    ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
                >(self.p().cast())
                || value
                    == *get_mut_2_4::<
                        ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
                        ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
                        ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
                    >(self.p().cast()))
    }
}

impl AnyOfFloatBinopOpKind {
    #[inline]
    pub unsafe fn contains(&self, value: FloatBinopOpKind, p2: integer_sequence_4<usize>) -> bool {
        value
            == *get_mut_0_tuple_2::<FloatBinopOpKind, FloatBinopOpKind, FloatBinopOpKind, FloatBinopOpKind>(
                self.p().cast(),
            )
            || (value
                == *get_mut_1_tuple_2::<FloatBinopOpKind, FloatBinopOpKind, FloatBinopOpKind, FloatBinopOpKind>(
                    self.p().cast(),
                )
                || (value
                    == *get_mut_2_tuple_2::<FloatBinopOpKind, FloatBinopOpKind, FloatBinopOpKind, FloatBinopOpKind>(
                        self.p().cast(),
                    )
                    || value
                        == *get_mut_3_tuple_2::<FloatBinopOpKind, FloatBinopOpKind, FloatBinopOpKind, FloatBinopOpKind>(
                            self.p().cast(),
                        )))
    }
}

impl any_of<tuple_2<Ptr<FloatUnaryOpKind>, Ptr<FloatUnaryOpKind>>> {
    #[inline]
    pub unsafe fn contains(&self, value: FloatUnaryOpKind, p2: integer_sequence_2<usize>) -> bool {
        value == *get_mut_0_2::<FloatUnaryOpKind, FloatUnaryOpKind>(self.p().cast())
            || value == *get_mut_1_2::<FloatUnaryOpKind, FloatUnaryOpKind>(self.p().cast())
    }
}

impl any_of<tuple_2<Ptr<MemoryRepresentation>, Ptr<MemoryRepresentation>>> {
    #[inline]
    pub unsafe fn contains(&self, value: MemoryRepresentation, p2: integer_sequence_2<usize>) -> bool {
        eq_memory_representation(value, *get_mut_0_2::<MemoryRepresentation, MemoryRepresentation>(self.p().cast()))
            || eq_memory_representation(
                value,
                *get_mut_1_2::<MemoryRepresentation, MemoryRepresentation>(self.p().cast()),
            )
    }
}

impl any_of<tuple_2<Ptr<MemoryRepresentationEnum>, Ptr<MemoryRepresentationEnum>>> {
    #[inline]
    pub unsafe fn contains(&self, value: MemoryRepresentationEnum, p2: integer_sequence_2<usize>) -> bool {
        value == *get_mut_0_2::<MemoryRepresentationEnum, MemoryRepresentationEnum>(self.p().cast())
            || value == *get_mut_1_2::<MemoryRepresentationEnum, MemoryRepresentationEnum>(self.p().cast())
    }
}

impl any_of<tuple_2<Ptr<OverflowCheckedBinopOpKind>, Ptr<OverflowCheckedBinopOpKind>>> {
    #[inline]
    pub unsafe fn contains(&self, value: OverflowCheckedBinopOpKind, p2: integer_sequence_2<usize>) -> bool {
        value == *get_mut_0_2::<OverflowCheckedBinopOpKind, OverflowCheckedBinopOpKind>(self.p().cast())
            || value == *get_mut_1_2::<OverflowCheckedBinopOpKind, OverflowCheckedBinopOpKind>(self.p().cast())
    }
}

impl any_of<tuple_2<Ptr<RegisterRepresentation>, Ptr<RegisterRepresentation>>> {
    #[inline]
    pub unsafe fn contains(&self, value: RegisterRepresentation, p2: integer_sequence_2<usize>) -> bool {
        representations::eq(
            value.base,
            get_mut_0_2::<RegisterRepresentation, RegisterRepresentation>(self.p().cast()).base,
        ) || representations::eq(
            value.base,
            get_mut_1_2::<RegisterRepresentation, RegisterRepresentation>(self.p().cast()).base,
        )
    }
}

impl any_of<tuple<Ptr<ShiftOpKind>, Ptr<ShiftOpKind>, Ptr<ShiftOpKind>>> {
    #[inline]
    pub unsafe fn contains(&self, value: ShiftOpKind, p2: integer_sequence_3<usize>) -> bool {
        value == *get_mut_0_4::<ShiftOpKind, ShiftOpKind, ShiftOpKind>(self.p().cast())
            || (value == *get_mut_1_4::<ShiftOpKind, ShiftOpKind, ShiftOpKind>(self.p().cast())
                || value == *get_mut_2_4::<ShiftOpKind, ShiftOpKind, ShiftOpKind>(self.p().cast()))
    }
}

impl any_of<tuple_2<Ptr<ShiftOpKind>, Ptr<ShiftOpKind>>> {
    #[inline]
    pub unsafe fn contains(&self, value: ShiftOpKind, p2: integer_sequence_2<usize>) -> bool {
        value == *get_mut_0_2::<ShiftOpKind, ShiftOpKind>(self.p().cast())
            || value == *get_mut_1_2::<ShiftOpKind, ShiftOpKind>(self.p().cast())
    }
}

impl AnyOfCmpOp {
    #[inline]
    pub unsafe fn contains(&self, value: CmpOp, p2: integer_sequence_4<usize>) -> bool {
        value == *get_mut_0_tuple_2::<CmpOp, CmpOp, CmpOp, CmpOp>(self.p().cast())
            || (value == *get_mut_1_tuple_2::<CmpOp, CmpOp, CmpOp, CmpOp>(self.p().cast())
                || (value == *get_mut_2_tuple_2::<CmpOp, CmpOp, CmpOp, CmpOp>(self.p().cast())
                    || value == *get_mut_3_tuple_2::<CmpOp, CmpOp, CmpOp, CmpOp>(self.p().cast())))
    }
}

impl AnyOfWordBinopOpKind {
    #[inline]
    pub unsafe fn contains(&self, value: WordBinopOpKind, p2: integer_sequence_4<usize>) -> bool {
        value
            == *get_mut_0_tuple_2::<WordBinopOpKind, WordBinopOpKind, WordBinopOpKind, WordBinopOpKind>(self.p().cast())
            || (value
                == *get_mut_1_tuple_2::<WordBinopOpKind, WordBinopOpKind, WordBinopOpKind, WordBinopOpKind>(
                    self.p().cast(),
                )
                || (value
                    == *get_mut_2_tuple_2::<WordBinopOpKind, WordBinopOpKind, WordBinopOpKind, WordBinopOpKind>(
                        self.p().cast(),
                    )
                    || value
                        == *get_mut_3_tuple_2::<WordBinopOpKind, WordBinopOpKind, WordBinopOpKind, WordBinopOpKind>(
                            self.p().cast(),
                        )))
    }
}

impl any_of<tuple_2<Ptr<WordBinopOpKind>, Ptr<WordBinopOpKind>>> {
    #[inline]
    pub unsafe fn contains(&self, value: WordBinopOpKind, p2: integer_sequence_2<usize>) -> bool {
        value == *get_mut_0_2::<WordBinopOpKind, WordBinopOpKind>(self.p().cast())
            || value == *get_mut_1_2::<WordBinopOpKind, WordBinopOpKind>(self.p().cast())
    }
}

rt::forward!(any_of<tuple<Ptr<i32>, Ptr<i32>, Ptr<i32>>> as ContainsIsize<isize>: contains(&self, value: isize, p2: integer_sequence_3<usize>) -> bool = Self::contains);
rt::forward!(any_of<tuple<Ptr<InstanceType>, Ptr<InstanceType>, Ptr<InstanceType>>> as ContainsIsize<InstanceType>: contains(&self, value: InstanceType, p2: integer_sequence_3<usize>) -> bool = Self::contains);
rt::forward!(any_of<tuple_2<Ptr<SharedFunctionInfoInlineability>, Ptr<SharedFunctionInfoInlineability>>> as Contains<SharedFunctionInfoInlineability>: contains(&self, value: SharedFunctionInfoInlineability, p2: integer_sequence_2<usize>) -> bool = Self::contains);
rt::forward!(any_of<tuple<Ptr<ChangeOpKind>, Ptr<ChangeOpKind>, Ptr<ChangeOpKind>>> as ContainsIsize<ChangeOpKind>: contains(&self, value: ChangeOpKind, p2: integer_sequence_3<usize>) -> bool = Self::contains);
rt::forward!(any_of<tuple_2<Ptr<ChangeOpKind>, Ptr<ChangeOpKind>>> as Contains<ChangeOpKind>: contains(&self, value: ChangeOpKind, p2: integer_sequence_2<usize>) -> bool = Self::contains);
rt::forward!(AnyOfComparisonOpKind as ContainsComparisonOpKind<ComparisonOpKind>: contains(&self, value: ComparisonOpKind, p2: integer_sequence_4<usize>) -> bool = Self::contains);
rt::forward!(any_of<tuple_2<Ptr<ComparisonOpKind>, Ptr<ComparisonOpKind>>> as Contains<ComparisonOpKind>: contains(&self, value: ComparisonOpKind, p2: integer_sequence_2<usize>) -> bool = Self::contains);
rt::forward!(any_of<tuple_2<Ptr<ConstantOpKind>, Ptr<ConstantOpKind>>> as Contains<ConstantOpKind>: contains(&self, value: ConstantOpKind, p2: integer_sequence_2<usize>) -> bool = Self::contains);
rt::forward!(any_of<tuple<Ptr<ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind>, Ptr<ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind>, Ptr<ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind>>> as ContainsIsize<ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind>: contains(&self, value: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind, p2: integer_sequence_3<usize>) -> bool = Self::contains);
rt::forward!(AnyOfFloatBinopOpKind as ContainsComparisonOpKind<FloatBinopOpKind>: contains(&self, value: FloatBinopOpKind, p2: integer_sequence_4<usize>) -> bool = Self::contains);
rt::forward!(any_of<tuple_2<Ptr<FloatUnaryOpKind>, Ptr<FloatUnaryOpKind>>> as Contains<FloatUnaryOpKind>: contains(&self, value: FloatUnaryOpKind, p2: integer_sequence_2<usize>) -> bool = Self::contains);
rt::forward!(any_of<tuple_2<Ptr<MemoryRepresentation>, Ptr<MemoryRepresentation>>> as Contains<MemoryRepresentation>: contains(&self, value: MemoryRepresentation, p2: integer_sequence_2<usize>) -> bool = Self::contains);
rt::forward!(any_of<tuple_2<Ptr<MemoryRepresentationEnum>, Ptr<MemoryRepresentationEnum>>> as Contains<MemoryRepresentationEnum>: contains(&self, value: MemoryRepresentationEnum, p2: integer_sequence_2<usize>) -> bool = Self::contains);
rt::forward!(any_of<tuple_2<Ptr<OverflowCheckedBinopOpKind>, Ptr<OverflowCheckedBinopOpKind>>> as Contains<OverflowCheckedBinopOpKind>: contains(&self, value: OverflowCheckedBinopOpKind, p2: integer_sequence_2<usize>) -> bool = Self::contains);
rt::forward!(any_of<tuple_2<Ptr<RegisterRepresentation>, Ptr<RegisterRepresentation>>> as Contains<RegisterRepresentation>: contains(&self, value: RegisterRepresentation, p2: integer_sequence_2<usize>) -> bool = Self::contains);
rt::forward!(any_of<tuple<Ptr<ShiftOpKind>, Ptr<ShiftOpKind>, Ptr<ShiftOpKind>>> as ContainsIsize<ShiftOpKind>: contains(&self, value: ShiftOpKind, p2: integer_sequence_3<usize>) -> bool = Self::contains);
rt::forward!(any_of<tuple_2<Ptr<ShiftOpKind>, Ptr<ShiftOpKind>>> as Contains<ShiftOpKind>: contains(&self, value: ShiftOpKind, p2: integer_sequence_2<usize>) -> bool = Self::contains);
rt::forward!(AnyOfCmpOp as ContainsComparisonOpKind<CmpOp>: contains(&self, value: CmpOp, p2: integer_sequence_4<usize>) -> bool = Self::contains);
rt::forward!(AnyOfWordBinopOpKind as ContainsComparisonOpKind<WordBinopOpKind>: contains(&self, value: WordBinopOpKind, p2: integer_sequence_4<usize>) -> bool = Self::contains);
rt::forward!(any_of<tuple_2<Ptr<WordBinopOpKind>, Ptr<WordBinopOpKind>>> as Contains<WordBinopOpKind>: contains(&self, value: WordBinopOpKind, p2: integer_sequence_2<usize>) -> bool = Self::contains);

pub trait ContainsIsize<T>: Sized {
    unsafe fn contains(&self, value: T, p2: integer_sequence_3<usize>) -> bool;
}

pub trait Contains<Ts0>: Sized {
    unsafe fn contains(&self, value: Ts0, p2: integer_sequence_2<usize>) -> bool;
}

pub trait ContainsComparisonOpKind<Ts0>: Sized {
    unsafe fn contains(&self, value: Ts0, p2: integer_sequence_4<usize>) -> bool;
}

pub unsafe fn eq_4<T: Copy, Ts0: Copy>(value: T, options: any_of<tuple<Ptr<Ts0>, Ptr<Ts0>, Ptr<Ts0>>>) -> bool
where
    any_of<tuple<Ptr<Ts0>, Ptr<Ts0>, Ptr<Ts0>>>: ContainsIsize<T>,
{
    <any_of<tuple<Ptr<Ts0>, Ptr<Ts0>, Ptr<Ts0>>> as ContainsIsize<T>>::contains(
        &options,
        value,
        integer_sequence_3::<usize> { _empty: 0, _of: PhantomData },
    )
}

pub unsafe fn eq<T: Copy>(value: T, options: any_of<tuple_2<Ptr<T>, Ptr<T>>>) -> bool
where
    any_of<tuple_2<Ptr<T>, Ptr<T>>>: Contains<T>,
{
    <any_of<tuple_2<Ptr<T>, Ptr<T>>> as Contains<T>>::contains(
        &options,
        value,
        integer_sequence_2::<usize> { _empty: 0, _of: PhantomData },
    )
}

pub unsafe fn eq_2(value: ChangeOpKind, options: any_of<tuple_1<Ptr<ChangeOpKind>>>) -> bool {
    options.contains(value, integer_sequence_1 { _empty: 0 })
}

pub unsafe fn eq_3<T: Copy>(value: T, options: any_of<tuple_4<Ptr<T>, Ptr<T>, Ptr<T>, Ptr<T>>>) -> bool
where
    any_of<tuple_4<Ptr<T>, Ptr<T>, Ptr<T>, Ptr<T>>>: ContainsComparisonOpKind<T>,
{
    <any_of<tuple_4<Ptr<T>, Ptr<T>, Ptr<T>, Ptr<T>>> as ContainsComparisonOpKind<T>>::contains(
        &options,
        value,
        integer_sequence_4::<usize> { _empty: 0, _of: PhantomData },
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct all_of {
    pub base: tuple_2<Ptr<RegisterRepresentation>, Ptr<RegisterRepresentation>>,
}

rt::derives!(all_of, base: tuple_2<Ptr<RegisterRepresentation>, Ptr<RegisterRepresentation>>);

impl all_of {
    #[inline]
    pub unsafe fn new(args: Ptr<RegisterRepresentation>, args_2: Ptr<RegisterRepresentation>) -> Self {
        Self { base: tuple_2::new(args, args_2) }
    }

    #[inline]
    pub unsafe fn all_equal_to(&self, value: RegisterRepresentation, p2: integer_sequence_2<usize>) -> bool {
        representations::eq(
            value.base,
            get_mut_0_2::<RegisterRepresentation, RegisterRepresentation>(self.p().cast()).base,
        ) && representations::eq(
            value.base,
            get_mut_1_2::<RegisterRepresentation, RegisterRepresentation>(self.p().cast()).base,
        )
    }
}

pub unsafe fn eq_register_representation(values: all_of, target: RegisterRepresentation) -> bool {
    values.all_equal_to(target, integer_sequence_2::<usize> { _empty: 0, _of: PhantomData })
}

#[inline]
pub unsafe fn should_skip_optimization_step() -> bool { false }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultiSwitchIntegral<T, const MAX_VALUE: usize> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

impl MultiSwitchIntegral<bool, 2> {
    pub const MAX_VALUE: usize = 2;

    #[inline]
    pub unsafe fn encode(value: bool) -> usize {
        let v = value as usize;
        // DCHECK_LT(v, max_value);
        v
    }
}

impl MultiSwitchIntegral<ChangeOpKind, 16> {
    pub const MAX_VALUE: usize = 16;

    #[inline]
    pub unsafe fn encode(value: ChangeOpKind) -> usize {
        let v = value as usize;
        // DCHECK_LT(v, max_value);
        v
    }
}

impl MultiSwitchIntegral<ComparisonOpKind, 8> {
    pub const MAX_VALUE: usize = 8;

    #[inline]
    pub unsafe fn encode(value: ComparisonOpKind) -> usize {
        let v = value as usize;
        // DCHECK_LT(v, max_value);
        v
    }
}

impl MultiSwitchIntegral<ChangeOpAssumption, 4> {
    #[inline]
    pub unsafe fn encode(value: ChangeOpAssumption) -> usize {
        let v = value as usize;
        // DCHECK_LT(v, max_value);
        v
    }
}

impl MultiSwitchIntegral<TruncateJSPrimitiveToUntaggedOpUntaggedKind, 4> {
    #[inline]
    pub unsafe fn encode(value: TruncateJSPrimitiveToUntaggedOpUntaggedKind) -> usize {
        let v = value as usize;
        // DCHECK_LT(v, max_value);
        v
    }
}

rt::forward!(MultiSwitchIntegral<bool, 2> as Encode<bool>: encode(value: bool) -> usize = Self::encode);
rt::forward!(MultiSwitchIntegral<ChangeOpAssumption, 4> as Encode<ChangeOpAssumption>: encode(value: ChangeOpAssumption) -> usize = Self::encode);
rt::forward!(MultiSwitchIntegral<ChangeOpKind, 16> as Encode<ChangeOpKind>: encode(value: ChangeOpKind) -> usize = Self::encode);
rt::forward!(MultiSwitchIntegral<ComparisonOpKind, 8> as Encode<ComparisonOpKind>: encode(value: ComparisonOpKind) -> usize = Self::encode);
rt::forward!(MultiSwitchIntegral<TruncateJSPrimitiveToUntaggedOpUntaggedKind, 4> as Encode<TruncateJSPrimitiveToUntaggedOpUntaggedKind>: encode(value: TruncateJSPrimitiveToUntaggedOpUntaggedKind) -> usize = Self::encode);

pub trait Encode<T>: Sized {
    unsafe fn encode(rep: T) -> usize;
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
    let v = multi_encode::<_, T>(next);
    // DCHECK_LT(v, std::numeric_limits<uint64_t>::max() / MultiSwitch<Head>::max_value);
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
    let v = multi_encode_with_next::<_, _, T, N, U>(next, rest);
    // DCHECK_LT(v, std::numeric_limits<uint64_t>::max() / MultiSwitch<Head>::max_value);
    v.wrapping_mul(M).wrapping_add(<V as Encode<Head>>::encode(head))
}

#[inline]
pub unsafe fn multi_encode_with_next_bool(
    head: RegisterRepresentation,
    next: RegisterRepresentation,
    rest: bool,
    rest_2: ChangeOpAssumption,
) -> usize {
    let v = multi_encode_with_next_2::<
        _,
        _,
        _,
        MultiSwitchIntegral<ChangeOpAssumption, 4>,
        { MultiSwitchIntegral::<bool, 2>::MAX_VALUE },
        MultiSwitchIntegral<bool, 2>,
        { representations::MAX_VALUE },
        MultiSwitch<RegisterRepresentation>,
    >(next, rest, rest_2);
    // DCHECK_LT(v, std::numeric_limits<uint64_t>::max() / MultiSwitch<Head>::max_value);
    v.wrapping_mul(representations::MAX_VALUE).wrapping_add(MultiSwitch::<RegisterRepresentation>::encode(head))
}

#[inline]
pub unsafe fn multi_2<Ts0: Copy, Ts1: Copy, Ts2: Copy, T: Copy, const N: usize, U: Copy>(
    values: Ts0,
    values_2: Ts1,
    values_3: Ts2,
) -> usize
where
    T: Encode<Ts2>,
    MultiSwitch<Ts1>: Encode<Ts1>,
    U: Encode<Ts0>,
{
    multi_encode_with_next_2::<_, _, _, T, { representations::MAX_VALUE }, MultiSwitch<Ts1>, N, U>(
        values, values_2, values_3,
    )
}

#[inline]
pub unsafe fn multi<Ts0: Copy, Ts1: Copy, T: Copy, const N: usize, U: Copy>(values: Ts0, values_2: Ts1) -> usize
where
    T: Encode<Ts1>,
    U: Encode<Ts0>,
{
    multi_encode_with_next::<_, _, T, N, U>(values, values_2)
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
