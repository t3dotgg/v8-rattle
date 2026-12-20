// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/utils.h

use crate::lib::tuple::{
    get_mut_0_3, get_mut_0_4, get_mut_0_tuple_3, get_mut_1_3, get_mut_1_4, get_mut_1_tuple_3, get_mut_2_3,
    get_mut_2_tuple_2, get_mut_3_tuple_2, get_mut_tuple_ref_2, tuple, tuple_1, tuple_2_2, tuple_4,
};
use crate::lib::utility::{integer_sequence, integer_sequence_1, integer_sequence_2, integer_sequence_4};
use crate::src::compiler::turboshaft::representations;
use crate::src::compiler::turboshaft::loop_unrolling_reducer::CmpOp;
use crate::src::compiler::turboshaft::operations::{
    ChangeOpAssumption, ChangeOpKind, ComparisonOpKind, ConstantOpKind, ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
    OverflowCheckedBinopOpKind, ShiftOpKind, TruncateJSPrimitiveToUntaggedOpUntaggedKind, WordBinopOpKind,
};
use crate::src::compiler::turboshaft::representations::{
    MemoryRepresentation, MemoryRepresentationEnum, MultiSwitch, RegisterRepresentation, eq_memory_representation,
};
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::shared_function_info::SharedFunctionInfoInlineability;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct any_of<T> {
    pub base: T,
}

pub type AnyOfComparisonOpKind =
    any_of<tuple_4<*const ComparisonOpKind, *const ComparisonOpKind, *const ComparisonOpKind, *const ComparisonOpKind>>;

pub type AnyOfCmpOp = any_of<tuple_4<*const CmpOp, *const CmpOp, *const CmpOp, *const CmpOp>>;

pub type AnyOfWordBinopOpKind =
    any_of<tuple_4<*const WordBinopOpKind, *const WordBinopOpKind, *const WordBinopOpKind, *const WordBinopOpKind>>;

impl<Ts0: Copy> any_of<tuple<*const Ts0, *const Ts0, *const Ts0>> {
    #[inline]
    pub unsafe fn new(args: *const Ts0, args_2: *const Ts0, args_3: *const Ts0) -> Self {
        Self { base: tuple::<*const Ts0, *const Ts0, *const Ts0>::with_3_t(args, args_2, args_3) }
    }
}

impl<Ts0: Copy> any_of<tuple_2_2<*const Ts0, *const Ts0>> {
    #[inline]
    pub unsafe fn new(args: *const Ts0, args_2: *const Ts0) -> Self {
        Self { base: tuple_2_2::<*const Ts0, *const Ts0>::new(args, args_2) }
    }
}

impl any_of<tuple_1<*const ChangeOpKind>> {
    #[inline]
    pub unsafe fn new(args: *const ChangeOpKind) -> Self {
        Self { base: tuple_1::<*const ChangeOpKind>::from_copy(args) }
    }

    #[inline]
    pub unsafe fn contains(this: *mut Self, value: ChangeOpKind, p2: integer_sequence_1) -> bool {
        value == *get_mut_tuple_ref_2::<ChangeOpKind>(this as *mut tuple_1<*const ChangeOpKind>)
    }
}

impl<Ts0: Copy> any_of<tuple_4<*const Ts0, *const Ts0, *const Ts0, *const Ts0>> {
    #[inline]
    pub unsafe fn new(args: *const Ts0, args_2: *const Ts0, args_3: *const Ts0, args_4: *const Ts0) -> Self {
        Self { base: tuple_4::<*const Ts0, *const Ts0, *const Ts0, *const Ts0>::with_4_t(args, args_2, args_3, args_4) }
    }
}

