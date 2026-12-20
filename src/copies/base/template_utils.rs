// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/template-utils.h

use crate::builtin_definitions::builtin;
use crate::lib::ranges::transform_view;
use crate::lib::tuple::{
    TupleBoolObjectWord32, TupleFeedbackVectorFeedbackVector, TupleI32Input, TupleI32InputFeedbackVector,
    TupleI32IotaView, TupleInputFeedbackVector, TupleInputFeedbackVectorHandleI32, TupleInputFeedbackVectorHandleName,
    TupleInputI32, TupleInputMoveFeedbackVector, TupleInputMoveInputInput, TupleInputName, TupleInputTaggedIndexInput,
    TupleInputTaggedIndexTagged, TupleInputTaggedIndexTaggedI32, TupleInputTaggedIndexTaggedIndex,
    TupleInputTaggedIndexTaggedTaggedIndex, TupleInputTaggedIndexTagged_2, TupleNameInput, TupleObjectWord32V,
    TupleRegisterFeedbackVector, TupleRegisterTaggedIndex, TupleSharedFunctionInfoInput, get_copy_0_3, get_copy_0_5,
    get_copy_0_6, get_copy_0_7, get_copy_0_tuple, get_copy_1_3, get_copy_1_5, get_copy_1_6, get_copy_1_8,
    get_copy_1_move, get_copy_1_tuple, get_copy_2_2, get_copy_2_5, get_copy_2_6, get_copy_2_7, get_copy_2_tuple,
    get_copy_3_2, get_copy_3_4, get_copy_3_move, get_copy_3_tuple, get_copy_4_2, get_copy_4_move, get_copy_4_tuple,
    get_copy_5, get_copy_input, get_copy_input_0, get_copy_input_input, get_copy_tuple, tuple, tuple_4,
};
use crate::lib::type_traits::integral_constant;
use crate::lib::utility::{
    integer_sequence, integer_sequence_1, integer_sequence_2, integer_sequence_4, integer_sequence_5,
    integer_sequence_7,
};
use crate::src::base::template_utils;
use crate::src::base::template_utils::tuple_slice_impl_0_0;
use crate::src::codegen::interface_descriptors::{
    CallWithArrayLikeDescriptor, CheckMaglevTypeDescriptor, KeyedLoadWithVectorDescriptor,
    LoadWithReceiverAndVectorDescriptor, LoadWithVectorDescriptor, StoreGlobalWithVectorDescriptor,
};
use crate::src::codegen::x64::register_x64::Register;
use crate::src::compiler::turboshaft::index::{V, Word32};
use crate::src::copies::lib::tuple::{
    TupleInputInput, TupleInputSmi, TupleRegister, get_copy_input_input_i32, get_copy_input_input_i32_2,
    get_copy_input_input_input, get_copy_input_input_input_tuple, get_copy_input_input_input_tuple_2,
    get_copy_input_move_1, get_copy_input_move_2, get_copy_input_move_3, get_copy_input_move_4, get_copy_input_move_5,
    get_copy_input_move_6, get_copy_input_move_7, get_copy_input_smi_0, get_copy_input_smi_1,
    get_copy_register_register_tuple,
};
use crate::src::gen_::intl_wasm::interface_descriptors::{
    GetIteratorWithFeedbackDescriptor, GetTemplateObjectDescriptor, StringFastLocaleCompareDescriptor,
    StringIndexOfDescriptor,
};
use crate::src::handles::handles::Handle;
use crate::src::maglev::maglev_assembler::{
    MoveArgumentsForBuiltinClosureCallWithSpread, MoveArgumentsForBuiltinClosureConstructWithSpreadWithFeedback,
    MoveArgumentsForBuiltinClosureDefineKeyedOwnIC, MoveArgumentsForBuiltinClosureForInNext,
    MoveArgumentsForBuiltinClosureGetIteratorWithFeedback, MoveArgumentsForBuiltinClosureGetTemplateObject,
    MoveArgumentsForBuiltinClosureKeyedLoadIC, MoveArgumentsForBuiltinClosureLoadICInput,
    MoveArgumentsForBuiltinClosureLoadICRegister, MoveArgumentsForBuiltinClosureLoadSuperICInput,
    MoveArgumentsForBuiltinClosureLoadSuperICRegister, MoveArgumentsForBuiltinClosureStoreGlobalIC,
    MoveArgumentsForBuiltinClosureStringFastLocaleCompare, MoveArgumentsForBuiltinClosure_2,
    MoveArgumentsForBuiltinClosure_4,
};
use crate::src::maglev::maglev_ir::{
    ArgsFromToClosure, CallWithSpreadArgsNoSpreadClosure, Construct, ConstructWithSpreadArgsNoSpreadClosure, Input,
};
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{TaggedSmi, TaggedTaggedIndex};

