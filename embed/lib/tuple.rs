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
use crate::src::base::growing_circular_queue::Allocate;
#[cfg(feature = "v8")]
use crate::src::codegen::source_position::SourcePosition;
#[cfg(feature = "v8")]
use crate::src::codegen::x64::register_x64::Register;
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
use crate::src::interpreter::bytecode_register;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{
    CheckDerivedConstructResult, ThrowIfNotCallable, ThrowIfNotSuperConstructor, ThrowReferenceErrorIfTdzHole,
    ThrowSuperAlreadyCalledIfNotTdzHole, ThrowSuperNotCalledIfTdzHole,
};
#[cfg(feature = "v8")]
use crate::src::objects::abstract_code::AbstractCode;
#[cfg(feature = "v8")]
use crate::src::objects::shared_function_info::SharedFunctionInfoInlineability;

#[inline]
pub unsafe fn __tuple_compare_equal_i32_1_i32<_Tp: Copy, T: Copy>(
    __x: *const _Tp,
    __y: *const tuple_2<*mut i32, *mut T, __tuple_leaf<0, *mut i32>, __tuple_leaf<1, *mut T>>,
) -> bool
where
    *const _Tp: maglev_ir::Get<i32, 0, i32, T>,
{
    __tuple_compare_equal(__x, __y) && *<*const _Tp as maglev_ir::Get<i32, 0, i32, T>>::get(__x) == *get_copy_0(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_tuple_1_2<_Tp: Copy, T: Copy, U: Copy>(
    __x: *const _Tp,
    __y: *const tuple_2<*mut T, *mut U, __tuple_leaf<0, *mut T>, __tuple_leaf<1, *mut U>>,
) -> bool
where
    *const _Tp: maglev_ir::Get<T, 0, T, U>,
    T: Eq<T>,
{
    __tuple_compare_equal(__x, __y)
        && <T as Eq<T>>::eq(*<*const _Tp as maglev_ir::Get<T, 0, T, U>>::get(__x), *get_copy_0(__y))
}

#[inline]
pub unsafe fn __tuple_compare_equal_heap_object_ref_tuple(
    __x: *const TupleHeapObjectRef,
    __y: *const TupleHeapObjectRefMove,
) -> bool {
    __tuple_compare_equal(__x, __y) && eq_object_ref((*get_copy_heap_object_ref_0(__x)).base, (*get_copy_0(__y)).base)
}

#[inline]
pub unsafe fn __tuple_compare_equal_assert_condition_1_tuple<_Tp: Copy, T: Copy>(
    __x: *const _Tp,
    __y: *const tuple_2<*mut AssertCondition, *mut T, __tuple_leaf<0, *mut AssertCondition>, __tuple_leaf<1, *mut T>>,
) -> bool
where
    *const _Tp: maglev_ir::Get<AssertCondition, 0, AssertCondition, T>,
{
    __tuple_compare_equal(__x, __y)
        && *<*const _Tp as maglev_ir::Get<AssertCondition, 0, AssertCondition, T>>::get(__x) == *get_copy_0(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_tuple_2<_Tp: Copy, T: Copy>(
    __x: *const _Tp,
    __y: *const tuple_2<*mut T, *mut DeoptimizeReason, __tuple_leaf<0, *mut T>, __tuple_leaf<1, *mut DeoptimizeReason>>,
) -> bool
where
    *const _Tp: TupleCompareEqualI32Mut<
            T,
            DeoptimizeReason,
            tuple_2<*mut T, *mut DeoptimizeReason, __tuple_leaf<0, *mut T>, __tuple_leaf<1, *mut DeoptimizeReason>>,
        > + maglev_ir::Get_2<DeoptimizeReason, T, DeoptimizeReason>,
{
    <*const _Tp as TupleCompareEqualI32Mut<
        T,
        DeoptimizeReason,
        tuple_2<*mut T, *mut DeoptimizeReason, __tuple_leaf<0, *mut T>, __tuple_leaf<1, *mut DeoptimizeReason>>,
    >>::__tuple_compare_equal(__x, __y)
        && *<*const _Tp as maglev_ir::Get_2<DeoptimizeReason, T, DeoptimizeReason>>::get(__x) == *get_copy_1(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_i32_2_i32_ref(
    __x: *const TupleI32MaybeAssignedFlag,
    __y: *const TupleI32RefMaybeAssignedFlag,
) -> bool {
    __tuple_compare_equal_i32_1_i32(__x, __y) && *get_copy_i32_1_maybe_assigned_flag(__x) == *get_copy_1(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_register(__x: *const TupleRegisterNodeType, __y: *const TupleRegisterMove) -> bool {
    __tuple_compare_equal_tuple_1_2(__x, __y) && *get_copy_register_node_type_1(__x) == *get_copy_1(__y)
}

impl<T: Copy, _Tp: Copy>
    TupleCompareEqualI32Mut<i32, T, tuple_2<*mut i32, *mut T, __tuple_leaf<0, *mut i32>, __tuple_leaf<1, *mut T>>>
    for *const _Tp
where
    Self: maglev_ir::Get<i32, 0, i32, T>,
{
    #[inline(always)]
    unsafe fn __tuple_compare_equal(
        __x: Self,
        __y: *const tuple_2<*mut i32, *mut T, __tuple_leaf<0, *mut i32>, __tuple_leaf<1, *mut T>>,
    ) -> bool {
        __tuple_compare_equal_i32_1_i32::<_Tp, T>(__x, __y)
    }
}

impl TupleCompareEqualI32Mut<HeapObjectRef, DeoptimizeReason, TupleHeapObjectRefMove> for *const TupleHeapObjectRef {
    #[inline(always)]
    unsafe fn __tuple_compare_equal(__x: Self, __y: *const TupleHeapObjectRefMove) -> bool {
        __tuple_compare_equal_heap_object_ref_tuple(__x, __y)
    }
}

rt::forward!(*const TupleInternalizedStringRef as TupleCompareEqualI32Mut<InternalizedStringRef, DeoptimizeReason, TupleInternalizedStringRefRef>: __tuple_compare_equal(__x: Self, __y: *const TupleInternalizedStringRefRef) -> bool = crate::src::copies::lib::tuple::__tuple_compare_equal_internalized_string_ref);

impl<T: Copy, _Tp: Copy>
    TupleCompareEqualI32Mut<
        AssertCondition,
        T,
        tuple_2<*mut AssertCondition, *mut T, __tuple_leaf<0, *mut AssertCondition>, __tuple_leaf<1, *mut T>>,
    > for *const _Tp
where
    Self: maglev_ir::Get<AssertCondition, 0, AssertCondition, T>,
{
    #[inline(always)]
    unsafe fn __tuple_compare_equal(
        __x: Self,
        __y: *const tuple_2<
            *mut AssertCondition,
            *mut T,
            __tuple_leaf<0, *mut AssertCondition>,
            __tuple_leaf<1, *mut T>,
        >,
    ) -> bool {
        __tuple_compare_equal_assert_condition_1_tuple::<_Tp, T>(__x, __y)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleLeafFnRef<const IP: usize> {
    pub __value: *mut Option<unsafe extern "C" fn()>,
}

pub type TupleLeafFnFunction = __tuple_leaf<1, function<__policy_func<unsafe fn(*const __policy_storage, i32)>>>;

impl<const IP: usize, T: Copy> __tuple_leaf<IP, vector<T, allocator<T>>> {
    #[inline]
    pub unsafe fn with_value_vector(__t: *mut vector<T, allocator<T>>) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        allocator<T>: Allocate<T>,
    {
        Self { __value: vector::<T, allocator<T>>::new_copy(__t) }
    }
}

impl<const IP: usize> TupleLeafFnRef<IP> {
    #[inline]
    pub unsafe fn with_value(__t: *mut Option<unsafe extern "C" fn()>) -> Self { Self { __value: __t } }

    #[inline]
    pub unsafe fn get_mut_2(this: *mut Self) -> *mut Option<unsafe extern "C" fn()> { (*this).__value }
}

pub type TupleImplRegisterSnapshotMoveRegisterRegister = __tuple_impl_6<
    *mut *mut MaglevAssembler,
    *mut RegisterSnapshot,
    *mut Register,
    *mut *mut HasInPrototypeChain,
    *mut ZoneLabelRef,
>;

pub type TupleImplRegisterSnapshotRegisterMaglevAssembler =
    __tuple_impl_6<*mut MaglevAssembler, RegisterSnapshot, Register, *mut HasInPrototypeChain, ZoneLabelRef>;

pub type TupleImplRegisterRegisterRegisterSnapshot = TupleImplUsize_4<
    RegisterSnapshot,
    Register,
    Register,
    Register,
    *mut HasInPrototypeChain,
    ZoneLabelRef,
    ZoneLabelRef,
>;

pub type TupleImplRegisterMoveRegister = __tuple_impl_8<
    *mut *mut MaglevAssembler,
    *mut Register,
    *mut Register,
    *mut Register,
    *mut Register,
    *mut *mut StoreContextSlotWithWriteBarrier,
    *mut ZoneLabelRef,
    *mut ZoneLabelRef,
>;

pub type TupleImplRegisterMoveMapRef = __tuple_impl_8<
    *mut *mut MaglevAssembler,
    *mut Register,
    *mut Register,
    *mut RegisterSnapshot,
    *mut MapRef,
    *mut bool,
    *mut ZoneLabelRef,
    *mut optional<Register>,
>;

pub type TupleImplRegisterRegisterMaglevAssembler = __tuple_impl_8<
    *mut MaglevAssembler,
    Register,
    Register,
    Register,
    Register,
    *mut StoreContextSlotWithWriteBarrier,
    ZoneLabelRef,
    ZoneLabelRef,
>;

pub type TupleImplRegisterMapRef = __tuple_impl_8<
    *mut MaglevAssembler,
    Register,
    Register,
    RegisterSnapshot,
    MapRef,
    bool,
    ZoneLabelRef,
    optional<Register>,
>;

pub type TupleImplRegisterStoreContextSlotWithWriteBarrier = __tuple_impl_4<
    Register,
    Register,
    Register,
    Register,
    *mut StoreContextSlotWithWriteBarrier,
    ZoneLabelRef,
    ZoneLabelRef,
>;

pub type TupleImplRegisterBool =
    __tuple_impl_4<Register, Register, RegisterSnapshot, MapRef, bool, ZoneLabelRef, optional<Register>>;

pub type TupleImplBuiltinStringPrototypeCharCodeOrCodePointAtModeMove = __tuple_impl_4<
    *mut *mut MaglevAssembler,
    *mut BuiltinStringPrototypeCharCodeOrCodePointAtMode,
    *mut RegisterSnapshot,
    *mut ZoneLabelRef,
    *mut Register,
    *mut Register,
    *mut Register,
>;

pub type TupleImplZoneLabelRefMoveRegisterTrustedPointerTag = __tuple_impl_4<
    *mut *mut MaglevAssembler,
    *mut ZoneLabelRef,
    *mut Register,
    *mut i32,
    *mut Register,
    *mut RegisterSnapshot,
    *mut TrustedPointerTag,
>;

pub type TupleImplZoneLabelRefMoveRegisterValueIsCompressed = __tuple_impl_4<
    *mut *mut MaglevAssembler,
    *mut ZoneLabelRef,
    *mut Register,
    *mut i32,
    *mut Register,
    *mut RegisterSnapshot,
    *mut ValueIsCompressed,
>;

pub type TupleImplZoneLabelRefMoveRegisterValueIsCompressed_2 = __tuple_impl_4<
    *mut *mut MaglevAssembler,
    *mut ZoneLabelRef,
    *mut Register,
    *mut Register,
    *mut Register,
    *mut RegisterSnapshot,
    *mut ValueIsCompressed,
>;

pub type TupleImplBuiltinStringPrototypeCharCodeOrCodePointAtMode = __tuple_impl_4<
    *mut MaglevAssembler,
    BuiltinStringPrototypeCharCodeOrCodePointAtMode,
    RegisterSnapshot,
    ZoneLabelRef,
    Register,
    Register,
    Register,
>;

pub type TupleImplZoneLabelRefRegisterRegister =
    __tuple_impl_4<*mut MaglevAssembler, ZoneLabelRef, Register, i32, Register, RegisterSnapshot, TrustedPointerTag>;

pub type TupleImplZoneLabelRefRegisterRegister_2 =
    __tuple_impl_4<*mut MaglevAssembler, ZoneLabelRef, Register, i32, Register, RegisterSnapshot, ValueIsCompressed>;

pub type TupleImplZoneLabelRefRegisterRegister_3 = __tuple_impl_4<
    *mut MaglevAssembler,
    ZoneLabelRef,
    Register,
    Register,
    Register,
    RegisterSnapshot,
    ValueIsCompressed,
>;

pub type TupleImplRegisterSnapshotRegisterBuiltinStringPrototypeCharCodeOrCodePointAtMode = TupleImplUsize_3<
    BuiltinStringPrototypeCharCodeOrCodePointAtMode,
    RegisterSnapshot,
    ZoneLabelRef,
    Register,
    Register,
    Register,
>;

pub type TupleImplRegisterRefRegister = TupleImplUsize_3<
    *mut Input,
    *mut Register,
    *mut Register,
    *mut Handle<Name>,
    *mut TaggedTaggedIndex,
    *mut Handle<FeedbackVector>,
>;

pub type TupleImplObjectConversionMove = TupleImplUsize_3<
    *mut *mut MaglevAssembler,
    *mut ObjectConversion,
    *mut Register,
    *mut Register,
    *mut *mut ToNumberOrNumeric,
    *mut ZoneLabelRef,
>;

pub type TupleImplRegisterMoveRegisterSnapshot = TupleImplUsize_3<
    *mut *mut MaglevAssembler,
    *mut Register,
    *mut Register,
    *mut Register,
    *mut RegisterSnapshot,
    *mut ZoneLabelRef,
>;

pub type TupleImplRegisterMoveZoneLabelRefRegister = TupleImplUsize_3<
    *mut *mut MaglevAssembler,
    *mut Register,
    *mut Register,
    *mut Register,
    *mut ZoneLabelRef,
    *mut *mut Int32ToNumber,
>;

pub type TupleImplRegisterSnapshotMoveZoneLabelRefI32 = TupleImplUsize_3<
    *mut *mut MaglevAssembler,
    *mut RegisterSnapshot,
    *mut Register,
    *mut Builtin,
    *mut i32,
    *mut ZoneLabelRef,
>;

pub type TupleImplRegisterSnapshotMoveZoneLabelRefRegister = TupleImplUsize_3<
    *mut *mut MaglevAssembler,
    *mut RegisterSnapshot,
    *mut Register,
    *mut Builtin,
    *mut Register,
    *mut ZoneLabelRef,
>;

pub type TupleImplRegisterSnapshotMoveRegisterZoneLabelRef = TupleImplUsize_3<
    *mut *mut MaglevAssembler,
    *mut RegisterSnapshot,
    *mut ZoneLabelRef,
    *mut Register,
    *mut Register,
    *mut Register,
>;

pub type TupleImplRegisterSnapshotMoveMigrateMapIfNeeded = TupleImplUsize_3<
    *mut *mut MaglevAssembler,
    *mut RegisterSnapshot,
    *mut ZoneLabelRef,
    *mut Register,
    *mut Register,
    *mut *mut MigrateMapIfNeeded,
>;

pub type TupleImplZoneLabelRefMoveRegisterUsize = TupleImplUsize_3<
    *mut *mut MaglevAssembler,
    *mut ZoneLabelRef,
    *mut Register,
    *mut Register,
    *mut Register,
    *mut *mut MaybeGrowFastElements,
>;

pub type TupleImplZoneLabelRefMoveLoadDictionaryField = TupleImplUsize_3<
    *mut *mut MaglevAssembler,
    *mut ZoneLabelRef,
    *mut *mut LoadDictionaryField,
    *mut Register,
    *mut Register,
    *mut Register,
>;

pub type TupleImplZoneLabelRefMoveReduceInterruptBudgetForLoop = TupleImplUsize_3<
    *mut *mut MaglevAssembler,
    *mut ZoneLabelRef,
    *mut *mut ReduceInterruptBudgetForLoop,
    *mut Register,
    *mut Register,
    *mut FeedbackSlot,
>;

pub type TupleImplObjectConversion =
    TupleImplUsize_3<*mut MaglevAssembler, ObjectConversion, Register, Register, *mut ToNumberOrNumeric, ZoneLabelRef>;

pub type TupleImplRegisterRegisterSnapshotZoneLabelRef =
    TupleImplUsize_3<*mut MaglevAssembler, Register, Register, Register, RegisterSnapshot, ZoneLabelRef>;

pub type TupleImplRegisterZoneLabelRefRegister =
    TupleImplUsize_3<*mut MaglevAssembler, Register, Register, Register, ZoneLabelRef, *mut Int32ToNumber>;

pub type TupleImplRegisterSnapshotZoneLabelRefI32 =
    TupleImplUsize_3<*mut MaglevAssembler, RegisterSnapshot, Register, Builtin, i32, ZoneLabelRef>;

pub type TupleImplRegisterSnapshotZoneLabelRefRegister =
    TupleImplUsize_3<*mut MaglevAssembler, RegisterSnapshot, Register, Builtin, Register, ZoneLabelRef>;

pub type TupleImplRegisterSnapshotRegisterMaglevAssembler_2 =
    TupleImplUsize_3<*mut MaglevAssembler, RegisterSnapshot, ZoneLabelRef, Register, Register, Register>;

pub type TupleImplRegisterSnapshotMigrateMapIfNeeded =
    TupleImplUsize_3<*mut MaglevAssembler, RegisterSnapshot, ZoneLabelRef, Register, Register, *mut MigrateMapIfNeeded>;

pub type TupleImplZoneLabelRefRegisterRegister_4 =
    TupleImplUsize_3<*mut MaglevAssembler, ZoneLabelRef, Register, Register, Register, *mut MaybeGrowFastElements>;

pub type TupleImplZoneLabelRefLoadDictionaryField =
    TupleImplUsize_3<*mut MaglevAssembler, ZoneLabelRef, *mut LoadDictionaryField, Register, Register, Register>;

pub type TupleImplZoneLabelRefReduceInterruptBudgetForLoop = TupleImplUsize_3<
    *mut MaglevAssembler,
    ZoneLabelRef,
    *mut ReduceInterruptBudgetForLoop,
    Register,
    Register,
    FeedbackSlot,
>;

pub type TupleImplRegisterRegisterSnapshotTrustedPointerTag =
    TupleImplUsize_3<ZoneLabelRef, Register, i32, Register, RegisterSnapshot, TrustedPointerTag>;

pub type TupleImplRegisterRegisterSnapshotValueIsCompressed =
    TupleImplUsize_3<ZoneLabelRef, Register, i32, Register, RegisterSnapshot, ValueIsCompressed>;

pub type TupleImplRegisterRegisterSnapshotValueIsCompressed_2 =
    TupleImplUsize_3<ZoneLabelRef, Register, Register, Register, RegisterSnapshot, ValueIsCompressed>;

pub type TupleImplRegisterZoneLabelRefToNumberOrNumeric =
    __tuple_impl_5<ObjectConversion, Register, Register, *mut ToNumberOrNumeric, ZoneLabelRef>;

pub type TupleImplRegisterFeedbackVector =
    __tuple_impl_5<Register, Register, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>;

pub type TupleImplRegisterZoneLabelRefRegisterSnapshot =
    __tuple_impl_5<Register, Register, Register, RegisterSnapshot, ZoneLabelRef>;

pub type TupleImplRegisterInt32ToNumber =
    __tuple_impl_5<Register, Register, Register, ZoneLabelRef, *mut Int32ToNumber>;

pub type TupleImplRegisterRefName =
    __tuple_impl_5<*mut Input, *mut Register, *mut Handle<Name>, *mut TaggedTaggedIndex, *mut Handle<FeedbackVector>>;

pub type TupleImplRegisterMoveZoneLabelRefLoadContextSlot = __tuple_impl_5<
    *mut *mut MaglevAssembler,
    *mut Register,
    *mut Register,
    *mut *mut LoadContextSlot,
    *mut ZoneLabelRef,
>;

pub type TupleImplRegisterMoveCheckedObjectToIndex = __tuple_impl_5<
    *mut *mut MaglevAssembler,
    *mut Register,
    *mut Register,
    *mut ZoneLabelRef,
    *mut *mut CheckedObjectToIndex,
>;

pub type TupleImplRegisterMoveIntPtrToNumber = __tuple_impl_5<
    *mut *mut MaglevAssembler,
    *mut Register,
    *mut Register,
    *mut ZoneLabelRef,
    *mut *mut IntPtrToNumber,
>;

pub type TupleImplRegisterMoveUint32ToNumber = __tuple_impl_5<
    *mut *mut MaglevAssembler,
    *mut Register,
    *mut Register,
    *mut ZoneLabelRef,
    *mut *mut Uint32ToNumber,
>;

pub type TupleImplRegisterMoveZoneLabelRefZoneLabelRef =
    __tuple_impl_5<*mut *mut MaglevAssembler, *mut Register, *mut Register, *mut ZoneLabelRef, *mut ZoneLabelRef>;

pub type TupleImplXMMRegisterMove =
    __tuple_impl_5<*mut *mut MaglevAssembler, *mut XMMRegister, *mut Register, *mut ZoneLabelRef, *mut ZoneLabelRef>;

pub type TupleImplZoneLabelRefMoveRegister5 = __tuple_impl_5<
    *mut *mut MaglevAssembler,
    *mut ZoneLabelRef,
    *mut Register,
    *mut Register,
    *mut *mut Int32ModulusWithOverflow,
>;

pub type TupleImplZoneLabelRefMoveRegister5_2 =
    __tuple_impl_5<*mut *mut MaglevAssembler, *mut ZoneLabelRef, *mut Register, *mut Register, *mut RegisterSnapshot>;

pub type TupleImplZoneLabelRefMoveCheckedInternalizedString = __tuple_impl_5<
    *mut *mut MaglevAssembler,
    *mut ZoneLabelRef,
    *mut *mut CheckedInternalizedString,
    *mut Register,
    *mut Register,
>;

pub type TupleImplRegisterZoneLabelRefLoadContextSlot =
    __tuple_impl_5<*mut MaglevAssembler, Register, Register, *mut LoadContextSlot, ZoneLabelRef>;

pub type TupleImplRegisterCheckedObjectToIndex =
    __tuple_impl_5<*mut MaglevAssembler, Register, Register, ZoneLabelRef, *mut CheckedObjectToIndex>;

pub type TupleImplRegisterIntPtrToNumber =
    __tuple_impl_5<*mut MaglevAssembler, Register, Register, ZoneLabelRef, *mut IntPtrToNumber>;

pub type TupleImplRegisterUint32ToNumber =
    __tuple_impl_5<*mut MaglevAssembler, Register, Register, ZoneLabelRef, *mut Uint32ToNumber>;

pub type TupleImplRegisterZoneLabelRefZoneLabelRef =
    __tuple_impl_5<*mut MaglevAssembler, Register, Register, ZoneLabelRef, ZoneLabelRef>;

pub type TupleImplXMMRegister = __tuple_impl_5<*mut MaglevAssembler, XMMRegister, Register, ZoneLabelRef, ZoneLabelRef>;

pub type TupleImplZoneLabelRefRegisterInt32ModulusWithOverflow =
    __tuple_impl_5<*mut MaglevAssembler, ZoneLabelRef, Register, Register, *mut Int32ModulusWithOverflow>;

pub type TupleImplZoneLabelRefRegisterRegisterSnapshot =
    __tuple_impl_5<*mut MaglevAssembler, ZoneLabelRef, Register, Register, RegisterSnapshot>;

pub type TupleImplZoneLabelRefCheckedInternalizedString =
    __tuple_impl_5<*mut MaglevAssembler, ZoneLabelRef, *mut CheckedInternalizedString, Register, Register>;

pub type TupleImplRegisterZoneLabelRefI32 = __tuple_impl_5<RegisterSnapshot, Register, Builtin, i32, ZoneLabelRef>;

pub type TupleImplRegisterZoneLabelRefRegister_2 =
    __tuple_impl_5<RegisterSnapshot, Register, Builtin, Register, ZoneLabelRef>;

pub type TupleImplZoneLabelRefRegisterRegister_5 =
    __tuple_impl_5<RegisterSnapshot, ZoneLabelRef, Register, Register, Register>;

pub type TupleImplZoneLabelRefRegisterMigrateMapIfNeeded =
    __tuple_impl_5<RegisterSnapshot, ZoneLabelRef, Register, Register, *mut MigrateMapIfNeeded>;

pub type TupleImplRegisterMaybeGrowFastElements =
    __tuple_impl_5<ZoneLabelRef, Register, Register, Register, *mut MaybeGrowFastElements>;

pub type TupleImplLoadDictionaryField =
    __tuple_impl_5<ZoneLabelRef, *mut LoadDictionaryField, Register, Register, Register>;

pub type TupleImplReduceInterruptBudgetForLoop =
    __tuple_impl_5<ZoneLabelRef, *mut ReduceInterruptBudgetForLoop, Register, Register, FeedbackSlot>;

pub type TupleImplNameRegister = TupleImplUsize_2<Register, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl<_Tp0, _Tp1, T, U> {
    pub base___tuple_leaf: T,
    pub base___tuple_leaf_: U,
    pub _of: PhantomData<(_Tp0, _Tp1)>,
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
    *const StructType,
    ModuleTypeIndex,
    __tuple_leaf<0, *const StructType>,
    __tuple_leaf<1, ModuleTypeIndex>,
>;

pub type TupleImplF64F64 = __tuple_impl<f64, f64, __tuple_leaf<0, f64>, __tuple_leaf<1, f64>>;

pub type TupleImplF32 = __tuple_impl<f32, f32, __tuple_leaf<0, f32>, __tuple_leaf<1, f32>>;

impl<_Tp0: Copy, _Tp1: Copy> __tuple_impl<_Tp0, _Tp1, __tuple_leaf<0, _Tp0>, __tuple_leaf<1, _Tp1>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        _Tp1: Dtor<(), (), (), 0, 0, 0>,
        _Tp0: Dtor<(), (), (), 0, 0, 0>,
    {
        __tuple_leaf::<1, _Tp1>::destroy(rt::base_after::<__tuple_leaf<0, _Tp0>, _, _>(this));
        __tuple_leaf::<0, _Tp0>::destroy(this as *mut __tuple_leaf<0, _Tp0>);
    }

    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        _Tp1: Dtor<(), (), (), 0, 0, 0>,
        _Tp0: Dtor<(), (), (), 0, 0, 0>,
    {
        __tuple_leaf::<1, _Tp1>::destroy(&raw mut (*this).base___tuple_leaf_);
        __tuple_leaf::<0, _Tp0>::destroy(this as *mut __tuple_leaf<0, _Tp0>);
    }

    #[inline]
    pub unsafe fn destroy_5(this: *mut Self)
    where
        _Tp1: Dtor<(), (), (), 0, 0, 0>,
    {
        __tuple_leaf::<1, _Tp1>::destroy(&raw mut (*this).base___tuple_leaf_);
    }

    #[inline]
    pub unsafe fn destroy_4(this: *mut Self)
    where
        _Tp0: Dtor<(), (), (), 0, 0, 0>,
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
    pub unsafe fn with___forward_args_3(p1: __forward_args, __args: _Tp0, __args_2: *const _Tp1) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::with_value(__args),
            base___tuple_leaf_: __tuple_leaf::with_value_6(__args_2),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn construct_with___forward_args(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut _Tp0,
        __args_2: *mut _Tp1,
    ) where
        _Tp0: Ctor<*mut _Tp0, 0, (), (), (), (), (), (), (), (), (), ()>,
        _Tp1: Ctor<*mut _Tp1, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        __tuple_leaf::<0, _Tp0>::construct_with_move(this as *mut __tuple_leaf<0, _Tp0>, __args);
        __tuple_leaf::<1, _Tp1>::construct_with_move(rt::base_after::<__tuple_leaf<0, _Tp0>, _, _>(this), __args_2);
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
        __tuple_leaf::<0, _Tp0>::construct_with_move_2(this as *mut __tuple_leaf<0, _Tp0>, __args);
        __tuple_leaf::<1, _Tp1>::construct_with_move_2(rt::base_after::<__tuple_leaf<0, _Tp0>, _, _>(this), __args_2);
    }

    #[inline]
    pub unsafe fn with___forward_args_2<T: Copy, U: Copy>(p1: __forward_args, __args: T, __args_2: U) -> Self
    where
        _Tp0: NewWithZone<T, (), false, (), (), false>,
        _Tp1: NewWithZone<U, (), false, (), (), false>,
    {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, _Tp0>::with_value_2::<T>(__args),
            base___tuple_leaf_: __tuple_leaf::<1, _Tp1>::with_value_2::<U>(__args_2),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn with___forward_args_4<T: Copy>(p1: __forward_args, __args: _Tp0, __args_2: T) -> Self
    where
        _Tp1: NewWithZone<T, (), false, (), (), false>,
    {
        Self {
            base___tuple_leaf: __tuple_leaf::with_value(__args),
            base___tuple_leaf_: __tuple_leaf::<1, _Tp1>::with_value_2::<T>(__args_2),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn construct_with___forward_args_4(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut _Tp0,
        __args_2: *mut _Tp1,
    ) where
        _Tp0: Ctor<*mut _Tp0, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        __tuple_leaf::<0, _Tp0>::construct_with_move(this as *mut __tuple_leaf<0, _Tp0>, __args);
        (*this).base___tuple_leaf_ = __tuple_leaf::with_value(*__args_2);
    }

    #[inline]
    pub unsafe fn with___forward_args_move<T: Copy>(p1: __forward_args, __args: T, __args_2: *mut _Tp1) -> Self
    where
        _Tp0: NewWithZone<T, (), false, (), (), false>,
    {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, _Tp0>::with_value_2::<T>(__args),
            base___tuple_leaf_: __tuple_leaf::with_value(*__args_2),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn with___forward_args_move_2(p1: __forward_args, __args: *mut _Tp0, __args_2: _Tp1) -> Self
    where
        _Tp0: NewWithZone<*mut _Tp0, (), false, (), (), false>,
    {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, _Tp0>::with_value_2::<*mut _Tp0>(__args),
            base___tuple_leaf_: __tuple_leaf::<1, _Tp1>::with_value(__args_2),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn with___forward_args_move_3(p1: __forward_args, __args: *mut _Tp0, __args_2: _Tp1) -> Self {
        let mut this = Self {
            base___tuple_leaf: rt::room::<__tuple_leaf<0, _Tp0>>(),
            base___tuple_leaf_: rt::room::<__tuple_leaf<1, _Tp1>>(),
            _of: PhantomData,
        };
        __tuple_leaf::construct_with_move_3(&raw mut this as *mut __tuple_leaf<0, _Tp0>, __args);
        *rt::base_after::<__tuple_leaf<0, _Tp0>, _, __tuple_leaf<1, _Tp1>>(&raw mut this) =
            __tuple_leaf::<1, _Tp1>::with_value(__args_2);
        this
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self)
    where
        _Tp0: Ctor<*const _Tp0, 0, (), (), (), (), (), (), (), (), (), ()>,
        _Tp1: Ctor<*const _Tp1, 0, (), (), (), (), (), (), (), (), (), ()>,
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
    pub unsafe fn construct_copy_2(this: *mut Self, other: *const Self)
    where
        _Tp0: NewWithZone<*const _Tp0, (), false, (), (), false>,
        _Tp1: NewWithZone<*const _Tp1, (), false, (), (), false>,
    {
        *(this as *mut __tuple_leaf<0, _Tp0>) =
            __tuple_leaf::<0, _Tp0>::new_copy::<()>(other as *const __tuple_leaf<0, _Tp0>);
        *rt::base_after::<__tuple_leaf<0, _Tp0>, _, __tuple_leaf<1, _Tp1>>(this) = __tuple_leaf::<1, _Tp1>::new_copy::<()>(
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
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn construct_copy_4(this: *mut Self, other: *const Self)
    where
        _Tp0: NewWithZone<*const _Tp0, (), false, (), (), false>,
        _Tp1: Ctor<*const _Tp1, 0, (), (), (), (), (), (), (), (), (), ()>,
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
        _Tp0: Ctor<*mut _Tp0, 0, (), (), (), (), (), (), (), (), (), ()>,
        _Tp1: Ctor<*mut _Tp1, 0, (), (), (), (), (), (), (), (), (), ()>,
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
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn construct_move_3(this: *mut Self, other: *mut Self)
    where
        _Tp0: Ctor<*mut _Tp0, 0, (), (), (), (), (), (), (), (), (), ()>,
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
            _of: PhantomData,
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
            base___tuple_leaf: TupleLeafThreadStruct::with_value_2(__args),
            base___tuple_leaf_: __tuple_leaf::with_value_3(__args_2),
            _of: PhantomData,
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
    *mut Register,
    __tuple_leaf<0, *mut Handle<NativeContext>>,
    __tuple_leaf<1, *mut Register>,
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

pub type TupleImplRegisterRefRegister_2 =
    __tuple_impl<*mut Register, *mut Register, __tuple_leaf<0, *mut Register>, __tuple_leaf<1, *mut Register>>;

pub type TupleImplRegister = __tuple_impl<Register, Register, __tuple_leaf<0, Register>, __tuple_leaf<1, Register>>;

pub type TupleImplZoneLabelRefUsize =
    __tuple_impl<Register, ZoneLabelRef, __tuple_leaf<0, Register>, __tuple_leaf<1, ZoneLabelRef>>;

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

pub type TupleImplNodeTypeMoveRegister = __tuple_impl<
    *mut bytecode_register::Register,
    *mut u32,
    __tuple_leaf<0, *mut bytecode_register::Register>,
    __tuple_leaf<1, *mut u32>,
>;

pub type TupleImplNodeTypeRegister = __tuple_impl<
    bytecode_register::Register,
    NodeType,
    __tuple_leaf<0, bytecode_register::Register>,
    __tuple_leaf<1, u32>,
>;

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

impl<_Tp1: Copy> __tuple_impl<rt::MemberFn, _Tp1, __tuple_leaf<0, rt::MemberFn>, __tuple_leaf<1, _Tp1>> {
    #[inline]
    pub unsafe fn with___forward_args_member(p1: __forward_args, __args: *mut rt::MemberFn, __args_2: _Tp1) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::with_value_3(__args),
            base___tuple_leaf_: __tuple_leaf::with_value(__args_2),
            _of: PhantomData,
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
            base___tuple_leaf: __tuple_leaf::with_value_i8(__args),
            base___tuple_leaf_: __tuple_leaf::with_value(__args_2),
            _of: PhantomData,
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
        _Tp0: Ctor<*mut _Tp0, 0, (), (), (), (), (), (), (), (), (), ()>,
        __policy_func<unsafe fn(*mut U, *const __policy_storage)>: functional::NewMove,
        U: NewWithZone<*mut U, (), false, (), (), false>,
    {
        __tuple_leaf::<0, _Tp0>::construct_with_move(this as *mut __tuple_leaf<0, _Tp0>, __args);
        __tuple_leaf::<1, ElementOfImpl<T, U>>::construct_with_move_2(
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
        _Tp0: Ctor<*mut _Tp0, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        __tuple_leaf::<0, _Tp0>::construct_with_move(this as *mut __tuple_leaf<0, _Tp0>, __args);
        __tuple_leaf::<1, _Tp0>::construct_with_move(&raw mut (*this).base___tuple_leaf_, __args_2);
    }

    #[inline]
    pub unsafe fn construct_copy_3(this: *mut Self, other: *const Self)
    where
        _Tp0: Ctor<*const _Tp0, 0, (), (), (), (), (), (), (), (), (), ()>,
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
        _Tp0: Ctor<*mut _Tp0, 0, (), (), (), (), (), (), (), (), (), ()>,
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
            _of: PhantomData,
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
            _of: PhantomData,
        }
    }
}

rt::forward!(*mut TupleNativeModuleRef as MemberwiseForwardAssign<TupleNativeModule, shared_ptr<NativeModule>, bool>: __memberwise_forward_assign(__dest: Self, __source: *mut TupleNativeModule, p3: __type_list<shared_ptr<NativeModule>, bool>, p4: __integer_sequence_2) = crate::src::copies::lib::tuple::__memberwise_forward_assign);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tuple_2<_Tp0, _Tp1, T, U> {
    pub __base: __tuple_impl<_Tp0, _Tp1, T, U>,
    pub _of: PhantomData<(_Tp0, _Tp1)>,
}

pub type TupleBoolMoveBigInt =
    tuple_2<*mut bool, *mut V<BigInt>, __tuple_leaf<0, *mut bool>, __tuple_leaf<1, *mut V<BigInt>>>;

pub type TupleBoolMoveBoolean =
    tuple_2<*mut bool, *mut V<Boolean>, __tuple_leaf<0, *mut bool>, __tuple_leaf<1, *mut V<Boolean>>>;

pub type TupleBoolMoveHeapObject =
    tuple_2<*mut bool, *mut V<HeapObject>, __tuple_leaf<0, *mut bool>, __tuple_leaf<1, *mut V<HeapObject>>>;

pub type TupleBoolMoveInternalizedString = tuple_2<
    *mut bool,
    *mut V<InternalizedString>,
    __tuple_leaf<0, *mut bool>,
    __tuple_leaf<1, *mut V<InternalizedString>>,
>;

pub type TupleBoolMoveMap = tuple_2<*mut bool, *mut V<Map>, __tuple_leaf<0, *mut bool>, __tuple_leaf<1, *mut V<Map>>>;

pub type TupleBoolMoveObject =
    tuple_2<*mut bool, *mut V<Object>, __tuple_leaf<0, *mut bool>, __tuple_leaf<1, *mut V<Object>>>;

pub type TupleBoolMoveSmiV = tuple_2<*mut bool, *mut V<Smi>, __tuple_leaf<0, *mut bool>, __tuple_leaf<1, *mut V<Smi>>>;

pub type TupleBoolMoveString =
    tuple_2<*mut bool, *mut V<String>, __tuple_leaf<0, *mut bool>, __tuple_leaf<1, *mut V<String>>>;

pub type TupleBoolMoveFixedArray = tuple_2<
    *mut bool,
    *mut V<Union<FixedArray, FixedDoubleArray>>,
    __tuple_leaf<0, *mut bool>,
    TupleLeafFixedArrayMove,
>;

pub type TupleBoolMoveHeapNumber =
    tuple_2<*mut bool, *mut V<Union<HeapNumber, Undefined>>, __tuple_leaf<0, *mut bool>, TupleLeafHeapNumberMove>;

pub type TupleBoolMoveSmi =
    tuple_2<*mut bool, *mut V<Union3<Smi, HeapNumber, Undefined>>, __tuple_leaf<0, *mut bool>, TupleLeafSmiMove>;

pub type TupleBoolMoveNumber =
    tuple_2<*mut bool, *mut V<Number>, __tuple_leaf<0, *mut bool>, __tuple_leaf<1, *mut V<Number>>>;

pub type TupleBoolMoveWasmFuncRef =
    tuple_2<*mut bool, *mut V<WasmFuncRef>, __tuple_leaf<0, *mut bool>, __tuple_leaf<1, *mut V<WasmFuncRef>>>;

pub type TupleBoolMoveFloat64 =
    tuple_2<*mut bool, *mut V<index::Float64>, __tuple_leaf<0, *mut bool>, __tuple_leaf<1, *mut V<index::Float64>>>;

pub type TupleBoolMoveWord32_2 =
    tuple_2<*mut bool, *mut V<Word32>, __tuple_leaf<0, *mut bool>, __tuple_leaf<1, *mut V<Word32>>>;

pub type TupleBoolMoveWord64 =
    tuple_2<*mut bool, *mut V<Word64>, __tuple_leaf<0, *mut bool>, __tuple_leaf<1, *mut V<Word64>>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleMemberCanonicalEquality {
    pub __base: TupleImplCanonicalEquality,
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleElementOfImplArbitraryImpl<_Tp0, _Tp1> {
    pub __base: __tuple_impl<_Tp0, _Tp1, __tuple_leaf<0, _Tp0>, __tuple_leaf<1, _Tp1>>,
}

pub type TupleElementOfImplCorpusTypeRefU8 =
    tuple_2<*mut ElementOfImplCorpusType, *mut u8, __tuple_leaf<0, *mut usize>, __tuple_leaf<1, *mut u8>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleSequenceContainerOfImpl<_Tp0> {
    pub __base: __tuple_impl<_Tp0, _Tp0, __tuple_leaf<0, _Tp0>, __tuple_leaf<1, _Tp0>>,
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> TupleSequenceContainerOfImpl<SequenceContainerOfImpl<T, U, V, W, X>> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        __u: *mut SequenceContainerOfImpl<T, U, V, W, X>,
        __u_2: *mut SequenceContainerOfImpl<T, U, V, W, X>,
    ) where
        SequenceContainerOfImpl<T, U, V, W, X>:
            Ctor<*mut SequenceContainerOfImpl<T, U, V, W, X>, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        __tuple_impl::<
            SequenceContainerOfImpl<T, U, V, W, X>,
            SequenceContainerOfImpl<T, U, V, W, X>,
            __tuple_leaf<0, SequenceContainerOfImpl<T, U, V, W, X>>,
            __tuple_leaf<1, SequenceContainerOfImpl<T, U, V, W, X>>,
        >::construct_with___forward_args(&raw mut (*this).__base, __forward_args { _empty: 0 }, __u, __u_2);
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self)
    where
        SequenceContainerOfImpl<T, U, V, W, X>:
            Ctor<*const SequenceContainerOfImpl<T, U, V, W, X>, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        __tuple_impl::<
            SequenceContainerOfImpl<T, U, V, W, X>,
            SequenceContainerOfImpl<T, U, V, W, X>,
            __tuple_leaf<0, SequenceContainerOfImpl<T, U, V, W, X>>,
            __tuple_leaf<1, SequenceContainerOfImpl<T, U, V, W, X>>,
        >::construct_copy(&raw mut (*this).__base, &raw const (*other).__base);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self)
    where
        SequenceContainerOfImpl<T, U, V, W, X>:
            Ctor<*mut SequenceContainerOfImpl<T, U, V, W, X>, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        __tuple_impl::<
            SequenceContainerOfImpl<T, U, V, W, X>,
            SequenceContainerOfImpl<T, U, V, W, X>,
            __tuple_leaf<0, SequenceContainerOfImpl<T, U, V, W, X>>,
            __tuple_leaf<1, SequenceContainerOfImpl<T, U, V, W, X>>,
        >::construct_move(&raw mut (*this).__base, &raw mut (*other).__base);
    }
}

pub type TupleI32RefDeoptimizeReason =
    tuple_2<*mut i32, *mut DeoptimizeReason, __tuple_leaf<0, *mut i32>, __tuple_leaf<1, *mut DeoptimizeReason>>;

pub type TupleI32RefMaybeAssignedFlag =
    tuple_2<*mut i32, *mut MaybeAssignedFlag, __tuple_leaf<0, *mut i32>, __tuple_leaf<1, *mut MaybeAssignedFlag>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tuple_2_4<_Tp0, _Tp1> {
    pub __base: __tuple_impl<_Tp0, _Tp1, __tuple_leaf<0, _Tp0>, __tuple_leaf<1, _Tp1>>,
}

pub type TupleI32ListRef =
    tuple_2<*mut list<i32, allocator<i32>>, *mut list<i32, allocator<i32>>, TupleLeafI32List0_2, TupleLeafI32List1_2>;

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
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self)
    where
        list<T, allocator<T>>: Ctor<*const list<T, allocator<T>>, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        __tuple_impl::<
            list<T, allocator<T>>,
            list<T, allocator<T>>,
            __tuple_leaf<0, list<T, allocator<T>>>,
            __tuple_leaf<1, list<T, allocator<T>>>,
        >::construct_copy_3(&raw mut (*this).__base, &raw const (*other).__base);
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
        U: Dtor<(), (), (), 0, 0, 0>,
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        __tuple_impl::<
            optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>,
            optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>,
            __tuple_leaf<0, optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>>,
            __tuple_leaf<1, optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>>,
        >::destroy_2(&raw mut (*this).__base);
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
        T: Dtor<(), (), (), 0, 0, 0>,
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

pub type TupleOperationStateLiveness = tuple_2<
    *mut optional_2<FixedOpIndexSidetable<OperationStateLiveness>, OptionalMoveBaseOperationStateLiveness>,
    *mut SparseOpIndexSideTable<BlockIndex>,
    TupleLeafOperationStateLiveness,
    __tuple_leaf<1, *mut SparseOpIndexSideTable<BlockIndex>>,
>;

pub type TupleNativeModuleRef = tuple_2<
    *mut shared_ptr<NativeModule>,
    *mut bool,
    __tuple_leaf<0, *mut shared_ptr<NativeModule>>,
    __tuple_leaf<1, *mut bool>,
>;

pub type TupleStringRefString =
    tuple_2<*mut string, *mut string, __tuple_leaf<0, *mut string>, __tuple_leaf<1, *mut string>>;

pub type TupleI32VectorRef =
    tuple_2<*mut vector<i32, allocator<i32>>, *mut i32, TupleLeafI32Vector_2, __tuple_leaf<1, *mut i32>>;

pub type TupleWasmCode = tuple_2<
    *mut vector<*mut WasmCode, allocator<*mut WasmCode>>,
    *mut vector<WellKnownImport, allocator<WellKnownImport>>,
    TupleLeafWasmCode,
    TupleLeafWellKnownImport,
>;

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

pub type TupleU8Ref = tuple_2<
    *mut u8,
    *mut ElementOfImplCorpusType,
    __tuple_leaf<0, *mut u8>,
    __tuple_leaf<1, *mut ElementOfImplCorpusType>,
>;

pub type TupleUsizeRef = tuple_2<*mut usize, *mut string, __tuple_leaf<0, *mut usize>, __tuple_leaf<1, *mut string>>;

pub type TupleIsolateMove = tuple_2<
    *mut *mut Isolate,
    *mut Local<v8_context::Context>,
    __tuple_leaf<0, *mut *mut Isolate>,
    __tuple_leaf<1, *mut Local<v8_context::Context>>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleI8Array<_Tp0, _Tp1> {
    pub __base: __tuple_impl<_Tp0, _Tp1, __tuple_leaf<0, _Tp0>, __tuple_leaf<1, _Tp1>>,
}

pub type TupleFlagPtr = tuple_2<
    *mut flags_impl::Flag,
    *mut flags_impl::Flag,
    __tuple_leaf<0, *mut flags_impl::Flag>,
    __tuple_leaf<1, *mut flags_impl::Flag>,
>;

pub type TupleFloat64Ref =
    tuple_2<*mut Float64, *mut DeoptimizeReason, __tuple_leaf<0, *mut Float64>, __tuple_leaf<1, *mut DeoptimizeReason>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleFeedbackVectorFeedbackVector<A01> {
    pub __base:
        __tuple_impl<Handle<FeedbackVector>, A01, __tuple_leaf<0, Handle<FeedbackVector>>, __tuple_leaf<1, A01>>,
}

pub type TupleNativeContextRegister = tuple_2<
    *mut Handle<NativeContext>,
    *mut Register,
    __tuple_leaf<0, *mut Handle<NativeContext>>,
    __tuple_leaf<1, *mut Register>,
>;

pub type TupleNativeContextInput_2 = tuple_2<
    *mut Handle<NativeContext>,
    *mut Input,
    __tuple_leaf<0, *mut Handle<NativeContext>>,
    __tuple_leaf<1, *mut Input>,
>;

pub type TupleObjectHandleHandle = tuple_2<
    *mut Handle<Object>,
    *mut Handle<Object>,
    __tuple_leaf<0, *mut Handle<Object>>,
    __tuple_leaf<1, *mut Handle<Object>>,
>;

pub type TupleObjectHandleMaybeHandle = tuple_2<
    *mut Handle<Object>,
    *mut MaybeHandle<Object>,
    __tuple_leaf<0, *mut Handle<Object>>,
    __tuple_leaf<1, *mut MaybeHandle<Object>>,
>;

pub type TupleObjectConversionRegister =
    tuple_5<ObjectConversion, Register, Register, *mut ToNumberOrNumeric, ZoneLabelRef>;

pub type TupleRegisterRef =
    tuple_2<*mut Register, *mut Register, __tuple_leaf<0, *mut Register>, __tuple_leaf<1, *mut Register>>;

pub type TupleRegisterFeedbackVector = tuple_4<Register, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>;

pub type TupleRegisterTaggedIndex =
    tuple_5<Register, Register, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>;

pub type TupleRegisterRegister =
    tuple_7<Register, Register, Register, Register, *mut StoreContextSlotWithWriteBarrier, ZoneLabelRef, ZoneLabelRef>;

pub type TupleRegisterRegisterSnapshot = tuple_5<Register, Register, Register, RegisterSnapshot, ZoneLabelRef>;

pub type TupleRegisterZoneLabelRef = tuple_5<Register, Register, Register, ZoneLabelRef, *mut Int32ToNumber>;

pub type TupleRegisterMapRef =
    tuple_7<Register, Register, RegisterSnapshot, MapRef, bool, ZoneLabelRef, optional<Register>>;

pub type TupleNumber = tuple_2<
    *mut TNode<Number>,
    *mut TNode<Object>,
    __tuple_leaf<0, *mut TNode<Number>>,
    __tuple_leaf<1, *mut TNode<Object>>,
>;

pub type TupleEffect = tuple_2<*mut Effect, *mut Control, __tuple_leaf<0, *mut Effect>, __tuple_leaf<1, *mut Control>>;

pub type TupleHeapObjectRefMove = tuple_2<
    *mut HeapObjectRef,
    *mut DeoptimizeReason,
    __tuple_leaf<0, *mut HeapObjectRef>,
    __tuple_leaf<1, *mut DeoptimizeReason>,
>;

pub type TupleInternalizedStringRefRef = tuple_2<
    *mut InternalizedStringRef,
    *mut DeoptimizeReason,
    __tuple_leaf<0, *mut InternalizedStringRef>,
    __tuple_leaf<1, *mut DeoptimizeReason>,
>;

pub type TupleJSTypedArrayRefRef = tuple_2<
    *mut JSTypedArrayRef,
    *mut ElementsKind,
    __tuple_leaf<0, *mut JSTypedArrayRef>,
    __tuple_leaf<1, *mut ElementsKind>,
>;

pub type TupleNode = tuple_2<*mut Node, *mut Node, __tuple_leaf<0, *mut Node>, __tuple_leaf<1, *mut Node>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleVV<_Tp0> {
    pub __base: __tuple_impl<_Tp0, _Tp0, __tuple_leaf<0, _Tp0>, __tuple_leaf<1, _Tp0>>,
}

pub type TupleRegisterMove = tuple_2<
    *mut bytecode_register::Register,
    *mut u32,
    __tuple_leaf<0, *mut bytecode_register::Register>,
    __tuple_leaf<1, *mut u32>,
>;

pub type TupleAssertConditionMoveAbortReason = tuple_2<
    *mut AssertCondition,
    *mut AbortReason,
    __tuple_leaf<0, *mut AssertCondition>,
    __tuple_leaf<1, *mut AbortReason>,
>;

pub type TupleAssertConditionMoveDeoptimizeReason = tuple_2<
    *mut AssertCondition,
    *mut DeoptimizeReason,
    __tuple_leaf<0, *mut AssertCondition>,
    __tuple_leaf<1, *mut DeoptimizeReason>,
>;

pub type TupleBuiltinStringPrototypeCharCodeOrCodePointAtModeRegisterSnapshot = tuple_6<
    BuiltinStringPrototypeCharCodeOrCodePointAtMode,
    RegisterSnapshot,
    ZoneLabelRef,
    Register,
    Register,
    Register,
>;

pub type TupleInputMoveFeedbackVectorMoveRegister =
    tuple_5<*mut Input, *mut Register, *mut Handle<Name>, *mut TaggedTaggedIndex, *mut Handle<FeedbackVector>>;

pub type TupleInputMoveTaggedIndexRegister = tuple_6<
    *mut Input,
    *mut Register,
    *mut Register,
    *mut Handle<Name>,
    *mut TaggedTaggedIndex,
    *mut Handle<FeedbackVector>,
>;

pub type TupleInputMoveSmi =
    tuple_2<*mut Input, *mut TaggedSmi, __tuple_leaf<0, *mut Input>, __tuple_leaf<1, *mut TaggedSmi>>;

pub type TupleInputMoveInput_2 =
    tuple_2<*mut Input, *mut Input, __tuple_leaf<0, *mut Input>, __tuple_leaf<1, *mut Input>>;

pub type TupleMaglevAssemblerMoveToNumberOrNumeric = tuple_6<
    *mut *mut MaglevAssembler,
    *mut ObjectConversion,
    *mut Register,
    *mut Register,
    *mut *mut ToNumberOrNumeric,
    *mut ZoneLabelRef,
>;

pub type TupleMaglevAssemblerMoveRegisterStoreContextSlotWithWriteBarrier = tuple_8<
    *mut *mut MaglevAssembler,
    *mut Register,
    *mut Register,
    *mut Register,
    *mut Register,
    *mut *mut StoreContextSlotWithWriteBarrier,
    *mut ZoneLabelRef,
    *mut ZoneLabelRef,
>;

pub type TupleMaglevAssemblerMoveRegisterSnapshotRegister = tuple_6<
    *mut *mut MaglevAssembler,
    *mut Register,
    *mut Register,
    *mut Register,
    *mut RegisterSnapshot,
    *mut ZoneLabelRef,
>;

pub type TupleMaglevAssemblerMoveZoneLabelRefRegister = tuple_6<
    *mut *mut MaglevAssembler,
    *mut Register,
    *mut Register,
    *mut Register,
    *mut ZoneLabelRef,
    *mut *mut Int32ToNumber,
>;

pub type TupleMaglevAssemblerMoveZoneLabelRefLoadContextSlot =
    tuple_5<*mut *mut MaglevAssembler, *mut Register, *mut Register, *mut *mut LoadContextSlot, *mut ZoneLabelRef>;

pub type TupleMaglevAssemblerMoveMapRef = tuple_8<
    *mut *mut MaglevAssembler,
    *mut Register,
    *mut Register,
    *mut RegisterSnapshot,
    *mut MapRef,
    *mut bool,
    *mut ZoneLabelRef,
    *mut optional<Register>,
>;

pub type TupleMaglevAssemblerMoveCheckedObjectToIndex =
    tuple_5<*mut *mut MaglevAssembler, *mut Register, *mut Register, *mut ZoneLabelRef, *mut *mut CheckedObjectToIndex>;

pub type TupleMaglevAssemblerMoveIntPtrToNumber =
    tuple_5<*mut *mut MaglevAssembler, *mut Register, *mut Register, *mut ZoneLabelRef, *mut *mut IntPtrToNumber>;

pub type TupleMaglevAssemblerMoveUint32ToNumber =
    tuple_5<*mut *mut MaglevAssembler, *mut Register, *mut Register, *mut ZoneLabelRef, *mut *mut Uint32ToNumber>;

pub type TupleMaglevAssemblerMoveZoneLabelRefZoneLabelRef =
    tuple_5<*mut *mut MaglevAssembler, *mut Register, *mut Register, *mut ZoneLabelRef, *mut ZoneLabelRef>;

pub type TupleMaglevAssemblerMoveZoneLabelRefZoneLabelRef_2 =
    tuple_5<*mut *mut MaglevAssembler, *mut XMMRegister, *mut Register, *mut ZoneLabelRef, *mut ZoneLabelRef>;

pub type TupleMaglevAssemblerMoveRegisterRegister = tuple_7<
    *mut *mut MaglevAssembler,
    *mut BuiltinStringPrototypeCharCodeOrCodePointAtMode,
    *mut RegisterSnapshot,
    *mut ZoneLabelRef,
    *mut Register,
    *mut Register,
    *mut Register,
>;

pub type TupleMaglevAssemblerMoveCheckDerivedConstructResult = tuple_2<
    *mut *mut MaglevAssembler,
    *mut *mut CheckDerivedConstructResult,
    __tuple_leaf<0, *mut *mut MaglevAssembler>,
    __tuple_leaf<1, *mut *mut CheckDerivedConstructResult>,
>;

pub type TupleMaglevAssemblerMoveI32RegisterSnapshot =
    tuple_6<*mut *mut MaglevAssembler, *mut RegisterSnapshot, *mut Register, *mut Builtin, *mut i32, *mut ZoneLabelRef>;

pub type TupleMaglevAssemblerMoveRegisterZoneLabelRef = tuple_6<
    *mut *mut MaglevAssembler,
    *mut RegisterSnapshot,
    *mut Register,
    *mut Builtin,
    *mut Register,
    *mut ZoneLabelRef,
>;

pub type TupleMaglevAssemblerMoveRegisterRegister_2 = tuple_10<
    *mut *mut MaglevAssembler,
    *mut RegisterSnapshot,
    *mut Register,
    *mut *mut HasInPrototypeChain,
    *mut ZoneLabelRef,
>;

pub type TupleMaglevAssemblerMoveRegisterRegister_3 = tuple_6<
    *mut *mut MaglevAssembler,
    *mut RegisterSnapshot,
    *mut ZoneLabelRef,
    *mut Register,
    *mut Register,
    *mut Register,
>;

pub type TupleMaglevAssemblerMoveRegisterMigrateMapIfNeeded = tuple_6<
    *mut *mut MaglevAssembler,
    *mut RegisterSnapshot,
    *mut ZoneLabelRef,
    *mut Register,
    *mut Register,
    *mut *mut MigrateMapIfNeeded,
>;

pub type TupleMaglevAssemblerMoveThrowIfNotCallable = tuple_2<
    *mut *mut MaglevAssembler,
    *mut *mut ThrowIfNotCallable,
    __tuple_leaf<0, *mut *mut MaglevAssembler>,
    __tuple_leaf<1, *mut *mut ThrowIfNotCallable>,
>;

pub type TupleMaglevAssemblerMoveThrowIfNotSuperConstructor = tuple_2<
    *mut *mut MaglevAssembler,
    *mut *mut ThrowIfNotSuperConstructor,
    __tuple_leaf<0, *mut *mut MaglevAssembler>,
    __tuple_leaf<1, *mut *mut ThrowIfNotSuperConstructor>,
>;

pub type TupleMaglevAssemblerMoveThrowReferenceErrorIfTdzHole = tuple_2<
    *mut *mut MaglevAssembler,
    *mut *mut ThrowReferenceErrorIfTdzHole,
    __tuple_leaf<0, *mut *mut MaglevAssembler>,
    __tuple_leaf<1, *mut *mut ThrowReferenceErrorIfTdzHole>,
>;

pub type TupleMaglevAssemblerMoveThrowSuperAlreadyCalledIfNotTdzHole = tuple_2<
    *mut *mut MaglevAssembler,
    *mut *mut ThrowSuperAlreadyCalledIfNotTdzHole,
    __tuple_leaf<0, *mut *mut MaglevAssembler>,
    __tuple_leaf<1, *mut *mut ThrowSuperAlreadyCalledIfNotTdzHole>,
>;

pub type TupleMaglevAssemblerMoveThrowSuperNotCalledIfTdzHole = tuple_2<
    *mut *mut MaglevAssembler,
    *mut *mut ThrowSuperNotCalledIfTdzHole,
    __tuple_leaf<0, *mut *mut MaglevAssembler>,
    __tuple_leaf<1, *mut *mut ThrowSuperNotCalledIfTdzHole>,
>;

pub type TupleMaglevAssemblerMoveRegisterRegisterSnapshot = tuple_7<
    *mut *mut MaglevAssembler,
    *mut ZoneLabelRef,
    *mut Register,
    *mut i32,
    *mut Register,
    *mut RegisterSnapshot,
    *mut TrustedPointerTag,
>;

pub type TupleMaglevAssemblerMoveRegisterRegisterSnapshot_2 = tuple_7<
    *mut *mut MaglevAssembler,
    *mut ZoneLabelRef,
    *mut Register,
    *mut i32,
    *mut Register,
    *mut RegisterSnapshot,
    *mut ValueIsCompressed,
>;

pub type TupleMaglevAssemblerMoveRegisterMaybeGrowFastElements = tuple_6<
    *mut *mut MaglevAssembler,
    *mut ZoneLabelRef,
    *mut Register,
    *mut Register,
    *mut Register,
    *mut *mut MaybeGrowFastElements,
>;

pub type TupleMaglevAssemblerMoveRegisterRegisterSnapshot_3 = tuple_7<
    *mut *mut MaglevAssembler,
    *mut ZoneLabelRef,
    *mut Register,
    *mut Register,
    *mut Register,
    *mut RegisterSnapshot,
    *mut ValueIsCompressed,
>;

pub type TupleMaglevAssemblerMoveInt32ModulusWithOverflow = tuple_5<
    *mut *mut MaglevAssembler,
    *mut ZoneLabelRef,
    *mut Register,
    *mut Register,
    *mut *mut Int32ModulusWithOverflow,
>;

pub type TupleMaglevAssemblerMoveRegisterSnapshotZoneLabelRef =
    tuple_5<*mut *mut MaglevAssembler, *mut ZoneLabelRef, *mut Register, *mut Register, *mut RegisterSnapshot>;

pub type TupleMaglevAssemblerMoveRegister = tuple_5<
    *mut *mut MaglevAssembler,
    *mut ZoneLabelRef,
    *mut *mut CheckedInternalizedString,
    *mut Register,
    *mut Register,
>;

pub type TupleMaglevAssemblerMoveRegisterRegister_4 = tuple_6<
    *mut *mut MaglevAssembler,
    *mut ZoneLabelRef,
    *mut *mut LoadDictionaryField,
    *mut Register,
    *mut Register,
    *mut Register,
>;

pub type TupleMaglevAssemblerMoveRegisterFeedbackSlot = tuple_6<
    *mut *mut MaglevAssembler,
    *mut ZoneLabelRef,
    *mut *mut ReduceInterruptBudgetForLoop,
    *mut Register,
    *mut Register,
    *mut FeedbackSlot,
>;

pub type TupleMaglevAssemblerToNumberOrNumeric =
    tuple_6<*mut MaglevAssembler, ObjectConversion, Register, Register, *mut ToNumberOrNumeric, ZoneLabelRef>;

pub type TupleMaglevAssemblerRegisterStoreContextSlotWithWriteBarrier = tuple_8<
    *mut MaglevAssembler,
    Register,
    Register,
    Register,
    Register,
    *mut StoreContextSlotWithWriteBarrier,
    ZoneLabelRef,
    ZoneLabelRef,
>;

pub type TupleMaglevAssemblerRegisterSnapshotRegister =
    tuple_6<*mut MaglevAssembler, Register, Register, Register, RegisterSnapshot, ZoneLabelRef>;

pub type TupleMaglevAssemblerZoneLabelRefRegister =
    tuple_6<*mut MaglevAssembler, Register, Register, Register, ZoneLabelRef, *mut Int32ToNumber>;

pub type TupleMaglevAssemblerZoneLabelRefLoadContextSlot =
    tuple_5<*mut MaglevAssembler, Register, Register, *mut LoadContextSlot, ZoneLabelRef>;

pub type TupleMaglevAssemblerMapRef =
    tuple_8<*mut MaglevAssembler, Register, Register, RegisterSnapshot, MapRef, bool, ZoneLabelRef, optional<Register>>;

pub type TupleMaglevAssemblerCheckedObjectToIndex =
    tuple_5<*mut MaglevAssembler, Register, Register, ZoneLabelRef, *mut CheckedObjectToIndex>;

pub type TupleMaglevAssemblerIntPtrToNumber =
    tuple_5<*mut MaglevAssembler, Register, Register, ZoneLabelRef, *mut IntPtrToNumber>;

pub type TupleMaglevAssemblerUint32ToNumber =
    tuple_5<*mut MaglevAssembler, Register, Register, ZoneLabelRef, *mut Uint32ToNumber>;

pub type TupleMaglevAssemblerZoneLabelRefZoneLabelRef =
    tuple_5<*mut MaglevAssembler, Register, Register, ZoneLabelRef, ZoneLabelRef>;

pub type TupleMaglevAssemblerZoneLabelRefZoneLabelRef_2 =
    tuple_5<*mut MaglevAssembler, XMMRegister, Register, ZoneLabelRef, ZoneLabelRef>;

pub type TupleMaglevAssemblerRegisterRegister = tuple_7<
    *mut MaglevAssembler,
    BuiltinStringPrototypeCharCodeOrCodePointAtMode,
    RegisterSnapshot,
    ZoneLabelRef,
    Register,
    Register,
    Register,
>;

pub type TupleMaglevAssemblerCheckDerivedConstructResult = tuple_2<
    *mut MaglevAssembler,
    *mut CheckDerivedConstructResult,
    __tuple_leaf<0, *mut MaglevAssembler>,
    __tuple_leaf<1, *mut CheckDerivedConstructResult>,
>;

pub type TupleMaglevAssemblerI32RegisterSnapshot =
    tuple_6<*mut MaglevAssembler, RegisterSnapshot, Register, Builtin, i32, ZoneLabelRef>;

pub type TupleMaglevAssemblerRegisterZoneLabelRef =
    tuple_6<*mut MaglevAssembler, RegisterSnapshot, Register, Builtin, Register, ZoneLabelRef>;

pub type TupleMaglevAssemblerRegisterRegister_2 =
    tuple_10<*mut MaglevAssembler, RegisterSnapshot, Register, *mut HasInPrototypeChain, ZoneLabelRef>;

pub type TupleMaglevAssemblerRegisterRegister_3 =
    tuple_6<*mut MaglevAssembler, RegisterSnapshot, ZoneLabelRef, Register, Register, Register>;

pub type TupleMaglevAssemblerRegisterMigrateMapIfNeeded =
    tuple_6<*mut MaglevAssembler, RegisterSnapshot, ZoneLabelRef, Register, Register, *mut MigrateMapIfNeeded>;

pub type TupleMaglevAssemblerThrowIfNotCallable = tuple_2<
    *mut MaglevAssembler,
    *mut ThrowIfNotCallable,
    __tuple_leaf<0, *mut MaglevAssembler>,
    __tuple_leaf<1, *mut ThrowIfNotCallable>,
>;

pub type TupleMaglevAssemblerThrowIfNotSuperConstructor = tuple_2<
    *mut MaglevAssembler,
    *mut ThrowIfNotSuperConstructor,
    __tuple_leaf<0, *mut MaglevAssembler>,
    __tuple_leaf<1, *mut ThrowIfNotSuperConstructor>,
>;

pub type TupleMaglevAssemblerThrowReferenceErrorIfTdzHole = tuple_2<
    *mut MaglevAssembler,
    *mut ThrowReferenceErrorIfTdzHole,
    __tuple_leaf<0, *mut MaglevAssembler>,
    __tuple_leaf<1, *mut ThrowReferenceErrorIfTdzHole>,
>;

pub type TupleMaglevAssemblerThrowSuperAlreadyCalledIfNotTdzHole = tuple_2<
    *mut MaglevAssembler,
    *mut ThrowSuperAlreadyCalledIfNotTdzHole,
    __tuple_leaf<0, *mut MaglevAssembler>,
    __tuple_leaf<1, *mut ThrowSuperAlreadyCalledIfNotTdzHole>,
>;

pub type TupleMaglevAssemblerThrowSuperNotCalledIfTdzHole = tuple_2<
    *mut MaglevAssembler,
    *mut ThrowSuperNotCalledIfTdzHole,
    __tuple_leaf<0, *mut MaglevAssembler>,
    __tuple_leaf<1, *mut ThrowSuperNotCalledIfTdzHole>,
>;

pub type TupleMaglevAssemblerRegisterRegisterSnapshot =
    tuple_7<*mut MaglevAssembler, ZoneLabelRef, Register, i32, Register, RegisterSnapshot, TrustedPointerTag>;

pub type TupleMaglevAssemblerRegisterRegisterSnapshot_2 =
    tuple_7<*mut MaglevAssembler, ZoneLabelRef, Register, i32, Register, RegisterSnapshot, ValueIsCompressed>;

pub type TupleMaglevAssemblerRegisterMaybeGrowFastElements =
    tuple_6<*mut MaglevAssembler, ZoneLabelRef, Register, Register, Register, *mut MaybeGrowFastElements>;

pub type TupleMaglevAssemblerRegisterRegisterSnapshot_3 =
    tuple_7<*mut MaglevAssembler, ZoneLabelRef, Register, Register, Register, RegisterSnapshot, ValueIsCompressed>;

pub type TupleMaglevAssemblerInt32ModulusWithOverflow =
    tuple_5<*mut MaglevAssembler, ZoneLabelRef, Register, Register, *mut Int32ModulusWithOverflow>;

pub type TupleMaglevAssemblerRegisterSnapshotZoneLabelRef =
    tuple_5<*mut MaglevAssembler, ZoneLabelRef, Register, Register, RegisterSnapshot>;

pub type TupleMaglevAssemblerRegister =
    tuple_5<*mut MaglevAssembler, ZoneLabelRef, *mut CheckedInternalizedString, Register, Register>;

pub type TupleMaglevAssemblerRegisterRegister_4 =
    tuple_6<*mut MaglevAssembler, ZoneLabelRef, *mut LoadDictionaryField, Register, Register, Register>;

pub type TupleMaglevAssemblerRegisterFeedbackSlot =
    tuple_6<*mut MaglevAssembler, ZoneLabelRef, *mut ReduceInterruptBudgetForLoop, Register, Register, FeedbackSlot>;

pub type TupleRegisterSnapshotZoneLabelRefI32 = tuple_5<RegisterSnapshot, Register, Builtin, i32, ZoneLabelRef>;

pub type TupleRegisterSnapshotZoneLabelRefRegister =
    tuple_5<RegisterSnapshot, Register, Builtin, Register, ZoneLabelRef>;

pub type TupleRegisterSnapshotRegisterRegister =
    tuple_9<RegisterSnapshot, Register, Register, Register, *mut HasInPrototypeChain, ZoneLabelRef, ZoneLabelRef>;

pub type TupleRegisterSnapshotRegisterZoneLabelRef =
    tuple_5<RegisterSnapshot, ZoneLabelRef, Register, Register, Register>;

pub type TupleRegisterSnapshotMigrateMapIfNeeded =
    tuple_5<RegisterSnapshot, ZoneLabelRef, Register, Register, *mut MigrateMapIfNeeded>;

pub type TupleZoneLabelRefRegisterSnapshotI32 =
    tuple_6<ZoneLabelRef, Register, i32, Register, RegisterSnapshot, TrustedPointerTag>;

pub type TupleZoneLabelRefRegisterSnapshotI32_2 =
    tuple_6<ZoneLabelRef, Register, i32, Register, RegisterSnapshot, ValueIsCompressed>;

pub type TupleZoneLabelRefMaybeGrowFastElements =
    tuple_5<ZoneLabelRef, Register, Register, Register, *mut MaybeGrowFastElements>;

pub type TupleZoneLabelRefRegisterSnapshotRegister =
    tuple_6<ZoneLabelRef, Register, Register, Register, RegisterSnapshot, ValueIsCompressed>;

pub type TupleZoneLabelRefRegister = tuple_5<ZoneLabelRef, *mut LoadDictionaryField, Register, Register, Register>;

pub type TupleZoneLabelRefFeedbackSlot =
    tuple_5<ZoneLabelRef, *mut ReduceInterruptBudgetForLoop, Register, Register, FeedbackSlot>;

pub type TupleFnRef = tuple_2<
    *mut Option<unsafe extern "C" fn()>,
    *mut Option<unsafe extern "C" fn()>,
    TupleLeafFnRef<0>,
    TupleLeafFnRef<1>,
>;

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

impl<T: Copy, U: Copy> tuple_2<*mut T, *mut U, __tuple_leaf<0, *mut T>, __tuple_leaf<1, *mut U>> {
    #[inline]
    pub unsafe fn new(__t: *mut T, __t_2: *mut U) -> Self {
        Self {
            __base:
                __tuple_impl::<*mut T, *mut U, __tuple_leaf<0, *mut T>, __tuple_leaf<1, *mut U>>::with___forward_args(
                    __forward_args { _empty: 0 },
                    __t,
                    __t_2,
                ),
            _of: PhantomData,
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
            _of: PhantomData,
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
    pub unsafe fn with_value(__u: *const T, __u_2: *mut _Up1) -> Self {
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

impl<_Up0: Copy, _Up1: Copy> tuple_2<*mut _Up0, *mut _Up1, __tuple_leaf<0, *mut _Up0>, __tuple_leaf<1, *mut _Up1>> {
    #[inline]
    pub unsafe fn assign<T: Copy>(this: *mut Self, __tuple: *mut T) -> *mut Self
    where
        *mut Self: MemberwiseForwardAssign<T, _Up0, _Up1>,
    {
        <*mut Self as MemberwiseForwardAssign<T, _Up0, _Up1>>::__memberwise_forward_assign(
            this,
            __tuple,
            rt::zeroed::<__type_list<_Up0, _Up1>>(),
            rt::zeroed!(__integer_sequence_2),
        );
        this
    }
}

impl<T: Copy> tuple_2<*mut Handle<Object>, *mut T, __tuple_leaf<0, *mut Handle<Object>>, __tuple_leaf<1, *mut T>> {
    #[inline]
    pub unsafe fn assign_pair<U: Copy>(this: *mut Self, __pair: *mut pair<Handle<Object>, Handle<U>>) -> *mut Self
    where
        T: api::New<Handle<U>, U>,
    {
        *get_mut_0_5(this) = (*__pair).first;
        *get_mut_1_5(this) = <T as api::New<Handle<U>, U>>::new((*__pair).second);
        this
    }
}

impl<T: Copy, U: Copy>
    tuple_2<*mut TNode<T>, *mut TNode<U>, __tuple_leaf<0, *mut TNode<T>>, __tuple_leaf<1, *mut TNode<U>>>
{
    #[inline]
    pub unsafe fn assign_pair(this: *mut Self, __pair: *mut pair<TNode<T>, TNode<U>>) -> *mut Self {
        *get_mut_0_5(this) = (*__pair).first;
        *get_mut_1_5(this) = (*__pair).second;
        this
    }
}

impl<T: Copy, U: Copy> gmock_matchers::NewWith2Values<*mut T, *mut U>
    for tuple_2<*mut T, *mut U, __tuple_leaf<0, *mut T>, __tuple_leaf<1, *mut U>>
{
    #[inline(always)]
    unsafe fn new(__t: *mut T, __t_2: *mut U) -> Self {
        tuple_2::<*mut T, *mut U, __tuple_leaf<0, *mut T>, __tuple_leaf<1, *mut U>>::new(__t, __t_2)
    }
}

rt::forward!(crate::src::copies::lib::tuple::TupleRegisterRegister as NewScopeInfo<Register, Register>: new(__t: Register, __t_2: Register) -> Self = Self::new);

rt::forward!(TupleRegister as template_utils::New<Register>: new(__t: Register) -> Self = Self::new);

impl<T: Copy, U: Copy, V: Copy, W: Copy> NewWithU1<*mut T, *mut U, V, W>
    for tuple_2<*mut T, *mut U, __tuple_leaf<0, *mut T>, __tuple_leaf<1, *mut U>>
{
    #[inline(always)]
    unsafe fn new(__u: *mut T, __u_2: *mut U) -> Self {
        tuple_2::<*mut T, *mut U, __tuple_leaf<0, *mut T>, __tuple_leaf<1, *mut U>>::new_0(__u, __u_2)
    }
}

rt::forward!(crate::src::copies::lib::tuple::TupleRegisterRegister as NewWithValueAndRegister<Register, Register, *mut Register, *mut Register>: new(__u: Register, __u_2: Register) -> Self = Self::with_value);

rt::forward!(TupleRegister as NewWithValue<Register, *mut Register>: new(__u: Register) -> Self = Self::from_mut);

#[inline]
pub unsafe fn get_mut_0_5<T: Copy, U: Copy>(
    __t: *mut tuple_2<*mut T, *mut U, __tuple_leaf<0, *mut T>, __tuple_leaf<1, *mut U>>,
) -> *mut T {
    __tuple_leaf::<0, *mut T>::get_mut_2(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_1_5<T: Copy, U: Copy>(
    __t: *mut tuple_2<*mut T, *mut U, __tuple_leaf<0, *mut T>, __tuple_leaf<1, *mut U>>,
) -> *mut U {
    __tuple_leaf::<1, *mut U>::get_mut_2(&raw mut (*__t).__base.base___tuple_leaf_)
}

impl<T: Copy, U: Copy> GetCopyableAnyMut<T, 0, *mut T, *mut U>
    for *mut tuple_2<*mut T, *mut U, __tuple_leaf<0, *mut T>, __tuple_leaf<1, *mut U>>
{
    #[inline(always)]
    unsafe fn get(__t: Self) -> *mut T { get_mut_0_5::<T, U>(__t) }
}

impl<U: Copy, T: Copy> GetCopyableAnyMut<U, 1, *mut T, *mut U>
    for *mut tuple_2<*mut T, *mut U, __tuple_leaf<0, *mut T>, __tuple_leaf<1, *mut U>>
{
    #[inline(always)]
    unsafe fn get(__t: Self) -> *mut U { get_mut_1_5::<T, U>(__t) }
}

#[inline]
pub unsafe fn get_copy_0<T: Copy, U: Copy>(
    __t: *const tuple_2<*mut T, *mut U, __tuple_leaf<0, *mut T>, __tuple_leaf<1, *mut U>>,
) -> *mut T {
    __tuple_leaf::<0, *mut T>::get_2(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_ptr_0<T: Copy>(
    __t: *const tuple_2<*mut T, *mut T, __tuple_leaf<0, *mut T>, __tuple_leaf<1, *mut T>>,
) -> *const *mut T {
    __tuple_leaf::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_1<T: Copy, U: Copy>(
    __t: *const tuple_2<*mut T, *mut U, __tuple_leaf<0, *mut T>, __tuple_leaf<1, *mut U>>,
) -> *mut U {
    __tuple_leaf::<1, *mut U>::get_2(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_ptr_1<T: Copy>(
    __t: *const tuple_2<*mut T, *mut T, __tuple_leaf<0, *mut T>, __tuple_leaf<1, *mut T>>,
) -> *const *mut T {
    __tuple_leaf::get(&raw const (*__t).__base.base___tuple_leaf_)
}

rt::forward!(*const TupleRegisterFeedbackVector as template_utils::Get<*const Register, 0, Register, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>, 0>: get(__t: Self) -> *const Register = get_copy_0_3::<Register, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>);

rt::forward!(*const crate::src::copies::lib::tuple::TupleRegisterRegister as GetScopeInfo<Register, Register>: get(__t: Self) -> *const Register = get_copy_register_register_0);

rt::forward!(*const TupleRegister as GetOperation<*const Register, Register>: get(__t: Self) -> *const Register = get_copy_register_register_tuple);

impl<T: Copy> gmock_matchers::Get<*mut T, 0, *mut T, *mut T>
    for *const tuple_2<*mut T, *mut T, __tuple_leaf<0, *mut T>, __tuple_leaf<1, *mut T>>
{
    #[inline(always)]
    unsafe fn get(__t: Self) -> *const *mut T { get_copy_ptr_0::<T>(__t) }
}

rt::forward!(*const TupleRegisterNodeType as maglev_ir::Get<bytecode_register::Register, 0, bytecode_register::Register, NodeType>: get(__t: Self) -> *const bytecode_register::Register = get_copy_register_node_type_0);

rt::forward!(*const TupleRegisterFeedbackVector as template_utils::Get<*const Handle<Name>, 1, Register, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>, 0>: get(__t: Self) -> *const Handle<Name> = get_copy_1_3::<Register, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>);

rt::forward!(*const crate::src::copies::lib::tuple::TupleRegisterRegister as GetScopeInfo_2<Register, Register>: get(__t: Self) -> *const Register = get_copy_register_register_1);

impl<T: Copy> gmock_matchers::Get<*mut T, 1, *mut T, *mut T>
    for *const tuple_2<*mut T, *mut T, __tuple_leaf<0, *mut T>, __tuple_leaf<1, *mut T>>
{
    #[inline(always)]
    unsafe fn get(__t: Self) -> *const *mut T { get_copy_ptr_1::<T>(__t) }
}

rt::forward!(*const TupleRegisterFeedbackVector as template_utils::Get<*const TaggedTaggedIndex, 2, Register, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>, 0>: get(__t: Self) -> *const TaggedTaggedIndex = get_copy_2_tuple::<Register, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>);

rt::forward!(*const TupleRegisterFeedbackVector as template_utils::Get<*const Handle<FeedbackVector>, 3, Register, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>, 0>: get(__t: Self) -> *const Handle<FeedbackVector> = get_copy_3_2::<Register, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>);

#[inline]
pub unsafe fn get_0_3<T: Copy, U: Copy>(
    __t: *mut tuple_2<*mut T, *mut U, __tuple_leaf<0, *mut T>, __tuple_leaf<1, *mut U>>,
) -> *mut T {
    __tuple_leaf::<0, *mut T>::get_mut_2(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_ptr_0_ptr<T: Copy, U: Copy>(
    __t: *mut tuple_2<*mut T, *mut U, __tuple_leaf<0, *mut T>, __tuple_leaf<1, *mut U>>,
) -> *mut *mut T {
    __tuple_leaf::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_register_move_0<T: Copy, U: Copy, V: Copy, W: Copy>(
    __t: *mut tuple_8<
        *mut *mut MaglevAssembler,
        *mut Register,
        *mut Register,
        *mut T,
        *mut U,
        *mut V,
        *mut ZoneLabelRef,
        *mut W,
    >,
) -> *mut *mut MaglevAssembler {
    __tuple_leaf::<0, *mut *mut MaglevAssembler>::get_mut_2(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_move_0_register<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    __t: *mut tuple_7<*mut *mut MaglevAssembler, *mut T, *mut U, *mut V, *mut Register, *mut W, *mut X>,
) -> *mut *mut MaglevAssembler {
    __tuple_leaf::<0, *mut *mut MaglevAssembler>::get_mut_2(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_register_0<_Tp3: Copy, _Tp4: Copy, _Tp5: Copy, _Tp7: Copy>(
    __t: *mut tuple_8<*mut MaglevAssembler, Register, Register, _Tp3, _Tp4, _Tp5, ZoneLabelRef, _Tp7>,
) -> *mut *mut MaglevAssembler {
    __tuple_leaf::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_1_3<T: Copy, U: Copy>(
    __t: *mut tuple_2<*mut T, *mut U, __tuple_leaf<0, *mut T>, __tuple_leaf<1, *mut U>>,
) -> *mut U {
    __tuple_leaf::<1, *mut U>::get_mut_2(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_ptr_1<T: Copy, U: Copy>(
    __t: *mut tuple_2<*mut T, *mut U, __tuple_leaf<0, *mut T>, __tuple_leaf<1, *mut U>>,
) -> *mut *mut U {
    __tuple_leaf::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_register_move_1<T: Copy, U: Copy, V: Copy, W: Copy>(
    __t: *mut tuple_8<
        *mut *mut MaglevAssembler,
        *mut Register,
        *mut Register,
        *mut T,
        *mut U,
        *mut V,
        *mut ZoneLabelRef,
        *mut W,
    >,
) -> *mut Register {
    __tuple_leaf::<1, *mut Register>::get_mut_2(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_move_1_register<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    __t: *mut tuple_7<*mut *mut MaglevAssembler, *mut T, *mut U, *mut V, *mut Register, *mut W, *mut X>,
) -> *mut T {
    __tuple_leaf::<1, *mut T>::get_mut_2(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_register_1<_Tp3: Copy, _Tp4: Copy, _Tp5: Copy, _Tp7: Copy>(
    __t: *mut tuple_8<*mut MaglevAssembler, Register, Register, _Tp3, _Tp4, _Tp5, ZoneLabelRef, _Tp7>,
) -> *mut Register {
    __tuple_leaf::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_register_move_2<T: Copy, U: Copy, V: Copy, W: Copy>(
    __t: *mut tuple_8<
        *mut *mut MaglevAssembler,
        *mut Register,
        *mut Register,
        *mut T,
        *mut U,
        *mut V,
        *mut ZoneLabelRef,
        *mut W,
    >,
) -> *mut Register {
    __tuple_leaf::<2, *mut Register>::get_mut_2(&raw mut (*__t).__base.base___tuple_leaf__)
}

#[inline]
pub unsafe fn get_move_2_register<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    __t: *mut tuple_7<*mut *mut MaglevAssembler, *mut T, *mut U, *mut V, *mut Register, *mut W, *mut X>,
) -> *mut U {
    __tuple_leaf::<2, *mut U>::get_mut_2(&raw mut (*__t).__base.base___tuple_leaf__)
}

#[inline]
pub unsafe fn get_register_2<_Tp3: Copy, _Tp4: Copy, _Tp5: Copy, _Tp7: Copy>(
    __t: *mut tuple_8<*mut MaglevAssembler, Register, Register, _Tp3, _Tp4, _Tp5, ZoneLabelRef, _Tp7>,
) -> *mut Register {
    __tuple_leaf::get_mut(&raw mut (*__t).__base.base___tuple_leaf__)
}

#[inline]
pub unsafe fn get_register_move_3<T: Copy, U: Copy, V: Copy, W: Copy>(
    __t: *mut tuple_8<
        *mut *mut MaglevAssembler,
        *mut Register,
        *mut Register,
        *mut T,
        *mut U,
        *mut V,
        *mut ZoneLabelRef,
        *mut W,
    >,
) -> *mut T {
    __tuple_leaf::<3, *mut T>::get_mut_2(&raw mut (*__t).__base.base___tuple_leaf___)
}

#[inline]
pub unsafe fn get_move_3_register<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    __t: *mut tuple_7<*mut *mut MaglevAssembler, *mut T, *mut U, *mut V, *mut Register, *mut W, *mut X>,
) -> *mut V {
    __tuple_leaf::<3, *mut V>::get_mut_2(&raw mut (*__t).__base.base___tuple_leaf___)
}

#[inline]
pub unsafe fn get_register_3<_Tp3: Copy, _Tp4: Copy, _Tp5: Copy, _Tp7: Copy>(
    __t: *mut tuple_8<*mut MaglevAssembler, Register, Register, _Tp3, _Tp4, _Tp5, ZoneLabelRef, _Tp7>,
) -> *mut _Tp3 {
    __tuple_leaf::get_mut(&raw mut (*__t).__base.base___tuple_leaf___)
}

#[inline]
pub unsafe fn get_register_move_4<T: Copy, U: Copy, V: Copy, W: Copy>(
    __t: *mut tuple_8<
        *mut *mut MaglevAssembler,
        *mut Register,
        *mut Register,
        *mut T,
        *mut U,
        *mut V,
        *mut ZoneLabelRef,
        *mut W,
    >,
) -> *mut U {
    __tuple_leaf::<4, *mut U>::get_mut_2(&raw mut (*__t).__base.base___tuple_leaf____)
}

#[inline]
pub unsafe fn get_move_4_register<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    __t: *mut tuple_7<*mut *mut MaglevAssembler, *mut T, *mut U, *mut V, *mut Register, *mut W, *mut X>,
) -> *mut Register {
    __tuple_leaf::<4, *mut Register>::get_mut_2(&raw mut (*__t).__base.base___tuple_leaf____)
}

#[inline]
pub unsafe fn get_register_4<_Tp3: Copy, _Tp4: Copy, _Tp5: Copy, _Tp7: Copy>(
    __t: *mut tuple_8<*mut MaglevAssembler, Register, Register, _Tp3, _Tp4, _Tp5, ZoneLabelRef, _Tp7>,
) -> *mut _Tp4 {
    __tuple_leaf::get_mut(&raw mut (*__t).__base.base___tuple_leaf____)
}

#[inline]
pub unsafe fn get_register_move_5<T: Copy, U: Copy, V: Copy, W: Copy>(
    __t: *mut tuple_8<
        *mut *mut MaglevAssembler,
        *mut Register,
        *mut Register,
        *mut T,
        *mut U,
        *mut V,
        *mut ZoneLabelRef,
        *mut W,
    >,
) -> *mut V {
    __tuple_leaf::<5, *mut V>::get_mut_2(&raw mut (*__t).__base.base___tuple_leaf_____)
}

#[inline]
pub unsafe fn get_move_5_register<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    __t: *mut tuple_7<*mut *mut MaglevAssembler, *mut T, *mut U, *mut V, *mut Register, *mut W, *mut X>,
) -> *mut W {
    __tuple_leaf::<5, *mut W>::get_mut_2(&raw mut (*__t).__base.base___tuple_leaf_____)
}

#[inline]
pub unsafe fn get_register_5<_Tp3: Copy, _Tp4: Copy, _Tp5: Copy, _Tp7: Copy>(
    __t: *mut tuple_8<*mut MaglevAssembler, Register, Register, _Tp3, _Tp4, _Tp5, ZoneLabelRef, _Tp7>,
) -> *mut _Tp5 {
    __tuple_leaf::get_mut(&raw mut (*__t).__base.base___tuple_leaf_____)
}

#[inline]
pub unsafe fn get_register_move_6<T: Copy, U: Copy, V: Copy, W: Copy>(
    __t: *mut tuple_8<
        *mut *mut MaglevAssembler,
        *mut Register,
        *mut Register,
        *mut T,
        *mut U,
        *mut V,
        *mut ZoneLabelRef,
        *mut W,
    >,
) -> *mut ZoneLabelRef {
    __tuple_leaf::<6, *mut ZoneLabelRef>::get_mut_2(&raw mut (*__t).__base.base___tuple_leaf______)
}

#[inline]
pub unsafe fn get_move_6<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    __t: *mut tuple_7<*mut *mut MaglevAssembler, *mut T, *mut U, *mut V, *mut Register, *mut W, *mut X>,
) -> *mut X {
    __tuple_leaf::<6, *mut X>::get_mut_2(&raw mut (*__t).__base.base___tuple_leaf______)
}

#[inline]
pub unsafe fn get_register_6<_Tp3: Copy, _Tp4: Copy, _Tp5: Copy, _Tp7: Copy>(
    __t: *mut tuple_8<*mut MaglevAssembler, Register, Register, _Tp3, _Tp4, _Tp5, ZoneLabelRef, _Tp7>,
) -> *mut ZoneLabelRef {
    __tuple_leaf::get_mut(&raw mut (*__t).__base.base___tuple_leaf______)
}

#[inline]
pub unsafe fn get_register_move_7<T: Copy, U: Copy, V: Copy, W: Copy>(
    __t: *mut tuple_8<
        *mut *mut MaglevAssembler,
        *mut Register,
        *mut Register,
        *mut T,
        *mut U,
        *mut V,
        *mut ZoneLabelRef,
        *mut W,
    >,
) -> *mut W {
    __tuple_leaf::<7, *mut W>::get_mut_2(&raw mut (*__t).__base.base___tuple_leaf_______)
}

#[inline]
pub unsafe fn get_register_7<_Tp3: Copy, _Tp4: Copy, _Tp5: Copy, _Tp7: Copy>(
    __t: *mut tuple_8<*mut MaglevAssembler, Register, Register, _Tp3, _Tp4, _Tp5, ZoneLabelRef, _Tp7>,
) -> *mut _Tp7 {
    __tuple_leaf::get_mut(&raw mut (*__t).__base.base___tuple_leaf_______)
}

rt::forward!(*mut crate::src::copies::lib::tuple::TupleRegisterZoneLabelRef as GetRegister<Register, ZoneLabelRef>: get(__t: Self) -> *mut Register = crate::src::copies::lib::tuple::get_register_0);

rt::forward!(*mut crate::src::copies::lib::tuple::TupleRegisterZoneLabelRef as GetRegister_2<ZoneLabelRef, Register>: get(__t: Self) -> *mut ZoneLabelRef = crate::src::copies::lib::tuple::get_register_1);

#[inline]
pub unsafe fn forward_as_tuple_3<_Tp3: Copy, _Tp4: Copy, _Tp5: Copy, _Tp7: Copy>(
    __t: *mut *mut MaglevAssembler,
    __t_2: *mut Register,
    __t_3: *mut Register,
    __t_4: *mut _Tp3,
    __t_5: *mut _Tp4,
    __t_6: *mut _Tp5,
    __t_7: *mut ZoneLabelRef,
    __t_8: *mut _Tp7,
) -> tuple_8<
    *mut *mut MaglevAssembler,
    *mut Register,
    *mut Register,
    *mut _Tp3,
    *mut _Tp4,
    *mut _Tp5,
    *mut ZoneLabelRef,
    *mut _Tp7,
> {
    tuple_8::new(__t, __t_2, __t_3, __t_4, __t_5, __t_6, __t_7, __t_8)
}

#[inline]
pub unsafe fn forward_as_tuple_maglev_assembler<_Tp1: Copy, _Tp2: Copy, _Tp3: Copy, _Tp5: Copy, _Tp6: Copy>(
    __t: *mut *mut MaglevAssembler,
    __t_2: *mut _Tp1,
    __t_3: *mut _Tp2,
    __t_4: *mut _Tp3,
    __t_5: *mut Register,
    __t_6: *mut _Tp5,
    __t_7: *mut _Tp6,
) -> tuple_7<*mut *mut MaglevAssembler, *mut _Tp1, *mut _Tp2, *mut _Tp3, *mut Register, *mut _Tp5, *mut _Tp6> {
    tuple_7::new_0(__t, __t_2, __t_3, __t_4, __t_5, __t_6, __t_7)
}

impl<T: Copy>
    ForwardAsTuple<
        *mut V<T>,
        tuple_2<*mut bool, *mut V<T>, __tuple_leaf<0, *mut bool>, __tuple_leaf<1, *mut V<T>>>,
        bool,
        V<T>,
    > for *mut bool
{
    #[inline(always)]
    unsafe fn forward_as_tuple(
        __t: Self,
        __t_2: *mut V<T>,
    ) -> tuple_2<*mut bool, *mut V<T>, __tuple_leaf<0, *mut bool>, __tuple_leaf<1, *mut V<T>>> {
        forward_as_tuple_with_2_args::<
            bool,
            V<T>,
            *mut bool,
            V<T>,
            tuple_2<*mut bool, *mut V<T>, __tuple_leaf<0, *mut bool>, __tuple_leaf<1, *mut V<T>>>,
        >(__t, __t_2)
    }
}

impl<T: Copy>
    ForwardAsTuple<
        *mut V<T>,
        tuple_2<*mut bool, *mut V<T>, __tuple_leaf<0, *mut bool>, __tuple_leaf<1, *mut V<T>>>,
        bool,
        *mut V<T>,
    > for *mut bool
{
    #[inline(always)]
    unsafe fn forward_as_tuple(
        __t: Self,
        __t_2: *mut V<T>,
    ) -> tuple_2<*mut bool, *mut V<T>, __tuple_leaf<0, *mut bool>, __tuple_leaf<1, *mut V<T>>> {
        forward_as_tuple_with_2_args::<
            bool,
            *mut V<T>,
            *mut bool,
            V<T>,
            tuple_2<*mut bool, *mut V<T>, __tuple_leaf<0, *mut bool>, __tuple_leaf<1, *mut V<T>>>,
        >(__t, __t_2)
    }
}

rt::forward!(*mut i32 as ForwardAsTuple<*mut MaybeAssignedFlag, TupleI32RefMaybeAssignedFlag, *mut i32, MaybeAssignedFlag>: forward_as_tuple(__t: Self, __t_2: *mut MaybeAssignedFlag) -> TupleI32RefMaybeAssignedFlag = forward_as_tuple_with_2_args::<*mut i32, MaybeAssignedFlag, *mut i32, MaybeAssignedFlag, TupleI32RefMaybeAssignedFlag>);

rt::forward!(*mut *mut Isolate as ForwardAsTuple<*mut Local<v8_context::Context>, TupleIsolateMove, *mut Isolate, Local<v8_context::Context>>: forward_as_tuple(__t: Self, __t_2: *mut Local<v8_context::Context>) -> TupleIsolateMove = forward_as_tuple_with_2_args::<*mut Isolate, Local<v8_context::Context>, *mut *mut Isolate, Local<v8_context::Context>, TupleIsolateMove>);

impl<T: Copy>
    ForwardAsTuple<
        *mut DeoptimizeReason,
        tuple_2<*mut T, *mut DeoptimizeReason, __tuple_leaf<0, *mut T>, __tuple_leaf<1, *mut DeoptimizeReason>>,
        T,
        DeoptimizeReason,
    > for *mut T
{
    #[inline(always)]
    unsafe fn forward_as_tuple(
        __t: Self,
        __t_2: *mut DeoptimizeReason,
    ) -> tuple_2<*mut T, *mut DeoptimizeReason, __tuple_leaf<0, *mut T>, __tuple_leaf<1, *mut DeoptimizeReason>> {
        forward_as_tuple_with_2_args::<
            T,
            DeoptimizeReason,
            *mut T,
            DeoptimizeReason,
            tuple_2<*mut T, *mut DeoptimizeReason, __tuple_leaf<0, *mut T>, __tuple_leaf<1, *mut DeoptimizeReason>>,
        >(__t, __t_2)
    }
}

rt::forward!(*mut bytecode_register::Register as ForwardAsTuple<*mut NodeType, TupleRegisterMove, bytecode_register::Register, NodeType>: forward_as_tuple(__t: Self, __t_2: *mut NodeType) -> TupleRegisterMove = forward_as_tuple_with_2_args::<bytecode_register::Register, NodeType, *mut bytecode_register::Register, NodeType, TupleRegisterMove>);

rt::forward!(*mut AssertCondition as ForwardAsTuple<*mut AbortReason, TupleAssertConditionMoveAbortReason, AssertCondition, AbortReason>: forward_as_tuple(__t: Self, __t_2: *mut AbortReason) -> TupleAssertConditionMoveAbortReason = forward_as_tuple_with_2_args::<AssertCondition, AbortReason, *mut AssertCondition, AbortReason, TupleAssertConditionMoveAbortReason>);

impl<T: Copy>
    ForwardAsTuple<
        *mut *mut T,
        tuple_2<
            *mut *mut MaglevAssembler,
            *mut *mut T,
            __tuple_leaf<0, *mut *mut MaglevAssembler>,
            __tuple_leaf<1, *mut *mut T>,
        >,
        *mut MaglevAssembler,
        *mut T,
    > for *mut *mut MaglevAssembler
{
    #[inline(always)]
    unsafe fn forward_as_tuple(
        __t: Self,
        __t_2: *mut *mut T,
    ) -> tuple_2<
        *mut *mut MaglevAssembler,
        *mut *mut T,
        __tuple_leaf<0, *mut *mut MaglevAssembler>,
        __tuple_leaf<1, *mut *mut T>,
    > {
        forward_as_tuple_with_2_args::<
            *mut MaglevAssembler,
            *mut T,
            *mut *mut MaglevAssembler,
            *mut T,
            tuple_2<
                *mut *mut MaglevAssembler,
                *mut *mut T,
                __tuple_leaf<0, *mut *mut MaglevAssembler>,
                __tuple_leaf<1, *mut *mut T>,
            >,
        >(__t, __t_2)
    }
}

impl<T: Copy>
    ForwardAsTuple<
        *mut DeoptimizeReason,
        tuple_2<*mut T, *mut DeoptimizeReason, __tuple_leaf<0, *mut T>, __tuple_leaf<1, *mut DeoptimizeReason>>,
        *mut T,
        *mut DeoptimizeReason,
    > for *mut T
{
    #[inline(always)]
    unsafe fn forward_as_tuple(
        __t: Self,
        __t_2: *mut DeoptimizeReason,
    ) -> tuple_2<*mut T, *mut DeoptimizeReason, __tuple_leaf<0, *mut T>, __tuple_leaf<1, *mut DeoptimizeReason>> {
        forward_as_tuple_with_2_args_2::<
            *mut T,
            *mut DeoptimizeReason,
            tuple_2<*mut T, *mut DeoptimizeReason, __tuple_leaf<0, *mut T>, __tuple_leaf<1, *mut DeoptimizeReason>>,
        >(__t, __t_2)
    }
}

rt::forward!(*mut i32 as ForwardAsTuple<*mut MaybeAssignedFlag, TupleI32RefMaybeAssignedFlag, *mut i32, *mut MaybeAssignedFlag>: forward_as_tuple(__t: Self, __t_2: *mut MaybeAssignedFlag) -> TupleI32RefMaybeAssignedFlag = forward_as_tuple_with_2_args_2::<*mut i32, *mut MaybeAssignedFlag, TupleI32RefMaybeAssignedFlag>);

rt::forward!(*mut JSTypedArrayRef as ForwardAsTuple<*mut ElementsKind, TupleJSTypedArrayRefRef, *mut JSTypedArrayRef, *mut ElementsKind>: forward_as_tuple(__t: Self, __t_2: *mut ElementsKind) -> TupleJSTypedArrayRefRef = forward_as_tuple_with_2_args_2::<*mut JSTypedArrayRef, *mut ElementsKind, TupleJSTypedArrayRefRef>);

rt::forward!(*mut bytecode_register::Register as ForwardAsTuple<*mut NodeType, TupleRegisterMove, *mut bytecode_register::Register, *mut NodeType>: forward_as_tuple(__t: Self, __t_2: *mut NodeType) -> TupleRegisterMove = forward_as_tuple_with_2_args_2::<*mut bytecode_register::Register, *mut NodeType, TupleRegisterMove>);

#[inline]
pub unsafe fn eq_2<_Tp0: Copy, T: Copy>(
    __x: *const T,
    __y: *const tuple_2<
        *mut _Tp0,
        *mut DeoptimizeReason,
        __tuple_leaf<0, *mut _Tp0>,
        __tuple_leaf<1, *mut DeoptimizeReason>,
    >,
) -> bool
where
    *const T: TupleCompareEqualI32Mut<
            _Tp0,
            DeoptimizeReason,
            tuple_2<
                *mut _Tp0,
                *mut DeoptimizeReason,
                __tuple_leaf<0, *mut _Tp0>,
                __tuple_leaf<1, *mut DeoptimizeReason>,
            >,
        > + maglev_ir::Get_2<DeoptimizeReason, _Tp0, DeoptimizeReason>,
{
    __tuple_compare_equal_tuple_2(__x, __y)
}

#[inline]
pub unsafe fn eq_i32_ref(__x: *const TupleI32MaybeAssignedFlag, __y: *const TupleI32RefMaybeAssignedFlag) -> bool {
    __tuple_compare_equal_i32_2_i32_ref(__x, __y)
}

#[inline]
pub unsafe fn eq_register(__x: *const TupleRegisterNodeType, __y: *const TupleRegisterMove) -> bool {
    __tuple_compare_equal_register(__x, __y)
}

rt::forward!(*const TupleI32DeoptimizeReason as maglev_ir::Eq<*const TupleI32RefDeoptimizeReason, ()>: eq(__x: Self, __y: *const TupleI32RefDeoptimizeReason) -> bool = eq_2::<i32, TupleI32DeoptimizeReason>);

impl maglev_ir::Eq<*const TupleHeapObjectRefMove, ()> for *const TupleHeapObjectRef {
    #[inline(always)]
    unsafe fn eq(__x: Self, __y: *const TupleHeapObjectRefMove) -> bool {
        eq_2::<HeapObjectRef, TupleHeapObjectRef>(__x, __y)
    }
}

rt::forward!(*const TupleInternalizedStringRef as maglev_ir::Eq<*const TupleInternalizedStringRefRef, ()>: eq(__x: Self, __y: *const TupleInternalizedStringRefRef) -> bool = eq_2::<InternalizedStringRef, TupleInternalizedStringRef>);

impl maglev_ir::Eq<*const TupleAssertConditionMoveDeoptimizeReason, ()>
    for *const TupleAssertConditionDeoptimizeReason
{
    #[inline(always)]
    unsafe fn eq(__x: Self, __y: *const TupleAssertConditionMoveDeoptimizeReason) -> bool {
        eq_2::<AssertCondition, TupleAssertConditionDeoptimizeReason>(__x, __y)
    }
}

impl maglev_known_node_aspects::Eq<i32, MaybeAssignedFlag> for *const TupleI32MaybeAssignedFlag {
    #[inline(always)]
    unsafe fn eq(__x: Self, __y: *const TupleI32RefMaybeAssignedFlag) -> bool { eq_i32_ref(__x, __y) }
}

rt::forward!(*const TupleFloat64 as maglev_ir::Eq<*const TupleFloat64Ref, ()>: eq(__x: Self, __y: *const TupleFloat64Ref) -> bool = eq_deoptimize_reason_ref);

rt::forward!(*const TupleJSTypedArrayRef as maglev_known_node_aspects::Eq<JSTypedArrayRef, ElementsKind>: eq(__x: Self, __y: *const TupleJSTypedArrayRefRef) -> bool = eq_elements_kind_ref);

impl maglev_ir::Eq<*const TupleRegisterMove, ()> for *const TupleRegisterNodeType {
    #[inline(always)]
    unsafe fn eq(__x: Self, __y: *const TupleRegisterMove) -> bool { eq_register(__x, __y) }
}

rt::forward!(*const TupleAssertConditionAbortReason as maglev_ir::Eq<*const TupleAssertConditionMoveAbortReason, ()>: eq(__x: Self, __y: *const TupleAssertConditionMoveAbortReason) -> bool = eq_abort_reason);

impl __tuple_cat<tuple_0, __integer_sequence, __integer_sequence_0> {
    #[inline]
    pub unsafe fn call_tuple_bool<T: Copy>(
        this: *mut Self,
        __t: tuple_0,
        __t0: *mut TupleBool,
        __t1: *mut TupleV<V<T>>,
    ) -> tuple_2<*mut bool, *mut V<T>, __tuple_leaf<0, *mut bool>, __tuple_leaf<1, *mut V<T>>> {
        __tuple_cat::call_v_tuple_ref(
            &mut rt::zeroed!(__tuple_cat<tuple_1_2<*mut bool>, __integer_sequence_0, __integer_sequence_0>),
            forward_as_tuple_2::<bool, _, _>(get_bool(__t0)),
            __t1,
        )
    }
}

impl __tuple_cat<tuple_1_2<*mut bool>, __integer_sequence_0, __integer_sequence_0> {
    #[inline]
    pub unsafe fn call_v_tuple_ref<T: Copy>(
        this: *mut Self,
        mut __t: tuple_1_2<*mut bool>,
        __t0: *mut TupleV<V<T>>,
    ) -> tuple_2<*mut bool, *mut V<T>, __tuple_leaf<0, *mut bool>, __tuple_leaf<1, *mut V<T>>> {
        forward_as_tuple_with_2_args::<bool, *mut V<T>, _, _, _>(
            get_mut_tuple_ref_3(&raw mut __t),
            get_mut_v_tuple(__t0),
        )
    }
}

impl __tuple_cat<tuple_1_2<*mut *mut MaglevAssembler>, __integer_sequence_0, __integer_sequence_7> {
    #[inline]
    pub unsafe fn call<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        mut __t: tuple_1_2<*mut *mut MaglevAssembler>,
        __t0: *mut tuple_7<Register, Register, T, U, V, ZoneLabelRef, W>,
    ) -> tuple_8<
        *mut *mut MaglevAssembler,
        *mut Register,
        *mut Register,
        *mut T,
        *mut U,
        *mut V,
        *mut ZoneLabelRef,
        *mut W,
    > {
        forward_as_tuple_3(
            get_mut_tuple_ref_3(&raw mut __t),
            get_0_6(__t0),
            get_1_6(__t0),
            get_2_5(__t0),
            get_3_3(__t0),
            get_4_3(__t0),
            get_5(__t0),
            get_6(__t0),
        )
    }
}

impl __tuple_cat<tuple_1_2<*mut *mut MaglevAssembler>, __integer_sequence_0, __integer_sequence_6> {
    #[inline]
    pub unsafe fn call<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        mut __t: tuple_1_2<*mut *mut MaglevAssembler>,
        __t0: *mut tuple_6<T, U, V, Register, W, X>,
    ) -> tuple_7<*mut *mut MaglevAssembler, *mut T, *mut U, *mut V, *mut Register, *mut W, *mut X> {
        forward_as_tuple_maglev_assembler(
            get_mut_tuple_ref_3(&raw mut __t),
            get_0_5(__t0),
            get_1_5(__t0),
            get_2_4(__t0),
            get_3_2(__t0),
            get_4_tuple_move(__t0),
            get_5_tuple_move(__t0),
        )
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    Call<
        tuple_1_2<*mut *mut MaglevAssembler>,
        *mut tuple_7<Register, Register, T, U, V, ZoneLabelRef, W>,
        tuple_8<
            *mut *mut MaglevAssembler,
            *mut Register,
            *mut Register,
            *mut T,
            *mut U,
            *mut V,
            *mut ZoneLabelRef,
            *mut W,
        >,
        tuple_7<Register, Register, T, U, V, ZoneLabelRef, W>,
        (),
        (),
        (),
    > for __tuple_cat<tuple_1_2<*mut *mut MaglevAssembler>, __integer_sequence_0, __integer_sequence_7>
{
    #[inline(always)]
    unsafe fn call(
        this: *mut Self,
        __t: tuple_1_2<*mut *mut MaglevAssembler>,
        __t0: *mut tuple_7<Register, Register, T, U, V, ZoneLabelRef, W>,
    ) -> tuple_8<
        *mut *mut MaglevAssembler,
        *mut Register,
        *mut Register,
        *mut T,
        *mut U,
        *mut V,
        *mut ZoneLabelRef,
        *mut W,
    > {
        __tuple_cat::<tuple_1_2<*mut *mut MaglevAssembler>, __integer_sequence_0, __integer_sequence_7>::call::<
            T,
            U,
            V,
            W,
        >(this, __t, __t0)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    Call<
        tuple_1_2<*mut *mut MaglevAssembler>,
        *mut tuple_6<T, U, V, Register, W, X>,
        tuple_7<*mut *mut MaglevAssembler, *mut T, *mut U, *mut V, *mut Register, *mut W, *mut X>,
        tuple_6<T, U, V, Register, W, X>,
        (),
        (),
        (),
    > for __tuple_cat<tuple_1_2<*mut *mut MaglevAssembler>, __integer_sequence_0, __integer_sequence_6>
{
    #[inline(always)]
    unsafe fn call(
        this: *mut Self,
        __t: tuple_1_2<*mut *mut MaglevAssembler>,
        __t0: *mut tuple_6<T, U, V, Register, W, X>,
    ) -> tuple_7<*mut *mut MaglevAssembler, *mut T, *mut U, *mut V, *mut Register, *mut W, *mut X> {
        __tuple_cat::<tuple_1_2<*mut *mut MaglevAssembler>, __integer_sequence_0, __integer_sequence_6>::call::<
            T,
            U,
            V,
            W,
            X,
        >(this, __t, __t0)
    }
}

#[inline]
pub unsafe fn __tuple_cat_select_element_wise<_TupleDst: Copy, T: Copy, U: Copy, V: Copy>(
    __src: *mut tuple_2<*mut T, *mut U, __tuple_leaf<0, *mut T>, __tuple_leaf<1, *mut U>>,
    p2: __integer_sequence_2,
) -> _TupleDst
where
    _TupleDst: NewWithU1<T, U, T, V>,
{
    <_TupleDst as NewWithU1<T, U, T, V>>::new(*get_0_3(__src), *get_1_3(__src))
}

#[inline]
pub unsafe fn __tuple_cat_select_element_wise_8<T: Copy, U: Copy, V: Copy, W: Copy>(
    __src: *mut tuple_8<
        *mut *mut MaglevAssembler,
        *mut Register,
        *mut Register,
        *mut T,
        *mut U,
        *mut V,
        *mut ZoneLabelRef,
        *mut W,
    >,
    p2: __integer_sequence_8,
) -> tuple_8<*mut MaglevAssembler, Register, Register, T, U, V, ZoneLabelRef, W> {
    tuple_8::new(
        *get_register_move_0(__src),
        *get_register_move_1(__src),
        *get_register_move_2(__src),
        *get_register_move_3(__src),
        *get_register_move_4(__src),
        *get_register_move_5(__src),
        *get_register_move_6(__src),
        *get_register_move_7(__src),
    )
}

#[inline]
pub unsafe fn __tuple_cat_select_element_wise_7<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    __src: *mut tuple_7<*mut *mut MaglevAssembler, *mut T, *mut U, *mut V, *mut Register, *mut W, *mut X>,
    p2: __integer_sequence_7,
) -> tuple_7<*mut MaglevAssembler, T, U, V, Register, W, X> {
    tuple_7::new_0(
        *get_move_0_register(__src),
        *get_move_1_register(__src),
        *get_move_2_register(__src),
        *get_move_3_register(__src),
        *get_move_4_register(__src),
        *get_move_5_register(__src),
        *get_move_6(__src),
    )
}

impl<_TupleDst: Copy, T: Copy, U: Copy, V: Copy> TupleCatSelectElementWise<_TupleDst, V>
    for *mut tuple_2<*mut T, *mut U, __tuple_leaf<0, *mut T>, __tuple_leaf<1, *mut U>>
where
    _TupleDst: NewWithU1<T, U, T, V>,
{
    #[inline(always)]
    unsafe fn __tuple_cat_select_element_wise(__src: Self, p2: __integer_sequence_2) -> _TupleDst {
        __tuple_cat_select_element_wise::<_TupleDst, T, U, V>(__src, p2)
    }
}

#[inline]
pub unsafe fn tuple_cat_maglev_assembler_register<T: Copy, U: Copy, V: Copy, W: Copy>(
    __t0: *mut tuple_1_2<*mut MaglevAssembler>,
    __tpls: *mut tuple_7<Register, Register, T, U, V, ZoneLabelRef, W>,
) -> tuple_8<*mut MaglevAssembler, Register, Register, T, U, V, ZoneLabelRef, W> {
    __tuple_cat_select_element_wise_8(
        &mut __tuple_cat::<tuple_0, __integer_sequence, __integer_sequence_0>::call_tuple::<
            _,
            tuple_7<Register, Register, T, U, V, ZoneLabelRef, W>,
            _,
            tuple_8<
                *mut *mut MaglevAssembler,
                *mut Register,
                *mut Register,
                *mut T,
                *mut U,
                *mut V,
                *mut ZoneLabelRef,
                *mut W,
            >,
            _,
            __integer_sequence_7,
            _,
            _,
            _,
        >(
            &mut rt::zeroed!(__tuple_cat<tuple_0, __integer_sequence, __integer_sequence_0>),
            rt::zeroed!(tuple_0),
            __t0,
            __tpls,
        ),
        rt::zeroed!(__integer_sequence_8),
    )
}

#[inline]
pub unsafe fn tuple_cat_maglev_assembler_tuple_2<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    __t0: *mut tuple_1_2<*mut MaglevAssembler>,
    __tpls: *mut tuple_6<T, U, V, Register, W, X>,
) -> tuple_7<*mut MaglevAssembler, T, U, V, Register, W, X> {
    __tuple_cat_select_element_wise_7(
        &mut __tuple_cat::<tuple_0, __integer_sequence, __integer_sequence_0>::call_tuple::<
            _,
            tuple_6<T, U, V, Register, W, X>,
            _,
            tuple_7<*mut *mut MaglevAssembler, *mut T, *mut U, *mut V, *mut Register, *mut W, *mut X>,
            _,
            __integer_sequence_6,
            _,
            _,
            _,
        >(
            &mut rt::zeroed!(__tuple_cat<tuple_0, __integer_sequence, __integer_sequence_0>),
            rt::zeroed!(tuple_0),
            __t0,
            __tpls,
        ),
        rt::zeroed!(__integer_sequence_7),
    )
}

pub trait Invoke3Registers<_Args4, _Args5, _Args6, _Args8, _Args0>: Sized {
    unsafe fn __invoke(
        __args: Self,
        __args_2: *mut MaglevAssembler,
        __args_3: Register,
        __args_4: Register,
        __args_5: _Args4,
        __args_6: _Args5,
        __args_7: _Args6,
        __args_8: ZoneLabelRef,
        __args_9: _Args8,
    );
}

pub trait InvokeBuiltinStringPrototypeCharCodeOrCodePointAtMode<_Args2, _Args3, _Args4, _Args6, _Args7, _Args0>:
    Sized
{
    unsafe fn __invoke(
        __args: Self,
        __args_2: *mut MaglevAssembler,
        __args_3: _Args2,
        __args_4: _Args3,
        __args_5: _Args4,
        __args_6: Register,
        __args_7: _Args6,
        __args_8: _Args7,
    );
}

#[inline]
pub unsafe fn __apply_tuple_impl_fn_ref_8<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
    __f: Option<unsafe fn(*mut MaglevAssembler, u8, u8, T, U, V, usize, W)>,
    __t: *mut tuple_8<*mut MaglevAssembler, Register, Register, X, Y, V, ZoneLabelRef, Z>,
    p3: integer_sequence_8,
) where
    Option<unsafe fn(*mut MaglevAssembler, u8, u8, T, U, V, usize, W)>:
        Invoke3Registers<X, Y, V, Z, *mut Option<unsafe fn(*mut MaglevAssembler, u8, u8, T, U, V, usize, W)>>,
{
    <Option<unsafe fn(*mut MaglevAssembler, u8, u8, T, U, V, usize, W)> as Invoke3Registers<
        X,
        Y,
        V,
        Z,
        *mut Option<unsafe fn(*mut MaglevAssembler, u8, u8, T, U, V, usize, W)>,
    >>::__invoke(
        __f,
        *get_register_0(__t),
        *get_register_1(__t),
        *get_register_2(__t),
        *get_register_3(__t),
        *get_register_4(__t),
        *get_register_5(__t),
        *get_register_6(__t),
        *get_register_7(__t),
    );
}

#[inline]
pub unsafe fn __apply_tuple_impl_fn_ref_7<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    T2_2: Copy,
    T2_3: Copy,
>(
    __f: Option<unsafe fn(*mut MaglevAssembler, T, U, V, u8, W, X)>,
    __t: *mut tuple_7<*mut MaglevAssembler, Y, Z, T2, Register, T2_2, T2_3>,
    p3: integer_sequence_7<usize>,
) where
    Option<unsafe fn(*mut MaglevAssembler, T, U, V, u8, W, X)>: InvokeBuiltinStringPrototypeCharCodeOrCodePointAtMode<
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
            *mut Option<unsafe fn(*mut MaglevAssembler, T, U, V, u8, W, X)>,
        >,
{
    <Option<unsafe fn(*mut MaglevAssembler, T, U, V, u8, W, X)> as InvokeBuiltinStringPrototypeCharCodeOrCodePointAtMode<Y, Z, T2, T2_2, T2_3, *mut Option<unsafe fn(*mut MaglevAssembler, T, U, V, u8, W, X)>>>::__invoke(__f, *get_0_6(__t), *get_1_6(__t), *get_2_5(__t), *get_3_3(__t), *get_4_3(__t), *get_5(__t), *get_6(__t));
}

#[inline]
pub unsafe fn __apply_tuple_impl_fn_ref_2<T: Copy>(
    __f: Option<unsafe fn(*mut MaglevAssembler, *mut T)>,
    __t: *mut tuple_2<*mut MaglevAssembler, *mut T, __tuple_leaf<0, *mut MaglevAssembler>, __tuple_leaf<1, *mut T>>,
    p3: integer_sequence_2<usize>,
) {
    __invoke_ptr_2(__f, *get_ptr_0_ptr(__t), *get_ptr_1(__t));
}

impl<Y: Copy, Z: Copy, T2: Copy, T2_2: Copy, T2_3: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    ApplyTupleImpl_4<
        *mut tuple_7<*mut MaglevAssembler, Y, Z, T2, Register, T2_2, T2_3>,
        *mut Option<unsafe fn(*mut MaglevAssembler, T, U, V, u8, W, X)>,
        tuple_7<*mut MaglevAssembler, Y, Z, T2, Register, T2_2, T2_3>,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    > for Option<unsafe fn(*mut MaglevAssembler, T, U, V, u8, W, X)>
where
    Self: InvokeBuiltinStringPrototypeCharCodeOrCodePointAtMode<Y, Z, T2, T2_2, T2_3, *mut Self>,
{
    #[inline(always)]
    unsafe fn __apply_tuple_impl(
        __f: Self,
        __t: *mut tuple_7<*mut MaglevAssembler, Y, Z, T2, Register, T2_2, T2_3>,
        p3: integer_sequence_7<usize>,
    ) {
        __apply_tuple_impl_fn_ref_7::<T, U, V, W, X, Y, Z, T2, T2_2, T2_3>(__f, __t, p3)
    }
}

impl<T: Copy>
    ApplyTupleImpl<
        *mut tuple_2<*mut MaglevAssembler, *mut T, __tuple_leaf<0, *mut MaglevAssembler>, __tuple_leaf<1, *mut T>>,
        *mut Option<unsafe fn(*mut MaglevAssembler, *mut T)>,
        tuple_2<*mut MaglevAssembler, *mut T, __tuple_leaf<0, *mut MaglevAssembler>, __tuple_leaf<1, *mut T>>,
        0,
        0,
        0,
        0,
        0,
        0,
        (),
        (),
        (),
        (),
    > for Option<unsafe fn(*mut MaglevAssembler, *mut T)>
{
    #[inline(always)]
    unsafe fn __apply_tuple_impl(
        __f: Self,
        __t: *mut tuple_2<*mut MaglevAssembler, *mut T, __tuple_leaf<0, *mut MaglevAssembler>, __tuple_leaf<1, *mut T>>,
        p3: integer_sequence_2<usize>,
    ) {
        __apply_tuple_impl_fn_ref_2::<T>(__f, __t, p3)
    }
}

#[inline]
pub unsafe fn apply_fn_ref_2<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
    __f: Option<unsafe fn(*mut MaglevAssembler, u8, u8, T, U, V, usize, W)>,
    __t: *mut tuple_8<*mut MaglevAssembler, Register, Register, X, Y, V, ZoneLabelRef, Z>,
) where
    Option<unsafe fn(*mut MaglevAssembler, u8, u8, T, U, V, usize, W)>:
        Invoke3Registers<X, Y, V, Z, *mut Option<unsafe fn(*mut MaglevAssembler, u8, u8, T, U, V, usize, W)>>,
{
    __apply_tuple_impl_fn_ref_8::<T, U, _, W, _, _, _>(__f, __t, rt::zeroed!(integer_sequence_8));
}
