// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/template-utils.h

use crate::lib::tuple::{
    TupleHandle, get_copy_0, get_copy_0_3, get_copy_0_5, get_copy_0_tuple, get_copy_0_tuple_3, get_copy_1,
    get_copy_1_11, get_copy_1_3, get_copy_1_5, get_copy_1_move, get_copy_1_move_2, get_copy_1_tuple,
    get_copy_1_tuple_3, get_copy_2_2, get_copy_2_4, get_copy_2_5, get_copy_2_7, get_copy_2_8, get_copy_2_move,
    get_copy_2_tuple, get_copy_3_2, get_copy_3_3, get_copy_3_5, get_copy_3_move, get_copy_3_tuple, get_copy_4_3,
    get_copy_4_move, get_copy_4_tuple, get_copy_5_2, get_copy_tuple_2, tuple, tuple_1_2, tuple_2, tuple_4, tuple_5,
    tuple_6, tuple_7,
};
use crate::lib::type_traits::integral_constant;
use crate::lib::utility::{
    integer_sequence, integer_sequence_1, integer_sequence_2, integer_sequence_4, integer_sequence_5,
};
use crate::src::handles::handles::Handle;
#[cfg(feature = "v8")]
use crate::builtin_definitions::builtin;
#[cfg(feature = "v8")]
use crate::lib::ranges::transform_view;
#[cfg(feature = "v8")]
use crate::lib::tuple::{
    TupleFeedbackVectorFeedbackVector, TupleFeedbackVectorHeapObject, TupleFeedbackVectorObjectBoilerplateDescription,
    TupleFeedbackVectorString, TupleI32Input, TupleI32InputFeedbackVector, TupleInputFeedbackVector,
    TupleInputFeedbackVectorHandleI32, TupleInputFeedbackVectorHandleInput, TupleInputFeedbackVectorHandleInput_2,
    TupleInputFeedbackVectorHandleName, TupleInputMoveFeedbackVector, TupleInputMoveSharedFunctionInfo, TupleInputName,
    TupleInputTaggedIndexInput, TupleInputTaggedIndexTagged, TupleInputTaggedIndexTaggedI32,
    TupleInputTaggedIndexTaggedIndex, TupleInputTaggedIndexTaggedTaggedIndex, TupleInputTaggedIndexTagged_2,
    TupleNameInput, TupleNameTaggedIndex, TupleRegisterFeedbackVector, TupleRegisterTaggedIndex,
    TupleSharedFunctionInfoInput, get_copy_input, get_copy_move_1, get_copy_move_2, get_copy_move_3, get_copy_move_4,
    get_copy_move_5, get_copy_move_6,
};
#[cfg(feature = "v8")]
use crate::src::codegen::external_reference::ExternalReference;
#[cfg(feature = "v8")]
use crate::src::codegen::interface_descriptors::{
    CallForwardVarargsDescriptor, CallTrampolineDescriptor, DeletePropertyDescriptor, FastNewClosureDescriptor,
    StoreWithVectorDescriptor, StringEqualDescriptor,
};
#[cfg(feature = "v8")]
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
#[cfg(feature = "v8")]
use crate::src::copies::base::template_utils;
#[cfg(feature = "v8")]
use crate::src::copies::base::template_utils::{
    tuple_for_each_with_index_impl_i32, tuple_for_each_with_index_impl_input_2_2,
    tuple_for_each_with_index_impl_input_4_3, tuple_for_each_with_index_impl_input_5,
    tuple_for_each_with_index_impl_input_5_2, tuple_for_each_with_index_impl_input_5_3,
    tuple_for_each_with_index_impl_name, tuple_for_each_with_index_impl_register_5,
    tuple_for_each_with_index_impl_shared_function_info, tuple_for_each_with_index_register,
    tuple_for_each_with_index_register_2, tuple_slice_impl_0_i32, tuple_slice_impl_0_input_4,
    tuple_slice_impl_0_input_5, tuple_slice_impl_0_input_5_2, tuple_slice_impl_1_4, tuple_slice_impl_4,
    tuple_slice_impl_5,
};
#[cfg(feature = "v8")]
use crate::src::copies::lib::tuple::{
    TupleInput, TupleInputInput, TupleInputSmi, TupleInputU32, TupleRegister, TupleRegisterRegister, TupleScopeInfo,
    TupleSharedFunctionInfoFeedbackCell, TupleXMMRegister, get_copy_input_input_input_tuple,
    get_copy_input_input_input_tuple_2, get_copy_input_input_tuple, get_copy_input_u32_0, get_copy_input_u32_1,
};
#[cfg(feature = "v8")]
use crate::src::copies::lib::utility::integer_sequence_6;
#[cfg(feature = "v8")]
use crate::src::gen_::intl_wasm::interface_descriptors::{CreateRegExpLiteralDescriptor, ToNumericDescriptor};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_assembler::{
    MoveArgumentsForBuiltinClosure, MoveArgumentsForBuiltinClosureConstructWithSpreadWithFeedback,
    MoveArgumentsForBuiltinClosureCreateRegExpLiteral, MoveArgumentsForBuiltinClosureDefineKeyedOwnIC,
    MoveArgumentsForBuiltinClosureDeleteProperty, MoveArgumentsForBuiltinClosureFastNewClosure,
    MoveArgumentsForBuiltinClosureForInNext, MoveArgumentsForBuiltinClosureGetIteratorWithFeedback,
    MoveArgumentsForBuiltinClosureGetTemplateObject, MoveArgumentsForBuiltinClosureKeyedLoadIC,
    MoveArgumentsForBuiltinClosureLoadICInput, MoveArgumentsForBuiltinClosureLoadICRegister,
    MoveArgumentsForBuiltinClosureLoadSuperICInput, MoveArgumentsForBuiltinClosureLoadSuperICRegister,
    MoveArgumentsForBuiltinClosureStoreGlobalIC, MoveArgumentsForBuiltinClosureStringEqual,
    MoveArgumentsForBuiltinClosureStringFastLocaleCompare, MoveArgumentsForBuiltinClosureTaggedIndex,
    MoveArgumentsForBuiltinClosure_2, MoveArgumentsForBuiltinClosure_3, MoveArgumentsForBuiltinClosure_4,
    MoveArgumentsForBuiltinClosure_5, TupleDrop, TupleForEachWithIndex, TupleForEachWithIndexName,
    TupleForEachWithIndex_2, TupleHead,
};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{ArgsFromToClosure, Construct, ConstructWithSpreadArgsNoSpreadClosure, Input};
#[cfg(feature = "v8")]
use crate::src::objects::contexts::NativeContext;
#[cfg(feature = "v8")]
use crate::src::objects::feedback_cell::FeedbackCell;
#[cfg(feature = "v8")]
use crate::src::objects::feedback_vector::FeedbackVector;
#[cfg(feature = "v8")]
use crate::src::objects::heap_object::HeapObject;
#[cfg(feature = "v8")]
use crate::src::objects::literal_objects::ObjectBoilerplateDescription;
#[cfg(feature = "v8")]
use crate::src::objects::name::Name;
#[cfg(feature = "v8")]
use crate::src::objects::scope_info::ScopeInfo;
#[cfg(feature = "v8")]
use crate::src::objects::shared_function_info::SharedFunctionInfo;
#[cfg(feature = "v8")]
use crate::src::objects::string::{InternalizedString, String};
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{TaggedSmi, TaggedTaggedIndex};
#[cfg(feature = "v8")]
use crate::src::objects::templates::FunctionTemplateInfo;