impl any_of<tuple<*const i32, *const i32, *const i32>> {
    #[inline]
    pub unsafe fn contains(this: *mut Self, value: isize, p2: integer_sequence<usize>) -> bool {
        value
            == *get_mut_0_4::<*const i32, *const i32, *const i32>(
                this as *mut tuple<*const i32, *const i32, *const i32>,
            ) as isize
            || (value
                == *get_mut_1_4::<*const i32, *const i32, *const i32>(
                    this as *mut tuple<*const i32, *const i32, *const i32>,
                ) as isize
                || value
                    == *get_mut_2_3::<*const i32, *const i32, *const i32>(
                        this as *mut tuple<*const i32, *const i32, *const i32>,
                    ) as isize)
    }
}

impl any_of<tuple<*const InstanceType, *const InstanceType, *const InstanceType>> {
    #[inline]
    pub unsafe fn contains(this: *mut Self, value: InstanceType, p2: integer_sequence<usize>) -> bool {
        value
            == *get_mut_0_4::<*const InstanceType, *const InstanceType, *const InstanceType>(
                this as *mut tuple<*const InstanceType, *const InstanceType, *const InstanceType>,
            )
            || (value
                == *get_mut_1_4::<*const InstanceType, *const InstanceType, *const InstanceType>(
                    this as *mut tuple<*const InstanceType, *const InstanceType, *const InstanceType>,
                )
                || value
                    == *get_mut_2_3::<*const InstanceType, *const InstanceType, *const InstanceType>(
                        this as *mut tuple<*const InstanceType, *const InstanceType, *const InstanceType>,
                    ))
    }
}

impl any_of<tuple_2_2<*const SharedFunctionInfoInlineability, *const SharedFunctionInfoInlineability>> {
    #[inline]
    pub unsafe fn contains(
        this: *mut Self,
        value: SharedFunctionInfoInlineability,
        p2: integer_sequence_2<usize>,
    ) -> bool {
        value
            == *get_mut_0_3::<SharedFunctionInfoInlineability, SharedFunctionInfoInlineability>(
                this as *mut tuple_2_2<*const SharedFunctionInfoInlineability, *const SharedFunctionInfoInlineability>,
            )
            || value
                == *get_mut_1_3::<SharedFunctionInfoInlineability, SharedFunctionInfoInlineability>(
                    this as *mut tuple_2_2<
                        *const SharedFunctionInfoInlineability,
                        *const SharedFunctionInfoInlineability,
                    >,
                )
    }
}

impl any_of<tuple_2_2<*const ChangeOpKind, *const ChangeOpKind>> {
    #[inline]
    pub unsafe fn contains(this: *mut Self, value: ChangeOpKind, p2: integer_sequence_2<usize>) -> bool {
        value
            == *get_mut_0_3::<ChangeOpKind, ChangeOpKind>(
                this as *mut tuple_2_2<*const ChangeOpKind, *const ChangeOpKind>,
            )
            || value
                == *get_mut_1_3::<ChangeOpKind, ChangeOpKind>(
                    this as *mut tuple_2_2<*const ChangeOpKind, *const ChangeOpKind>,
                )
    }
}

impl AnyOfComparisonOpKind {
    #[inline]
    pub unsafe fn contains(this: *mut Self, value: ComparisonOpKind, p2: integer_sequence_4<usize>) -> bool {
        value
            == *get_mut_0_tuple_3::<
                *const ComparisonOpKind,
                *const ComparisonOpKind,
                *const ComparisonOpKind,
                *const ComparisonOpKind,
            >(
                this as *mut tuple_4<
                    *const ComparisonOpKind,
                    *const ComparisonOpKind,
                    *const ComparisonOpKind,
                    *const ComparisonOpKind,
                >,
            )
            || (value
                == *get_mut_1_tuple_3::<
                    *const ComparisonOpKind,
                    *const ComparisonOpKind,
                    *const ComparisonOpKind,
                    *const ComparisonOpKind,
                >(
                    this as *mut tuple_4<
                        *const ComparisonOpKind,
                        *const ComparisonOpKind,
                        *const ComparisonOpKind,
                        *const ComparisonOpKind,
                    >,
                )
                || (value
                    == *get_mut_2_tuple_2::<
                        *const ComparisonOpKind,
                        *const ComparisonOpKind,
                        *const ComparisonOpKind,
                        *const ComparisonOpKind,
                    >(
                        this as *mut tuple_4<
                            *const ComparisonOpKind,
                            *const ComparisonOpKind,
                            *const ComparisonOpKind,
                            *const ComparisonOpKind,
                        >,
                    )
                    || value
                        == *get_mut_3_tuple_2::<
                            *const ComparisonOpKind,
                            *const ComparisonOpKind,
                            *const ComparisonOpKind,
                            *const ComparisonOpKind,
                        >(
                            this as *mut tuple_4<
                                *const ComparisonOpKind,
                                *const ComparisonOpKind,
                                *const ComparisonOpKind,
                                *const ComparisonOpKind,
                            >,
                        )))
    }
}

