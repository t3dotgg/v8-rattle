//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__tuple/ignore.h, third_party/libc++/src/include/tuple
// What libv8.so has in another form than lib/tuple.rs, or alone.

use super::*;
use crate::lib::optional::OptionalI32List;
use crate::lib::type_traits::CallWithInner;
#[cfg(feature = "v8")]
use crate::src::codegen::source_position::SourcePosition;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::InstructionOperand;
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::NativeContextRef;
#[cfg(feature = "v8")]
use crate::src::compiler::node::{Control, Effect};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::deopt_data::FrameStateData;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::Any;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::AtomicWord32PairOpKind;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::representations::MemoryRepresentationEnum;
#[cfg(feature = "v8")]
use crate::src::flags::flags_impl;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{
    CheckDerivedConstructResult, ThrowIfNotCallable, ThrowIfNotSuperConstructor, ThrowReferenceErrorIfTdzHole,
    ThrowSuperAlreadyCalledIfNotTdzHole, ThrowSuperNotCalledIfTdzHole,
};
#[cfg(feature = "v8")]
use crate::src::objects::abstract_code::AbstractCode;
#[cfg(feature = "v8")]
use crate::src::objects::shared_function_info::SharedFunctionInfoInlineability;
#[cfg(feature = "v8")]
use crate::src::wasm::struct_types;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleLeafFnRef<const IP: usize> {
    pub __value: *mut Option<unsafe extern "C" fn()>,
}

impl<const IP: usize> TupleLeafFnRef<IP> {
    #[inline]
    pub unsafe fn with_t(__t: *mut Option<unsafe extern "C" fn()>) -> Self { Self { __value: __t } }

    #[inline]
    pub unsafe fn get_mut_2(this: *mut Self) -> *mut Option<unsafe extern "C" fn()> { (*this).__value }
}

pub type TupleImplModuleTypeIndexCheckForNull = __tuple_impl_4<
    *const struct_types::StructType,
    ModuleTypeIndex,
    i32,
    CheckForNull,
    optional<u8>,
    WriteBarrierKind,
    StructSetOpKind,
>;

pub type TupleImplModuleTypeIndexBool =
    TupleImplUsize_3<*const struct_types::StructType, ModuleTypeIndex, i32, bool, CheckForNull, optional<u8>>;

pub type TupleImplStructType = TupleImplUsize_3<
    AtomicRMWOpBinOp,
    *const struct_types::StructType,
    ModuleTypeIndex,
    i32,
    CheckForNull,
    AtomicMemoryOrder,
>;

pub type TupleImplBoolArrayType = TupleImplUsize_2<*const struct_types::ArrayType, bool, optional<u8>, SharedFlag>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl<_Tp0, _Tp1, T, U> {
    pub base___tuple_leaf: T,
    pub base___tuple_leaf_: U,
    pub _of: std::marker::PhantomData<(_Tp0, _Tp1)>,
}

pub type TupleImplBigIntMove =
    __tuple_impl<*mut bool, *mut V<BigInt>, __tuple_leaf<0, *mut bool>, __tuple_leaf<1, *mut V<BigInt>>>;

pub type TupleImplBooleanMove =
    __tuple_impl<*mut bool, *mut V<Boolean>, __tuple_leaf<0, *mut bool>, __tuple_leaf<1, *mut V<Boolean>>>;

pub type TupleImplHeapObjectVMove =
    __tuple_impl<*mut bool, *mut V<HeapObject>, __tuple_leaf<0, *mut bool>, __tuple_leaf<1, *mut V<HeapObject>>>;

pub type TupleImplInternalizedStringMove = __tuple_impl<
    *mut bool,
    *mut V<InternalizedString>,
    __tuple_leaf<0, *mut bool>,
    __tuple_leaf<1, *mut V<InternalizedString>>,
>;

pub type TupleImplMapMove =
    __tuple_impl<*mut bool, *mut V<Map>, __tuple_leaf<0, *mut bool>, __tuple_leaf<1, *mut V<Map>>>;

pub type TupleImplObjectVUsize =
    __tuple_impl<*mut bool, *mut V<Object>, __tuple_leaf<0, *mut bool>, __tuple_leaf<1, *mut V<Object>>>;

pub type TupleImplSmiVV =
    __tuple_impl<*mut bool, *mut V<Smi>, __tuple_leaf<0, *mut bool>, __tuple_leaf<1, *mut V<Smi>>>;

pub type TupleImplStringMove =
    __tuple_impl<*mut bool, *mut V<String>, __tuple_leaf<0, *mut bool>, __tuple_leaf<1, *mut V<String>>>;

pub type TupleImplFixedArrayMove = __tuple_impl<
    *mut bool,
    *mut V<Union<FixedArray, FixedDoubleArray>>,
    __tuple_leaf<0, *mut bool>,
    TupleLeafFixedArrayMove,
>;

pub type TupleImplHeapNumberMove =
    __tuple_impl<*mut bool, *mut V<Union<HeapNumber, Undefined>>, __tuple_leaf<0, *mut bool>, TupleLeafHeapNumberMove>;

pub type TupleImplSmiMove =
    __tuple_impl<*mut bool, *mut V<Union3<Smi, HeapNumber, Undefined>>, __tuple_leaf<0, *mut bool>, TupleLeafSmiMove>;

pub type TupleImplNumberMove =
    __tuple_impl<*mut bool, *mut V<Number>, __tuple_leaf<0, *mut bool>, __tuple_leaf<1, *mut V<Number>>>;

pub type TupleImplWasmFuncRefMove =
    __tuple_impl<*mut bool, *mut V<WasmFuncRef>, __tuple_leaf<0, *mut bool>, __tuple_leaf<1, *mut V<WasmFuncRef>>>;

pub type TupleImplFloat64Move = __tuple_impl<
    *mut bool,
    *mut V<index::Float64>,
    __tuple_leaf<0, *mut bool>,
    __tuple_leaf<1, *mut V<index::Float64>>,
>;

pub type TupleImplWord32MoveUsize =
    __tuple_impl<*mut bool, *mut V<Word32>, __tuple_leaf<0, *mut bool>, __tuple_leaf<1, *mut V<Word32>>>;

pub type TupleImplWord64Move =
    __tuple_impl<*mut bool, *mut V<Word64>, __tuple_leaf<0, *mut bool>, __tuple_leaf<1, *mut V<Word64>>>;

pub type TupleImplCanonicalEquality = __tuple_impl<
    rt::MemberFn,
    *const CanonicalEquality,
    __tuple_leaf<0, rt::MemberFn>,
    __tuple_leaf<1, *const CanonicalEquality>,
>;

pub type TupleImplBoolBool = __tuple_impl<bool, bool, __tuple_leaf<0, bool>, __tuple_leaf<1, bool>>;

pub type TupleImplDeoptimizeParameters = __tuple_impl<
    bool,
    *const DeoptimizeParameters,
    __tuple_leaf<0, bool>,
    __tuple_leaf<1, *const DeoptimizeParameters>,
>;

pub type TupleImplTrapIdBool = __tuple_impl<bool, TrapId, __tuple_leaf<0, bool>, __tuple_leaf<1, i32>>;

pub type TupleImplFrameStateData =
    __tuple_impl<bool, FrameStateData, __tuple_leaf<0, bool>, __tuple_leaf<1, FrameStateData>>;

pub type TupleImplBigInt = __tuple_impl<bool, V<BigInt>, __tuple_leaf<0, bool>, __tuple_leaf<1, V<BigInt>>>;

pub type TupleImplBoolean = __tuple_impl<bool, V<Boolean>, __tuple_leaf<0, bool>, __tuple_leaf<1, V<Boolean>>>;

pub type TupleImplHeapObjectV =
    __tuple_impl<bool, V<HeapObject>, __tuple_leaf<0, bool>, __tuple_leaf<1, V<HeapObject>>>;

pub type TupleImplInternalizedString =
    __tuple_impl<bool, V<InternalizedString>, __tuple_leaf<0, bool>, __tuple_leaf<1, V<InternalizedString>>>;

pub type TupleImplMapV = __tuple_impl<bool, V<Map>, __tuple_leaf<0, bool>, __tuple_leaf<1, V<Map>>>;

pub type TupleImplObjectVUsize_2 = __tuple_impl<bool, V<Object>, __tuple_leaf<0, bool>, __tuple_leaf<1, V<Object>>>;

pub type TupleImplSmiV = __tuple_impl<bool, V<Smi>, __tuple_leaf<0, bool>, __tuple_leaf<1, V<Smi>>>;

pub type TupleImplString = __tuple_impl<bool, V<String>, __tuple_leaf<0, bool>, __tuple_leaf<1, V<String>>>;

pub type TupleImplFixedArray =
    __tuple_impl<bool, V<Union<FixedArray, FixedDoubleArray>>, __tuple_leaf<0, bool>, TupleLeafFixedArray1>;

pub type TupleImplHeapNumber =
    __tuple_impl<bool, V<Union<HeapNumber, Undefined>>, __tuple_leaf<0, bool>, TupleLeafHeapNumber1>;

pub type TupleImplSmi =
    __tuple_impl<bool, V<Union3<Smi, HeapNumber, Undefined>>, __tuple_leaf<0, bool>, TupleLeafSmiV1>;

pub type TupleImplNumber = __tuple_impl<bool, V<Number>, __tuple_leaf<0, bool>, __tuple_leaf<1, V<Number>>>;

pub type TupleImplWasmFuncRef =
    __tuple_impl<bool, V<WasmFuncRef>, __tuple_leaf<0, bool>, __tuple_leaf<1, V<WasmFuncRef>>>;

pub type TupleImplFloat64 =
    __tuple_impl<bool, V<index::Float64>, __tuple_leaf<0, bool>, __tuple_leaf<1, V<index::Float64>>>;

pub type TupleImplWord32VBoolUsize = __tuple_impl<bool, V<Word32>, __tuple_leaf<0, bool>, __tuple_leaf<1, V<Word32>>>;

pub type TupleImplWord64VBool = __tuple_impl<bool, V<Word64>, __tuple_leaf<0, bool>, __tuple_leaf<1, V<Word64>>>;

pub type TupleImplI8_2 = __tuple_impl<i8, i8, __tuple_leaf<0, i8>, __tuple_leaf<1, i8>>;

pub type TupleImplI32Str = __tuple_impl<*const i8, i32, __tuple_leaf<0, *const i8>, __tuple_leaf<1, i32>>;

pub type TupleImplU8ElementOfImplCorpusType =
    __tuple_impl<*const ElementOfImplCorpusType, *const u8, __tuple_leaf<0, *const usize>, __tuple_leaf<1, *const u8>>;

pub type TupleImplDeoptimizeReasonI32 = __tuple_impl<
    *const i32,
    *const DeoptimizeReason,
    __tuple_leaf<0, *const i32>,
    __tuple_leaf<1, *const DeoptimizeReason>,
>;

pub type TupleImplI32List = __tuple_impl<
    *const list<i32, allocator<i32>>,
    *const list<i32, allocator<i32>>,
    TupleLeafI32List0,
    TupleLeafI32List1,
>;

pub type TupleImplI32Set_2 = __tuple_impl<
    *const SetI32Allocator,
    *const SetI32Allocator,
    __tuple_leaf<0, *const SetI32Allocator>,
    __tuple_leaf<1, *const SetI32Allocator>,
>;

pub type TupleImplString_2 =
    __tuple_impl<*const string, *const string, __tuple_leaf<0, *const string>, __tuple_leaf<1, *const string>>;

pub type TupleImplI32Vector =
    __tuple_impl<*const vector<i32, allocator<i32>>, *const i32, TupleLeafI32Vector, __tuple_leaf<1, *const i32>>;

pub type TupleImplElementOfImplCorpusTypeU8_2 = __tuple_impl<
    *const u8,
    *const ElementOfImplCorpusType,
    __tuple_leaf<0, *const u8>,
    __tuple_leaf<1, *const ElementOfImplCorpusType>,
>;

pub type TupleImplI32FormattedStringPart = __tuple_impl<
    *const FormattedStringPartI8<[i8; 10]>,
    *const FormattedStringPart<i32>,
    __tuple_leaf<0, *const FormattedStringPartI8<[i8; 10]>>,
    __tuple_leaf<1, *const FormattedStringPart<i32>>,
>;

pub type TupleImplI32FormattedStringPartMove = __tuple_impl<
    *const FormattedStringPartI8<[i8; 10]>,
    *mut FormattedStringPart<i32>,
    __tuple_leaf<0, *const FormattedStringPartI8<[i8; 10]>>,
    __tuple_leaf<1, *mut FormattedStringPart<i32>>,
>;

pub type TupleImplUsizeFormattedStringPart2 = __tuple_impl<
    *const FormattedStringPartI8<[i8; 13]>,
    *const FormattedStringPart<usize>,
    __tuple_leaf<0, *const FormattedStringPartI8<[i8; 13]>>,
    __tuple_leaf<1, *const FormattedStringPart<usize>>,
>;

pub type TupleImplUsizeMove = __tuple_impl<
    *const FormattedStringPartI8<[i8; 13]>,
    *mut FormattedStringPart<usize>,
    __tuple_leaf<0, *const FormattedStringPartI8<[i8; 13]>>,
    __tuple_leaf<1, *mut FormattedStringPart<usize>>,
>;

pub type TupleImplUsizeMove_2 = __tuple_impl<
    *const FormattedStringPartI8<[i8; 14]>,
    *mut FormattedStringPart<usize>,
    __tuple_leaf<0, *const FormattedStringPartI8<[i8; 14]>>,
    __tuple_leaf<1, *mut FormattedStringPart<usize>>,
>;

pub type TupleImplUsizeFormattedStringPart2_2 = __tuple_impl<
    *const FormattedStringPartI8<[i8; 18]>,
    *const FormattedStringPart<usize>,
    __tuple_leaf<0, *const FormattedStringPartI8<[i8; 18]>>,
    __tuple_leaf<1, *const FormattedStringPart<usize>>,
>;

pub type TupleImplUsizeMove_3 = __tuple_impl<
    *const FormattedStringPartI8<[i8; 18]>,
    *mut FormattedStringPart<usize>,
    __tuple_leaf<0, *const FormattedStringPartI8<[i8; 18]>>,
    __tuple_leaf<1, *mut FormattedStringPart<usize>>,
>;