#[inline]
pub unsafe fn tuple_slice_impl_0_i32(
    tpl: *const TupleI32InputFeedbackVector,
    p2: integer_sequence_5<usize>,
) -> TupleI32Input {
    TupleI32Input::with_5_t(
        *get_copy_input_0::<i32, Input>(tpl),
        *get_copy_input::<i32, Input, Input, 1, 8>(tpl),
        *get_copy_input::<i32, Input, Input, 2, 24>(tpl),
        *get_copy_input::<i32, Input, Input, 3, 40>(tpl),
        *get_copy_input::<i32, Input, Input, 4, 56>(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_input_4(
    tpl: *const TupleInputFeedbackVectorHandleI32,
    p2: integer_sequence_4<usize>,
) -> tuple_4<Input, Input, i32, i32> {
    tuple_4::<Input, Input, i32, i32>::with_4_t(
        *get_copy_0_6::<Input, Input, i32, i32, Handle<FeedbackVector>, transform_view<ArgsFromToClosure<3, Construct>>>(
            tpl,
        ),
        *get_copy_1_6::<Input, Input, i32, i32, Handle<FeedbackVector>, transform_view<ArgsFromToClosure<3, Construct>>>(
            tpl,
        ),
        *get_copy_2_6::<Input, Input, i32, i32, Handle<FeedbackVector>, transform_view<ArgsFromToClosure<3, Construct>>>(
            tpl,
        ),
        *get_copy_3_4::<Input, Input, i32, i32, Handle<FeedbackVector>, transform_view<ArgsFromToClosure<3, Construct>>>(
            tpl,
        ),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_input_5(
    tpl: *const TupleInputTaggedIndexTaggedI32,
    p2: integer_sequence_5<usize>,
) -> TupleInputTaggedIndexTagged {
    TupleInputTaggedIndexTagged::with_5_t(
        *get_copy_input_input_i32(tpl),
        *get_copy_input_input_i32_2(tpl),
        *get_copy_input_input::<i32, 2, 32>(tpl),
        *get_copy_input_input::<Input, 3, 40>(tpl),
        *get_copy_input_input::<TaggedTaggedIndex, 4, 56>(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_input_5_2(
    tpl: *const TupleInputTaggedIndexTaggedTaggedIndex,
    p2: integer_sequence_5<usize>,
) -> TupleInputTaggedIndexTagged_2 {
    TupleInputTaggedIndexTagged_2::with_5_t(
        *get_copy_input_0::<Input, TaggedTaggedIndex>(tpl),
        *get_copy_input_input_input(tpl),
        *get_copy_input::<Input, TaggedTaggedIndex, Input, 2, 32>(tpl),
        *get_copy_input::<Input, TaggedTaggedIndex, Input, 3, 48>(tpl),
        *get_copy_input::<Input, TaggedTaggedIndex, TaggedTaggedIndex, 4, 64>(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_1_4(
    tpl: *const TupleInputMoveFeedbackVector,
    p2: integer_sequence_4<usize>,
) -> TupleInputFeedbackVector {
    TupleInputFeedbackVector::with_4_u(
        *get_copy_1_move::<Input, Input, Input, i32, *const Handle<FeedbackVector>>(tpl),
        *get_copy_2_7::<Input, Input, Input, i32, *const Handle<FeedbackVector>>(tpl),
        *get_copy_3_move::<Input, Input, Input, i32, *const Handle<FeedbackVector>>(tpl),
        *get_copy_4_move::<Input, Input, Input, i32, *const Handle<FeedbackVector>>(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_1_7(
    tpl: *const TupleInputMoveInputInput,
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
pub unsafe fn tuple_slice_impl_3(
    tpl: *const TupleInputI32,
    p2: integer_sequence_1,
) -> TupleI32IotaView<transform_view<CallWithSpreadArgsNoSpreadClosure>> {
    TupleI32IotaView::<transform_view<CallWithSpreadArgsNoSpreadClosure>>::new(*get_copy_3_2::<
        Input,
        i32,
        Input,
        transform_view<CallWithSpreadArgsNoSpreadClosure>,
    >(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_4(
    tpl: *const TupleInputFeedbackVectorHandleI32,
    p2: integer_sequence_2<usize>,
) -> TupleFeedbackVectorFeedbackVector<transform_view<ArgsFromToClosure<3, Construct>>> {
    TupleFeedbackVectorFeedbackVector::<transform_view<ArgsFromToClosure<3, Construct>>>::new(
        *get_copy_4_2::<Input, Input, i32, i32, Handle<FeedbackVector>, transform_view<ArgsFromToClosure<3, Construct>>>(
            tpl,
        ),
        *get_copy_5::<Input, Input, i32, i32, Handle<FeedbackVector>, transform_view<ArgsFromToClosure<3, Construct>>>(
            tpl,
        ),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_5(
    tpl: *const TupleInputTaggedIndexTaggedI32,
    p2: integer_sequence_2<usize>,
) -> TupleFeedbackVectorFeedbackVector<transform_view<ConstructWithSpreadArgsNoSpreadClosure>> {
    TupleFeedbackVectorFeedbackVector::<transform_view<ConstructWithSpreadArgsNoSpreadClosure>>::new(
        *get_copy_input_input::<Handle<FeedbackVector>, 5, 64>(tpl),
        *get_copy_input_input::<transform_view<ConstructWithSpreadArgsNoSpreadClosure>, 6, 72>(tpl),
    )
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_i32(
    tpl: *const TupleI32Input,
    function: *mut MoveArgumentsForBuiltinClosureForInNext,
    p3: integer_sequence_5<usize>,
) {
    MoveArgumentsForBuiltinClosureForInNext::call_i32(
        function,
        *get_copy_0_7::<i32, Input, Input, Input, Input>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureForInNext::call::<1>(
        function,
        get_copy_tuple::<i32, Input, Input, Input, Input, Input, 1, 8>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureForInNext::call::<2>(
        function,
        get_copy_tuple::<i32, Input, Input, Input, Input, Input, 2, 24>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureForInNext::call::<3>(
        function,
        get_copy_tuple::<i32, Input, Input, Input, Input, Input, 3, 40>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureForInNext::call::<4>(
        function,
        get_copy_tuple::<i32, Input, Input, Input, Input, Input, 4, 56>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_name(
    tpl: *const TupleNameInput,
    function: *mut MoveArgumentsForBuiltinClosureStoreGlobalIC,
    p3: integer_sequence_4<usize>,
) {
    MoveArgumentsForBuiltinClosureStoreGlobalIC::call_handle_2::<Name, StoreGlobalWithVectorDescriptor, 0>(
        function,
        *get_copy_0_3::<Handle<Name>, Input, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureStoreGlobalIC::call_input_2::<StoreGlobalWithVectorDescriptor, 1>(
        function,
        get_copy_1_3::<Handle<Name>, Input, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureStoreGlobalIC::call_2::<TaggedTaggedIndex, StoreGlobalWithVectorDescriptor, 2>(
        function,
        *get_copy_2_tuple::<Handle<Name>, Input, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureStoreGlobalIC::call_handle_2::<FeedbackVector, StoreGlobalWithVectorDescriptor, 3>(
        function,
        *get_copy_3_2::<Handle<Name>, Input, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_shared_function_info(
    tpl: *const TupleSharedFunctionInfoInput,
    function: *mut MoveArgumentsForBuiltinClosureGetTemplateObject,
    p3: integer_sequence_4<usize>,
) {
    MoveArgumentsForBuiltinClosureGetTemplateObject::call_handle::<SharedFunctionInfo, GetTemplateObjectDescriptor, 0>(
        function,
        *get_copy_0_3::<Handle<SharedFunctionInfo>, Input, i32, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureGetTemplateObject::call_input::<GetTemplateObjectDescriptor, 1>(
        function,
        get_copy_1_3::<Handle<SharedFunctionInfo>, Input, i32, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureGetTemplateObject::call::<i32, GetTemplateObjectDescriptor, 2>(
        function,
        *get_copy_2_tuple::<Handle<SharedFunctionInfo>, Input, i32, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureGetTemplateObject::call_handle::<FeedbackVector, GetTemplateObjectDescriptor, 3>(
        function,
        *get_copy_3_2::<Handle<SharedFunctionInfo>, Input, i32, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_register_4(
    tpl: *const TupleRegisterFeedbackVector,
    function: *mut MoveArgumentsForBuiltinClosureLoadICRegister,
    p3: integer_sequence_4<usize>,
) {
    MoveArgumentsForBuiltinClosureLoadICRegister::call_2::<Register, LoadWithVectorDescriptor, 0>(
        function,
        *get_copy_0_3::<Register, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureLoadICRegister::call_handle_2::<Name, LoadWithVectorDescriptor, 1>(
        function,
        *get_copy_1_3::<Register, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureLoadICRegister::call_2::<TaggedTaggedIndex, LoadWithVectorDescriptor, 2>(
        function,
        *get_copy_2_tuple::<Register, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureLoadICRegister::call_handle_2::<FeedbackVector, LoadWithVectorDescriptor, 3>(
        function,
        *get_copy_3_2::<Register, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_register_5(
    tpl: *const TupleRegisterTaggedIndex,
    function: *mut MoveArgumentsForBuiltinClosureLoadSuperICRegister,
    p3: integer_sequence_5<usize>,
) {
    MoveArgumentsForBuiltinClosureLoadSuperICRegister::call_2::<Register, LoadWithReceiverAndVectorDescriptor, 0>(
        function,
        *get_copy_0_5::<Register, Register, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureLoadSuperICRegister::call_2::<Register, LoadWithReceiverAndVectorDescriptor, 1>(
        function,
        *get_copy_1_5::<Register, Register, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureLoadSuperICRegister::call_handle::<Name, LoadWithReceiverAndVectorDescriptor, 2>(
        function,
        *get_copy_2_5::<Register, Register, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureLoadSuperICRegister::call_2::<
        TaggedTaggedIndex,
        LoadWithReceiverAndVectorDescriptor,
        3,
    >(
        function,
        *get_copy_3_tuple::<Register, Register, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureLoadSuperICRegister::call_handle::<
        FeedbackVector,
        LoadWithReceiverAndVectorDescriptor,
        4,
    >(
        function,
        *get_copy_4_tuple::<Register, Register, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_register_0(
    tpl: *const TupleRegister,
    function: *mut MoveArgumentsForBuiltinClosure_4<{ builtin::ToNumber }, Handle<NativeContext>, *mut Register>,
    p3: integer_sequence_1,
) {
    MoveArgumentsForBuiltinClosure_4::<{ builtin::ToNumber }, Handle<NativeContext>, *mut Register>::call_to_number(
        function,
        *get_copy_register_register_tuple(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_input_3(
    tpl: *const tuple<Input, i32, Input>,
    function: *mut MoveArgumentsForBuiltinClosureCallWithSpread,
    p3: integer_sequence<usize>,
) {
    MoveArgumentsForBuiltinClosureCallWithSpread::call_input_3::<0>(
        function,
        get_copy_0_tuple::<Input, i32, Input>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureCallWithSpread::call_i32(
        function,
        *get_copy_1_tuple::<Input, i32, Input>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureCallWithSpread::call_input_3::<2>(
        function,
        get_copy_2_2::<Input, i32, Input>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_input_4(
    tpl: *const TupleInputName,
    function: *mut MoveArgumentsForBuiltinClosureLoadICInput,
    p3: integer_sequence_4<usize>,
) {
    MoveArgumentsForBuiltinClosureLoadICInput::call_input_2::<LoadWithVectorDescriptor, 0>(
        function,
        get_copy_0_3::<Input, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureLoadICInput::call_handle_2::<Name, LoadWithVectorDescriptor, 1>(
        function,
        *get_copy_1_3::<Input, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureLoadICInput::call_2::<TaggedTaggedIndex, LoadWithVectorDescriptor, 2>(
        function,
        *get_copy_2_tuple::<Input, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureLoadICInput::call_handle_2::<FeedbackVector, LoadWithVectorDescriptor, 3>(
        function,
        *get_copy_3_2::<Input, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_input_2(
    tpl: *const TupleInputSmi,
    function: *mut MoveArgumentsForBuiltinClosure_4<{ builtin::CheckMaglevType }, Input, TaggedSmi>,
    p3: integer_sequence_2<usize>,
) {
    MoveArgumentsForBuiltinClosure_4::<{ builtin::CheckMaglevType }, Input, TaggedSmi>::call::<CheckMaglevTypeDescriptor>(
        function,
        get_copy_input_smi_0(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosure_4::<{ builtin::CheckMaglevType }, Input, TaggedSmi>::call_2::<
        TaggedSmi,
        CheckMaglevTypeDescriptor,
        1,
    >(function, *get_copy_input_smi_1(tpl), rt::zeroed!(integral_constant<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_input_4_2(
    tpl: *const TupleInputTaggedIndexTaggedIndex,
    function: *mut MoveArgumentsForBuiltinClosureGetIteratorWithFeedback,
    p3: integer_sequence_4<usize>,
) {
    MoveArgumentsForBuiltinClosureGetIteratorWithFeedback::call_input::<GetIteratorWithFeedbackDescriptor, 0>(
        function,
        get_copy_0_3::<Input, TaggedTaggedIndex, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureGetIteratorWithFeedback::call::<
        TaggedTaggedIndex,
        GetIteratorWithFeedbackDescriptor,
        1,
    >(
        function,
        *get_copy_1_3::<Input, TaggedTaggedIndex, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureGetIteratorWithFeedback::call::<
        TaggedTaggedIndex,
        GetIteratorWithFeedbackDescriptor,
        2,
    >(
        function,
        *get_copy_2_tuple::<Input, TaggedTaggedIndex, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureGetIteratorWithFeedback::call_handle::<
        FeedbackVector,
        GetIteratorWithFeedbackDescriptor,
        3,
    >(
        function,
        *get_copy_3_2::<Input, TaggedTaggedIndex, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_input_5(
    tpl: *const TupleInputTaggedIndexTagged,
    function: *mut MoveArgumentsForBuiltinClosureConstructWithSpreadWithFeedback,
    p3: integer_sequence_5<usize>,
) {
    MoveArgumentsForBuiltinClosureConstructWithSpreadWithFeedback::call::<0>(
        function,
        get_copy_0_5::<Input, Input, i32, Input, TaggedTaggedIndex>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureConstructWithSpreadWithFeedback::call::<1>(
        function,
        get_copy_1_5::<Input, Input, i32, Input, TaggedTaggedIndex>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureConstructWithSpreadWithFeedback::call_2::<i32, 2>(
        function,
        *get_copy_2_5::<Input, Input, i32, Input, TaggedTaggedIndex>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureConstructWithSpreadWithFeedback::call::<3>(
        function,
        get_copy_3_tuple::<Input, Input, i32, Input, TaggedTaggedIndex>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureConstructWithSpreadWithFeedback::call_2::<TaggedTaggedIndex, 4>(
        function,
        *get_copy_4_tuple::<Input, Input, i32, Input, TaggedTaggedIndex>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_input_5_2(
    tpl: *const TupleInputFeedbackVectorHandleName,
    function: *mut MoveArgumentsForBuiltinClosureLoadSuperICInput,
    p3: integer_sequence_5<usize>,
) {
    MoveArgumentsForBuiltinClosureLoadSuperICInput::call::<LoadWithReceiverAndVectorDescriptor, 0>(
        function,
        get_copy_0_5::<Input, Input, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureLoadSuperICInput::call::<LoadWithReceiverAndVectorDescriptor, 1>(
        function,
        get_copy_1_5::<Input, Input, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureLoadSuperICInput::call_handle::<Name, LoadWithReceiverAndVectorDescriptor, 2>(
        function,
        *get_copy_2_5::<Input, Input, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureLoadSuperICInput::call_2::<TaggedTaggedIndex, LoadWithReceiverAndVectorDescriptor, 3>(
        function,
        *get_copy_3_tuple::<Input, Input, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureLoadSuperICInput::call_handle::<FeedbackVector, LoadWithReceiverAndVectorDescriptor, 4>(
        function,
        *get_copy_4_tuple::<Input, Input, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_input_4_3(
    tpl: *const TupleInputTaggedIndexInput,
    function: *mut MoveArgumentsForBuiltinClosureKeyedLoadIC,
    p3: integer_sequence_4<usize>,
) {
    MoveArgumentsForBuiltinClosureKeyedLoadIC::call_input_2::<KeyedLoadWithVectorDescriptor, 0>(
        function,
        get_copy_0_3::<Input, Input, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureKeyedLoadIC::call_input_2::<KeyedLoadWithVectorDescriptor, 1>(
        function,
        get_copy_1_3::<Input, Input, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureKeyedLoadIC::call_2::<TaggedTaggedIndex, KeyedLoadWithVectorDescriptor, 2>(
        function,
        *get_copy_2_tuple::<Input, Input, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureKeyedLoadIC::call_handle_2::<FeedbackVector, KeyedLoadWithVectorDescriptor, 3>(
        function,
        *get_copy_3_2::<Input, Input, TaggedTaggedIndex, Handle<FeedbackVector>>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_input_5_3(
    tpl: *const TupleInputTaggedIndexTagged_2,
    function: *mut MoveArgumentsForBuiltinClosureDefineKeyedOwnIC,
    p3: integer_sequence_5<usize>,
) {
    MoveArgumentsForBuiltinClosureDefineKeyedOwnIC::call::<0>(
        function,
        get_copy_0_7::<Input, Input, Input, Input, TaggedTaggedIndex>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureDefineKeyedOwnIC::call::<1>(
        function,
        get_copy_1_8::<Input, Input, Input, Input, TaggedTaggedIndex>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureDefineKeyedOwnIC::call::<2>(
        function,
        get_copy_tuple::<Input, Input, Input, Input, TaggedTaggedIndex, Input, 2, 32>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureDefineKeyedOwnIC::call::<3>(
        function,
        get_copy_tuple::<Input, Input, Input, Input, TaggedTaggedIndex, Input, 3, 48>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureDefineKeyedOwnIC::call_tagged_index(
        function,
        *get_copy_tuple::<Input, Input, Input, Input, TaggedTaggedIndex, TaggedTaggedIndex, 4, 64>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_input_4_4(
    tpl: *const tuple_4<Input, Input, Input, Input>,
    function: *mut MoveArgumentsForBuiltinClosureStringFastLocaleCompare,
    p3: integer_sequence_4<usize>,
) {
    MoveArgumentsForBuiltinClosureStringFastLocaleCompare::call_input::<StringFastLocaleCompareDescriptor, 0>(
        function,
        get_copy_0_3::<Input, Input, Input, Input>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureStringFastLocaleCompare::call_input::<StringFastLocaleCompareDescriptor, 1>(
        function,
        get_copy_1_3::<Input, Input, Input, Input>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureStringFastLocaleCompare::call_input::<StringFastLocaleCompareDescriptor, 2>(
        function,
        get_copy_2_tuple::<Input, Input, Input, Input>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltinClosureStringFastLocaleCompare::call_input::<StringFastLocaleCompareDescriptor, 3>(
        function,
        get_copy_3_2::<Input, Input, Input, Input>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_input_3_2(
    tpl: *const tuple<Input, Input, Input>,
    function: *mut MoveArgumentsForBuiltinClosure_2<{ builtin::StringIndexOf }, Input, Input, Input>,
    p3: integer_sequence<usize>,
) {
    MoveArgumentsForBuiltinClosure_2::<{ builtin::StringIndexOf }, Input, Input, Input>::call::<
        StringIndexOfDescriptor,
        0,
    >(function, get_copy_0_tuple::<Input, Input, Input>(tpl), rt::zeroed!(integral_constant<usize>));
    MoveArgumentsForBuiltinClosure_2::<{ builtin::StringIndexOf }, Input, Input, Input>::call::<
        StringIndexOfDescriptor,
        1,
    >(function, get_copy_1_tuple::<Input, Input, Input>(tpl), rt::zeroed!(integral_constant<usize>));
    MoveArgumentsForBuiltinClosure_2::<{ builtin::StringIndexOf }, Input, Input, Input>::call::<
        StringIndexOfDescriptor,
        2,
    >(function, get_copy_2_2::<Input, Input, Input>(tpl), rt::zeroed!(integral_constant<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_input_2_2(
    tpl: *const TupleInputInput,
    function: *mut MoveArgumentsForBuiltinClosure_2<{ builtin::CallWithArrayLike }, Input, Input, Input>,
    p3: integer_sequence_2<usize>,
) {
    MoveArgumentsForBuiltinClosure_2::<{ builtin::CallWithArrayLike }, Input, Input, Input>::call_input::<
        CallWithArrayLikeDescriptor,
        0,
    >(function, get_copy_input_input_input_tuple(tpl), rt::zeroed!(integral_constant<usize>));
    MoveArgumentsForBuiltinClosure_2::<{ builtin::CallWithArrayLike }, Input, Input, Input>::call_input::<
        CallWithArrayLikeDescriptor,
        1,
    >(function, get_copy_input_input_input_tuple_2(tpl), rt::zeroed!(integral_constant<usize>));
}

/// Get the first N elements from a tuple.
#[inline]
pub unsafe fn tuple_head(tpl: *mut TupleInputI32) -> tuple<Input, i32, Input> {
    template_utils::tuple_slice_impl_3::<
        Input,
        i32,
        Input,
        transform_view<CallWithSpreadArgsNoSpreadClosure>,
        Input,
        i32,
        0,
        1,
        2,
    >(tpl, rt::zeroed!(integer_sequence<usize>))
}

/// Drop the first N elements from a tuple.
#[inline]
pub unsafe fn tuple_drop_i32(
    tpl: *mut TupleI32IotaView<transform_view<CallWithSpreadArgsNoSpreadClosure>>,
) -> TupleI32IotaView<transform_view<CallWithSpreadArgsNoSpreadClosure>> {
    tuple_slice_impl_0_0::<
        TupleI32IotaView<transform_view<CallWithSpreadArgsNoSpreadClosure>>,
        transform_view<CallWithSpreadArgsNoSpreadClosure>,
    >(tpl, rt::zeroed!(integer_sequence_1))
}

#[inline]
pub unsafe fn tuple_drop_bool(tpl: *mut TupleBoolObjectWord32) -> TupleObjectWord32V {
    template_utils::tuple_slice_impl_3::<bool, V<Object>, V<Word32>, V<Word32>, V<Object>, V<Word32>, 1, 2, 3>(
        tpl,
        rt::zeroed!(integer_sequence<usize>),
    )
}

#[inline]
pub unsafe fn tuple_drop_input_move(tpl: *mut TupleInputMoveInputInput) -> TupleInputTaggedIndexTaggedI32 {
    tuple_slice_impl_1_7(tpl, rt::zeroed!(integer_sequence_7<usize>))
}

#[inline]
pub unsafe fn tuple_drop_input_tuple(
    tpl: *mut TupleInputI32,
) -> TupleI32IotaView<transform_view<CallWithSpreadArgsNoSpreadClosure>> {
    tuple_slice_impl_3(tpl, rt::zeroed!(integer_sequence_1))
}

/// Calls `function(v, i)` for each `v` in the tuple, with index `i`. The index
/// `i` is passed as an std::integral_constant<size_t>, rather than a raw size_t,
/// to allow it to be used
#[inline]
pub unsafe fn tuple_for_each_with_index_register(
    tpl: *mut TupleRegisterFeedbackVector,
    function: *mut MoveArgumentsForBuiltinClosureLoadICRegister,
) {
    tuple_for_each_with_index_impl_register_4(tpl, function, rt::zeroed!(integer_sequence_4<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_register_2(
    tpl: *mut TupleRegister,
    function: *mut MoveArgumentsForBuiltinClosure_4<{ builtin::ToNumber }, Handle<NativeContext>, *mut Register>,
) {
    tuple_for_each_with_index_impl_register_0(tpl, function, rt::zeroed!(integer_sequence_1));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_input(
    tpl: *mut tuple<Input, i32, Input>,
    function: *mut MoveArgumentsForBuiltinClosureCallWithSpread,
) {
    tuple_for_each_with_index_impl_input_3(tpl, function, rt::zeroed!(integer_sequence<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_input_2(
    tpl: *mut TupleInputName,
    function: *mut MoveArgumentsForBuiltinClosureLoadICInput,
) {
    tuple_for_each_with_index_impl_input_4(tpl, function, rt::zeroed!(integer_sequence_4<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_input_3(
    tpl: *mut TupleInputSmi,
    function: *mut MoveArgumentsForBuiltinClosure_4<{ builtin::CheckMaglevType }, Input, TaggedSmi>,
) {
    tuple_for_each_with_index_impl_input_2(tpl, function, rt::zeroed!(integer_sequence_2<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_input_4(
    tpl: *mut TupleInputTaggedIndexTaggedIndex,
    function: *mut MoveArgumentsForBuiltinClosureGetIteratorWithFeedback,
) {
    tuple_for_each_with_index_impl_input_4_2(tpl, function, rt::zeroed!(integer_sequence_4<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_input_5(
    tpl: *mut tuple_4<Input, Input, Input, Input>,
    function: *mut MoveArgumentsForBuiltinClosureStringFastLocaleCompare,
) {
    tuple_for_each_with_index_impl_input_4_4(tpl, function, rt::zeroed!(integer_sequence_4<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_input_6(
    tpl: *mut tuple<Input, Input, Input>,
    function: *mut MoveArgumentsForBuiltinClosure_2<{ builtin::StringIndexOf }, Input, Input, Input>,
) {
    tuple_for_each_with_index_impl_input_3_2(tpl, function, rt::zeroed!(integer_sequence<usize>));
}

/// Find SearchT in Ts. SearchT must be present at most once in Ts, and returns
/// sizeof...(Ts) if not found.
pub const INDEX_OF_TYPE_V: usize = 1;

pub const INDEX_OF_TYPE_V_2: usize = 0;

pub const INDEX_OF_TYPE_V_3: usize = 2;

pub const INDEX_OF_TYPE_V_BUILTIN_CONTINUATION_FRAME_DATA: usize = 3;