impl any_of<tuple_2_2<*const ComparisonOpKind, *const ComparisonOpKind>> {
    #[inline]
    pub unsafe fn contains(this: *mut Self, value: ComparisonOpKind, p2: integer_sequence_2<usize>) -> bool {
        value
            == *get_mut_0_3::<ComparisonOpKind, ComparisonOpKind>(
                this as *mut tuple_2_2<*const ComparisonOpKind, *const ComparisonOpKind>,
            )
            || value
                == *get_mut_1_3::<ComparisonOpKind, ComparisonOpKind>(
                    this as *mut tuple_2_2<*const ComparisonOpKind, *const ComparisonOpKind>,
                )
    }
}

impl any_of<tuple_2_2<*const ConstantOpKind, *const ConstantOpKind>> {
    #[inline]
    pub unsafe fn contains(this: *mut Self, value: ConstantOpKind, p2: integer_sequence_2<usize>) -> bool {
        value
            == *get_mut_0_3::<ConstantOpKind, ConstantOpKind>(
                this as *mut tuple_2_2<*const ConstantOpKind, *const ConstantOpKind>,
            )
            || value
                == *get_mut_1_3::<ConstantOpKind, ConstantOpKind>(
                    this as *mut tuple_2_2<*const ConstantOpKind, *const ConstantOpKind>,
                )
    }
}

impl
    any_of<
        tuple<
            *const ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
            *const ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
            *const ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        >,
    >
{
    #[inline]
    pub unsafe fn contains(
        this: *mut Self,
        value: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        p2: integer_sequence<usize>,
    ) -> bool {
        value
            == *get_mut_0_4::<
                *const ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
                *const ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
                *const ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
            >(
                this as *mut tuple<
                    *const ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
                    *const ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
                    *const ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
                >,
            )
            || (value
                == *get_mut_1_4::<
                    *const ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
                    *const ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
                    *const ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
                >(
                    this as *mut tuple<
                        *const ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
                        *const ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
                        *const ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
                    >,
                )
                || value
                    == *get_mut_2_3::<
                        *const ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
                        *const ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
                        *const ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
                    >(
                        this as *mut tuple<
                            *const ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
                            *const ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
                            *const ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
                        >,
                    ))
    }
}

impl any_of<tuple_2_2<*const MemoryRepresentation, *const MemoryRepresentation>> {
    #[inline]
    pub unsafe fn contains(this: *mut Self, value: MemoryRepresentation, p2: integer_sequence_2<usize>) -> bool {
        eq_memory_representation(
            value,
            *get_mut_0_3::<MemoryRepresentation, MemoryRepresentation>(
                this as *mut tuple_2_2<*const MemoryRepresentation, *const MemoryRepresentation>,
            ),
        ) || eq_memory_representation(
            value,
            *get_mut_1_3::<MemoryRepresentation, MemoryRepresentation>(
                this as *mut tuple_2_2<*const MemoryRepresentation, *const MemoryRepresentation>,
            ),
        )
    }
}