pub type TupleImplUsizeFormattedStringPart2_3 = __tuple_impl<
    *const FormattedStringPartI8<[i8; 26]>,
    *const FormattedStringPart<usize>,
    __tuple_leaf<0, *const FormattedStringPartI8<[i8; 26]>>,
    __tuple_leaf<1, *const FormattedStringPart<usize>>,
>;

pub type TupleImplUsizeMove_4 = __tuple_impl<
    *const FormattedStringPartI8<[i8; 26]>,
    *mut FormattedStringPart<usize>,
    __tuple_leaf<0, *const FormattedStringPartI8<[i8; 26]>>,
    __tuple_leaf<1, *mut FormattedStringPart<usize>>,
>;

pub type TupleImplU32FormattedStringPartMove = __tuple_impl<
    *const FormattedStringPartI8<[i8; 28]>,
    *mut FormattedStringPart<u32>,
    __tuple_leaf<0, *const FormattedStringPartI8<[i8; 28]>>,
    __tuple_leaf<1, *mut FormattedStringPart<u32>>,
>;

pub type TupleImplUsizeFormattedStringPart2_4 = __tuple_impl<
    *const FormattedStringPartI8<[i8; 31]>,
    *const FormattedStringPart<usize>,
    __tuple_leaf<0, *const FormattedStringPartI8<[i8; 31]>>,
    __tuple_leaf<1, *const FormattedStringPart<usize>>,
>;

pub type TupleImplUsizeMove_5 = __tuple_impl<
    *const FormattedStringPartI8<[i8; 31]>,
    *mut FormattedStringPart<usize>,
    __tuple_leaf<0, *const FormattedStringPartI8<[i8; 31]>>,
    __tuple_leaf<1, *mut FormattedStringPart<usize>>,
>;

pub type TupleImplUsizeFormattedStringPart2_5 = __tuple_impl<
    *const FormattedStringPartI8<[i8; 34]>,
    *const FormattedStringPart<usize>,
    __tuple_leaf<0, *const FormattedStringPartI8<[i8; 34]>>,
    __tuple_leaf<1, *const FormattedStringPart<usize>>,
>;

pub type TupleImplUsizeMove_6 = __tuple_impl<
    *const FormattedStringPartI8<[i8; 34]>,
    *mut FormattedStringPart<usize>,
    __tuple_leaf<0, *const FormattedStringPartI8<[i8; 34]>>,
    __tuple_leaf<1, *mut FormattedStringPart<usize>>,
>;

pub type TupleImplUsizeFormattedStringPart2_6 = __tuple_impl<
    *const FormattedStringPartI8<[i8; 47]>,
    *const FormattedStringPart<usize>,
    __tuple_leaf<0, *const FormattedStringPartI8<[i8; 47]>>,
    __tuple_leaf<1, *const FormattedStringPart<usize>>,
>;

pub type TupleImplUsizeMove_7 = __tuple_impl<
    *const FormattedStringPartI8<[i8; 47]>,
    *mut FormattedStringPart<usize>,
    __tuple_leaf<0, *const FormattedStringPartI8<[i8; 47]>>,
    __tuple_leaf<1, *mut FormattedStringPart<usize>>,
>;

pub type TupleImplI8 = __tuple_impl<
    *const FormattedStringPart<u32>,
    *const FormattedStringPartI8<[i8; 5]>,
    __tuple_leaf<0, *const FormattedStringPart<u32>>,
    __tuple_leaf<1, *const FormattedStringPartI8<[i8; 5]>>,
>;

pub type TupleImplI8Move_2 = __tuple_impl<
    *const FormattedStringPart<u32>,
    *mut FormattedStringPartI8<[i8; 5]>,
    __tuple_leaf<0, *const FormattedStringPart<u32>>,
    __tuple_leaf<1, *mut FormattedStringPartI8<[i8; 5]>>,
>;

pub type TupleImplDeoptimizeReasonFloat64 = __tuple_impl<
    *const Float64,
    *const DeoptimizeReason,
    __tuple_leaf<0, *const Float64>,
    __tuple_leaf<1, *const DeoptimizeReason>,
>;

pub type TupleImplSharedFunctionInfoInlineability = __tuple_impl<
    *const SharedFunctionInfoInlineability,
    *const SharedFunctionInfoInlineability,
    __tuple_leaf<0, *const SharedFunctionInfoInlineability>,
    __tuple_leaf<1, *const SharedFunctionInfoInlineability>,
>;

pub type TupleImplDeoptimizeReasonHeapObjectRef = __tuple_impl<
    *const HeapObjectRef,
    *const DeoptimizeReason,
    __tuple_leaf<0, *const HeapObjectRef>,
    __tuple_leaf<1, *const DeoptimizeReason>,
>;

pub type TupleImplInstructionOperand = __tuple_impl<
    *const InstructionOperand,
    *const InstructionOperand,
    __tuple_leaf<0, *const InstructionOperand>,
    __tuple_leaf<1, *const InstructionOperand>,
>;

pub type TupleImplDeoptimizeReasonInternalizedStringRef = __tuple_impl<
    *const InternalizedStringRef,
    *const DeoptimizeReason,
    __tuple_leaf<0, *const InternalizedStringRef>,
    __tuple_leaf<1, *const DeoptimizeReason>,
>;

pub type TupleImplOptionalObjectRef = __tuple_impl<
    *const MapRef,
    *const OptionalObjectRef,
    __tuple_leaf<0, *const MapRef>,
    __tuple_leaf<1, *const OptionalObjectRef>,
>;

pub type TupleImplBlockRef = __tuple_impl<
    *const *const Block,
    *mut *mut Block,
    __tuple_leaf<0, *const *const Block>,
    __tuple_leaf<1, *mut *mut Block>,
>;

pub type TupleImplChangeOpKind = __tuple_impl<
    *const ChangeOpKind,
    *const ChangeOpKind,
    __tuple_leaf<0, *const ChangeOpKind>,
    __tuple_leaf<1, *const ChangeOpKind>,
>;

pub type TupleImplComparisonOpKind = __tuple_impl<
    *const ComparisonOpKind,
    *const ComparisonOpKind,
    __tuple_leaf<0, *const ComparisonOpKind>,
    __tuple_leaf<1, *const ComparisonOpKind>,
>;

pub type TupleImplConstantOpKind = __tuple_impl<
    *const ConstantOpKind,
    *const ConstantOpKind,
    __tuple_leaf<0, *const ConstantOpKind>,
    __tuple_leaf<1, *const ConstantOpKind>,
>;

pub type TupleImplMemoryRepresentationUsize = __tuple_impl<
    *const MemoryRepresentation,
    *const MemoryRepresentation,
    __tuple_leaf<0, *const MemoryRepresentation>,
    __tuple_leaf<1, *const MemoryRepresentation>,
>;

pub type TupleImplMemoryRepresentationEnum = __tuple_impl<
    *const MemoryRepresentationEnum,
    *const MemoryRepresentationEnum,
    __tuple_leaf<0, *const u8>,
    __tuple_leaf<1, *const u8>,
>;

pub type TupleImplOverflowCheckedBinopOpKind = __tuple_impl<
    *const OverflowCheckedBinopOpKind,
    *const OverflowCheckedBinopOpKind,
    __tuple_leaf<0, *const OverflowCheckedBinopOpKind>,
    __tuple_leaf<1, *const OverflowCheckedBinopOpKind>,
>;

pub type TupleImplRegisterRepresentationRegisterRepresentation = __tuple_impl<
    *const RegisterRepresentation,
    *const RegisterRepresentation,
    __tuple_leaf<0, *const RegisterRepresentation>,
    __tuple_leaf<1, *const RegisterRepresentation>,
>;

pub type TupleImplShiftOpKind = __tuple_impl<
    *const ShiftOpKind,
    *const ShiftOpKind,
    __tuple_leaf<0, *const ShiftOpKind>,
    __tuple_leaf<1, *const ShiftOpKind>,
>;

pub type TupleImplOpEffects = __tuple_impl<
    *const TSCallDescriptor,
    OpEffects,
    __tuple_leaf<0, *const TSCallDescriptor>,
    __tuple_leaf<1, OpEffects>,
>;

pub type TupleImplWordBinopOpKind = __tuple_impl<
    *const WordBinopOpKind,
    *const WordBinopOpKind,
    __tuple_leaf<0, *const WordBinopOpKind>,
    __tuple_leaf<1, *const WordBinopOpKind>,
>;

pub type TupleImplAbortReason = __tuple_impl<
    *const AssertCondition,
    *const AbortReason,
    __tuple_leaf<0, *const AssertCondition>,
    __tuple_leaf<1, *const AbortReason>,
>;

pub type TupleImplDeoptimizeReasonAssertCondition = __tuple_impl<
    *const AssertCondition,
    *const DeoptimizeReason,
    __tuple_leaf<0, *const AssertCondition>,
    __tuple_leaf<1, *const DeoptimizeReason>,
>;

pub type TupleImplModuleTypeIndex2 = __tuple_impl<
    *const struct_types::StructType,
    ModuleTypeIndex,
    __tuple_leaf<0, *const struct_types::StructType>,
    __tuple_leaf<1, ModuleTypeIndex>,
>;

pub type TupleImplF64F64 = __tuple_impl<f64, f64, __tuple_leaf<0, f64>, __tuple_leaf<1, f64>>;

pub type TupleImplF32 = __tuple_impl<f32, f32, __tuple_leaf<0, f32>, __tuple_leaf<1, f32>>;

