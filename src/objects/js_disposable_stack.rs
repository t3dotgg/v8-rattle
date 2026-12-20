// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-disposable-stack-inl.h, src/objects/js-disposable-stack.cc, src/objects/js-disposable-stack.h

use crate::include::v8_maybe::{Maybe, kNullMaybe, v8_Just_T_148_b0ff5, v8_Nothing_135_9b137};
use crate::include::v8_source_location::SourceLocation;
use crate::src::base::bit_field::{
    BitField_DisposableStackState_0_1, BitField_bool_1_1, BitField_bool_2_1, BitField_bool_3_1, BitField_i32_4_27,
    DisposeHintBit, base_kShift_148a0, base_kShift_185f4, base_kShift_26d4c, base_kShift_41d33, base_kShift_e82a8,
};
use crate::src::base::vector::{base_VectorOf_T_256_260ef, base_Vector_d161b};
use crate::src::common::message_template::message_template;
use crate::src::debug::debug::SuppressDebug;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::{Factory, Factory_JSFunctionBuilder};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::bit_field_group::BitFieldGroup;
use crate::src::objects::casting::{Cast_Smi_Object_Tagged, internal_Cast_T_SourceLocation_520_cef79};
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase_FixedArray_Object};
use crate::src::objects::heap_object::IsJSReceiver;
use crate::src::objects::hole::UninitializedHole;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::objects::{IsCallable, Object, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::oddball::{True, Undefined};
use crate::src::objects::oddball_predicates::{IsNullOrUndefined, IsTrue, IsUndefined, IsUninitializedHole};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, Tagged_Union_Object_Hole, internal_Tagged_c3d49};
use crate::src::objects::tagged_field::{SmiBitFieldMember, TaggedMember_FixedArray, TaggedMember_Union_Object_Hole};
use crate::src::objects::union::JSAny;
use crate::src::roots::roots::ReadOnlyRoots;

impl JSDisposableStackBase {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn stack(this: *const Self) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
        (*this).stack_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_stack(
        this: *mut Self,
        value: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_FixedArray::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).stack_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn status(this: *const Self) -> JSDisposableStackBase_Status {
        (*this).status_.internal_load_const_7d950()
    }

    #[inline]
    pub unsafe fn set_status(this: *mut Self, value: JSDisposableStackBase_Status) {
        SmiBitFieldMember::<JSDisposableStackBase_Status>::store_Status(&raw mut (*this).status_, value);
    }

    #[inline]
    pub unsafe fn error(this: *const Self) -> Tagged_Union_Object_Hole { (*this).error_.internal_load_const_8b84d() }