impl any_of<tuple_2_2<*const MemoryRepresentationEnum, *const MemoryRepresentationEnum>> {
    #[inline]
    pub unsafe fn contains(this: *mut Self, value: MemoryRepresentationEnum, p2: integer_sequence_2<usize>) -> bool {
        value
            == *get_mut_0_3::<MemoryRepresentationEnum, MemoryRepresentationEnum>(
                this as *mut tuple_2_2<*const MemoryRepresentationEnum, *const MemoryRepresentationEnum>,
            )
            || value
                == *get_mut_1_3::<MemoryRepresentationEnum, MemoryRepresentationEnum>(
                    this as *mut tuple_2_2<*const MemoryRepresentationEnum, *const MemoryRepresentationEnum>,
                )
    }
}

impl any_of<tuple_2_2<*const OverflowCheckedBinopOpKind, *const OverflowCheckedBinopOpKind>> {
    #[inline]
    pub unsafe fn contains(this: *mut Self, value: OverflowCheckedBinopOpKind, p2: integer_sequence_2<usize>) -> bool {
        value
            == *get_mut_0_3::<OverflowCheckedBinopOpKind, OverflowCheckedBinopOpKind>(
                this as *mut tuple_2_2<*const OverflowCheckedBinopOpKind, *const OverflowCheckedBinopOpKind>,
            )
            || value
                == *get_mut_1_3::<OverflowCheckedBinopOpKind, OverflowCheckedBinopOpKind>(
                    this as *mut tuple_2_2<*const OverflowCheckedBinopOpKind, *const OverflowCheckedBinopOpKind>,
                )
    }
}

impl any_of<tuple_2_2<*const RegisterRepresentation, *const RegisterRepresentation>> {
    #[inline]
    pub unsafe fn contains(this: *mut Self, value: RegisterRepresentation, p2: integer_sequence_2<usize>) -> bool {
        representations::eq(
            value.base,
            (*get_mut_0_3::<RegisterRepresentation, RegisterRepresentation>(
                this as *mut tuple_2_2<*const RegisterRepresentation, *const RegisterRepresentation>,
            ))
            .base,
        ) || representations::eq(
            value.base,
            (*get_mut_1_3::<RegisterRepresentation, RegisterRepresentation>(
                this as *mut tuple_2_2<*const RegisterRepresentation, *const RegisterRepresentation>,
            ))
            .base,
        )
    }
}

impl any_of<tuple<*const ShiftOpKind, *const ShiftOpKind, *const ShiftOpKind>> {
    #[inline]
    pub unsafe fn contains(this: *mut Self, value: ShiftOpKind, p2: integer_sequence<usize>) -> bool {
        value
            == *get_mut_0_4::<*const ShiftOpKind, *const ShiftOpKind, *const ShiftOpKind>(
                this as *mut tuple<*const ShiftOpKind, *const ShiftOpKind, *const ShiftOpKind>,
            )
            || (value
                == *get_mut_1_4::<*const ShiftOpKind, *const ShiftOpKind, *const ShiftOpKind>(
                    this as *mut tuple<*const ShiftOpKind, *const ShiftOpKind, *const ShiftOpKind>,
                )
                || value
                    == *get_mut_2_3::<*const ShiftOpKind, *const ShiftOpKind, *const ShiftOpKind>(
                        this as *mut tuple<*const ShiftOpKind, *const ShiftOpKind, *const ShiftOpKind>,
                    ))
    }
}

impl any_of<tuple_2_2<*const ShiftOpKind, *const ShiftOpKind>> {
    #[inline]
    pub unsafe fn contains(this: *mut Self, value: ShiftOpKind, p2: integer_sequence_2<usize>) -> bool {
        value
            == *get_mut_0_3::<ShiftOpKind, ShiftOpKind>(this as *mut tuple_2_2<*const ShiftOpKind, *const ShiftOpKind>)
            || value
                == *get_mut_1_3::<ShiftOpKind, ShiftOpKind>(
                    this as *mut tuple_2_2<*const ShiftOpKind, *const ShiftOpKind>,
                )
    }
}