#[inline]
pub unsafe fn tuple_slice_impl_0_0<T: Copy, U: Copy>(tpl: *const T, p2: integer_sequence_1) -> T
where
    T: New<U>,
    *const T: GetOperation<*const U, U>,
{
    <T as New<U>>::new(*<*const T as GetOperation<*const U, U>>::get(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_3_0<T: Copy, U: Copy, V: Copy>(
    tpl: *const tuple<T, U, V>,
    p2: integer_sequence<usize>,
) -> tuple<T, U, V> {
    tuple::<T, U, V>::with_3_t(
        *get_copy_0_tuple::<T, U, V>(tpl),
        *get_copy_1_tuple::<T, U, V>(tpl),
        *get_copy_2_2::<T, U, V>(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl<T: Copy, U: Copy, V: Copy, const N: usize, W: Copy, X: Copy>(
    tpl: *const T,
    p2: integer_sequence_1,
) -> U
where
    U: New<V>,
    *const T: Get_2<V, N, W, X>,
{
    <U as New<V>>::new(*<*const T as Get_2<V, N, W, X>>::get(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_4_0<T: Copy, U: Copy, V: Copy, W: Copy>(
    tpl: *const tuple_4<T, U, V, W>,
    p2: integer_sequence_4<usize>,
) -> tuple_4<T, U, V, W> {
    tuple_4::<T, U, V, W>::with_4_t(
        *get_copy_0_3::<T, U, V, W>(tpl),
        *get_copy_1_3::<T, U, V, W>(tpl),
        *get_copy_2_tuple::<T, U, V, W>(tpl),
        *get_copy_3_2::<T, U, V, W>(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_2_0<T: Copy, U: Copy, V: Copy>(tpl: *const T, p2: integer_sequence_2<usize>) -> T
where
    T: NewScopeInfo<U, V>,
    *const T: GetScopeInfo<U, V> + GetScopeInfo_2<V, U>,
{
    <T as NewScopeInfo<U, V>>::new(
        *<*const T as GetScopeInfo<U, V>>::get(tpl),
        *<*const T as GetScopeInfo_2<V, U>>::get(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_3_0_2<T: Copy, U: Copy, V: Copy>(
    tpl: *const tuple<*mut T, *mut U, *mut V>,
    p2: integer_sequence<usize>,
) -> tuple<T, U, V> {
    tuple::<T, U, V>::with_3_u(
        *get_copy_0_tuple_3::<*mut T, *mut U, *mut V>(tpl),
        *get_copy_1_tuple_3::<*mut T, *mut U, *mut V>(tpl),
        *get_copy_2_4::<*mut T, *mut U, *mut V>(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_2_0_2<T: Copy, U: Copy, V: Copy>(
    tpl: *const tuple_2<*mut T, *mut U>,
    p2: integer_sequence_2<usize>,
) -> V
where
    V: NewWithUAndU<T, U, *mut T, *mut U>,
{
    <V as NewWithUAndU<T, U, *mut T, *mut U>>::new(*get_copy_0::<T, U>(tpl), *get_copy_1::<T, U>(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_0_0_2<T: Copy, U: Copy>(tpl: *const tuple_1_2<*mut T>, p2: integer_sequence_1) -> U
where
    U: NewWithU<T, *mut T>,
{
    <U as NewWithU<T, *mut T>>::new(*get_copy_tuple_2::<T>(tpl))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn tuple_slice_impl_5_0<T: Copy, U: Copy, V: Copy>(
    tpl: *const tuple_5<T, U, V, TaggedTaggedIndex, Handle<FeedbackVector>>,
    p2: integer_sequence_5<usize>,
) -> tuple_5<T, U, V, TaggedTaggedIndex, Handle<FeedbackVector>> {
    tuple_5::<T, U, V, TaggedTaggedIndex, Handle<FeedbackVector>>::with_5_t(
        *get_copy_0_5::<T, U, V, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        *get_copy_1_5::<T, U, V, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        *get_copy_2_5::<T, U, V, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        *get_copy_3_tuple::<T, U, V, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        *get_copy_4_tuple::<T, U, V, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_3<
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
    p2: integer_sequence<usize>,
) -> tuple<X, Y, V>
where
    *const tuple_4<T, U, V, W>:
        Get<*const X, N, T, U, V, W, 0> + Get<*const Y, M, T, U, V, W, 0> + Get<*const V, K, T, U, V, W, 0>,
{
    tuple::<X, Y, V>::with_3_t(
        *<*const tuple_4<T, U, V, W> as Get<*const X, N, T, U, V, W, 0>>::get(tpl),
        *<*const tuple_4<T, U, V, W> as Get<*const Y, M, T, U, V, W, 0>>::get(tpl),
        *<*const tuple_4<T, U, V, W> as Get<*const V, K, T, U, V, W, 0>>::get(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_3_1<T: Copy, U: Copy, V: Copy, W: Copy>(
    tpl: *const tuple_4<*mut T, *mut U, *mut V, *mut W>,
    p2: integer_sequence<usize>,
) -> tuple<U, V, W> {
    tuple::<U, V, W>::with_3_u(
        *get_copy_1_move_2::<T, U, V, W>(tpl),
        *get_copy_2_move::<T, U, V, W>(tpl),
        *get_copy_3_3::<T, U, V, W>(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_4_1<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    tpl: *const tuple_5<*mut T, *mut U, *mut V, *mut W, *mut X>,
    p2: integer_sequence_4<usize>,
) -> tuple_4<U, V, W, X> {
    tuple_4::<U, V, W, X>::with_4_u(
        *get_copy_1_move::<T, U, V, W, *mut X>(tpl),
        *get_copy_2_7::<T, U, V, W, *mut X>(tpl),
        *get_copy_3_move::<T, U, V, W, *mut X>(tpl),
        *get_copy_4_move::<T, U, V, W, *mut X>(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_1<T: Copy, U: Copy, V: Copy>(
    tpl: *const tuple_2<*mut T, *mut U>,
    p2: integer_sequence_1,
) -> V
where
    V: NewWithU<U, *mut U>,
{
    <V as NewWithU<U, *mut U>>::new(*get_copy_1::<T, U>(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_2_1<T: Copy, U: Copy, V: Copy, W: Copy>(
    tpl: *const tuple<*mut T, *mut U, *mut V>,
    p2: integer_sequence_2<usize>,
) -> W
where
    W: NewWithUScopeInfo<U, V, *mut U, *mut V>,
{
    <W as NewWithUScopeInfo<U, V, *mut U, *mut V>>::new(
        *get_copy_1_tuple_3::<*mut T, *mut U, *mut V>(tpl),
        *get_copy_2_4::<*mut T, *mut U, *mut V>(tpl),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn tuple_slice_impl_6<T: Copy, U: Copy, V: Copy, W: Copy>(
    tpl: *const tuple_7<*mut Input, *mut T, *mut Input, *mut U, *mut U, *mut V, *mut W>,
    p2: integer_sequence_6,
) -> tuple_6<T, Input, U, U, V, W> {
    tuple_6::new_0(
        *get_copy_move_1::<T, U, V, W>(tpl),
        *get_copy_move_2::<T, U, V, W>(tpl),
        *get_copy_move_3::<T, U, V, W>(tpl),
        *get_copy_move_4::<T, U, V, W>(tpl),
        *get_copy_move_5::<T, U, V, W>(tpl),
        *get_copy_move_6::<T, U, V, W>(tpl),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn tuple_slice_impl_5_1<T: Copy, U: Copy, V: Copy>(
    tpl: *const tuple_6<*mut Input, *mut T, *mut U, *mut V, *mut TaggedTaggedIndex, *mut Handle<FeedbackVector>>,
    p2: integer_sequence_5<usize>,
) -> tuple_5<T, U, V, TaggedTaggedIndex, Handle<FeedbackVector>> {
    tuple_5::<T, U, V, TaggedTaggedIndex, Handle<FeedbackVector>>::with_5_u(
        *get_copy_1_11::<Input, T, U, V, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        *get_copy_2_8::<Input, T, U, V, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        *get_copy_3_5::<Input, T, U, V, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        *get_copy_4_3::<Input, T, U, V, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        *get_copy_5_2::<Input, T, U, V, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn tuple_slice_impl_0_5<T: Copy, U: Copy>(
    tpl: *const tuple_6<T, Input, Input, Input, U, Handle<FeedbackVector>>,
    p2: integer_sequence_1,
) -> TupleHandle<Handle<FeedbackVector>> {
    TupleHandle::<Handle<FeedbackVector>>::new(*get_copy_input::<T, U, Handle<FeedbackVector>, 5, 72>(tpl))
}

pub trait New<A00>: Sized {
    unsafe fn new(__t: A00) -> Self;
}

pub trait NewScopeInfo<A00, A01>: Sized {
    unsafe fn new(__t: A00, __t_2: A01) -> Self;
}

pub trait NewWithUScopeInfo<A00, A01, _Up0, _Up1>: Sized {
    unsafe fn new(__u: A00, __u_2: A01) -> Self;
}

pub trait NewWithUAndU<A00, A01, _Up0, _Up1>: Sized {
    unsafe fn new(__u: A00, __u_2: A01) -> Self;
}

pub trait NewWithU<A00, _Up0>: Sized {
    unsafe fn new(__u: A00) -> Self;
}

pub trait Get<T, const IP: usize, _Tp0, _Tp1, _Tp2, _Tp3, const N: usize>: Sized {
    unsafe fn get(__t: Self) -> T;
}

pub trait GetOperation<T, _Tp0>: Sized {
    unsafe fn get(__t: Self) -> T;
}

pub trait Get_2<T, const IP: usize, _Tp0, _Tp1>: Sized {
    unsafe fn get(__t: Self) -> *const T;
}

pub trait GetScopeInfo<_Tp0, _Tp1>: Sized {
    unsafe fn get(__t: Self) -> *const _Tp0;
}

pub trait GetScopeInfo_2<_Tp1, _Tp0>: Sized {
    unsafe fn get(__t: Self) -> *const _Tp1;
}

#[cfg(feature = "v8")]
rt::forward!(*const TupleI32InputFeedbackVector as TupleSliceImpl<i32, Input, Input, Input, Input>: tuple_slice_impl(tpl: Self, p2: integer_sequence_5<usize>) -> TupleI32Input = tuple_slice_impl_0_i32);

impl<T: Copy, U: Copy, V: Copy, W: Copy> TupleSliceImplFeedbackVector<T, U, V, W> for *const tuple_4<T, U, V, W> {
    #[inline(always)]
    unsafe fn tuple_slice_impl(tpl: Self, p2: integer_sequence_4<usize>) -> tuple_4<T, U, V, W> {
        tuple_slice_impl_4_0::<T, U, V, W>(tpl, p2)
    }
}

impl<V: Copy, T: Copy, U: Copy> TupleSliceImplNativeContext<V, 0> for *const tuple_2<*mut T, *mut U>
where
    V: NewWithUAndU<T, U, *mut T, *mut U>,
{
    #[inline(always)]
    unsafe fn tuple_slice_impl(tpl: Self, p2: integer_sequence_2<usize>) -> V {
        tuple_slice_impl_2_0_2::<T, U, V>(tpl, p2)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy> TupleSliceImpl<T, U, V, TaggedTaggedIndex, Handle<FeedbackVector>>
    for *const tuple_5<T, U, V, TaggedTaggedIndex, Handle<FeedbackVector>>
{
    #[inline(always)]
    unsafe fn tuple_slice_impl(
        tpl: Self,
        p2: integer_sequence_5<usize>,
    ) -> tuple_5<T, U, V, TaggedTaggedIndex, Handle<FeedbackVector>> {
        tuple_slice_impl_5_0::<T, U, V>(tpl, p2)
    }
}

#[cfg(feature = "v8")]
rt::forward!(*const TupleInputFeedbackVectorHandleI32 as TupleSliceImplFeedbackVector<Input, Input, i32, i32>: tuple_slice_impl(tpl: Self, p2: integer_sequence_4<usize>) -> tuple_4<Input, Input, i32, i32> = tuple_slice_impl_0_input_4);
#[cfg(feature = "v8")]
rt::forward!(*const TupleInputTaggedIndexTaggedI32 as TupleSliceImpl<Input, Input, i32, Input, TaggedTaggedIndex>: tuple_slice_impl(tpl: Self, p2: integer_sequence_5<usize>) -> TupleInputTaggedIndexTagged = tuple_slice_impl_0_input_5);
#[cfg(feature = "v8")]
rt::forward!(*const TupleInputTaggedIndexTaggedTaggedIndex as TupleSliceImpl<Input, Input, Input, Input, TaggedTaggedIndex>: tuple_slice_impl(tpl: Self, p2: integer_sequence_5<usize>) -> TupleInputTaggedIndexTagged_2 = tuple_slice_impl_0_input_5_2);

impl<U: Copy, V: Copy, W: Copy, X: Copy, T: Copy> TupleSliceImplNativeContext_2<U, V, W, X>
    for *const tuple_5<*mut T, *mut U, *mut V, *mut W, *mut X>
{
    #[inline(always)]
    unsafe fn tuple_slice_impl(tpl: Self, p2: integer_sequence_4<usize>) -> tuple_4<U, V, W, X> {
        tuple_slice_impl_4_1::<T, U, V, W, X>(tpl, p2)
    }
}

impl<W: Copy, T: Copy, U: Copy, V: Copy> TupleSliceImplNativeContext<W, 1> for *const tuple<*mut T, *mut U, *mut V>
where
    W: NewWithUScopeInfo<U, V, *mut U, *mut V>,
{
    #[inline(always)]
    unsafe fn tuple_slice_impl(tpl: Self, p2: integer_sequence_2<usize>) -> W {
        tuple_slice_impl_2_1::<T, U, V, W>(tpl, p2)
    }
}

#[cfg(feature = "v8")]
rt::forward!(*const TupleInputMoveFeedbackVector as TupleSliceImplNativeContext_2<Input, Input, i32, Handle<FeedbackVector>>: tuple_slice_impl(tpl: Self, p2: integer_sequence_4<usize>) -> TupleInputFeedbackVector = tuple_slice_impl_1_4);
#[cfg(feature = "v8")]
rt::forward!(*const TupleInputFeedbackVectorHandleI32 as TupleSliceImplNativeContext<TupleFeedbackVectorFeedbackVector<transform_view<ArgsFromToClosure<3, Construct>>>, 4>: tuple_slice_impl(tpl: Self, p2: integer_sequence_2<usize>) -> TupleFeedbackVectorFeedbackVector<transform_view<ArgsFromToClosure<3, Construct>>> = tuple_slice_impl_4);
#[cfg(feature = "v8")]
rt::forward!(*const TupleInputTaggedIndexTaggedI32 as TupleSliceImplNativeContext<TupleFeedbackVectorFeedbackVector<transform_view<ConstructWithSpreadArgsNoSpreadClosure>>, 5>: tuple_slice_impl(tpl: Self, p2: integer_sequence_2<usize>) -> TupleFeedbackVectorFeedbackVector<transform_view<ConstructWithSpreadArgsNoSpreadClosure>> = tuple_slice_impl_5);

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_3_tuple<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    const N: usize,
    const M: usize,
>(
    tpl: *const tuple<T, U, V>,
    function: *mut W,
    p3: integer_sequence<usize>,
) where
    W: Call<T, *const T, X, 0> + Call<U, *const U, X, N> + Call<V, *const V, X, M>,
{
    <W as Call<T, *const T, X, 0>>::call(
        function,
        *get_copy_0_tuple::<T, U, V>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    <W as Call<U, *const U, X, N>>::call(
        function,
        *get_copy_1_tuple::<T, U, V>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    <W as Call<V, *const V, X, M>>::call(
        function,
        *get_copy_2_2::<T, U, V>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn tuple_for_each_with_index_impl_4_feedback_vector_2<const N: i32, T: Copy>(
    tpl: *const TupleFeedbackVectorHeapObject,
    function: *mut MoveArgumentsForBuiltinClosure<
        N,
        Handle<NativeContext>,
        Handle<FeedbackVector>,
        TaggedTaggedIndex,
        Handle<HeapObject>,
        TaggedSmi,
    >,
    p3: integer_sequence_4<usize>,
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
        *get_copy_0_3::<Handle<FeedbackVector>, TaggedTaggedIndex, Handle<HeapObject>, TaggedSmi>(tpl),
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
        *get_copy_1_3::<Handle<FeedbackVector>, TaggedTaggedIndex, Handle<HeapObject>, TaggedSmi>(tpl),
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
        *get_copy_2_tuple::<Handle<FeedbackVector>, TaggedTaggedIndex, Handle<HeapObject>, TaggedSmi>(tpl),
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
        *get_copy_3_2::<Handle<FeedbackVector>, TaggedTaggedIndex, Handle<HeapObject>, TaggedSmi>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn tuple_for_each_with_index_impl_4_feedback_vector<T: Copy, const N: i32, U: Copy>(
    tpl: *const tuple_4<Handle<FeedbackVector>, TaggedTaggedIndex, Handle<T>, TaggedSmi>,
    function: *mut MoveArgumentsForBuiltinClosure<
        N,
        Handle<NativeContext>,
        Handle<FeedbackVector>,
        TaggedTaggedIndex,
        Handle<T>,
        TaggedSmi,
    >,
    p3: integer_sequence_4<usize>,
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
        *get_copy_0_3::<Handle<FeedbackVector>, TaggedTaggedIndex, Handle<T>, TaggedSmi>(tpl),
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
        *get_copy_1_3::<Handle<FeedbackVector>, TaggedTaggedIndex, Handle<T>, TaggedSmi>(tpl),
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
        *get_copy_2_tuple::<Handle<FeedbackVector>, TaggedTaggedIndex, Handle<T>, TaggedSmi>(tpl),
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
        *get_copy_3_2::<Handle<FeedbackVector>, TaggedTaggedIndex, Handle<T>, TaggedSmi>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_2_tuple<Tuple: Copy, T: Copy, U: Copy, V: Copy, W: Copy, const N: usize>(
    tpl: *const Tuple,
    function: *mut T,
    p3: integer_sequence_2<usize>,
) where
    T: Call<U, *const U, V, 0> + Call<W, *const W, V, N>,
    *const Tuple: GetScopeInfo<U, W> + GetScopeInfo_2<W, U>,
{
    <T as Call<U, *const U, V, 0>>::call(
        function,
        *<*const Tuple as GetScopeInfo<U, W>>::get(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    <T as Call<W, *const W, V, N>>::call(
        function,
        *<*const Tuple as GetScopeInfo_2<W, U>>::get(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_0_tuple<Tuple: Copy, T: Copy, U: Copy, V: Copy>(
    tpl: *const Tuple,
    function: *mut T,
    p3: integer_sequence_1,
) where
    T: CallRegister<U, *const U, V, 0>,
    *const Tuple: GetOperation<*const U, U>,
{
    <T as CallRegister<U, *const U, V, 0>>::call(
        function,
        *<*const Tuple as GetOperation<*const U, U>>::get(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn tuple_for_each_with_index_impl_3_input_2<const N: i32>(
    tpl: *const tuple<Input, i32, i32>,
    function: *mut MoveArgumentsForBuiltinClosure_3<N, Input, Input, i32, i32>,
    p3: integer_sequence<usize>,
) {
    MoveArgumentsForBuiltinClosure_3::<N, Input, Input, i32, i32>::call_input_2(
        function,
        get_copy_0_tuple::<Input, i32, i32>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosure_3::<N, Input, Input, i32, i32>::call::<i32, CallForwardVarargsDescriptor, 1>(
        function,
        *get_copy_1_tuple::<Input, i32, i32>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosure_3::<N, Input, Input, i32, i32>::call::<i32, CallForwardVarargsDescriptor, 2>(
        function,
        *get_copy_2_2::<Input, i32, i32>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn tuple_for_each_with_index_impl_3_input<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    const N: usize,
    const M: usize,
>(
    tpl: *const tuple<Input, T, U>,
    function: *mut V,
    p3: integer_sequence<usize>,
) where
    V: CallInput<W, 0> + Call<T, *const T, X, N> + Call<U, *const U, W, M>,
{
    <V as CallInput<W, 0>>::call(function, get_copy_0_tuple::<Input, T, U>(tpl), rt::zeroed!(integral_constant<usize>));
    <V as Call<T, *const T, X, N>>::call(
        function,
        *get_copy_1_tuple::<Input, T, U>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    <V as Call<U, *const U, W, M>>::call(
        function,
        *get_copy_2_2::<Input, T, U>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn tuple_for_each_with_index_impl_2_input_2<const N: i32>(
    tpl: *const TupleInputU32,
    function: *mut MoveArgumentsForBuiltinClosure_2<N, Input, Input, *mut u32>,
    p3: integer_sequence_2<usize>,
) {
    MoveArgumentsForBuiltinClosure_2::<N, Input, Input, *mut u32>::call_input::<CallTrampolineDescriptor, 0>(
        function,
        get_copy_input_u32_0(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosure_2::<N, Input, Input, *mut u32>::call_u32(
        function,
        *get_copy_input_u32_1(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn tuple_for_each_with_index_impl_5<const N: i32>(
    tpl: *const TupleInputFeedbackVectorHandleInput,
    function: *mut MoveArgumentsForBuiltinClosureTaggedIndex<N, Input, Handle<Name>, Input>,
    p3: integer_sequence_5<usize>,
) {
    MoveArgumentsForBuiltinClosureTaggedIndex::<N, Input, Handle<Name>, Input>::call::<StoreWithVectorDescriptor, 0>(
        function,
        get_copy_0_5::<Input, Handle<Name>, Input, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureTaggedIndex::<N, Input, Handle<Name>, Input>::call_handle::<
        Name,
        StoreWithVectorDescriptor,
        1,
    >(
        function,
        *get_copy_1_5::<Input, Handle<Name>, Input, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureTaggedIndex::<N, Input, Handle<Name>, Input>::call::<StoreWithVectorDescriptor, 2>(
        function,
        get_copy_2_5::<Input, Handle<Name>, Input, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureTaggedIndex::<N, Input, Handle<Name>, Input>::call_2::<
        TaggedTaggedIndex,
        StoreWithVectorDescriptor,
        3,
    >(
        function,
        *get_copy_3_tuple::<Input, Handle<Name>, Input, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureTaggedIndex::<N, Input, Handle<Name>, Input>::call_handle::<
        FeedbackVector,
        StoreWithVectorDescriptor,
        4,
    >(
        function,
        *get_copy_4_tuple::<Input, Handle<Name>, Input, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn tuple_for_each_with_index_impl_4_input<T: Copy, U: Copy>(
    tpl: *const tuple_4<Input, Input, i32, i32>,
    function: *mut T,
    p3: integer_sequence_4<usize>,
) where
    T: CallInput_2<U, 0>
        + CallInput_2<U, 1>
        + CallTaggedIndex<i32, *const i32, U, 2>
        + CallTaggedIndex<i32, *const i32, U, 3>,
{
    <T as CallInput_2<U, 0>>::call(
        function,
        get_copy_0_3::<Input, Input, i32, i32>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    <T as CallInput_2<U, 1>>::call(
        function,
        get_copy_1_3::<Input, Input, i32, i32>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    <T as CallTaggedIndex<i32, *const i32, U, 2>>::call(
        function,
        *get_copy_2_tuple::<Input, Input, i32, i32>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    <T as CallTaggedIndex<i32, *const i32, U, 3>>::call(
        function,
        *get_copy_3_2::<Input, Input, i32, i32>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn tuple_for_each_with_index_impl<T: Copy, const N: i32, U: Copy, V: Copy, W: Copy>(
    tpl: *const tuple_4<Input, Input, i32, Handle<T>>,
    function: *mut MoveArgumentsForBuiltinClosure<N, U, Input, Input, i32, V>,
    p3: integer_sequence_4<usize>,
) {
    MoveArgumentsForBuiltinClosure::<N, U, Input, Input, i32, V>::call_input::<W, 0>(
        function,
        get_copy_0_3::<Input, Input, i32, Handle<T>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosure::<N, U, Input, Input, i32, V>::call_input::<W, 1>(
        function,
        get_copy_1_3::<Input, Input, i32, Handle<T>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosure::<N, U, Input, Input, i32, V>::call::<i32, W, 2>(
        function,
        *get_copy_2_tuple::<Input, Input, i32, Handle<T>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosure::<N, U, Input, Input, i32, V>::call_handle::<T, W, 3>(
        function,
        *get_copy_3_2::<Input, Input, i32, Handle<T>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn tuple_for_each_with_index_impl_3_input_3<T: Copy, U: Copy, V: Copy, W: Copy, const N: usize>(
    tpl: *const tuple<Input, Input, T>,
    function: *mut U,
    p3: integer_sequence<usize>,
) where
    U: CallInput<V, 0> + CallInput<V, 1> + Call<T, *const T, W, N>,
{
    <U as CallInput<V, 0>>::call(
        function,
        get_copy_0_tuple::<Input, Input, T>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    <U as CallInput<V, 1>>::call(
        function,
        get_copy_1_tuple::<Input, Input, T>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    <U as Call<T, *const T, W, N>>::call(
        function,
        *get_copy_2_2::<Input, Input, T>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn tuple_for_each_with_index_impl_5_2<const N: i32>(
    tpl: *const TupleInputFeedbackVectorHandleInput_2,
    function: *mut MoveArgumentsForBuiltinClosureTaggedIndex<N, Input, Input, Input>,
    p3: integer_sequence_5<usize>,
) {
    MoveArgumentsForBuiltinClosureTaggedIndex::<N, Input, Input, Input>::call::<StoreWithVectorDescriptor, 0>(
        function,
        get_copy_0_5::<Input, Input, Input, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureTaggedIndex::<N, Input, Input, Input>::call::<StoreWithVectorDescriptor, 1>(
        function,
        get_copy_1_5::<Input, Input, Input, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureTaggedIndex::<N, Input, Input, Input>::call::<StoreWithVectorDescriptor, 2>(
        function,
        get_copy_2_5::<Input, Input, Input, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureTaggedIndex::<N, Input, Input, Input>::call_2::<
        TaggedTaggedIndex,
        StoreWithVectorDescriptor,
        3,
    >(
        function,
        *get_copy_3_tuple::<Input, Input, Input, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureTaggedIndex::<N, Input, Input, Input>::call_handle::<
        FeedbackVector,
        StoreWithVectorDescriptor,
        4,
    >(
        function,
        *get_copy_4_tuple::<Input, Input, Input, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn tuple_for_each_with_index_impl_2_input<const N: i32, T: Copy>(
    tpl: *const TupleInputInput,
    function: *mut MoveArgumentsForBuiltinClosure_2<N, Handle<NativeContext>, Input, Input>,
    p3: integer_sequence_2<usize>,
) {
    MoveArgumentsForBuiltinClosure_2::<N, Handle<NativeContext>, Input, Input>::call::<T, 0>(
        function,
        get_copy_input_input_input_tuple(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosure_2::<N, Handle<NativeContext>, Input, Input>::call::<T, 1>(
        function,
        get_copy_input_input_input_tuple_2(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn tuple_for_each_with_index_impl_0_input<T: Copy, U: Copy>(
    tpl: *const TupleInput,
    function: *mut T,
    p3: integer_sequence_1,
) where
    T: CallInput_3<U>,
{
    <T as CallInput_3<U>>::call(function, get_copy_input_input_tuple(tpl), rt::zeroed!(integral_constant<usize>));
}

pub trait Call<T, arg_auto, U, const N: usize>: Sized {
    unsafe fn call(this: *const Self, arg: T, index: integral_constant<usize>);
}

pub trait CallRegister<T, arg_auto, U, const N: usize>: Sized {
    unsafe fn call(this: *const Self, arg: T, index: integral_constant<usize>);
}

#[cfg(feature = "v8")]
pub trait CallInput_3<T>: Sized {
    unsafe fn call(this: *const Self, arg: *const Input, index: integral_constant<usize>);
}

#[cfg(feature = "v8")]
pub trait CallInput<T, const N: usize>: Sized {
    unsafe fn call(this: *const Self, arg: *const Input, index: integral_constant<usize>);
}

pub trait CallTaggedIndex<T, arg_auto, U, const N: usize>: Sized {
    unsafe fn call(this: *const Self, arg: T, index: integral_constant<usize>);
}

#[cfg(feature = "v8")]
pub trait CallInput_2<T, const N: usize>: Sized {
    unsafe fn call(this: *const Self, arg: *const Input, index: integral_constant<usize>);
}

#[cfg(feature = "v8")]
rt::forward!(*const TupleI32Input as TupleForEachWithIndexImpl<MoveArgumentsForBuiltinClosureForInNext, *mut MoveArgumentsForBuiltinClosureForInNext>: tuple_for_each_with_index_impl(tpl: Self, function: *mut MoveArgumentsForBuiltinClosureForInNext, p3: integer_sequence_5<usize>) = tuple_for_each_with_index_impl_i32);
#[cfg(feature = "v8")]
rt::forward!(*const TupleNameInput as TupleForEachWithIndexImpl_2<MoveArgumentsForBuiltinClosureStoreGlobalIC, *mut MoveArgumentsForBuiltinClosureStoreGlobalIC, ()>: tuple_for_each_with_index_impl(tpl: Self, function: *mut MoveArgumentsForBuiltinClosureStoreGlobalIC, p3: integer_sequence_4<usize>) = tuple_for_each_with_index_impl_name);
#[cfg(feature = "v8")]
rt::forward!(*const TupleSharedFunctionInfoInput as TupleForEachWithIndexImpl_2<MoveArgumentsForBuiltinClosureGetTemplateObject, *mut MoveArgumentsForBuiltinClosureGetTemplateObject, ()>: tuple_for_each_with_index_impl(tpl: Self, function: *mut MoveArgumentsForBuiltinClosureGetTemplateObject, p3: integer_sequence_4<usize>) = tuple_for_each_with_index_impl_shared_function_info);
#[cfg(feature = "v8")]
rt::forward!(*const TupleRegisterTaggedIndex as TupleForEachWithIndexImpl<MoveArgumentsForBuiltinClosureLoadSuperICRegister, *mut MoveArgumentsForBuiltinClosureLoadSuperICRegister>: tuple_for_each_with_index_impl(tpl: Self, function: *mut MoveArgumentsForBuiltinClosureLoadSuperICRegister, p3: integer_sequence_5<usize>) = tuple_for_each_with_index_impl_register_5);

#[cfg(feature = "v8")]
impl<const N: i32>
    TupleForEachWithIndexImpl<
        MoveArgumentsForBuiltinClosureTaggedIndex<N, Input, Handle<Name>, Input>,
        *mut MoveArgumentsForBuiltinClosureTaggedIndex<N, Input, Handle<Name>, Input>,
    > for *const TupleInputFeedbackVectorHandleInput
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index_impl(
        tpl: Self,
        function: *mut MoveArgumentsForBuiltinClosureTaggedIndex<N, Input, Handle<Name>, Input>,
        p3: integer_sequence_5<usize>,
    ) {
        tuple_for_each_with_index_impl_5::<N>(tpl, function, p3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> TupleForEachWithIndexImpl_2<T, *mut T, U> for *const tuple_4<Input, Input, i32, i32>
where
    T: CallInput_2<U, 0>
        + CallInput_2<U, 1>
        + CallTaggedIndex<i32, *const i32, U, 2>
        + CallTaggedIndex<i32, *const i32, U, 3>,
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index_impl(tpl: Self, function: *mut T, p3: integer_sequence_4<usize>) {
        tuple_for_each_with_index_impl_4_input::<T, U>(tpl, function, p3)
    }
}

#[cfg(feature = "v8")]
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
        p3: integer_sequence_4<usize>,
    ) {
        tuple_for_each_with_index_impl::<T, N, U, V, W>(tpl, function, p3)
    }
}

#[cfg(feature = "v8")]
rt::forward!(*const TupleInputTaggedIndexTagged as TupleForEachWithIndexImpl<MoveArgumentsForBuiltinClosureConstructWithSpreadWithFeedback, *mut MoveArgumentsForBuiltinClosureConstructWithSpreadWithFeedback>: tuple_for_each_with_index_impl(tpl: Self, function: *mut MoveArgumentsForBuiltinClosureConstructWithSpreadWithFeedback, p3: integer_sequence_5<usize>) = tuple_for_each_with_index_impl_input_5);
#[cfg(feature = "v8")]
rt::forward!(*const TupleInputFeedbackVectorHandleName as TupleForEachWithIndexImpl<MoveArgumentsForBuiltinClosureLoadSuperICInput, *mut MoveArgumentsForBuiltinClosureLoadSuperICInput>: tuple_for_each_with_index_impl(tpl: Self, function: *mut MoveArgumentsForBuiltinClosureLoadSuperICInput, p3: integer_sequence_5<usize>) = tuple_for_each_with_index_impl_input_5_2);
#[cfg(feature = "v8")]
rt::forward!(*const TupleInputTaggedIndexInput as TupleForEachWithIndexImpl_2<MoveArgumentsForBuiltinClosureKeyedLoadIC, *mut MoveArgumentsForBuiltinClosureKeyedLoadIC, ()>: tuple_for_each_with_index_impl(tpl: Self, function: *mut MoveArgumentsForBuiltinClosureKeyedLoadIC, p3: integer_sequence_4<usize>) = tuple_for_each_with_index_impl_input_4_3);

#[cfg(feature = "v8")]
impl<const N: i32>
    TupleForEachWithIndexImpl<
        MoveArgumentsForBuiltinClosureTaggedIndex<N, Input, Input, Input>,
        *mut MoveArgumentsForBuiltinClosureTaggedIndex<N, Input, Input, Input>,
    > for *const TupleInputFeedbackVectorHandleInput_2
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index_impl(
        tpl: Self,
        function: *mut MoveArgumentsForBuiltinClosureTaggedIndex<N, Input, Input, Input>,
        p3: integer_sequence_5<usize>,
    ) {
        tuple_for_each_with_index_impl_5_2::<N>(tpl, function, p3)
    }
}

#[cfg(feature = "v8")]
rt::forward!(*const TupleInputTaggedIndexTagged_2 as TupleForEachWithIndexImpl<MoveArgumentsForBuiltinClosureDefineKeyedOwnIC, *mut MoveArgumentsForBuiltinClosureDefineKeyedOwnIC>: tuple_for_each_with_index_impl(tpl: Self, function: *mut MoveArgumentsForBuiltinClosureDefineKeyedOwnIC, p3: integer_sequence_5<usize>) = tuple_for_each_with_index_impl_input_5_3);

#[cfg(feature = "v8")]
impl<const N: i32, T: Copy>
    TupleForEachWithIndexImpl_3<
        N,
        Handle<NativeContext>,
        *mut MoveArgumentsForBuiltinClosure_2<N, Handle<NativeContext>, Input, Input>,
        T,
    > for *const TupleInputInput
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index_impl(
        tpl: Self,
        function: *mut MoveArgumentsForBuiltinClosure_2<N, Handle<NativeContext>, Input, Input>,
        p3: integer_sequence_2<usize>,
    ) {
        tuple_for_each_with_index_impl_2_input::<N, T>(tpl, function, p3)
    }
}

#[cfg(feature = "v8")]
rt::forward!(*const TupleInputInput as TupleForEachWithIndexImpl_3<{ builtin::CallWithArrayLike }, Input, *mut MoveArgumentsForBuiltinClosure_2<{ builtin::CallWithArrayLike }, Input, Input, Input>, ()>: tuple_for_each_with_index_impl(tpl: Self, function: *mut MoveArgumentsForBuiltinClosure_2<{ builtin::CallWithArrayLike }, Input, Input, Input>, p3: integer_sequence_2<usize>) = tuple_for_each_with_index_impl_input_2_2);

pub trait TupleSliceImpl<T, U, V, W, X>: Sized {
    unsafe fn tuple_slice_impl(tpl: Self, p2: integer_sequence_5<usize>) -> tuple_5<T, U, V, W, X>;
}

pub trait TupleSliceImplFeedbackVector<T, U, V, W>: Sized {
    unsafe fn tuple_slice_impl(tpl: Self, p2: integer_sequence_4<usize>) -> tuple_4<T, U, V, W>;
}

/// Get the first N elements from a tuple.
#[cfg(feature = "v8")]
#[inline]
pub unsafe fn tuple_head_1<T: Copy>(
    tpl: *mut TupleFeedbackVectorFeedbackVector<transform_view<T>>,
) -> TupleHandle<Handle<FeedbackVector>> {
    tuple_slice_impl::<
        TupleFeedbackVectorFeedbackVector<transform_view<T>>,
        TupleHandle<Handle<FeedbackVector>>,
        Handle<FeedbackVector>,
        0,
        Handle<FeedbackVector>,
        transform_view<T>,
    >(tpl, rt::zeroed!(integer_sequence_1))
}

#[inline]
pub unsafe fn tuple_head<T: Copy, U: Copy>(tpl: *mut T) -> T
where
    T: New<U>,
    *const T: GetOperation<*const U, U>,
{
    tuple_slice_impl_0_0::<T, U>(tpl, rt::zeroed!(integer_sequence_1))
}

#[inline]
pub unsafe fn tuple_head_2<T: Copy, U: Copy, V: Copy>(tpl: *mut T) -> T
where
    T: NewScopeInfo<U, V>,
    *const T: GetScopeInfo<U, V> + GetScopeInfo_2<V, U>,
{
    tuple_slice_impl_2_0::<T, U, V>(tpl, rt::zeroed!(integer_sequence_2<usize>))
}

#[inline]
pub unsafe fn tuple_head_3<T: Copy, U: Copy, V: Copy>(tpl: *mut tuple<T, U, V>) -> tuple<T, U, V> {
    tuple_slice_impl_3_0::<T, U, V>(tpl, rt::zeroed!(integer_sequence<usize>))
}

#[inline]
pub unsafe fn tuple_head_4<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(tpl: *mut T) -> tuple_4<U, V, W, X>
where
    *const T: TupleSliceImplFeedbackVector<U, V, W, X>,
{
    <*const T as TupleSliceImplFeedbackVector<U, V, W, X>>::tuple_slice_impl(
        tpl,
        rt::zeroed!(integer_sequence_4<usize>),
    )
}

#[inline]
pub unsafe fn tuple_head_5<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(tpl: *mut T) -> tuple_5<U, V, W, X, Y>
where
    *const T: TupleSliceImpl<U, V, W, X, Y>,
{
    <*const T as TupleSliceImpl<U, V, W, X, Y>>::tuple_slice_impl(tpl, rt::zeroed!(integer_sequence_5<usize>))
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> TupleHead<T, 1, U, ()> for *mut T
where
    T: New<U>,
    *const T: GetOperation<*const U, U>,
{
    #[inline(always)]
    unsafe fn tuple_head(tpl: Self) -> T { tuple_head::<T, U>(tpl) }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy> TupleHead<T, 2, U, V> for *mut T
where
    T: NewScopeInfo<U, V>,
    *const T: GetScopeInfo<U, V> + GetScopeInfo_2<V, U>,
{
    #[inline(always)]
    unsafe fn tuple_head(tpl: Self) -> T { tuple_head_2::<T, U, V>(tpl) }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy> TupleHead<tuple<T, U, V>, 3, (), ()> for *mut tuple<T, U, V> {
    #[inline(always)]
    unsafe fn tuple_head(tpl: Self) -> tuple<T, U, V> { tuple_head_3::<T, U, V>(tpl) }
}

pub trait TupleSliceImplNativeContext<T, const N: usize>: Sized {
    unsafe fn tuple_slice_impl(tpl: Self, p2: integer_sequence_2<usize>) -> T;
}

pub trait TupleSliceImplNativeContext_2<T, U, V, W>: Sized {
    unsafe fn tuple_slice_impl(tpl: Self, p2: integer_sequence_4<usize>) -> tuple_4<T, U, V, W>;
}

/// Drop the first N elements from a tuple.
#[inline]
pub unsafe fn tuple_drop_0<T: Copy, U: Copy, V: Copy>(tpl: *mut tuple<*mut T, *mut U, *mut V>) -> tuple<T, U, V> {
    tuple_slice_impl_3_0_2::<T, U, V>(tpl, rt::zeroed!(integer_sequence<usize>))
}

#[inline]
pub unsafe fn tuple_drop<T: Copy, U: Copy, const N: usize>(tpl: *mut T) -> U
where
    *const T: TupleSliceImplNativeContext<U, N>,
{
    <*const T as TupleSliceImplNativeContext<U, N>>::tuple_slice_impl(tpl, rt::zeroed!(integer_sequence_2<usize>))
}

#[inline]
pub unsafe fn tuple_drop_0_2<T: Copy, U: Copy>(tpl: *mut tuple_1_2<*mut T>) -> U
where
    U: NewWithU<T, *mut T>,
{
    tuple_slice_impl_0_0_2::<T, U>(tpl, rt::zeroed!(integer_sequence_1))
}

#[inline]
pub unsafe fn tuple_drop_1_tuple<T: Copy, U: Copy, V: Copy, W: Copy>(tpl: *mut T) -> U
where
    U: New<V>,
    *const T: Get_2<V, 1, W, V>,
{
    tuple_slice_impl::<T, U, V, 1, W, V>(tpl, rt::zeroed!(integer_sequence_1))
}

#[inline]
pub unsafe fn tuple_drop_1_move_3<T: Copy, U: Copy, V: Copy, W: Copy>(
    tpl: *mut tuple_4<*mut T, *mut U, *mut V, *mut W>,
) -> tuple<U, V, W> {
    tuple_slice_impl_3_1::<T, U, V, W>(tpl, rt::zeroed!(integer_sequence<usize>))
}

#[inline]
pub unsafe fn tuple_drop_1_move<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
    tpl: *mut tuple_5<*mut T, *mut U, *mut V, *mut W, X>,
) -> tuple_4<U, V, W, Y>
where
    *const tuple_5<*mut T, *mut U, *mut V, *mut W, X>: TupleSliceImplNativeContext_2<U, V, W, Y>,
{
    <*const tuple_5<*mut T, *mut U, *mut V, *mut W, X> as TupleSliceImplNativeContext_2<U, V, W, Y>>::tuple_slice_impl(
        tpl,
        rt::zeroed!(integer_sequence_4<usize>),
    )
}

#[inline]
pub unsafe fn tuple_drop_1_move_2<T: Copy, U: Copy, V: Copy>(tpl: *mut tuple_2<*mut T, *mut U>) -> V
where
    V: NewWithU<U, *mut U>,
{
    tuple_slice_impl_0_1::<T, U, V>(tpl, rt::zeroed!(integer_sequence_1))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn tuple_drop_1_input<T: Copy, U: Copy, V: Copy, W: Copy>(
    tpl: *mut tuple_7<*mut Input, *mut T, *mut Input, *mut U, *mut U, *mut V, *mut W>,
) -> tuple_6<T, Input, U, U, V, W> {
    tuple_slice_impl_6::<T, U, V, W>(tpl, rt::zeroed!(integer_sequence_6))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn tuple_drop_1_input_2<T: Copy, U: Copy, V: Copy>(
    tpl: *mut tuple_6<*mut Input, *mut T, *mut U, *mut V, *mut TaggedTaggedIndex, *mut Handle<FeedbackVector>>,
) -> tuple_5<T, U, V, TaggedTaggedIndex, Handle<FeedbackVector>> {
    tuple_slice_impl_5_1::<T, U, V>(tpl, rt::zeroed!(integer_sequence_5<usize>))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn tuple_drop_5<T: Copy, U: Copy>(
    tpl: *mut tuple_6<T, Input, Input, Input, U, Handle<FeedbackVector>>,
) -> TupleHandle<Handle<FeedbackVector>> {
    tuple_slice_impl_0_5::<T, U>(tpl, rt::zeroed!(integer_sequence_1))
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy> TupleDrop<tuple<T, U, V>, 0> for *mut tuple<*mut T, *mut U, *mut V> {
    #[inline(always)]
    unsafe fn tuple_drop(tpl: Self) -> tuple<T, U, V> { tuple_drop_0::<T, U, V>(tpl) }
}

#[cfg(feature = "v8")]
rt::forward!(*mut tuple_2<*mut Register, *mut Register> as TupleDrop<TupleRegisterRegister, 0>: tuple_drop(tpl: Self) -> TupleRegisterRegister = tuple_drop::<tuple_2<*mut Register, *mut Register>, TupleRegisterRegister, 0>);
#[cfg(feature = "v8")]
rt::forward!(*mut tuple_2<*mut Input, *mut TaggedSmi> as TupleDrop<TupleInputSmi, 0>: tuple_drop(tpl: Self) -> TupleInputSmi = tuple_drop::<tuple_2<*mut Input, *mut TaggedSmi>, TupleInputSmi, 0>);

#[cfg(feature = "v8")]
impl<T: Copy> TupleDrop<TupleInputInput, 1> for *mut tuple<*mut T, *mut Input, *mut Input> {
    #[inline(always)]
    unsafe fn tuple_drop(tpl: Self) -> TupleInputInput {
        tuple_drop::<tuple<*mut T, *mut Input, *mut Input>, TupleInputInput, 1>(tpl)
    }
}

#[cfg(feature = "v8")]
rt::forward!(*mut tuple<*mut Input, *mut Handle<ScopeInfo>, *mut u32> as TupleDrop<TupleScopeInfo, 1>: tuple_drop(tpl: Self) -> TupleScopeInfo = tuple_drop::<tuple<*mut Input, *mut Handle<ScopeInfo>, *mut u32>, TupleScopeInfo, 1>);
#[cfg(feature = "v8")]
rt::forward!(*mut TupleInputMoveSharedFunctionInfo as TupleDrop<TupleSharedFunctionInfoFeedbackCell, 1>: tuple_drop(tpl: Self) -> TupleSharedFunctionInfoFeedbackCell = tuple_drop::<TupleInputMoveSharedFunctionInfo, TupleSharedFunctionInfoFeedbackCell, 1>);
#[cfg(feature = "v8")]
rt::forward!(*mut tuple<*mut Input, *mut Input, *mut u32> as TupleDrop<TupleInputU32, 1>: tuple_drop(tpl: Self) -> TupleInputU32 = tuple_drop::<tuple<*mut Input, *mut Input, *mut u32>, TupleInputU32, 1>);

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize, U: Copy> TupleDrop<TupleFeedbackVectorFeedbackVector<transform_view<T>>, N> for *mut U
where
    *const U: TupleSliceImplNativeContext<TupleFeedbackVectorFeedbackVector<transform_view<T>>, N>,
{
    #[inline(always)]
    unsafe fn tuple_drop(tpl: Self) -> TupleFeedbackVectorFeedbackVector<transform_view<T>> {
        tuple_drop::<U, TupleFeedbackVectorFeedbackVector<transform_view<T>>, N>(tpl)
    }
}

#[cfg(feature = "v8")]
rt::forward!(*mut tuple_2<*mut Handle<NativeContext>, *mut Register> as TupleDrop<TupleRegister, 1>: tuple_drop(tpl: Self) -> TupleRegister = tuple_drop_1_move_2::<Handle<NativeContext>, Register, TupleRegister>);

#[cfg(feature = "v8")]
impl<T: Copy> TupleDrop<TupleInput, 1> for *mut tuple_2<*mut T, *mut Input> {
    #[inline(always)]
    unsafe fn tuple_drop(tpl: Self) -> TupleInput { tuple_drop_1_move_2::<T, Input, TupleInput>(tpl) }
}

pub trait TupleForEachWithIndexImpl<T, Function>: Sized {
    unsafe fn tuple_for_each_with_index_impl(tpl: Self, function: Function, p3: integer_sequence_5<usize>);
}

pub trait TupleForEachWithIndexImpl_2<T, Function, U>: Sized {
    unsafe fn tuple_for_each_with_index_impl(tpl: Self, function: Function, p3: integer_sequence_4<usize>);
}

#[cfg(feature = "v8")]
pub trait TupleForEachWithIndexImpl_3<const N: i32, T, Function, U>: Sized {
    unsafe fn tuple_for_each_with_index_impl(
        tpl: *const TupleInputInput,
        function: Function,
        p3: integer_sequence_2<usize>,
    );
}

/// Calls `function(v, i)` for each `v` in the tuple, with index `i`. The index
/// `i` is passed as an std::integral_constant<size_t>, rather than a raw size_t,
/// to allow it to be used
#[inline]
pub unsafe fn tuple_for_each_with_index_tuple_ref_4<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Function: Copy>(
    tpl: *mut tuple_5<T, U, V, W, X>,
    function: *mut Function,
) where
    *const tuple_5<T, U, V, W, X>: TupleForEachWithIndexImpl<Function, *mut Function>,
{
    <*const tuple_5<T, U, V, W, X> as TupleForEachWithIndexImpl<Function, *mut Function>>::tuple_for_each_with_index_impl(tpl, function, rt::zeroed!(integer_sequence_5<usize>));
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
    tpl: *mut tuple<T, U, V>,
    function: *mut Function,
) where
    Function: Call<T, *const T, W, 0> + Call<U, *const U, W, N> + Call<V, *const V, W, M>,
{
    tuple_for_each_with_index_impl_3_tuple::<T, U, V, Function, W, N, M>(
        tpl,
        function,
        rt::zeroed!(integer_sequence<usize>),
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn tuple_for_each_with_index_feedback_vector_2<const N: i32, T: Copy>(
    tpl: *mut TupleFeedbackVectorHeapObject,
    function: *mut MoveArgumentsForBuiltinClosure<
        N,
        Handle<NativeContext>,
        Handle<FeedbackVector>,
        TaggedTaggedIndex,
        Handle<HeapObject>,
        TaggedSmi,
    >,
) {
    tuple_for_each_with_index_impl_4_feedback_vector_2::<N, T>(tpl, function, rt::zeroed!(integer_sequence_4<usize>));
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn tuple_for_each_with_index_feedback_vector<T: Copy, const N: i32, U: Copy>(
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
    tuple_for_each_with_index_impl_4_feedback_vector::<T, N, U>(tpl, function, rt::zeroed!(integer_sequence_4<usize>));
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn tuple_for_each_with_index_tuple_ref_3<T: Copy, U: Copy, V: Copy, Function: Copy, W: Copy>(
    tpl: *mut tuple_4<T, Input, U, V>,
    function: *mut Function,
) where
    *const tuple_4<T, Input, U, V>: TupleForEachWithIndexImpl_2<Function, *mut Function, W>,
{
    <*const tuple_4<T, Input, U, V> as TupleForEachWithIndexImpl_2<Function, *mut Function, W>>::tuple_for_each_with_index_impl(tpl, function, rt::zeroed!(integer_sequence_4<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_tuple_ref<T: Copy, Function: Copy, U: Copy, V: Copy, W: Copy, const N: usize>(
    tpl: *mut T,
    function: *mut Function,
) where
    Function: Call<U, *const U, V, 0> + Call<W, *const W, V, N>,
    *const T: GetScopeInfo<U, W> + GetScopeInfo_2<W, U>,
{
    tuple_for_each_with_index_impl_2_tuple::<T, Function, U, V, W, N>(
        tpl,
        function,
        rt::zeroed!(integer_sequence_2<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_tuple_ref_2<T: Copy, Function: Copy, U: Copy, V: Copy>(
    tpl: *mut T,
    function: *mut Function,
) where
    Function: CallRegister<U, *const U, V, 0>,
    *const T: GetOperation<*const U, U>,
{
    tuple_for_each_with_index_impl_0_tuple::<T, Function, U, V>(tpl, function, rt::zeroed!(integer_sequence_1));
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn tuple_for_each_with_index_input_6<const N: i32>(
    tpl: *mut tuple<Input, i32, i32>,
    function: *mut MoveArgumentsForBuiltinClosure_3<N, Input, Input, i32, i32>,
) {
    tuple_for_each_with_index_impl_3_input_2::<N>(tpl, function, rt::zeroed!(integer_sequence<usize>));
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn tuple_for_each_with_index_input_3<
    T: Copy,
    U: Copy,
    Function: Copy,
    V: Copy,
    W: Copy,
    const N: usize,
    const M: usize,
>(
    tpl: *mut tuple<Input, T, U>,
    function: *mut Function,
) where
    Function: CallInput<V, 0> + Call<T, *const T, W, N> + Call<U, *const U, V, M>,
{
    tuple_for_each_with_index_impl_3_input::<T, U, Function, V, W, N, M>(
        tpl,
        function,
        rt::zeroed!(integer_sequence<usize>),
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn tuple_for_each_with_index_input_5<const N: i32>(
    tpl: *mut TupleInputU32,
    function: *mut MoveArgumentsForBuiltinClosure_2<N, Input, Input, *mut u32>,
) {
    tuple_for_each_with_index_impl_2_input_2::<N>(tpl, function, rt::zeroed!(integer_sequence_2<usize>));
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn tuple_for_each_with_index_input_4<T: Copy, Function: Copy, U: Copy, V: Copy, const N: usize>(
    tpl: *mut tuple<Input, Input, T>,
    function: *mut Function,
) where
    Function: CallInput<U, 0> + CallInput<U, 1> + Call<T, *const T, V, N>,
{
    tuple_for_each_with_index_impl_3_input_3::<T, Function, U, V, N>(
        tpl,
        function,
        rt::zeroed!(integer_sequence<usize>),
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn tuple_for_each_with_index_input<const N: i32, T: Copy, U: Copy>(
    tpl: *mut TupleInputInput,
    function: *mut MoveArgumentsForBuiltinClosure_2<N, T, Input, Input>,
) where
    *const TupleInputInput:
        TupleForEachWithIndexImpl_3<N, T, *mut MoveArgumentsForBuiltinClosure_2<N, T, Input, Input>, U>,
{
    <*const TupleInputInput as TupleForEachWithIndexImpl_3<
        N,
        T,
        *mut MoveArgumentsForBuiltinClosure_2<N, T, Input, Input>,
        U,
    >>::tuple_for_each_with_index_impl(tpl, function, rt::zeroed!(integer_sequence_2<usize>));
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn tuple_for_each_with_index_input_2<Function: Copy, T: Copy>(tpl: *mut TupleInput, function: *mut Function)
where
    Function: CallInput_3<T>,
{
    tuple_for_each_with_index_impl_0_input::<Function, T>(tpl, function, rt::zeroed!(integer_sequence_1));
}

#[cfg(feature = "v8")]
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
    > for *mut tuple<ExternalReference, i32, Handle<FunctionTemplateInfo>>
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

#[cfg(feature = "v8")]
impl<const N: i32>
    TupleForEachWithIndex<
        MoveArgumentsForBuiltinClosure_3<N, Input, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>,
        (),
    > for *mut TupleNameTaggedIndex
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

#[cfg(feature = "v8")]
impl<const N: i32, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>
    TupleForEachWithIndex<MoveArgumentsForBuiltinClosure_2<N, T, U, V>, Y> for *mut tuple<Register, W, X>
where
    MoveArgumentsForBuiltinClosure_2<N, T, U, V>: Call<W, *const W, Y, 1> + Call<X, *const X, Y, 2>,
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index(tpl: Self, function: *mut MoveArgumentsForBuiltinClosure_2<N, T, U, V>) {
        tuple_for_each_with_index::<Register, W, X, MoveArgumentsForBuiltinClosure_2<N, T, U, V>, Y, 1, 2>(
            tpl, function,
        )
    }
}

#[cfg(feature = "v8")]
impl<const N: i32, T: Copy>
    TupleForEachWithIndexName<
        MoveArgumentsForBuiltinClosure<
            N,
            Handle<NativeContext>,
            Handle<FeedbackVector>,
            TaggedTaggedIndex,
            Handle<HeapObject>,
            TaggedSmi,
        >,
        T,
    > for *mut TupleFeedbackVectorHeapObject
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
        tuple_for_each_with_index_feedback_vector_2::<N, T>(tpl, function)
    }
}

#[cfg(feature = "v8")]
impl<const N: i32, T: Copy>
    TupleForEachWithIndexName<
        MoveArgumentsForBuiltinClosure<
            N,
            Handle<NativeContext>,
            Handle<FeedbackVector>,
            TaggedTaggedIndex,
            Handle<ObjectBoilerplateDescription>,
            TaggedSmi,
        >,
        T,
    > for *mut TupleFeedbackVectorObjectBoilerplateDescription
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
        tuple_for_each_with_index_feedback_vector::<ObjectBoilerplateDescription, N, T>(tpl, function)
    }
}

#[cfg(feature = "v8")]
rt::forward!(*mut TupleFeedbackVectorString as TupleForEachWithIndexName<MoveArgumentsForBuiltinClosureCreateRegExpLiteral, ()>: tuple_for_each_with_index(tpl: Self, function: *mut MoveArgumentsForBuiltinClosureCreateRegExpLiteral) = tuple_for_each_with_index_feedback_vector::<String, { builtin::CreateRegExpLiteral }, CreateRegExpLiteralDescriptor>);

#[cfg(feature = "v8")]
impl<const N: i32, T: Copy>
    TupleForEachWithIndexName<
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
        tuple_for_each_with_index_tuple_ref_3::<
            T,
            TaggedTaggedIndex,
            Handle<FeedbackVector>,
            MoveArgumentsForBuiltinClosure<N, Input, T, Input, TaggedTaggedIndex, Handle<FeedbackVector>>,
            (),
        >(tpl, function)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy, W: Copy> TupleForEachWithIndexName<T, W> for *mut tuple_4<U, Input, i32, V>
where
    *const tuple_4<U, Input, i32, V>: TupleForEachWithIndexImpl_2<T, *mut T, W>,
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index(tpl: Self, function: *mut T) {
        tuple_for_each_with_index_tuple_ref_3::<U, i32, V, T, W>(tpl, function)
    }
}

#[cfg(feature = "v8")]
impl<const N: i32, T: Copy> TupleForEachWithIndex<MoveArgumentsForBuiltinClosure_2<N, Input, Handle<ScopeInfo>, u32>, T>
    for *mut TupleScopeInfo
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index(
        tpl: Self,
        function: *mut MoveArgumentsForBuiltinClosure_2<N, Input, Handle<ScopeInfo>, u32>,
    ) {
        tuple_for_each_with_index_tuple_ref::<
            TupleScopeInfo,
            MoveArgumentsForBuiltinClosure_2<N, Input, Handle<ScopeInfo>, u32>,
            Handle<ScopeInfo>,
            T,
            u32,
            0,
        >(tpl, function)
    }
}

#[cfg(feature = "v8")]
rt::forward!(*mut TupleSharedFunctionInfoFeedbackCell as TupleForEachWithIndex<MoveArgumentsForBuiltinClosureFastNewClosure, ()>: tuple_for_each_with_index(tpl: Self, function: *mut MoveArgumentsForBuiltinClosureFastNewClosure) = tuple_for_each_with_index_tuple_ref::<TupleSharedFunctionInfoFeedbackCell, MoveArgumentsForBuiltinClosureFastNewClosure, Handle<SharedFunctionInfo>, FastNewClosureDescriptor, Handle<FeedbackCell>, 1>);

#[cfg(feature = "v8")]
impl<const N: i32> TupleForEachWithIndex<MoveArgumentsForBuiltinClosure_4<N, *mut Register, *mut Register>, ()>
    for *mut TupleRegisterRegister
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index(
        tpl: Self,
        function: *mut MoveArgumentsForBuiltinClosure_4<N, *mut Register, *mut Register>,
    ) {
        tuple_for_each_with_index_tuple_ref::<
            TupleRegisterRegister,
            MoveArgumentsForBuiltinClosure_4<N, *mut Register, *mut Register>,
            Register,
            (),
            Register,
            1,
        >(tpl, function)
    }
}

#[cfg(feature = "v8")]
rt::forward!(*mut TupleRegisterFeedbackVector as TupleForEachWithIndexName<MoveArgumentsForBuiltinClosureLoadICRegister, ()>: tuple_for_each_with_index(tpl: Self, function: *mut MoveArgumentsForBuiltinClosureLoadICRegister) = tuple_for_each_with_index_register);
#[cfg(feature = "v8")]
rt::forward!(*mut TupleRegister as TupleForEachWithIndex_2<MoveArgumentsForBuiltinClosure_5<{ builtin::CopyFastSmiOrObjectElements }, *mut Register>, ()>: tuple_for_each_with_index(tpl: Self, function: *mut MoveArgumentsForBuiltinClosure_5<{ builtin::CopyFastSmiOrObjectElements }, *mut Register>) = tuple_for_each_with_index_tuple_ref_2::<TupleRegister, MoveArgumentsForBuiltinClosure_5<{ builtin::CopyFastSmiOrObjectElements }, *mut Register>, Register, ()>);
#[cfg(feature = "v8")]
rt::forward!(*mut TupleRegister as TupleForEachWithIndex_2<MoveArgumentsForBuiltinClosure_4<{ builtin::ToNumeric }, Handle<NativeContext>, *mut Register>, ()>: tuple_for_each_with_index(tpl: Self, function: *mut MoveArgumentsForBuiltinClosure_4<{ builtin::ToNumeric }, Handle<NativeContext>, *mut Register>) = tuple_for_each_with_index_tuple_ref_2::<TupleRegister, MoveArgumentsForBuiltinClosure_4<{ builtin::ToNumeric }, Handle<NativeContext>, *mut Register>, Register, ToNumericDescriptor>);
#[cfg(feature = "v8")]
rt::forward!(*mut TupleXMMRegister as TupleForEachWithIndex_2<MoveArgumentsForBuiltinClosure_5<{ builtin::NewHeapNumber }, *mut XMMRegister>, ()>: tuple_for_each_with_index(tpl: Self, function: *mut MoveArgumentsForBuiltinClosure_5<{ builtin::NewHeapNumber }, *mut XMMRegister>) = tuple_for_each_with_index_tuple_ref_2::<TupleXMMRegister, MoveArgumentsForBuiltinClosure_5<{ builtin::NewHeapNumber }, *mut XMMRegister>, XMMRegister, ()>);
#[cfg(feature = "v8")]
rt::forward!(*mut TupleRegister as TupleForEachWithIndex_2<MoveArgumentsForBuiltinClosure_4<{ builtin::ToNumber }, Handle<NativeContext>, *mut Register>, ()>: tuple_for_each_with_index(tpl: Self, function: *mut MoveArgumentsForBuiltinClosure_4<{ builtin::ToNumber }, Handle<NativeContext>, *mut Register>) = tuple_for_each_with_index_register_2);

#[cfg(feature = "v8")]
impl<const N: i32> TupleForEachWithIndex<MoveArgumentsForBuiltinClosure_3<N, Input, Input, i32, i32>, ()>
    for *mut tuple<Input, i32, i32>
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index(
        tpl: Self,
        function: *mut MoveArgumentsForBuiltinClosure_3<N, Input, Input, i32, i32>,
    ) {
        tuple_for_each_with_index_input_6::<N>(tpl, function)
    }
}

#[cfg(feature = "v8")]
impl<const N: i32, T: Copy, U: Copy, V: Copy, W: Copy>
    TupleForEachWithIndex<MoveArgumentsForBuiltinClosure_3<N, T, Input, U, Handle<V>>, W>
    for *mut tuple<Input, U, Handle<V>>
where
    MoveArgumentsForBuiltinClosure_3<N, T, Input, U, Handle<V>>: Call<U, *const U, (), 0>,
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index(
        tpl: Self,
        function: *mut MoveArgumentsForBuiltinClosure_3<N, T, Input, U, Handle<V>>,
    ) {
        tuple_for_each_with_index_input_3::<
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

#[cfg(feature = "v8")]
rt::forward!(*mut tuple<Input, Handle<InternalizedString>, Register> as TupleForEachWithIndex<MoveArgumentsForBuiltinClosureStringEqual, ()>: tuple_for_each_with_index(tpl: Self, function: *mut MoveArgumentsForBuiltinClosureStringEqual) = tuple_for_each_with_index_input_3::<Handle<InternalizedString>, Register, MoveArgumentsForBuiltinClosureStringEqual, StringEqualDescriptor, StringEqualDescriptor, 1, 2>);

#[cfg(feature = "v8")]
impl<const N: i32> TupleForEachWithIndex<MoveArgumentsForBuiltinClosure_2<N, Input, Input, *mut u32>, ()>
    for *mut TupleInputU32
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index(
        tpl: Self,
        function: *mut MoveArgumentsForBuiltinClosure_2<N, Input, Input, *mut u32>,
    ) {
        tuple_for_each_with_index_input_5::<N>(tpl, function)
    }
}

#[cfg(feature = "v8")]
rt::forward!(*mut TupleInputName as TupleForEachWithIndexName<MoveArgumentsForBuiltinClosureLoadICInput, ()>: tuple_for_each_with_index(tpl: Self, function: *mut MoveArgumentsForBuiltinClosureLoadICInput) = template_utils::tuple_for_each_with_index_input_2);
#[cfg(feature = "v8")]
rt::forward!(*mut TupleInputSmi as TupleForEachWithIndex_2<MoveArgumentsForBuiltinClosure_4<{ builtin::CheckMaglevType }, Input, TaggedSmi>, ()>: tuple_for_each_with_index(tpl: Self, function: *mut MoveArgumentsForBuiltinClosure_4<{ builtin::CheckMaglevType }, Input, TaggedSmi>) = template_utils::tuple_for_each_with_index_input_3);
#[cfg(feature = "v8")]
rt::forward!(*mut TupleInputTaggedIndexTaggedIndex as TupleForEachWithIndexName<MoveArgumentsForBuiltinClosureGetIteratorWithFeedback, ()>: tuple_for_each_with_index(tpl: Self, function: *mut MoveArgumentsForBuiltinClosureGetIteratorWithFeedback) = template_utils::tuple_for_each_with_index_input_4);
#[cfg(feature = "v8")]
rt::forward!(*mut tuple<Input, Input, Register> as TupleForEachWithIndex<MoveArgumentsForBuiltinClosure_2<{ builtin::StringEqual }, Input, Input, Register>, ()>: tuple_for_each_with_index(tpl: Self, function: *mut MoveArgumentsForBuiltinClosure_2<{ builtin::StringEqual }, Input, Input, Register>) = tuple_for_each_with_index_input_4::<Register, MoveArgumentsForBuiltinClosure_2<{ builtin::StringEqual }, Input, Input, Register>, StringEqualDescriptor, StringEqualDescriptor, 2>);
#[cfg(feature = "v8")]
rt::forward!(*mut tuple<Input, Input, TaggedSmi> as TupleForEachWithIndex<MoveArgumentsForBuiltinClosureDeleteProperty, ()>: tuple_for_each_with_index(tpl: Self, function: *mut MoveArgumentsForBuiltinClosureDeleteProperty) = tuple_for_each_with_index_input_4::<TaggedSmi, MoveArgumentsForBuiltinClosureDeleteProperty, DeletePropertyDescriptor, (), 0>);
#[cfg(feature = "v8")]
rt::forward!(*mut tuple_4<Input, Input, Input, Input> as TupleForEachWithIndexName<MoveArgumentsForBuiltinClosureStringFastLocaleCompare, ()>: tuple_for_each_with_index(tpl: Self, function: *mut MoveArgumentsForBuiltinClosureStringFastLocaleCompare) = template_utils::tuple_for_each_with_index_input_5);
#[cfg(feature = "v8")]
rt::forward!(*mut tuple<Input, Input, Input> as TupleForEachWithIndex<MoveArgumentsForBuiltinClosure_2<{ builtin::StringIndexOf }, Input, Input, Input>, ()>: tuple_for_each_with_index(tpl: Self, function: *mut MoveArgumentsForBuiltinClosure_2<{ builtin::StringIndexOf }, Input, Input, Input>) = template_utils::tuple_for_each_with_index_input_6);

#[cfg(feature = "v8")]
impl<const N: i32, T: Copy, U: Copy> TupleForEachWithIndex<MoveArgumentsForBuiltinClosure_2<N, T, Input, Input>, U>
    for *mut TupleInputInput
where
    *const TupleInputInput:
        TupleForEachWithIndexImpl_3<N, T, *mut MoveArgumentsForBuiltinClosure_2<N, T, Input, Input>, U>,
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index(
        tpl: Self,
        function: *mut MoveArgumentsForBuiltinClosure_2<N, T, Input, Input>,
    ) {
        tuple_for_each_with_index_input::<N, T, U>(tpl, function)
    }
}

#[cfg(feature = "v8")]
impl<Function: Copy, T: Copy> TupleForEachWithIndex_2<Function, T> for *mut TupleInput
where
    Function: CallInput_3<T>,
{
    #[inline(always)]
    unsafe fn tuple_for_each_with_index(tpl: Self, function: *mut Function) {
        tuple_for_each_with_index_input_2::<Function, T>(tpl, function)
    }
}
