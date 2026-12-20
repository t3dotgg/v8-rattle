// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/template-utils.h

use crate::lib::ranges::{TransformViewArgsFromToClosure_5, transform_view};
use crate::lib::tuple::{
    Get_2, Get_3, TupleFeedbackCell, TupleI32FunctionTemplateInfo, TupleI32I32Input, TupleI32Input, TupleI32InputI32,
    TupleI32IotaViewTransformViewArgsFromToClosure, TupleI32IotaViewTransformViewArgsNoSpreadClosure, TupleI32Register,
    TupleImpl0, TupleImpl1_2, TupleInputFeedbackVector, TupleInputFeedbackVectorHandle, TupleInputI32, TupleInputI32_2,
    TupleInputI32_3, TupleInputInput, TupleInputInput_2, TupleInputInput_3, TupleInputInput_4, TupleInputInput_5,
    TupleInputMoveI32FeedbackVector, TupleInputMoveI32Input, TupleInputName, TupleInputName_2, TupleInputRegister,
    TupleInputSharedFunctionInfo, TupleInputSmi, TupleInputTaggedIndex, TupleInternalizedStringHandle,
    TupleNameHandleInputInput, TupleNameHandleInputTaggedIndex, TupleNameHandleRegister, TupleObjectVWord32,
    TupleRegisterTaggedIndex, TupleTaggedIndexFeedbackVectorName, TupleTaggedIndexHeapObject,
    TupleTaggedIndexObjectBoilerplateDescription, TupleTaggedIndexString, TupleTaggedIndexTaggedIndex,
    TupleU32ScopeInfo, TupleWord32VObject, get_t, get_t_0, get_t_0_2, get_t_0_3, get_t_0_4, get_t_0_8, get_t_0_i32,
    get_t_0_tuple, get_t_0_tuple_2, get_t_0_tuple_3, get_t_1, get_t_1_2, get_t_1_3, get_t_1_7, get_t_1_8, get_t_1_i32,
    get_t_1_input, get_t_1_move, get_t_1_move_move_tuple, get_t_1_tuple, get_t_1_tuple_2, get_t_1_tuple_3, get_t_2_2,
    get_t_2_3, get_t_2_4, get_t_2_8, get_t_2_9, get_t_2_i32, get_t_2_move, get_t_2_move_2, get_t_2_move_tuple,
    get_t_2_tuple, get_t_3, get_t_3_2, get_t_3_3, get_t_3_move, get_t_3_move_2, get_t_3_move_tuple, get_t_3_tuple,
    get_t_3_tuple_2, get_t_4, get_t_4_i32, get_t_4_input, get_t_4_move, get_t_4_tuple, get_t_4_tuple_2, get_t_5,
    get_t_5_2, get_t_5_input, get_t_5_tuple_2, get_t_6_i32, get_t_6_input, tuple, tuple_10, tuple_2, tuple_3, tuple_4,
    tuple_6, tuple_9,
};
use crate::lib::type_traits::integral_constant;
use crate::lib::utility::{
    IntegerSequence0, IntegerSequence0_2, IntegerSequence0_2_2, IntegerSequenceUsize, integer_sequence_2,
    integer_sequence_3,
};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{
    CallForwardVarargsDescriptor, CallTrampolineDescriptor, CallWithArrayLikeDescriptor, CheckMaglevTypeDescriptor,
    DeletePropertyDescriptor, FastNewClosureDescriptor, KeyedLoadWithVectorDescriptor,
    LoadWithReceiverAndVectorDescriptor, LoadWithVectorDescriptor, StoreGlobalWithVectorDescriptor,
    StoreWithVectorDescriptor, StringEqualDescriptor,
};
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::compiler::turboshaft::index::{V, WordWithBits};
use crate::src::copies::lib::tuple::{get_t_2_input, get_t_3_input, get_t_7_input};
use crate::src::copies::lib::utility::IntegerSequenceUsize1;
use crate::src::gen_::intl_wasm::interface_descriptors::{
    CreateRegExpLiteralDescriptor, GetIteratorWithFeedbackDescriptor, GetTemplateObjectDescriptor,
    StringFastLocaleCompareDescriptor, StringIndexOfDescriptor, ToNumericDescriptor,
};
use crate::src::handles::handles::Handle;
use crate::src::maglev::maglev_assembler::{
    Call, Call_2, Call_3, Call_4, Call_5, Call_6, MoveArgumentsForBuiltinClosure,
    MoveArgumentsForBuiltinClosureCallWithArrayLike, MoveArgumentsForBuiltinClosureCallWithSpread,
    MoveArgumentsForBuiltinClosureCheckMaglevType, MoveArgumentsForBuiltinClosureConstructWithSpreadWithFeedback,
    MoveArgumentsForBuiltinClosureCreateRegExpLiteral, MoveArgumentsForBuiltinClosureDefineKeyedOwnIC,
    MoveArgumentsForBuiltinClosureDeleteProperty, MoveArgumentsForBuiltinClosureFastNewClosure,
    MoveArgumentsForBuiltinClosureForInNext, MoveArgumentsForBuiltinClosureGetIteratorWithFeedback,
    MoveArgumentsForBuiltinClosureGetTemplateObject, MoveArgumentsForBuiltinClosureKeyedLoadIC,
    MoveArgumentsForBuiltinClosureLoadICInput, MoveArgumentsForBuiltinClosureLoadICRegister,
    MoveArgumentsForBuiltinClosureLoadSuperICInput, MoveArgumentsForBuiltinClosureLoadSuperICRegister,
    MoveArgumentsForBuiltinClosureStoreGlobalIC, MoveArgumentsForBuiltinClosureStringEqualInput,
    MoveArgumentsForBuiltinClosureStringEqualInternalizedString, MoveArgumentsForBuiltinClosureStringFastLocaleCompare,
    MoveArgumentsForBuiltinClosureStringIndexOf, MoveArgumentsForBuiltinClosureTaggedIndex,
    MoveArgumentsForBuiltinClosureToNumber, MoveArgumentsForBuiltinClosureToNumeric, MoveArgumentsForBuiltinClosure_2,
    MoveArgumentsForBuiltinClosure_3, MoveArgumentsForBuiltinClosure_4, MoveArgumentsForBuiltinClosure_5,
};
use crate::src::maglev::maglev_ir::{CallWithSpreadArgsNoSpreadClosure, ConstructWithSpreadArgsNoSpreadClosure, Input};
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::literal_objects::ObjectBoilerplateDescription;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::tagged::{TaggedSmi, TaggedTaggedIndex};
use crate::src::objects::templates::FunctionTemplateInfo;

#[inline]
pub unsafe fn tuple_slice_impl_4_tuple<T: Copy, U: Copy>(
    tpl: *const tuple_9<
        T,
        Input,
        Input,
        Input,
        U,
        Handle<FeedbackVector>,
        TupleImpl1_2<T, Input, Input, Input, U, Handle<FeedbackVector>>,
    >,
    p2: integer_sequence_3<usize>,
) -> tuple_6<T, Input, Input, Input, U> {
    tuple_6::<T, Input, Input, Input, U>::with_t(
        *get_t_0_4::<T, Input, Input, Input, U, Handle<FeedbackVector>>(tpl),
        *get_t_1_3::<T, Input, Input, Input, U, Handle<FeedbackVector>>(tpl),
        *get_t_2_4::<T, Input, Input, Input, U, Handle<FeedbackVector>>(tpl),
        *get_t_3_2::<T, Input, Input, Input, U, Handle<FeedbackVector>>(tpl),
        *get_t_4_tuple::<T, Input, Input, Input, U, Handle<FeedbackVector>>(tpl),
    )
}

pub trait TupleSliceImpl_4<T, U, V, W, X>: Sized {
    unsafe fn tuple_slice_impl(tpl: Self, p2: integer_sequence_3<usize>) -> tuple_6<T, U, V, W, X>;
}

#[inline]
pub unsafe fn tuple_slice_impl_0_tuple<T: Copy>(tpl: *const tuple<T>, p2: IntegerSequenceUsize) -> tuple<T> {
    tuple::<T>::from_t(*get_t::<T>(tpl))
}

pub trait TupleSliceImpl<T, const N: usize>: Sized {
    unsafe fn tuple_slice_impl(tpl: Self, p2: IntegerSequenceUsize) -> tuple<T>;
}