impl AnyOfCmpOp {
    #[inline]
    pub unsafe fn contains(this: *mut Self, value: CmpOp, p2: integer_sequence_4<usize>) -> bool {
        value
            == *get_mut_0_tuple_3::<*const CmpOp, *const CmpOp, *const CmpOp, *const CmpOp>(
                this as *mut tuple_4<*const CmpOp, *const CmpOp, *const CmpOp, *const CmpOp>,
            )
            || (value
                == *get_mut_1_tuple_3::<*const CmpOp, *const CmpOp, *const CmpOp, *const CmpOp>(
                    this as *mut tuple_4<*const CmpOp, *const CmpOp, *const CmpOp, *const CmpOp>,
                )
                || (value
                    == *get_mut_2_tuple_2::<*const CmpOp, *const CmpOp, *const CmpOp, *const CmpOp>(
                        this as *mut tuple_4<*const CmpOp, *const CmpOp, *const CmpOp, *const CmpOp>,
                    )
                    || value
                        == *get_mut_3_tuple_2::<*const CmpOp, *const CmpOp, *const CmpOp, *const CmpOp>(
                            this as *mut tuple_4<*const CmpOp, *const CmpOp, *const CmpOp, *const CmpOp>,
                        )))
    }
}

impl AnyOfWordBinopOpKind {
    #[inline]
    pub unsafe fn contains(this: *mut Self, value: WordBinopOpKind, p2: integer_sequence_4<usize>) -> bool {
        value
            == *get_mut_0_tuple_3::<
                *const WordBinopOpKind,
                *const WordBinopOpKind,
                *const WordBinopOpKind,
                *const WordBinopOpKind,
            >(
                this as *mut tuple_4<
                    *const WordBinopOpKind,
                    *const WordBinopOpKind,
                    *const WordBinopOpKind,
                    *const WordBinopOpKind,
                >,
            )
            || (value
                == *get_mut_1_tuple_3::<
                    *const WordBinopOpKind,
                    *const WordBinopOpKind,
                    *const WordBinopOpKind,
                    *const WordBinopOpKind,
                >(
                    this as *mut tuple_4<
                        *const WordBinopOpKind,
                        *const WordBinopOpKind,
                        *const WordBinopOpKind,
                        *const WordBinopOpKind,
                    >,
                )
                || (value
                    == *get_mut_2_tuple_2::<
                        *const WordBinopOpKind,
                        *const WordBinopOpKind,
                        *const WordBinopOpKind,
                        *const WordBinopOpKind,
                    >(
                        this as *mut tuple_4<
                            *const WordBinopOpKind,
                            *const WordBinopOpKind,
                            *const WordBinopOpKind,
                            *const WordBinopOpKind,
                        >,
                    )
                    || value
                        == *get_mut_3_tuple_2::<
                            *const WordBinopOpKind,
                            *const WordBinopOpKind,
                            *const WordBinopOpKind,
                            *const WordBinopOpKind,
                        >(
                            this as *mut tuple_4<
                                *const WordBinopOpKind,
                                *const WordBinopOpKind,
                                *const WordBinopOpKind,
                                *const WordBinopOpKind,
                            >,
                        )))
    }
}

impl any_of<tuple_2_2<*const WordBinopOpKind, *const WordBinopOpKind>> {
    #[inline]
    pub unsafe fn contains(this: *mut Self, value: WordBinopOpKind, p2: integer_sequence_2<usize>) -> bool {
        value
            == *get_mut_0_3::<WordBinopOpKind, WordBinopOpKind>(
                this as *mut tuple_2_2<*const WordBinopOpKind, *const WordBinopOpKind>,
            )
            || value
                == *get_mut_1_3::<WordBinopOpKind, WordBinopOpKind>(
                    this as *mut tuple_2_2<*const WordBinopOpKind, *const WordBinopOpKind>,
                )
    }
}

