// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/template-utils.h

use crate::builtin_definitions::builtin;
use crate::lib::ranges::transform_view;
use crate::lib::tuple::{
    TupleBoolObjectWord32, TupleBoolV, TupleFeedbackVectorFeedbackVector, TupleFeedbackVectorHeapObject,
    TupleFeedbackVectorObjectBoilerplateDescription, TupleFeedbackVectorString, TupleHandle, TupleI32Input,
    TupleI32InputFeedbackVector, TupleI32IotaView, TupleInputFeedbackVectorHandleI32,
    TupleInputFeedbackVectorHandleInput, TupleInputFeedbackVectorHandleInput_2, TupleInputFeedbackVectorHandleName,
    TupleInputI32, TupleInputMoveInputInput, TupleInputMoveSharedFunctionInfo, TupleInputName,
    TupleInputTaggedIndexTagged, TupleInputTaggedIndexTaggedI32, TupleInputTaggedIndexTaggedIndex,
    TupleInputTaggedIndexTaggedTaggedIndex, TupleInputTaggedIndexTagged_2, TupleNameTaggedIndex, TupleObjectWord32V,
    TupleRegisterFeedbackVector, TupleRegisterTaggedIndex, TupleV, get_copy_0, get_copy_0_2, get_copy_0_4,
    get_copy_0_5, get_copy_0_6, get_copy_0_tuple, get_copy_0_tuple_3, get_copy_1, get_copy_1_10, get_copy_1_2,
    get_copy_1_4, get_copy_1_5, get_copy_1_7, get_copy_1_move, get_copy_1_move_2, get_copy_1_tuple, get_copy_1_tuple_3,
    get_copy_2_2, get_copy_2_4, get_copy_2_5, get_copy_2_6, get_copy_2_7, get_copy_2_8, get_copy_2_move,
    get_copy_2_tuple, get_copy_3_2, get_copy_3_3, get_copy_3_4, get_copy_3_5, get_copy_3_move, get_copy_3_tuple,
    get_copy_4_2, get_copy_4_3, get_copy_4_move, get_copy_4_tuple, get_copy_5, get_copy_5_2, get_copy_handle,
    get_copy_input, get_copy_input_0, get_copy_input_input, get_copy_move_1, get_copy_move_2, get_copy_move_3,
    get_copy_move_4, get_copy_move_5, get_copy_move_6, get_copy_tuple, get_copy_tuple_2, tuple, tuple_1, tuple_2,
    tuple_4, tuple_5, tuple_6, tuple_7,
};
use crate::lib::type_traits::integral_constant;
use crate::lib::utility::{
    integer_sequence_1, integer_sequence_2, integer_sequence_3, integer_sequence_4, integer_sequence_5,
    integer_sequence_7,
};
use crate::src::baseline::baseline_compiler::GetRegisterParameter;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{
    CallApiCallbackOptimizedDescriptor, CallForwardVarargsDescriptor, CallTrampolineDescriptor,
    CallWithSpreadDescriptor, CheckMaglevTypeDescriptor, ConstructForwardVarargsDescriptor,
    ConstructWithFeedbackDescriptor, DefineKeyedOwnWithVectorDescriptor, DeletePropertyDescriptor,
    FastNewClosureDescriptor, GrowArrayElementsDescriptor, LoadGlobalWithVectorDescriptor,
    LoadWithReceiverAndVectorDescriptor, LoadWithVectorDescriptor, StaticCallInterfaceDescriptor,
    StoreWithVectorDescriptor, StringEqualDescriptor,
};
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::compiler::turboshaft::index::{V, Word32};
use crate::src::copies::lib::tuple::{
    TupleInput, TupleInputInput, TupleInputSmi, TupleInputU32, TupleRegister, TupleRegisterRegister, TupleScopeInfo,
    TupleSharedFunctionInfoFeedbackCell, TupleXMMRegister, get_copy_i32_iota_view, get_copy_input_input_i32,
    get_copy_input_input_i32_2, get_copy_input_input_input, get_copy_input_input_input_tuple,
    get_copy_input_input_input_tuple_2, get_copy_input_input_tuple, get_copy_input_move_1, get_copy_input_move_2,
    get_copy_input_move_3, get_copy_input_move_4, get_copy_input_move_5, get_copy_input_move_6, get_copy_input_move_7,
    get_copy_input_smi_0, get_copy_input_smi_1, get_copy_input_u32_0, get_copy_input_u32_1,
    get_copy_register_register_0, get_copy_register_register_1, get_copy_register_register_tuple,
    get_copy_scope_info_0, get_copy_scope_info_1, get_copy_shared_function_info_0, get_copy_shared_function_info_1,
};
use crate::src::copies::lib::utility::integer_sequence_6;
use crate::src::gen_::intl_wasm::interface_descriptors::{
    CreateRegExpLiteralDescriptor, ForInNextDescriptor, GetIteratorWithFeedbackDescriptor,
    StringFastLocaleCompareDescriptor, StringIndexOfDescriptor,
};
use crate::src::handles::handles::Handle_2;
use crate::src::maglev::maglev_assembler::{
    MaglevAssembler, Move, MoveArgumentsForBuiltinClosure, MoveArgumentsForBuiltinClosureCallWithSpread,
    MoveArgumentsForBuiltinClosureConstructWithFeedback, MoveArgumentsForBuiltinClosureConstructWithSpreadWithFeedback,
    MoveArgumentsForBuiltinClosureCreateRegExpLiteral, MoveArgumentsForBuiltinClosureDefineKeyedOwnIC,
    MoveArgumentsForBuiltinClosureDeleteProperty, MoveArgumentsForBuiltinClosureFastNewClosure,
    MoveArgumentsForBuiltinClosureForInNext, MoveArgumentsForBuiltinClosureGetIteratorWithFeedback,
    MoveArgumentsForBuiltinClosureLoadICInput, MoveArgumentsForBuiltinClosureLoadICRegister,
    MoveArgumentsForBuiltinClosureLoadSuperICInput, MoveArgumentsForBuiltinClosureLoadSuperICRegister,
    MoveArgumentsForBuiltinClosureStringEqual, MoveArgumentsForBuiltinClosureStringFastLocaleCompare,
    MoveArgumentsForBuiltinClosureTaggedIndex, MoveArgumentsForBuiltinClosure_2, MoveArgumentsForBuiltinClosure_3,
    MoveArgumentsForBuiltinClosure_4, MoveArgumentsForBuiltinClosure_5, TupleDrop, TupleForEachWithIndex, TupleHead,
};
use crate::src::maglev::maglev_ir::{
    ArgsFromToClosure, CallWithSpreadArgsNoSpreadClosure, Construct, ConstructWithSpreadArgsNoSpreadClosure, Input,
};
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::literal_objects::ObjectBoilerplateDescription;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::tagged::{TaggedSmi, TaggedTaggedIndex};
use crate::src::objects::templates::FunctionTemplateInfo;
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn tuple_slice_impl_i32_tuple(
    tpl: Ptr<TupleI32InputFeedbackVector>,
    p2: integer_sequence_5<usize>,
) -> TupleI32Input {
    TupleI32Input::with_5_values(
        *get_copy_input_0(tpl),
        *get_copy_input::<1, _, _, Input, 8>(tpl),
        *get_copy_input::<2, _, _, Input, 24>(tpl),
        *get_copy_input::<3, _, _, Input, 40>(tpl),
        *get_copy_input::<4, _, _, Input, 56>(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_i32_iota_view(
    tpl: Ptr<TupleI32IotaView<transform_view<CallWithSpreadArgsNoSpreadClosure>>>,
    p2: integer_sequence_1,
) -> TupleI32IotaView<transform_view<CallWithSpreadArgsNoSpreadClosure>> {
    TupleI32IotaView::new(*get_copy_i32_iota_view(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_tuple_3<T: Copy, U: Copy, V: Copy>(
    tpl: Ptr<tuple<T, U, V>>,
    p2: integer_sequence_3<usize>,
) -> tuple<T, U, V> {
    tuple::with_3_values(*get_copy_0_tuple(tpl), *get_copy_1_tuple(tpl), *get_copy_2_2(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_tuple_0<const N: usize, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    tpl: Ptr<T>,
    p2: integer_sequence_1,
) -> U
where
    U: NewI32<V>,
    Ptr<T>: GetBool<V, N, W, X>,
{
    <U as NewI32<V>>::new(*<Ptr<T> as GetBool<V, N, W, X>>::get(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_tuple_4<T: Copy, U: Copy, V: Copy, W: Copy>(
    tpl: Ptr<tuple_4<T, U, V, W>>,
    p2: integer_sequence_4<usize>,
) -> tuple_4<T, U, V, W> {
    tuple_4::with_4_values(*get_copy_0_2(tpl), *get_copy_1_2(tpl), *get_copy_2_tuple(tpl), *get_copy_3_2(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_feedback_vector(
    tpl: Ptr<TupleHandle<Handle_2<FeedbackVector>>>,
    p2: integer_sequence_1,
) -> TupleHandle<Handle_2<FeedbackVector>> {
    TupleHandle::new(*get_copy_handle(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_tuple_2<T: Copy, U: Copy, V: Copy>(tpl: Ptr<T>, p2: integer_sequence_2<usize>) -> T
where
    T: NewScopeInfo<U, V>,
    Ptr<T>: Get<U, V> + Get_2<V, U>,
{
    <T as NewScopeInfo<U, V>>::new(*<Ptr<T> as Get<U, V>>::get(tpl), *<Ptr<T> as Get_2<V, U>>::get(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_tuple_3_2<T: Copy, U: Copy, V: Copy>(
    tpl: Ptr<tuple<Ptr<T>, Ptr<U>, Ptr<V>>>,
    p2: integer_sequence_3<usize>,
) -> tuple<T, U, V> {
    tuple::with_3_values_0(*get_copy_0_tuple_3(tpl), *get_copy_1_tuple_3(tpl), *get_copy_2_4(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_tuple_2_2<T: Copy, U: Copy, V: Copy>(
    tpl: Ptr<tuple_2<Ptr<T>, Ptr<U>>>,
    p2: integer_sequence_2<usize>,
) -> V
where
    V: NewWithValueAndRegister<T, U, Ptr<T>, Ptr<U>>,
{
    <V as NewWithValueAndRegister<T, U, Ptr<T>, Ptr<U>>>::new(*get_copy_0(tpl), *get_copy_1(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_tuple_0_<T: Copy, U: Copy>(tpl: Ptr<tuple_1<Ptr<T>>>, p2: integer_sequence_1) -> U
where
    U: NewWithValue<T, Ptr<T>>,
{
    <U as NewWithValue<T, Ptr<T>>>::new(*get_copy_tuple_2(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_tuple_5<T: Copy, U: Copy, V: Copy>(
    tpl: Ptr<tuple_5<T, U, V, TaggedTaggedIndex, Handle_2<FeedbackVector>>>,
    p2: integer_sequence_5<usize>,
) -> tuple_5<T, U, V, TaggedTaggedIndex, Handle_2<FeedbackVector>> {
    tuple_5::with_5_values(
        *get_copy_0_4(tpl),
        *get_copy_1_4(tpl),
        *get_copy_2_5(tpl),
        *get_copy_3_tuple(tpl),
        *get_copy_4_tuple(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl<T: Copy, U: Copy>(tpl: Ptr<T>, p2: integer_sequence_1) -> T
where
    T: New<U>,
    Ptr<T>: GetRegister<U>,
{
    <T as New<U>>::new(*<Ptr<T> as GetRegister<U>>::get(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_input_tuple_3(
    tpl: Ptr<TupleInputI32>,
    p2: integer_sequence_3<usize>,
) -> tuple<Input, i32, Input> {
    tuple::with_3_values(*get_copy_0_2(tpl), *get_copy_1_2(tpl), *get_copy_2_tuple(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_input_tuple_4(
    tpl: Ptr<TupleInputFeedbackVectorHandleI32>,
    p2: integer_sequence_4<usize>,
) -> tuple_4<Input, Input, i32, i32> {
    tuple_4::with_4_values(*get_copy_0_5(tpl), *get_copy_1_5(tpl), *get_copy_2_6(tpl), *get_copy_3_4(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_input_tuple_5(
    tpl: Ptr<TupleInputTaggedIndexTaggedI32>,
    p2: integer_sequence_5<usize>,
) -> TupleInputTaggedIndexTagged {
    TupleInputTaggedIndexTagged::with_5_values(
        *get_copy_input_input_i32(tpl),
        *get_copy_input_input_i32_2(tpl),
        *get_copy_input_input::<2, i32, 32>(tpl),
        *get_copy_input_input::<3, Input, 40>(tpl),
        *get_copy_input_input::<4, TaggedTaggedIndex, 56>(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_input_tuple_5_2(
    tpl: Ptr<TupleInputTaggedIndexTaggedTaggedIndex>,
    p2: integer_sequence_5<usize>,
) -> TupleInputTaggedIndexTagged_2 {
    TupleInputTaggedIndexTagged_2::with_5_values(
        *get_copy_input_0(tpl),
        *get_copy_input_input_input(tpl),
        *get_copy_input::<2, _, _, Input, 32>(tpl),
        *get_copy_input::<3, _, _, Input, 48>(tpl),
        *get_copy_input::<4, _, _, TaggedTaggedIndex, 64>(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_bool(
    tpl: Ptr<TupleBoolObjectWord32>,
    p2: integer_sequence_3<usize>,
) -> TupleObjectWord32V {
    TupleObjectWord32V::with_3_values(*get_copy_1_2(tpl), *get_copy_2_tuple(tpl), *get_copy_3_2(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_move_3<T: Copy, U: Copy, V: Copy, W: Copy>(
    tpl: Ptr<tuple_4<Ptr<T>, Ptr<U>, Ptr<V>, Ptr<W>>>,
    p2: integer_sequence_3<usize>,
) -> tuple<U, V, W> {
    tuple::with_3_values_0(*get_copy_1_move(tpl), *get_copy_2_move(tpl), *get_copy_3_3(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_move_4<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    tpl: Ptr<tuple_5<Ptr<T>, Ptr<U>, Ptr<V>, Ptr<W>, Ptr<X>>>,
    p2: integer_sequence_4<usize>,
) -> tuple_4<U, V, W, X> {
    tuple_4::with_4_values_0(*get_copy_1_move_2(tpl), *get_copy_2_8(tpl), *get_copy_3_move(tpl), *get_copy_4_move(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_move_0<T: Copy, U: Copy, V: Copy>(
    tpl: Ptr<tuple_2<Ptr<T>, Ptr<U>>>,
    p2: integer_sequence_1,
) -> V
where
    V: NewWithValue<U, Ptr<U>>,
{
    <V as NewWithValue<U, Ptr<U>>>::new(*get_copy_1(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_move_2<T: Copy, U: Copy, V: Copy, W: Copy>(
    tpl: Ptr<tuple<Ptr<T>, Ptr<U>, Ptr<V>>>,
    p2: integer_sequence_2<usize>,
) -> W
where
    W: NewWithValueScopeInfo<U, V, Ptr<U>, Ptr<V>>,
{
    <W as NewWithValueScopeInfo<U, V, Ptr<U>, Ptr<V>>>::new(*get_copy_1_tuple_3(tpl), *get_copy_2_4(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_input_move_6<T: Copy, U: Copy, V: Copy, W: Copy>(
    tpl: Ptr<tuple_7<Ptr<Input>, Ptr<T>, Ptr<Input>, Ptr<U>, Ptr<U>, Ptr<V>, Ptr<W>>>,
    p2: integer_sequence_6,
) -> tuple_6<T, Input, U, U, V, W> {
    tuple_6::new_0(
        *get_copy_move_1(tpl),
        *get_copy_move_2(tpl),
        *get_copy_move_3(tpl),
        *get_copy_move_4(tpl),
        *get_copy_move_5(tpl),
        *get_copy_move_6(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_input_move_5<T: Copy, U: Copy, V: Copy>(
    tpl: Ptr<tuple_6<Ptr<Input>, Ptr<T>, Ptr<U>, Ptr<V>, Ptr<TaggedTaggedIndex>, Ptr<Handle_2<FeedbackVector>>>>,
    p2: integer_sequence_5<usize>,
) -> tuple_5<T, U, V, TaggedTaggedIndex, Handle_2<FeedbackVector>> {
    tuple_5::with_5_values_0(
        *get_copy_1_10(tpl),
        *get_copy_2_7(tpl),
        *get_copy_3_5(tpl),
        *get_copy_4_3(tpl),
        *get_copy_5_2(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_input_move_7(
    tpl: Ptr<TupleInputMoveInputInput>,
    p2: integer_sequence_7<usize>,
) -> TupleInputTaggedIndexTaggedI32 {
    TupleInputTaggedIndexTaggedI32::new_0(
        *get_copy_input_move_1(tpl),
        *get_copy_input_move_2(tpl),
        *get_copy_input_move_3(tpl),
        *get_copy_input_move_4(tpl),
        *get_copy_input_move_5(tpl),
        *get_copy_input_move_6(tpl),
        *get_copy_input_move_7(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_input_tuple_0(
    tpl: Ptr<TupleInputI32>,
    p2: integer_sequence_1,
) -> TupleI32IotaView<transform_view<CallWithSpreadArgsNoSpreadClosure>> {
    TupleI32IotaView::new(*get_copy_3_2(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_input_tuple_6_(
    tpl: Ptr<TupleInputFeedbackVectorHandleI32>,
    p2: integer_sequence_2<usize>,
) -> TupleFeedbackVectorFeedbackVector<transform_view<ArgsFromToClosure<3, Construct>>> {
    TupleFeedbackVectorFeedbackVector::new(*get_copy_4_2(tpl), *get_copy_5(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_tuple_5_<T: Copy, U: Copy>(
    tpl: Ptr<tuple_6<T, Input, Input, Input, U, Handle_2<FeedbackVector>>>,
    p2: integer_sequence_1,
) -> TupleHandle<Handle_2<FeedbackVector>> {
    TupleHandle::new(*get_copy_input::<5, _, _, Handle_2<FeedbackVector>, 72>(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_input_tuple_7_(
    tpl: Ptr<TupleInputTaggedIndexTaggedI32>,
    p2: integer_sequence_2<usize>,
) -> TupleFeedbackVectorFeedbackVector<transform_view<ConstructWithSpreadArgsNoSpreadClosure>> {
    TupleFeedbackVectorFeedbackVector::new(
        *get_copy_input_input::<5, Handle_2<FeedbackVector>, 64>(tpl),
        *get_copy_input_input::<6, transform_view<ConstructWithSpreadArgsNoSpreadClosure>, 72>(tpl),
    )
}

pub trait NewI32<A00>: Sized {
    unsafe fn new(__t: A00) -> Self;
}

pub trait NewScopeInfo<A00, A01>: Sized {
    unsafe fn new(__t: A00, __t_2: A01) -> Self;
}

pub trait New<A00>: Sized {
    unsafe fn new(__t: A00) -> Self;
}

pub trait NewWithValueScopeInfo<A00, A01, _Up0, _Up1>: Sized {
    unsafe fn new(__u: A00, __u_2: A01) -> Self;
}

pub trait NewWithValueAndRegister<A00, A01, _Up0, _Up1>: Sized {
    unsafe fn new(__u: A00, __u_2: A01) -> Self;
}

pub trait NewWithValue<A00, _Up0>: Sized {
    unsafe fn new(__u: A00) -> Self;
}

pub trait GetBool<T, const IP: usize, _Tp0, _Tp1>: Sized {
    unsafe fn get(__t: Self) -> Ptr<T>;
}

pub trait Get<_Tp0, _Tp1>: Sized {
    unsafe fn get(__t: Self) -> Ptr<_Tp0>;
}

pub trait GetRegister<_Tp0>: Sized {
    unsafe fn get(__t: Self) -> Ptr<_Tp0>;
}

pub trait Get_2<_Tp1, _Tp0>: Sized {
    unsafe fn get(__t: Self) -> Ptr<_Tp1>;
}

rt::forward!(Ptr<TupleI32InputFeedbackVector> as TupleSliceImplRegister<i32, Input, Input, Input, Input>: tuple_slice_impl(tpl: Self, p2: integer_sequence_5<usize>) -> TupleI32Input = tuple_slice_impl_i32_tuple);
rt::forward!(Ptr<TupleI32IotaView<transform_view<CallWithSpreadArgsNoSpreadClosure>>> as TupleSliceImpl<TupleI32IotaView<transform_view<CallWithSpreadArgsNoSpreadClosure>>, 0, ()>: tuple_slice_impl(tpl: Self, p2: integer_sequence_1) -> TupleI32IotaView<transform_view<CallWithSpreadArgsNoSpreadClosure>> = tuple_slice_impl_i32_iota_view);

impl<T: Copy, U: Copy, V: Copy> TupleSliceImplExternalReference<T, U, V> for Ptr<tuple<T, U, V>> {
    #[inline(always)]
    unsafe fn tuple_slice_impl(tpl: Self, p2: integer_sequence_3<usize>) -> tuple<T, U, V> {
        tuple_slice_impl_tuple_3::<T, U, V>(tpl, p2)
    }
}

impl<T: Copy, const N: usize, U: Copy, V: Copy> TupleSliceImpl<T, N, V>
    for Ptr<TupleFeedbackVectorFeedbackVector<transform_view<U>>>
where
    T: NewI32<V>,
    Self: GetBool<V, N, Handle_2<FeedbackVector>, transform_view<U>>,
{
    #[inline(always)]
    unsafe fn tuple_slice_impl(tpl: Self, p2: integer_sequence_1) -> T {
        tuple_slice_impl_tuple_0::<
            N,
            TupleFeedbackVectorFeedbackVector<transform_view<U>>,
            T,
            V,
            Handle_2<FeedbackVector>,
            transform_view<U>,
        >(tpl, p2)
    }
}

impl<T: Copy> TupleSliceImpl<TupleV<V<T>>, 1, ()> for Ptr<TupleBoolV<V<T>>> {
    #[inline(always)]
    unsafe fn tuple_slice_impl(tpl: Self, p2: integer_sequence_1) -> TupleV<V<T>> {
        tuple_slice_impl_tuple_0::<1, TupleBoolV<V<T>>, TupleV<V<T>>, V<T>, bool, V<T>>(tpl, p2)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> TupleSliceImpl_2<T, U, V, W> for Ptr<tuple_4<T, U, V, W>> {
    #[inline(always)]
    unsafe fn tuple_slice_impl(tpl: Self, p2: integer_sequence_4<usize>) -> tuple_4<T, U, V, W> {
        tuple_slice_impl_tuple_4::<T, U, V, W>(tpl, p2)
    }
}

rt::forward!(Ptr<TupleHandle<Handle_2<FeedbackVector>>> as TupleSliceImpl<TupleHandle<Handle_2<FeedbackVector>>, 0, ()>: tuple_slice_impl(tpl: Self, p2: integer_sequence_1) -> TupleHandle<Handle_2<FeedbackVector>> = tuple_slice_impl_feedback_vector);

impl<T: Copy, U: Copy, V: Copy> TupleSliceImplRegisterMove<T, U, V, 0> for Ptr<tuple<Ptr<T>, Ptr<U>, Ptr<V>>> {
    #[inline(always)]
    unsafe fn tuple_slice_impl(tpl: Self, p2: integer_sequence_3<usize>) -> tuple<T, U, V> {
        tuple_slice_impl_tuple_3_2::<T, U, V>(tpl, p2)
    }
}

impl<V: Copy, T: Copy, U: Copy> TupleSliceImplNativeContext<V, 0> for Ptr<tuple_2<Ptr<T>, Ptr<U>>>
where
    V: NewWithValueAndRegister<T, U, Ptr<T>, Ptr<U>>,
{
    #[inline(always)]
    unsafe fn tuple_slice_impl(tpl: Self, p2: integer_sequence_2<usize>) -> V {
        tuple_slice_impl_tuple_2_2::<T, U, V>(tpl, p2)
    }
}

impl<U: Copy, T: Copy> TupleSliceImpl<U, 0, ()> for Ptr<tuple_1<Ptr<T>>>
where
    U: NewWithValue<T, Ptr<T>>,
{
    #[inline(always)]
    unsafe fn tuple_slice_impl(tpl: Self, p2: integer_sequence_1) -> U { tuple_slice_impl_tuple_0_::<T, U>(tpl, p2) }
}

impl<T: Copy, U: Copy, V: Copy> TupleSliceImplRegister<T, U, V, TaggedTaggedIndex, Handle_2<FeedbackVector>>
    for Ptr<tuple_5<T, U, V, TaggedTaggedIndex, Handle_2<FeedbackVector>>>
{
    #[inline(always)]
    unsafe fn tuple_slice_impl(
        tpl: Self,
        p2: integer_sequence_5<usize>,
    ) -> tuple_5<T, U, V, TaggedTaggedIndex, Handle_2<FeedbackVector>> {
        tuple_slice_impl_tuple_5::<T, U, V>(tpl, p2)
    }
}

rt::forward!(Ptr<TupleRegister> as TupleSliceImpl<TupleRegister, 0, ()>: tuple_slice_impl(tpl: Self, p2: integer_sequence_1) -> TupleRegister = tuple_slice_impl::<TupleRegister, Register>);
rt::forward!(Ptr<TupleXMMRegister> as TupleSliceImpl<TupleXMMRegister, 0, ()>: tuple_slice_impl(tpl: Self, p2: integer_sequence_1) -> TupleXMMRegister = tuple_slice_impl::<TupleXMMRegister, XMMRegister>);
rt::forward!(Ptr<TupleInput> as TupleSliceImpl<TupleInput, 0, ()>: tuple_slice_impl(tpl: Self, p2: integer_sequence_1) -> TupleInput = tuple_slice_impl::<TupleInput, Input>);
rt::forward!(Ptr<TupleInputI32> as TupleSliceImplExternalReference<Input, i32, Input>: tuple_slice_impl(tpl: Self, p2: integer_sequence_3<usize>) -> tuple<Input, i32, Input> = tuple_slice_impl_input_tuple_3);
rt::forward!(Ptr<TupleInputFeedbackVectorHandleI32> as TupleSliceImpl_2<Input, Input, i32, i32>: tuple_slice_impl(tpl: Self, p2: integer_sequence_4<usize>) -> tuple_4<Input, Input, i32, i32> = tuple_slice_impl_input_tuple_4);
rt::forward!(Ptr<TupleInputTaggedIndexTaggedI32> as TupleSliceImplRegister<Input, Input, i32, Input, TaggedTaggedIndex>: tuple_slice_impl(tpl: Self, p2: integer_sequence_5<usize>) -> TupleInputTaggedIndexTagged = tuple_slice_impl_input_tuple_5);
rt::forward!(Ptr<TupleInputTaggedIndexTaggedTaggedIndex> as TupleSliceImplRegister<Input, Input, Input, Input, TaggedTaggedIndex>: tuple_slice_impl(tpl: Self, p2: integer_sequence_5<usize>) -> TupleInputTaggedIndexTagged_2 = tuple_slice_impl_input_tuple_5_2);
rt::forward!(Ptr<TupleBoolObjectWord32> as TupleSliceImplRegisterMove<V<Object>, V<Word32>, V<Word32>, 1>: tuple_slice_impl(tpl: Self, p2: integer_sequence_3<usize>) -> TupleObjectWord32V = tuple_slice_impl_bool);

impl<U: Copy, V: Copy, W: Copy, T: Copy> TupleSliceImplRegisterMove<U, V, W, 1>
    for Ptr<tuple_4<Ptr<T>, Ptr<U>, Ptr<V>, Ptr<W>>>
{
    #[inline(always)]
    unsafe fn tuple_slice_impl(tpl: Self, p2: integer_sequence_3<usize>) -> tuple<U, V, W> {
        tuple_slice_impl_move_3::<T, U, V, W>(tpl, p2)
    }
}

impl<V: Copy, T: Copy, U: Copy> TupleSliceImpl<V, 1, ()> for Ptr<tuple_2<Ptr<T>, Ptr<U>>>
where
    V: NewWithValue<U, Ptr<U>>,
{
    #[inline(always)]
    unsafe fn tuple_slice_impl(tpl: Self, p2: integer_sequence_1) -> V { tuple_slice_impl_move_0::<T, U, V>(tpl, p2) }
}

impl<W: Copy, T: Copy, U: Copy, V: Copy> TupleSliceImplNativeContext<W, 1> for Ptr<tuple<Ptr<T>, Ptr<U>, Ptr<V>>>
where
    W: NewWithValueScopeInfo<U, V, Ptr<U>, Ptr<V>>,
{
    #[inline(always)]
    unsafe fn tuple_slice_impl(tpl: Self, p2: integer_sequence_2<usize>) -> W {
        tuple_slice_impl_move_2::<T, U, V, W>(tpl, p2)
    }
}

rt::forward!(Ptr<TupleInputI32> as TupleSliceImpl<TupleI32IotaView<transform_view<CallWithSpreadArgsNoSpreadClosure>>, 3, ()>: tuple_slice_impl(tpl: Self, p2: integer_sequence_1) -> TupleI32IotaView<transform_view<CallWithSpreadArgsNoSpreadClosure>> = tuple_slice_impl_input_tuple_0);
rt::forward!(Ptr<TupleInputFeedbackVectorHandleI32> as TupleSliceImplNativeContext<TupleFeedbackVectorFeedbackVector<transform_view<ArgsFromToClosure<3, Construct>>>, 4>: tuple_slice_impl(tpl: Self, p2: integer_sequence_2<usize>) -> TupleFeedbackVectorFeedbackVector<transform_view<ArgsFromToClosure<3, Construct>>> = tuple_slice_impl_input_tuple_6_);

impl<T: Copy, U: Copy> TupleSliceImpl<TupleHandle<Handle_2<FeedbackVector>>, 5, ()>
    for Ptr<tuple_6<T, Input, Input, Input, U, Handle_2<FeedbackVector>>>
{
    #[inline(always)]
    unsafe fn tuple_slice_impl(tpl: Self, p2: integer_sequence_1) -> TupleHandle<Handle_2<FeedbackVector>> {
        tuple_slice_impl_tuple_5_::<T, U>(tpl, p2)
    }
}

rt::forward!(Ptr<TupleInputTaggedIndexTaggedI32> as TupleSliceImplNativeContext<TupleFeedbackVectorFeedbackVector<transform_view<ConstructWithSpreadArgsNoSpreadClosure>>, 5>: tuple_slice_impl(tpl: Self, p2: integer_sequence_2<usize>) -> TupleFeedbackVectorFeedbackVector<transform_view<ConstructWithSpreadArgsNoSpreadClosure>> = tuple_slice_impl_input_tuple_7_);

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_i32(
    tpl: Ptr<TupleI32Input>,
    function: Ptr<MoveArgumentsForBuiltinClosureForInNext>,
    p3: integer_sequence_5<usize>,
) {
    function.call_2::<_, ForInNextDescriptor, 0>(*get_copy_0_6(tpl), rt::zeroed!(integral_constant<usize>));
    function.call::<ForInNextDescriptor, 1>(
        get_copy_tuple::<1, _, _, _, _, _, Input, 8>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    function.call::<ForInNextDescriptor, 2>(
        get_copy_tuple::<2, _, _, _, _, _, Input, 24>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    function.call::<ForInNextDescriptor, 3>(
        get_copy_tuple::<3, _, _, _, _, _, Input, 40>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    function.call::<ForInNextDescriptor, 4>(
        get_copy_tuple::<4, _, _, _, _, _, Input, 56>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_tuple_3<
    T: Copy,
    U: Copy,
    V: Copy,
    const N: i32,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
>(
    tpl: Ptr<tuple<T, U, Handle_2<V>>>,
    function: Ptr<MoveArgumentsForBuiltinClosure_3<N, W, X, U, Handle_2<V>>>,
    p3: integer_sequence_3<usize>,
) where
    MoveArgumentsForBuiltinClosure_3<N, W, X, U, Handle_2<V>>: Call<T, Ptr<T>, Y, 0>,
    StaticCallInterfaceDescriptor<Z>: GetRegisterParameter,
    MaglevAssembler: Move<Register, U>,
{
    <MoveArgumentsForBuiltinClosure_3<N, W, X, U, Handle_2<V>> as Call<T, Ptr<T>, Y, 0>>::call(
        &function,
        *get_copy_0_tuple(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    function.call::<_, Z, 1>(*get_copy_1_tuple(tpl), rt::zeroed!(integral_constant<usize>));
    function.call_handle::<_, Z, 2>(*get_copy_2_2(tpl), rt::zeroed!(integral_constant<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_feedback_vector_2<const N: i32, T: Copy>(
    tpl: Ptr<TupleFeedbackVectorHeapObject>,
    function: Ptr<
        MoveArgumentsForBuiltinClosure<
            N,
            Handle_2<NativeContext>,
            Handle_2<FeedbackVector>,
            TaggedTaggedIndex,
            Handle_2<HeapObject>,
            TaggedSmi,
        >,
    >,
    p3: integer_sequence_4<usize>,
) where
    StaticCallInterfaceDescriptor<T>: GetRegisterParameter,
{
    function.call_handle::<_, T, 0>(*get_copy_0_2(tpl), rt::zeroed!(integral_constant<usize>));
    function.call::<_, T, 1>(*get_copy_1_2(tpl), rt::zeroed!(integral_constant<usize>));
    function.call::<_, T, 2>(*get_copy_2_tuple(tpl), rt::zeroed!(integral_constant<usize>));
    function.call::<_, T, 3>(*get_copy_3_2(tpl), rt::zeroed!(integral_constant<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_feedback_vector<T: Copy, const N: i32, U: Copy>(
    tpl: Ptr<tuple_4<Handle_2<FeedbackVector>, TaggedTaggedIndex, Handle_2<T>, TaggedSmi>>,
    function: Ptr<
        MoveArgumentsForBuiltinClosure<
            N,
            Handle_2<NativeContext>,
            Handle_2<FeedbackVector>,
            TaggedTaggedIndex,
            Handle_2<T>,
            TaggedSmi,
        >,
    >,
    p3: integer_sequence_4<usize>,
) where
    StaticCallInterfaceDescriptor<U>: GetRegisterParameter,
{
    function.call_handle::<_, U, 0>(*get_copy_0_2(tpl), rt::zeroed!(integral_constant<usize>));
    function.call::<_, U, 1>(*get_copy_1_2(tpl), rt::zeroed!(integral_constant<usize>));
    function.call_handle::<_, U, 2>(*get_copy_2_tuple(tpl), rt::zeroed!(integral_constant<usize>));
    function.call::<_, U, 3>(*get_copy_3_2(tpl), rt::zeroed!(integral_constant<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_handle<T: Copy, U: Copy, const N: i32, V: Copy, W: Copy>(
    tpl: Ptr<tuple_4<Handle_2<T>, Input, U, Handle_2<FeedbackVector>>>,
    function: Ptr<MoveArgumentsForBuiltinClosure<N, V, Handle_2<T>, Input, U, Handle_2<FeedbackVector>>>,
    p3: integer_sequence_4<usize>,
) where
    StaticCallInterfaceDescriptor<W>: GetRegisterParameter,
    MaglevAssembler: Move<Register, U>,
{
    function.call_handle::<_, W, 0>(*get_copy_0_2(tpl), rt::zeroed!(integral_constant<usize>));
    function.call_input::<W, 1>(get_copy_1_2(tpl), rt::zeroed!(integral_constant<usize>));
    function.call::<_, W, 2>(*get_copy_2_tuple(tpl), rt::zeroed!(integral_constant<usize>));
    function.call_handle::<_, W, 3>(*get_copy_3_2(tpl), rt::zeroed!(integral_constant<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_scope_info<const N: i32, T: Copy>(
    tpl: Ptr<TupleScopeInfo>,
    function: Ptr<MoveArgumentsForBuiltinClosure_2<N, Input, Handle_2<ScopeInfo>, u32>>,
    p3: integer_sequence_2<usize>,
) where
    StaticCallInterfaceDescriptor<T>: GetRegisterParameter,
{
    function.call_handle::<_, T, 0>(*get_copy_scope_info_0(tpl), rt::zeroed!(integral_constant<usize>));
    function.call_2::<_, T, 1>(*get_copy_scope_info_1(tpl), rt::zeroed!(integral_constant<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_shared_function_info(
    tpl: Ptr<TupleSharedFunctionInfoFeedbackCell>,
    function: Ptr<MoveArgumentsForBuiltinClosureFastNewClosure>,
    p3: integer_sequence_2<usize>,
) {
    function.call_handle::<_, FastNewClosureDescriptor, 0>(
        *get_copy_shared_function_info_0(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    function.call_handle::<_, FastNewClosureDescriptor, 1>(
        *get_copy_shared_function_info_1(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_register_3<
    T: Copy,
    U: Copy,
    const N: i32,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
>(
    tpl: Ptr<tuple<Register, T, U>>,
    function: Ptr<MoveArgumentsForBuiltinClosure_2<N, V, W, X>>,
    p3: integer_sequence_3<usize>,
) where
    StaticCallInterfaceDescriptor<Y>: GetRegisterParameter,
    MaglevAssembler: Move<Register, T> + Move<Register, U>,
{
    MoveArgumentsForBuiltinClosure_2::<N, V, W, X>::call_2::<Register, Y, 0>(
        &function,
        *get_copy_0_tuple(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    function.call_2::<_, Y, 1>(*get_copy_1_tuple(tpl), rt::zeroed!(integral_constant<usize>));
    function.call_2::<_, Y, 2>(*get_copy_2_2(tpl), rt::zeroed!(integral_constant<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_register_4(
    tpl: Ptr<TupleRegisterFeedbackVector>,
    function: Ptr<MoveArgumentsForBuiltinClosureLoadICRegister>,
    p3: integer_sequence_4<usize>,
) {
    function.call::<_, LoadWithVectorDescriptor, 0>(*get_copy_0_2(tpl), rt::zeroed!(integral_constant<usize>));
    function.call_handle::<_, LoadWithVectorDescriptor, 1>(*get_copy_1_2(tpl), rt::zeroed!(integral_constant<usize>));
    function.call::<_, LoadWithVectorDescriptor, 2>(*get_copy_2_tuple(tpl), rt::zeroed!(integral_constant<usize>));
    function.call_handle::<_, LoadWithVectorDescriptor, 3>(*get_copy_3_2(tpl), rt::zeroed!(integral_constant<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_register_5(
    tpl: Ptr<TupleRegisterTaggedIndex>,
    function: Ptr<MoveArgumentsForBuiltinClosureLoadSuperICRegister>,
    p3: integer_sequence_5<usize>,
) {
    function
        .call_2::<_, LoadWithReceiverAndVectorDescriptor, 0>(*get_copy_0_4(tpl), rt::zeroed!(integral_constant<usize>));
    function
        .call_2::<_, LoadWithReceiverAndVectorDescriptor, 1>(*get_copy_1_4(tpl), rt::zeroed!(integral_constant<usize>));
    function.call_handle::<_, LoadWithReceiverAndVectorDescriptor, 2>(
        *get_copy_2_5(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    function.call_2::<_, LoadWithReceiverAndVectorDescriptor, 3>(
        *get_copy_3_tuple(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    function.call_handle::<_, LoadWithReceiverAndVectorDescriptor, 4>(
        *get_copy_4_tuple(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_register_2<const N: i32>(
    tpl: Ptr<TupleRegisterRegister>,
    function: Ptr<MoveArgumentsForBuiltinClosure_4<N, Ptr<Register>, Ptr<Register>>>,
    p3: integer_sequence_2<usize>,
) {
    function.call::<_, GrowArrayElementsDescriptor, 0>(
        *get_copy_register_register_0(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    function.call::<_, GrowArrayElementsDescriptor, 1>(
        *get_copy_register_register_1(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_tuple_0<Tuple: Copy, const N: i32, T: Copy>(
    tpl: Ptr<Tuple>,
    function: Ptr<MoveArgumentsForBuiltinClosure_5<N, Ptr<T>>>,
    p3: integer_sequence_1,
) where
    MoveArgumentsForBuiltinClosure_5<N, Ptr<T>>: CallRegister<T>,
    Ptr<Tuple>: GetRegister<T>,
{
    <MoveArgumentsForBuiltinClosure_5<N, Ptr<T>> as CallRegister<T>>::call(
        &function,
        *<Ptr<Tuple> as GetRegister<T>>::get(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_register_0<const N: i32, T: Copy>(
    tpl: Ptr<TupleRegister>,
    function: Ptr<MoveArgumentsForBuiltinClosure_4<N, Handle_2<NativeContext>, Ptr<Register>>>,
    p3: integer_sequence_1,
) where
    StaticCallInterfaceDescriptor<T>: GetRegisterParameter,
{
    function.call::<_, T, 0>(*get_copy_register_register_tuple(tpl), rt::zeroed!(integral_constant<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl<T: Copy, U: Copy, const N: i32, V: Copy, W: Copy>(
    tpl: Ptr<tuple<Input, T, U>>,
    function: Ptr<MoveArgumentsForBuiltinClosure_3<N, V, Input, T, U>>,
    p3: integer_sequence_3<usize>,
) where
    StaticCallInterfaceDescriptor<W>: GetRegisterParameter,
    MaglevAssembler: Move<Register, T>,
    MoveArgumentsForBuiltinClosure_3<N, V, Input, T, U>: Call<U, Ptr<U>, W, 2>,
{
    function.call_input::<W, 0>(get_copy_0_tuple(tpl), rt::zeroed!(integral_constant<usize>));
    function.call::<_, W, 1>(*get_copy_1_tuple(tpl), rt::zeroed!(integral_constant<usize>));
    <MoveArgumentsForBuiltinClosure_3<N, V, Input, T, U> as Call<U, Ptr<U>, W, 2>>::call(
        &function,
        *get_copy_2_2(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_input_3(
    tpl: Ptr<tuple<Input, i32, Input>>,
    function: Ptr<MoveArgumentsForBuiltinClosureCallWithSpread>,
    p3: integer_sequence_3<usize>,
) {
    function.call_input::<CallWithSpreadDescriptor, 0>(get_copy_0_tuple(tpl), rt::zeroed!(integral_constant<usize>));
    function.call::<_, CallWithSpreadDescriptor, 1>(*get_copy_1_tuple(tpl), rt::zeroed!(integral_constant<usize>));
    function.call_input::<CallWithSpreadDescriptor, 2>(get_copy_2_2(tpl), rt::zeroed!(integral_constant<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_input_2_2<const N: i32>(
    tpl: Ptr<TupleInputU32>,
    function: Ptr<MoveArgumentsForBuiltinClosure_2<N, Input, Input, Ptr<u32>>>,
    p3: integer_sequence_2<usize>,
) {
    function.call::<CallTrampolineDescriptor, 0>(get_copy_input_u32_0(tpl), rt::zeroed!(integral_constant<usize>));
    function
        .call_2::<_, CallTrampolineDescriptor, 1>(*get_copy_input_u32_1(tpl), rt::zeroed!(integral_constant<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_input_3_2(
    tpl: Ptr<tuple<Input, Handle_2<InternalizedString>, Register>>,
    function: Ptr<MoveArgumentsForBuiltinClosureStringEqual>,
    p3: integer_sequence_3<usize>,
) {
    function.call::<StringEqualDescriptor, 0>(get_copy_0_tuple(tpl), rt::zeroed!(integral_constant<usize>));
    function.call_handle::<_, StringEqualDescriptor, 1>(*get_copy_1_tuple(tpl), rt::zeroed!(integral_constant<usize>));
    function.call_2::<_, StringEqualDescriptor, 2>(*get_copy_2_2(tpl), rt::zeroed!(integral_constant<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_input_4_3(
    tpl: Ptr<TupleInputName>,
    function: Ptr<MoveArgumentsForBuiltinClosureLoadICInput>,
    p3: integer_sequence_4<usize>,
) {
    function.call_input::<LoadWithVectorDescriptor, 0>(get_copy_0_2(tpl), rt::zeroed!(integral_constant<usize>));
    function.call_handle::<_, LoadWithVectorDescriptor, 1>(*get_copy_1_2(tpl), rt::zeroed!(integral_constant<usize>));
    function.call::<_, LoadWithVectorDescriptor, 2>(*get_copy_2_tuple(tpl), rt::zeroed!(integral_constant<usize>));
    function.call_handle::<_, LoadWithVectorDescriptor, 3>(*get_copy_3_2(tpl), rt::zeroed!(integral_constant<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_input_5<const N: i32>(
    tpl: Ptr<TupleInputFeedbackVectorHandleInput>,
    function: Ptr<MoveArgumentsForBuiltinClosureTaggedIndex<N, Input, Handle_2<Name>, Input>>,
    p3: integer_sequence_5<usize>,
) {
    function.call::<StoreWithVectorDescriptor, 0>(get_copy_0_4(tpl), rt::zeroed!(integral_constant<usize>));
    function.call_handle::<_, StoreWithVectorDescriptor, 1>(*get_copy_1_4(tpl), rt::zeroed!(integral_constant<usize>));
    function.call::<StoreWithVectorDescriptor, 2>(get_copy_2_5(tpl), rt::zeroed!(integral_constant<usize>));
    function.call_2::<_, StoreWithVectorDescriptor, 3>(*get_copy_3_tuple(tpl), rt::zeroed!(integral_constant<usize>));
    function
        .call_handle::<_, StoreWithVectorDescriptor, 4>(*get_copy_4_tuple(tpl), rt::zeroed!(integral_constant<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_input_2_3(
    tpl: Ptr<TupleInputSmi>,
    function: Ptr<MoveArgumentsForBuiltinClosure_4<{ builtin::CheckMaglevType }, Input, TaggedSmi>>,
    p3: integer_sequence_2<usize>,
) {
    function.call_input::<CheckMaglevTypeDescriptor>(get_copy_input_smi_0(tpl), rt::zeroed!(integral_constant<usize>));
    function.call::<_, CheckMaglevTypeDescriptor, 1>(*get_copy_input_smi_1(tpl), rt::zeroed!(integral_constant<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_input_4_4(
    tpl: Ptr<TupleInputTaggedIndexTaggedIndex>,
    function: Ptr<MoveArgumentsForBuiltinClosureGetIteratorWithFeedback>,
    p3: integer_sequence_4<usize>,
) {
    function
        .call_input::<GetIteratorWithFeedbackDescriptor, 0>(get_copy_0_2(tpl), rt::zeroed!(integral_constant<usize>));
    function.call::<_, GetIteratorWithFeedbackDescriptor, 1>(*get_copy_1_2(tpl), rt::zeroed!(integral_constant<usize>));
    function
        .call::<_, GetIteratorWithFeedbackDescriptor, 2>(*get_copy_2_tuple(tpl), rt::zeroed!(integral_constant<usize>));
    function.call_handle::<_, GetIteratorWithFeedbackDescriptor, 3>(
        *get_copy_3_2(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_input_4_2<const N: i32>(
    tpl: Ptr<tuple_4<Input, Input, i32, i32>>,
    function: Ptr<MoveArgumentsForBuiltinClosure<N, Input, Input, Input, i32, i32>>,
    p3: integer_sequence_4<usize>,
) {
    function
        .call_input::<ConstructForwardVarargsDescriptor, 0>(get_copy_0_2(tpl), rt::zeroed!(integral_constant<usize>));
    function
        .call_input::<ConstructForwardVarargsDescriptor, 1>(get_copy_1_2(tpl), rt::zeroed!(integral_constant<usize>));
    function
        .call::<_, ConstructForwardVarargsDescriptor, 2>(*get_copy_2_tuple(tpl), rt::zeroed!(integral_constant<usize>));
    function.call::<_, ConstructForwardVarargsDescriptor, 3>(*get_copy_3_2(tpl), rt::zeroed!(integral_constant<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_input_4_5(
    tpl: Ptr<tuple_4<Input, Input, i32, i32>>,
    function: Ptr<MoveArgumentsForBuiltinClosureConstructWithFeedback>,
    p3: integer_sequence_4<usize>,
) {
    function.call::<ConstructWithFeedbackDescriptor, 0>(get_copy_0_2(tpl), rt::zeroed!(integral_constant<usize>));
    function.call::<ConstructWithFeedbackDescriptor, 1>(get_copy_1_2(tpl), rt::zeroed!(integral_constant<usize>));
    function
        .call_2::<_, ConstructWithFeedbackDescriptor, 2>(*get_copy_2_tuple(tpl), rt::zeroed!(integral_constant<usize>));
    function.call_2::<_, ConstructWithFeedbackDescriptor, 3>(*get_copy_3_2(tpl), rt::zeroed!(integral_constant<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_input_4<T: Copy, U: Copy, const N: i32, V: Copy, W: Copy, X: Copy>(
    tpl: Ptr<tuple_4<Input, Input, T, Handle_2<U>>>,
    function: Ptr<MoveArgumentsForBuiltinClosure<N, V, Input, Input, T, W>>,
    p3: integer_sequence_4<usize>,
) where
    StaticCallInterfaceDescriptor<X>: GetRegisterParameter,
    MaglevAssembler: Move<Register, T>,
{
    function.call_input::<X, 0>(get_copy_0_2(tpl), rt::zeroed!(integral_constant<usize>));
    function.call_input::<X, 1>(get_copy_1_2(tpl), rt::zeroed!(integral_constant<usize>));
    function.call::<_, X, 2>(*get_copy_2_tuple(tpl), rt::zeroed!(integral_constant<usize>));
    function.call_handle::<_, X, 3>(*get_copy_3_2(tpl), rt::zeroed!(integral_constant<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_input_5_3(
    tpl: Ptr<TupleInputTaggedIndexTagged>,
    function: Ptr<MoveArgumentsForBuiltinClosureConstructWithSpreadWithFeedback>,
    p3: integer_sequence_5<usize>,
) {
    function.call::<0>(get_copy_0_4(tpl), rt::zeroed!(integral_constant<usize>));
    function.call::<1>(get_copy_1_4(tpl), rt::zeroed!(integral_constant<usize>));
    function.call_2::<_, 2>(*get_copy_2_5(tpl), rt::zeroed!(integral_constant<usize>));
    function.call::<3>(get_copy_3_tuple(tpl), rt::zeroed!(integral_constant<usize>));
    function.call_2::<_, 4>(*get_copy_4_tuple(tpl), rt::zeroed!(integral_constant<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_input_5_4(
    tpl: Ptr<TupleInputFeedbackVectorHandleName>,
    function: Ptr<MoveArgumentsForBuiltinClosureLoadSuperICInput>,
    p3: integer_sequence_5<usize>,
) {
    function.call::<LoadWithReceiverAndVectorDescriptor, 0>(get_copy_0_4(tpl), rt::zeroed!(integral_constant<usize>));
    function.call::<LoadWithReceiverAndVectorDescriptor, 1>(get_copy_1_4(tpl), rt::zeroed!(integral_constant<usize>));
    function.call_handle::<_, LoadWithReceiverAndVectorDescriptor, 2>(
        *get_copy_2_5(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    function.call_2::<_, LoadWithReceiverAndVectorDescriptor, 3>(
        *get_copy_3_tuple(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    function.call_handle::<_, LoadWithReceiverAndVectorDescriptor, 4>(
        *get_copy_4_tuple(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_input_3_3(
    tpl: Ptr<tuple<Input, Input, Register>>,
    function: Ptr<MoveArgumentsForBuiltinClosure_2<{ builtin::StringEqual }, Input, Input, Register>>,
    p3: integer_sequence_3<usize>,
) {
    function.call::<StringEqualDescriptor, 0>(get_copy_0_tuple(tpl), rt::zeroed!(integral_constant<usize>));
    function.call::<StringEqualDescriptor, 1>(get_copy_1_tuple(tpl), rt::zeroed!(integral_constant<usize>));
    function.call_2::<_, StringEqualDescriptor, 2>(*get_copy_2_2(tpl), rt::zeroed!(integral_constant<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_input_3_4(
    tpl: Ptr<tuple<Input, Input, TaggedSmi>>,
    function: Ptr<MoveArgumentsForBuiltinClosureDeleteProperty>,
    p3: integer_sequence_3<usize>,
) {
    function.call_input::<DeletePropertyDescriptor, 0>(get_copy_0_tuple(tpl), rt::zeroed!(integral_constant<usize>));
    function.call_input::<DeletePropertyDescriptor, 1>(get_copy_1_tuple(tpl), rt::zeroed!(integral_constant<usize>));
    function.call::<_, DeletePropertyDescriptor, 2>(*get_copy_2_2(tpl), rt::zeroed!(integral_constant<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_input_5_2<const N: i32>(
    tpl: Ptr<TupleInputFeedbackVectorHandleInput_2>,
    function: Ptr<MoveArgumentsForBuiltinClosureTaggedIndex<N, Input, Input, Input>>,
    p3: integer_sequence_5<usize>,
) {
    function.call::<StoreWithVectorDescriptor, 0>(get_copy_0_4(tpl), rt::zeroed!(integral_constant<usize>));
    function.call::<StoreWithVectorDescriptor, 1>(get_copy_1_4(tpl), rt::zeroed!(integral_constant<usize>));
    function.call::<StoreWithVectorDescriptor, 2>(get_copy_2_5(tpl), rt::zeroed!(integral_constant<usize>));
    function.call_2::<_, StoreWithVectorDescriptor, 3>(*get_copy_3_tuple(tpl), rt::zeroed!(integral_constant<usize>));
    function
        .call_handle::<_, StoreWithVectorDescriptor, 4>(*get_copy_4_tuple(tpl), rt::zeroed!(integral_constant<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_input_5_5(
    tpl: Ptr<TupleInputTaggedIndexTagged_2>,
    function: Ptr<MoveArgumentsForBuiltinClosureDefineKeyedOwnIC>,
    p3: integer_sequence_5<usize>,
) {
    function.call::<DefineKeyedOwnWithVectorDescriptor, 0>(get_copy_0_6(tpl), rt::zeroed!(integral_constant<usize>));
    function.call::<DefineKeyedOwnWithVectorDescriptor, 1>(get_copy_1_7(tpl), rt::zeroed!(integral_constant<usize>));
    function.call::<DefineKeyedOwnWithVectorDescriptor, 2>(
        get_copy_tuple::<2, _, _, _, _, _, Input, 32>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    function.call::<DefineKeyedOwnWithVectorDescriptor, 3>(
        get_copy_tuple::<3, _, _, _, _, _, Input, 48>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    function.call_2::<_, DefineKeyedOwnWithVectorDescriptor, 4>(
        *get_copy_tuple::<4, _, _, _, _, _, TaggedTaggedIndex, 64>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_input_4_6(
    tpl: Ptr<tuple_4<Input, Input, Input, Input>>,
    function: Ptr<MoveArgumentsForBuiltinClosureStringFastLocaleCompare>,
    p3: integer_sequence_4<usize>,
) {
    function
        .call_input::<StringFastLocaleCompareDescriptor, 0>(get_copy_0_2(tpl), rt::zeroed!(integral_constant<usize>));
    function
        .call_input::<StringFastLocaleCompareDescriptor, 1>(get_copy_1_2(tpl), rt::zeroed!(integral_constant<usize>));
    function.call_input::<StringFastLocaleCompareDescriptor, 2>(
        get_copy_2_tuple(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    function
        .call_input::<StringFastLocaleCompareDescriptor, 3>(get_copy_3_2(tpl), rt::zeroed!(integral_constant<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_input_3_5(
    tpl: Ptr<tuple<Input, Input, Input>>,
    function: Ptr<MoveArgumentsForBuiltinClosure_2<{ builtin::StringIndexOf }, Input, Input, Input>>,
    p3: integer_sequence_3<usize>,
) {
    function.call::<StringIndexOfDescriptor, 0>(get_copy_0_tuple(tpl), rt::zeroed!(integral_constant<usize>));
    function.call::<StringIndexOfDescriptor, 1>(get_copy_1_tuple(tpl), rt::zeroed!(integral_constant<usize>));
    function.call::<StringIndexOfDescriptor, 2>(get_copy_2_2(tpl), rt::zeroed!(integral_constant<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_input_2<const N: i32, T: Copy, U: Copy>(
    tpl: Ptr<TupleInputInput>,
    function: Ptr<MoveArgumentsForBuiltinClosure_2<N, T, Input, Input>>,
    p3: integer_sequence_2<usize>,
) where
    StaticCallInterfaceDescriptor<U>: GetRegisterParameter,
{
    function.call::<U, 0>(get_copy_input_input_input_tuple(tpl), rt::zeroed!(integral_constant<usize>));
    function.call::<U, 1>(get_copy_input_input_input_tuple_2(tpl), rt::zeroed!(integral_constant<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_input_0_2<const N: i32, T: Copy>(
    tpl: Ptr<TupleInput>,
    function: Ptr<MoveArgumentsForBuiltinClosure_5<N, Input>>,
    p3: integer_sequence_1,
) {
    function.call::<T>(get_copy_input_input_tuple(tpl), rt::zeroed!(integral_constant<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_input_0<const N: i32, T: Copy, U: Copy>(
    tpl: Ptr<TupleInput>,
    function: Ptr<MoveArgumentsForBuiltinClosure_4<N, T, Input>>,
    p3: integer_sequence_1,
) {
    function.call_input::<U>(get_copy_input_input_tuple(tpl), rt::zeroed!(integral_constant<usize>));
}

pub trait Call<T, arg_auto, U, const N: usize>: Sized {
    unsafe fn call(&self, arg: T, index: integral_constant<usize>);
}

pub trait CallRegister<T>: Sized {
    unsafe fn call(&self, arg: T, index: integral_constant<usize>);
}

rt::forward!(Ptr<TupleI32Input> as TupleForEachWithIndexImpl_3<MoveArgumentsForBuiltinClosureForInNext, Ptr<MoveArgumentsForBuiltinClosureForInNext>>: tuple_for_each_with_index_impl(tpl: Self, function: Ptr<MoveArgumentsForBuiltinClosureForInNext>, p3: integer_sequence_5<usize>) = tuple_for_each_with_index_impl_i32);

impl<const N: i32>
    TupleForEachWithIndexImpl_2<
        MoveArgumentsForBuiltinClosure_3<
            N,
            Handle_2<NativeContext>,
            Ptr<ExternalReference>,
            i32,
            Handle_2<FunctionTemplateInfo>,
        >,
        Ptr<
            MoveArgumentsForBuiltinClosure_3<
                N,
                Handle_2<NativeContext>,
                Ptr<ExternalReference>,
                i32,
                Handle_2<FunctionTemplateInfo>,
            >,
        >,
        (),
    > for Ptr<tuple<ExternalReference, i32, Handle_2<FunctionTemplateInfo>>>
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index_impl(
        tpl: Self,
        function: Ptr<
            MoveArgumentsForBuiltinClosure_3<
                N,
                Handle_2<NativeContext>,
                Ptr<ExternalReference>,
                i32,
                Handle_2<FunctionTemplateInfo>,
            >,
        >,
        p3: integer_sequence_3<usize>,
    ) {
        tuple_for_each_with_index_impl_tuple_3::<
            ExternalReference,
            i32,
            FunctionTemplateInfo,
            N,
            Handle_2<NativeContext>,
            Ptr<ExternalReference>,
            (),
            CallApiCallbackOptimizedDescriptor,
        >(tpl, function, p3)
    }
}

impl<const N: i32>
    TupleForEachWithIndexImpl_2<
        MoveArgumentsForBuiltinClosure_3<N, Input, Handle_2<Name>, TaggedTaggedIndex, Handle_2<FeedbackVector>>,
        Ptr<MoveArgumentsForBuiltinClosure_3<N, Input, Handle_2<Name>, TaggedTaggedIndex, Handle_2<FeedbackVector>>>,
        (),
    > for Ptr<TupleNameTaggedIndex>
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index_impl(
        tpl: Self,
        function: Ptr<
            MoveArgumentsForBuiltinClosure_3<N, Input, Handle_2<Name>, TaggedTaggedIndex, Handle_2<FeedbackVector>>,
        >,
        p3: integer_sequence_3<usize>,
    ) {
        tuple_for_each_with_index_impl_tuple_3::<
            Handle_2<Name>,
            TaggedTaggedIndex,
            FeedbackVector,
            N,
            Input,
            Handle_2<Name>,
            LoadGlobalWithVectorDescriptor,
            LoadGlobalWithVectorDescriptor,
        >(tpl, function, p3)
    }
}

impl<const N: i32, T: Copy>
    TupleForEachWithIndexImpl<
        MoveArgumentsForBuiltinClosure<
            N,
            Handle_2<NativeContext>,
            Handle_2<FeedbackVector>,
            TaggedTaggedIndex,
            Handle_2<HeapObject>,
            TaggedSmi,
        >,
        Ptr<
            MoveArgumentsForBuiltinClosure<
                N,
                Handle_2<NativeContext>,
                Handle_2<FeedbackVector>,
                TaggedTaggedIndex,
                Handle_2<HeapObject>,
                TaggedSmi,
            >,
        >,
        T,
    > for Ptr<TupleFeedbackVectorHeapObject>
where
    StaticCallInterfaceDescriptor<T>: GetRegisterParameter,
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index_impl(
        tpl: Self,
        function: Ptr<
            MoveArgumentsForBuiltinClosure<
                N,
                Handle_2<NativeContext>,
                Handle_2<FeedbackVector>,
                TaggedTaggedIndex,
                Handle_2<HeapObject>,
                TaggedSmi,
            >,
        >,
        p3: integer_sequence_4<usize>,
    ) {
        tuple_for_each_with_index_impl_feedback_vector_2::<N, T>(tpl, function, p3)
    }
}

impl<const N: i32, T: Copy>
    TupleForEachWithIndexImpl<
        MoveArgumentsForBuiltinClosure<
            N,
            Handle_2<NativeContext>,
            Handle_2<FeedbackVector>,
            TaggedTaggedIndex,
            Handle_2<ObjectBoilerplateDescription>,
            TaggedSmi,
        >,
        Ptr<
            MoveArgumentsForBuiltinClosure<
                N,
                Handle_2<NativeContext>,
                Handle_2<FeedbackVector>,
                TaggedTaggedIndex,
                Handle_2<ObjectBoilerplateDescription>,
                TaggedSmi,
            >,
        >,
        T,
    > for Ptr<TupleFeedbackVectorObjectBoilerplateDescription>
where
    StaticCallInterfaceDescriptor<T>: GetRegisterParameter,
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index_impl(
        tpl: Self,
        function: Ptr<
            MoveArgumentsForBuiltinClosure<
                N,
                Handle_2<NativeContext>,
                Handle_2<FeedbackVector>,
                TaggedTaggedIndex,
                Handle_2<ObjectBoilerplateDescription>,
                TaggedSmi,
            >,
        >,
        p3: integer_sequence_4<usize>,
    ) {
        tuple_for_each_with_index_impl_feedback_vector::<ObjectBoilerplateDescription, N, T>(tpl, function, p3)
    }
}

rt::forward!(Ptr<TupleFeedbackVectorString> as TupleForEachWithIndexImpl<MoveArgumentsForBuiltinClosureCreateRegExpLiteral, Ptr<MoveArgumentsForBuiltinClosureCreateRegExpLiteral>, ()>: tuple_for_each_with_index_impl(tpl: Self, function: Ptr<MoveArgumentsForBuiltinClosureCreateRegExpLiteral>, p3: integer_sequence_4<usize>) = tuple_for_each_with_index_impl_feedback_vector::<String, { builtin::CreateRegExpLiteral }, CreateRegExpLiteralDescriptor>);

impl<const N: i32, V: Copy, T: Copy, U: Copy, W: Copy>
    TupleForEachWithIndexImpl<
        MoveArgumentsForBuiltinClosure<N, V, Handle_2<T>, Input, U, Handle_2<FeedbackVector>>,
        Ptr<MoveArgumentsForBuiltinClosure<N, V, Handle_2<T>, Input, U, Handle_2<FeedbackVector>>>,
        W,
    > for Ptr<tuple_4<Handle_2<T>, Input, U, Handle_2<FeedbackVector>>>
where
    StaticCallInterfaceDescriptor<W>: GetRegisterParameter,
    MaglevAssembler: Move<Register, U>,
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index_impl(
        tpl: Self,
        function: Ptr<MoveArgumentsForBuiltinClosure<N, V, Handle_2<T>, Input, U, Handle_2<FeedbackVector>>>,
        p3: integer_sequence_4<usize>,
    ) {
        tuple_for_each_with_index_impl_handle::<T, U, N, V, W>(tpl, function, p3)
    }
}

impl<const N: i32, T: Copy>
    TupleForEachWithIndexImpl_5<
        MoveArgumentsForBuiltinClosure_2<N, Input, Handle_2<ScopeInfo>, u32>,
        Ptr<MoveArgumentsForBuiltinClosure_2<N, Input, Handle_2<ScopeInfo>, u32>>,
        T,
    > for Ptr<TupleScopeInfo>
where
    StaticCallInterfaceDescriptor<T>: GetRegisterParameter,
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index_impl(
        tpl: Self,
        function: Ptr<MoveArgumentsForBuiltinClosure_2<N, Input, Handle_2<ScopeInfo>, u32>>,
        p3: integer_sequence_2<usize>,
    ) {
        tuple_for_each_with_index_impl_scope_info::<N, T>(tpl, function, p3)
    }
}

rt::forward!(Ptr<TupleSharedFunctionInfoFeedbackCell> as TupleForEachWithIndexImpl_5<MoveArgumentsForBuiltinClosureFastNewClosure, Ptr<MoveArgumentsForBuiltinClosureFastNewClosure>, ()>: tuple_for_each_with_index_impl(tpl: Self, function: Ptr<MoveArgumentsForBuiltinClosureFastNewClosure>, p3: integer_sequence_2<usize>) = tuple_for_each_with_index_impl_shared_function_info);

impl<const N: i32, V: Copy, W: Copy, X: Copy, T: Copy, U: Copy, Y: Copy>
    TupleForEachWithIndexImpl_2<
        MoveArgumentsForBuiltinClosure_2<N, V, W, X>,
        Ptr<MoveArgumentsForBuiltinClosure_2<N, V, W, X>>,
        Y,
    > for Ptr<tuple<Register, T, U>>
where
    StaticCallInterfaceDescriptor<Y>: GetRegisterParameter,
    MaglevAssembler: Move<Register, T> + Move<Register, U>,
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index_impl(
        tpl: Self,
        function: Ptr<MoveArgumentsForBuiltinClosure_2<N, V, W, X>>,
        p3: integer_sequence_3<usize>,
    ) {
        tuple_for_each_with_index_impl_register_3::<T, U, N, V, W, X, Y>(tpl, function, p3)
    }
}

rt::forward!(Ptr<TupleRegisterFeedbackVector> as TupleForEachWithIndexImpl<MoveArgumentsForBuiltinClosureLoadICRegister, Ptr<MoveArgumentsForBuiltinClosureLoadICRegister>, ()>: tuple_for_each_with_index_impl(tpl: Self, function: Ptr<MoveArgumentsForBuiltinClosureLoadICRegister>, p3: integer_sequence_4<usize>) = tuple_for_each_with_index_impl_register_4);
rt::forward!(Ptr<TupleRegisterTaggedIndex> as TupleForEachWithIndexImpl_3<MoveArgumentsForBuiltinClosureLoadSuperICRegister, Ptr<MoveArgumentsForBuiltinClosureLoadSuperICRegister>>: tuple_for_each_with_index_impl(tpl: Self, function: Ptr<MoveArgumentsForBuiltinClosureLoadSuperICRegister>, p3: integer_sequence_5<usize>) = tuple_for_each_with_index_impl_register_5);

impl<const N: i32>
    TupleForEachWithIndexImpl_5<
        MoveArgumentsForBuiltinClosure_4<N, Ptr<Register>, Ptr<Register>>,
        Ptr<MoveArgumentsForBuiltinClosure_4<N, Ptr<Register>, Ptr<Register>>>,
        (),
    > for Ptr<TupleRegisterRegister>
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index_impl(
        tpl: Self,
        function: Ptr<MoveArgumentsForBuiltinClosure_4<N, Ptr<Register>, Ptr<Register>>>,
        p3: integer_sequence_2<usize>,
    ) {
        tuple_for_each_with_index_impl_register_2::<N>(tpl, function, p3)
    }
}

impl<const N: i32, T: Copy, Tuple: Copy>
    TupleForEachWithIndexImpl_4<
        MoveArgumentsForBuiltinClosure_5<N, Ptr<T>>,
        Ptr<MoveArgumentsForBuiltinClosure_5<N, Ptr<T>>>,
        (),
    > for Ptr<Tuple>
where
    MoveArgumentsForBuiltinClosure_5<N, Ptr<T>>: CallRegister<T>,
    Self: GetRegister<T>,
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index_impl(
        tpl: Self,
        function: Ptr<MoveArgumentsForBuiltinClosure_5<N, Ptr<T>>>,
        p3: integer_sequence_1,
    ) {
        tuple_for_each_with_index_impl_tuple_0::<Tuple, N, T>(tpl, function, p3)
    }
}

impl<const N: i32, T: Copy>
    TupleForEachWithIndexImpl_4<
        MoveArgumentsForBuiltinClosure_4<N, Handle_2<NativeContext>, Ptr<Register>>,
        Ptr<MoveArgumentsForBuiltinClosure_4<N, Handle_2<NativeContext>, Ptr<Register>>>,
        T,
    > for Ptr<TupleRegister>
where
    StaticCallInterfaceDescriptor<T>: GetRegisterParameter,
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index_impl(
        tpl: Self,
        function: Ptr<MoveArgumentsForBuiltinClosure_4<N, Handle_2<NativeContext>, Ptr<Register>>>,
        p3: integer_sequence_1,
    ) {
        tuple_for_each_with_index_impl_register_0::<N, T>(tpl, function, p3)
    }
}

impl<const N: i32>
    TupleForEachWithIndexImpl_2<
        MoveArgumentsForBuiltinClosure_3<N, Input, Input, i32, i32>,
        Ptr<MoveArgumentsForBuiltinClosure_3<N, Input, Input, i32, i32>>,
        (),
    > for Ptr<tuple<Input, i32, i32>>
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index_impl(
        tpl: Self,
        function: Ptr<MoveArgumentsForBuiltinClosure_3<N, Input, Input, i32, i32>>,
        p3: integer_sequence_3<usize>,
    ) {
        tuple_for_each_with_index_impl::<i32, i32, N, Input, CallForwardVarargsDescriptor>(tpl, function, p3)
    }
}

impl<const N: i32, T: Copy, U: Copy, V: Copy, W: Copy>
    TupleForEachWithIndexImpl_2<
        MoveArgumentsForBuiltinClosure_3<N, T, Input, U, Handle_2<V>>,
        Ptr<MoveArgumentsForBuiltinClosure_3<N, T, Input, U, Handle_2<V>>>,
        W,
    > for Ptr<tuple<Input, U, Handle_2<V>>>
where
    StaticCallInterfaceDescriptor<W>: GetRegisterParameter,
    MaglevAssembler: Move<Register, U>,
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index_impl(
        tpl: Self,
        function: Ptr<MoveArgumentsForBuiltinClosure_3<N, T, Input, U, Handle_2<V>>>,
        p3: integer_sequence_3<usize>,
    ) {
        tuple_for_each_with_index_impl::<U, Handle_2<V>, N, T, W>(tpl, function, p3)
    }
}

rt::forward!(Ptr<tuple<Input, i32, Input>> as TupleForEachWithIndexImpl_2<MoveArgumentsForBuiltinClosureCallWithSpread, Ptr<MoveArgumentsForBuiltinClosureCallWithSpread>, ()>: tuple_for_each_with_index_impl(tpl: Self, function: Ptr<MoveArgumentsForBuiltinClosureCallWithSpread>, p3: integer_sequence_3<usize>) = tuple_for_each_with_index_impl_input_3);

impl<const N: i32>
    TupleForEachWithIndexImpl_5<
        MoveArgumentsForBuiltinClosure_2<N, Input, Input, Ptr<u32>>,
        Ptr<MoveArgumentsForBuiltinClosure_2<N, Input, Input, Ptr<u32>>>,
        (),
    > for Ptr<TupleInputU32>
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index_impl(
        tpl: Self,
        function: Ptr<MoveArgumentsForBuiltinClosure_2<N, Input, Input, Ptr<u32>>>,
        p3: integer_sequence_2<usize>,
    ) {
        tuple_for_each_with_index_impl_input_2_2::<N>(tpl, function, p3)
    }
}

rt::forward!(Ptr<tuple<Input, Handle_2<InternalizedString>, Register>> as TupleForEachWithIndexImpl_2<MoveArgumentsForBuiltinClosureStringEqual, Ptr<MoveArgumentsForBuiltinClosureStringEqual>, ()>: tuple_for_each_with_index_impl(tpl: Self, function: Ptr<MoveArgumentsForBuiltinClosureStringEqual>, p3: integer_sequence_3<usize>) = tuple_for_each_with_index_impl_input_3_2);
rt::forward!(Ptr<TupleInputName> as TupleForEachWithIndexImpl<MoveArgumentsForBuiltinClosureLoadICInput, Ptr<MoveArgumentsForBuiltinClosureLoadICInput>, ()>: tuple_for_each_with_index_impl(tpl: Self, function: Ptr<MoveArgumentsForBuiltinClosureLoadICInput>, p3: integer_sequence_4<usize>) = tuple_for_each_with_index_impl_input_4_3);

impl<const N: i32>
    TupleForEachWithIndexImpl_3<
        MoveArgumentsForBuiltinClosureTaggedIndex<N, Input, Handle_2<Name>, Input>,
        Ptr<MoveArgumentsForBuiltinClosureTaggedIndex<N, Input, Handle_2<Name>, Input>>,
    > for Ptr<TupleInputFeedbackVectorHandleInput>
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index_impl(
        tpl: Self,
        function: Ptr<MoveArgumentsForBuiltinClosureTaggedIndex<N, Input, Handle_2<Name>, Input>>,
        p3: integer_sequence_5<usize>,
    ) {
        tuple_for_each_with_index_impl_input_5::<N>(tpl, function, p3)
    }
}

rt::forward!(Ptr<TupleInputSmi> as TupleForEachWithIndexImpl_5<MoveArgumentsForBuiltinClosure_4<{ builtin::CheckMaglevType }, Input, TaggedSmi>, Ptr<MoveArgumentsForBuiltinClosure_4<{ builtin::CheckMaglevType }, Input, TaggedSmi>>, ()>: tuple_for_each_with_index_impl(tpl: Self, function: Ptr<MoveArgumentsForBuiltinClosure_4<{ builtin::CheckMaglevType }, Input, TaggedSmi>>, p3: integer_sequence_2<usize>) = tuple_for_each_with_index_impl_input_2_3);
rt::forward!(Ptr<TupleInputTaggedIndexTaggedIndex> as TupleForEachWithIndexImpl<MoveArgumentsForBuiltinClosureGetIteratorWithFeedback, Ptr<MoveArgumentsForBuiltinClosureGetIteratorWithFeedback>, ()>: tuple_for_each_with_index_impl(tpl: Self, function: Ptr<MoveArgumentsForBuiltinClosureGetIteratorWithFeedback>, p3: integer_sequence_4<usize>) = tuple_for_each_with_index_impl_input_4_4);

impl<const N: i32>
    TupleForEachWithIndexImpl<
        MoveArgumentsForBuiltinClosure<N, Input, Input, Input, i32, i32>,
        Ptr<MoveArgumentsForBuiltinClosure<N, Input, Input, Input, i32, i32>>,
        (),
    > for Ptr<tuple_4<Input, Input, i32, i32>>
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index_impl(
        tpl: Self,
        function: Ptr<MoveArgumentsForBuiltinClosure<N, Input, Input, Input, i32, i32>>,
        p3: integer_sequence_4<usize>,
    ) {
        tuple_for_each_with_index_impl_input_4_2::<N>(tpl, function, p3)
    }
}

rt::forward!(Ptr<tuple_4<Input, Input, i32, i32>> as TupleForEachWithIndexImpl<MoveArgumentsForBuiltinClosureConstructWithFeedback, Ptr<MoveArgumentsForBuiltinClosureConstructWithFeedback>, ()>: tuple_for_each_with_index_impl(tpl: Self, function: Ptr<MoveArgumentsForBuiltinClosureConstructWithFeedback>, p3: integer_sequence_4<usize>) = tuple_for_each_with_index_impl_input_4_5);

impl<const N: i32, V: Copy, T: Copy, W: Copy, U: Copy, X: Copy>
    TupleForEachWithIndexImpl<
        MoveArgumentsForBuiltinClosure<N, V, Input, Input, T, W>,
        Ptr<MoveArgumentsForBuiltinClosure<N, V, Input, Input, T, W>>,
        X,
    > for Ptr<tuple_4<Input, Input, T, Handle_2<U>>>
where
    StaticCallInterfaceDescriptor<X>: GetRegisterParameter,
    MaglevAssembler: Move<Register, T>,
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index_impl(
        tpl: Self,
        function: Ptr<MoveArgumentsForBuiltinClosure<N, V, Input, Input, T, W>>,
        p3: integer_sequence_4<usize>,
    ) {
        tuple_for_each_with_index_impl_input_4::<T, U, N, V, W, X>(tpl, function, p3)
    }
}

rt::forward!(Ptr<TupleInputTaggedIndexTagged> as TupleForEachWithIndexImpl_3<MoveArgumentsForBuiltinClosureConstructWithSpreadWithFeedback, Ptr<MoveArgumentsForBuiltinClosureConstructWithSpreadWithFeedback>>: tuple_for_each_with_index_impl(tpl: Self, function: Ptr<MoveArgumentsForBuiltinClosureConstructWithSpreadWithFeedback>, p3: integer_sequence_5<usize>) = tuple_for_each_with_index_impl_input_5_3);
rt::forward!(Ptr<TupleInputFeedbackVectorHandleName> as TupleForEachWithIndexImpl_3<MoveArgumentsForBuiltinClosureLoadSuperICInput, Ptr<MoveArgumentsForBuiltinClosureLoadSuperICInput>>: tuple_for_each_with_index_impl(tpl: Self, function: Ptr<MoveArgumentsForBuiltinClosureLoadSuperICInput>, p3: integer_sequence_5<usize>) = tuple_for_each_with_index_impl_input_5_4);
rt::forward!(Ptr<tuple<Input, Input, Register>> as TupleForEachWithIndexImpl_2<MoveArgumentsForBuiltinClosure_2<{ builtin::StringEqual }, Input, Input, Register>, Ptr<MoveArgumentsForBuiltinClosure_2<{ builtin::StringEqual }, Input, Input, Register>>, ()>: tuple_for_each_with_index_impl(tpl: Self, function: Ptr<MoveArgumentsForBuiltinClosure_2<{ builtin::StringEqual }, Input, Input, Register>>, p3: integer_sequence_3<usize>) = tuple_for_each_with_index_impl_input_3_3);
rt::forward!(Ptr<tuple<Input, Input, TaggedSmi>> as TupleForEachWithIndexImpl_2<MoveArgumentsForBuiltinClosureDeleteProperty, Ptr<MoveArgumentsForBuiltinClosureDeleteProperty>, ()>: tuple_for_each_with_index_impl(tpl: Self, function: Ptr<MoveArgumentsForBuiltinClosureDeleteProperty>, p3: integer_sequence_3<usize>) = tuple_for_each_with_index_impl_input_3_4);

impl<const N: i32>
    TupleForEachWithIndexImpl_3<
        MoveArgumentsForBuiltinClosureTaggedIndex<N, Input, Input, Input>,
        Ptr<MoveArgumentsForBuiltinClosureTaggedIndex<N, Input, Input, Input>>,
    > for Ptr<TupleInputFeedbackVectorHandleInput_2>
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index_impl(
        tpl: Self,
        function: Ptr<MoveArgumentsForBuiltinClosureTaggedIndex<N, Input, Input, Input>>,
        p3: integer_sequence_5<usize>,
    ) {
        tuple_for_each_with_index_impl_input_5_2::<N>(tpl, function, p3)
    }
}

rt::forward!(Ptr<TupleInputTaggedIndexTagged_2> as TupleForEachWithIndexImpl_3<MoveArgumentsForBuiltinClosureDefineKeyedOwnIC, Ptr<MoveArgumentsForBuiltinClosureDefineKeyedOwnIC>>: tuple_for_each_with_index_impl(tpl: Self, function: Ptr<MoveArgumentsForBuiltinClosureDefineKeyedOwnIC>, p3: integer_sequence_5<usize>) = tuple_for_each_with_index_impl_input_5_5);
rt::forward!(Ptr<tuple_4<Input, Input, Input, Input>> as TupleForEachWithIndexImpl<MoveArgumentsForBuiltinClosureStringFastLocaleCompare, Ptr<MoveArgumentsForBuiltinClosureStringFastLocaleCompare>, ()>: tuple_for_each_with_index_impl(tpl: Self, function: Ptr<MoveArgumentsForBuiltinClosureStringFastLocaleCompare>, p3: integer_sequence_4<usize>) = tuple_for_each_with_index_impl_input_4_6);
rt::forward!(Ptr<tuple<Input, Input, Input>> as TupleForEachWithIndexImpl_2<MoveArgumentsForBuiltinClosure_2<{ builtin::StringIndexOf }, Input, Input, Input>, Ptr<MoveArgumentsForBuiltinClosure_2<{ builtin::StringIndexOf }, Input, Input, Input>>, ()>: tuple_for_each_with_index_impl(tpl: Self, function: Ptr<MoveArgumentsForBuiltinClosure_2<{ builtin::StringIndexOf }, Input, Input, Input>>, p3: integer_sequence_3<usize>) = tuple_for_each_with_index_impl_input_3_5);

impl<const N: i32, T: Copy, U: Copy>
    TupleForEachWithIndexImpl_5<
        MoveArgumentsForBuiltinClosure_2<N, T, Input, Input>,
        Ptr<MoveArgumentsForBuiltinClosure_2<N, T, Input, Input>>,
        U,
    > for Ptr<TupleInputInput>
where
    StaticCallInterfaceDescriptor<U>: GetRegisterParameter,
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index_impl(
        tpl: Self,
        function: Ptr<MoveArgumentsForBuiltinClosure_2<N, T, Input, Input>>,
        p3: integer_sequence_2<usize>,
    ) {
        tuple_for_each_with_index_impl_input_2::<N, T, U>(tpl, function, p3)
    }
}

impl<const N: i32, T: Copy>
    TupleForEachWithIndexImpl_4<
        MoveArgumentsForBuiltinClosure_5<N, Input>,
        Ptr<MoveArgumentsForBuiltinClosure_5<N, Input>>,
        T,
    > for Ptr<TupleInput>
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index_impl(
        tpl: Self,
        function: Ptr<MoveArgumentsForBuiltinClosure_5<N, Input>>,
        p3: integer_sequence_1,
    ) {
        tuple_for_each_with_index_impl_input_0_2::<N, T>(tpl, function, p3)
    }
}

impl<const N: i32, T: Copy, U: Copy>
    TupleForEachWithIndexImpl_4<
        MoveArgumentsForBuiltinClosure_4<N, T, Input>,
        Ptr<MoveArgumentsForBuiltinClosure_4<N, T, Input>>,
        U,
    > for Ptr<TupleInput>
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index_impl(
        tpl: Self,
        function: Ptr<MoveArgumentsForBuiltinClosure_4<N, T, Input>>,
        p3: integer_sequence_1,
    ) {
        tuple_for_each_with_index_impl_input_0::<N, T, U>(tpl, function, p3)
    }
}

pub trait TupleSliceImplRegister<T, U, V, W, X>: Sized {
    unsafe fn tuple_slice_impl(tpl: Self, p2: integer_sequence_5<usize>) -> tuple_5<T, U, V, W, X>;
}

pub trait TupleSliceImpl<T, const N: usize, U>: Sized {
    unsafe fn tuple_slice_impl(tpl: Self, p2: integer_sequence_1) -> T;
}

pub trait TupleSliceImplExternalReference<T, U, V>: Sized {
    unsafe fn tuple_slice_impl(tpl: Self, p2: integer_sequence_3<usize>) -> tuple<T, U, V>;
}

pub trait TupleSliceImpl_2<T, U, V, W>: Sized {
    unsafe fn tuple_slice_impl(tpl: Self, p2: integer_sequence_4<usize>) -> tuple_4<T, U, V, W>;
}

/// Get the first N elements from a tuple.
#[inline]
pub unsafe fn tuple_head<T: Copy, U: Copy, V: Copy>(tpl: Ptr<T>) -> U
where
    Ptr<T>: TupleSliceImpl<U, 0, V>,
{
    <Ptr<T> as TupleSliceImpl<U, 0, V>>::tuple_slice_impl(tpl, rt::zeroed!(integer_sequence_1))
}

#[inline]
pub unsafe fn tuple_head_2<T: Copy, U: Copy, V: Copy>(tpl: Ptr<T>) -> T
where
    T: NewScopeInfo<U, V>,
    Ptr<T>: Get<U, V> + Get_2<V, U>,
{
    tuple_slice_impl_tuple_2::<_, U, V>(tpl, rt::zeroed!(integer_sequence_2<usize>))
}

#[inline]
pub unsafe fn tuple_head_3<T: Copy, U: Copy, V: Copy, W: Copy>(tpl: Ptr<T>) -> tuple<U, V, W>
where
    Ptr<T>: TupleSliceImplExternalReference<U, V, W>,
{
    <Ptr<T> as TupleSliceImplExternalReference<U, V, W>>::tuple_slice_impl(tpl, rt::zeroed!(integer_sequence_3<usize>))
}

#[inline]
pub unsafe fn tuple_head_4<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(tpl: Ptr<T>) -> tuple_4<U, V, W, X>
where
    Ptr<T>: TupleSliceImpl_2<U, V, W, X>,
{
    <Ptr<T> as TupleSliceImpl_2<U, V, W, X>>::tuple_slice_impl(tpl, rt::zeroed!(integer_sequence_4<usize>))
}

#[inline]
pub unsafe fn tuple_head_5<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(tpl: Ptr<T>) -> tuple_5<U, V, W, X, Y>
where
    Ptr<T>: TupleSliceImplRegister<U, V, W, X, Y>,
{
    <Ptr<T> as TupleSliceImplRegister<U, V, W, X, Y>>::tuple_slice_impl(tpl, rt::zeroed!(integer_sequence_5<usize>))
}

impl<U: Copy, T: Copy, V: Copy> TupleHead<U, 1, V, ()> for Ptr<T>
where
    Self: TupleSliceImpl<U, 0, V>,
{
    #[inline(always)]
    unsafe fn tuple_head(tpl: Self) -> U { tuple_head::<T, U, V>(tpl) }
}

impl<T: Copy, U: Copy, V: Copy> TupleHead<T, 2, U, V> for Ptr<T>
where
    T: NewScopeInfo<U, V>,
    Self: Get<U, V> + Get_2<V, U>,
{
    #[inline(always)]
    unsafe fn tuple_head(tpl: Self) -> T { tuple_head_2::<T, U, V>(tpl) }
}

impl<U: Copy, V: Copy, W: Copy, T: Copy> TupleHead<tuple<U, V, W>, 3, (), ()> for Ptr<T>
where
    Self: TupleSliceImplExternalReference<U, V, W>,
{
    #[inline(always)]
    unsafe fn tuple_head(tpl: Self) -> tuple<U, V, W> { tuple_head_3::<T, U, V, W>(tpl) }
}

pub trait TupleSliceImplRegisterMove<T, U, V, const N: usize>: Sized {
    unsafe fn tuple_slice_impl(tpl: Self, p2: integer_sequence_3<usize>) -> tuple<T, U, V>;
}

pub trait TupleSliceImplNativeContext<T, const N: usize>: Sized {
    unsafe fn tuple_slice_impl(tpl: Self, p2: integer_sequence_2<usize>) -> T;
}

/// Drop the first N elements from a tuple.
#[inline]
pub unsafe fn tuple_drop<const N: usize, T: Copy, U: Copy, V: Copy>(tpl: Ptr<T>) -> U
where
    Ptr<T>: TupleSliceImpl<U, N, V>,
{
    <Ptr<T> as TupleSliceImpl<U, N, V>>::tuple_slice_impl(tpl, rt::zeroed!(integer_sequence_1))
}

#[inline]
pub unsafe fn tuple_drop_tuple_2<const N: usize, T: Copy, U: Copy, V: Copy, W: Copy>(tpl: Ptr<T>) -> tuple<U, V, W>
where
    Ptr<T>: TupleSliceImplRegisterMove<U, V, W, N>,
{
    <Ptr<T> as TupleSliceImplRegisterMove<U, V, W, N>>::tuple_slice_impl(tpl, rt::zeroed!(integer_sequence_3<usize>))
}

#[inline]
pub unsafe fn tuple_drop_tuple<const N: usize, T: Copy, U: Copy>(tpl: Ptr<T>) -> U
where
    Ptr<T>: TupleSliceImplNativeContext<U, N>,
{
    <Ptr<T> as TupleSliceImplNativeContext<U, N>>::tuple_slice_impl(tpl, rt::zeroed!(integer_sequence_2<usize>))
}

#[inline]
pub unsafe fn tuple_drop_move<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    tpl: Ptr<tuple_5<Ptr<T>, Ptr<U>, Ptr<V>, Ptr<W>, Ptr<X>>>,
) -> tuple_4<U, V, W, X> {
    tuple_slice_impl_move_4(tpl, rt::zeroed!(integer_sequence_4<usize>))
}

#[inline]
pub unsafe fn tuple_drop_input<T: Copy, U: Copy, V: Copy, W: Copy>(
    tpl: Ptr<tuple_7<Ptr<Input>, Ptr<T>, Ptr<Input>, Ptr<U>, Ptr<U>, Ptr<V>, Ptr<W>>>,
) -> tuple_6<T, Input, U, U, V, W> {
    tuple_slice_impl_input_move_6(tpl, rt::zeroed!(integer_sequence_6))
}

#[inline]
pub unsafe fn tuple_drop_input_2<T: Copy, U: Copy, V: Copy>(
    tpl: Ptr<tuple_6<Ptr<Input>, Ptr<T>, Ptr<U>, Ptr<V>, Ptr<TaggedTaggedIndex>, Ptr<Handle_2<FeedbackVector>>>>,
) -> tuple_5<T, U, V, TaggedTaggedIndex, Handle_2<FeedbackVector>> {
    tuple_slice_impl_input_move_5(tpl, rt::zeroed!(integer_sequence_5<usize>))
}

#[inline]
pub unsafe fn tuple_drop_input_3(tpl: Ptr<TupleInputMoveInputInput>) -> TupleInputTaggedIndexTaggedI32 {
    tuple_slice_impl_input_move_7(tpl, rt::zeroed!(integer_sequence_7<usize>))
}

impl<T: Copy, const N: usize, U: Copy, V: Copy> TupleDrop<TupleI32IotaView<transform_view<T>>, N, V> for Ptr<U>
where
    Self: TupleSliceImpl<TupleI32IotaView<transform_view<T>>, N, V>,
{
    #[inline(always)]
    unsafe fn tuple_drop(tpl: Self) -> TupleI32IotaView<transform_view<T>> {
        tuple_drop::<N, U, TupleI32IotaView<transform_view<T>>, V>(tpl)
    }
}

impl<const N: usize, T: Copy> TupleDrop<TupleRegister, N, ()> for Ptr<T>
where
    Self: TupleSliceImpl<TupleRegister, N, ()>,
{
    #[inline(always)]
    unsafe fn tuple_drop(tpl: Self) -> TupleRegister { tuple_drop::<N, T, TupleRegister, ()>(tpl) }
}

rt::forward!(Ptr<tuple_1<Ptr<XMMRegister>>> as TupleDrop<TupleXMMRegister, 0, ()>: tuple_drop(tpl: Self) -> TupleXMMRegister = tuple_drop::<0, tuple_1<Ptr<XMMRegister>>, TupleXMMRegister, ()>);

impl<const N: usize, T: Copy> TupleDrop<TupleInput, N, ()> for Ptr<T>
where
    Self: TupleSliceImpl<TupleInput, N, ()>,
{
    #[inline(always)]
    unsafe fn tuple_drop(tpl: Self) -> TupleInput { tuple_drop::<N, T, TupleInput, ()>(tpl) }
}

impl<T: Copy> TupleDrop<TupleV<V<T>>, 1, ()> for Ptr<TupleBoolV<V<T>>> {
    #[inline(always)]
    unsafe fn tuple_drop(tpl: Self) -> TupleV<V<T>> { tuple_drop::<1, TupleBoolV<V<T>>, TupleV<V<T>>, ()>(tpl) }
}

impl<T: Copy, U: Copy> TupleDrop<TupleHandle<Handle_2<FeedbackVector>>, 5, ()>
    for Ptr<tuple_6<T, Input, Input, Input, U, Handle_2<FeedbackVector>>>
{
    #[inline(always)]
    unsafe fn tuple_drop(tpl: Self) -> TupleHandle<Handle_2<FeedbackVector>> {
        tuple_drop::<
            5,
            tuple_6<T, Input, Input, Input, U, Handle_2<FeedbackVector>>,
            TupleHandle<Handle_2<FeedbackVector>>,
            (),
        >(tpl)
    }
}

impl<U: Copy, V: Copy, W: Copy, const N: usize, T: Copy> TupleDrop<tuple<U, V, W>, N, ()> for Ptr<T>
where
    Self: TupleSliceImplRegisterMove<U, V, W, N>,
{
    #[inline(always)]
    unsafe fn tuple_drop(tpl: Self) -> tuple<U, V, W> { tuple_drop_tuple_2::<N, T, U, V, W>(tpl) }
}

rt::forward!(Ptr<tuple_2<Ptr<Register>, Ptr<Register>>> as TupleDrop<TupleRegisterRegister, 0, ()>: tuple_drop(tpl: Self) -> TupleRegisterRegister = tuple_drop_tuple::<0, tuple_2<Ptr<Register>, Ptr<Register>>, TupleRegisterRegister>);
rt::forward!(Ptr<tuple_2<Ptr<Input>, Ptr<TaggedSmi>>> as TupleDrop<TupleInputSmi, 0, ()>: tuple_drop(tpl: Self) -> TupleInputSmi = tuple_drop_tuple::<0, tuple_2<Ptr<Input>, Ptr<TaggedSmi>>, TupleInputSmi>);

impl<T: Copy> TupleDrop<TupleInputInput, 1, ()> for Ptr<tuple<Ptr<T>, Ptr<Input>, Ptr<Input>>> {
    #[inline(always)]
    unsafe fn tuple_drop(tpl: Self) -> TupleInputInput {
        tuple_drop_tuple::<1, tuple<Ptr<T>, Ptr<Input>, Ptr<Input>>, TupleInputInput>(tpl)
    }
}

rt::forward!(Ptr<tuple<Ptr<Input>, Ptr<Handle_2<ScopeInfo>>, Ptr<u32>>> as TupleDrop<TupleScopeInfo, 1, ()>: tuple_drop(tpl: Self) -> TupleScopeInfo = tuple_drop_tuple::<1, tuple<Ptr<Input>, Ptr<Handle_2<ScopeInfo>>, Ptr<u32>>, TupleScopeInfo>);
rt::forward!(Ptr<TupleInputMoveSharedFunctionInfo> as TupleDrop<TupleSharedFunctionInfoFeedbackCell, 1, ()>: tuple_drop(tpl: Self) -> TupleSharedFunctionInfoFeedbackCell = tuple_drop_tuple::<1, TupleInputMoveSharedFunctionInfo, TupleSharedFunctionInfoFeedbackCell>);
rt::forward!(Ptr<tuple<Ptr<Input>, Ptr<Input>, Ptr<u32>>> as TupleDrop<TupleInputU32, 1, ()>: tuple_drop(tpl: Self) -> TupleInputU32 = tuple_drop_tuple::<1, tuple<Ptr<Input>, Ptr<Input>, Ptr<u32>>, TupleInputU32>);

impl<T: Copy, const N: usize, U: Copy> TupleDrop<TupleFeedbackVectorFeedbackVector<transform_view<T>>, N, ()> for Ptr<U>
where
    Self: TupleSliceImplNativeContext<TupleFeedbackVectorFeedbackVector<transform_view<T>>, N>,
{
    #[inline(always)]
    unsafe fn tuple_drop(tpl: Self) -> TupleFeedbackVectorFeedbackVector<transform_view<T>> {
        tuple_drop_tuple::<N, U, TupleFeedbackVectorFeedbackVector<transform_view<T>>>(tpl)
    }
}

pub trait TupleForEachWithIndexImpl_3<T, Function>: Sized {
    unsafe fn tuple_for_each_with_index_impl(tpl: Self, function: Function, p3: integer_sequence_5<usize>);
}

pub trait TupleForEachWithIndexImpl_2<T, Function, U>: Sized {
    unsafe fn tuple_for_each_with_index_impl(tpl: Self, function: Function, p3: integer_sequence_3<usize>);
}

pub trait TupleForEachWithIndexImpl<T, Function, U>: Sized {
    unsafe fn tuple_for_each_with_index_impl(tpl: Self, function: Function, p3: integer_sequence_4<usize>);
}

pub trait TupleForEachWithIndexImpl_5<T, Function, U>: Sized {
    unsafe fn tuple_for_each_with_index_impl(tpl: Self, function: Function, p3: integer_sequence_2<usize>);
}

pub trait TupleForEachWithIndexImpl_4<T, Function, U>: Sized {
    unsafe fn tuple_for_each_with_index_impl(tpl: Self, function: Function, p3: integer_sequence_1);
}

/// Calls `function(v, i)` for each `v` in the tuple, with index `i`. The index
/// `i` is passed as an std::integral_constant<size_t>, rather than a raw size_t,
/// to allow it to be used
#[inline]
pub unsafe fn tuple_for_each_with_index_5<Function: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    tpl: Ptr<tuple_5<T, U, V, W, X>>,
    function: Ptr<Function>,
) where
    Ptr<tuple_5<T, U, V, W, X>>: TupleForEachWithIndexImpl_3<Function, Ptr<Function>>,
{
    <Ptr<tuple_5<T, U, V, W, X>> as TupleForEachWithIndexImpl_3<Function, Ptr<Function>>>::tuple_for_each_with_index_impl(tpl, function, rt::zeroed!(integer_sequence_5<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_3<Function: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
    tpl: Ptr<tuple<T, U, V>>,
    function: Ptr<Function>,
) where
    Ptr<tuple<T, U, V>>: TupleForEachWithIndexImpl_2<Function, Ptr<Function>, W>,
{
    <Ptr<tuple<T, U, V>> as TupleForEachWithIndexImpl_2<Function, Ptr<Function>, W>>::tuple_for_each_with_index_impl(
        tpl,
        function,
        rt::zeroed!(integer_sequence_3<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_4<Function: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    tpl: Ptr<tuple_4<T, U, V, W>>,
    function: Ptr<Function>,
) where
    Ptr<tuple_4<T, U, V, W>>: TupleForEachWithIndexImpl<Function, Ptr<Function>, X>,
{
    <Ptr<tuple_4<T, U, V, W>> as TupleForEachWithIndexImpl<Function, Ptr<Function>, X>>::tuple_for_each_with_index_impl(
        tpl,
        function,
        rt::zeroed!(integer_sequence_4<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index<Function: Copy, T: Copy, U: Copy>(tpl: Ptr<T>, function: Ptr<Function>)
where
    Ptr<T>: TupleForEachWithIndexImpl_5<Function, Ptr<Function>, U>,
{
    <Ptr<T> as TupleForEachWithIndexImpl_5<Function, Ptr<Function>, U>>::tuple_for_each_with_index_impl(
        tpl,
        function,
        rt::zeroed!(integer_sequence_2<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_2<Function: Copy, T: Copy, U: Copy>(tpl: Ptr<T>, function: Ptr<Function>)
where
    Ptr<T>: TupleForEachWithIndexImpl_4<Function, Ptr<Function>, U>,
{
    <Ptr<T> as TupleForEachWithIndexImpl_4<Function, Ptr<Function>, U>>::tuple_for_each_with_index_impl(
        tpl,
        function,
        rt::zeroed!(integer_sequence_1),
    );
}

impl<Function: Copy, T: Copy, U: Copy, V: Copy, W: Copy> TupleForEachWithIndex<Function, W> for Ptr<tuple<T, U, V>>
where
    Self: TupleForEachWithIndexImpl_2<Function, Ptr<Function>, W>,
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index(tpl: Self, function: Ptr<Function>) {
        tuple_for_each_with_index_3::<Function, T, U, V, W>(tpl, function)
    }
}

impl<const N: i32, T: Copy>
    TupleForEachWithIndex<MoveArgumentsForBuiltinClosure_2<N, Input, Handle_2<ScopeInfo>, u32>, T>
    for Ptr<TupleScopeInfo>
where
    StaticCallInterfaceDescriptor<T>: GetRegisterParameter,
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index(
        tpl: Self,
        function: Ptr<MoveArgumentsForBuiltinClosure_2<N, Input, Handle_2<ScopeInfo>, u32>>,
    ) {
        tuple_for_each_with_index::<
            MoveArgumentsForBuiltinClosure_2<N, Input, Handle_2<ScopeInfo>, u32>,
            TupleScopeInfo,
            T,
        >(tpl, function)
    }
}

rt::forward!(Ptr<TupleSharedFunctionInfoFeedbackCell> as TupleForEachWithIndex<MoveArgumentsForBuiltinClosureFastNewClosure, ()>: tuple_for_each_with_index(tpl: Self, function: Ptr<MoveArgumentsForBuiltinClosureFastNewClosure>) = tuple_for_each_with_index::<MoveArgumentsForBuiltinClosureFastNewClosure, TupleSharedFunctionInfoFeedbackCell, ()>);

impl<const N: i32> TupleForEachWithIndex<MoveArgumentsForBuiltinClosure_4<N, Ptr<Register>, Ptr<Register>>, ()>
    for Ptr<TupleRegisterRegister>
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index(
        tpl: Self,
        function: Ptr<MoveArgumentsForBuiltinClosure_4<N, Ptr<Register>, Ptr<Register>>>,
    ) {
        tuple_for_each_with_index::<
            MoveArgumentsForBuiltinClosure_4<N, Ptr<Register>, Ptr<Register>>,
            TupleRegisterRegister,
            (),
        >(tpl, function)
    }
}

impl<const N: i32> TupleForEachWithIndex<MoveArgumentsForBuiltinClosure_2<N, Input, Input, Ptr<u32>>, ()>
    for Ptr<TupleInputU32>
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index(
        tpl: Self,
        function: Ptr<MoveArgumentsForBuiltinClosure_2<N, Input, Input, Ptr<u32>>>,
    ) {
        tuple_for_each_with_index::<MoveArgumentsForBuiltinClosure_2<N, Input, Input, Ptr<u32>>, TupleInputU32, ()>(
            tpl, function,
        )
    }
}

rt::forward!(Ptr<TupleInputSmi> as TupleForEachWithIndex<MoveArgumentsForBuiltinClosure_4<{ builtin::CheckMaglevType }, Input, TaggedSmi>, ()>: tuple_for_each_with_index(tpl: Self, function: Ptr<MoveArgumentsForBuiltinClosure_4<{ builtin::CheckMaglevType }, Input, TaggedSmi>>) = tuple_for_each_with_index::<MoveArgumentsForBuiltinClosure_4<{ builtin::CheckMaglevType }, Input, TaggedSmi>, TupleInputSmi, ()>);

impl<const N: i32, T: Copy, U: Copy> TupleForEachWithIndex<MoveArgumentsForBuiltinClosure_2<N, T, Input, Input>, U>
    for Ptr<TupleInputInput>
where
    StaticCallInterfaceDescriptor<U>: GetRegisterParameter,
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index(
        tpl: Self,
        function: Ptr<MoveArgumentsForBuiltinClosure_2<N, T, Input, Input>>,
    ) {
        tuple_for_each_with_index::<MoveArgumentsForBuiltinClosure_2<N, T, Input, Input>, TupleInputInput, U>(
            tpl, function,
        )
    }
}

impl<T: Copy, U: Copy> TupleForEachWithIndex<T, U> for Ptr<TupleRegister>
where
    Self: TupleForEachWithIndexImpl_4<T, Ptr<T>, U>,
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index(tpl: Self, function: Ptr<T>) {
        tuple_for_each_with_index_2::<T, TupleRegister, U>(tpl, function)
    }
}

rt::forward!(Ptr<TupleXMMRegister> as TupleForEachWithIndex<MoveArgumentsForBuiltinClosure_5<{ builtin::NewHeapNumber }, Ptr<XMMRegister>>, ()>: tuple_for_each_with_index(tpl: Self, function: Ptr<MoveArgumentsForBuiltinClosure_5<{ builtin::NewHeapNumber }, Ptr<XMMRegister>>>) = tuple_for_each_with_index_2::<MoveArgumentsForBuiltinClosure_5<{ builtin::NewHeapNumber }, Ptr<XMMRegister>>, TupleXMMRegister, ()>);

impl<T: Copy, U: Copy> TupleForEachWithIndex<T, U> for Ptr<TupleInput>
where
    Self: TupleForEachWithIndexImpl_4<T, Ptr<T>, U>,
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index(tpl: Self, function: Ptr<T>) {
        tuple_for_each_with_index_2::<T, TupleInput, U>(tpl, function)
    }
}

/// Find SearchT in Ts. SearchT must be present at most once in Ts, and returns
/// sizeof...(Ts) if not found.
pub const INDEX_OF_TYPE_V: usize = 1;

pub const INDEX_OF_TYPE_V_2: usize = 0;

pub const INDEX_OF_TYPE_V_3: usize = 2;

pub const INDEX_OF_TYPE_V_BUILTIN_CONTINUATION_FRAME_DATA: usize = 3;
