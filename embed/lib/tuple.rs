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
use crate::lib::memory::Allocate;
use crate::lib::optional::OptionalI32List;
#[cfg(feature = "v8")]
use crate::src::compiler::common_operator::DeoptimizeParameters;
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::NativeContextRef;
#[cfg(feature = "v8")]
use crate::src::compiler::node::{Control, Effect};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::deopt_data::FrameStateData;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::Any;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::{ConstantOpKind, ConstantOpStorage, Simd128ShuffleOpKind};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::representations::MemoryRepresentationEnum;
#[cfg(feature = "v8")]
use crate::src::objects::abstract_code::AbstractCode;
#[cfg(feature = "v8")]
use crate::src::objects::shared_function_info::SharedFunctionInfoInlineability;
#[cfg(feature = "v8")]
use crate::src::wasm::canonical_types::CanonicalEquality;

impl<const IP: usize, T: Copy> __tuple_leaf<IP, vector<T, allocator<T>>> {
    #[inline]
    pub unsafe fn with_value_vector(__t: Ptr<vector<T, allocator<T>>>) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        allocator<T>: Allocate<T>,
    {
        Self { __value: vector::<T, allocator<T>>::new_copy(__t) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleLeafFnRef<const IP: usize> {
    pub __value: Ptr<Option<unsafe extern "C" fn()>>,
}

impl<const IP: usize> TupleLeafFnRef<IP> {
    #[inline]
    pub unsafe fn with_value(__t: Ptr<Option<unsafe extern "C" fn()>>) -> Self { Self { __value: __t } }

    #[inline]
    pub unsafe fn get_mut_2(&self) -> Ptr<Option<unsafe extern "C" fn()>> { self.__value }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl<_Tp0, _Tp1, T, U> {
    pub base___tuple_leaf: T,
    pub base___tuple_leaf_: U,
    pub _of: PhantomData<(_Tp0, _Tp1)>,
}

rt::derives!([_Tp0: Copy, _Tp1: Copy, T: Copy, U: Copy] __tuple_impl<_Tp0, _Tp1, T, U>, base___tuple_leaf: T);

pub type TupleImplBigIntMove =
    __tuple_impl<Ptr<bool>, Ptr<V<BigInt>>, __tuple_leaf<0, Ptr<bool>>, __tuple_leaf<1, Ptr<V<BigInt>>>>;

pub type TupleImplBooleanMove =
    __tuple_impl<Ptr<bool>, Ptr<V<Boolean>>, __tuple_leaf<0, Ptr<bool>>, __tuple_leaf<1, Ptr<V<Boolean>>>>;

pub type TupleImplHeapObjectVMove =
    __tuple_impl<Ptr<bool>, Ptr<V<HeapObject>>, __tuple_leaf<0, Ptr<bool>>, __tuple_leaf<1, Ptr<V<HeapObject>>>>;

pub type TupleImplInternalizedStringMove = __tuple_impl<
    Ptr<bool>,
    Ptr<V<InternalizedString>>,
    __tuple_leaf<0, Ptr<bool>>,
    __tuple_leaf<1, Ptr<V<InternalizedString>>>,
>;

pub type TupleImplMapMove =
    __tuple_impl<Ptr<bool>, Ptr<V<Map>>, __tuple_leaf<0, Ptr<bool>>, __tuple_leaf<1, Ptr<V<Map>>>>;

pub type TupleImplObjectVUsize =
    __tuple_impl<Ptr<bool>, Ptr<V<Object>>, __tuple_leaf<0, Ptr<bool>>, __tuple_leaf<1, Ptr<V<Object>>>>;

pub type TupleImplSmiVV =
    __tuple_impl<Ptr<bool>, Ptr<V<Smi>>, __tuple_leaf<0, Ptr<bool>>, __tuple_leaf<1, Ptr<V<Smi>>>>;

pub type TupleImplStringMove =
    __tuple_impl<Ptr<bool>, Ptr<V<String>>, __tuple_leaf<0, Ptr<bool>>, __tuple_leaf<1, Ptr<V<String>>>>;

pub type TupleImplFixedArrayMove = __tuple_impl<
    Ptr<bool>,
    Ptr<V<Union<FixedArray, FixedDoubleArray>>>,
    __tuple_leaf<0, Ptr<bool>>,
    TupleLeafFixedArrayMove,
>;

pub type TupleImplHeapNumberMove =
    __tuple_impl<Ptr<bool>, Ptr<V<Union<HeapNumber, Undefined>>>, __tuple_leaf<0, Ptr<bool>>, TupleLeafHeapNumberMove>;

pub type TupleImplSmiMove =
    __tuple_impl<Ptr<bool>, Ptr<V<Union3<Smi, HeapNumber, Undefined>>>, __tuple_leaf<0, Ptr<bool>>, TupleLeafSmiMove>;

pub type TupleImplNumberMove =
    __tuple_impl<Ptr<bool>, Ptr<V<Number>>, __tuple_leaf<0, Ptr<bool>>, __tuple_leaf<1, Ptr<V<Number>>>>;

pub type TupleImplWasmFuncRefMove =
    __tuple_impl<Ptr<bool>, Ptr<V<WasmFuncRef>>, __tuple_leaf<0, Ptr<bool>>, __tuple_leaf<1, Ptr<V<WasmFuncRef>>>>;

pub type TupleImplFloat64Move = __tuple_impl<
    Ptr<bool>,
    Ptr<V<index::Float64>>,
    __tuple_leaf<0, Ptr<bool>>,
    __tuple_leaf<1, Ptr<V<index::Float64>>>,
>;

pub type TupleImplWord32MoveUsize =
    __tuple_impl<Ptr<bool>, Ptr<V<Word32>>, __tuple_leaf<0, Ptr<bool>>, __tuple_leaf<1, Ptr<V<Word32>>>>;

pub type TupleImplWord64Move =
    __tuple_impl<Ptr<bool>, Ptr<V<Word64>>, __tuple_leaf<0, Ptr<bool>>, __tuple_leaf<1, Ptr<V<Word64>>>>;

pub type TupleImplCanonicalEquality = __tuple_impl<
    rt::MemberFn,
    Ptr<CanonicalEquality>,
    __tuple_leaf<0, rt::MemberFn>,
    __tuple_leaf<1, Ptr<CanonicalEquality>>,
>;

pub type TupleImplBoolBool = __tuple_impl<bool, bool, __tuple_leaf<0, bool>, __tuple_leaf<1, bool>>;

pub type TupleImplDeoptimizeParameters =
    __tuple_impl<bool, Ptr<DeoptimizeParameters>, __tuple_leaf<0, bool>, __tuple_leaf<1, Ptr<DeoptimizeParameters>>>;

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

pub type TupleImplI8 = __tuple_impl<i8, i8, __tuple_leaf<0, i8>, __tuple_leaf<1, i8>>;

pub type TupleImplI32Str = __tuple_impl<Ptr<i8>, i32, __tuple_leaf<0, Ptr<i8>>, __tuple_leaf<1, i32>>;

pub type TupleImplU8ElementOfImplCorpusType =
    __tuple_impl<Ptr<usize>, Ptr<u8>, __tuple_leaf<0, Ptr<usize>>, __tuple_leaf<1, Ptr<u8>>>;

pub type TupleImplDeoptimizeReasonI32 =
    __tuple_impl<Ptr<i32>, Ptr<DeoptimizeReason>, __tuple_leaf<0, Ptr<i32>>, __tuple_leaf<1, Ptr<DeoptimizeReason>>>;

pub type TupleImplI32List =
    __tuple_impl<Ptr<list<i32, allocator<i32>>>, Ptr<list<i32, allocator<i32>>>, TupleLeafI32List0, TupleLeafI32List1>;

pub type TupleImplI32Set_2 = __tuple_impl<
    Ptr<SetI32AllocatorI32>,
    Ptr<SetI32AllocatorI32>,
    __tuple_leaf<0, Ptr<SetI32AllocatorI32>>,
    __tuple_leaf<1, Ptr<SetI32AllocatorI32>>,
>;

pub type TupleImplString_2 =
    __tuple_impl<Ptr<string>, Ptr<string>, __tuple_leaf<0, Ptr<string>>, __tuple_leaf<1, Ptr<string>>>;

pub type TupleImplI32Vector =
    __tuple_impl<Ptr<vector<i32, allocator<i32>>>, Ptr<i32>, TupleLeafI32Vector, __tuple_leaf<1, Ptr<i32>>>;

pub type TupleImplElementOfImplCorpusTypeU8_2 =
    __tuple_impl<Ptr<u8>, Ptr<usize>, __tuple_leaf<0, Ptr<u8>>, __tuple_leaf<1, Ptr<usize>>>;

pub type TupleImplI32FormattedStringPart = __tuple_impl<
    Ptr<FormattedStringPartI8<[i8; 10]>>,
    Ptr<FormattedStringPart<i32>>,
    __tuple_leaf<0, Ptr<FormattedStringPartI8<[i8; 10]>>>,
    __tuple_leaf<1, Ptr<FormattedStringPart<i32>>>,
>;

pub type TupleImplUsizeFormattedStringPart2 = __tuple_impl<
    Ptr<FormattedStringPartI8<[i8; 13]>>,
    Ptr<FormattedStringPart<usize>>,
    __tuple_leaf<0, Ptr<FormattedStringPartI8<[i8; 13]>>>,
    __tuple_leaf<1, Ptr<FormattedStringPart<usize>>>,
>;

pub type TupleImplUsizeMove = __tuple_impl<
    Ptr<FormattedStringPartI8<[i8; 14]>>,
    Ptr<FormattedStringPart<usize>>,
    __tuple_leaf<0, Ptr<FormattedStringPartI8<[i8; 14]>>>,
    __tuple_leaf<1, Ptr<FormattedStringPart<usize>>>,
>;

pub type TupleImplUsizeFormattedStringPart2_2 = __tuple_impl<
    Ptr<FormattedStringPartI8<[i8; 18]>>,
    Ptr<FormattedStringPart<usize>>,
    __tuple_leaf<0, Ptr<FormattedStringPartI8<[i8; 18]>>>,
    __tuple_leaf<1, Ptr<FormattedStringPart<usize>>>,
>;

pub type TupleImplUsizeFormattedStringPart2_3 = __tuple_impl<
    Ptr<FormattedStringPartI8<[i8; 26]>>,
    Ptr<FormattedStringPart<usize>>,
    __tuple_leaf<0, Ptr<FormattedStringPartI8<[i8; 26]>>>,
    __tuple_leaf<1, Ptr<FormattedStringPart<usize>>>,
>;

pub type TupleImplU32FormattedStringPartMove = __tuple_impl<
    Ptr<FormattedStringPartI8<[i8; 28]>>,
    Ptr<FormattedStringPart<u32>>,
    __tuple_leaf<0, Ptr<FormattedStringPartI8<[i8; 28]>>>,
    __tuple_leaf<1, Ptr<FormattedStringPart<u32>>>,
>;

pub type TupleImplUsizeFormattedStringPart2_4 = __tuple_impl<
    Ptr<FormattedStringPartI8<[i8; 31]>>,
    Ptr<FormattedStringPart<usize>>,
    __tuple_leaf<0, Ptr<FormattedStringPartI8<[i8; 31]>>>,
    __tuple_leaf<1, Ptr<FormattedStringPart<usize>>>,
>;

pub type TupleImplUsizeFormattedStringPart2_5 = __tuple_impl<
    Ptr<FormattedStringPartI8<[i8; 34]>>,
    Ptr<FormattedStringPart<usize>>,
    __tuple_leaf<0, Ptr<FormattedStringPartI8<[i8; 34]>>>,
    __tuple_leaf<1, Ptr<FormattedStringPart<usize>>>,
>;

pub type TupleImplUsizeFormattedStringPart2_6 = __tuple_impl<
    Ptr<FormattedStringPartI8<[i8; 47]>>,
    Ptr<FormattedStringPart<usize>>,
    __tuple_leaf<0, Ptr<FormattedStringPartI8<[i8; 47]>>>,
    __tuple_leaf<1, Ptr<FormattedStringPart<usize>>>,
>;

pub type TupleImplI8Array = __tuple_impl<
    Ptr<FormattedStringPart<u32>>,
    Ptr<FormattedStringPartI8<[i8; 5]>>,
    __tuple_leaf<0, Ptr<FormattedStringPart<u32>>>,
    __tuple_leaf<1, Ptr<FormattedStringPartI8<[i8; 5]>>>,
>;

pub type TupleImplDeoptimizeReasonFloat64 = __tuple_impl<
    Ptr<Float64>,
    Ptr<DeoptimizeReason>,
    __tuple_leaf<0, Ptr<Float64>>,
    __tuple_leaf<1, Ptr<DeoptimizeReason>>,
>;

pub type TupleImplSharedFunctionInfoInlineability = __tuple_impl<
    Ptr<SharedFunctionInfoInlineability>,
    Ptr<SharedFunctionInfoInlineability>,
    __tuple_leaf<0, Ptr<SharedFunctionInfoInlineability>>,
    __tuple_leaf<1, Ptr<SharedFunctionInfoInlineability>>,
>;

pub type TupleImplDeoptimizeReasonHeapObjectRef = __tuple_impl<
    Ptr<HeapObjectRef>,
    Ptr<DeoptimizeReason>,
    __tuple_leaf<0, Ptr<HeapObjectRef>>,
    __tuple_leaf<1, Ptr<DeoptimizeReason>>,
>;

pub type TupleImplInstructionOperand = __tuple_impl<
    Ptr<InstructionOperand>,
    Ptr<InstructionOperand>,
    __tuple_leaf<0, Ptr<InstructionOperand>>,
    __tuple_leaf<1, Ptr<InstructionOperand>>,
>;

pub type TupleImplDeoptimizeReasonInternalizedStringRef = __tuple_impl<
    Ptr<InternalizedStringRef>,
    Ptr<DeoptimizeReason>,
    __tuple_leaf<0, Ptr<InternalizedStringRef>>,
    __tuple_leaf<1, Ptr<DeoptimizeReason>>,
>;

pub type TupleImplOptionalObjectRef = __tuple_impl<
    Ptr<MapRef>,
    Ptr<OptionalObjectRef>,
    __tuple_leaf<0, Ptr<MapRef>>,
    __tuple_leaf<1, Ptr<OptionalObjectRef>>,
>;

pub type TupleImplBlockRef =
    __tuple_impl<Ptr<Ptr<Block>>, Ptr<Ptr<Block>>, __tuple_leaf<0, Ptr<Ptr<Block>>>, __tuple_leaf<1, Ptr<Ptr<Block>>>>;

pub type TupleImplChangeOpKind = __tuple_impl<
    Ptr<ChangeOpKind>,
    Ptr<ChangeOpKind>,
    __tuple_leaf<0, Ptr<ChangeOpKind>>,
    __tuple_leaf<1, Ptr<ChangeOpKind>>,
>;

pub type TupleImplComparisonOpKind = __tuple_impl<
    Ptr<ComparisonOpKind>,
    Ptr<ComparisonOpKind>,
    __tuple_leaf<0, Ptr<ComparisonOpKind>>,
    __tuple_leaf<1, Ptr<ComparisonOpKind>>,
>;

pub type TupleImplConstantOpKind = __tuple_impl<
    Ptr<ConstantOpKind>,
    Ptr<ConstantOpKind>,
    __tuple_leaf<0, Ptr<ConstantOpKind>>,
    __tuple_leaf<1, Ptr<ConstantOpKind>>,
>;

pub type TupleImplFloatUnaryOpKind = __tuple_impl<
    Ptr<FloatUnaryOpKind>,
    Ptr<FloatUnaryOpKind>,
    __tuple_leaf<0, Ptr<FloatUnaryOpKind>>,
    __tuple_leaf<1, Ptr<FloatUnaryOpKind>>,
>;

pub type TupleImplMemoryRepresentationUsize = __tuple_impl<
    Ptr<MemoryRepresentation>,
    Ptr<MemoryRepresentation>,
    __tuple_leaf<0, Ptr<MemoryRepresentation>>,
    __tuple_leaf<1, Ptr<MemoryRepresentation>>,
>;

pub type TupleImplMemoryRepresentationEnum = __tuple_impl<
    Ptr<MemoryRepresentationEnum>,
    Ptr<MemoryRepresentationEnum>,
    __tuple_leaf<0, Ptr<u8>>,
    __tuple_leaf<1, Ptr<u8>>,
>;

pub type TupleImplOverflowCheckedBinopOpKind = __tuple_impl<
    Ptr<OverflowCheckedBinopOpKind>,
    Ptr<OverflowCheckedBinopOpKind>,
    __tuple_leaf<0, Ptr<OverflowCheckedBinopOpKind>>,
    __tuple_leaf<1, Ptr<OverflowCheckedBinopOpKind>>,
>;

pub type TupleImplRegisterRepresentationRegisterRepresentation = __tuple_impl<
    Ptr<RegisterRepresentation>,
    Ptr<RegisterRepresentation>,
    __tuple_leaf<0, Ptr<RegisterRepresentation>>,
    __tuple_leaf<1, Ptr<RegisterRepresentation>>,
>;

pub type TupleImplShiftOpKind = __tuple_impl<
    Ptr<ShiftOpKind>,
    Ptr<ShiftOpKind>,
    __tuple_leaf<0, Ptr<ShiftOpKind>>,
    __tuple_leaf<1, Ptr<ShiftOpKind>>,
>;

pub type TupleImplOpEffects =
    __tuple_impl<Ptr<TSCallDescriptor>, OpEffects, __tuple_leaf<0, Ptr<TSCallDescriptor>>, __tuple_leaf<1, OpEffects>>;

pub type TupleImplWordBinopOpKind = __tuple_impl<
    Ptr<WordBinopOpKind>,
    Ptr<WordBinopOpKind>,
    __tuple_leaf<0, Ptr<WordBinopOpKind>>,
    __tuple_leaf<1, Ptr<WordBinopOpKind>>,
>;

pub type TupleImplAbortReason = __tuple_impl<
    Ptr<AssertCondition>,
    Ptr<AbortReason>,
    __tuple_leaf<0, Ptr<AssertCondition>>,
    __tuple_leaf<1, Ptr<AbortReason>>,
>;

pub type TupleImplDeoptimizeReasonAssertCondition = __tuple_impl<
    Ptr<AssertCondition>,
    Ptr<DeoptimizeReason>,
    __tuple_leaf<0, Ptr<AssertCondition>>,
    __tuple_leaf<1, Ptr<DeoptimizeReason>>,
>;

pub type TupleImplModuleTypeIndex2 =
    __tuple_impl<Ptr<StructType>, ModuleTypeIndex, __tuple_leaf<0, Ptr<StructType>>, __tuple_leaf<1, ModuleTypeIndex>>;

pub type TupleImplF64F64 = __tuple_impl<f64, f64, __tuple_leaf<0, f64>, __tuple_leaf<1, f64>>;

pub type TupleImplF32 = __tuple_impl<f32, f32, __tuple_leaf<0, f32>, __tuple_leaf<1, f32>>;

impl<_Tp0: Copy, _Tp1: Copy> __tuple_impl<_Tp0, _Tp1, __tuple_leaf<0, _Tp0>, __tuple_leaf<1, _Tp1>> {
    #[inline]
    pub unsafe fn destroy_3(&self)
    where
        __tuple_leaf<1, _Tp1>: Destroy<()>,
        __tuple_leaf<0, _Tp0>: Destroy<()>,
    {
        <__tuple_leaf<1, _Tp1> as Destroy<()>>::destroy(&self.base___tuple_leaf_);
        <__tuple_leaf<0, _Tp0> as Destroy<()>>::destroy(self);
    }

    #[inline]
    pub unsafe fn destroy_2(&self)
    where
        __tuple_leaf<1, _Tp1>: Destroy<()>,
        __tuple_leaf<0, _Tp0>: Destroy<()>,
    {
        <__tuple_leaf<1, _Tp1> as Destroy<()>>::destroy(
            &rt::base_after!(self.p(), __tuple_leaf<0, _Tp0>, __tuple_leaf<1, _Tp1>),
        );
        <__tuple_leaf<0, _Tp0> as Destroy<()>>::destroy(self);
    }

    #[inline]
    pub unsafe fn destroy_4(&self)
    where
        __tuple_leaf<1, _Tp1>: Destroy<()>,
    {
        <__tuple_leaf<1, _Tp1> as Destroy<()>>::destroy(&self.base___tuple_leaf_);
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        __tuple_leaf<0, _Tp0>: Destroy<()>,
    {
        <__tuple_leaf<0, _Tp0> as Destroy<()>>::destroy(self);
    }

    #[inline]
    pub unsafe fn new() -> Self
    where
        _Tp0: v8_maybe::New,
        _Tp1: v8_maybe::New,
    {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, _Tp0>::new(),
            base___tuple_leaf_: __tuple_leaf::<1, _Tp1>::new(),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn with___forward_args(p1: __forward_args, __args: _Tp0, __args_2: _Tp1) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::with_value(__args),
            base___tuple_leaf_: __tuple_leaf::with_value(__args_2),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn with___forward_args_4(p1: __forward_args, __args: Ptr<_Tp0>, __args_2: _Tp1) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::with_value_3(__args),
            base___tuple_leaf_: __tuple_leaf::with_value(__args_2),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn with___forward_args_5(p1: __forward_args, __args: _Tp0, __args_2: Ptr<_Tp1>) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::with_value(__args),
            base___tuple_leaf_: __tuple_leaf::with_value_3(__args_2),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn construct_with___forward_args(&self, p1: __forward_args, __args: Ptr<_Tp0>, __args_2: Ptr<_Tp1>)
    where
        __tuple_leaf<0, _Tp0>: Construct<_Tp0>,
        __tuple_leaf<1, _Tp1>: Construct<_Tp1>,
    {
        <__tuple_leaf<0, _Tp0> as Construct<_Tp0>>::construct(self, __args);
        <__tuple_leaf<1, _Tp1> as Construct<_Tp1>>::construct(
            &rt::base_after!(self.p(), __tuple_leaf<0, _Tp0>, __tuple_leaf<1, _Tp1>),
            __args_2,
        );
    }

    #[inline]
    pub unsafe fn with___forward_args_2(p1: __forward_args, __args: Ptr<_Tp0>, __args_2: Ptr<_Tp1>) -> Self
    where
        _Tp0: NewWithZone<Ptr<_Tp0>, false, (), (), (), false>,
        _Tp1: NewWithZone<Ptr<_Tp1>, false, (), (), (), false>,
    {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, _Tp0>::with_value_2::<Ptr<_Tp0>>(__args),
            base___tuple_leaf_: __tuple_leaf::<1, _Tp1>::with_value_2::<Ptr<_Tp1>>(__args_2),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn with___forward_args_6(p1: __forward_args, __args: _Tp0, __args_2: Ptr<_Tp1>) -> Self
    where
        _Tp1: NewWithZone<Ptr<_Tp1>, false, (), (), (), false>,
    {
        Self {
            base___tuple_leaf: __tuple_leaf::with_value(__args),
            base___tuple_leaf_: __tuple_leaf::<1, _Tp1>::with_value_2::<Ptr<_Tp1>>(__args_2),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn construct_with___forward_args_3(&self, p1: __forward_args, __args: Ptr<_Tp0>, __args_2: Ptr<_Tp1>)
    where
        __tuple_leaf<0, _Tp0>: Construct<_Tp0>,
    {
        <__tuple_leaf<0, _Tp0> as Construct<_Tp0>>::construct(self, __args);
        self.m().base___tuple_leaf_ = __tuple_leaf::<1, _Tp1>::with_value(*__args_2);
    }

    #[inline]
    pub unsafe fn with___forward_args_3<T: Copy>(p1: __forward_args, __args: T, __args_2: Ptr<_Tp1>) -> Self
    where
        _Tp0: NewWithZone<T, false, (), (), (), false>,
    {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, _Tp0>::with_value_2::<T>(__args),
            base___tuple_leaf_: __tuple_leaf::with_value(*__args_2),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn with___forward_args_move(p1: __forward_args, __args: Ptr<_Tp0>, __args_2: _Tp1) -> Self
    where
        _Tp0: NewWithZone<Ptr<_Tp0>, false, (), (), (), false>,
    {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, _Tp0>::with_value_2::<Ptr<_Tp0>>(__args),
            base___tuple_leaf_: __tuple_leaf::<1, _Tp1>::with_value(__args_2),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn with___forward_args_move_2(p1: __forward_args, __args: Ptr<_Tp0>, __args_2: _Tp1) -> Self {
        let mut this = Self {
            base___tuple_leaf: rt::room::<__tuple_leaf<0, _Tp0>>(),
            base___tuple_leaf_: rt::room::<__tuple_leaf<1, _Tp1>>(),
            _of: PhantomData,
        };
        __tuple_leaf::<0, _Tp0>::construct_with_move_2(&this, __args);
        *rt::base_after!(this.p(), __tuple_leaf<0, _Tp0>, __tuple_leaf<1, _Tp1>).m() =
            __tuple_leaf::<1, _Tp1>::with_value(__args_2);
        this
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>)
    where
        __tuple_leaf<0, _Tp0>: ConstructCopy,
        __tuple_leaf<1, _Tp1>: ConstructCopy,
    {
        <__tuple_leaf<0, _Tp0> as ConstructCopy>::construct_copy(self, other.cast());
        <__tuple_leaf<1, _Tp1> as ConstructCopy>::construct_copy(
            &rt::base_after!(self.p(), __tuple_leaf<0, _Tp0>, __tuple_leaf<1, _Tp1>),
            other.cast::<u8>().add(size_of::<__tuple_leaf<0, _Tp0>>()).cast(),
        );
    }

    #[inline]
    pub unsafe fn construct_copy_2(&self, other: Ptr<Self>)
    where
        __tuple_leaf<0, _Tp0>: NewCopy,
        __tuple_leaf<1, _Tp1>: NewCopy,
    {
        *self.p().cast::<__tuple_leaf<0, _Tp0>>().m() = <__tuple_leaf<0, _Tp0> as NewCopy>::new_copy(other.cast());
        *rt::base_after!(self.p(), __tuple_leaf<0, _Tp0>, __tuple_leaf<1, _Tp1>).m() =
            <__tuple_leaf<1, _Tp1> as NewCopy>::new_copy(
                other.cast::<u8>().add(size_of::<__tuple_leaf<0, _Tp0>>()).cast(),
            );
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self
    where
        __tuple_leaf<0, _Tp0>: NewCopy,
        __tuple_leaf<1, _Tp1>: NewCopy,
    {
        Self {
            base___tuple_leaf: <__tuple_leaf<0, _Tp0> as NewCopy>::new_copy(other.cast()),
            base___tuple_leaf_: <__tuple_leaf<1, _Tp1> as NewCopy>::new_copy(other.base___tuple_leaf_.p()),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn construct_copy_4(&self, other: Ptr<Self>)
    where
        __tuple_leaf<0, _Tp0>: NewCopy,
        __tuple_leaf<1, _Tp1>: ConstructCopy,
    {
        *self.p().cast::<__tuple_leaf<0, _Tp0>>().m() = <__tuple_leaf<0, _Tp0> as NewCopy>::new_copy(other.cast());
        <__tuple_leaf<1, _Tp1> as ConstructCopy>::construct_copy(
            &rt::base_after!(self.p(), __tuple_leaf<0, _Tp0>, __tuple_leaf<1, _Tp1>),
            other.cast::<u8>().add(size_of::<__tuple_leaf<0, _Tp0>>()).cast(),
        );
    }

    #[inline]
    pub unsafe fn new_copy_3(other: Ptr<Self>) -> Self
    where
        __tuple_leaf<0, _Tp0>: NewCopy,
    {
        Self {
            base___tuple_leaf: <__tuple_leaf<0, _Tp0> as NewCopy>::new_copy(other.cast()),
            base___tuple_leaf_: other.base___tuple_leaf_,
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>)
    where
        __tuple_leaf<0, _Tp0>: ConstructMove,
        __tuple_leaf<1, _Tp1>: ConstructMove,
    {
        <__tuple_leaf<0, _Tp0> as ConstructMove>::construct_move(self, other.cast());
        <__tuple_leaf<1, _Tp1> as ConstructMove>::construct_move(
            &rt::base_after!(self.p(), __tuple_leaf<0, _Tp0>, __tuple_leaf<1, _Tp1>),
            other.cast::<u8>().add(size_of::<__tuple_leaf<0, _Tp0>>()).cast(),
        );
    }

    #[inline]
    pub unsafe fn construct_move_tuple_impl_2(&self, other: Ptr<Self>)
    where
        __tuple_leaf<0, _Tp0>: NewMove,
        __tuple_leaf<1, _Tp1>: NewMove,
    {
        *self.p().cast::<__tuple_leaf<0, _Tp0>>().m() = <__tuple_leaf<0, _Tp0> as NewMove>::new_move(other.cast());
        *rt::base_after!(self.p(), __tuple_leaf<0, _Tp0>, __tuple_leaf<1, _Tp1>).m() =
            <__tuple_leaf<1, _Tp1> as NewMove>::new_move(
                other.cast::<u8>().add(size_of::<__tuple_leaf<0, _Tp0>>()).cast(),
            );
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self
    where
        _Tp0: NewWithZone<Ptr<_Tp0>, false, (), (), (), false>,
        _Tp1: NewWithZone<Ptr<_Tp1>, false, (), (), (), false>,
    {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, _Tp0>::new_move(other.cast()),
            base___tuple_leaf_: __tuple_leaf::<1, _Tp1>::new_move(other.base___tuple_leaf_.p()),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn construct_move_tuple_impl_4(&self, other: Ptr<Self>)
    where
        __tuple_leaf<0, _Tp0>: NewMove,
        __tuple_leaf<1, _Tp1>: ConstructMove,
    {
        *self.p().cast::<__tuple_leaf<0, _Tp0>>().m() = <__tuple_leaf<0, _Tp0> as NewMove>::new_move(other.cast());
        <__tuple_leaf<1, _Tp1> as ConstructMove>::construct_move(
            &rt::base_after!(self.p(), __tuple_leaf<0, _Tp0>, __tuple_leaf<1, _Tp1>),
            other.cast::<u8>().add(size_of::<__tuple_leaf<0, _Tp0>>()).cast(),
        );
    }

    #[inline]
    pub unsafe fn new_move_3(other: Ptr<Self>) -> Self
    where
        _Tp1: NewWithZone<Ptr<_Tp1>, false, (), (), (), false>,
    {
        Self {
            base___tuple_leaf: other.base___tuple_leaf,
            base___tuple_leaf_: __tuple_leaf::<1, _Tp1>::new_move(other.base___tuple_leaf_.p()),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn construct_move_tuple_impl_3(&self, other: Ptr<Self>)
    where
        __tuple_leaf<0, _Tp0>: ConstructMove,
        _Tp1: NewWithZone<Ptr<_Tp1>, false, (), (), (), false>,
    {
        <__tuple_leaf<0, _Tp0> as ConstructMove>::construct_move(self, other.cast());
        *rt::base_after!(self.p(), __tuple_leaf<0, _Tp0>, __tuple_leaf<1, _Tp1>).m() =
            __tuple_leaf::<1, _Tp1>::new_move(other.cast::<u8>().add(size_of::<__tuple_leaf<0, _Tp0>>()).cast());
    }

    #[inline]
    pub unsafe fn new_move_2(other: Ptr<Self>) -> Self
    where
        _Tp0: NewWithZone<Ptr<_Tp0>, false, (), (), (), false>,
    {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, _Tp0>::new_move(other.cast()),
            base___tuple_leaf_: other.base___tuple_leaf_,
            _of: PhantomData,
        }
    }
}

pub type TupleImplU8ElementOfImplCorpusType_2 =
    __tuple_impl<ElementOfImplCorpusType, u8, __tuple_leaf<0, usize>, __tuple_leaf<1, u8>>;

pub type TupleImplMaybeAssignedFlagMove =
    __tuple_impl<Ptr<i32>, Ptr<MaybeAssignedFlag>, __tuple_leaf<0, Ptr<i32>>, __tuple_leaf<1, Ptr<MaybeAssignedFlag>>>;

pub type TupleImplI32I32_2 = __tuple_impl<i32, i32, __tuple_leaf<0, i32>, __tuple_leaf<1, i32>>;

pub type TupleImplDeoptimizeReasonI32_2 =
    __tuple_impl<i32, DeoptimizeReason, __tuple_leaf<0, i32>, __tuple_leaf<1, DeoptimizeReason>>;

pub type TupleImplLabelI32 =
    __tuple_impl<i32, Ptr<label::Label>, __tuple_leaf<0, i32>, __tuple_leaf<1, Ptr<label::Label>>>;

pub type TupleImplMaybeAssignedFlag =
    __tuple_impl<i32, MaybeAssignedFlag, __tuple_leaf<0, i32>, __tuple_leaf<1, MaybeAssignedFlag>>;

pub type TupleImplStackCheckFlagI32 =
    __tuple_impl<i32, StackCheckFlag, __tuple_leaf<0, i32>, __tuple_leaf<1, StackCheckFlag>>;

pub type TupleImplI64 = __tuple_impl<i64, i64, __tuple_leaf<0, i64>, __tuple_leaf<1, i64>>;

pub type TupleImplIsize = __tuple_impl<isize, isize, __tuple_leaf<0, isize>, __tuple_leaf<1, isize>>;

pub type TupleImplI16_2I16 = __tuple_impl<i16, i16, __tuple_leaf<0, i16>, __tuple_leaf<1, i16>>;

pub type TupleImplU32I16 = __tuple_impl<i16, u32, __tuple_leaf<0, i16>, __tuple_leaf<1, u32>>;

pub type TupleImplLabelI16 =
    __tuple_impl<i16, Ptr<label::Label>, __tuple_leaf<0, i16>, __tuple_leaf<1, Ptr<label::Label>>>;

pub type TupleImplBlock = __tuple_impl<
    __tree_const_iterator<Ptr<Block>, Ptr<__tree_node<Ptr<Block>, Ptr<Block>>>>,
    Ptr<Ptr<Block>>,
    TupleLeafBlock,
    __tuple_leaf<1, Ptr<Ptr<Block>>>,
>;

pub type TupleImplI32ListI32 =
    __tuple_impl<list<i32, allocator<i32>>, list<i32, allocator<i32>>, TupleLeafI32List0I32, TupleLeafI32List1I32>;

pub type TupleImplU8Optional = __tuple_impl<
    optional_2<usize>,
    optional_2<u8>,
    __tuple_leaf<0, optional_2<usize>>,
    __tuple_leaf<1, optional_2<u8>>,
>;

pub type TupleImplI32ListOptional =
    __tuple_impl<OptionalI32List, OptionalI32List, __tuple_leaf<0, OptionalI32List>, __tuple_leaf<1, OptionalI32List>>;

pub type TupleImplStringOptional = __tuple_impl<
    OptionalStringBasicString,
    OptionalStringBasicString,
    __tuple_leaf<0, OptionalStringBasicString>,
    __tuple_leaf<1, OptionalStringBasicString>,
>;

pub type TupleImplI32Optional2 = __tuple_impl<
    OptionalI32Vector,
    optional_2<i32>,
    __tuple_leaf<0, OptionalI32Vector>,
    __tuple_leaf<1, optional_2<i32>>,
>;

pub type TupleImplElementOfImplCorpusTypeOptional2U8 = __tuple_impl<
    optional_2<u8>,
    optional_2<usize>,
    __tuple_leaf<0, optional_2<u8>>,
    __tuple_leaf<1, optional_2<usize>>,
>;

pub type TupleImplBlockIndex = __tuple_impl<
    Ptr<optional<FixedOpIndexSidetable<OperationStateLiveness>, OptionalMoveBaseOperationStateLiveness>>,
    Ptr<SparseOpIndexSideTable<BlockIndex>>,
    TupleLeafOperationStateLiveness,
    __tuple_leaf<1, Ptr<SparseOpIndexSideTable<BlockIndex>>>,
>;

pub type TupleImplI32SetI32 = __tuple_impl<
    SetI32AllocatorI32,
    SetI32AllocatorI32,
    __tuple_leaf<0, SetI32AllocatorI32>,
    __tuple_leaf<1, SetI32AllocatorI32>,
>;

pub type TupleImplBoolRef = __tuple_impl<
    Ptr<shared_ptr<NativeModule>>,
    Ptr<bool>,
    __tuple_leaf<0, Ptr<shared_ptr<NativeModule>>>,
    __tuple_leaf<1, Ptr<bool>>,
>;

pub type TupleImplBoolNativeModule =
    __tuple_impl<shared_ptr<NativeModule>, bool, __tuple_leaf<0, shared_ptr<NativeModule>>, __tuple_leaf<1, bool>>;

pub type TupleImplStringBasicStringString =
    __tuple_impl<string, string, __tuple_leaf<0, string>, __tuple_leaf<1, string>>;

pub type TupleImplI32I32Allocator =
    __tuple_impl<vector<i32, allocator<i32>>, i32, TupleLeafI32VectorI32, __tuple_leaf<1, i32>>;

pub type TupleImplU8 =
    __tuple_impl<vector<ValueType, allocator<ValueType>>, vector<u8, allocator<u8>>, TupleLeafValueType, TupleLeafU8_1>;

pub type TupleImplWellKnownImport = __tuple_impl<
    Ptr<vector<Ptr<WasmCode>, allocator<Ptr<WasmCode>>>>,
    Ptr<vector<WellKnownImport, allocator<WellKnownImport>>>,
    TupleLeafWasmCode,
    TupleLeafWellKnownImport,
>;

pub type TupleImplElementOfImplCorpusTypeU8_2_2 =
    __tuple_impl<u8, ElementOfImplCorpusType, __tuple_leaf<0, u8>, __tuple_leaf<1, usize>>;

pub type TupleImplU8U8 = __tuple_impl<u8, u8, __tuple_leaf<0, u8>, __tuple_leaf<1, u8>>;

pub type TupleImplStr_2 = __tuple_impl<u32, Ptr<u8>, __tuple_leaf<0, u32>, __tuple_leaf<1, Ptr<u8>>>;

pub type TupleImplU32U32 = __tuple_impl<u32, u32, __tuple_leaf<0, u32>, __tuple_leaf<1, u32>>;

pub type TupleImplLabelU32 =
    __tuple_impl<u32, Ptr<label::Label>, __tuple_leaf<0, u32>, __tuple_leaf<1, Ptr<label::Label>>>;

pub type TupleImplIgnoreType =
    __tuple_impl<Ptr<usize>, Ptr<__ignore_type>, __tuple_leaf<0, Ptr<usize>>, __tuple_leaf<1, Ptr<__ignore_type>>>;

pub type TupleImplStringRef =
    __tuple_impl<Ptr<usize>, Ptr<string>, __tuple_leaf<0, Ptr<usize>>, __tuple_leaf<1, Ptr<string>>>;

pub type TupleImplU64 = __tuple_impl<u64, u64, __tuple_leaf<0, u64>, __tuple_leaf<1, u64>>;

pub type TupleImplStringBasicStringUsize = __tuple_impl<usize, string, __tuple_leaf<0, usize>, __tuple_leaf<1, string>>;

pub type TupleImplUsizeUsize = __tuple_impl<usize, usize, __tuple_leaf<0, usize>, __tuple_leaf<1, usize>>;

pub type TupleImplI32U16 = __tuple_impl<u16, i32, __tuple_leaf<0, u16>, __tuple_leaf<1, i32>>;

pub type TupleImplI16_2U16 = __tuple_impl<u16, i16, __tuple_leaf<0, u16>, __tuple_leaf<1, i16>>;

pub type TupleImplU32U16 = __tuple_impl<u16, u32, __tuple_leaf<0, u16>, __tuple_leaf<1, u32>>;

pub type TupleImplU16 = __tuple_impl<u16, u16, __tuple_leaf<0, u16>, __tuple_leaf<1, u16>>;

pub type TupleImplLabelU16 =
    __tuple_impl<u16, Ptr<label::Label>, __tuple_leaf<0, u16>, __tuple_leaf<1, Ptr<label::Label>>>;

pub type TupleImplRegisterRepresentationU16 =
    __tuple_impl<u16, RegisterRepresentation, __tuple_leaf<0, u16>, __tuple_leaf<1, RegisterRepresentation>>;

pub type TupleImplStackCheckFlagU16 =
    __tuple_impl<u16, StackCheckFlag, __tuple_leaf<0, u16>, __tuple_leaf<1, StackCheckFlag>>;

pub type TupleImplContextMove = __tuple_impl<
    Ptr<Ptr<Isolate>>,
    Ptr<Local<v8_context::Context>>,
    __tuple_leaf<0, Ptr<Ptr<Isolate>>>,
    __tuple_leaf<1, Ptr<Local<v8_context::Context>>>,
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

pub type TupleImplI8ArrayU32 = __tuple_impl<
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
    Ptr<flags_impl::Flag>,
    Ptr<flags_impl::Flag>,
    __tuple_leaf<0, Ptr<flags_impl::Flag>>,
    __tuple_leaf<1, Ptr<flags_impl::Flag>>,
>;

pub type TupleImplDeoptimizeReasonFloat64_2 =
    __tuple_impl<Float64, DeoptimizeReason, __tuple_leaf<0, Float64>, __tuple_leaf<1, DeoptimizeReason>>;

pub type TupleImplI32IotaViewArgsNoSpreadClosure = __tuple_impl<
    Handle_2<FeedbackVector>,
    transform_view<ConstructWithSpreadArgsNoSpreadClosure>,
    __tuple_leaf<0, Handle_2<FeedbackVector>>,
    __tuple_leaf<1, transform_view<ConstructWithSpreadArgsNoSpreadClosure>>,
>;

pub type TupleImplI32IotaView = __tuple_impl<
    Handle_2<FeedbackVector>,
    transform_view<ArgsFromToClosure<3, maglev_ir::Construct>>,
    __tuple_leaf<0, Handle_2<FeedbackVector>>,
    TupleLeafI32IotaView1,
>;

pub type TupleImplRegisterRefNativeContext = __tuple_impl<
    Ptr<Handle_2<NativeContext>>,
    Ptr<register_x64::Register>,
    __tuple_leaf<0, Ptr<Handle_2<NativeContext>>>,
    __tuple_leaf<1, Ptr<register_x64::Register>>,
>;

pub type TupleImplInputMoveNativeContext = __tuple_impl<
    Ptr<Handle_2<NativeContext>>,
    Ptr<Input>,
    __tuple_leaf<0, Ptr<Handle_2<NativeContext>>>,
    __tuple_leaf<1, Ptr<Input>>,
>;

pub type TupleImplObjectHandle = __tuple_impl<
    Ptr<Handle<Object>>,
    Ptr<Handle<Object>>,
    __tuple_leaf<0, Ptr<Handle<Object>>>,
    __tuple_leaf<1, Ptr<Handle<Object>>>,
>;

pub type TupleImplObjectMaybeHandle = __tuple_impl<
    Ptr<Handle<Object>>,
    Ptr<MaybeHandle<Object>>,
    __tuple_leaf<0, Ptr<Handle<Object>>>,
    __tuple_leaf<1, Ptr<MaybeHandle<Object>>>,
>;

pub type TupleImplU32ScopeInfo =
    __tuple_impl<Handle_2<ScopeInfo>, u32, __tuple_leaf<0, Handle_2<ScopeInfo>>, __tuple_leaf<1, u32>>;

pub type TupleImplFeedbackCell = __tuple_impl<
    Handle_2<SharedFunctionInfo>,
    Handle_2<FeedbackCell>,
    __tuple_leaf<0, Handle_2<SharedFunctionInfo>>,
    __tuple_leaf<1, Handle_2<FeedbackCell>>,
>;

pub type TupleImplByteArray = __tuple_impl<
    Ptr<label::Label>,
    Handle_2<ByteArray>,
    __tuple_leaf<0, Ptr<label::Label>>,
    __tuple_leaf<1, Handle_2<ByteArray>>,
>;

pub type TupleImplU8ZoneVector = __tuple_impl<
    Ptr<label::Label>,
    ZoneVector<u8>,
    __tuple_leaf<0, Ptr<label::Label>>,
    __tuple_leaf<1, ZoneVector<u8>>,
>;

pub type TupleImplLazyDeoptOnThrowObjectConversion = __tuple_impl<
    ObjectConversion,
    LazyDeoptOnThrow,
    __tuple_leaf<0, ObjectConversion>,
    __tuple_leaf<1, LazyDeoptOnThrow>,
>;

pub type TupleImplRegisterRefRegister_2 = __tuple_impl<
    Ptr<register_x64::Register>,
    Ptr<register_x64::Register>,
    __tuple_leaf<0, Ptr<register_x64::Register>>,
    __tuple_leaf<1, Ptr<register_x64::Register>>,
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
    Ptr<TNode<Number>>,
    Ptr<TNode<Object>>,
    __tuple_leaf<0, Ptr<TNode<Number>>>,
    __tuple_leaf<1, Ptr<TNode<Object>>>,
>;

pub type TupleImplI32AbstractCode =
    __tuple_impl<Tagged<AbstractCode>, i32, __tuple_leaf<0, Tagged<AbstractCode>>, __tuple_leaf<1, i32>>;

pub type TupleImplF64XsumResult = __tuple_impl<XsumResult, f64, __tuple_leaf<0, XsumResult>, __tuple_leaf<1, f64>>;

pub type TupleImplSharedFlagStrongAliasCheckForNull =
    __tuple_impl<CheckForNull, SharedFlag, __tuple_leaf<0, CheckForNull>, __tuple_leaf<1, SharedFlag>>;

pub type TupleImplControl =
    __tuple_impl<Ptr<Effect>, Ptr<Control>, __tuple_leaf<0, Ptr<Effect>>, __tuple_leaf<1, Ptr<Control>>>;

pub type TupleImplFeedbackSourceGrowFastElementsMode = __tuple_impl<
    GrowFastElementsMode,
    FeedbackSource,
    __tuple_leaf<0, GrowFastElementsMode>,
    __tuple_leaf<1, FeedbackSource>,
>;

pub type TupleImplDeoptimizeReasonHeapObjectRef_2 =
    __tuple_impl<HeapObjectRef, DeoptimizeReason, __tuple_leaf<0, HeapObjectRef>, __tuple_leaf<1, DeoptimizeReason>>;

pub type TupleImplDeoptimizeReasonInternalizedStringRef_2 = __tuple_impl<
    InternalizedStringRef,
    DeoptimizeReason,
    __tuple_leaf<0, InternalizedStringRef>,
    __tuple_leaf<1, DeoptimizeReason>,
>;

pub type TupleImplElementsKindRef = __tuple_impl<
    Ptr<JSTypedArrayRef>,
    Ptr<ElementsKind>,
    __tuple_leaf<0, Ptr<JSTypedArrayRef>>,
    __tuple_leaf<1, Ptr<ElementsKind>>,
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
    __tuple_impl<Ptr<Node>, Ptr<Node>, __tuple_leaf<0, Ptr<Node>>, __tuple_leaf<1, Ptr<Node>>>;

pub type TupleImplI32ArgumentsLengthOpKind =
    __tuple_impl<ArgumentsLengthOpKind, i32, __tuple_leaf<0, ArgumentsLengthOpKind>, __tuple_leaf<1, i32>>;

pub type TupleImplI32AtomicWord32PairOpKind =
    __tuple_impl<AtomicWord32PairOpKind, i32, __tuple_leaf<0, AtomicWord32PairOpKind>, __tuple_leaf<1, i32>>;

pub type TupleImplBoolBlock = __tuple_impl<Ptr<Block>, bool, __tuple_leaf<0, Ptr<Block>>, __tuple_leaf<1, bool>>;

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
    __tuple_impl<Ptr<Register>, Ptr<u32>, __tuple_leaf<0, Ptr<Register>>, __tuple_leaf<1, Ptr<u32>>>;

pub type TupleImplNodeTypeRegister = __tuple_impl<Register, NodeType, __tuple_leaf<0, Register>, __tuple_leaf<1, u32>>;

pub type TupleImplAbortReason_2 =
    __tuple_impl<AssertCondition, AbortReason, __tuple_leaf<0, AssertCondition>, __tuple_leaf<1, AbortReason>>;

pub type TupleImplDeoptimizeReasonAssertCondition_2 = __tuple_impl<
    AssertCondition,
    DeoptimizeReason,
    __tuple_leaf<0, AssertCondition>,
    __tuple_leaf<1, DeoptimizeReason>,
>;

pub type TupleImplSmiTagged =
    __tuple_impl<Ptr<Input>, Ptr<TaggedSmi>, __tuple_leaf<0, Ptr<Input>>, __tuple_leaf<1, Ptr<TaggedSmi>>>;

pub type TupleImplInputMoveInput_2 =
    __tuple_impl<Ptr<Input>, Ptr<Input>, __tuple_leaf<0, Ptr<Input>>, __tuple_leaf<1, Ptr<Input>>>;

pub type TupleImplU32Input = __tuple_impl<Input, u32, __tuple_leaf<0, Input>, __tuple_leaf<1, u32>>;

pub type TupleImplSmiTagged_2 = __tuple_impl<Input, TaggedSmi, __tuple_leaf<0, Input>, __tuple_leaf<1, TaggedSmi>>;

pub type TupleImplInput = __tuple_impl<Input, Input, __tuple_leaf<0, Input>, __tuple_leaf<1, Input>>;

pub type TupleImplCheckDerivedConstructResultMove = __tuple_impl<
    Ptr<Ptr<MaglevAssembler>>,
    Ptr<Ptr<CheckDerivedConstructResult>>,
    __tuple_leaf<0, Ptr<Ptr<MaglevAssembler>>>,
    __tuple_leaf<1, Ptr<Ptr<CheckDerivedConstructResult>>>,
>;

pub type TupleImplThrowIfNotCallableMove = __tuple_impl<
    Ptr<Ptr<MaglevAssembler>>,
    Ptr<Ptr<ThrowIfNotCallable>>,
    __tuple_leaf<0, Ptr<Ptr<MaglevAssembler>>>,
    __tuple_leaf<1, Ptr<Ptr<ThrowIfNotCallable>>>,
>;

pub type TupleImplThrowIfNotSuperConstructorMove = __tuple_impl<
    Ptr<Ptr<MaglevAssembler>>,
    Ptr<Ptr<ThrowIfNotSuperConstructor>>,
    __tuple_leaf<0, Ptr<Ptr<MaglevAssembler>>>,
    __tuple_leaf<1, Ptr<Ptr<ThrowIfNotSuperConstructor>>>,
>;

pub type TupleImplThrowReferenceErrorIfTdzHoleMove = __tuple_impl<
    Ptr<Ptr<MaglevAssembler>>,
    Ptr<Ptr<ThrowReferenceErrorIfTdzHole>>,
    __tuple_leaf<0, Ptr<Ptr<MaglevAssembler>>>,
    __tuple_leaf<1, Ptr<Ptr<ThrowReferenceErrorIfTdzHole>>>,
>;

pub type TupleImplThrowSuperAlreadyCalledIfNotTdzHoleMove = __tuple_impl<
    Ptr<Ptr<MaglevAssembler>>,
    Ptr<Ptr<ThrowSuperAlreadyCalledIfNotTdzHole>>,
    __tuple_leaf<0, Ptr<Ptr<MaglevAssembler>>>,
    __tuple_leaf<1, Ptr<Ptr<ThrowSuperAlreadyCalledIfNotTdzHole>>>,
>;

pub type TupleImplThrowSuperNotCalledIfTdzHoleMove = __tuple_impl<
    Ptr<Ptr<MaglevAssembler>>,
    Ptr<Ptr<ThrowSuperNotCalledIfTdzHole>>,
    __tuple_leaf<0, Ptr<Ptr<MaglevAssembler>>>,
    __tuple_leaf<1, Ptr<Ptr<ThrowSuperNotCalledIfTdzHole>>>,
>;

pub type TupleImplCheckDerivedConstructResult = __tuple_impl<
    Ptr<MaglevAssembler>,
    Ptr<CheckDerivedConstructResult>,
    __tuple_leaf<0, Ptr<MaglevAssembler>>,
    __tuple_leaf<1, Ptr<CheckDerivedConstructResult>>,
>;

pub type TupleImplThrowIfNotCallable = __tuple_impl<
    Ptr<MaglevAssembler>,
    Ptr<ThrowIfNotCallable>,
    __tuple_leaf<0, Ptr<MaglevAssembler>>,
    __tuple_leaf<1, Ptr<ThrowIfNotCallable>>,
>;

pub type TupleImplThrowIfNotSuperConstructor = __tuple_impl<
    Ptr<MaglevAssembler>,
    Ptr<ThrowIfNotSuperConstructor>,
    __tuple_leaf<0, Ptr<MaglevAssembler>>,
    __tuple_leaf<1, Ptr<ThrowIfNotSuperConstructor>>,
>;

pub type TupleImplThrowReferenceErrorIfTdzHole = __tuple_impl<
    Ptr<MaglevAssembler>,
    Ptr<ThrowReferenceErrorIfTdzHole>,
    __tuple_leaf<0, Ptr<MaglevAssembler>>,
    __tuple_leaf<1, Ptr<ThrowReferenceErrorIfTdzHole>>,
>;

pub type TupleImplThrowSuperAlreadyCalledIfNotTdzHole = __tuple_impl<
    Ptr<MaglevAssembler>,
    Ptr<ThrowSuperAlreadyCalledIfNotTdzHole>,
    __tuple_leaf<0, Ptr<MaglevAssembler>>,
    __tuple_leaf<1, Ptr<ThrowSuperAlreadyCalledIfNotTdzHole>>,
>;

pub type TupleImplThrowSuperNotCalledIfTdzHole = __tuple_impl<
    Ptr<MaglevAssembler>,
    Ptr<ThrowSuperNotCalledIfTdzHole>,
    __tuple_leaf<0, Ptr<MaglevAssembler>>,
    __tuple_leaf<1, Ptr<ThrowSuperNotCalledIfTdzHole>>,
>;

pub type TupleImplI32ValueNode =
    __tuple_impl<Ptr<ValueNode>, i32, __tuple_leaf<0, Ptr<ValueNode>>, __tuple_leaf<1, i32>>;

pub type TupleImplNodeZoneLabelRef = __tuple_impl<
    ZoneLabelRef,
    Ptr<maglev_ir::Node>,
    __tuple_leaf<0, ZoneLabelRef>,
    __tuple_leaf<1, Ptr<maglev_ir::Node>>,
>;

pub type TupleImplU32StandardCharacterSet =
    __tuple_impl<StandardCharacterSet, u32, __tuple_leaf<0, i8>, __tuple_leaf<1, u32>>;

pub type TupleImplLabelStandardCharacterSet =
    __tuple_impl<StandardCharacterSet, Ptr<label::Label>, __tuple_leaf<0, i8>, __tuple_leaf<1, Ptr<label::Label>>>;

pub type TupleImplTrapIdValueType = __tuple_impl<ValueType, TrapId, __tuple_leaf<0, ValueType>, __tuple_leaf<1, i32>>;

pub type TupleImplFnRef = __tuple_impl<
    Ptr<Option<unsafe extern "C" fn()>>,
    Ptr<Option<unsafe extern "C" fn()>>,
    TupleLeafFnRef<0>,
    TupleLeafFnRef<1>,
>;

impl TupleImplI32Str {
    #[inline]
    pub unsafe fn with___forward_args_i8<const N: usize>(
        p1: __forward_args,
        __args: Ptr<[i8; N]>,
        __args_2: i32,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::with_value_i8(__args),
            base___tuple_leaf_: __tuple_leaf::with_value(__args_2),
            _of: PhantomData,
        }
    }
}

impl<_Tp0: Copy> __tuple_impl<_Tp0, _Tp0, __tuple_leaf<0, _Tp0>, __tuple_leaf<1, _Tp0>> {
    #[inline]
    pub unsafe fn construct_with___forward_args_2(&self, p1: __forward_args, __args: Ptr<_Tp0>, __args_2: Ptr<_Tp0>)
    where
        __tuple_leaf<0, _Tp0>: Construct<_Tp0>,
        __tuple_leaf<1, _Tp0>: Construct<_Tp0>,
    {
        <__tuple_leaf<0, _Tp0> as Construct<_Tp0>>::construct(self, __args);
        <__tuple_leaf<1, _Tp0> as Construct<_Tp0>>::construct(&self.base___tuple_leaf_, __args_2);
    }

    #[inline]
    pub unsafe fn construct_copy_3(&self, other: Ptr<Self>)
    where
        __tuple_leaf<0, _Tp0>: ConstructCopy,
        __tuple_leaf<1, _Tp0>: ConstructCopy,
    {
        <__tuple_leaf<0, _Tp0> as ConstructCopy>::construct_copy(self, other.cast());
        <__tuple_leaf<1, _Tp0> as ConstructCopy>::construct_copy(
            &self.base___tuple_leaf_,
            other.base___tuple_leaf_.p(),
        );
    }

    #[inline]
    pub unsafe fn construct_move_tuple_impl(&self, other: Ptr<Self>)
    where
        __tuple_leaf<0, _Tp0>: ConstructMove,
        __tuple_leaf<1, _Tp0>: ConstructMove,
    {
        <__tuple_leaf<0, _Tp0> as ConstructMove>::construct_move(self, other.cast());
        <__tuple_leaf<1, _Tp0> as ConstructMove>::construct_move(
            &self.base___tuple_leaf_,
            other.base___tuple_leaf_.p(),
        );
    }
}

impl<_Tp1: Copy>
    __tuple_impl<
        unique_ptr<__thread_struct, default_delete<__thread_struct>>,
        _Tp1,
        TupleLeafThreadStruct,
        __tuple_leaf<1, _Tp1>,
    >
{
    #[inline]
    pub unsafe fn with___forward_args_thread_struct(
        p1: __forward_args,
        __args: Ptr<unique_ptr<__thread_struct, default_delete<__thread_struct>>>,
        __args_2: Ptr<_Tp1>,
    ) -> Self {
        Self {
            base___tuple_leaf: TupleLeafThreadStruct::with_value_2(__args),
            base___tuple_leaf_: __tuple_leaf::with_value_3(__args_2),
            _of: PhantomData,
        }
    }
}

impl<_Tp1: Copy> __tuple_impl<usize, _Tp1, __tuple_leaf<0, usize>, __tuple_leaf<1, _Tp1>> {
    #[inline]
    pub unsafe fn new_copy_2(other: Ptr<Self>) -> Self
    where
        __tuple_leaf<1, _Tp1>: NewCopy,
    {
        Self {
            base___tuple_leaf: other.base___tuple_leaf,
            base___tuple_leaf_: <__tuple_leaf<1, _Tp1> as NewCopy>::new_copy(other.base___tuple_leaf_.p()),
            _of: PhantomData,
        }
    }
}

impl<T: Copy> NewWithForwardArgs<string, T, string, T>
    for __tuple_impl<string, T, __tuple_leaf<0, string>, __tuple_leaf<1, T>>
where
    T: NewWithZone<Ptr<T>, false, (), (), (), false>,
{
    #[inline(always)]
    unsafe fn new(p1: __forward_args, __args: Ptr<string>, __args_2: Ptr<T>) -> Self {
        __tuple_impl::<string, T, __tuple_leaf<0, string>, __tuple_leaf<1, T>>::with___forward_args_2(
            p1, __args, __args_2,
        )
    }
}

impl<T: Copy, U: Copy> NewWithForwardArgs<T, U, Ptr<T>, Ptr<U>>
    for __tuple_impl<T, U, __tuple_leaf<0, T>, __tuple_leaf<1, U>>
where
    T: NewWithZone<Ptr<T>, false, (), (), (), false>,
    U: NewWithZone<Ptr<U>, false, (), (), (), false>,
{
    #[inline(always)]
    unsafe fn new(p1: __forward_args, __args: Ptr<T>, __args_2: Ptr<U>) -> Self {
        __tuple_impl::<T, U, __tuple_leaf<0, T>, __tuple_leaf<1, U>>::with___forward_args_2(p1, __args, __args_2)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tuple_2<_Tp0, _Tp1> {
    pub __base: __tuple_impl<_Tp0, _Tp1, __tuple_leaf<0, _Tp0>, __tuple_leaf<1, _Tp1>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleMember<_Tp1> {
    pub __base: __tuple_impl<rt::MemberFn, _Tp1, __tuple_leaf<0, rt::MemberFn>, __tuple_leaf<1, _Tp1>>,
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
    pub __base: TupleImplI8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tuple_3<_Tp0> {
    pub __base: __tuple_impl<_Tp0, i32, __tuple_leaf<0, _Tp0>, __tuple_leaf<1, i32>>,
}

impl<T: Copy, U: Copy> tuple_2<Ptr<T>, Ptr<U>> {
    #[inline]
    pub unsafe fn new(__t: Ptr<T>, __t_2: Ptr<U>) -> Self {
        Self {
            __base:
                __tuple_impl::<Ptr<T>, Ptr<U>, __tuple_leaf<0, Ptr<T>>, __tuple_leaf<1, Ptr<U>>>::with___forward_args(
                    __forward_args { _empty: 0 },
                    __t,
                    __t_2,
                ),
        }
    }

    #[inline]
    pub unsafe fn new_0(__u: Ptr<T>, __u_2: Ptr<U>) -> Self {
        Self {
            __base:
                __tuple_impl::<Ptr<T>, Ptr<U>, __tuple_leaf<0, Ptr<T>>, __tuple_leaf<1, Ptr<U>>>::with___forward_args(
                    __forward_args { _empty: 0 },
                    __u,
                    __u_2,
                ),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleElementOfImplArbitraryImpl<_Tp0, _Tp1> {
    pub __base: __tuple_impl<_Tp0, _Tp1, __tuple_leaf<0, _Tp0>, __tuple_leaf<1, _Tp1>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleSequenceContainerOfImpl<_Tp0> {
    pub __base: __tuple_impl<_Tp0, _Tp0, __tuple_leaf<0, _Tp0>, __tuple_leaf<1, _Tp0>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleListList<_Tp0> {
    pub __base: __tuple_impl<_Tp0, _Tp0, __tuple_leaf<0, _Tp0>, __tuple_leaf<1, _Tp0>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleOptionalOptional<_Tp0, _Tp1> {
    pub __base: __tuple_impl<_Tp0, _Tp1, __tuple_leaf<0, _Tp0>, __tuple_leaf<1, _Tp1>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleOptionalOptional_3<_Tp0, _Tp1> {
    pub __base: __tuple_impl<_Tp0, _Tp1, __tuple_leaf<0, _Tp0>, __tuple_leaf<1, _Tp1>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleOptionalOptional_2<_Tp0, _Tp1> {
    pub __base: __tuple_impl<_Tp0, _Tp1, __tuple_leaf<0, _Tp0>, __tuple_leaf<1, _Tp1>>,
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

impl<T: Copy> TupleU32<Ptr<T>> {
    #[inline]
    pub unsafe fn new(__u: u32, __u_2: Ptr<T>) -> Self {
        Self {
            __base: __tuple_impl::<u32, Ptr<T>, __tuple_leaf<0, u32>, __tuple_leaf<1, Ptr<T>>>::with___forward_args(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
            ),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleU32<_Tp1> {
    pub __base: __tuple_impl<u32, _Tp1, __tuple_leaf<0, u32>, __tuple_leaf<1, _Tp1>>,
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
        __tuple_impl<Handle_2<FeedbackVector>, A01, __tuple_leaf<0, Handle_2<FeedbackVector>>, __tuple_leaf<1, A01>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleVV<_Tp0> {
    pub __base: __tuple_impl<_Tp0, _Tp0, __tuple_leaf<0, _Tp0>, __tuple_leaf<1, _Tp0>>,
}

impl<T: Copy> TupleFeedbackVectorFeedbackVector<transform_view<T>> {
    #[inline]
    pub unsafe fn new(__t: Handle_2<FeedbackVector>, __t_2: transform_view<T>) -> Self {
        Self {
            __base: __tuple_impl::<
                Handle_2<FeedbackVector>,
                transform_view<T>,
                __tuple_leaf<0, Handle_2<FeedbackVector>>,
                __tuple_leaf<1, transform_view<T>>,
            >::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2),
        }
    }
}

impl tuple_3<Ptr<i8>> {
    #[inline]
    pub unsafe fn new<const N: usize>(__u: Ptr<[i8; N]>, __u_2: i32) -> Self {
        Self { __base: TupleImplI32Str::with___forward_args_i8(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl TupleU16Label {
    #[inline]
    pub unsafe fn new(__u: u16, __u_2: Ptr<label::Label>) -> Self {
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
    pub unsafe fn with_2_values(__u: V<T>, __u_2: V<T>) -> Self {
        Self {
            __base: __tuple_impl::<V<T>, V<T>, __tuple_leaf<0, V<T>>, __tuple_leaf<1, V<T>>>::with___forward_args(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
            ),
        }
    }
}

impl tuple_3<Ptr<ValueNode>> {
    #[inline]
    pub unsafe fn new(__u: Ptr<ValueNode>, __u_2: i32) -> Self {
        Self { __base: TupleImplI32ValueNode::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl TupleStandardCharacterSetLabel {
    #[inline]
    pub unsafe fn new(__u: StandardCharacterSet, __u_2: Ptr<label::Label>) -> Self {
        Self {
            __base: TupleImplLabelStandardCharacterSet::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2),
        }
    }
}