rt::forward!(any_of<tuple<*const i32, *const i32, *const i32>> as ContainsIsize<isize>: contains(this: *mut Self, value: isize, p2: integer_sequence<usize>) -> bool = any_of::<tuple<*const i32, *const i32, *const i32>>::contains);
rt::forward!(any_of<tuple<*const InstanceType, *const InstanceType, *const InstanceType>> as ContainsIsize<InstanceType>: contains(this: *mut Self, value: InstanceType, p2: integer_sequence<usize>) -> bool = any_of::<tuple<*const InstanceType, *const InstanceType, *const InstanceType>>::contains);
rt::forward!(any_of<tuple_2_2<*const SharedFunctionInfoInlineability, *const SharedFunctionInfoInlineability>> as Contains<SharedFunctionInfoInlineability>: contains(this: *mut Self, value: SharedFunctionInfoInlineability, p2: integer_sequence_2<usize>) -> bool = any_of::<tuple_2_2<*const SharedFunctionInfoInlineability, *const SharedFunctionInfoInlineability>>::contains);
rt::forward!(any_of<tuple_2_2<*const ChangeOpKind, *const ChangeOpKind>> as Contains<ChangeOpKind>: contains(this: *mut Self, value: ChangeOpKind, p2: integer_sequence_2<usize>) -> bool = any_of::<tuple_2_2<*const ChangeOpKind, *const ChangeOpKind>>::contains);
rt::forward!(AnyOfComparisonOpKind as ContainsComparisonOpKind<ComparisonOpKind>: contains(this: *mut Self, value: ComparisonOpKind, p2: integer_sequence_4<usize>) -> bool = Self::contains);
rt::forward!(any_of<tuple_2_2<*const ComparisonOpKind, *const ComparisonOpKind>> as Contains<ComparisonOpKind>: contains(this: *mut Self, value: ComparisonOpKind, p2: integer_sequence_2<usize>) -> bool = any_of::<tuple_2_2<*const ComparisonOpKind, *const ComparisonOpKind>>::contains);
rt::forward!(any_of<tuple_2_2<*const ConstantOpKind, *const ConstantOpKind>> as Contains<ConstantOpKind>: contains(this: *mut Self, value: ConstantOpKind, p2: integer_sequence_2<usize>) -> bool = any_of::<tuple_2_2<*const ConstantOpKind, *const ConstantOpKind>>::contains);
rt::forward!(any_of<tuple<*const ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind, *const ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind, *const ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind>> as ContainsIsize<ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind>: contains(this: *mut Self, value: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind, p2: integer_sequence<usize>) -> bool = any_of::<tuple<*const ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind, *const ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind, *const ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind>>::contains);
rt::forward!(any_of<tuple_2_2<*const MemoryRepresentation, *const MemoryRepresentation>> as Contains<MemoryRepresentation>: contains(this: *mut Self, value: MemoryRepresentation, p2: integer_sequence_2<usize>) -> bool = any_of::<tuple_2_2<*const MemoryRepresentation, *const MemoryRepresentation>>::contains);
rt::forward!(any_of<tuple_2_2<*const MemoryRepresentationEnum, *const MemoryRepresentationEnum>> as Contains<MemoryRepresentationEnum>: contains(this: *mut Self, value: MemoryRepresentationEnum, p2: integer_sequence_2<usize>) -> bool = any_of::<tuple_2_2<*const MemoryRepresentationEnum, *const MemoryRepresentationEnum>>::contains);
rt::forward!(any_of<tuple_2_2<*const OverflowCheckedBinopOpKind, *const OverflowCheckedBinopOpKind>> as Contains<OverflowCheckedBinopOpKind>: contains(this: *mut Self, value: OverflowCheckedBinopOpKind, p2: integer_sequence_2<usize>) -> bool = any_of::<tuple_2_2<*const OverflowCheckedBinopOpKind, *const OverflowCheckedBinopOpKind>>::contains);
rt::forward!(any_of<tuple_2_2<*const RegisterRepresentation, *const RegisterRepresentation>> as Contains<RegisterRepresentation>: contains(this: *mut Self, value: RegisterRepresentation, p2: integer_sequence_2<usize>) -> bool = any_of::<tuple_2_2<*const RegisterRepresentation, *const RegisterRepresentation>>::contains);
rt::forward!(any_of<tuple<*const ShiftOpKind, *const ShiftOpKind, *const ShiftOpKind>> as ContainsIsize<ShiftOpKind>: contains(this: *mut Self, value: ShiftOpKind, p2: integer_sequence<usize>) -> bool = any_of::<tuple<*const ShiftOpKind, *const ShiftOpKind, *const ShiftOpKind>>::contains);
rt::forward!(any_of<tuple_2_2<*const ShiftOpKind, *const ShiftOpKind>> as Contains<ShiftOpKind>: contains(this: *mut Self, value: ShiftOpKind, p2: integer_sequence_2<usize>) -> bool = any_of::<tuple_2_2<*const ShiftOpKind, *const ShiftOpKind>>::contains);
rt::forward!(AnyOfCmpOp as ContainsComparisonOpKind<CmpOp>: contains(this: *mut Self, value: CmpOp, p2: integer_sequence_4<usize>) -> bool = Self::contains);
rt::forward!(AnyOfWordBinopOpKind as ContainsComparisonOpKind<WordBinopOpKind>: contains(this: *mut Self, value: WordBinopOpKind, p2: integer_sequence_4<usize>) -> bool = Self::contains);
rt::forward!(any_of<tuple_2_2<*const WordBinopOpKind, *const WordBinopOpKind>> as Contains<WordBinopOpKind>: contains(this: *mut Self, value: WordBinopOpKind, p2: integer_sequence_2<usize>) -> bool = any_of::<tuple_2_2<*const WordBinopOpKind, *const WordBinopOpKind>>::contains);