impl<_Tp0: Copy, _Tp1: Copy> __tuple_impl<_Tp0, _Tp1, __tuple_leaf<0, _Tp0>, __tuple_leaf<1, _Tp1>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        _Tp1: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
        _Tp0: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
    {
        __tuple_leaf::<1, _Tp1>::destroy(rt::base_after::<__tuple_leaf<0, _Tp0>, _, _>(this));
        __tuple_leaf::<0, _Tp0>::destroy(this as *mut __tuple_leaf<0, _Tp0>);
    }

    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        _Tp1: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
        _Tp0: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
    {
        __tuple_leaf::<1, _Tp1>::destroy(&raw mut (*this).base___tuple_leaf_);
        __tuple_leaf::<0, _Tp0>::destroy(this as *mut __tuple_leaf<0, _Tp0>);
    }

    #[inline]
    pub unsafe fn destroy_5(this: *mut Self)
    where
        _Tp1: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
    {
        __tuple_leaf::<1, _Tp1>::destroy(&raw mut (*this).base___tuple_leaf_);
    }

    #[inline]
    pub unsafe fn destroy_4(this: *mut Self)
    where
        _Tp0: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
    {
        __tuple_leaf::<0, _Tp0>::destroy(this as *mut __tuple_leaf<0, _Tp0>);
    }

    #[inline]
    pub unsafe fn new() -> Self
    where
        __tuple_leaf<0, _Tp0>: New,
        __tuple_leaf<1, _Tp1>: New,
    {
        Self {
            base___tuple_leaf: <__tuple_leaf<0, _Tp0> as New>::new(),
            base___tuple_leaf_: <__tuple_leaf<1, _Tp1> as New>::new(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn with___forward_args(p1: __forward_args, __args: _Tp0, __args_2: _Tp1) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, _Tp0>::with_t(__args),
            base___tuple_leaf_: __tuple_leaf::<1, _Tp1>::with_t(__args_2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn with___forward_args_3(p1: __forward_args, __args: _Tp0, __args_2: *const _Tp1) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, _Tp0>::with_t(__args),
            base___tuple_leaf_: __tuple_leaf::<1, _Tp1>::with_t_6(__args_2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn construct_with___forward_args(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut _Tp0,
        __args_2: *mut _Tp1,
    ) where
        _Tp0: memory_pool::ConstructMove<*mut _Tp0, 0, (), (), (), (), (), (), (), (), (), ()>,
        _Tp1: memory_pool::ConstructMove<*mut _Tp1, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        __tuple_leaf::<0, _Tp0>::construct_with_t(this as *mut __tuple_leaf<0, _Tp0>, __args);
        __tuple_leaf::<1, _Tp1>::construct_with_t(rt::base_after::<__tuple_leaf<0, _Tp0>, _, _>(this), __args_2);
    }

    #[inline]
    pub unsafe fn construct_with___forward_args_2(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut _Tp0,
        __args_2: *mut _Tp1,
    ) where
        _Tp0: NewWithZone<*mut _Tp0, (), false, (), (), false>,
        _Tp1: NewWithZone<*mut _Tp1, (), false, (), (), false>,
    {
        __tuple_leaf::<0, _Tp0>::construct_with_t_2(this as *mut __tuple_leaf<0, _Tp0>, __args);
        __tuple_leaf::<1, _Tp1>::construct_with_t_2(rt::base_after::<__tuple_leaf<0, _Tp0>, _, _>(this), __args_2);
    }

    #[inline]
    pub unsafe fn with___forward_args_2<T: Copy, U: Copy>(p1: __forward_args, __args: T, __args_2: U) -> Self
    where
        _Tp0: NewWithZone<T, (), false, (), (), false>,
        _Tp1: NewWithZone<U, (), false, (), (), false>,
    {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, _Tp0>::with_t_2::<T>(__args),
            base___tuple_leaf_: __tuple_leaf::<1, _Tp1>::with_t_2::<U>(__args_2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn with___forward_args_4<T: Copy>(p1: __forward_args, __args: _Tp0, __args_2: T) -> Self
    where
        _Tp1: NewWithZone<T, (), false, (), (), false>,
    {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, _Tp0>::with_t(__args),
            base___tuple_leaf_: __tuple_leaf::<1, _Tp1>::with_t_2::<T>(__args_2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn construct_with___forward_args_4(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut _Tp0,
        __args_2: *mut _Tp1,
    ) where
        _Tp0: memory_pool::ConstructMove<*mut _Tp0, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        __tuple_leaf::<0, _Tp0>::construct_with_t(this as *mut __tuple_leaf<0, _Tp0>, __args);
        (*this).base___tuple_leaf_ = __tuple_leaf::<1, _Tp1>::with_t(*__args_2);
    }

    #[inline]
    pub unsafe fn with___forward_args_move<T: Copy>(p1: __forward_args, __args: T, __args_2: *mut _Tp1) -> Self
    where
        _Tp0: NewWithZone<T, (), false, (), (), false>,
    {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, _Tp0>::with_t_2::<T>(__args),
            base___tuple_leaf_: __tuple_leaf::<1, _Tp1>::with_t(*__args_2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn with___forward_args_move_2(p1: __forward_args, __args: *mut _Tp0, __args_2: _Tp1) -> Self
    where
        _Tp0: NewWithZone<*mut _Tp0, (), false, (), (), false>,
    {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, _Tp0>::with_t_2::<*mut _Tp0>(__args),
            base___tuple_leaf_: __tuple_leaf::<1, _Tp1>::with_t(__args_2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn with___forward_args_move_3(p1: __forward_args, __args: *mut _Tp0, __args_2: _Tp1) -> Self {
        let mut this = Self {
            base___tuple_leaf: rt::room::<__tuple_leaf<0, _Tp0>>(),
            base___tuple_leaf_: rt::room::<__tuple_leaf<1, _Tp1>>(),
            _of: std::marker::PhantomData,
        };
        __tuple_leaf::<0, _Tp0>::construct_with_t_3(&raw mut this as *mut __tuple_leaf<0, _Tp0>, __args);
        *rt::base_after::<__tuple_leaf<0, _Tp0>, _, __tuple_leaf<1, _Tp1>>(&raw mut this) =
            __tuple_leaf::<1, _Tp1>::with_t(__args_2);
        this
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self)
    where
        _Tp0: memory_pool::ConstructMove<*const _Tp0, 0, (), (), (), (), (), (), (), (), (), ()>,
        _Tp1: memory_pool::ConstructMove<*const _Tp1, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        __tuple_leaf::<0, _Tp0>::construct_copy(
            this as *mut __tuple_leaf<0, _Tp0>,
            other as *const __tuple_leaf<0, _Tp0>,
        );
        __tuple_leaf::<1, _Tp1>::construct_copy(
            rt::base_after::<__tuple_leaf<0, _Tp0>, _, _>(this),
            (other as *const u8).add(size_of::<__tuple_leaf<0, _Tp0>>()) as *const __tuple_leaf<1, _Tp1>,
        );
    }

    #[inline]
    pub unsafe fn new_copy<T: Copy, U: Copy>(other: *const Self) -> Self
    where
        _Tp0: NewWithZone<*const _Tp0, T, false, (), (), false>,
        _Tp1: NewWithZone<*const _Tp1, U, false, (), (), false>,
    {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, _Tp0>::new_copy::<T>(other as *const __tuple_leaf<0, _Tp0>),
            base___tuple_leaf_: __tuple_leaf::<1, _Tp1>::new_copy::<U>(&raw const (*other).base___tuple_leaf_),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn construct_copy_3(this: *mut Self, other: *const Self)
    where
        _Tp0: NewWithZone<*const _Tp0, (), false, (), (), false>,
        _Tp1: memory_pool::ConstructMove<*const _Tp1, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        *(this as *mut __tuple_leaf<0, _Tp0>) =
            __tuple_leaf::<0, _Tp0>::new_copy::<()>(other as *const __tuple_leaf<0, _Tp0>);
        __tuple_leaf::<1, _Tp1>::construct_copy(
            rt::base_after::<__tuple_leaf<0, _Tp0>, _, _>(this),
            (other as *const u8).add(size_of::<__tuple_leaf<0, _Tp0>>()) as *const __tuple_leaf<1, _Tp1>,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self)
    where
        _Tp0: memory_pool::ConstructMove<*mut _Tp0, 0, (), (), (), (), (), (), (), (), (), ()>,
        _Tp1: memory_pool::ConstructMove<*mut _Tp1, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        __tuple_leaf::<0, _Tp0>::construct_move(
            this as *mut __tuple_leaf<0, _Tp0>,
            other as *mut __tuple_leaf<0, _Tp0>,
        );
        __tuple_leaf::<1, _Tp1>::construct_move(
            rt::base_after::<__tuple_leaf<0, _Tp0>, _, _>(this),
            rt::base_after::<__tuple_leaf<0, _Tp0>, _, _>(other),
        );
    }

    #[inline]
    pub unsafe fn construct_move_2(this: *mut Self, other: *mut Self)
    where
        _Tp0: NewWithZone<*mut _Tp0, (), false, (), (), false>,
        _Tp1: NewWithZone<*mut _Tp1, (), false, (), (), false>,
    {
        *(this as *mut __tuple_leaf<0, _Tp0>) = __tuple_leaf::<0, _Tp0>::new_move(other as *mut __tuple_leaf<0, _Tp0>);
        *rt::base_after::<__tuple_leaf<0, _Tp0>, _, __tuple_leaf<1, _Tp1>>(this) =
            __tuple_leaf::<1, _Tp1>::new_move(rt::base_after::<__tuple_leaf<0, _Tp0>, _, _>(other));
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self
    where
        _Tp0: NewWithZone<*mut _Tp0, (), false, (), (), false>,
        _Tp1: NewWithZone<*mut _Tp1, (), false, (), (), false>,
    {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, _Tp0>::new_move(other as *mut __tuple_leaf<0, _Tp0>),
            base___tuple_leaf_: __tuple_leaf::<1, _Tp1>::new_move(&raw mut (*other).base___tuple_leaf_),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn construct_move_3(this: *mut Self, other: *mut Self)
    where
        _Tp0: memory_pool::ConstructMove<*mut _Tp0, 0, (), (), (), (), (), (), (), (), (), ()>,
        _Tp1: NewWithZone<*mut _Tp1, (), false, (), (), false>,
    {
        __tuple_leaf::<0, _Tp0>::construct_move(
            this as *mut __tuple_leaf<0, _Tp0>,
            other as *mut __tuple_leaf<0, _Tp0>,
        );
        *rt::base_after::<__tuple_leaf<0, _Tp0>, _, __tuple_leaf<1, _Tp1>>(this) =
            __tuple_leaf::<1, _Tp1>::new_move(rt::base_after::<__tuple_leaf<0, _Tp0>, _, _>(other));
    }

    #[inline]
    pub unsafe fn new_move_2(other: *mut Self) -> Self
    where
        _Tp0: NewWithZone<*mut _Tp0, (), false, (), (), false>,
    {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, _Tp0>::new_move(other as *mut __tuple_leaf<0, _Tp0>),
            base___tuple_leaf_: (*other).base___tuple_leaf_,
            _of: std::marker::PhantomData,
        }
    }
}

pub type TupleImplU8Ref =
    __tuple_impl<*mut ElementOfImplCorpusType, *mut u8, __tuple_leaf<0, *mut usize>, __tuple_leaf<1, *mut u8>>;

pub type TupleImplU8ElementOfImplCorpusType_2 =
    __tuple_impl<ElementOfImplCorpusType, u8, __tuple_leaf<0, usize>, __tuple_leaf<1, u8>>;

pub type TupleImplDeoptimizeReasonRefI32 =
    __tuple_impl<*mut i32, *mut DeoptimizeReason, __tuple_leaf<0, *mut i32>, __tuple_leaf<1, *mut DeoptimizeReason>>;

pub type TupleImplMaybeAssignedFlagMove =
    __tuple_impl<*mut i32, *mut MaybeAssignedFlag, __tuple_leaf<0, *mut i32>, __tuple_leaf<1, *mut MaybeAssignedFlag>>;

pub type TupleImplI32I32_2 = __tuple_impl<i32, i32, __tuple_leaf<0, i32>, __tuple_leaf<1, i32>>;

pub type TupleImplDeoptimizeReasonI32_2 =
    __tuple_impl<i32, DeoptimizeReason, __tuple_leaf<0, i32>, __tuple_leaf<1, DeoptimizeReason>>;

pub type TupleImplLabelI32 = __tuple_impl<i32, *mut Label, __tuple_leaf<0, i32>, __tuple_leaf<1, *mut Label>>;

pub type TupleImplMaybeAssignedFlag =
    __tuple_impl<i32, MaybeAssignedFlag, __tuple_leaf<0, i32>, __tuple_leaf<1, MaybeAssignedFlag>>;

pub type TupleImplStackCheckFlagI32 =
    __tuple_impl<i32, StackCheckFlag, __tuple_leaf<0, i32>, __tuple_leaf<1, StackCheckFlag>>;

pub type TupleImplI64 = __tuple_impl<i64, i64, __tuple_leaf<0, i64>, __tuple_leaf<1, i64>>;

pub type TupleImplIsize = __tuple_impl<isize, isize, __tuple_leaf<0, isize>, __tuple_leaf<1, isize>>;

pub type TupleImplI16_2I16 = __tuple_impl<i16, i16, __tuple_leaf<0, i16>, __tuple_leaf<1, i16>>;

pub type TupleImplU32I16 = __tuple_impl<i16, u32, __tuple_leaf<0, i16>, __tuple_leaf<1, u32>>;

pub type TupleImplLabelI16 = __tuple_impl<i16, *mut Label, __tuple_leaf<0, i16>, __tuple_leaf<1, *mut Label>>;

pub type TupleImplBlock = __tuple_impl<
    __tree_const_iterator<*const Block, *mut __tree_node<*const Block, *const Block>>,
    *mut *mut Block,
    TupleLeafBlock,
    __tuple_leaf<1, *mut *mut Block>,
>;

pub type TupleImplI32ListRef = __tuple_impl<
    *mut list<i32, allocator<i32>>,
    *mut list<i32, allocator<i32>>,
    TupleLeafI32List0_2,
    TupleLeafI32List1_2,
>;

pub type TupleImplI32ListI32 =
    __tuple_impl<list<i32, allocator<i32>>, list<i32, allocator<i32>>, TupleLeafI32List0I32, TupleLeafI32List1I32>;

impl<T: Copy>
    __tuple_impl<
        list<T, allocator<T>>,
        list<T, allocator<T>>,
        __tuple_leaf<0, list<T, allocator<T>>>,
        __tuple_leaf<1, list<T, allocator<T>>>,
    >
{
    #[inline]
    pub unsafe fn destroy_3(this: *mut Self) {
        __tuple_leaf::<1, list<T, allocator<T>>>::destroy_2(&raw mut (*this).base___tuple_leaf_);
        __tuple_leaf::<0, list<T, allocator<T>>>::destroy_2(this as *mut __tuple_leaf<0, list<T, allocator<T>>>);
    }
}

pub type TupleImplU8Optional =
    __tuple_impl<optional<usize>, optional<u8>, __tuple_leaf<0, optional<usize>>, __tuple_leaf<1, optional<u8>>>;

pub type TupleImplI32ListOptional =
    __tuple_impl<OptionalI32List, OptionalI32List, __tuple_leaf<0, OptionalI32List>, __tuple_leaf<1, OptionalI32List>>;

impl<T: Copy>
    __tuple_impl<
        optional_2<
            list<T, allocator<T>>,
            __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
        >,
        optional_2<
            list<T, allocator<T>>,
            __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
        >,
        __tuple_leaf<
            0,
            optional_2<
                list<T, allocator<T>>,
                __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
            >,
        >,
        __tuple_leaf<
            1,
            optional_2<
                list<T, allocator<T>>,
                __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn destroy_3(this: *mut Self) {
        __tuple_leaf::<
            1,
            optional_2<
                list<T, allocator<T>>,
                __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
            >,
        >::destroy_2(&raw mut (*this).base___tuple_leaf_);
        __tuple_leaf::<
            0,
            optional_2<
                list<T, allocator<T>>,
                __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
            >,
        >::destroy_2(
            this as *mut __tuple_leaf<
                0,
                optional_2<
                    list<T, allocator<T>>,
                    __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
                >,
            >,
        );
    }
}

pub type TupleImplStringOptional = __tuple_impl<
    OptionalStringBasicString,
    OptionalStringBasicString,
    __tuple_leaf<0, OptionalStringBasicString>,
    __tuple_leaf<1, OptionalStringBasicString>,
>;

pub type TupleImplI32Optional2 =
    __tuple_impl<OptionalI32Vector, optional<i32>, __tuple_leaf<0, OptionalI32Vector>, __tuple_leaf<1, optional<i32>>>;

pub type TupleImplElementOfImplCorpusTypeOptional2U8 =
    __tuple_impl<optional<u8>, optional<usize>, __tuple_leaf<0, optional<u8>>, __tuple_leaf<1, optional<usize>>>;

pub type TupleImplBlockIndex = __tuple_impl<
    *mut optional_2<FixedOpIndexSidetable<OperationStateLiveness>, OptionalMoveBaseOperationStateLiveness>,
    *mut SparseOpIndexSideTable<BlockIndex>,
    TupleLeafOperationStateLiveness,
    __tuple_leaf<1, *mut SparseOpIndexSideTable<BlockIndex>>,
>;

pub type TupleImplI32SetI32 =
    __tuple_impl<SetI32Allocator, SetI32Allocator, __tuple_leaf<0, SetI32Allocator>, __tuple_leaf<1, SetI32Allocator>>;

pub type TupleImplBoolRefNativeModule = __tuple_impl<
    *mut shared_ptr<NativeModule>,
    *mut bool,
    __tuple_leaf<0, *mut shared_ptr<NativeModule>>,
    __tuple_leaf<1, *mut bool>,
>;

pub type TupleImplBoolNativeModule =
    __tuple_impl<shared_ptr<NativeModule>, bool, __tuple_leaf<0, shared_ptr<NativeModule>>, __tuple_leaf<1, bool>>;

pub type TupleImplStringRefString =
    __tuple_impl<*mut string, *mut string, __tuple_leaf<0, *mut string>, __tuple_leaf<1, *mut string>>;

pub type TupleImplStringBasicStringString =
    __tuple_impl<string, string, __tuple_leaf<0, string>, __tuple_leaf<1, string>>;

impl<_Tp1: Copy>
    __tuple_impl<
        unique_ptr<__thread_struct, default_delete<__thread_struct>>,
        _Tp1,
        TupleLeafThreadStruct,
        __tuple_leaf<1, _Tp1>,
    >
{
    #[inline]
    pub unsafe fn destroy_3(this: *mut Self) {
        TupleLeafThreadStruct::destroy_thread_struct(this as *mut TupleLeafThreadStruct);
    }

    #[inline]
    pub unsafe fn with___forward_args_thread_struct(
        p1: __forward_args,
        __args: *mut unique_ptr<__thread_struct, default_delete<__thread_struct>>,
        __args_2: *mut _Tp1,
    ) -> Self {
        Self {
            base___tuple_leaf: TupleLeafThreadStruct::with_t_2::<
                *mut unique_ptr<__thread_struct, default_delete<__thread_struct>>,
            >(__args),
            base___tuple_leaf_: __tuple_leaf::<1, _Tp1>::with_t_3(__args_2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type TupleImplI32Ref2 =
    __tuple_impl<*mut vector<i32, allocator<i32>>, *mut i32, TupleLeafI32Vector_2, __tuple_leaf<1, *mut i32>>;

pub type TupleImplI32I32Allocator =
    __tuple_impl<vector<i32, allocator<i32>>, i32, TupleLeafI32VectorI32, __tuple_leaf<1, i32>>;

pub type TupleImplU8 =
    __tuple_impl<vector<ValueType, allocator<ValueType>>, vector<u8, allocator<u8>>, TupleLeafValueType, TupleLeafU8_1>;

pub type TupleImplWellKnownImport = __tuple_impl<
    *mut vector<*mut WasmCode, allocator<*mut WasmCode>>,
    *mut vector<WellKnownImport, allocator<WellKnownImport>>,
    TupleLeafWasmCode,
    TupleLeafWellKnownImport,
>;

pub type TupleImplElementOfImplCorpusTypeRefU8Ref = __tuple_impl<
    *mut u8,
    *mut ElementOfImplCorpusType,
    __tuple_leaf<0, *mut u8>,
    __tuple_leaf<1, *mut ElementOfImplCorpusType>,
>;

pub type TupleImplElementOfImplCorpusTypeU8_2_2 =
    __tuple_impl<u8, ElementOfImplCorpusType, __tuple_leaf<0, u8>, __tuple_leaf<1, usize>>;

pub type TupleImplU8U8 = __tuple_impl<u8, u8, __tuple_leaf<0, u8>, __tuple_leaf<1, u8>>;

pub type TupleImplStr_2 = __tuple_impl<u32, *const u8, __tuple_leaf<0, u32>, __tuple_leaf<1, *const u8>>;

pub type TupleImplU32U32 = __tuple_impl<u32, u32, __tuple_leaf<0, u32>, __tuple_leaf<1, u32>>;

pub type TupleImplLabelU32 = __tuple_impl<u32, *mut Label, __tuple_leaf<0, u32>, __tuple_leaf<1, *mut Label>>;

pub type TupleImplIgnoreType =
    __tuple_impl<*mut usize, *const __ignore_type, __tuple_leaf<0, *mut usize>, __tuple_leaf<1, *const __ignore_type>>;

pub type TupleImplStringRefUsize =
    __tuple_impl<*mut usize, *mut string, __tuple_leaf<0, *mut usize>, __tuple_leaf<1, *mut string>>;

pub type TupleImplU64 = __tuple_impl<u64, u64, __tuple_leaf<0, u64>, __tuple_leaf<1, u64>>;

pub type TupleImplStringBasicStringUsize = __tuple_impl<usize, string, __tuple_leaf<0, usize>, __tuple_leaf<1, string>>;

pub type TupleImplUsizeUsize = __tuple_impl<usize, usize, __tuple_leaf<0, usize>, __tuple_leaf<1, usize>>;

pub type TupleImplI32U16 = __tuple_impl<u16, i32, __tuple_leaf<0, u16>, __tuple_leaf<1, i32>>;

pub type TupleImplI16_2U16 = __tuple_impl<u16, i16, __tuple_leaf<0, u16>, __tuple_leaf<1, i16>>;

pub type TupleImplU32U16 = __tuple_impl<u16, u32, __tuple_leaf<0, u16>, __tuple_leaf<1, u32>>;

pub type TupleImplU16 = __tuple_impl<u16, u16, __tuple_leaf<0, u16>, __tuple_leaf<1, u16>>;

pub type TupleImplLabelU16 = __tuple_impl<u16, *mut Label, __tuple_leaf<0, u16>, __tuple_leaf<1, *mut Label>>;

pub type TupleImplRegisterRepresentationU16 =
    __tuple_impl<u16, RegisterRepresentation, __tuple_leaf<0, u16>, __tuple_leaf<1, RegisterRepresentation>>;

pub type TupleImplStackCheckFlagU16 =
    __tuple_impl<u16, StackCheckFlag, __tuple_leaf<0, u16>, __tuple_leaf<1, StackCheckFlag>>;

pub type TupleImplContextMove = __tuple_impl<
    *mut *mut Isolate,
    *mut Local<v8_context::Context>,
    __tuple_leaf<0, *mut *mut Isolate>,
    __tuple_leaf<1, *mut Local<v8_context::Context>>,
>;

pub type TupleImplWord32SmallVectorWord32 =
    __tuple_impl<SmallVector<V<Word32>, 2>, SmallVector<V<Word32>, 2>, TupleLeafWord32_0, TupleLeafWord32_1>;

pub type TupleImplBoolSharedFlag = __tuple_impl<SharedFlag, bool, __tuple_leaf<0, SharedFlag>, __tuple_leaf<1, bool>>;

pub type TupleImplI32FormattedStringPartI8Array = __tuple_impl<
    FormattedStringPartI8<[i8; 10]>,
    FormattedStringPart<i32>,
    __tuple_leaf<0, FormattedStringPartI8<[i8; 10]>>,
    __tuple_leaf<1, FormattedStringPart<i32>>,
>;

pub type TupleImplUsizeFormattedStringPart2I8 = __tuple_impl<
    FormattedStringPartI8<[i8; 13]>,
    FormattedStringPart<usize>,
    __tuple_leaf<0, FormattedStringPartI8<[i8; 13]>>,
    __tuple_leaf<1, FormattedStringPart<usize>>,
>;

pub type TupleImplUsizeFormattedStringPart2I8_2 = __tuple_impl<
    FormattedStringPartI8<[i8; 14]>,
    FormattedStringPart<usize>,
    __tuple_leaf<0, FormattedStringPartI8<[i8; 14]>>,
    __tuple_leaf<1, FormattedStringPart<usize>>,
>;

pub type TupleImplUsizeFormattedStringPart2I8_3 = __tuple_impl<
    FormattedStringPartI8<[i8; 18]>,
    FormattedStringPart<usize>,
    __tuple_leaf<0, FormattedStringPartI8<[i8; 18]>>,
    __tuple_leaf<1, FormattedStringPart<usize>>,
>;

pub type TupleImplUsizeFormattedStringPart2I8_4 = __tuple_impl<
    FormattedStringPartI8<[i8; 26]>,
    FormattedStringPart<usize>,
    __tuple_leaf<0, FormattedStringPartI8<[i8; 26]>>,
    __tuple_leaf<1, FormattedStringPart<usize>>,
>;

pub type TupleImplU32FormattedStringPart = __tuple_impl<
    FormattedStringPartI8<[i8; 28]>,
    FormattedStringPart<u32>,
    __tuple_leaf<0, FormattedStringPartI8<[i8; 28]>>,
    __tuple_leaf<1, FormattedStringPart<u32>>,
>;

pub type TupleImplUsizeFormattedStringPart2I8_5 = __tuple_impl<
    FormattedStringPartI8<[i8; 31]>,
    FormattedStringPart<usize>,
    __tuple_leaf<0, FormattedStringPartI8<[i8; 31]>>,
    __tuple_leaf<1, FormattedStringPart<usize>>,
>;

pub type TupleImplUsizeFormattedStringPart2I8_6 = __tuple_impl<
    FormattedStringPartI8<[i8; 34]>,
    FormattedStringPart<usize>,
    __tuple_leaf<0, FormattedStringPartI8<[i8; 34]>>,
    __tuple_leaf<1, FormattedStringPart<usize>>,
>;

pub type TupleImplUsizeFormattedStringPart2I8_7 = __tuple_impl<
    FormattedStringPartI8<[i8; 47]>,
    FormattedStringPart<usize>,
    __tuple_leaf<0, FormattedStringPartI8<[i8; 47]>>,
    __tuple_leaf<1, FormattedStringPart<usize>>,
>;

pub type TupleImplI8U32 = __tuple_impl<
    FormattedStringPart<u32>,
    FormattedStringPartI8<[i8; 5]>,
    __tuple_leaf<0, FormattedStringPart<u32>>,
    __tuple_leaf<1, FormattedStringPartI8<[i8; 5]>>,
>;

pub type TupleImplAllocationAlignment = __tuple_impl<
    AllocationType,
    AllocationAlignment,
    __tuple_leaf<0, AllocationType>,
    __tuple_leaf<1, AllocationAlignment>,
>;

pub type TupleImplI32CreateArgumentsType =
    __tuple_impl<CreateArgumentsType, i32, __tuple_leaf<0, CreateArgumentsType>, __tuple_leaf<1, i32>>;

pub type TupleImplFlagPtr = __tuple_impl<
    *mut flags_impl::Flag,
    *mut flags_impl::Flag,
    __tuple_leaf<0, *mut flags_impl::Flag>,
    __tuple_leaf<1, *mut flags_impl::Flag>,
>;

pub type TupleImplDeoptimizeReasonRefFloat64 = __tuple_impl<
    *mut Float64,
    *mut DeoptimizeReason,
    __tuple_leaf<0, *mut Float64>,
    __tuple_leaf<1, *mut DeoptimizeReason>,
>;

pub type TupleImplDeoptimizeReasonFloat64_2 =
    __tuple_impl<Float64, DeoptimizeReason, __tuple_leaf<0, Float64>, __tuple_leaf<1, DeoptimizeReason>>;

pub type TupleImplI32IotaViewArgsNoSpreadClosure = __tuple_impl<
    Handle<FeedbackVector>,
    transform_view<ConstructWithSpreadArgsNoSpreadClosure>,
    __tuple_leaf<0, Handle<FeedbackVector>>,
    __tuple_leaf<1, transform_view<ConstructWithSpreadArgsNoSpreadClosure>>,
>;

pub type TupleImplI32IotaView = __tuple_impl<
    Handle<FeedbackVector>,
    transform_view<ArgsFromToClosure<3, maglev_ir::Construct>>,
    __tuple_leaf<0, Handle<FeedbackVector>>,
    TupleLeafI32IotaView1,
>;

pub type TupleImplRegisterRefNativeContext = __tuple_impl<
    *mut Handle<NativeContext>,
    *mut register_x64::Register,
    __tuple_leaf<0, *mut Handle<NativeContext>>,
    __tuple_leaf<1, *mut register_x64::Register>,
>;

pub type TupleImplInputMoveNativeContext = __tuple_impl<
    *mut Handle<NativeContext>,
    *mut Input,
    __tuple_leaf<0, *mut Handle<NativeContext>>,
    __tuple_leaf<1, *mut Input>,
>;

pub type TupleImplObjectHandle = __tuple_impl<
    *mut Handle<Object>,
    *mut Handle<Object>,
    __tuple_leaf<0, *mut Handle<Object>>,
    __tuple_leaf<1, *mut Handle<Object>>,
>;

pub type TupleImplObjectMaybeHandle = __tuple_impl<
    *mut Handle<Object>,
    *mut MaybeHandle<Object>,
    __tuple_leaf<0, *mut Handle<Object>>,
    __tuple_leaf<1, *mut MaybeHandle<Object>>,
>;

pub type TupleImplU32ScopeInfo =
    __tuple_impl<Handle<ScopeInfo>, u32, __tuple_leaf<0, Handle<ScopeInfo>>, __tuple_leaf<1, u32>>;

pub type TupleImplFeedbackCell = __tuple_impl<
    Handle<SharedFunctionInfo>,
    Handle<FeedbackCell>,
    __tuple_leaf<0, Handle<SharedFunctionInfo>>,
    __tuple_leaf<1, Handle<FeedbackCell>>,
>;

pub type TupleImplByteArray =
    __tuple_impl<*mut Label, Handle<ByteArray>, __tuple_leaf<0, *mut Label>, __tuple_leaf<1, Handle<ByteArray>>>;

pub type TupleImplU8ZoneVector =
    __tuple_impl<*mut Label, ZoneVector<u8>, __tuple_leaf<0, *mut Label>, __tuple_leaf<1, ZoneVector<u8>>>;

pub type TupleImplLazyDeoptOnThrowObjectConversion = __tuple_impl<
    ObjectConversion,
    LazyDeoptOnThrow,
    __tuple_leaf<0, ObjectConversion>,
    __tuple_leaf<1, LazyDeoptOnThrow>,
>;

pub type TupleImplRegisterRefRegister_2 = __tuple_impl<
    *mut register_x64::Register,
    *mut register_x64::Register,
    __tuple_leaf<0, *mut register_x64::Register>,
    __tuple_leaf<1, *mut register_x64::Register>,
>;

pub type TupleImplRegister = __tuple_impl<
    register_x64::Register,
    register_x64::Register,
    __tuple_leaf<0, register_x64::Register>,
    __tuple_leaf<1, register_x64::Register>,
>;

pub type TupleImplZoneLabelRefUsize = __tuple_impl<
    register_x64::Register,
    ZoneLabelRef,
    __tuple_leaf<0, register_x64::Register>,
    __tuple_leaf<1, ZoneLabelRef>,
>;

pub type TupleImplI32SourcePosition =
    __tuple_impl<SourcePosition, i32, __tuple_leaf<0, SourcePosition>, __tuple_leaf<1, i32>>;

pub type TupleImplObjectTNodeNumber = __tuple_impl<
    *mut TNode<Number>,
    *mut TNode<Object>,
    __tuple_leaf<0, *mut TNode<Number>>,
    __tuple_leaf<1, *mut TNode<Object>>,
>;

pub type TupleImplI32AbstractCode =
    __tuple_impl<Tagged<AbstractCode>, i32, __tuple_leaf<0, Tagged<AbstractCode>>, __tuple_leaf<1, i32>>;

pub type TupleImplF64XsumResult = __tuple_impl<XsumResult, f64, __tuple_leaf<0, XsumResult>, __tuple_leaf<1, f64>>;

pub type TupleImplSharedFlagStrongAliasCheckForNull =
    __tuple_impl<CheckForNull, SharedFlag, __tuple_leaf<0, CheckForNull>, __tuple_leaf<1, SharedFlag>>;

pub type TupleImplControl =
    __tuple_impl<*mut Effect, *mut Control, __tuple_leaf<0, *mut Effect>, __tuple_leaf<1, *mut Control>>;

pub type TupleImplFeedbackSourceGrowFastElementsMode = __tuple_impl<
    GrowFastElementsMode,
    FeedbackSource,
    __tuple_leaf<0, GrowFastElementsMode>,
    __tuple_leaf<1, FeedbackSource>,
>;

pub type TupleImplDeoptimizeReasonMoveHeapObjectRef = __tuple_impl<
    *mut HeapObjectRef,
    *mut DeoptimizeReason,
    __tuple_leaf<0, *mut HeapObjectRef>,
    __tuple_leaf<1, *mut DeoptimizeReason>,
>;

pub type TupleImplDeoptimizeReasonHeapObjectRef_2 =
    __tuple_impl<HeapObjectRef, DeoptimizeReason, __tuple_leaf<0, HeapObjectRef>, __tuple_leaf<1, DeoptimizeReason>>;

pub type TupleImplDeoptimizeReasonRefInternalizedStringRef = __tuple_impl<
    *mut InternalizedStringRef,
    *mut DeoptimizeReason,
    __tuple_leaf<0, *mut InternalizedStringRef>,
    __tuple_leaf<1, *mut DeoptimizeReason>,
>;

pub type TupleImplDeoptimizeReasonInternalizedStringRef_2 = __tuple_impl<
    InternalizedStringRef,
    DeoptimizeReason,
    __tuple_leaf<0, InternalizedStringRef>,
    __tuple_leaf<1, DeoptimizeReason>,
>;

pub type TupleImplElementsKindRef = __tuple_impl<
    *mut JSTypedArrayRef,
    *mut ElementsKind,
    __tuple_leaf<0, *mut JSTypedArrayRef>,
    __tuple_leaf<1, *mut ElementsKind>,
>;

pub type TupleImplElementsKind =
    __tuple_impl<JSTypedArrayRef, ElementsKind, __tuple_leaf<0, JSTypedArrayRef>, __tuple_leaf<1, ElementsKind>>;

pub type TupleImplConvertReceiverMode = __tuple_impl<
    NativeContextRef,
    ConvertReceiverMode,
    __tuple_leaf<0, NativeContextRef>,
    __tuple_leaf<1, ConvertReceiverMode>,
>;

pub type TupleImplNodeNode_2 =
    __tuple_impl<*mut Node, *mut Node, __tuple_leaf<0, *mut Node>, __tuple_leaf<1, *mut Node>>;

pub type TupleImplI32ArgumentsLengthOpKind =
    __tuple_impl<ArgumentsLengthOpKind, i32, __tuple_leaf<0, ArgumentsLengthOpKind>, __tuple_leaf<1, i32>>;

pub type TupleImplI32AtomicWord32PairOpKind =
    __tuple_impl<AtomicWord32PairOpKind, i32, __tuple_leaf<0, AtomicWord32PairOpKind>, __tuple_leaf<1, i32>>;

pub type TupleImplBoolBlock = __tuple_impl<*mut Block, bool, __tuple_leaf<0, *mut Block>, __tuple_leaf<1, bool>>;

pub type TupleImplRegisterRepresentationComparisonOpKind = __tuple_impl<
    ComparisonOpKind,
    RegisterRepresentation,
    __tuple_leaf<0, ComparisonOpKind>,
    __tuple_leaf<1, RegisterRepresentation>,
>;

pub type TupleImplWord32ConstOrVWord32 = __tuple_impl<
    ConstOrV<Word32, u32>,
    ConstOrV<Word32, u32>,
    __tuple_leaf<0, ConstOrV<Word32, u32>>,
    __tuple_leaf<1, ConstOrV<Word32, u32>>,
>;

pub type TupleImplConstantOpStorage = __tuple_impl<
    ConstantOpKind,
    ConstantOpStorage,
    __tuple_leaf<0, ConstantOpKind>,
    __tuple_leaf<1, ConstantOpStorage>,
>;

pub type TupleImplInputAssumptionsUntaggedKind = __tuple_impl<
    ConvertJSPrimitiveToUntaggedOpUntaggedKind,
    ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    __tuple_leaf<0, ConvertJSPrimitiveToUntaggedOpUntaggedKind>,
    __tuple_leaf<1, ConvertJSPrimitiveToUntaggedOpInputAssumptions>,
>;

pub type TupleImplFeedbackSourceJSPrimitiveKind = __tuple_impl<
    ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
    FeedbackSource,
    __tuple_leaf<0, ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind>,
    __tuple_leaf<1, FeedbackSource>,
>;

pub type TupleImplConvertOpKind =
    __tuple_impl<ConvertOpKind, ConvertOpKind, __tuple_leaf<0, ConvertOpKind>, __tuple_leaf<1, ConvertOpKind>>;

pub type TupleImplFloatRepresentationFloatBinopOpKind = __tuple_impl<
    FloatBinopOpKind,
    FloatRepresentation,
    __tuple_leaf<0, FloatBinopOpKind>,
    __tuple_leaf<1, FloatRepresentation>,
>;

pub type TupleImplFloatRepresentationFloatUnaryOpKind = __tuple_impl<
    FloatUnaryOpKind,
    FloatRepresentation,
    __tuple_leaf<0, FloatUnaryOpKind>,
    __tuple_leaf<1, FloatRepresentation>,
>;

pub type TupleImplLazyDeoptOnThrowGenericBinopOpKind = __tuple_impl<
    GenericBinopOpKind,
    LazyDeoptOnThrow,
    __tuple_leaf<0, GenericBinopOpKind>,
    __tuple_leaf<1, LazyDeoptOnThrow>,
>;

pub type TupleImplLazyDeoptOnThrowGenericUnopOpKind = __tuple_impl<
    GenericUnopOpKind,
    LazyDeoptOnThrow,
    __tuple_leaf<0, GenericUnopOpKind>,
    __tuple_leaf<1, LazyDeoptOnThrow>,
>;

pub type TupleImplSimd128LoadPairDeinterleaveOpKind = __tuple_impl<
    LoadOpKind,
    Simd128LoadPairDeinterleaveOpKind,
    __tuple_leaf<0, LoadOpKind>,
    __tuple_leaf<1, Simd128LoadPairDeinterleaveOpKind>,
>;

pub type TupleImplAllocationType =
    __tuple_impl<NewArrayOpKind, AllocationType, __tuple_leaf<0, NewArrayOpKind>, __tuple_leaf<1, AllocationType>>;

pub type TupleImplFloatRepresentationNumericKind =
    __tuple_impl<NumericKind, FloatRepresentation, __tuple_leaf<0, NumericKind>, __tuple_leaf<1, FloatRepresentation>>;

pub type TupleImplInputAssumptionsObjectIsOpKind = __tuple_impl<
    ObjectIsOpKind,
    ObjectIsOpInputAssumptions,
    __tuple_leaf<0, ObjectIsOpKind>,
    __tuple_leaf<1, ObjectIsOpInputAssumptions>,
>;

pub type TupleImplBoolOpEffects = __tuple_impl<OpEffects, bool, __tuple_leaf<0, OpEffects>, __tuple_leaf<1, bool>>;

pub type TupleImplWordRepresentationOverflowCheckedBinopOpKind = __tuple_impl<
    OverflowCheckedBinopOpKind,
    WordRepresentation,
    __tuple_leaf<0, OverflowCheckedBinopOpKind>,
    __tuple_leaf<1, WordRepresentation>,
>;

pub type TupleImplWordRepresentationOverflowCheckedUnaryOpKind = __tuple_impl<
    OverflowCheckedUnaryOpKind,
    WordRepresentation,
    __tuple_leaf<0, OverflowCheckedUnaryOpKind>,
    __tuple_leaf<1, WordRepresentation>,
>;

pub type TupleImplWordRepresentationShiftOpKind =
    __tuple_impl<ShiftOpKind, WordRepresentation, __tuple_leaf<0, ShiftOpKind>, __tuple_leaf<1, WordRepresentation>>;

pub type TupleImplU8Simd128ExtractLaneOpKind =
    __tuple_impl<Simd128ExtractLaneOpKind, u8, __tuple_leaf<0, Simd128ExtractLaneOpKind>, __tuple_leaf<1, u8>>;

pub type TupleImplU8Simd128ReplaceLaneOpKind =
    __tuple_impl<Simd128ReplaceLaneOpKind, u8, __tuple_leaf<0, Simd128ReplaceLaneOpKind>, __tuple_leaf<1, u8>>;

pub type TupleImplU8Array = __tuple_impl<
    Simd128ShuffleOpKind,
    array<u8, 16>,
    __tuple_leaf<0, Simd128ShuffleOpKind>,
    __tuple_leaf<1, array<u8, 16>>,
>;

pub type TupleImplLazyDeoptOnThrowStringToCaseIntlOpKind = __tuple_impl<
    StringToCaseIntlOpKind,
    LazyDeoptOnThrow,
    __tuple_leaf<0, StringToCaseIntlOpKind>,
    __tuple_leaf<1, LazyDeoptOnThrow>,
>;

pub type TupleImplInputAssumptionsUntaggedKind_2 = __tuple_impl<
    TruncateJSPrimitiveToUntaggedOpUntaggedKind,
    TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    __tuple_leaf<0, TruncateJSPrimitiveToUntaggedOpUntaggedKind>,
    __tuple_leaf<1, TruncateJSPrimitiveToUntaggedOpInputAssumptions>,
>;

pub type TupleImplAny = __tuple_impl<V<Any>, V<Any>, __tuple_leaf<0, V<Any>>, __tuple_leaf<1, V<Any>>>;

pub type TupleImplWord32VWord32 =
    __tuple_impl<V<Word32>, V<Word32>, __tuple_leaf<0, V<Word32>>, __tuple_leaf<1, V<Word32>>>;

pub type TupleImplWordRepresentationWordBinopOpKind = __tuple_impl<
    WordBinopOpKind,
    WordRepresentation,
    __tuple_leaf<0, WordBinopOpKind>,
    __tuple_leaf<1, WordRepresentation>,
>;

pub type TupleImplWordRepresentationWordUnaryOpKind = __tuple_impl<
    WordUnaryOpKind,
    WordRepresentation,
    __tuple_leaf<0, WordUnaryOpKind>,
    __tuple_leaf<1, WordRepresentation>,
>;

pub type TupleImplNodeTypeMoveRegister =
    __tuple_impl<*mut Register, *mut u32, __tuple_leaf<0, *mut Register>, __tuple_leaf<1, *mut u32>>;

pub type TupleImplNodeTypeRegister = __tuple_impl<Register, NodeType, __tuple_leaf<0, Register>, __tuple_leaf<1, u32>>;

pub type TupleImplAbortReasonMove = __tuple_impl<
    *mut AssertCondition,
    *mut AbortReason,
    __tuple_leaf<0, *mut AssertCondition>,
    __tuple_leaf<1, *mut AbortReason>,
>;

pub type TupleImplDeoptimizeReasonMoveAssertCondition = __tuple_impl<
    *mut AssertCondition,
    *mut DeoptimizeReason,
    __tuple_leaf<0, *mut AssertCondition>,
    __tuple_leaf<1, *mut DeoptimizeReason>,
>;

pub type TupleImplAbortReason_2 =
    __tuple_impl<AssertCondition, AbortReason, __tuple_leaf<0, AssertCondition>, __tuple_leaf<1, AbortReason>>;

pub type TupleImplDeoptimizeReasonAssertCondition_2 = __tuple_impl<
    AssertCondition,
    DeoptimizeReason,
    __tuple_leaf<0, AssertCondition>,
    __tuple_leaf<1, DeoptimizeReason>,
>;

pub type TupleImplSmiTagged =
    __tuple_impl<*mut Input, *mut TaggedSmi, __tuple_leaf<0, *mut Input>, __tuple_leaf<1, *mut TaggedSmi>>;

pub type TupleImplInputMoveInput_2 =
    __tuple_impl<*mut Input, *mut Input, __tuple_leaf<0, *mut Input>, __tuple_leaf<1, *mut Input>>;

pub type TupleImplU32Input = __tuple_impl<Input, u32, __tuple_leaf<0, Input>, __tuple_leaf<1, u32>>;

pub type TupleImplSmiTagged_2 = __tuple_impl<Input, TaggedSmi, __tuple_leaf<0, Input>, __tuple_leaf<1, TaggedSmi>>;

pub type TupleImplInput = __tuple_impl<Input, Input, __tuple_leaf<0, Input>, __tuple_leaf<1, Input>>;

pub type TupleImplCheckDerivedConstructResultMove = __tuple_impl<
    *mut *mut MaglevAssembler,
    *mut *mut CheckDerivedConstructResult,
    __tuple_leaf<0, *mut *mut MaglevAssembler>,
    __tuple_leaf<1, *mut *mut CheckDerivedConstructResult>,
>;

pub type TupleImplThrowIfNotCallableMove = __tuple_impl<
    *mut *mut MaglevAssembler,
    *mut *mut ThrowIfNotCallable,
    __tuple_leaf<0, *mut *mut MaglevAssembler>,
    __tuple_leaf<1, *mut *mut ThrowIfNotCallable>,
>;

pub type TupleImplThrowIfNotSuperConstructorMove = __tuple_impl<
    *mut *mut MaglevAssembler,
    *mut *mut ThrowIfNotSuperConstructor,
    __tuple_leaf<0, *mut *mut MaglevAssembler>,
    __tuple_leaf<1, *mut *mut ThrowIfNotSuperConstructor>,
>;

pub type TupleImplThrowReferenceErrorIfTdzHoleMove = __tuple_impl<
    *mut *mut MaglevAssembler,
    *mut *mut ThrowReferenceErrorIfTdzHole,
    __tuple_leaf<0, *mut *mut MaglevAssembler>,
    __tuple_leaf<1, *mut *mut ThrowReferenceErrorIfTdzHole>,
>;

pub type TupleImplThrowSuperAlreadyCalledIfNotTdzHoleMove = __tuple_impl<
    *mut *mut MaglevAssembler,
    *mut *mut ThrowSuperAlreadyCalledIfNotTdzHole,
    __tuple_leaf<0, *mut *mut MaglevAssembler>,
    __tuple_leaf<1, *mut *mut ThrowSuperAlreadyCalledIfNotTdzHole>,
>;

pub type TupleImplThrowSuperNotCalledIfTdzHoleMove = __tuple_impl<
    *mut *mut MaglevAssembler,
    *mut *mut ThrowSuperNotCalledIfTdzHole,
    __tuple_leaf<0, *mut *mut MaglevAssembler>,
    __tuple_leaf<1, *mut *mut ThrowSuperNotCalledIfTdzHole>,
>;

pub type TupleImplCheckDerivedConstructResult = __tuple_impl<
    *mut MaglevAssembler,
    *mut CheckDerivedConstructResult,
    __tuple_leaf<0, *mut MaglevAssembler>,
    __tuple_leaf<1, *mut CheckDerivedConstructResult>,
>;

pub type TupleImplThrowIfNotCallable = __tuple_impl<
    *mut MaglevAssembler,
    *mut ThrowIfNotCallable,
    __tuple_leaf<0, *mut MaglevAssembler>,
    __tuple_leaf<1, *mut ThrowIfNotCallable>,
>;

pub type TupleImplThrowIfNotSuperConstructor = __tuple_impl<
    *mut MaglevAssembler,
    *mut ThrowIfNotSuperConstructor,
    __tuple_leaf<0, *mut MaglevAssembler>,
    __tuple_leaf<1, *mut ThrowIfNotSuperConstructor>,
>;

pub type TupleImplThrowReferenceErrorIfTdzHole = __tuple_impl<
    *mut MaglevAssembler,
    *mut ThrowReferenceErrorIfTdzHole,
    __tuple_leaf<0, *mut MaglevAssembler>,
    __tuple_leaf<1, *mut ThrowReferenceErrorIfTdzHole>,
>;

pub type TupleImplThrowSuperAlreadyCalledIfNotTdzHole = __tuple_impl<
    *mut MaglevAssembler,
    *mut ThrowSuperAlreadyCalledIfNotTdzHole,
    __tuple_leaf<0, *mut MaglevAssembler>,
    __tuple_leaf<1, *mut ThrowSuperAlreadyCalledIfNotTdzHole>,
>;

pub type TupleImplThrowSuperNotCalledIfTdzHole = __tuple_impl<
    *mut MaglevAssembler,
    *mut ThrowSuperNotCalledIfTdzHole,
    __tuple_leaf<0, *mut MaglevAssembler>,
    __tuple_leaf<1, *mut ThrowSuperNotCalledIfTdzHole>,
>;

pub type TupleImplI32ValueNode =
    __tuple_impl<*mut ValueNode, i32, __tuple_leaf<0, *mut ValueNode>, __tuple_leaf<1, i32>>;

pub type TupleImplNodeZoneLabelRef = __tuple_impl<
    ZoneLabelRef,
    *mut maglev_ir::Node,
    __tuple_leaf<0, ZoneLabelRef>,
    __tuple_leaf<1, *mut maglev_ir::Node>,
>;

pub type TupleImplU32StandardCharacterSet =
    __tuple_impl<StandardCharacterSet, u32, __tuple_leaf<0, i8>, __tuple_leaf<1, u32>>;

pub type TupleImplLabelStandardCharacterSet =
    __tuple_impl<StandardCharacterSet, *mut Label, __tuple_leaf<0, i8>, __tuple_leaf<1, *mut Label>>;

pub type TupleImplTrapIdValueType = __tuple_impl<ValueType, TrapId, __tuple_leaf<0, ValueType>, __tuple_leaf<1, i32>>;

pub type TupleImplFnRef = __tuple_impl<
    *mut Option<unsafe extern "C" fn()>,
    *mut Option<unsafe extern "C" fn()>,
    TupleLeafFnRef<0>,
    TupleLeafFnRef<1>,
>;

impl<_Tp0: Copy, _Tp1: Copy> Destroy_5_2 for __tuple_impl<_Tp0, _Tp1, __tuple_leaf<0, _Tp0>, __tuple_leaf<1, _Tp1>>
where
    _Tp1: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
    _Tp0: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) {
        __tuple_impl::<_Tp0, _Tp1, __tuple_leaf<0, _Tp0>, __tuple_leaf<1, _Tp1>>::destroy(this)
    }
}

impl<_Tp1: Copy> __tuple_impl<rt::MemberFn, _Tp1, __tuple_leaf<0, rt::MemberFn>, __tuple_leaf<1, _Tp1>> {
    #[inline]
    pub unsafe fn with___forward_args_member(p1: __forward_args, __args: *mut rt::MemberFn, __args_2: _Tp1) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, rt::MemberFn>::with_t_3(__args),
            base___tuple_leaf_: __tuple_leaf::<1, _Tp1>::with_t(__args_2),
            _of: std::marker::PhantomData,
        }
    }
}

impl TupleImplI32Str {
    #[inline]
    pub unsafe fn with___forward_args_i8<const N: usize>(
        p1: __forward_args,
        __args: *const [i8; N],
        __args_2: i32,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, *const i8>::with_t_i8::<N>(__args),
            base___tuple_leaf_: __tuple_leaf::<1, i32>::with_t(__args_2),
            _of: std::marker::PhantomData,
        }
    }
}

impl<_Tp0: Copy, T: Copy, U: Copy>
    __tuple_impl<_Tp0, ElementOfImpl<T, U>, __tuple_leaf<0, _Tp0>, __tuple_leaf<1, ElementOfImpl<T, U>>>
{
    #[inline]
    pub unsafe fn construct_with_forward_args_element_of_impl(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut _Tp0,
        __args_2: *mut ElementOfImpl<T, U>,
    ) where
        _Tp0: memory_pool::ConstructMove<*mut _Tp0, 0, (), (), (), (), (), (), (), (), (), ()>,
        __policy_func<unsafe fn(*mut U, *const __policy_storage)>: functional::NewMove,
        U: NewWithZone<*mut U, (), false, (), (), false>,
    {
        __tuple_leaf::<0, _Tp0>::construct_with_t(this as *mut __tuple_leaf<0, _Tp0>, __args);
        __tuple_leaf::<1, ElementOfImpl<T, U>>::construct_with_t_2(
            rt::base_after::<__tuple_leaf<0, _Tp0>, _, _>(this),
            __args_2,
        );
    }
}

impl<_Tp0: Copy> __tuple_impl<_Tp0, _Tp0, __tuple_leaf<0, _Tp0>, __tuple_leaf<1, _Tp0>> {
    #[inline]
    pub unsafe fn construct_with___forward_args_3(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut _Tp0,
        __args_2: *mut _Tp0,
    ) where
        _Tp0: memory_pool::ConstructMove<*mut _Tp0, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        __tuple_leaf::<0, _Tp0>::construct_with_t(this as *mut __tuple_leaf<0, _Tp0>, __args);
        __tuple_leaf::<1, _Tp0>::construct_with_t(&raw mut (*this).base___tuple_leaf_, __args_2);
    }

    #[inline]
    pub unsafe fn construct_copy_2(this: *mut Self, other: *const Self)
    where
        _Tp0: memory_pool::ConstructMove<*const _Tp0, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        __tuple_leaf::<0, _Tp0>::construct_copy(
            this as *mut __tuple_leaf<0, _Tp0>,
            other as *const __tuple_leaf<0, _Tp0>,
        );
        __tuple_leaf::<1, _Tp0>::construct_copy(
            &raw mut (*this).base___tuple_leaf_,
            &raw const (*other).base___tuple_leaf_,
        );
    }

    #[inline]
    pub unsafe fn construct_move_4(this: *mut Self, other: *mut Self)
    where
        _Tp0: memory_pool::ConstructMove<*mut _Tp0, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        __tuple_leaf::<0, _Tp0>::construct_move(
            this as *mut __tuple_leaf<0, _Tp0>,
            other as *mut __tuple_leaf<0, _Tp0>,
        );
        __tuple_leaf::<1, _Tp0>::construct_move(
            &raw mut (*this).base___tuple_leaf_,
            &raw mut (*other).base___tuple_leaf_,
        );
    }
}

impl<_Tp1: Copy> __tuple_impl<usize, _Tp1, __tuple_leaf<0, usize>, __tuple_leaf<1, _Tp1>> {
    #[inline]
    pub unsafe fn new_copy_2(other: *const Self) -> Self
    where
        _Tp1: NewWithZone<*const _Tp1, (), false, (), (), false>,
    {
        Self {
            base___tuple_leaf: (*other).base___tuple_leaf,
            base___tuple_leaf_: __tuple_leaf::<1, _Tp1>::new_copy::<()>(&raw const (*other).base___tuple_leaf_),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_move_3(other: *mut Self) -> Self
    where
        _Tp1: NewWithZone<*mut _Tp1, (), false, (), (), false>,
    {
        Self {
            base___tuple_leaf: (*other).base___tuple_leaf,
            base___tuple_leaf_: __tuple_leaf::<1, _Tp1>::new_move(&raw mut (*other).base___tuple_leaf_),
            _of: std::marker::PhantomData,
        }
    }
}

rt::forward!(TupleImplLoopLabel as ConstructI32_2<bool, *mut LoopLabel_2, assembler::Label<LabelBase_2<false>>, *mut bool>: construct(this: *mut Self, p1: __forward_args, __args: bool, __args_2: *mut LoopLabel_2, __args_3: *mut assembler::Label<LabelBase_2<false>>) = Self::construct_with___forward_args_bool);

impl<_Tp0: Copy, _Tp1: Copy> Construct<_Tp0, _Tp1>
    for __tuple_impl<_Tp0, _Tp1, __tuple_leaf<0, _Tp0>, __tuple_leaf<1, _Tp1>>
where
    _Tp0: memory_pool::ConstructMove<*mut _Tp0, 0, (), (), (), (), (), (), (), (), (), ()>,
    _Tp1: memory_pool::ConstructMove<*mut _Tp1, 0, (), (), (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: __forward_args, __args: *mut _Tp0, __args_2: *mut _Tp1) {
        __tuple_impl::<_Tp0, _Tp1, __tuple_leaf<0, _Tp0>, __tuple_leaf<1, _Tp1>>::construct_with___forward_args(
            this, p1, __args, __args_2,
        )
    }
}

impl<_Tp0: Copy, _Tp1: Copy> ConstructCopy_4_2
    for __tuple_impl<_Tp0, _Tp1, __tuple_leaf<0, _Tp0>, __tuple_leaf<1, _Tp1>>
where
    _Tp0: memory_pool::ConstructMove<*const _Tp0, 0, (), (), (), (), (), (), (), (), (), ()>,
    _Tp1: memory_pool::ConstructMove<*const _Tp1, 0, (), (), (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        __tuple_impl::<_Tp0, _Tp1, __tuple_leaf<0, _Tp0>, __tuple_leaf<1, _Tp1>>::construct_copy(this, other)
    }
}

impl<_Tp0: Copy, _Tp1: Copy> ConstructMove_4 for __tuple_impl<_Tp0, _Tp1, __tuple_leaf<0, _Tp0>, __tuple_leaf<1, _Tp1>>
where
    _Tp0: memory_pool::ConstructMove<*mut _Tp0, 0, (), (), (), (), (), (), (), (), (), ()>,
    _Tp1: memory_pool::ConstructMove<*mut _Tp1, 0, (), (), (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        __tuple_impl::<_Tp0, _Tp1, __tuple_leaf<0, _Tp0>, __tuple_leaf<1, _Tp1>>::construct_move(this, other)
    }
}

pub trait Destroy_5_2: Sized {
    unsafe fn destroy(this: *mut Self);
}

pub trait Destroy_6: Sized {
    unsafe fn destroy(this: *mut Self);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tuple_2<_Tp0, _Tp1> {
    pub __base: __tuple_impl<_Tp0, _Tp1, __tuple_leaf<0, _Tp0>, __tuple_leaf<1, _Tp1>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleMemberCanonicalEquality {
    pub __base: TupleImplCanonicalEquality,
}

impl<_Tp0: Copy, _Tp1: Copy, _Tp2: Copy> tuple<_Tp0, _Tp1, _Tp2> {
    #[inline]
    pub unsafe fn construct_with_3_u<T: Copy, U: Copy, _Up0: Copy>(this: *mut Self, __u: T, __u_2: U, __u_3: *mut _Tp2)
    where
        __tuple_impl_3<_Tp0, _Tp1, _Tp2>: ConstructI32_2<T, U, _Tp2, _Up0>,
    {
        <__tuple_impl_3<_Tp0, _Tp1, _Tp2> as ConstructI32_2<T, U, _Tp2, _Up0>>::construct(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
            __u_2,
            __u_3,
        );
    }
}

impl<T: Copy> TupleBoolV<V<T>> {
    #[inline]
    pub unsafe fn new(__u: bool, __u_2: V<T>) -> Self {
        Self {
            __base: __tuple_impl::<bool, V<T>, __tuple_leaf<0, bool>, __tuple_leaf<1, V<T>>>::with___forward_args(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
            ),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleBoolV<_Tp1> {
    pub __base: __tuple_impl<bool, _Tp1, __tuple_leaf<0, bool>, __tuple_leaf<1, _Tp1>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleI8I8 {
    pub __base: TupleImplI8_2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tuple_2_2<_Tp0, _Tp1> {
    pub __base: __tuple_impl<_Tp0, _Tp1, __tuple_leaf<0, _Tp0>, __tuple_leaf<1, _Tp1>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tuple_2_3<_Tp0, _Tp1> {
    pub __base: __tuple_impl<_Tp0, _Tp1, __tuple_leaf<0, _Tp0>, __tuple_leaf<1, _Tp1>>,
}

pub type TupleArrayType = tuple_4<*const struct_types::ArrayType, bool, optional<u8>, SharedFlag>;

pub type TupleStructTypeBool =
    tuple_6<*const struct_types::StructType, ModuleTypeIndex, i32, bool, CheckForNull, optional<u8>>;

pub type TupleStructTypeCheckForNull = tuple_7<
    *const struct_types::StructType,
    ModuleTypeIndex,
    i32,
    CheckForNull,
    optional<u8>,
    WriteBarrierKind,
    StructSetOpKind,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleElementOfImplArbitraryImpl<_Tp0, _Tp1> {
    pub __base: __tuple_impl<_Tp0, _Tp1, __tuple_leaf<0, _Tp0>, __tuple_leaf<1, _Tp1>>,
}

impl<_Tp0: Copy> TupleVector<_Tp0> {
    #[inline]
    pub unsafe fn destroy_field_type(this: *mut Self)
    where
        _Tp0: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
    {
        TupleImplUsize::<_Tp0>::destroy(&raw mut (*this).__base);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, __u: *mut _Tp0)
    where
        _Tp0: memory_pool::ConstructMove<*mut _Tp0, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        TupleImplUsize::<_Tp0>::construct_with___forward_args(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
        );
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self)
    where
        _Tp0: memory_pool::ConstructMove<*const _Tp0, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        TupleImplUsize::<_Tp0>::construct_copy(&raw mut (*this).__base, &raw const (*other).__base);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self)
    where
        _Tp0: memory_pool::ConstructMove<*mut _Tp0, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        TupleImplUsize::<_Tp0>::construct_move(&raw mut (*this).__base, &raw mut (*other).__base);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tuple_2_4<_Tp0, _Tp1> {
    pub __base: __tuple_impl<_Tp0, _Tp1, __tuple_leaf<0, _Tp0>, __tuple_leaf<1, _Tp1>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleListList<_Tp0> {
    pub __base: __tuple_impl<_Tp0, _Tp0, __tuple_leaf<0, _Tp0>, __tuple_leaf<1, _Tp0>>,
}

impl<T: Copy> TupleListList<list<T, allocator<T>>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        __tuple_impl::<
            list<T, allocator<T>>,
            list<T, allocator<T>>,
            __tuple_leaf<0, list<T, allocator<T>>>,
            __tuple_leaf<1, list<T, allocator<T>>>,
        >::destroy_3(&raw mut (*this).__base);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, __u: *mut list<T, allocator<T>>, __u_2: *mut list<T, allocator<T>>) {
        __tuple_impl::<
            list<T, allocator<T>>,
            list<T, allocator<T>>,
            __tuple_leaf<0, list<T, allocator<T>>>,
            __tuple_leaf<1, list<T, allocator<T>>>,
        >::construct_with___forward_args_3(&raw mut (*this).__base, __forward_args { _empty: 0 }, __u, __u_2);
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self)
    where
        list<T, allocator<T>>:
            memory_pool::ConstructMove<*const list<T, allocator<T>>, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        __tuple_impl::<
            list<T, allocator<T>>,
            list<T, allocator<T>>,
            __tuple_leaf<0, list<T, allocator<T>>>,
            __tuple_leaf<1, list<T, allocator<T>>>,
        >::construct_copy_2(&raw mut (*this).__base, &raw const (*other).__base);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        __tuple_impl::<
            list<T, allocator<T>>,
            list<T, allocator<T>>,
            __tuple_leaf<0, list<T, allocator<T>>>,
            __tuple_leaf<1, list<T, allocator<T>>>,
        >::construct_move_4(&raw mut (*this).__base, &raw mut (*other).__base);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleOptionalOptional<_Tp0, _Tp1> {
    pub __base: __tuple_impl<_Tp0, _Tp1, __tuple_leaf<0, _Tp0>, __tuple_leaf<1, _Tp1>>,
}

impl<T: Copy, U: Copy>
    TupleOptionalOptional<
        optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>,
        optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>,
    >
{
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        U: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
        T: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
    {
        __tuple_impl::<
            optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>,
            optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>,
            __tuple_leaf<0, optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>>,
            __tuple_leaf<1, optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>>,
        >::destroy_2(&raw mut (*this).__base);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __base: __tuple_impl::<
                optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>,
                optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>,
                __tuple_leaf<0, optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>>,
                __tuple_leaf<1, optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>>,
            >::new(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleOptionalOptional_3<_Tp0, _Tp1> {
    pub __base: __tuple_impl<_Tp0, _Tp1, __tuple_leaf<0, _Tp0>, __tuple_leaf<1, _Tp1>>,
}

impl<T: Copy>
    TupleOptionalOptional<
        optional_2<
            list<T, allocator<T>>,
            __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
        >,
        optional_2<
            list<T, allocator<T>>,
            __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) {
        __tuple_impl::<
            optional_2<
                list<T, allocator<T>>,
                __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
            >,
            optional_2<
                list<T, allocator<T>>,
                __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
            >,
            __tuple_leaf<
                0,
                optional_2<
                    list<T, allocator<T>>,
                    __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
                >,
            >,
            __tuple_leaf<
                1,
                optional_2<
                    list<T, allocator<T>>,
                    __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
                >,
            >,
        >::destroy_3(&raw mut (*this).__base);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleOptionalOptional_2<_Tp0, _Tp1> {
    pub __base: __tuple_impl<_Tp0, _Tp1, __tuple_leaf<0, _Tp0>, __tuple_leaf<1, _Tp1>>,
}

impl<T: Copy, U: Copy>
    TupleOptionalOptional_2<optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>, optional<U>>
{
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        T: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
    {
        __tuple_impl::<
            optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>,
            optional<U>,
            __tuple_leaf<0, optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>>,
            __tuple_leaf<1, optional<U>>,
        >::destroy_4(&raw mut (*this).__base);
    }

    #[inline]
    pub unsafe fn new() -> Self
    where
        __tuple_leaf<1, optional<U>>: New,
    {
        Self {
            __base: __tuple_impl::<
                optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>,
                optional<U>,
                __tuple_leaf<0, optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>>,
                __tuple_leaf<1, optional<U>>,
            >::new(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleMatcherMatcher<_Tp0, _Tp1> {
    pub __base: __tuple_impl<_Tp0, _Tp1, __tuple_leaf<0, _Tp0>, __tuple_leaf<1, _Tp1>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleParamGeneratorParamGenerator<_Tp0, _Tp1> {
    pub __base: __tuple_impl<_Tp0, _Tp1, __tuple_leaf<0, _Tp0>, __tuple_leaf<1, _Tp1>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleParamIterator<_Tp0, _Tp1> {
    pub __base: __tuple_impl<_Tp0, _Tp1, __tuple_leaf<0, _Tp0>, __tuple_leaf<1, _Tp1>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleI8Array<_Tp0, _Tp1> {
    pub __base: __tuple_impl<_Tp0, _Tp1, __tuple_leaf<0, _Tp0>, __tuple_leaf<1, _Tp1>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleFeedbackVectorFeedbackVector<A01> {
    pub __base:
        __tuple_impl<Handle<FeedbackVector>, A01, __tuple_leaf<0, Handle<FeedbackVector>>, __tuple_leaf<1, A01>>,
}

pub type TupleBinOpStructType =
    tuple_6<AtomicRMWOpBinOp, *const struct_types::StructType, ModuleTypeIndex, i32, CheckForNull, AtomicMemoryOrder>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleVV<_Tp0> {
    pub __base: __tuple_impl<_Tp0, _Tp0, __tuple_leaf<0, _Tp0>, __tuple_leaf<1, _Tp0>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleMemberPtr<_Tp1> {
    pub __base: __tuple_impl<rt::MemberFn, _Tp1, __tuple_leaf<0, rt::MemberFn>, __tuple_leaf<1, _Tp1>>,
}

impl<T: Copy, U: Copy> TupleOptionalOptional_3<optional<T>, optional<U>> {
    #[inline]
    pub unsafe fn new() -> Self
    where
        __tuple_leaf<0, optional<T>>: New,
        __tuple_leaf<1, optional<U>>: New,
    {
        Self { __base: __tuple_impl::<optional<T>, optional<U>, __tuple_leaf<0, optional<T>>, __tuple_leaf<1, optional<U>>>::new() }
    }
}

impl<T: Copy, U: Copy> tuple_2_2<*const T, *const U> {
    #[inline]
    pub unsafe fn new(__t: *const T, __t_2: *const U) -> Self {
        Self { __base: __tuple_impl::<*const T, *const U, __tuple_leaf<0, *const T>, __tuple_leaf<1, *const U>>::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }

    #[inline]
    pub unsafe fn new_0(__u: *const T, __u_2: *const U) -> Self {
        Self { __base: __tuple_impl::<*const T, *const U, __tuple_leaf<0, *const T>, __tuple_leaf<1, *const U>>::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl<T: Copy, U: Copy> tuple_2<*mut T, *mut U> {
    #[inline]
    pub unsafe fn new(__t: *mut T, __t_2: *mut U) -> Self {
        Self {
            __base:
                __tuple_impl::<*mut T, *mut U, __tuple_leaf<0, *mut T>, __tuple_leaf<1, *mut U>>::with___forward_args(
                    __forward_args { _empty: 0 },
                    __t,
                    __t_2,
                ),
        }
    }

    #[inline]
    pub unsafe fn new_0(__u: *mut T, __u_2: *mut U) -> Self {
        Self {
            __base:
                __tuple_impl::<*mut T, *mut U, __tuple_leaf<0, *mut T>, __tuple_leaf<1, *mut U>>::with___forward_args(
                    __forward_args { _empty: 0 },
                    __u,
                    __u_2,
                ),
        }
    }
}

impl<T: Copy> TupleFeedbackVectorFeedbackVector<transform_view<T>> {
    #[inline]
    pub unsafe fn new(__t: Handle<FeedbackVector>, __t_2: transform_view<T>) -> Self {
        Self {
            __base: __tuple_impl::<
                Handle<FeedbackVector>,
                transform_view<T>,
                __tuple_leaf<0, Handle<FeedbackVector>>,
                __tuple_leaf<1, transform_view<T>>,
            >::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2),
        }
    }
}

impl TupleMemberCanonicalEquality {
    #[inline]
    pub unsafe fn new(__u: *mut rt::MemberFn, __u_2: *const CanonicalEquality) -> Self {
        Self {
            __base: TupleImplCanonicalEquality::with___forward_args_member(__forward_args { _empty: 0 }, __u, __u_2),
        }
    }
}

impl<T: Copy, _Up1: Copy> tuple_2_3<*const T, *mut _Up1> {
    #[inline]
    pub unsafe fn with_u(__u: *const T, __u_2: *mut _Up1) -> Self {
        Self { __base: __tuple_impl::<*const T, *mut _Up1, __tuple_leaf<0, *const T>, __tuple_leaf<1, *mut _Up1>>::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl TupleU32Label {
    #[inline]
    pub unsafe fn new(__u: u32, __u_2: *mut Label) -> Self {
        Self { __base: TupleImplLabelU32::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl TupleU16Label {
    #[inline]
    pub unsafe fn new(__u: u16, __u_2: *mut Label) -> Self {
        Self { __base: TupleImplLabelU16::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl<const N: usize, T: Copy> TupleI8Array<FormattedStringPartI8<[i8; N]>, FormattedStringPart<T>> {
    #[inline]
    pub unsafe fn new(__u: FormattedStringPartI8<[i8; N]>, __u_2: FormattedStringPart<T>) -> Self {
        Self {
            __base: __tuple_impl::<
                FormattedStringPartI8<[i8; N]>,
                FormattedStringPart<T>,
                __tuple_leaf<0, FormattedStringPartI8<[i8; N]>>,
                __tuple_leaf<1, FormattedStringPart<T>>,
            >::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2),
        }
    }
}

impl<T: Copy> TupleVV<V<T>> {
    #[inline]
    pub unsafe fn with_2_u(__u: V<T>, __u_2: V<T>) -> Self {
        Self {
            __base: __tuple_impl::<V<T>, V<T>, __tuple_leaf<0, V<T>>, __tuple_leaf<1, V<T>>>::with___forward_args(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
            ),
        }
    }
}

impl TupleValueNode {
    #[inline]
    pub unsafe fn new(__u: *mut ValueNode, __u_2: i32) -> Self {
        Self { __base: TupleImplI32ValueNode::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl TupleStandardCharacterSetLabel {
    #[inline]
    pub unsafe fn new(__u: StandardCharacterSet, __u_2: *mut Label) -> Self {
        Self {
            __base: TupleImplLabelStandardCharacterSet::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2),
        }
    }
}

impl<T: Copy> TupleMemberPtr<*mut T> {
    #[inline]
    pub unsafe fn new(__u: *mut rt::MemberFn, __u_2: *mut T) -> Self {
        Self { __base: __tuple_impl::<rt::MemberFn, *mut T, __tuple_leaf<0, rt::MemberFn>, __tuple_leaf<1, *mut T>>::with___forward_args_member(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

pub trait ConstructI32_2<T, U, _Tp2, _Args0>: Sized {
    unsafe fn construct(this: *mut Self, p1: __forward_args, __args: T, __args_2: U, __args_3: *mut _Tp2);
}

pub trait Construct<_Tp0, _Tp1>: Sized {
    unsafe fn construct(this: *mut Self, p1: __forward_args, __args: *mut _Tp0, __args_2: *mut _Tp1);
}

impl<T: Copy, U: Copy, V: Copy> ConstructBool<*mut ElementOfImpl<T>, *mut ElementOfImpl<U>, V, ElementOfImpl<T>>
    for tuple<ElementOfImpl<T>, ElementOfImpl<U>, V>
where
    __tuple_impl_3<ElementOfImpl<T>, ElementOfImpl<U>, V>:
        ConstructI32_2<*mut ElementOfImpl<T>, *mut ElementOfImpl<U>, V, ElementOfImpl<T>>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, __u: *mut ElementOfImpl<T>, __u_2: *mut ElementOfImpl<U>, __u_3: *mut V) {
        tuple::<ElementOfImpl<T>, ElementOfImpl<U>, V>::construct_with_3_u::<
            *mut ElementOfImpl<T>,
            *mut ElementOfImpl<U>,
            ElementOfImpl<T>,
        >(this, __u, __u_2, __u_3)
    }
}

pub trait ConstructCopy_4_2: Sized {
    unsafe fn construct_copy(this: *mut Self, other: *const Self);
}

pub trait ConstructMove_4: Sized {
    unsafe fn construct_move(this: *mut Self, other: *mut Self);
}

#[inline]
pub unsafe fn get_mut_vector<_Tp0: Copy>(__t: *mut TupleVector<_Tp0>) -> *mut _Tp0 {
    __tuple_leaf::<0, _Tp0>::get_mut(&raw mut (*__t).__base as *mut __tuple_leaf<0, _Tp0>)
}

rt::forward!(*mut TupleArrayType as template_utils::Get<*mut *const struct_types::ArrayType, 0, *const struct_types::ArrayType, bool, optional<u8>, SharedFlag, 0>: get(__t: Self) -> *mut *const struct_types::ArrayType = get_mut_0_tuple::<*const struct_types::ArrayType, bool, optional<u8>, SharedFlag>);

rt::forward!(*mut TupleStructType as GetStructType<*const struct_types::StructType, ModuleTypeIndex>: get(__t: Self) -> *mut *const struct_types::StructType = get_mut_struct_type_0);

impl<_Tp0: Copy> GetOperation<*mut _Tp0, _Tp0> for *mut TupleVector<_Tp0> {
    #[inline(always)]
    unsafe fn get(__t: Self) -> *mut _Tp0 { get_mut_vector::<_Tp0>(__t) }
}

rt::forward!(*mut TupleArrayType as template_utils::Get<*mut bool, 1, *const struct_types::ArrayType, bool, optional<u8>, SharedFlag, 0>: get(__t: Self) -> *mut bool = get_mut_1_tuple::<*const struct_types::ArrayType, bool, optional<u8>, SharedFlag>);

rt::forward!(*mut TupleStructType as GetStructType_2<ModuleTypeIndex, *const struct_types::StructType>: get(__t: Self) -> *mut ModuleTypeIndex = get_mut_struct_type_1);

rt::forward!(*mut TupleArrayType as template_utils::Get<*mut optional<u8>, 2, *const struct_types::ArrayType, bool, optional<u8>, SharedFlag, 0>: get(__t: Self) -> *mut optional<u8> = get_mut_2_tuple::<*const struct_types::ArrayType, bool, optional<u8>, SharedFlag>);

rt::forward!(*mut TupleArrayType as template_utils::Get<*mut SharedFlag, 3, *const struct_types::ArrayType, bool, optional<u8>, SharedFlag, 0>: get(__t: Self) -> *mut SharedFlag = get_mut_3_tuple::<*const struct_types::ArrayType, bool, optional<u8>, SharedFlag>);

#[inline]
pub unsafe fn get_copy_vector<_Tp0: Copy>(__t: *const TupleVector<_Tp0>) -> *const _Tp0 {
    __tuple_leaf::<0, _Tp0>::get(&raw const (*__t).__base as *const __tuple_leaf<0, _Tp0>)
}

rt::forward!(*const TupleArrayType as template_utils::Get<*const *const struct_types::ArrayType, 0, *const struct_types::ArrayType, bool, optional<u8>, SharedFlag, 0>: get(__t: Self) -> *const *const struct_types::ArrayType = get_copy_0_3::<*const struct_types::ArrayType, bool, optional<u8>, SharedFlag>);

rt::forward!(*const TupleArrayType as template_utils::Get<*const bool, 1, *const struct_types::ArrayType, bool, optional<u8>, SharedFlag, 0>: get(__t: Self) -> *const bool = get_copy_1_3::<*const struct_types::ArrayType, bool, optional<u8>, SharedFlag>);

rt::forward!(*const TupleArrayType as template_utils::Get<*const optional<u8>, 2, *const struct_types::ArrayType, bool, optional<u8>, SharedFlag, 0>: get(__t: Self) -> *const optional<u8> = get_copy_2_tuple::<*const struct_types::ArrayType, bool, optional<u8>, SharedFlag>);

rt::forward!(*const TupleArrayType as template_utils::Get<*const SharedFlag, 3, *const struct_types::ArrayType, bool, optional<u8>, SharedFlag, 0>: get(__t: Self) -> *const SharedFlag = get_copy_3_2::<*const struct_types::ArrayType, bool, optional<u8>, SharedFlag>);

#[inline]
pub unsafe fn __apply_tuple_impl_resolve_all_closure<T: Copy, const N: usize, U: Copy, V: Copy>(
    __f: *mut ResolveAllClosure<T, tuple<index::V<Object>, ConstOrV<WordWithBits<N>, U>, ConstOrV<Word32, u32>>>,
    __t: *const tuple<index::V<Object>, ConstOrV<WordWithBits<N>, U>, ConstOrV<Word32, u32>>,
    p3: integer_sequence<usize>,
) -> tuple<index::V<Object>, index::V<WordWithBits<N>>, index::V<Word32>>
where
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, V>>>>:
        Resolve<WordWithBits<N>, U> + Resolve<Word32, u32>,
{
    __invoke_7::<
        ResolveAllClosure<T, tuple<index::V<Object>, ConstOrV<WordWithBits<N>, U>, ConstOrV<Word32, u32>>>,
        index::V<Object>,
        *const ConstOrV<WordWithBits<N>, U>,
        *const ConstOrV<Word32, u32>,
        tuple<index::V<Object>, index::V<WordWithBits<N>>, index::V<Word32>>,
        index::V<Object>,
        ConstOrV<WordWithBits<N>, U>,
        ConstOrV<Word32, u32>,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        V,
    >(
        __f,
        *get_copy_0_tuple::<index::V<Object>, ConstOrV<WordWithBits<N>, U>, ConstOrV<Word32, u32>>(__t),
        get_copy_1_tuple::<index::V<Object>, ConstOrV<WordWithBits<N>, U>, ConstOrV<Word32, u32>>(__t),
        get_copy_2_2::<index::V<Object>, ConstOrV<WordWithBits<N>, U>, ConstOrV<Word32, u32>>(__t),
    )
}

#[inline]
pub unsafe fn __apply_tuple_impl_wasm_call_builtin_through_jumptable_closure<T: Copy, U: Copy>(
    ret: *mut SmallVector<OpIndex, 1>,
    __f: *mut WasmCallBuiltinThroughJumptableClosure<ReducerBase<GraphEmitter<StackBottom<T, U>>>>,
    __t: *const TupleV<V<String>>,
    p3: integer_sequence_1,
) {
    __invoke_move_7::<
        SmallVector<OpIndex, 1>,
        WasmCallBuiltinThroughJumptableClosure<ReducerBase<GraphEmitter<StackBottom<T, U>>>>,
        V<String>,
        *const V<String>,
        (),
    >(ret, __f, *get_copy_v_tuple::<String>(__t));
}

#[inline]
pub unsafe fn __apply_tuple_impl_push_arguments_for_builtin_closure<
    T: Copy,
    U: Copy,
    V: Copy,
    const N: i32,
    const M: usize,
>(
    __f: *mut PushArgumentsForBuiltinClosure<T, U>,
    __t: *mut V,
    p3: integer_sequence_1,
) where
    PushAllHelper<U>: PushWithMasm<U, M> + PushReverse<U, M>,
    *mut V: operations::Get<U>,
{
    __invoke::<PushArgumentsForBuiltinClosure<T, U>, U, *mut U, N, (), 0, M>(
        __f,
        *<*mut V as operations::Get<U>>::get(__t),
    );
}

#[inline]
pub unsafe fn __apply_tuple_impl_for_each_operand_closure_0<T: Copy, U: Copy, const N: i32, V: Copy, const M: i32>(
    __f: *mut ForEachOperandClosure<T>,
    __t: *const TupleBytecodeOperandNamesOperand_2<integral_constant<U>>,
    p3: integer_sequence_1,
) where
    T: Call_4<N, V, M>,
{
    __invoke::<ForEachOperandClosure<T>, integral_constant<U>, integral_constant<U>, N, V, M, 0>(
        __f,
        *get_copy_bytecode_operand_names_operand_tuple::<U>(__t),
    );
}

#[inline]
pub unsafe fn __apply_tuple_impl_get_argument_values_as_tuple_closure_3<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    const N: u8,
    const M: u8,
    const K: u8,
    const L: i32,
    const N2: i32,
    const N2_2: i32,
    const N2_3: i32,
    const N2_4: i32,
    const N2_5: i32,
>(
    __f: *mut GetArgumentValuesAsTupleClosure<T>,
    __t: *const TupleBytecodeOperandNamesOperand<integral_constant<U>, integral_constant<U>, integral_constant<U>>,
    p3: integer_sequence<usize>,
) -> tuple<V, W, *mut Label> {
    __invoke_7::<
        GetArgumentValuesAsTupleClosure<T>,
        integral_constant<U>,
        integral_constant<U>,
        integral_constant<U>,
        tuple<V, W, *mut Label>,
        integral_constant<U>,
        integral_constant<U>,
        integral_constant<U>,
        N,
        M,
        K,
        L,
        N2,
        N2_2,
        N2_3,
        N2_4,
        N2_5,
        (),
    >(
        __f,
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_tuple::<U, 0>(__t),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_tuple::<U, 1>(__t),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_tuple::<U, 2>(__t),
    )
}

#[inline]
pub unsafe fn __apply_tuple_impl_move_3<_Fn: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
    __f: *mut _Fn,
    __t: *mut T,
    p3: integer_sequence<usize>,
) -> U
where
    _Fn: CallWith3Args<V, W, W, U, X, Y, Y, 0, 0, 0, 0, 0, 0, 0, 0, 0, ()>,
    *mut T:
        assembler::Get<*mut V, 0, V, W, W> + assembler::Get<*mut W, 1, V, W, W> + assembler::Get<*mut W, 2, V, W, W>,
{
    __invoke_7::<_Fn, V, W, W, U, X, Y, Y, 0, 0, 0, 0, 0, 0, 0, 0, 0, ()>(
        __f,
        *<*mut T as assembler::Get<*mut V, 0, V, W, W>>::get(__t),
        *<*mut T as assembler::Get<*mut W, 1, V, W, W>>::get(__t),
        *<*mut T as assembler::Get<*mut W, 2, V, W, W>>::get(__t),
    )
}

#[inline]
pub unsafe fn __apply_tuple_impl_move_4<
    T: Copy,
    _Fn: Copy,
    _Tuple: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    T2_2: Copy,
    const N: usize,
>(
    ret: *mut T,
    __f: *mut _Fn,
    __t: _Tuple,
    p3: integer_sequence_4<usize>,
) where
    _Fn: CallWith4Inner<T, U, V, W, X, Y, Z, T2, T2_2>,
    _Tuple: template_utils::Get<U, 0, Y, Z, T2, T2_2, 0>
        + template_utils::Get<V, 1, Y, Z, T2, T2_2, 0>
        + template_utils::Get<W, 2, Y, Z, T2, T2_2, 0>
        + template_utils::Get<X, 3, Y, Z, T2, T2_2, N>,
{
    __invoke_move_2::<T, _Fn, U, V, W, X, Y, Z, T2, T2_2>(
        ret,
        __f,
        <_Tuple as template_utils::Get<U, 0, Y, Z, T2, T2_2, 0>>::get(__t),
        <_Tuple as template_utils::Get<V, 1, Y, Z, T2, T2_2, 0>>::get(__t),
        <_Tuple as template_utils::Get<W, 2, Y, Z, T2, T2_2, 0>>::get(__t),
        <_Tuple as template_utils::Get<X, 3, Y, Z, T2, T2_2, N>>::get(__t),
    );
}

#[inline]
pub unsafe fn __apply_tuple_impl_move_0_3<T: Copy, _Fn: Copy, _Tuple: Copy, U: Copy, V: Copy, W: Copy>(
    ret: *mut T,
    __f: *mut _Fn,
    __t: _Tuple,
    p3: integer_sequence_1,
) where
    _Fn: CallWithInner<T, U, V, W>,
    _Tuple: GetOperation<U, V>,
{
    __invoke_move_7::<T, _Fn, U, V, W>(ret, __f, <_Tuple as GetOperation<U, V>>::get(__t));
}

#[inline]
pub unsafe fn __apply_tuple_impl_init_closure_2<
    _Fn: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    const N: usize,
>(
    __f: *mut _Fn,
    __t: *mut tuple<T, U, V>,
    p3: integer_sequence<usize>,
) -> tuple<W, X, Y>
where
    _Fn: CallWith3Args<*mut T, *mut U, *mut V, tuple<W, X, Y>, T, U, V, 0, 0, 0, 0, 0, 0, 0, 0, 0, ()>,
{
    __invoke_7::<_Fn, *mut T, *mut U, *mut V, tuple<W, X, Y>, T, U, V, 0, 0, 0, 0, 0, 0, 0, 0, 0, ()>(
        __f,
        get_mut_0_2::<T, U, V>(__t),
        get_mut_1_2::<T, U, V>(__t),
        get_mut_2::<T, U, V, 2, N>(__t),
    )
}

#[inline]
pub unsafe fn apply_resolve_all_closure<T: Copy, const N: usize, U: Copy, V: Copy>(
    __f: *mut ResolveAllClosure<T, tuple<index::V<Object>, ConstOrV<WordWithBits<N>, U>, ConstOrV<Word32, u32>>>,
    __t: *const tuple<index::V<Object>, ConstOrV<WordWithBits<N>, U>, ConstOrV<Word32, u32>>,
) -> tuple<index::V<Object>, index::V<WordWithBits<N>>, index::V<Word32>>
where
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, V>>>>:
        Resolve<WordWithBits<N>, U> + Resolve<Word32, u32>,
{
    __apply_tuple_impl_resolve_all_closure::<T, N, U, V>(__f, __t, rt::zeroed!(integer_sequence<usize>))
}

#[inline]
pub unsafe fn apply_move_2<_Fn: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
    __f: *mut _Fn,
    __t: *mut T,
) -> U
where
    _Fn: CallWith3Args<V, W, W, U, X, Y, Y, 0, 0, 0, 0, 0, 0, 0, 0, 0, ()>,
    *mut T:
        assembler::Get<*mut V, 0, V, W, W> + assembler::Get<*mut W, 1, V, W, W> + assembler::Get<*mut W, 2, V, W, W>,
{
    __apply_tuple_impl_move_3::<_Fn, T, U, V, W, X, Y>(__f, __t, rt::zeroed!(integer_sequence<usize>))
}

#[inline]
pub unsafe fn apply_move_6<
    T: Copy,
    _Fn: Copy,
    _Tuple: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    T2_2: Copy,
    const N: usize,
>(
    ret: *mut T,
    __f: *mut _Fn,
    __t: _Tuple,
) where
    _Fn: CallWith4Inner<T, U, V, W, X, Y, Z, T2, T2_2>,
    _Tuple: template_utils::Get<U, 0, Y, Z, T2, T2_2, 0>
        + template_utils::Get<V, 1, Y, Z, T2, T2_2, 0>
        + template_utils::Get<W, 2, Y, Z, T2, T2_2, 0>
        + template_utils::Get<X, 3, Y, Z, T2, T2_2, N>,
{
    __apply_tuple_impl_move_4::<T, _Fn, _Tuple, U, V, W, X, Y, Z, T2, T2_2, N>(
        ret,
        __f,
        __t,
        rt::zeroed!(integer_sequence_4<usize>),
    );
}

#[inline]
pub unsafe fn apply_move_4<T: Copy, _Fn: Copy, _Tuple: Copy, U: Copy, V: Copy, W: Copy>(
    ret: *mut T,
    __f: *mut _Fn,
    __t: _Tuple,
) where
    _Fn: CallWithInner<T, U, V, W>,
    _Tuple: GetOperation<U, V>,
{
    __apply_tuple_impl_move_0_3::<T, _Fn, _Tuple, U, V, W>(ret, __f, __t, rt::zeroed!(integer_sequence_1));
}

#[inline]
pub unsafe fn apply_init_closure_2<_Fn: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, const N: usize>(
    __f: *mut _Fn,
    __t: *mut tuple<T, U, V>,
) -> tuple<W, X, Y>
where
    _Fn: CallWith3Args<*mut T, *mut U, *mut V, tuple<W, X, Y>, T, U, V, 0, 0, 0, 0, 0, 0, 0, 0, 0, ()>,
{
    __apply_tuple_impl_init_closure_2::<_Fn, T, U, V, W, X, Y, N>(__f, __t, rt::zeroed!(integer_sequence<usize>))
}