#[inline]
pub unsafe fn tuple_slice_impl_usize_0<T: Copy, U: Copy, V: Copy>(
    tpl: *const tuple_3<T, U, V>,
    p2: integer_sequence_2<usize>,
) -> tuple_3<T, U, V> {
    tuple_3::<T, U, V>::with_t(*get_t_0_2::<T, U, V>(tpl), *get_t_1::<T, U, V>(tpl), *get_t_2_2::<T, U, V>(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_2<T: Copy, U: Copy, V: Copy, const N: usize>(
    tpl: *const tuple_2<T, U>,
    p2: IntegerSequenceUsize,
) -> tuple<V>
where
    *const tuple_2<T, U>: Get_2<*const V, N, T, U>,
{
    tuple::<V>::from_t(*<*const tuple_2<T, U> as Get_2<*const V, N, T, U>>::get(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_tuple<T: Copy, U: Copy, V: Copy, W: Copy>(
    tpl: *const tuple_4<T, U, V, W>,
    p2: IntegerSequence0_2<usize>,
) -> tuple_4<T, U, V, W> {
    tuple_4::<T, U, V, W>::with_t(
        *get_t_0_tuple::<T, U, V, W>(tpl),
        *get_t_1_tuple::<T, U, V, W>(tpl),
        *get_t_2_tuple::<T, U, V, W>(tpl),
        *get_t_3::<T, U, V, W>(tpl),
    )
}

pub trait TupleSliceImpl_5<T, U, V, W>: Sized {
    unsafe fn tuple_slice_impl(tpl: Self, p2: IntegerSequence0_2<usize>) -> tuple_4<T, U, V, W>;
}

#[inline]
pub unsafe fn tuple_slice_impl_0_1<T: Copy, U: Copy>(
    tpl: *const tuple_2<T, U>,
    p2: IntegerSequence0<usize>,
) -> tuple_2<T, U> {
    tuple_2::<T, U>::with_t(*get_t_0_tuple_2::<T, U>(tpl), *get_t_1_tuple_2::<T, U>(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_usize_0_2<T: Copy, U: Copy, V: Copy>(
    tpl: *const tuple_3<*mut T, *mut U, *mut V>,
    p2: integer_sequence_2<usize>,
) -> tuple_3<T, U, V> {
    tuple_3::<T, U, V>::with_u(
        *get_t_0_3::<*mut T, *mut U, *mut V>(tpl),
        *get_t_1_2::<*mut T, *mut U, *mut V>(tpl),
        *get_t_2_3::<*mut T, *mut U, *mut V>(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_1_2<T: Copy, U: Copy>(
    tpl: *const tuple_2<*mut T, *mut U>,
    p2: IntegerSequence0<usize>,
) -> tuple_2<T, U> {
    tuple_2::<T, U>::with_u(*get_t_0_tuple_3::<*mut T, *mut U>(tpl), *get_t_1_tuple_3::<*mut T, *mut U>(tpl))
}

pub trait TupleSliceImpl_2<T, U, const N: usize>: Sized {
    unsafe fn tuple_slice_impl(tpl: Self, p2: IntegerSequence0<usize>) -> tuple_2<T, U>;
}

#[inline]
pub unsafe fn tuple_slice_impl_0_tuple_2<T: Copy>(tpl: *const tuple<*mut T>, p2: IntegerSequenceUsize) -> tuple<T> {
    tuple::<T>::from_u_2(*get_t_0::<*mut T>(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_4_tuple_2<T: Copy, U: Copy, V: Copy>(
    tpl: *const tuple_6<T, U, V, TaggedTaggedIndex, Handle<FeedbackVector>>,
    p2: integer_sequence_3<usize>,
) -> tuple_6<T, U, V, TaggedTaggedIndex, Handle<FeedbackVector>> {
    tuple_6::<T, U, V, TaggedTaggedIndex, Handle<FeedbackVector>>::with_t(
        *get_t_0_8::<T, U, V, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        *get_t_1_7::<T, U, V, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        *get_t_2_8::<T, U, V, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        *get_t_3_tuple_2::<T, U, V, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        *get_t_4::<T, U, V, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    const N: usize,
    const M: usize,
    const K: usize,
>(
    tpl: *const tuple_4<T, U, V, W>,
    p2: integer_sequence_2<usize>,
) -> tuple_3<X, Y, V>
where
    *const tuple_4<T, U, V, W>:
        Get_3<*const X, N, T, U, V, W> + Get_3<*const Y, M, T, U, V, W> + Get_3<*const V, K, T, U, V, W>,
{
    tuple_3::<X, Y, V>::with_t(
        *<*const tuple_4<T, U, V, W> as Get_3<*const X, N, T, U, V, W>>::get(tpl),
        *<*const tuple_4<T, U, V, W> as Get_3<*const Y, M, T, U, V, W>>::get(tpl),
        *<*const tuple_4<T, U, V, W> as Get_3<*const V, K, T, U, V, W>>::get(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_input_tuple(
    tpl: *const TupleInputI32,
    p2: IntegerSequence0_2<usize>,
) -> TupleInputI32_2 {
    TupleInputI32_2::with_t(
        *get_t_0_4::<Input, Input, i32, i32, Handle<FeedbackVector>, TransformViewArgsFromToClosure_5>(tpl),
        *get_t_1_3::<Input, Input, i32, i32, Handle<FeedbackVector>, TransformViewArgsFromToClosure_5>(tpl),
        *get_t_2_4::<Input, Input, i32, i32, Handle<FeedbackVector>, TransformViewArgsFromToClosure_5>(tpl),
        *get_t_3_2::<Input, Input, i32, i32, Handle<FeedbackVector>, TransformViewArgsFromToClosure_5>(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_4_input_tuple(
    tpl: *const TupleInputFeedbackVectorHandle,
    p2: integer_sequence_3<usize>,
) -> TupleInputI32_3 {
    TupleInputI32_3::with_t(
        *get_t_0_i32::<
            Input,
            Input,
            Input,
            TaggedTaggedIndex,
            Handle<FeedbackVector>,
            transform_view<ConstructWithSpreadArgsNoSpreadClosure>,
        >(tpl),
        *get_t_1_i32::<
            Input,
            Input,
            Input,
            TaggedTaggedIndex,
            Handle<FeedbackVector>,
            transform_view<ConstructWithSpreadArgsNoSpreadClosure>,
        >(tpl),
        *get_t_2_i32::<
            Input,
            Input,
            Input,
            TaggedTaggedIndex,
            Handle<FeedbackVector>,
            transform_view<ConstructWithSpreadArgsNoSpreadClosure>,
        >(tpl),
        *get_t_3_tuple::<
            Input,
            Input,
            Input,
            TaggedTaggedIndex,
            Handle<FeedbackVector>,
            transform_view<ConstructWithSpreadArgsNoSpreadClosure>,
        >(tpl),
        *get_t_4_i32::<
            Input,
            Input,
            Input,
            TaggedTaggedIndex,
            Handle<FeedbackVector>,
            transform_view<ConstructWithSpreadArgsNoSpreadClosure>,
        >(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_usize_1<T: Copy, U: Copy, V: Copy, W: Copy>(
    tpl: *const tuple_4<*mut T, *mut U, *mut V, *mut W>,
    p2: integer_sequence_2<usize>,
) -> tuple_3<U, V, W> {
    tuple_3::<U, V, W>::with_u(
        *get_t_1_move_move_tuple::<T, U, V, W>(tpl),
        *get_t_2_move_tuple::<T, U, V, W>(tpl),
        *get_t_3_move::<T, U, V, W>(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_move_tuple<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    tpl: *const tuple_6<*mut T, *mut U, *mut V, *mut W, *mut X>,
    p2: IntegerSequence0_2<usize>,
) -> tuple_4<U, V, W, X> {
    tuple_4::<U, V, W, X>::with_u(
        *get_t_1_move::<T, U, V, W, *mut X>(tpl),
        *get_t_2_move::<T, U, V, W, *mut X>(tpl),
        *get_t_3_move_tuple::<T, U, V, W, *mut X>(tpl),
        *get_t_4_move::<T, U, V, W, *mut X>(tpl),
    )
}

pub trait TupleSliceImpl_3<T, U, V, W>: Sized {
    unsafe fn tuple_slice_impl(tpl: Self, p2: IntegerSequence0_2<usize>) -> tuple_4<T, U, V, W>;
}

#[inline]
pub unsafe fn tuple_slice_impl_1_move_tuple<T: Copy, U: Copy>(
    tpl: *const tuple_2<*mut T, *mut U>,
    p2: IntegerSequenceUsize,
) -> tuple<U> {
    tuple::<U>::from_u_2(*get_t_1_tuple_3::<*mut T, *mut U>(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_1_1<T: Copy, U: Copy, V: Copy>(
    tpl: *const tuple_3<*mut T, *mut U, *mut V>,
    p2: IntegerSequence0<usize>,
) -> tuple_2<U, V> {
    tuple_2::<U, V>::with_u(*get_t_1_2::<*mut T, *mut U, *mut V>(tpl), *get_t_2_3::<*mut T, *mut U, *mut V>(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_4_5_input<T: Copy, U: Copy, V: Copy, W: Copy>(
    tpl: *const tuple_10<
        *mut Input,
        *mut T,
        *mut Input,
        *mut U,
        *mut U,
        *mut V,
        *mut W,
        TupleImpl0<*mut Input, *mut T, *mut Input, *mut U, *mut U, *mut V, *mut W>,
    >,
    p2: IntegerSequenceUsize1,
) -> tuple_9<T, Input, U, U, V, W, TupleImpl1_2<T, Input, U, U, V, W>> {
    tuple_9::new_0(
        *get_t_1_input::<T, U, V, W>(tpl),
        *get_t_2_move_2::<T, U, V, W>(tpl),
        *get_t_3_move_2::<T, U, V, W>(tpl),
        *get_t_4_input::<T, U, V, W>(tpl),
        *get_t_5_input::<T, U, V, W>(tpl),
        *get_t_6_input::<T, U, V, W>(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_4_input_move_tuple<T: Copy, U: Copy, V: Copy>(
    tpl: *const tuple_9<
        *mut Input,
        *mut T,
        *mut U,
        *mut V,
        *mut TaggedTaggedIndex,
        *mut Handle<FeedbackVector>,
        TupleImpl1_2<*mut Input, *mut T, *mut U, *mut V, *mut TaggedTaggedIndex, *mut Handle<FeedbackVector>>,
    >,
    p2: integer_sequence_3<usize>,
) -> tuple_6<T, U, V, TaggedTaggedIndex, Handle<FeedbackVector>> {
    tuple_6::<T, U, V, TaggedTaggedIndex, Handle<FeedbackVector>>::with_u(
        *get_t_1_8::<Input, T, U, V, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        *get_t_2_9::<Input, T, U, V, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        *get_t_3_3::<Input, T, U, V, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        *get_t_4_tuple_2::<Input, T, U, V, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        *get_t_5_2::<Input, T, U, V, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_input_move_tuple(
    tpl: *const TupleInputMoveI32FeedbackVector,
    p2: IntegerSequence0_2<usize>,
) -> TupleInputFeedbackVector {
    TupleInputFeedbackVector::with_u(
        *get_t_1_move::<Input, Input, Input, i32, *const Handle<FeedbackVector>>(tpl),
        *get_t_2_move::<Input, Input, Input, i32, *const Handle<FeedbackVector>>(tpl),
        *get_t_3_move_tuple::<Input, Input, Input, i32, *const Handle<FeedbackVector>>(tpl),
        *get_t_4_move::<Input, Input, Input, i32, *const Handle<FeedbackVector>>(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_4_5_6(
    tpl: *const TupleInputMoveI32Input,
    p2: IntegerSequence0_2_2<usize>,
) -> TupleInputFeedbackVectorHandle {
    TupleInputFeedbackVectorHandle::new_0(
        *crate::src::copies::lib::tuple::get_t_1_input(tpl),
        *get_t_2_input(tpl),
        *get_t_3_input(tpl),
        *crate::src::copies::lib::tuple::get_t_4_input(tpl),
        *crate::src::copies::lib::tuple::get_t_5_input(tpl),
        *crate::src::copies::lib::tuple::get_t_6_input(tpl),
        *get_t_7_input(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_3(
    tpl: *const TupleI32InputI32,
    p2: IntegerSequenceUsize,
) -> tuple<transform_view<CallWithSpreadArgsNoSpreadClosure>> {
    tuple::<transform_view<CallWithSpreadArgsNoSpreadClosure>>::from_t(*get_t_3::<
        Input,
        i32,
        Input,
        transform_view<CallWithSpreadArgsNoSpreadClosure>,
    >(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_4(
    tpl: *const TupleInputI32,
    p2: IntegerSequence0<usize>,
) -> TupleI32IotaViewTransformViewArgsFromToClosure {
    TupleI32IotaViewTransformViewArgsFromToClosure::with_t(
        *get_t_4_tuple::<Input, Input, i32, i32, Handle<FeedbackVector>, TransformViewArgsFromToClosure_5>(tpl),
        *get_t_5::<Input, Input, i32, i32, Handle<FeedbackVector>, TransformViewArgsFromToClosure_5>(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_5_tuple<T: Copy, U: Copy>(
    tpl: *const tuple_9<
        T,
        Input,
        Input,
        Input,
        U,
        Handle<FeedbackVector>,
        TupleImpl1_2<T, Input, Input, Input, U, Handle<FeedbackVector>>,
    >,
    p2: IntegerSequenceUsize,
) -> tuple<Handle<FeedbackVector>> {
    tuple::<Handle<FeedbackVector>>::from_t(*get_t_5::<T, Input, Input, Input, U, Handle<FeedbackVector>>(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_5_input(
    tpl: *const TupleInputFeedbackVectorHandle,
    p2: IntegerSequence0<usize>,
) -> TupleI32IotaViewTransformViewArgsNoSpreadClosure {
    TupleI32IotaViewTransformViewArgsNoSpreadClosure::with_t(
        *get_t_5_tuple_2::<
            Input,
            Input,
            Input,
            TaggedTaggedIndex,
            Handle<FeedbackVector>,
            transform_view<ConstructWithSpreadArgsNoSpreadClosure>,
        >(tpl),
        *get_t_6_i32::<
            Input,
            Input,
            Input,
            TaggedTaggedIndex,
            Handle<FeedbackVector>,
            transform_view<ConstructWithSpreadArgsNoSpreadClosure>,
        >(tpl),
    )
}

impl<T: Copy, U: Copy> TupleSliceImpl_4<T, Input, Input, Input, U>
    for *const tuple_9<
        T,
        Input,
        Input,
        Input,
        U,
        Handle<FeedbackVector>,
        TupleImpl1_2<T, Input, Input, Input, U, Handle<FeedbackVector>>,
    >
{
    #[inline(always)]
    unsafe fn tuple_slice_impl(tpl: Self, p2: integer_sequence_3<usize>) -> tuple_6<T, Input, Input, Input, U> {
        tuple_slice_impl_4_tuple::<T, U>(tpl, p2)
    }
}

impl<T: Copy> TupleSliceImpl<T, 0> for *const tuple<T> {
    #[inline(always)]
    unsafe fn tuple_slice_impl(tpl: Self, p2: IntegerSequenceUsize) -> tuple<T> {
        tuple_slice_impl_0_tuple::<T>(tpl, p2)
    }
}

impl<V: Copy, const N: usize, T: Copy, U: Copy> TupleSliceImpl<V, N> for *const tuple_2<T, U>
where
    Self: Get_2<*const V, N, T, U>,
{
    #[inline(always)]
    unsafe fn tuple_slice_impl(tpl: Self, p2: IntegerSequenceUsize) -> tuple<V> {
        tuple_slice_impl_2::<T, U, V, N>(tpl, p2)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> TupleSliceImpl_5<T, U, V, W> for *const tuple_4<T, U, V, W> {
    #[inline(always)]
    unsafe fn tuple_slice_impl(tpl: Self, p2: IntegerSequence0_2<usize>) -> tuple_4<T, U, V, W> {
        tuple_slice_impl_tuple::<T, U, V, W>(tpl, p2)
    }
}

impl<T: Copy, U: Copy> TupleSliceImpl_2<T, U, 0> for *const tuple_2<*mut T, *mut U> {
    #[inline(always)]
    unsafe fn tuple_slice_impl(tpl: Self, p2: IntegerSequence0<usize>) -> tuple_2<T, U> {
        tuple_slice_impl_0_1_2::<T, U>(tpl, p2)
    }
}

impl<T: Copy, U: Copy, V: Copy> TupleSliceImpl_4<T, U, V, TaggedTaggedIndex, Handle<FeedbackVector>>
    for *const tuple_6<T, U, V, TaggedTaggedIndex, Handle<FeedbackVector>>
{
    #[inline(always)]
    unsafe fn tuple_slice_impl(
        tpl: Self,
        p2: integer_sequence_3<usize>,
    ) -> tuple_6<T, U, V, TaggedTaggedIndex, Handle<FeedbackVector>> {
        tuple_slice_impl_4_tuple_2::<T, U, V>(tpl, p2)
    }
}

impl TupleSliceImpl_5<Input, Input, i32, i32> for *const TupleInputI32 {
    #[inline(always)]
    unsafe fn tuple_slice_impl(tpl: Self, p2: IntegerSequence0_2<usize>) -> TupleInputI32_2 {
        tuple_slice_impl_input_tuple(tpl, p2)
    }
}

impl TupleSliceImpl_4<Input, Input, i32, Input, TaggedTaggedIndex> for *const TupleInputFeedbackVectorHandle {
    #[inline(always)]
    unsafe fn tuple_slice_impl(tpl: Self, p2: integer_sequence_3<usize>) -> TupleInputI32_3 {
        tuple_slice_impl_4_input_tuple(tpl, p2)
    }
}

impl<U: Copy, V: Copy, W: Copy, X: Copy, T: Copy> TupleSliceImpl_3<U, V, W, X>
    for *const tuple_6<*mut T, *mut U, *mut V, *mut W, *mut X>
{
    #[inline(always)]
    unsafe fn tuple_slice_impl(tpl: Self, p2: IntegerSequence0_2<usize>) -> tuple_4<U, V, W, X> {
        tuple_slice_impl_move_tuple::<T, U, V, W, X>(tpl, p2)
    }
}

impl<U: Copy, V: Copy, T: Copy> TupleSliceImpl_2<U, V, 1> for *const tuple_3<*mut T, *mut U, *mut V> {
    #[inline(always)]
    unsafe fn tuple_slice_impl(tpl: Self, p2: IntegerSequence0<usize>) -> tuple_2<U, V> {
        tuple_slice_impl_1_1::<T, U, V>(tpl, p2)
    }
}

impl TupleSliceImpl_3<Input, Input, i32, Handle<FeedbackVector>> for *const TupleInputMoveI32FeedbackVector {
    #[inline(always)]
    unsafe fn tuple_slice_impl(tpl: Self, p2: IntegerSequence0_2<usize>) -> TupleInputFeedbackVector {
        tuple_slice_impl_input_move_tuple(tpl, p2)
    }
}

impl TupleSliceImpl<transform_view<CallWithSpreadArgsNoSpreadClosure>, 3> for *const TupleI32InputI32 {
    #[inline(always)]
    unsafe fn tuple_slice_impl(
        tpl: Self,
        p2: IntegerSequenceUsize,
    ) -> tuple<transform_view<CallWithSpreadArgsNoSpreadClosure>> {
        tuple_slice_impl_3(tpl, p2)
    }
}

impl TupleSliceImpl_2<Handle<FeedbackVector>, TransformViewArgsFromToClosure_5, 4> for *const TupleInputI32 {
    #[inline(always)]
    unsafe fn tuple_slice_impl(
        tpl: Self,
        p2: IntegerSequence0<usize>,
    ) -> TupleI32IotaViewTransformViewArgsFromToClosure {
        tuple_slice_impl_4(tpl, p2)
    }
}

impl<T: Copy, U: Copy> TupleSliceImpl<Handle<FeedbackVector>, 5>
    for *const tuple_9<
        T,
        Input,
        Input,
        Input,
        U,
        Handle<FeedbackVector>,
        TupleImpl1_2<T, Input, Input, Input, U, Handle<FeedbackVector>>,
    >
{
    #[inline(always)]
    unsafe fn tuple_slice_impl(tpl: Self, p2: IntegerSequenceUsize) -> tuple<Handle<FeedbackVector>> {
        tuple_slice_impl_5_tuple::<T, U>(tpl, p2)
    }
}

impl TupleSliceImpl_2<Handle<FeedbackVector>, transform_view<ConstructWithSpreadArgsNoSpreadClosure>, 5>
    for *const TupleInputFeedbackVectorHandle
{
    #[inline(always)]
    unsafe fn tuple_slice_impl(
        tpl: Self,
        p2: IntegerSequence0<usize>,
    ) -> TupleI32IotaViewTransformViewArgsNoSpreadClosure {
        tuple_slice_impl_5_input(tpl, p2)
    }
}

pub trait TupleForEachWithIndexImpl<T, Function>: Sized {
    unsafe fn tuple_for_each_with_index_impl(tpl: Self, function: Function, p3: integer_sequence_3<usize>);
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_4_i32(
    tpl: *const TupleInputInput,
    function: *mut MoveArgumentsForBuiltinClosureForInNext,
    p3: integer_sequence_3<usize>,
) {
    MoveArgumentsForBuiltinClosureForInNext::call_for_in_next(
        function,
        *get_t_0_8::<i32, Input, Input, Input, Input>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureForInNext::call::<1>(
        function,
        get_t_1_7::<i32, Input, Input, Input, Input>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureForInNext::call::<2>(
        function,
        get_t_2_8::<i32, Input, Input, Input, Input>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureForInNext::call::<3>(
        function,
        get_t_3_tuple_2::<i32, Input, Input, Input, Input>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureForInNext::call::<4>(
        function,
        get_t_4::<i32, Input, Input, Input, Input>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_move_arguments_for_builtin_closure_tuple<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    const N: usize,
    const M: usize,
>(
    tpl: *const tuple_3<T, U, V>,
    function: *mut W,
    p3: integer_sequence_2<usize>,
) where
    W: Call<T, *const T, X, 0> + Call<U, *const U, X, N> + Call<V, *const V, X, M>,
{
    <W as Call<T, *const T, X, 0>>::call(function, *get_t_0_2::<T, U, V>(tpl), rt::zeroed!(integral_constant<usize>));
    <W as Call<U, *const U, X, N>>::call(function, *get_t_1::<T, U, V>(tpl), rt::zeroed!(integral_constant<usize>));
    <W as Call<V, *const V, X, M>>::call(function, *get_t_2_2::<T, U, V>(tpl), rt::zeroed!(integral_constant<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_feedback_vector<const N: i32, T: Copy>(
    tpl: *const TupleTaggedIndexHeapObject,
    function: *mut MoveArgumentsForBuiltinClosure<
        N,
        Handle<NativeContext>,
        Handle<FeedbackVector>,
        TaggedTaggedIndex,
        Handle<HeapObject>,
        TaggedSmi,
    >,
    p3: IntegerSequence0_2<usize>,
) {
    MoveArgumentsForBuiltinClosure::<
        N,
        Handle<NativeContext>,
        Handle<FeedbackVector>,
        TaggedTaggedIndex,
        Handle<HeapObject>,
        TaggedSmi,
    >::call_handle::<FeedbackVector, T, 0>(
        function,
        *get_t_0_tuple::<Handle<FeedbackVector>, TaggedTaggedIndex, Handle<HeapObject>, TaggedSmi>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosure::<
        N,
        Handle<NativeContext>,
        Handle<FeedbackVector>,
        TaggedTaggedIndex,
        Handle<HeapObject>,
        TaggedSmi,
    >::call::<TaggedTaggedIndex, T, 1>(
        function,
        *get_t_1_tuple::<Handle<FeedbackVector>, TaggedTaggedIndex, Handle<HeapObject>, TaggedSmi>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosure::<
        N,
        Handle<NativeContext>,
        Handle<FeedbackVector>,
        TaggedTaggedIndex,
        Handle<HeapObject>,
        TaggedSmi,
    >::call::<Handle<HeapObject>, T, 2>(
        function,
        *get_t_2_tuple::<Handle<FeedbackVector>, TaggedTaggedIndex, Handle<HeapObject>, TaggedSmi>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosure::<
        N,
        Handle<NativeContext>,
        Handle<FeedbackVector>,
        TaggedTaggedIndex,
        Handle<HeapObject>,
        TaggedSmi,
    >::call::<TaggedSmi, T, 3>(
        function,
        *get_t_3::<Handle<FeedbackVector>, TaggedTaggedIndex, Handle<HeapObject>, TaggedSmi>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_feedback_vector_2<T: Copy, const N: i32, U: Copy>(
    tpl: *const tuple_4<Handle<FeedbackVector>, TaggedTaggedIndex, Handle<T>, TaggedSmi>,
    function: *mut MoveArgumentsForBuiltinClosure<
        N,
        Handle<NativeContext>,
        Handle<FeedbackVector>,
        TaggedTaggedIndex,
        Handle<T>,
        TaggedSmi,
    >,
    p3: IntegerSequence0_2<usize>,
) {
    MoveArgumentsForBuiltinClosure::<
        N,
        Handle<NativeContext>,
        Handle<FeedbackVector>,
        TaggedTaggedIndex,
        Handle<T>,
        TaggedSmi,
    >::call_handle::<FeedbackVector, U, 0>(
        function,
        *get_t_0_tuple::<Handle<FeedbackVector>, TaggedTaggedIndex, Handle<T>, TaggedSmi>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosure::<
        N,
        Handle<NativeContext>,
        Handle<FeedbackVector>,
        TaggedTaggedIndex,
        Handle<T>,
        TaggedSmi,
    >::call::<TaggedTaggedIndex, U, 1>(
        function,
        *get_t_1_tuple::<Handle<FeedbackVector>, TaggedTaggedIndex, Handle<T>, TaggedSmi>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosure::<
        N,
        Handle<NativeContext>,
        Handle<FeedbackVector>,
        TaggedTaggedIndex,
        Handle<T>,
        TaggedSmi,
    >::call_handle::<T, U, 2>(
        function,
        *get_t_2_tuple::<Handle<FeedbackVector>, TaggedTaggedIndex, Handle<T>, TaggedSmi>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosure::<
        N,
        Handle<NativeContext>,
        Handle<FeedbackVector>,
        TaggedTaggedIndex,
        Handle<T>,
        TaggedSmi,
    >::call::<TaggedSmi, U, 3>(
        function,
        *get_t_3::<Handle<FeedbackVector>, TaggedTaggedIndex, Handle<T>, TaggedSmi>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

pub trait TupleForEachWithIndexImpl_2<T, Function, U>: Sized {
    unsafe fn tuple_for_each_with_index_impl(tpl: Self, function: Function, p3: IntegerSequence0_2<usize>);
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_name(
    tpl: *const TupleInputName,
    function: *mut MoveArgumentsForBuiltinClosureStoreGlobalIC,
    p3: IntegerSequence0_2<usize>,
) {
    MoveArgumentsForBuiltinClosureStoreGlobalIC::call_handle_2::<Name, StoreGlobalWithVectorDescriptor, 0>(
        function,
        *get_t_0_tuple::<Handle<Name>, Input, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureStoreGlobalIC::call_input_2::<StoreGlobalWithVectorDescriptor, 1>(
        function,
        get_t_1_tuple::<Handle<Name>, Input, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureStoreGlobalIC::call_2::<TaggedTaggedIndex, StoreGlobalWithVectorDescriptor, 2>(
        function,
        *get_t_2_tuple::<Handle<Name>, Input, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureStoreGlobalIC::call_handle_2::<FeedbackVector, StoreGlobalWithVectorDescriptor, 3>(
        function,
        *get_t_3::<Handle<Name>, Input, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_usize_tuple<T: Copy, U: Copy, V: Copy, W: Copy, const N: usize>(
    tpl: *const tuple_2<T, U>,
    function: *mut V,
    p3: IntegerSequence0<usize>,
) where
    V: Call<T, *const T, W, 0> + Call<U, *const U, W, N>,
{
    <V as Call<T, *const T, W, 0>>::call(
        function,
        *get_t_0_tuple_2::<T, U>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    <V as Call<U, *const U, W, N>>::call(
        function,
        *get_t_1_tuple_2::<T, U>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_shared_function_info(
    tpl: *const TupleInputSharedFunctionInfo,
    function: *mut MoveArgumentsForBuiltinClosureGetTemplateObject,
    p3: IntegerSequence0_2<usize>,
) {
    MoveArgumentsForBuiltinClosureGetTemplateObject::call_handle::<SharedFunctionInfo, GetTemplateObjectDescriptor, 0>(
        function,
        *get_t_0_tuple::<Handle<SharedFunctionInfo>, Input, i32, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureGetTemplateObject::call_input::<GetTemplateObjectDescriptor, 1>(
        function,
        get_t_1_tuple::<Handle<SharedFunctionInfo>, Input, i32, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureGetTemplateObject::call::<i32, GetTemplateObjectDescriptor, 2>(
        function,
        *get_t_2_tuple::<Handle<SharedFunctionInfo>, Input, i32, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureGetTemplateObject::call_handle::<FeedbackVector, GetTemplateObjectDescriptor, 3>(
        function,
        *get_t_3::<Handle<SharedFunctionInfo>, Input, i32, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_register_2(
    tpl: *const TupleNameHandleRegister,
    function: *mut MoveArgumentsForBuiltinClosureLoadICRegister,
    p3: IntegerSequence0_2<usize>,
) {
    MoveArgumentsForBuiltinClosureLoadICRegister::call_2::<Register, LoadWithVectorDescriptor, 0>(
        function,
        *get_t_0_tuple::<Register, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureLoadICRegister::call_handle_2::<Name, LoadWithVectorDescriptor, 1>(
        function,
        *get_t_1_tuple::<Register, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureLoadICRegister::call_2::<TaggedTaggedIndex, LoadWithVectorDescriptor, 2>(
        function,
        *get_t_2_tuple::<Register, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureLoadICRegister::call_handle_2::<FeedbackVector, LoadWithVectorDescriptor, 3>(
        function,
        *get_t_3::<Register, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_4_register(
    tpl: *const TupleRegisterTaggedIndex,
    function: *mut MoveArgumentsForBuiltinClosureLoadSuperICRegister,
    p3: integer_sequence_3<usize>,
) {
    MoveArgumentsForBuiltinClosureLoadSuperICRegister::call_2::<Register, LoadWithReceiverAndVectorDescriptor, 0>(
        function,
        *get_t_0_8::<Register, Register, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureLoadSuperICRegister::call_2::<Register, LoadWithReceiverAndVectorDescriptor, 1>(
        function,
        *get_t_1_7::<Register, Register, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureLoadSuperICRegister::call_handle::<Name, LoadWithReceiverAndVectorDescriptor, 2>(
        function,
        *get_t_2_8::<Register, Register, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureLoadSuperICRegister::call_2::<
        TaggedTaggedIndex,
        LoadWithReceiverAndVectorDescriptor,
        3,
    >(
        function,
        *get_t_3_tuple_2::<Register, Register, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureLoadSuperICRegister::call_handle::<
        FeedbackVector,
        LoadWithReceiverAndVectorDescriptor,
        4,
    >(
        function,
        *get_t_4::<Register, Register, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_tuple<T: Copy, U: Copy, V: Copy>(
    tpl: *const tuple<T>,
    function: *mut U,
    p3: IntegerSequenceUsize,
) where
    U: Call_3<T, *const T, V, 0>,
{
    <U as Call_3<T, *const T, V, 0>>::call(function, *get_t::<T>(tpl), rt::zeroed!(integral_constant<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_register(
    tpl: *const tuple<Register>,
    function: *mut MoveArgumentsForBuiltinClosureToNumber,
    p3: IntegerSequenceUsize,
) {
    MoveArgumentsForBuiltinClosureToNumber::call_to_number(
        function,
        *get_t::<Register>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_move_arguments_for_builtin_closure_input<const N: i32>(
    tpl: *const TupleI32I32Input,
    function: *mut MoveArgumentsForBuiltinClosure_3<N, Input, Input, i32, i32>,
    p3: integer_sequence_2<usize>,
) {
    MoveArgumentsForBuiltinClosure_3::<N, Input, Input, i32, i32>::call_input_2(
        function,
        get_t_0_2::<Input, i32, i32>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosure_3::<N, Input, Input, i32, i32>::call::<i32, CallForwardVarargsDescriptor, 1>(
        function,
        *get_t_1::<Input, i32, i32>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosure_3::<N, Input, Input, i32, i32>::call::<i32, CallForwardVarargsDescriptor, 2>(
        function,
        *get_t_2_2::<Input, i32, i32>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_move_arguments_for_builtin_closure_input_2<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    const N: usize,
    const M: usize,
>(
    tpl: *const tuple_3<Input, T, U>,
    function: *mut V,
    p3: integer_sequence_2<usize>,
) where
    V: Call_2<W, 0> + Call<T, *const T, X, N> + Call<U, *const U, W, M>,
{
    <V as Call_2<W, 0>>::call(function, get_t_0_2::<Input, T, U>(tpl), rt::zeroed!(integral_constant<usize>));
    <V as Call<T, *const T, X, N>>::call(function, *get_t_1::<Input, T, U>(tpl), rt::zeroed!(integral_constant<usize>));
    <V as Call<U, *const U, W, M>>::call(
        function,
        *get_t_2_2::<Input, T, U>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_move_arguments_for_builtin_closure_input_3(
    tpl: *const TupleI32Input,
    function: *mut MoveArgumentsForBuiltinClosureCallWithSpread,
    p3: integer_sequence_2<usize>,
) {
    MoveArgumentsForBuiltinClosureCallWithSpread::call_input_3::<0>(
        function,
        get_t_0_2::<Input, i32, Input>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureCallWithSpread::call_i32(
        function,
        *get_t_1::<Input, i32, Input>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureCallWithSpread::call_input_3::<2>(
        function,
        get_t_2_2::<Input, i32, Input>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_usize_input<const N: i32>(
    tpl: *const tuple_2<Input, u32>,
    function: *mut MoveArgumentsForBuiltinClosure_2<N, Input, Input, *mut u32>,
    p3: IntegerSequence0<usize>,
) {
    MoveArgumentsForBuiltinClosure_2::<N, Input, Input, *mut u32>::call_input::<CallTrampolineDescriptor, 0>(
        function,
        get_t_0_tuple_2::<Input, u32>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosure_2::<N, Input, Input, *mut u32>::call_u32(
        function,
        *get_t_1_tuple_2::<Input, u32>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_input_2(
    tpl: *const TupleNameHandleInputTaggedIndex,
    function: *mut MoveArgumentsForBuiltinClosureLoadICInput,
    p3: IntegerSequence0_2<usize>,
) {
    MoveArgumentsForBuiltinClosureLoadICInput::call_input_2::<LoadWithVectorDescriptor, 0>(
        function,
        get_t_0_tuple::<Input, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureLoadICInput::call_handle_2::<Name, LoadWithVectorDescriptor, 1>(
        function,
        *get_t_1_tuple::<Input, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureLoadICInput::call_2::<TaggedTaggedIndex, LoadWithVectorDescriptor, 2>(
        function,
        *get_t_2_tuple::<Input, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureLoadICInput::call_handle_2::<FeedbackVector, LoadWithVectorDescriptor, 3>(
        function,
        *get_t_3::<Input, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_4_input<const N: i32>(
    tpl: *const TupleNameHandleInputInput,
    function: *mut MoveArgumentsForBuiltinClosureTaggedIndex<N, Input, Handle<Name>, Input>,
    p3: integer_sequence_3<usize>,
) {
    MoveArgumentsForBuiltinClosureTaggedIndex::<N, Input, Handle<Name>, Input>::call::<StoreWithVectorDescriptor, 0>(
        function,
        get_t_0_8::<Input, Handle<Name>, Input, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureTaggedIndex::<N, Input, Handle<Name>, Input>::call_handle::<
        Name,
        StoreWithVectorDescriptor,
        1,
    >(
        function,
        *get_t_1_7::<Input, Handle<Name>, Input, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureTaggedIndex::<N, Input, Handle<Name>, Input>::call::<StoreWithVectorDescriptor, 2>(
        function,
        get_t_2_8::<Input, Handle<Name>, Input, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureTaggedIndex::<N, Input, Handle<Name>, Input>::call_2::<
        TaggedTaggedIndex,
        StoreWithVectorDescriptor,
        3,
    >(
        function,
        *get_t_3_tuple_2::<Input, Handle<Name>, Input, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureTaggedIndex::<N, Input, Handle<Name>, Input>::call_handle::<
        FeedbackVector,
        StoreWithVectorDescriptor,
        4,
    >(
        function,
        *get_t_4::<Input, Handle<Name>, Input, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_usize_input_2(
    tpl: *const tuple_2<Input, TaggedSmi>,
    function: *mut MoveArgumentsForBuiltinClosureCheckMaglevType,
    p3: IntegerSequence0<usize>,
) {
    MoveArgumentsForBuiltinClosureCheckMaglevType::call::<CheckMaglevTypeDescriptor>(
        function,
        get_t_0_tuple_2::<Input, TaggedSmi>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureCheckMaglevType::call_2::<TaggedSmi, CheckMaglevTypeDescriptor, 1>(
        function,
        *get_t_1_tuple_2::<Input, TaggedSmi>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_input_3(
    tpl: *const TupleTaggedIndexTaggedIndex,
    function: *mut MoveArgumentsForBuiltinClosureGetIteratorWithFeedback,
    p3: IntegerSequence0_2<usize>,
) {
    MoveArgumentsForBuiltinClosureGetIteratorWithFeedback::call_input::<GetIteratorWithFeedbackDescriptor, 0>(
        function,
        get_t_0_tuple::<Input, TaggedTaggedIndex, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureGetIteratorWithFeedback::call::<
        TaggedTaggedIndex,
        GetIteratorWithFeedbackDescriptor,
        1,
    >(
        function,
        *get_t_1_tuple::<Input, TaggedTaggedIndex, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureGetIteratorWithFeedback::call::<
        TaggedTaggedIndex,
        GetIteratorWithFeedbackDescriptor,
        2,
    >(
        function,
        *get_t_2_tuple::<Input, TaggedTaggedIndex, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureGetIteratorWithFeedback::call_handle::<
        FeedbackVector,
        GetIteratorWithFeedbackDescriptor,
        3,
    >(
        function,
        *get_t_3::<Input, TaggedTaggedIndex, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_input_4<T: Copy, U: Copy>(
    tpl: *const TupleInputI32_2,
    function: *mut T,
    p3: IntegerSequence0_2<usize>,
) where
    T: Call_5<U, 0> + Call_5<U, 1> + Call_4<i32, *const i32, U, 2> + Call_4<i32, *const i32, U, 3>,
{
    <T as Call_5<U, 0>>::call(
        function,
        get_t_0_tuple::<Input, Input, i32, i32>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    <T as Call_5<U, 1>>::call(
        function,
        get_t_1_tuple::<Input, Input, i32, i32>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    <T as Call_4<i32, *const i32, U, 2>>::call(
        function,
        *get_t_2_tuple::<Input, Input, i32, i32>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    <T as Call_4<i32, *const i32, U, 3>>::call(
        function,
        *get_t_3::<Input, Input, i32, i32>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl<T: Copy, const N: i32, U: Copy, V: Copy, W: Copy>(
    tpl: *const tuple_4<Input, Input, i32, Handle<T>>,
    function: *mut MoveArgumentsForBuiltinClosure<N, U, Input, Input, i32, V>,
    p3: IntegerSequence0_2<usize>,
) {
    MoveArgumentsForBuiltinClosure::<N, U, Input, Input, i32, V>::call_input::<W, 0>(
        function,
        get_t_0_tuple::<Input, Input, i32, Handle<T>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosure::<N, U, Input, Input, i32, V>::call_input::<W, 1>(
        function,
        get_t_1_tuple::<Input, Input, i32, Handle<T>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosure::<N, U, Input, Input, i32, V>::call::<i32, W, 2>(
        function,
        *get_t_2_tuple::<Input, Input, i32, Handle<T>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosure::<N, U, Input, Input, i32, V>::call_handle::<T, W, 3>(
        function,
        *get_t_3::<Input, Input, i32, Handle<T>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_4_input_2(
    tpl: *const TupleInputI32_3,
    function: *mut MoveArgumentsForBuiltinClosureConstructWithSpreadWithFeedback,
    p3: integer_sequence_3<usize>,
) {
    MoveArgumentsForBuiltinClosureConstructWithSpreadWithFeedback::call::<0>(
        function,
        get_t_0_8::<Input, Input, i32, Input, TaggedTaggedIndex>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureConstructWithSpreadWithFeedback::call::<1>(
        function,
        get_t_1_7::<Input, Input, i32, Input, TaggedTaggedIndex>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureConstructWithSpreadWithFeedback::call_2::<i32, 2>(
        function,
        *get_t_2_8::<Input, Input, i32, Input, TaggedTaggedIndex>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureConstructWithSpreadWithFeedback::call::<3>(
        function,
        get_t_3_tuple_2::<Input, Input, i32, Input, TaggedTaggedIndex>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureConstructWithSpreadWithFeedback::call_2::<TaggedTaggedIndex, 4>(
        function,
        *get_t_4::<Input, Input, i32, Input, TaggedTaggedIndex>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_4_input_3(
    tpl: *const TupleInputName_2,
    function: *mut MoveArgumentsForBuiltinClosureLoadSuperICInput,
    p3: integer_sequence_3<usize>,
) {
    MoveArgumentsForBuiltinClosureLoadSuperICInput::call::<LoadWithReceiverAndVectorDescriptor, 0>(
        function,
        get_t_0_8::<Input, Input, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureLoadSuperICInput::call::<LoadWithReceiverAndVectorDescriptor, 1>(
        function,
        get_t_1_7::<Input, Input, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureLoadSuperICInput::call_handle::<Name, LoadWithReceiverAndVectorDescriptor, 2>(
        function,
        *get_t_2_8::<Input, Input, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureLoadSuperICInput::call_2::<TaggedTaggedIndex, LoadWithReceiverAndVectorDescriptor, 3>(
        function,
        *get_t_3_tuple_2::<Input, Input, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureLoadSuperICInput::call_handle::<FeedbackVector, LoadWithReceiverAndVectorDescriptor, 4>(
        function,
        *get_t_4::<Input, Input, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_move_arguments_for_builtin_closure_input_4<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    const N: usize,
>(
    tpl: *const tuple_3<Input, Input, T>,
    function: *mut U,
    p3: integer_sequence_2<usize>,
) where
    U: Call_2<V, 0> + Call_2<V, 1> + Call<T, *const T, W, N>,
{
    <U as Call_2<V, 0>>::call(function, get_t_0_2::<Input, Input, T>(tpl), rt::zeroed!(integral_constant<usize>));
    <U as Call_2<V, 1>>::call(function, get_t_1::<Input, Input, T>(tpl), rt::zeroed!(integral_constant<usize>));
    <U as Call<T, *const T, W, N>>::call(
        function,
        *get_t_2_2::<Input, Input, T>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_input_5(
    tpl: *const TupleInputTaggedIndex,
    function: *mut MoveArgumentsForBuiltinClosureKeyedLoadIC,
    p3: IntegerSequence0_2<usize>,
) {
    MoveArgumentsForBuiltinClosureKeyedLoadIC::call_input_2::<KeyedLoadWithVectorDescriptor, 0>(
        function,
        get_t_0_tuple::<Input, Input, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureKeyedLoadIC::call_input_2::<KeyedLoadWithVectorDescriptor, 1>(
        function,
        get_t_1_tuple::<Input, Input, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureKeyedLoadIC::call_2::<TaggedTaggedIndex, KeyedLoadWithVectorDescriptor, 2>(
        function,
        *get_t_2_tuple::<Input, Input, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureKeyedLoadIC::call_handle_2::<FeedbackVector, KeyedLoadWithVectorDescriptor, 3>(
        function,
        *get_t_3::<Input, Input, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_4_input_4<const N: i32>(
    tpl: *const TupleInputInput_2,
    function: *mut MoveArgumentsForBuiltinClosureTaggedIndex<N, Input, Input, Input>,
    p3: integer_sequence_3<usize>,
) {
    MoveArgumentsForBuiltinClosureTaggedIndex::<N, Input, Input, Input>::call::<StoreWithVectorDescriptor, 0>(
        function,
        get_t_0_8::<Input, Input, Input, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureTaggedIndex::<N, Input, Input, Input>::call::<StoreWithVectorDescriptor, 1>(
        function,
        get_t_1_7::<Input, Input, Input, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureTaggedIndex::<N, Input, Input, Input>::call::<StoreWithVectorDescriptor, 2>(
        function,
        get_t_2_8::<Input, Input, Input, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureTaggedIndex::<N, Input, Input, Input>::call_2::<
        TaggedTaggedIndex,
        StoreWithVectorDescriptor,
        3,
    >(
        function,
        *get_t_3_tuple_2::<Input, Input, Input, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureTaggedIndex::<N, Input, Input, Input>::call_handle::<
        FeedbackVector,
        StoreWithVectorDescriptor,
        4,
    >(
        function,
        *get_t_4::<Input, Input, Input, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_4_input_5(
    tpl: *const TupleInputInput_3,
    function: *mut MoveArgumentsForBuiltinClosureDefineKeyedOwnIC,
    p3: integer_sequence_3<usize>,
) {
    MoveArgumentsForBuiltinClosureDefineKeyedOwnIC::call_input::<0>(
        function,
        get_t_0_8::<Input, Input, Input, Input, TaggedTaggedIndex>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureDefineKeyedOwnIC::call_input::<1>(
        function,
        get_t_1_7::<Input, Input, Input, Input, TaggedTaggedIndex>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureDefineKeyedOwnIC::call_input::<2>(
        function,
        get_t_2_8::<Input, Input, Input, Input, TaggedTaggedIndex>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureDefineKeyedOwnIC::call_input::<3>(
        function,
        get_t_3_tuple_2::<Input, Input, Input, Input, TaggedTaggedIndex>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureDefineKeyedOwnIC::call_define_keyed_own_ic(
        function,
        *get_t_4::<Input, Input, Input, Input, TaggedTaggedIndex>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_input_6(
    tpl: *const TupleInputInput_4,
    function: *mut MoveArgumentsForBuiltinClosureStringFastLocaleCompare,
    p3: IntegerSequence0_2<usize>,
) {
    MoveArgumentsForBuiltinClosureStringFastLocaleCompare::call_input::<StringFastLocaleCompareDescriptor, 0>(
        function,
        get_t_0_tuple::<Input, Input, Input, Input>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureStringFastLocaleCompare::call_input::<StringFastLocaleCompareDescriptor, 1>(
        function,
        get_t_1_tuple::<Input, Input, Input, Input>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureStringFastLocaleCompare::call_input::<StringFastLocaleCompareDescriptor, 2>(
        function,
        get_t_2_tuple::<Input, Input, Input, Input>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureStringFastLocaleCompare::call_input::<StringFastLocaleCompareDescriptor, 3>(
        function,
        get_t_3::<Input, Input, Input, Input>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_move_arguments_for_builtin_closure_input_5(
    tpl: *const TupleInputInput_5,
    function: *mut MoveArgumentsForBuiltinClosureStringIndexOf,
    p3: integer_sequence_2<usize>,
) {
    MoveArgumentsForBuiltinClosureStringIndexOf::call::<StringIndexOfDescriptor, 0>(
        function,
        get_t_0_2::<Input, Input, Input>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureStringIndexOf::call::<StringIndexOfDescriptor, 1>(
        function,
        get_t_1::<Input, Input, Input>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureStringIndexOf::call::<StringIndexOfDescriptor, 2>(
        function,
        get_t_2_2::<Input, Input, Input>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_usize_input_4<const N: i32, T: Copy>(
    tpl: *const tuple_2<Input, Input>,
    function: *mut MoveArgumentsForBuiltinClosure_2<N, Handle<NativeContext>, Input, Input>,
    p3: IntegerSequence0<usize>,
) {
    MoveArgumentsForBuiltinClosure_2::<N, Handle<NativeContext>, Input, Input>::call::<T, 0>(
        function,
        get_t_0_tuple_2::<Input, Input>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosure_2::<N, Handle<NativeContext>, Input, Input>::call::<T, 1>(
        function,
        get_t_1_tuple_2::<Input, Input>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

pub trait TupleForEachWithIndexImpl_3<const N: i32, T, Function, U>: Sized {
    unsafe fn tuple_for_each_with_index_impl(
        tpl: *const tuple_2<Input, Input>,
        function: Function,
        p3: IntegerSequence0<usize>,
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_usize_input_3(
    tpl: *const tuple_2<Input, Input>,
    function: *mut MoveArgumentsForBuiltinClosureCallWithArrayLike,
    p3: IntegerSequence0<usize>,
) {
    MoveArgumentsForBuiltinClosureCallWithArrayLike::call_input::<CallWithArrayLikeDescriptor, 0>(
        function,
        get_t_0_tuple_2::<Input, Input>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureCallWithArrayLike::call_input::<CallWithArrayLikeDescriptor, 1>(
        function,
        get_t_1_tuple_2::<Input, Input>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_input<T: Copy, U: Copy>(
    tpl: *const tuple<Input>,
    function: *mut T,
    p3: IntegerSequenceUsize,
) where
    T: Call_6<U>,
{
    <T as Call_6<U>>::call(function, get_t::<Input>(tpl), rt::zeroed!(integral_constant<usize>));
}

impl TupleForEachWithIndexImpl<MoveArgumentsForBuiltinClosureForInNext, *mut MoveArgumentsForBuiltinClosureForInNext>
    for *const TupleInputInput
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index_impl(
        tpl: Self,
        function: *mut MoveArgumentsForBuiltinClosureForInNext,
        p3: integer_sequence_3<usize>,
    ) {
        tuple_for_each_with_index_impl_4_i32(tpl, function, p3)
    }
}

impl
    TupleForEachWithIndexImpl_2<
        MoveArgumentsForBuiltinClosureStoreGlobalIC,
        *mut MoveArgumentsForBuiltinClosureStoreGlobalIC,
        (),
    > for *const TupleInputName
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index_impl(
        tpl: Self,
        function: *mut MoveArgumentsForBuiltinClosureStoreGlobalIC,
        p3: IntegerSequence0_2<usize>,
    ) {
        tuple_for_each_with_index_impl_name(tpl, function, p3)
    }
}

impl
    TupleForEachWithIndexImpl_2<
        MoveArgumentsForBuiltinClosureGetTemplateObject,
        *mut MoveArgumentsForBuiltinClosureGetTemplateObject,
        (),
    > for *const TupleInputSharedFunctionInfo
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index_impl(
        tpl: Self,
        function: *mut MoveArgumentsForBuiltinClosureGetTemplateObject,
        p3: IntegerSequence0_2<usize>,
    ) {
        tuple_for_each_with_index_impl_shared_function_info(tpl, function, p3)
    }
}

impl
    TupleForEachWithIndexImpl<
        MoveArgumentsForBuiltinClosureLoadSuperICRegister,
        *mut MoveArgumentsForBuiltinClosureLoadSuperICRegister,
    > for *const TupleRegisterTaggedIndex
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index_impl(
        tpl: Self,
        function: *mut MoveArgumentsForBuiltinClosureLoadSuperICRegister,
        p3: integer_sequence_3<usize>,
    ) {
        tuple_for_each_with_index_impl_4_register(tpl, function, p3)
    }
}

impl<const N: i32>
    TupleForEachWithIndexImpl<
        MoveArgumentsForBuiltinClosureTaggedIndex<N, Input, Handle<Name>, Input>,
        *mut MoveArgumentsForBuiltinClosureTaggedIndex<N, Input, Handle<Name>, Input>,
    > for *const TupleNameHandleInputInput
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index_impl(
        tpl: Self,
        function: *mut MoveArgumentsForBuiltinClosureTaggedIndex<N, Input, Handle<Name>, Input>,
        p3: integer_sequence_3<usize>,
    ) {
        tuple_for_each_with_index_impl_4_input::<N>(tpl, function, p3)
    }
}

impl<T: Copy, U: Copy> TupleForEachWithIndexImpl_2<T, *mut T, U> for *const TupleInputI32_2
where
    T: Call_5<U, 0> + Call_5<U, 1> + Call_4<i32, *const i32, U, 2> + Call_4<i32, *const i32, U, 3>,
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index_impl(tpl: Self, function: *mut T, p3: IntegerSequence0_2<usize>) {
        tuple_for_each_with_index_impl_input_4::<T, U>(tpl, function, p3)
    }
}

impl<const N: i32, U: Copy, V: Copy, T: Copy, W: Copy>
    TupleForEachWithIndexImpl_2<
        MoveArgumentsForBuiltinClosure<N, U, Input, Input, i32, V>,
        *mut MoveArgumentsForBuiltinClosure<N, U, Input, Input, i32, V>,
        W,
    > for *const tuple_4<Input, Input, i32, Handle<T>>
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index_impl(
        tpl: Self,
        function: *mut MoveArgumentsForBuiltinClosure<N, U, Input, Input, i32, V>,
        p3: IntegerSequence0_2<usize>,
    ) {
        tuple_for_each_with_index_impl::<T, N, U, V, W>(tpl, function, p3)
    }
}

impl
    TupleForEachWithIndexImpl<
        MoveArgumentsForBuiltinClosureConstructWithSpreadWithFeedback,
        *mut MoveArgumentsForBuiltinClosureConstructWithSpreadWithFeedback,
    > for *const TupleInputI32_3
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index_impl(
        tpl: Self,
        function: *mut MoveArgumentsForBuiltinClosureConstructWithSpreadWithFeedback,
        p3: integer_sequence_3<usize>,
    ) {
        tuple_for_each_with_index_impl_4_input_2(tpl, function, p3)
    }
}

impl
    TupleForEachWithIndexImpl<
        MoveArgumentsForBuiltinClosureLoadSuperICInput,
        *mut MoveArgumentsForBuiltinClosureLoadSuperICInput,
    > for *const TupleInputName_2
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index_impl(
        tpl: Self,
        function: *mut MoveArgumentsForBuiltinClosureLoadSuperICInput,
        p3: integer_sequence_3<usize>,
    ) {
        tuple_for_each_with_index_impl_4_input_3(tpl, function, p3)
    }
}

impl
    TupleForEachWithIndexImpl_2<
        MoveArgumentsForBuiltinClosureKeyedLoadIC,
        *mut MoveArgumentsForBuiltinClosureKeyedLoadIC,
        (),
    > for *const TupleInputTaggedIndex
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index_impl(
        tpl: Self,
        function: *mut MoveArgumentsForBuiltinClosureKeyedLoadIC,
        p3: IntegerSequence0_2<usize>,
    ) {
        tuple_for_each_with_index_impl_input_5(tpl, function, p3)
    }
}

impl<const N: i32>
    TupleForEachWithIndexImpl<
        MoveArgumentsForBuiltinClosureTaggedIndex<N, Input, Input, Input>,
        *mut MoveArgumentsForBuiltinClosureTaggedIndex<N, Input, Input, Input>,
    > for *const TupleInputInput_2
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index_impl(
        tpl: Self,
        function: *mut MoveArgumentsForBuiltinClosureTaggedIndex<N, Input, Input, Input>,
        p3: integer_sequence_3<usize>,
    ) {
        tuple_for_each_with_index_impl_4_input_4::<N>(tpl, function, p3)
    }
}

impl
    TupleForEachWithIndexImpl<
        MoveArgumentsForBuiltinClosureDefineKeyedOwnIC,
        *mut MoveArgumentsForBuiltinClosureDefineKeyedOwnIC,
    > for *const TupleInputInput_3
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index_impl(
        tpl: Self,
        function: *mut MoveArgumentsForBuiltinClosureDefineKeyedOwnIC,
        p3: integer_sequence_3<usize>,
    ) {
        tuple_for_each_with_index_impl_4_input_5(tpl, function, p3)
    }
}

impl<const N: i32, T: Copy>
    TupleForEachWithIndexImpl_3<
        N,
        Handle<NativeContext>,
        *mut MoveArgumentsForBuiltinClosure_2<N, Handle<NativeContext>, Input, Input>,
        T,
    > for *const tuple_2<Input, Input>
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index_impl(
        tpl: Self,
        function: *mut MoveArgumentsForBuiltinClosure_2<N, Handle<NativeContext>, Input, Input>,
        p3: IntegerSequence0<usize>,
    ) {
        tuple_for_each_with_index_impl_usize_input_4::<N, T>(tpl, function, p3)
    }
}

impl TupleForEachWithIndexImpl_3<37, Input, *mut MoveArgumentsForBuiltinClosureCallWithArrayLike, ()>
    for *const tuple_2<Input, Input>
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index_impl(
        tpl: Self,
        function: *mut MoveArgumentsForBuiltinClosureCallWithArrayLike,
        p3: IntegerSequence0<usize>,
    ) {
        tuple_for_each_with_index_impl_usize_input_3(tpl, function, p3)
    }
}

/// Get the first N elements from a tuple.
#[inline]
pub unsafe fn tuple_head<T: Copy, U: Copy>(tpl: *mut T) -> tuple<U>
where
    *const T: TupleSliceImpl<U, 0>,
{
    <*const T as TupleSliceImpl<U, 0>>::tuple_slice_impl(tpl, rt::zeroed!(IntegerSequenceUsize))
}

pub trait TupleHead<T, const N: usize>: Sized {
    unsafe fn tuple_head(tpl: Self) -> T;
}

#[inline]
pub unsafe fn tuple_head_2<T: Copy, U: Copy>(tpl: *mut tuple_2<T, U>) -> tuple_2<T, U> {
    tuple_slice_impl_0_1::<T, U>(tpl, rt::zeroed!(IntegerSequence0<usize>))
}

#[inline]
pub unsafe fn tuple_head_3_tuple_ref<T: Copy, U: Copy, V: Copy>(tpl: *mut tuple_3<T, U, V>) -> tuple_3<T, U, V> {
    tuple_slice_impl_usize_0::<T, U, V>(tpl, rt::zeroed!(integer_sequence_2<usize>))
}

#[inline]
pub unsafe fn tuple_head_3_input(tpl: *mut TupleI32InputI32) -> TupleI32Input {
    tuple_slice_impl::<Input, i32, Input, transform_view<CallWithSpreadArgsNoSpreadClosure>, Input, i32, 0, 1, 2>(
        tpl,
        rt::zeroed!(integer_sequence_2<usize>),
    )
}

#[inline]
pub unsafe fn tuple_head_4<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(tpl: *mut T) -> tuple_4<U, V, W, X>
where
    *const T: TupleSliceImpl_5<U, V, W, X>,
{
    <*const T as TupleSliceImpl_5<U, V, W, X>>::tuple_slice_impl(tpl, rt::zeroed!(IntegerSequence0_2<usize>))
}

#[inline]
pub unsafe fn tuple_head_5<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(tpl: *mut T) -> tuple_6<U, V, W, X, Y>
where
    *const T: TupleSliceImpl_4<U, V, W, X, Y>,
{
    <*const T as TupleSliceImpl_4<U, V, W, X, Y>>::tuple_slice_impl(tpl, rt::zeroed!(integer_sequence_3<usize>))
}

impl<U: Copy, T: Copy> TupleHead<tuple<U>, 1> for *mut T
where
    *const T: TupleSliceImpl<U, 0>,
{
    #[inline(always)]
    unsafe fn tuple_head(tpl: Self) -> tuple<U> { tuple_head::<T, U>(tpl) }
}

impl<T: Copy, U: Copy> TupleHead<tuple_2<T, U>, 2> for *mut tuple_2<T, U> {
    #[inline(always)]
    unsafe fn tuple_head(tpl: Self) -> tuple_2<T, U> { tuple_head_2::<T, U>(tpl) }
}

impl<T: Copy, U: Copy, V: Copy> TupleHead<tuple_3<T, U, V>, 3> for *mut tuple_3<T, U, V> {
    #[inline(always)]
    unsafe fn tuple_head(tpl: Self) -> tuple_3<T, U, V> { tuple_head_3_tuple_ref::<T, U, V>(tpl) }
}

/// Drop the first N elements from a tuple.
#[inline]
pub unsafe fn tuple_drop<T: Copy, U: Copy, const N: usize>(tpl: *mut T) -> tuple<U>
where
    *const T: TupleSliceImpl<U, N>,
{
    <*const T as TupleSliceImpl<U, N>>::tuple_slice_impl(tpl, rt::zeroed!(IntegerSequenceUsize))
}

#[inline]
pub unsafe fn tuple_drop_tuple_ref_0<T: Copy, U: Copy, V: Copy>(
    tpl: *mut tuple_3<*mut T, *mut U, *mut V>,
) -> tuple_3<T, U, V> {
    tuple_slice_impl_usize_0_2::<T, U, V>(tpl, rt::zeroed!(integer_sequence_2<usize>))
}

pub trait TupleDrop<T, const N: usize>: Sized {
    unsafe fn tuple_drop(tpl: Self) -> T;
}

#[inline]
pub unsafe fn tuple_drop_tuple_ref<T: Copy, U: Copy, V: Copy, const N: usize>(tpl: *mut T) -> tuple_2<U, V>
where
    *const T: TupleSliceImpl_2<U, V, N>,
{
    <*const T as TupleSliceImpl_2<U, V, N>>::tuple_slice_impl(tpl, rt::zeroed!(IntegerSequence0<usize>))
}

#[inline]
pub unsafe fn tuple_drop_tuple_ref_0_2<T: Copy>(tpl: *mut tuple<*mut T>) -> tuple<T> {
    tuple_slice_impl_0_tuple_2::<T>(tpl, rt::zeroed!(IntegerSequenceUsize))
}

#[inline]
pub unsafe fn tuple_drop_bool(tpl: *mut TupleObjectVWord32) -> TupleWord32VObject {
    tuple_slice_impl::<bool, V<Object>, V<WordWithBits<32>>, V<WordWithBits<32>>, V<Object>, V<WordWithBits<32>>, 1, 2, 3>(
        tpl,
        rt::zeroed!(integer_sequence_2<usize>),
    )
}

#[inline]
pub unsafe fn tuple_drop_move_tuple_ref<T: Copy, U: Copy, V: Copy, W: Copy>(
    tpl: *mut tuple_4<*mut T, *mut U, *mut V, *mut W>,
) -> tuple_3<U, V, W> {
    tuple_slice_impl_usize_1::<T, U, V, W>(tpl, rt::zeroed!(integer_sequence_2<usize>))
}

#[inline]
pub unsafe fn tuple_drop_move_tuple_ref_2<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
    tpl: *mut tuple_6<*mut T, *mut U, *mut V, *mut W, X>,
) -> tuple_4<U, V, W, Y>
where
    *const tuple_6<*mut T, *mut U, *mut V, *mut W, X>: TupleSliceImpl_3<U, V, W, Y>,
{
    <*const tuple_6<*mut T, *mut U, *mut V, *mut W, X> as TupleSliceImpl_3<U, V, W, Y>>::tuple_slice_impl(
        tpl,
        rt::zeroed!(IntegerSequence0_2<usize>),
    )
}

#[inline]
pub unsafe fn tuple_drop_move_tuple_ref_3<T: Copy, U: Copy>(tpl: *mut tuple_2<*mut T, *mut U>) -> tuple<U> {
    tuple_slice_impl_1_move_tuple::<T, U>(tpl, rt::zeroed!(IntegerSequenceUsize))
}

#[inline]
pub unsafe fn tuple_drop_input<T: Copy, U: Copy, V: Copy, W: Copy>(
    tpl: *mut tuple_10<
        *mut Input,
        *mut T,
        *mut Input,
        *mut U,
        *mut U,
        *mut V,
        *mut W,
        TupleImpl0<*mut Input, *mut T, *mut Input, *mut U, *mut U, *mut V, *mut W>,
    >,
) -> tuple_9<T, Input, U, U, V, W, TupleImpl1_2<T, Input, U, U, V, W>> {
    tuple_slice_impl_4_5_input::<T, U, V, W>(tpl, rt::zeroed!(IntegerSequenceUsize1))
}

#[inline]
pub unsafe fn tuple_drop_input_2<T: Copy, U: Copy, V: Copy>(
    tpl: *mut tuple_9<
        *mut Input,
        *mut T,
        *mut U,
        *mut V,
        *mut TaggedTaggedIndex,
        *mut Handle<FeedbackVector>,
        TupleImpl1_2<*mut Input, *mut T, *mut U, *mut V, *mut TaggedTaggedIndex, *mut Handle<FeedbackVector>>,
    >,
) -> tuple_6<T, U, V, TaggedTaggedIndex, Handle<FeedbackVector>> {
    tuple_slice_impl_4_input_move_tuple::<T, U, V>(tpl, rt::zeroed!(integer_sequence_3<usize>))
}

#[inline]
pub unsafe fn tuple_drop_input_3(tpl: *mut TupleInputMoveI32Input) -> TupleInputFeedbackVectorHandle {
    tuple_slice_impl_4_5_6(tpl, rt::zeroed!(IntegerSequence0_2_2<usize>))
}

impl<T: Copy, U: Copy, V: Copy> TupleDrop<tuple_3<T, U, V>, 0> for *mut tuple_3<*mut T, *mut U, *mut V> {
    #[inline(always)]
    unsafe fn tuple_drop(tpl: Self) -> tuple_3<T, U, V> { tuple_drop_tuple_ref_0::<T, U, V>(tpl) }
}

impl<U: Copy, V: Copy, const N: usize, T: Copy> TupleDrop<tuple_2<U, V>, N> for *mut T
where
    *const T: TupleSliceImpl_2<U, V, N>,
{
    #[inline(always)]
    unsafe fn tuple_drop(tpl: Self) -> tuple_2<U, V> { tuple_drop_tuple_ref::<T, U, V, N>(tpl) }
}

impl<U: Copy, T: Copy> TupleDrop<tuple<U>, 1> for *mut tuple_2<*mut T, *mut U> {
    #[inline(always)]
    unsafe fn tuple_drop(tpl: Self) -> tuple<U> { tuple_drop_move_tuple_ref_3::<T, U>(tpl) }
}

/// Calls `function(v, i)` for each `v` in the tuple, with index `i`. The index
/// `i` is passed as an std::integral_constant<size_t>, rather than a raw size_t,
/// to allow it to be used
#[inline]
pub unsafe fn tuple_for_each_with_index_tuple_ref<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Function: Copy>(
    tpl: *mut tuple_6<T, U, V, W, X>,
    function: *mut Function,
) where
    *const tuple_6<T, U, V, W, X>: TupleForEachWithIndexImpl<Function, *mut Function>,
{
    <*const tuple_6<T, U, V, W, X> as TupleForEachWithIndexImpl<Function, *mut Function>>::tuple_for_each_with_index_impl(tpl, function, rt::zeroed!(integer_sequence_3<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index<
    T: Copy,
    U: Copy,
    V: Copy,
    Function: Copy,
    W: Copy,
    const N: usize,
    const M: usize,
>(
    tpl: *mut tuple_3<T, U, V>,
    function: *mut Function,
) where
    Function: Call<T, *const T, W, 0> + Call<U, *const U, W, N> + Call<V, *const V, W, M>,
{
    tuple_for_each_with_index_impl_move_arguments_for_builtin_closure_tuple::<T, U, V, Function, W, N, M>(
        tpl,
        function,
        rt::zeroed!(integer_sequence_2<usize>),
    );
}

pub trait TupleForEachWithIndex<Function, T>: Sized {
    unsafe fn tuple_for_each_with_index(tpl: Self, function: *mut Function);
}

#[inline]
pub unsafe fn tuple_for_each_with_index_feedback_vector<const N: i32, T: Copy>(
    tpl: *mut TupleTaggedIndexHeapObject,
    function: *mut MoveArgumentsForBuiltinClosure<
        N,
        Handle<NativeContext>,
        Handle<FeedbackVector>,
        TaggedTaggedIndex,
        Handle<HeapObject>,
        TaggedSmi,
    >,
) {
    tuple_for_each_with_index_impl_feedback_vector::<N, T>(tpl, function, rt::zeroed!(IntegerSequence0_2<usize>));
}

pub trait TupleForEachWithIndex_2<Function, T>: Sized {
    unsafe fn tuple_for_each_with_index(tpl: Self, function: *mut Function);
}

#[inline]
pub unsafe fn tuple_for_each_with_index_feedback_vector_2<T: Copy, const N: i32, U: Copy>(
    tpl: *mut tuple_4<Handle<FeedbackVector>, TaggedTaggedIndex, Handle<T>, TaggedSmi>,
    function: *mut MoveArgumentsForBuiltinClosure<
        N,
        Handle<NativeContext>,
        Handle<FeedbackVector>,
        TaggedTaggedIndex,
        Handle<T>,
        TaggedSmi,
    >,
) {
    tuple_for_each_with_index_impl_feedback_vector_2::<T, N, U>(tpl, function, rt::zeroed!(IntegerSequence0_2<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_tuple_ref_2<T: Copy, U: Copy, V: Copy, Function: Copy, W: Copy>(
    tpl: *mut tuple_4<T, Input, U, V>,
    function: *mut Function,
) where
    *const tuple_4<T, Input, U, V>: TupleForEachWithIndexImpl_2<Function, *mut Function, W>,
{
    <*const tuple_4<T, Input, U, V> as TupleForEachWithIndexImpl_2<Function, *mut Function, W>>::tuple_for_each_with_index_impl(tpl, function, rt::zeroed!(IntegerSequence0_2<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_tuple_ref_3<T: Copy, U: Copy, Function: Copy, V: Copy, const N: usize>(
    tpl: *mut tuple_2<T, U>,
    function: *mut Function,
) where
    Function: Call<T, *const T, V, 0> + Call<U, *const U, V, N>,
{
    tuple_for_each_with_index_impl_usize_tuple::<T, U, Function, V, N>(
        tpl,
        function,
        rt::zeroed!(IntegerSequence0<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_register(
    tpl: *mut TupleNameHandleRegister,
    function: *mut MoveArgumentsForBuiltinClosureLoadICRegister,
) {
    tuple_for_each_with_index_impl_register_2(tpl, function, rt::zeroed!(IntegerSequence0_2<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_tuple_ref_4<T: Copy, Function: Copy, U: Copy>(
    tpl: *mut tuple<T>,
    function: *mut Function,
) where
    Function: Call_3<T, *const T, U, 0>,
{
    tuple_for_each_with_index_impl_tuple::<T, Function, U>(tpl, function, rt::zeroed!(IntegerSequenceUsize));
}

pub trait TupleForEachWithIndex_3<Function, T>: Sized {
    unsafe fn tuple_for_each_with_index(tpl: Self, function: *mut Function);
}

#[inline]
pub unsafe fn tuple_for_each_with_index_register_2(
    tpl: *mut tuple<Register>,
    function: *mut MoveArgumentsForBuiltinClosureToNumber,
) {
    tuple_for_each_with_index_impl_register(tpl, function, rt::zeroed!(IntegerSequenceUsize));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_input<const N: i32>(
    tpl: *mut TupleI32I32Input,
    function: *mut MoveArgumentsForBuiltinClosure_3<N, Input, Input, i32, i32>,
) {
    tuple_for_each_with_index_impl_move_arguments_for_builtin_closure_input::<N>(
        tpl,
        function,
        rt::zeroed!(integer_sequence_2<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_input_2<
    T: Copy,
    U: Copy,
    Function: Copy,
    V: Copy,
    W: Copy,
    const N: usize,
    const M: usize,
>(
    tpl: *mut tuple_3<Input, T, U>,
    function: *mut Function,
) where
    Function: Call_2<V, 0> + Call<T, *const T, W, N> + Call<U, *const U, V, M>,
{
    tuple_for_each_with_index_impl_move_arguments_for_builtin_closure_input_2::<T, U, Function, V, W, N, M>(
        tpl,
        function,
        rt::zeroed!(integer_sequence_2<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_input_3(
    tpl: *mut TupleI32Input,
    function: *mut MoveArgumentsForBuiltinClosureCallWithSpread,
) {
    tuple_for_each_with_index_impl_move_arguments_for_builtin_closure_input_3(
        tpl,
        function,
        rt::zeroed!(integer_sequence_2<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_input_4<const N: i32>(
    tpl: *mut tuple_2<Input, u32>,
    function: *mut MoveArgumentsForBuiltinClosure_2<N, Input, Input, *mut u32>,
) {
    tuple_for_each_with_index_impl_usize_input::<N>(tpl, function, rt::zeroed!(IntegerSequence0<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_input_5(
    tpl: *mut TupleNameHandleInputTaggedIndex,
    function: *mut MoveArgumentsForBuiltinClosureLoadICInput,
) {
    tuple_for_each_with_index_impl_input_2(tpl, function, rt::zeroed!(IntegerSequence0_2<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_input_6(
    tpl: *mut tuple_2<Input, TaggedSmi>,
    function: *mut MoveArgumentsForBuiltinClosureCheckMaglevType,
) {
    tuple_for_each_with_index_impl_usize_input_2(tpl, function, rt::zeroed!(IntegerSequence0<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_input_7(
    tpl: *mut TupleTaggedIndexTaggedIndex,
    function: *mut MoveArgumentsForBuiltinClosureGetIteratorWithFeedback,
) {
    tuple_for_each_with_index_impl_input_3(tpl, function, rt::zeroed!(IntegerSequence0_2<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_input_8<T: Copy, Function: Copy, U: Copy, V: Copy, const N: usize>(
    tpl: *mut tuple_3<Input, Input, T>,
    function: *mut Function,
) where
    Function: Call_2<U, 0> + Call_2<U, 1> + Call<T, *const T, V, N>,
{
    tuple_for_each_with_index_impl_move_arguments_for_builtin_closure_input_4::<T, Function, U, V, N>(
        tpl,
        function,
        rt::zeroed!(integer_sequence_2<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_input_9(
    tpl: *mut TupleInputInput_4,
    function: *mut MoveArgumentsForBuiltinClosureStringFastLocaleCompare,
) {
    tuple_for_each_with_index_impl_input_6(tpl, function, rt::zeroed!(IntegerSequence0_2<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_input_10(
    tpl: *mut TupleInputInput_5,
    function: *mut MoveArgumentsForBuiltinClosureStringIndexOf,
) {
    tuple_for_each_with_index_impl_move_arguments_for_builtin_closure_input_5(
        tpl,
        function,
        rt::zeroed!(integer_sequence_2<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_input_11<const N: i32, T: Copy, U: Copy>(
    tpl: *mut tuple_2<Input, Input>,
    function: *mut MoveArgumentsForBuiltinClosure_2<N, T, Input, Input>,
) where
    *const tuple_2<Input, Input>:
        TupleForEachWithIndexImpl_3<N, T, *mut MoveArgumentsForBuiltinClosure_2<N, T, Input, Input>, U>,
{
    <*const tuple_2<Input, Input> as TupleForEachWithIndexImpl_3<
        N,
        T,
        *mut MoveArgumentsForBuiltinClosure_2<N, T, Input, Input>,
        U,
    >>::tuple_for_each_with_index_impl(tpl, function, rt::zeroed!(IntegerSequence0<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_input_12<Function: Copy, T: Copy>(
    tpl: *mut tuple<Input>,
    function: *mut Function,
) where
    Function: Call_6<T>,
{
    tuple_for_each_with_index_impl_input::<Function, T>(tpl, function, rt::zeroed!(IntegerSequenceUsize));
}

impl<const N: i32>
    TupleForEachWithIndex<
        MoveArgumentsForBuiltinClosure_3<
            N,
            Handle<NativeContext>,
            *mut ExternalReference,
            i32,
            Handle<FunctionTemplateInfo>,
        >,
        (),
    > for *mut TupleI32FunctionTemplateInfo
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index(
        tpl: Self,
        function: *mut MoveArgumentsForBuiltinClosure_3<
            N,
            Handle<NativeContext>,
            *mut ExternalReference,
            i32,
            Handle<FunctionTemplateInfo>,
        >,
    ) {
        tuple_for_each_with_index::<
            ExternalReference,
            i32,
            Handle<FunctionTemplateInfo>,
            MoveArgumentsForBuiltinClosure_3<
                N,
                Handle<NativeContext>,
                *mut ExternalReference,
                i32,
                Handle<FunctionTemplateInfo>,
            >,
            (),
            0,
            0,
        >(tpl, function)
    }
}

impl<const N: i32>
    TupleForEachWithIndex<
        MoveArgumentsForBuiltinClosure_3<N, Input, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>,
        (),
    > for *mut TupleTaggedIndexFeedbackVectorName
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index(
        tpl: Self,
        function: *mut MoveArgumentsForBuiltinClosure_3<
            N,
            Input,
            Handle<Name>,
            TaggedTaggedIndex,
            Handle<FeedbackVector>,
        >,
    ) {
        tuple_for_each_with_index::<
            Handle<Name>,
            TaggedTaggedIndex,
            Handle<FeedbackVector>,
            MoveArgumentsForBuiltinClosure_3<N, Input, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>,
            (),
            0,
            2,
        >(tpl, function)
    }
}

impl<const N: i32, T: Copy> TupleForEachWithIndex<MoveArgumentsForBuiltinClosure_2<N, Register, i32, *mut Register>, T>
    for *mut TupleI32Register
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index(
        tpl: Self,
        function: *mut MoveArgumentsForBuiltinClosure_2<N, Register, i32, *mut Register>,
    ) {
        tuple_for_each_with_index::<
            Register,
            i32,
            Register,
            MoveArgumentsForBuiltinClosure_2<N, Register, i32, *mut Register>,
            T,
            1,
            2,
        >(tpl, function)
    }
}

impl<const N: i32, T: Copy, U: Copy, V: Copy>
    TupleForEachWithIndex<MoveArgumentsForBuiltinClosure_2<N, *mut Register, *mut Register, T>, V>
    for *mut tuple_3<Register, Register, U>
where
    MoveArgumentsForBuiltinClosure_2<N, *mut Register, *mut Register, T>: Call<U, *const U, V, 2>,
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index(
        tpl: Self,
        function: *mut MoveArgumentsForBuiltinClosure_2<N, *mut Register, *mut Register, T>,
    ) {
        tuple_for_each_with_index::<
            Register,
            Register,
            U,
            MoveArgumentsForBuiltinClosure_2<N, *mut Register, *mut Register, T>,
            V,
            1,
            2,
        >(tpl, function)
    }
}

impl<const N: i32, T: Copy>
    TupleForEachWithIndex_2<
        MoveArgumentsForBuiltinClosure<
            N,
            Handle<NativeContext>,
            Handle<FeedbackVector>,
            TaggedTaggedIndex,
            Handle<HeapObject>,
            TaggedSmi,
        >,
        T,
    > for *mut TupleTaggedIndexHeapObject
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index(
        tpl: Self,
        function: *mut MoveArgumentsForBuiltinClosure<
            N,
            Handle<NativeContext>,
            Handle<FeedbackVector>,
            TaggedTaggedIndex,
            Handle<HeapObject>,
            TaggedSmi,
        >,
    ) {
        tuple_for_each_with_index_feedback_vector::<N, T>(tpl, function)
    }
}

impl<const N: i32, T: Copy>
    TupleForEachWithIndex_2<
        MoveArgumentsForBuiltinClosure<
            N,
            Handle<NativeContext>,
            Handle<FeedbackVector>,
            TaggedTaggedIndex,
            Handle<ObjectBoilerplateDescription>,
            TaggedSmi,
        >,
        T,
    > for *mut TupleTaggedIndexObjectBoilerplateDescription
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index(
        tpl: Self,
        function: *mut MoveArgumentsForBuiltinClosure<
            N,
            Handle<NativeContext>,
            Handle<FeedbackVector>,
            TaggedTaggedIndex,
            Handle<ObjectBoilerplateDescription>,
            TaggedSmi,
        >,
    ) {
        tuple_for_each_with_index_feedback_vector_2::<ObjectBoilerplateDescription, N, T>(tpl, function)
    }
}

impl TupleForEachWithIndex_2<MoveArgumentsForBuiltinClosureCreateRegExpLiteral, ()> for *mut TupleTaggedIndexString {
    #[inline(always)]
    unsafe fn tuple_for_each_with_index(tpl: Self, function: *mut MoveArgumentsForBuiltinClosureCreateRegExpLiteral) {
        tuple_for_each_with_index_feedback_vector_2::<String, 1069, CreateRegExpLiteralDescriptor>(tpl, function)
    }
}

impl<const N: i32, T: Copy>
    TupleForEachWithIndex_2<
        MoveArgumentsForBuiltinClosure<N, Input, T, Input, TaggedTaggedIndex, Handle<FeedbackVector>>,
        (),
    > for *mut tuple_4<T, Input, TaggedTaggedIndex, Handle<FeedbackVector>>
where
    *const tuple_4<T, Input, TaggedTaggedIndex, Handle<FeedbackVector>>: TupleForEachWithIndexImpl_2<
            MoveArgumentsForBuiltinClosure<N, Input, T, Input, TaggedTaggedIndex, Handle<FeedbackVector>>,
            *mut MoveArgumentsForBuiltinClosure<N, Input, T, Input, TaggedTaggedIndex, Handle<FeedbackVector>>,
            (),
        >,
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index(
        tpl: Self,
        function: *mut MoveArgumentsForBuiltinClosure<N, Input, T, Input, TaggedTaggedIndex, Handle<FeedbackVector>>,
    ) {
        tuple_for_each_with_index_tuple_ref_2::<
            T,
            TaggedTaggedIndex,
            Handle<FeedbackVector>,
            MoveArgumentsForBuiltinClosure<N, Input, T, Input, TaggedTaggedIndex, Handle<FeedbackVector>>,
            (),
        >(tpl, function)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> TupleForEachWithIndex_2<T, W> for *mut tuple_4<U, Input, i32, V>
where
    *const tuple_4<U, Input, i32, V>: TupleForEachWithIndexImpl_2<T, *mut T, W>,
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index(tpl: Self, function: *mut T) {
        tuple_for_each_with_index_tuple_ref_2::<U, i32, V, T, W>(tpl, function)
    }
}

impl<const N: i32, T: Copy> TupleForEachWithIndex<MoveArgumentsForBuiltinClosure_2<N, Input, Handle<ScopeInfo>, u32>, T>
    for *mut TupleU32ScopeInfo
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index(
        tpl: Self,
        function: *mut MoveArgumentsForBuiltinClosure_2<N, Input, Handle<ScopeInfo>, u32>,
    ) {
        tuple_for_each_with_index_tuple_ref_3::<
            Handle<ScopeInfo>,
            u32,
            MoveArgumentsForBuiltinClosure_2<N, Input, Handle<ScopeInfo>, u32>,
            T,
            0,
        >(tpl, function)
    }
}

impl TupleForEachWithIndex<MoveArgumentsForBuiltinClosureFastNewClosure, ()> for *mut TupleFeedbackCell {
    #[inline(always)]
    unsafe fn tuple_for_each_with_index(tpl: Self, function: *mut MoveArgumentsForBuiltinClosureFastNewClosure) {
        tuple_for_each_with_index_tuple_ref_3::<
            Handle<SharedFunctionInfo>,
            Handle<FeedbackCell>,
            MoveArgumentsForBuiltinClosureFastNewClosure,
            FastNewClosureDescriptor,
            1,
        >(tpl, function)
    }
}

impl<const N: i32> TupleForEachWithIndex<MoveArgumentsForBuiltinClosure_4<N, *mut Register, *mut Register>, ()>
    for *mut tuple_2<Register, Register>
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index(
        tpl: Self,
        function: *mut MoveArgumentsForBuiltinClosure_4<N, *mut Register, *mut Register>,
    ) {
        tuple_for_each_with_index_tuple_ref_3::<
            Register,
            Register,
            MoveArgumentsForBuiltinClosure_4<N, *mut Register, *mut Register>,
            (),
            1,
        >(tpl, function)
    }
}

impl TupleForEachWithIndex_2<MoveArgumentsForBuiltinClosureLoadICRegister, ()> for *mut TupleNameHandleRegister {
    #[inline(always)]
    unsafe fn tuple_for_each_with_index(tpl: Self, function: *mut MoveArgumentsForBuiltinClosureLoadICRegister) {
        tuple_for_each_with_index_register(tpl, function)
    }
}

impl TupleForEachWithIndex_3<MoveArgumentsForBuiltinClosure_5<135, *mut Register>, ()> for *mut tuple<Register> {
    #[inline(always)]
    unsafe fn tuple_for_each_with_index(
        tpl: Self,
        function: *mut MoveArgumentsForBuiltinClosure_5<135, *mut Register>,
    ) {
        tuple_for_each_with_index_tuple_ref_4::<Register, MoveArgumentsForBuiltinClosure_5<135, *mut Register>, ()>(
            tpl, function,
        )
    }
}

impl TupleForEachWithIndex_3<MoveArgumentsForBuiltinClosureToNumeric, ()> for *mut tuple<Register> {
    #[inline(always)]
    unsafe fn tuple_for_each_with_index(tpl: Self, function: *mut MoveArgumentsForBuiltinClosureToNumeric) {
        tuple_for_each_with_index_tuple_ref_4::<Register, MoveArgumentsForBuiltinClosureToNumeric, ToNumericDescriptor>(
            tpl, function,
        )
    }
}

impl TupleForEachWithIndex_3<MoveArgumentsForBuiltinClosure_5<134, *mut XMMRegister>, ()> for *mut tuple<XMMRegister> {
    #[inline(always)]
    unsafe fn tuple_for_each_with_index(
        tpl: Self,
        function: *mut MoveArgumentsForBuiltinClosure_5<134, *mut XMMRegister>,
    ) {
        tuple_for_each_with_index_tuple_ref_4::<XMMRegister, MoveArgumentsForBuiltinClosure_5<134, *mut XMMRegister>, ()>(
            tpl, function,
        )
    }
}

impl TupleForEachWithIndex_3<MoveArgumentsForBuiltinClosureToNumber, ()> for *mut tuple<Register> {
    #[inline(always)]
    unsafe fn tuple_for_each_with_index(tpl: Self, function: *mut MoveArgumentsForBuiltinClosureToNumber) {
        tuple_for_each_with_index_register_2(tpl, function)
    }
}

impl<const N: i32> TupleForEachWithIndex<MoveArgumentsForBuiltinClosure_3<N, Input, Input, i32, i32>, ()>
    for *mut TupleI32I32Input
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index(
        tpl: Self,
        function: *mut MoveArgumentsForBuiltinClosure_3<N, Input, Input, i32, i32>,
    ) {
        tuple_for_each_with_index_input::<N>(tpl, function)
    }
}

impl<const N: i32, T: Copy, U: Copy, V: Copy, W: Copy>
    TupleForEachWithIndex<MoveArgumentsForBuiltinClosure_3<N, T, Input, U, Handle<V>>, W>
    for *mut tuple_3<Input, U, Handle<V>>
where
    MoveArgumentsForBuiltinClosure_3<N, T, Input, U, Handle<V>>: Call<U, *const U, (), 0>,
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index(
        tpl: Self,
        function: *mut MoveArgumentsForBuiltinClosure_3<N, T, Input, U, Handle<V>>,
    ) {
        tuple_for_each_with_index_input_2::<
            U,
            Handle<V>,
            MoveArgumentsForBuiltinClosure_3<N, T, Input, U, Handle<V>>,
            W,
            (),
            0,
            0,
        >(tpl, function)
    }
}

impl TupleForEachWithIndex<MoveArgumentsForBuiltinClosureStringEqualInternalizedString, ()>
    for *mut TupleInternalizedStringHandle
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index(
        tpl: Self,
        function: *mut MoveArgumentsForBuiltinClosureStringEqualInternalizedString,
    ) {
        tuple_for_each_with_index_input_2::<
            Handle<InternalizedString>,
            Register,
            MoveArgumentsForBuiltinClosureStringEqualInternalizedString,
            StringEqualDescriptor,
            StringEqualDescriptor,
            1,
            2,
        >(tpl, function)
    }
}

impl<const N: i32> TupleForEachWithIndex<MoveArgumentsForBuiltinClosure_2<N, Input, Input, *mut u32>, ()>
    for *mut tuple_2<Input, u32>
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index(
        tpl: Self,
        function: *mut MoveArgumentsForBuiltinClosure_2<N, Input, Input, *mut u32>,
    ) {
        tuple_for_each_with_index_input_4::<N>(tpl, function)
    }
}

impl TupleForEachWithIndex_2<MoveArgumentsForBuiltinClosureLoadICInput, ()> for *mut TupleNameHandleInputTaggedIndex {
    #[inline(always)]
    unsafe fn tuple_for_each_with_index(tpl: Self, function: *mut MoveArgumentsForBuiltinClosureLoadICInput) {
        tuple_for_each_with_index_input_5(tpl, function)
    }
}

impl TupleForEachWithIndex_3<MoveArgumentsForBuiltinClosureCheckMaglevType, ()> for *mut tuple_2<Input, TaggedSmi> {
    #[inline(always)]
    unsafe fn tuple_for_each_with_index(tpl: Self, function: *mut MoveArgumentsForBuiltinClosureCheckMaglevType) {
        tuple_for_each_with_index_input_6(tpl, function)
    }
}

impl TupleForEachWithIndex_2<MoveArgumentsForBuiltinClosureGetIteratorWithFeedback, ()>
    for *mut TupleTaggedIndexTaggedIndex
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index(
        tpl: Self,
        function: *mut MoveArgumentsForBuiltinClosureGetIteratorWithFeedback,
    ) {
        tuple_for_each_with_index_input_7(tpl, function)
    }
}

impl TupleForEachWithIndex<MoveArgumentsForBuiltinClosureStringEqualInput, ()> for *mut TupleInputRegister {
    #[inline(always)]
    unsafe fn tuple_for_each_with_index(tpl: Self, function: *mut MoveArgumentsForBuiltinClosureStringEqualInput) {
        tuple_for_each_with_index_input_8::<
            Register,
            MoveArgumentsForBuiltinClosureStringEqualInput,
            StringEqualDescriptor,
            StringEqualDescriptor,
            2,
        >(tpl, function)
    }
}

impl TupleForEachWithIndex<MoveArgumentsForBuiltinClosureDeleteProperty, ()> for *mut TupleInputSmi {
    #[inline(always)]
    unsafe fn tuple_for_each_with_index(tpl: Self, function: *mut MoveArgumentsForBuiltinClosureDeleteProperty) {
        tuple_for_each_with_index_input_8::<
            TaggedSmi,
            MoveArgumentsForBuiltinClosureDeleteProperty,
            DeletePropertyDescriptor,
            (),
            0,
        >(tpl, function)
    }
}

impl TupleForEachWithIndex_2<MoveArgumentsForBuiltinClosureStringFastLocaleCompare, ()> for *mut TupleInputInput_4 {
    #[inline(always)]
    unsafe fn tuple_for_each_with_index(
        tpl: Self,
        function: *mut MoveArgumentsForBuiltinClosureStringFastLocaleCompare,
    ) {
        tuple_for_each_with_index_input_9(tpl, function)
    }
}

impl TupleForEachWithIndex<MoveArgumentsForBuiltinClosureStringIndexOf, ()> for *mut TupleInputInput_5 {
    #[inline(always)]
    unsafe fn tuple_for_each_with_index(tpl: Self, function: *mut MoveArgumentsForBuiltinClosureStringIndexOf) {
        tuple_for_each_with_index_input_10(tpl, function)
    }
}

impl<const N: i32, T: Copy>
    TupleForEachWithIndex<MoveArgumentsForBuiltinClosure_2<N, Handle<NativeContext>, Input, Input>, T>
    for *mut tuple_2<Input, Input>
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index(
        tpl: Self,
        function: *mut MoveArgumentsForBuiltinClosure_2<N, Handle<NativeContext>, Input, Input>,
    ) {
        tuple_for_each_with_index_input_11::<N, Handle<NativeContext>, T>(tpl, function)
    }
}

impl TupleForEachWithIndex<MoveArgumentsForBuiltinClosureCallWithArrayLike, ()> for *mut tuple_2<Input, Input> {
    #[inline(always)]
    unsafe fn tuple_for_each_with_index(tpl: Self, function: *mut MoveArgumentsForBuiltinClosureCallWithArrayLike) {
        tuple_for_each_with_index_input_11::<37, Input, ()>(tpl, function)
    }
}

impl<Function: Copy, T: Copy> TupleForEachWithIndex_3<Function, T> for *mut tuple<Input>
where
    Function: Call_6<T>,
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index(tpl: Self, function: *mut Function) {
        tuple_for_each_with_index_input_12::<Function, T>(tpl, function)
    }
}

/// Find SearchT in Ts. SearchT must be present at most once in Ts, and returns
/// sizeof...(Ts) if not found.
pub const INDEX_OF_TYPE_V: usize = 1;

pub const INDEX_OF_TYPE_V_2: usize = 0;

pub const INDEX_OF_TYPE_V_3: usize = 2;

pub const INDEX_OF_TYPE_V_BUILTIN_CONTINUATION_FRAME_DATA: usize = 3;