pub trait ContainsIsize<T>: Sized {
    unsafe fn contains(this: *mut Self, value: T, p2: integer_sequence<usize>) -> bool;
}

pub trait Contains<Ts0>: Sized {
    unsafe fn contains(this: *mut Self, value: Ts0, p2: integer_sequence_2<usize>) -> bool;
}

pub trait ContainsComparisonOpKind<Ts0>: Sized {
    unsafe fn contains(this: *mut Self, value: Ts0, p2: integer_sequence_4<usize>) -> bool;
}

pub unsafe fn eq_4<T: Copy, Ts0: Copy>(value: T, mut options: any_of<tuple<*const Ts0, *const Ts0, *const Ts0>>) -> bool
where
    any_of<tuple<*const Ts0, *const Ts0, *const Ts0>>: ContainsIsize<T>,
{
    <any_of<tuple<*const Ts0, *const Ts0, *const Ts0>> as ContainsIsize<T>>::contains(
        &raw mut options,
        value,
        integer_sequence::<usize> { _empty: 0, _of: std::marker::PhantomData },
    )
}

pub unsafe fn eq<T: Copy>(value: T, mut options: any_of<tuple_2_2<*const T, *const T>>) -> bool
where
    any_of<tuple_2_2<*const T, *const T>>: Contains<T>,
{
    <any_of<tuple_2_2<*const T, *const T>> as Contains<T>>::contains(
        &raw mut options,
        value,
        integer_sequence_2::<usize> { _empty: 0, _of: std::marker::PhantomData },
    )
}

pub unsafe fn eq_2(value: ChangeOpKind, mut options: any_of<tuple_1<*const ChangeOpKind>>) -> bool {
    any_of::<tuple_1<*const ChangeOpKind>>::contains(&raw mut options, value, integer_sequence_1 { _empty: 0 })
}