    #[inline]
    pub unsafe fn set_error(this: *mut Self, value: Tagged_Union_Object_Hole, mode: WriteBarrierMode) {
        TaggedMember_Union_Object_Hole::internal_store_HeapObject_ptr_T_WriteBarrierMode_98433(
            &raw mut (*this).error_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn error_message(this: *const Self) -> Tagged_Union_Object_Hole {
        (*this).error_message_.internal_load_const_8b84d()
    }

    #[inline]
    pub unsafe fn set_error_message(this: *mut Self, value: Tagged_Union_Object_Hole, mode: WriteBarrierMode) {
        TaggedMember_Union_Object_Hole::internal_store_HeapObject_ptr_T_WriteBarrierMode_98433(
            &raw mut (*this).error_message_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_state(this: *mut Self, value: DisposableStackState) {
        Self::set_status(this, Self::status(this).base.with_182b(value));
    }

    #[inline]
    pub unsafe fn state(this: *const Self) -> DisposableStackState {
        Self::status(this).base.internal_get_const_64_83e79::<0, 1, { BitField_DisposableStackState_0_1::base_kMask_4a742 }, { base_kShift_185f4 }>()
    }

    #[inline]
    pub unsafe fn needs_await(this: *const Self) -> bool {
        Self::status(this).base.internal_get_const_64_fa84f::<1, { BitField_bool_1_1::base_kMask_abb4b }>()
    }

    #[inline]
    pub unsafe fn set_needs_await(this: *mut Self, value: bool) {
        Self::set_status(
            this,
            Self::status(this)
                .base
                .internal_with_bool_const_70_184b3::<1, { BitField_bool_1_1::base_kMask_abb4b }, { base_kShift_41d33 }>(
                    value,
                ),
        );
    }

    #[inline]
    pub unsafe fn has_awaited(this: *const Self) -> bool {
        Self::status(this).base.internal_get_const_64_fa84f::<2, { BitField_bool_2_1::base_kMask_79836 }>()
    }

    #[inline]
    pub unsafe fn set_has_awaited(this: *mut Self, value: bool) {
        Self::set_status(
            this,
            Self::status(this)
                .base
                .internal_with_bool_const_70_184b3::<2, { BitField_bool_2_1::base_kMask_79836 }, { base_kShift_e82a8 }>(
                    value,
                ),
        );
    }

    #[inline]
    pub unsafe fn set_suppressed_error_created(this: *mut Self, value: bool) {
        Self::set_status(
            this,
            Self::status(this)
                .base
                .internal_with_bool_const_70_184b3::<3, { BitField_bool_3_1::base_kMask_5ca20 }, { base_kShift_26d4c }>(
                    value,
                ),
        );
    }

    #[inline]
    pub unsafe fn suppressed_error_created(this: *const Self) -> bool {
        Self::status(this).base.internal_get_const_64_fa84f::<3, { BitField_bool_3_1::base_kMask_5ca20 }>()
    }

    #[inline]
    pub unsafe fn length(this: *const Self) -> i32 {
        Self::status(this)
            .base
            .internal_get_const_64_83e79::<4, 27, { BitField_i32_4_27::base_kMask_f6d81 }, { base_kShift_148a0 }>()
    }

    #[inline]
    pub unsafe fn set_length(this: *mut Self, value: i32) {
        Self::set_status(this, Self::status(this).base.with_BitField_i32_4_27(value));
    }

    #[inline]
    pub unsafe fn Add(
        isolate: *mut Isolate,
        disposable_stack: DirectHandle<Self>,
        value: DirectHandle<Object>,
        method: DirectHandle<Object>,
        type_: DisposeMethodCallType,
        hint: DisposeMethodHint,
    ) {
        let int_length = Self::length(disposable_stack.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let mut length = int_length as u32;
        let stack_type = (BitField_DisposableStackState_0_1::base_encode_T_645d9::<{ base_kShift_185f4 }>(type_)
            | DisposeHintBit::base_encode_T_645d9::<{ base_kShift_41d33 }>(hint)) as i32;
        let stack_type_handle = DirectHandle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(stack_type), isolate);
        let mut array = Handle::<FixedArray>::internal_new_T_Isolate_ptr_8d6f3(
            Self::stack(disposable_stack.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        array = FixedArray::SetAndGrow_Handle_DirectHandle_Object(isolate, array, length, value);
        length = length.wrapping_add(1);
        array = FixedArray::SetAndGrow_Handle_DirectHandle_Object(isolate, array, length, method);
        length = length.wrapping_add(1);
        array = FixedArray::SetAndGrow_Handle_DirectHandle_Object(
            isolate,
            array,
            length,
            DirectHandle::<Object>::new_T_669::<Smi>(stack_type_handle),
        );
        length = length.wrapping_add(1);
        Self::set_length(disposable_stack.op_arrow().internal_op_arrow_const_e867b().op_arrow(), length as i32);
        Self::set_stack(
            disposable_stack.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            array.internal_op_deref_const_a21ff(),
            UPDATE_WRITE_BARRIER,
        );
    }

    /// part of
    /// https://arai-a.github.io/ecma262-compare/?pr=3000&id=sec-createdisposableresource
    #[inline]
    pub unsafe fn CheckValueAndGetDisposeMethod(
        isolate: *mut Isolate,
        value: DirectHandle<JSAny>,
        hint: DisposeMethodHint,
    ) -> MaybeDirectHandle<Object> {
        let mut method = DirectHandle::<Object>::new();
        if hint == dispose_method_hint::kSyncDispose {
            // 1. If method is not present, then
            //   a. If V is either null or undefined, then
            //    i. Set V to undefined.
            //    ii. Set method to undefined.
            // We has already returned from the caller if V is null or undefined, when
            // hint is `kSyncDispose`.
            //   b. Else,
            //    i. If V is not an Object, throw a TypeError exception.
            if !IsJSReceiver(value.internal_op_deref_const_8c205().base) {
                let isolate_2 = isolate;
                Isolate::Throw(
                    isolate_2,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError(Isolate::factory(isolate_2), message_template::kExpectAnObjectWithUsing)
                            .internal_op_deref_const_a21ff()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
            }
            //   ii. Set method to ? GetDisposeMethod(V, hint).
            if !Object::GetProperty_Isolate_ptr(
                isolate,
                value,
                DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
                    FactoryBase::<Factory>::internal_dispose_symbol_1d9dd(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
            )
            .internal_To_T_const_85_50569(&raw mut method)
            {
                return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
            }
            //   (GetMethod)3. If IsCallable(func) is false, throw a TypeError
            //   exception.
            if !IsCallable(method.internal_op_deref_const_1a7e3()) {
                let isolate_3 = isolate;
                Isolate::Throw(
                    isolate_3,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<Symbol>(
                            Isolate::factory(isolate_3),
                            message_template::kNotCallable,
                            FactoryBase::<Factory>::internal_dispose_symbol_1d9dd(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>
                            ),
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
            }
            //   iii. If method is undefined, throw a TypeError exception.
            //   It is already checked in step ii.
        } else if hint == dispose_method_hint::kAsyncDispose {
            // 1. If method is not present, then
            //   a. If V is either null or undefined, then
            //    i. Set V to undefined.
            //    ii. Set method to undefined.
            if IsNullOrUndefined(value.internal_op_deref_const_8c205().base) {
                return MaybeDirectHandle::<Object>::new_T_263::<Undefined>(
                    FactoryBase::<Factory>::internal_undefined_value_cd139(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            }
            //   b. Else,
            //    i. If V is not an Object, throw a TypeError exception.
            if !IsJSReceiver(value.internal_op_deref_const_8c205().base) {
                let isolate_4 = isolate;
                Isolate::Throw(
                    isolate_4,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError(Isolate::factory(isolate_4), message_template::kExpectAnObjectWithUsing)
                            .internal_op_deref_const_a21ff()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
            }
            // https://tc39.es/proposal-explicit-resource-management/#sec-getdisposemethod
            // 1. If hint is async-dispose, then
            //   a. Let method be ? GetMethod(V, @@asyncDispose).
            if !Object::GetProperty_Isolate_ptr(
                isolate,
                value,
                DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
                    FactoryBase::<Factory>::internal_async_dispose_symbol_1c5c8(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
            )
            .internal_To_T_const_85_50569(&raw mut method)
            {
                return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
            }
            //   b. If method is undefined, then
            if IsNullOrUndefined(method.internal_op_deref_const_1a7e3()) {
                //    i. Set method to ? GetMethod(V, @@dispose).
                if !Object::GetProperty_Isolate_ptr(
                    isolate,
                    value,
                    DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
                        FactoryBase::<Factory>::internal_dispose_symbol_1d9dd(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>
                        ),
                    ),
                )
                .internal_To_T_const_85_50569(&raw mut method)
                {
                    return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
                }
                //   (GetMethod)3. If IsCallable(func) is false, throw a TypeError
                //   exception.
                if !IsCallable(method.internal_op_deref_const_1a7e3()) {
                    let isolate_5 = isolate;
                    Isolate::Throw(
                        isolate_5,
                        Tagged_Object::new_TaggedImpl_1_usize(
                            Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<Symbol>(
                                Isolate::factory(isolate_5),
                                message_template::kNotCallable,
                                FactoryBase::<Factory>::internal_dispose_symbol_1d9dd(
                                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                                ),
                            )
                            .internal_op_deref_const_a21ff()
                            .base
                            .base,
                        ),
                        std::ptr::null_mut::<MessageLocation>(),
                        false,
                    );
                    return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
                }
                //    ii. If method is not undefined, then
                if !IsUndefined(method.internal_op_deref_const_1a7e3()) {
                    //      1. Let closure be a new Abstract Closure with no parameters that
                    //      captures method and performs the following steps when called:
                    //        a. Let O be the this value.
                    //        b. Let promiseCapability be ! NewPromiseCapability(%Promise%).
                    //        c. Let result be Completion(Call(method, O)).
                    //        d. IfAbruptRejectPromise(result, promiseCapability).
                    //        e. Perform ? Call(promiseCapability.[[Resolve]], undefined, «
                    //        undefined »).
                    //        f. Return promiseCapability.[[Promise]].
                    //      2. NOTE: This function is not observable to user code. It is
                    //      used to ensure that a Promise returned from a synchronous
                    //      @@dispose method will not be awaited and that any exception
                    //      thrown will not be thrown synchronously.
                    //      3. Return CreateBuiltinFunction(closure, 0, "", « »).

                    // (TODO:rezvan): Add `kAsyncFromSyncDispose` to the `DisposeMethodHint`
                    // enum and remove the following allocation of adapter closure.
                    let async_dispose_from_sync_dispose_context = Factory::NewBuiltinContext(
                        Isolate::factory(isolate),
                        DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context(isolate)),
                        js_disposable_stack_base_async_dispose_from_sync_dispose_context_slots::kLength,
                    );
                    Context::SetNoCell(
                        async_dispose_from_sync_dispose_context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        js_disposable_stack_base_async_dispose_from_sync_dispose_context_slots::kMethod,
                        method.internal_op_deref_const_1a7e3(),
                        UPDATE_WRITE_BARRIER,
                    );
                    {
                        rt::local!(t_1, Factory_JSFunctionBuilder);
                        Factory_JSFunctionBuilder::ctor(
                            t_1,
                            isolate,
                            DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(
                                Factory::async_dispose_from_sync_dispose_shared_fun(Isolate::factory(isolate)),
                            ),
                            async_dispose_from_sync_dispose_context,
                        );
                        method = DirectHandle::<Object>::internal_new_T_674_84c5b::<JSFunction>(
                            Factory_JSFunctionBuilder::Build(t_1),
                        );
                    }
                }
            }
            //   (GetMethod)3. If IsCallable(func) is false, throw a TypeError
            //   exception.
            if !IsCallable(method.internal_op_deref_const_1a7e3()) {
                let isolate_6 = isolate;
                Isolate::Throw(
                    isolate_6,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<Symbol>(
                            Isolate::factory(isolate_6),
                            message_template::kNotCallable,
                            FactoryBase::<Factory>::internal_async_dispose_symbol_1c5c8(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>
                            ),
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
            }
        }
        MaybeDirectHandle::<Object>::new_T_259::<Object>(method)
    }

    #[inline]
    pub unsafe fn HandleErrorInDisposal(
        isolate: *mut Isolate,
        disposable_stack: DirectHandle<Self>,
        current_error: DirectHandle<Object>,
        current_error_message: DirectHandle<Object>,
    ) {
        let mut maybe_error = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            Self::error(disposable_stack.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
            isolate,
        );
        //   i. If completion is a throw completion, then
        if !IsUninitializedHole(maybe_error.internal_op_deref_const_1a7e3()) {
            //    1. Set result to result.[[Value]].
            //    2. Let suppressed be completion.[[Value]].
            //    3. Let error be a newly created SuppressedError object.
            //    4. Perform CreateNonEnumerableDataPropertyOrThrow(error, "error",
            //    result).
            //    5. Perform CreateNonEnumerableDataPropertyOrThrow(error,
            //    "suppressed", suppressed).
            //    6. Set completion to ThrowCompletion(error).
            maybe_error = DirectHandle::<Object>::new_T_669::<JSObject>(Factory::NewSuppressedErrorAtDisposal(
                Isolate::factory(isolate),
                isolate,
                current_error,
                maybe_error,
            ));
            Self::set_suppressed_error_created(
                disposable_stack.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                true,
            );
        } else {
            //   ii. Else,
            //    1. Set completion to result.
            maybe_error = current_error;
        }
        Self::set_error(
            disposable_stack.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Union_Object_Hole::internal_new_Object_Tagged_Object_674_f1b41(
                maybe_error.internal_op_deref_const_1a7e3(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_error_message(
            disposable_stack.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Union_Object_Hole::internal_new_Object_Tagged_Object_674_f1b41(
                current_error_message.internal_op_deref_const_1a7e3(),
            ),
            UPDATE_WRITE_BARRIER,
        );
    }

    /// https://arai-a.github.io/ecma262-compare/?pr=3000&id=sec-disposeresources
    pub unsafe fn DisposeResources(
        isolate: *mut Isolate,
        disposable_stack: DirectHandle<Self>,
        resources_type: DisposableStackResourcesType,
    ) -> MaybeDirectHandle<Object> {
        let stack = DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(
            Self::stack(disposable_stack.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        // 1. Let needsAwait be false.
        // 2. Let hasAwaited be false.
        // `false` is assigned to both in the initialization of the DisposableStack.

        let mut length = Self::length(disposable_stack.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let mut result = MaybeDirectHandle::<Object>::new();
        // 3. For each element resource of
        // disposeCapability.[[DisposableResourceStack]], in reverse list order, do
        while length > 0 {
            //  a. Let value be resource.[[ResourceValue]].
            //  b. Let hint be resource.[[Hint]].
            //  c. Let method be resource.[[DisposeMethod]].
            length = length.wrapping_sub(1);
            let stack_type = TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                stack.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                length as u32,
            );
            length = length.wrapping_sub(1);
            let tagged_method = TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                stack.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                length as u32,
            );
            let method = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(tagged_method, isolate);
            length = length.wrapping_sub(1);
            let tagged_value = TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                stack.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                length as u32,
            );
            let value = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(tagged_value, isolate);
            let mut args: [DirectHandle<Object>; 1] = [value];
            let stack_type_case = Cast_Smi_Object_Tagged(stack_type, SourceLocation::CurrentIfDebug()).value();
            let call_type = BitField_DisposableStackState_0_1::base_decode_u32_94e85::<
                { BitField_DisposableStackState_0_1::base_kMask_a3ce0 },
                { base_kShift_185f4 },
            >(stack_type_case as u32);
            let hint = DisposeHintBit::base_decode_u32_94e85::<
                { DisposeHintBit::base_kMask_2b825 },
                { base_kShift_41d33 },
            >(stack_type_case as u32);
            //  d. If hint is sync-dispose and needsAwait is true and hasAwaited is
            //  false, then
            //    i. Perform ! Await(undefined).
            //    ii. Set needsAwait to false.

            if hint == dispose_method_hint::kSyncDispose
                && Self::needs_await(disposable_stack.op_arrow().internal_op_arrow_const_e867b().op_arrow()) == true
                && Self::has_awaited(disposable_stack.op_arrow().internal_op_arrow_const_e867b().op_arrow()) == false
            {
                //  i. Perform ! Await(undefined).
                //  ii. Set needsAwait to false.
                Self::set_needs_await(disposable_stack.op_arrow().internal_op_arrow_const_e867b().op_arrow(), false);
                return MaybeDirectHandle::<Object>::new_T_267::<JSReceiver>(
                    Self::ResolveAPromiseWithValueAndReturnIt(
                        isolate,
                        DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                            FactoryBase::<Factory>::internal_undefined_value_cd139(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>
                            ),
                        ),
                    ),
                );
            }
            //  e. If method is not undefined, then
            if !IsUndefined(method.internal_op_deref_const_1a7e3()) {
                //    i. Let result be Completion(Call(method, value)).

                if call_type == dispose_method_call_type::kValueIsReceiver {
                    result = MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(Execution::Call(
                        isolate,
                        method,
                        value,
                        base_Vector_d161b::<DirectHandle<Object>>::new(),
                    ));
                } else if call_type == dispose_method_call_type::kValueIsArgument {
                    result = MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(Execution::Call(
                        isolate,
                        method,
                        DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                            FactoryBase::<Factory>::internal_undefined_value_cd139(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>
                            ),
                        ),
                        base_VectorOf_T_256_260ef::<DirectHandle<Object>, 1>(&raw mut args)
                            .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
                    ));
                }
                let mut result_handle = DirectHandle::<Object>::new();
                //    ii. If result is a normal completion and hint is async-dispose, then
                //      1. Set result to Completion(Await(result.[[Value]])).
                //      2. Set hasAwaited to true.
                if result.internal_ToHandle_T_const_282_87837(&raw mut result_handle) {
                    if hint == dispose_method_hint::kAsyncDispose {
                        Self::set_length(
                            disposable_stack.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                            length,
                        );
                        Self::set_has_awaited(
                            disposable_stack.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                            true,
                        );
                        let resolved_promise = Self::ResolveAPromiseWithValueAndReturnIt(isolate, result_handle);
                        if resolved_promise.is_null() {
                            //    iii. If result is a throw completion, then
                            //      1. If completion is a throw completion, then
                            //        a. Set result to result.[[Value]].
                            //        b. Let suppressed be completion.[[Value]].
                            //        c. Let error be a newly created SuppressedError object.
                            //        d. Perform CreateNonEnumerableDataPropertyOrThrow(error,
                            //        "error", result).
                            //        e. Perform CreateNonEnumerableDataPropertyOrThrow(error,
                            //         "suppressed", suppressed).
                            //        f. Set completion to ThrowCompletion(error).
                            //      2. Else,
                            //        a. Set completion to result.
                            let current_error = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                                Isolate::exception(isolate),
                                isolate,
                            );
                            let current_error_message = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                                Isolate::pending_message(isolate),
                                isolate,
                            );
                            if !Isolate::is_catchable_by_javascript(
                                isolate,
                                current_error.internal_op_deref_const_1a7e3(),
                            ) {
                                return MaybeDirectHandle::<Object>::new();
                            }
                            Isolate::clear_internal_exception(isolate);
                            Isolate::clear_pending_message(isolate);
                            Self::HandleErrorInDisposal(
                                isolate,
                                disposable_stack,
                                current_error,
                                current_error_message,
                            );
                        } else {
                            return MaybeDirectHandle::<Object>::new_T_267::<JSReceiver>(resolved_promise);
                        }
                    }
                } else {
                    let current_error =
                        DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(Isolate::exception(isolate), isolate);
                    let current_error_message = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                        Isolate::pending_message(isolate),
                        isolate,
                    );
                    if !Isolate::is_catchable_by_javascript(isolate, current_error.internal_op_deref_const_1a7e3()) {
                        return MaybeDirectHandle::<Object>::new();
                    }
                    Isolate::clear_internal_exception(isolate);
                    Isolate::clear_pending_message(isolate);
                    Self::HandleErrorInDisposal(isolate, disposable_stack, current_error, current_error_message);
                }
            } else {
                //  Else,
                //    i. Assert: hint is async-dispose.
                //    ii. Set needsAwait to true.
                //    iii. NOTE: This can only indicate a case where either null or
                //    undefined was the initialized value of an await using declaration.
                Self::set_length(disposable_stack.op_arrow().internal_op_arrow_const_e867b().op_arrow(), length);
                Self::set_needs_await(disposable_stack.op_arrow().internal_op_arrow_const_e867b().op_arrow(), true);
            }
        }
        // 4. If needsAwait is true and hasAwaited is false, then
        //   a. Perform ! Await(undefined).
        if Self::needs_await(disposable_stack.op_arrow().internal_op_arrow_const_e867b().op_arrow()) == true
            && Self::has_awaited(disposable_stack.op_arrow().internal_op_arrow_const_e867b().op_arrow()) == false
        {
            Self::set_length(disposable_stack.op_arrow().internal_op_arrow_const_e867b().op_arrow(), length);
            Self::set_has_awaited(disposable_stack.op_arrow().internal_op_arrow_const_e867b().op_arrow(), true);
            return MaybeDirectHandle::<Object>::new_T_267::<JSReceiver>(Self::ResolveAPromiseWithValueAndReturnIt(
                isolate,
                DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                    FactoryBase::<Factory>::internal_undefined_value_cd139(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
            ));
        }
        // 5. NOTE: After disposeCapability has been disposed, it will never be used
        // again. The contents of disposeCapability.[[DisposableResourceStack]] can be
        // discarded in implementations, such as by garbage collection, at this point.
        // 6. Set disposeCapability.[[DisposableResourceStack]] to a new empty List.
        Self::set_stack(
            disposable_stack.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            internal_Tagged_c3d49::<FixedArray, Tagged_HeapObject>::internal_new_T_768_ad19d::<FixedArray>(
                ReadOnlyRoots::new_Isolate_ptr(isolate).empty_fixed_array(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_length(disposable_stack.op_arrow().internal_op_arrow_const_e867b().op_arrow(), 0);
        let existing_error_handle = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
            Self::error(disposable_stack.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
            isolate,
        );
        let existing_error_message_handle = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            Self::error_message(disposable_stack.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
            isolate,
        );
        Self::set_error(
            disposable_stack.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Union_Object_Hole::internal_new_T_674_97d97::<UninitializedHole>(
                FactoryBase::<Factory>::internal_uninitialized_value_c9595(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )
                .internal_op_deref_const_a21ff(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_error_message(
            disposable_stack.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Union_Object_Hole::internal_new_T_674_97d97::<UninitializedHole>(
                FactoryBase::<Factory>::internal_uninitialized_value_c9595(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )
                .internal_op_deref_const_a21ff(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        // 7. Return ? completion.
        if !IsUninitializedHole(existing_error_handle.internal_op_deref_const_2e33d()) {
            if Self::suppressed_error_created(disposable_stack.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                == true
            {
                // Created SuppressedError is intentionally suppressed here for debug.
                let _while_processing = rt::scoped(SuppressDebug::new(Isolate::debug(isolate)));
                Isolate::Throw(
                    isolate,
                    existing_error_handle.internal_op_deref_const_2e33d(),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
            } else {
                Isolate::ReThrow_Tagged_Object(
                    isolate,
                    existing_error_handle.internal_op_deref_const_2e33d(),
                    existing_error_message_handle.internal_op_deref_const_1a7e3(),
                );
            }
            return MaybeDirectHandle::<Object>::new();
        }
        MaybeDirectHandle::<Object>::new_T_263::<True>(FactoryBase::<Factory>::internal_true_value_175bd(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ))
    }

    pub unsafe fn ResolveAPromiseWithValueAndReturnIt(
        isolate: *mut Isolate,
        value: DirectHandle<Object>,
    ) -> MaybeDirectHandle<JSReceiver> {
        let promise_function = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::promise_function(isolate));
        let mut args: [DirectHandle<Object>; 1] = [value];
        let mut result = DirectHandle::<Object>::new();
        if !Execution::CallBuiltin(
            isolate,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::promise_resolve(isolate)),
            DirectHandle::<Object>::new_T_669::<JSFunction>(promise_function),
            base_VectorOf_T_256_260ef::<DirectHandle<Object>, 1>(&raw mut args)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        )
        .internal_To_T_const_85_50569(&raw mut result)
        {
            return MaybeDirectHandle::<JSReceiver>::new_NullMaybeType(kNullMaybe);
        }
        MaybeDirectHandle::<JSReceiver>::new_T_259::<JSReceiver>(internal_Cast_T_SourceLocation_520_cef79::<
            Object,
            JSReceiver,
        >(result, SourceLocation::CurrentIfDebug()))
    }
}

impl JSAsyncDisposableStack {
    pub unsafe fn NextDisposeAsyncIteration(
        isolate: *mut Isolate,
        async_disposable_stack: DirectHandle<JSDisposableStackBase>,
        outer_promise: DirectHandle<JSPromise>,
    ) -> Maybe<bool> {
        let mut result = MaybeDirectHandle::<Object>::new();
        let mut done = false;
        loop {
            done = true;
            // 6. Let result be
            //   DisposeResources(asyncDisposableStack.[[DisposeCapability]],
            //   NormalCompletion(undefined)).
            result = JSDisposableStackBase::DisposeResources(
                isolate,
                async_disposable_stack,
                disposable_stack_resources_type::kAtLeastOneAsync,
            );
            let mut result_handle = DirectHandle::<Object>::new();
            if result.internal_ToHandle_T_const_282_87837(&raw mut result_handle) {
                if !IsTrue(result_handle.internal_op_deref_const_1a7e3()) {
                    let async_disposable_stack_context = Factory::NewBuiltinContext(
                        Isolate::factory(isolate),
                        DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context(isolate)),
                        js_disposable_stack_base_async_disposable_stack_context_slots::kLength,
                    );
                    Context::SetNoCell(
                        async_disposable_stack_context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        js_disposable_stack_base_async_disposable_stack_context_slots::kStack,
                        Tagged_Object::new_TaggedImpl_1_usize(
                            async_disposable_stack.internal_op_deref_const_6bcd5().base.base,
                        ),
                        UPDATE_WRITE_BARRIER,
                    );
                    Context::SetNoCell(
                        async_disposable_stack_context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        js_disposable_stack_base_async_disposable_stack_context_slots::kOuterPromise,
                        Tagged_Object::new_TaggedImpl_1_usize(outer_promise.internal_op_deref_const_6bcd5().base.base),
                        UPDATE_WRITE_BARRIER,
                    );
                    let on_fulfilled: DirectHandle<JSFunction> = {
                        rt::local!(t_1, Factory_JSFunctionBuilder);
                        Factory_JSFunctionBuilder::ctor(
                            t_1,
                            isolate,
                            DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(
                                Factory::async_disposable_stack_on_fulfilled_shared_fun(Isolate::factory(isolate)),
                            ),
                            async_disposable_stack_context,
                        );
                        DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Factory_JSFunctionBuilder::Build(t_1))
                    };
                    let on_rejected: DirectHandle<JSFunction> = {
                        rt::local!(t_2, Factory_JSFunctionBuilder);
                        Factory_JSFunctionBuilder::ctor(
                            t_2,
                            isolate,
                            DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(
                                Factory::async_disposable_stack_on_rejected_shared_fun(Isolate::factory(isolate)),
                            ),
                            async_disposable_stack_context,
                        );
                        DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Factory_JSFunctionBuilder::Build(t_2))
                    };
                    let mut args: [DirectHandle<Object>; 2] = [
                        DirectHandle::<Object>::new_T_669::<JSFunction>(on_fulfilled),
                        DirectHandle::<Object>::new_T_669::<JSFunction>(on_rejected),
                    ];
                    if Execution::CallBuiltin(
                        isolate,
                        DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::perform_promise_then(isolate)),
                        DirectHandle::<Object>::new_T_669::<JSPromise>(internal_Cast_T_SourceLocation_520_cef79::<
                            Object,
                            JSPromise,
                        >(
                            result_handle,
                            SourceLocation::CurrentIfDebug(),
                        )),
                        base_VectorOf_T_256_260ef::<DirectHandle<Object>, 2>(&raw mut args)
                            .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
                    )
                    .base
                    .is_null()
                    {
                        let current_error =
                            DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(Isolate::exception(isolate), isolate);
                        let current_error_message = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                            Isolate::pending_message(isolate),
                            isolate,
                        );
                        if !Isolate::is_catchable_by_javascript(isolate, current_error.internal_op_deref_const_1a7e3())
                        {
                            return v8_Nothing_135_9b137();
                        }
                        Isolate::clear_internal_exception(isolate);
                        Isolate::clear_pending_message(isolate);
                        JSDisposableStackBase::HandleErrorInDisposal(
                            isolate,
                            async_disposable_stack,
                            current_error,
                            current_error_message,
                        );
                        done = false;
                    }
                } else {
                    // 8. Perform ! Call(promiseCapability.[[Resolve]], undefined, « result
                    // »).
                    if JSPromise::Resolve(
                        outer_promise,
                        DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                            FactoryBase::<Factory>::internal_undefined_value_cd139(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>
                            ),
                        ),
                    )
                    .base
                    .is_null()
                    {
                        let current_error =
                            DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(Isolate::exception(isolate), isolate);
                        let current_error_message = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                            Isolate::pending_message(isolate),
                            isolate,
                        );
                        if !Isolate::is_catchable_by_javascript(isolate, current_error.internal_op_deref_const_1a7e3())
                        {
                            return v8_Nothing_135_9b137();
                        }
                        Isolate::clear_internal_exception(isolate);
                        Isolate::clear_pending_message(isolate);
                        JSDisposableStackBase::HandleErrorInDisposal(
                            isolate,
                            async_disposable_stack,
                            current_error,
                            current_error_message,
                        );
                        done = false;
                    }
                }
            } else {
                // 7. IfAbruptRejectPromise(result, promiseCapability).
                let exception =
                    DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(Isolate::exception(isolate), isolate);
                if !Isolate::is_catchable_by_javascript(isolate, exception.internal_op_deref_const_1a7e3()) {
                    return v8_Nothing_135_9b137();
                }
                Isolate::clear_internal_exception(isolate);
                Isolate::clear_pending_message(isolate);
                if JSPromise::Reject(outer_promise, exception, true).IsEmpty() {
                    return v8_Nothing_135_9b137();
                }
            }
            if done {
                break;
            }
        }
        v8_Just_T_148_b0ff5::<bool>(true)
    }
}

// Has to be the last include (doesn't have include guards):

/// Valid states for a DisposableStack.
/// https://arai-a.github.io/ecma262-compare/?pr=3000&id=sec-disposablestack-objects
pub type DisposableStackState = i32;
pub mod disposable_stack_state {
    pub const kDisposed: i32 = 0;
    pub const kPending: i32 = 1;
}

/// kValueIsReceiver: Call the method with no argument
/// kValueIsArgument: Pass the value as the argument to the dispose method,
/// `disposablestack.prototype.adopt` is the only method that uses
/// kValueIsArgument as DisposeMethodCallType.
pub type DisposeMethodCallType = i32;
pub mod dispose_method_call_type {
    pub const kValueIsReceiver: i32 = 0;
    pub const kValueIsArgument: i32 = 1;
}

/// Valid hints for a DisposableStack.
/// https://arai-a.github.io/ecma262-compare/?pr=3000&id=sec-disposableresource-records
pub type DisposeMethodHint = i32;
pub mod dispose_method_hint {
    pub const kSyncDispose: i32 = 0;
    pub const kAsyncDispose: i32 = 1;
}

/// Types of disposable resources in a DisposableStack.
pub type DisposableStackResourcesType = i32;
pub mod disposable_stack_resources_type {
    pub const kAllSync: i32 = 0;
    pub const kAtLeastOneAsync: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDisposableStackBase {
    pub base: JSObject,
    pub stack_: TaggedMember_FixedArray,
    pub status_: SmiBitFieldMember<JSDisposableStackBase_Status>,
    pub error_: TaggedMember_Union_Object_Hole,
    pub error_message_: TaggedMember_Union_Object_Hole,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDisposableStackBase_Status {
    pub base: BitFieldGroup<JSDisposableStackBase_Status, u32>,
}

impl JSDisposableStackBase_Status {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::new_T(p1) } }
}

pub type JSDisposableStackBase_AsyncDisposableStackContextSlots = i32;
pub mod js_disposable_stack_base_async_disposable_stack_context_slots {
    pub const kStack: i32 = 2;
    pub const kOuterPromise: i32 = 3;
    pub const kLength: i32 = 4;
}

pub type JSDisposableStackBase_AsyncDisposeFromSyncDisposeContextSlots = i32;
pub mod js_disposable_stack_base_async_dispose_from_sync_dispose_context_slots {
    pub const kMethod: i32 = 2;
    pub const kLength: i32 = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSyncDisposableStack {
    pub base: JSDisposableStackBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSAsyncDisposableStack {
    pub base: JSDisposableStackBase,
}