pub unsafe fn eq_3<T: Copy>(value: T, mut options: any_of<tuple_4<*const T, *const T, *const T, *const T>>) -> bool
where
    any_of<tuple_4<*const T, *const T, *const T, *const T>>: ContainsComparisonOpKind<T>,
{
    <any_of<tuple_4<*const T, *const T, *const T, *const T>> as ContainsComparisonOpKind<T>>::contains(
        &raw mut options,
        value,
        integer_sequence_4::<usize> { _empty: 0, _of: std::marker::PhantomData },
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct all_of {
    pub base: tuple_2_2<*const RegisterRepresentation, *const RegisterRepresentation>,
}

impl all_of {
    #[inline]
    pub unsafe fn new(args: *const RegisterRepresentation, args_2: *const RegisterRepresentation) -> Self {
        Self { base: tuple_2_2::<*const RegisterRepresentation, *const RegisterRepresentation>::new(args, args_2) }
    }

    #[inline]
    pub unsafe fn all_equal_to(this: *mut Self, value: RegisterRepresentation, p2: integer_sequence_2<usize>) -> bool {
        representations::eq(
            value.base,
            (*get_mut_0_3::<RegisterRepresentation, RegisterRepresentation>(
                this as *mut tuple_2_2<*const RegisterRepresentation, *const RegisterRepresentation>,
            ))
            .base,
        ) && representations::eq(
            value.base,
            (*get_mut_1_3::<RegisterRepresentation, RegisterRepresentation>(
                this as *mut tuple_2_2<*const RegisterRepresentation, *const RegisterRepresentation>,
            ))
            .base,
        )
    }
}

pub unsafe fn eq_register_representation(mut values: all_of, target: RegisterRepresentation) -> bool {
    all_of::all_equal_to(
        &raw mut values,
        target,
        integer_sequence_2::<usize> { _empty: 0, _of: std::marker::PhantomData },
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

rt::forward!(MultiSwitchIntegral<bool, 2> as Encode<bool>: encode(value: bool) -> usize = MultiSwitchIntegral::<bool, 2>::encode);
rt::forward!(MultiSwitchIntegral<ChangeOpAssumption, 4> as Encode<ChangeOpAssumption>: encode(value: ChangeOpAssumption) -> usize = MultiSwitchIntegral::<ChangeOpAssumption, 4>::encode);
rt::forward!(MultiSwitchIntegral<ChangeOpKind, 16> as Encode<ChangeOpKind>: encode(value: ChangeOpKind) -> usize = MultiSwitchIntegral::<ChangeOpKind, 16>::encode);
rt::forward!(MultiSwitchIntegral<ComparisonOpKind, 8> as Encode<ComparisonOpKind>: encode(value: ComparisonOpKind) -> usize = MultiSwitchIntegral::<ComparisonOpKind, 8>::encode);
rt::forward!(MultiSwitchIntegral<TruncateJSPrimitiveToUntaggedOpUntaggedKind, 4> as Encode<TruncateJSPrimitiveToUntaggedOpUntaggedKind>: encode(value: TruncateJSPrimitiveToUntaggedOpUntaggedKind) -> usize = MultiSwitchIntegral::<TruncateJSPrimitiveToUntaggedOpUntaggedKind, 4>::encode);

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
    rest_2: ChangeOpAssumption,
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
    >(next, rest, rest_2);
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
    multi_encode_with_next_2::<Ts0, Ts1, Ts2, T, { representations::MAX_VALUE }, MultiSwitch<Ts1>, N, U>(
        values, values_2, values_3,
    )
}

#[inline]
pub unsafe fn multi<Ts0: Copy, Ts1: Copy, T: Copy, const N: usize, U: Copy>(values: Ts0, values_2: Ts1) -> usize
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
