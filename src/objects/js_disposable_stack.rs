// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-disposable-stack-inl.h, src/objects/js-disposable-stack.cc, src/objects/js-disposable-stack.h

use crate::include::v8_maybe::{Just_bool_148, Maybe_bool, Nothing_bool, kNullMaybe};
use crate::include::v8_source_location::SourceLocation;
use crate::src::base::bit_field::{DisposeCallTypeBit, DisposeHintBit};
use crate::src::base::vector::{
    Vector_const_DirectHandle_Object,
    base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_16f7b,
    base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_7ce69,
};
use crate::src::common::message_template::message_template;
use crate::src::debug::debug::SuppressDebug;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{
    DirectHandle_FixedArray, DirectHandle_JSAny, DirectHandle_JSDisposableStackBase, DirectHandle_JSFunction,
    DirectHandle_JSPromise, DirectHandle_Name, DirectHandle_NativeContext, DirectHandle_Object,
    DirectHandle_SharedFunctionInfo, DirectHandle_Smi, Handle_FixedArray, Handle_Object,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle_JSReceiver, MaybeDirectHandle_Object};
use crate::src::heap::factory::{Factory, Factory_JSFunctionBuilder};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::bit_field_group::BitFieldGroup_Status_u32;
use crate::src::objects::casting::{
    Cast_JSPromise_Object_DirectHandle, Cast_JSReceiver_Object_DirectHandle, Cast_Smi_Object_Tagged,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase_FixedArray_Object};
use crate::src::objects::heap_object::IsJSReceiver;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::objects::{IsCallable, Object, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::oddball_predicates::{IsNullOrUndefined, IsTrue, IsUndefined, IsUninitializedHole};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged_FixedArray, Tagged_Object, Tagged_Union_Object_Hole};
use crate::src::objects::tagged_field::{SmiBitFieldMember_Status, TaggedMember_FixedArray, TaggedMember_Union_Object_Hole};
use crate::src::roots::roots::ReadOnlyRoots;

impl JSDisposableStackBase {
    #[inline]
    pub unsafe fn stack(this: *const Self) -> Tagged_FixedArray { (*this).stack_.load() }

    #[inline]
    pub unsafe fn set_stack(this: *mut Self, value: Tagged_FixedArray, mode: WriteBarrierMode) {
        TaggedMember_FixedArray::store(&raw mut (*this).stack_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn status(this: *const Self) -> JSDisposableStackBase_Status { (*this).status_.load() }

    #[inline]
    pub unsafe fn set_status(this: *mut Self, value: JSDisposableStackBase_Status) {
        SmiBitFieldMember_Status::store(&raw mut (*this).status_, value);
    }

    #[inline]
    pub unsafe fn error(this: *const Self) -> Tagged_Union_Object_Hole { (*this).error_.load() }

    #[inline]
    pub unsafe fn set_error(this: *mut Self, value: Tagged_Union_Object_Hole, mode: WriteBarrierMode) {
        TaggedMember_Union_Object_Hole::store(&raw mut (*this).error_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn error_message(this: *const Self) -> Tagged_Union_Object_Hole { (*this).error_message_.load() }

    #[inline]
    pub unsafe fn set_error_message(this: *mut Self, value: Tagged_Union_Object_Hole, mode: WriteBarrierMode) {
        TaggedMember_Union_Object_Hole::store(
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
    pub unsafe fn state(this: *const Self) -> DisposableStackState { Self::status(this).base.get_e875() }

    #[inline]
    pub unsafe fn needs_await(this: *const Self) -> bool { Self::status(this).base.get_BitField_bool_1_1() }

    #[inline]
    pub unsafe fn set_needs_await(this: *mut Self, value: bool) {
        Self::set_status(this, Self::status(this).base.with_BitField_bool_1_1(value));
    }

    #[inline]
    pub unsafe fn has_awaited(this: *const Self) -> bool { Self::status(this).base.get_BitField_bool_2_1() }

    #[inline]
    pub unsafe fn set_has_awaited(this: *mut Self, value: bool) {
        Self::set_status(this, Self::status(this).base.with_BitField_bool_2_1(value));
    }

    #[inline]
    pub unsafe fn set_suppressed_error_created(this: *mut Self, value: bool) {
        Self::set_status(this, Self::status(this).base.with_BitField_bool_3_1(value));
    }

    #[inline]
    pub unsafe fn suppressed_error_created(this: *const Self) -> bool {
        Self::status(this).base.get_BitField_bool_3_1()
    }

    #[inline]
    pub unsafe fn length(this: *const Self) -> i32 { Self::status(this).base.get_BitField_i32_4_27() }

    #[inline]
    pub unsafe fn set_length(this: *mut Self, value: i32) {
        Self::set_status(this, Self::status(this).base.with_BitField_i32_4_27(value));
    }

    #[inline]
    pub unsafe fn Add(
        isolate: *mut Isolate,
        disposable_stack: DirectHandle_JSDisposableStackBase,
        value: DirectHandle_Object,
        method: DirectHandle_Object,
        type_: DisposeMethodCallType,
        hint: DisposeMethodHint,
    ) {
        let int_length = Self::length(disposable_stack.op_arrow().op_arrow().op_arrow());
        let mut length = int_length as u32;
        let stack_type = (DisposeCallTypeBit::encode(type_) | DisposeHintBit::encode(hint)) as i32;
        let stack_type_handle = DirectHandle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(stack_type), isolate);
        let mut array = Handle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(
            Self::stack(disposable_stack.op_arrow().op_arrow().op_arrow()),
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
            DirectHandle_Object::new_Smi_DirectHandle_Smi(stack_type_handle),
        );
        length = length.wrapping_add(1);
        Self::set_length(disposable_stack.op_arrow().op_arrow().op_arrow(), length as i32);
        Self::set_stack(disposable_stack.op_arrow().op_arrow().op_arrow(), array.op_deref(), UPDATE_WRITE_BARRIER);
    }

    // part of
    // https://arai-a.github.io/ecma262-compare/?pr=3000&id=sec-createdisposableresource
    #[inline]
    pub unsafe fn CheckValueAndGetDisposeMethod(
        isolate: *mut Isolate,
        value: DirectHandle_JSAny,
        hint: DisposeMethodHint,
    ) -> MaybeDirectHandle_Object {
        let mut method = DirectHandle_Object::new();
        if hint == dispose_method_hint::kSyncDispose {
            //   b. Else,
            //    i. If V is not an Object, throw a TypeError exception.
            if !IsJSReceiver(value.op_deref().base) {
                let isolate__ = isolate;
                Isolate::Throw(
                    isolate__,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError(Isolate::factory(isolate__), message_template::kExpectAnObjectWithUsing)
                            .op_deref()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
            }
            if !Object::GetProperty_Isolate_ptr(
                isolate,
                value,
                DirectHandle_Name::new_Symbol(FactoryBase_Factory::dispose_symbol(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory
                )),
            )
            .To_Object_DirectHandle_Object_ptr(&raw mut method)
            {
                return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
            }
            //   (GetMethod)3. If IsCallable(func) is false, throw a TypeError
            //   exception.
            if !IsCallable(method.op_deref()) {
                let isolate___2 = isolate;
                Isolate::Throw(
                    isolate___2,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_Handle_Symbol(
                            Isolate::factory(isolate___2),
                            message_template::kNotCallable,
                            FactoryBase_Factory::dispose_symbol(Isolate::factory(isolate) as *mut FactoryBase_Factory),
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
            }
        } else if hint == dispose_method_hint::kAsyncDispose {
            // 1. If method is not present, then
            //   a. If V is either null or undefined, then
            //    i. Set V to undefined.
            //    ii. Set method to undefined.
            if IsNullOrUndefined(value.op_deref().base) {
                return MaybeDirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                ));
            }
            //   b. Else,
            //    i. If V is not an Object, throw a TypeError exception.
            if !IsJSReceiver(value.op_deref().base) {
                let isolate___3 = isolate;
                Isolate::Throw(
                    isolate___3,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError(
                            Isolate::factory(isolate___3),
                            message_template::kExpectAnObjectWithUsing,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
            }
            if !Object::GetProperty_Isolate_ptr(
                isolate,
                value,
                DirectHandle_Name::new_Symbol(FactoryBase_Factory::async_dispose_symbol(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory
                )),
            )
            .To_Object_DirectHandle_Object_ptr(&raw mut method)
            {
                return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
            }
            //   b. If method is undefined, then
            if IsNullOrUndefined(method.op_deref()) {
                if !Object::GetProperty_Isolate_ptr(
                    isolate,
                    value,
                    DirectHandle_Name::new_Symbol(FactoryBase_Factory::dispose_symbol(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory
                    )),
                )
                .To_Object_DirectHandle_Object_ptr(&raw mut method)
                {
                    return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
                }
                //   (GetMethod)3. If IsCallable(func) is false, throw a TypeError
                //   exception.
                if !IsCallable(method.op_deref()) {
                    let isolate___4 = isolate;
                    Isolate::Throw(
                        isolate___4,
                        Tagged_Object::new_TaggedImpl_1_usize(
                            Factory::NewTypeError_Handle_Symbol(
                                Isolate::factory(isolate___4),
                                message_template::kNotCallable,
                                FactoryBase_Factory::dispose_symbol(
                                    Isolate::factory(isolate) as *mut FactoryBase_Factory
                                ),
                            )
                            .op_deref()
                            .base
                            .base,
                        ),
                        std::ptr::null_mut::<MessageLocation>(),
                        false,
                    );
                    return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
                }
                //    ii. If method is not undefined, then
                if !IsUndefined(method.op_deref()) {
                    // (TODO:rezvan): Add `kAsyncFromSyncDispose` to the `DisposeMethodHint`
                    // enum and remove the following allocation of adapter closure.
                    let async_dispose_from_sync_dispose_context = Factory::NewBuiltinContext(
                        Isolate::factory(isolate),
                        DirectHandle_NativeContext::new_NativeContext(Isolate::native_context(isolate)),
                        js_disposable_stack_base_async_dispose_from_sync_dispose_context_slots::kLength,
                    );
                    Context::SetNoCell(
                        async_dispose_from_sync_dispose_context.op_arrow().op_arrow().op_arrow(),
                        js_disposable_stack_base_async_dispose_from_sync_dispose_context_slots::kMethod,
                        method.op_deref(),
                        UPDATE_WRITE_BARRIER,
                    );
                    {
                        let mut t_1 = rt::room!(Factory_JSFunctionBuilder);
                        Factory_JSFunctionBuilder::ctor(
                            &raw mut t_1,
                            isolate,
                            DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(
                                Factory::async_dispose_from_sync_dispose_shared_fun(Isolate::factory(isolate)),
                            ),
                            async_dispose_from_sync_dispose_context,
                        );
                        method = DirectHandle_Object::new_JSFunction(Factory_JSFunctionBuilder::Build(&raw mut t_1));
                    }
                }
            }
            //   (GetMethod)3. If IsCallable(func) is false, throw a TypeError
            //   exception.
            if !IsCallable(method.op_deref()) {
                let isolate___5 = isolate;
                Isolate::Throw(
                    isolate___5,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_Handle_Symbol(
                            Isolate::factory(isolate___5),
                            message_template::kNotCallable,
                            FactoryBase_Factory::async_dispose_symbol(
                                Isolate::factory(isolate) as *mut FactoryBase_Factory
                            ),
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
            }
        }
        MaybeDirectHandle_Object::new_Object_DirectHandle_Object(method)
    }

    #[inline]
    pub unsafe fn HandleErrorInDisposal(
        isolate: *mut Isolate,
        disposable_stack: DirectHandle_JSDisposableStackBase,
        current_error: DirectHandle_Object,
        current_error_message: DirectHandle_Object,
    ) {
        let mut maybe_error = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            Self::error(disposable_stack.op_arrow().op_arrow().op_arrow()).base,
            isolate,
        );
        //   i. If completion is a throw completion, then
        if !IsUninitializedHole(maybe_error.op_deref()) {
            //    1. Set result to result.[[Value]].
            //    2. Let suppressed be completion.[[Value]].
            //    3. Let error be a newly created SuppressedError object.
            //    4. Perform CreateNonEnumerableDataPropertyOrThrow(error, "error",
            //    result).
            //    5. Perform CreateNonEnumerableDataPropertyOrThrow(error,
            //    "suppressed", suppressed).
            //    6. Set completion to ThrowCompletion(error).
            maybe_error = DirectHandle_Object::new_JSObject_DirectHandle_JSObject(
                Factory::NewSuppressedErrorAtDisposal(Isolate::factory(isolate), isolate, current_error, maybe_error),
            );
            Self::set_suppressed_error_created(disposable_stack.op_arrow().op_arrow().op_arrow(), true);
        } else {
            //   ii. Else,
            //    1. Set completion to result.
            maybe_error = current_error;
        }
        Self::set_error(
            disposable_stack.op_arrow().op_arrow().op_arrow(),
            Tagged_Union_Object_Hole::new_Object(maybe_error.op_deref()),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_error_message(
            disposable_stack.op_arrow().op_arrow().op_arrow(),
            Tagged_Union_Object_Hole::new_Object(current_error_message.op_deref()),
            UPDATE_WRITE_BARRIER,
        );
    }

    // https://arai-a.github.io/ecma262-compare/?pr=3000&id=sec-disposeresources
    pub unsafe fn DisposeResources(
        isolate: *mut Isolate,
        disposable_stack: DirectHandle_JSDisposableStackBase,
        resources_type: DisposableStackResourcesType,
    ) -> MaybeDirectHandle_Object {
        let stack = DirectHandle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(
            Self::stack(disposable_stack.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        let mut length = Self::length(disposable_stack.op_arrow().op_arrow().op_arrow());
        let mut result = MaybeDirectHandle_Object::new();
        // 3. For each element resource of
        // disposeCapability.[[DisposableResourceStack]], in reverse list order, do
        while length > 0 {
            //  a. Let value be resource.[[ResourceValue]].
            //  b. Let hint be resource.[[Hint]].
            //  c. Let method be resource.[[DisposeMethod]].
            length = length.wrapping_sub(1);
            let stack_type = TaggedArrayBase_FixedArray_Object::get(
                stack.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                length as u32,
            );
            length = length.wrapping_sub(1);
            let tagged_method = TaggedArrayBase_FixedArray_Object::get(
                stack.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                length as u32,
            );
            let method = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(tagged_method, isolate);
            length = length.wrapping_sub(1);
            let tagged_value = TaggedArrayBase_FixedArray_Object::get(
                stack.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                length as u32,
            );
            let value = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(tagged_value, isolate);
            let mut args: [DirectHandle_Object; 1] = [value];
            let stack_type_case: i32 = Cast_Smi_Object_Tagged(stack_type, SourceLocation::CurrentIfDebug()).value();
            let call_type = DisposeCallTypeBit::decode(stack_type_case as u32);
            let hint = DisposeHintBit::decode(stack_type_case as u32);
            if hint == dispose_method_hint::kSyncDispose
                && Self::needs_await(disposable_stack.op_arrow().op_arrow().op_arrow()) == true
                && Self::has_awaited(disposable_stack.op_arrow().op_arrow().op_arrow()) == false
            {
                //  i. Perform ! Await(undefined).
                //  ii. Set needsAwait to false.
                Self::set_needs_await(disposable_stack.op_arrow().op_arrow().op_arrow(), false);
                return MaybeDirectHandle_Object::new_JSReceiver_MaybeDirectHandle_JSReceiver(
                    Self::ResolveAPromiseWithValueAndReturnIt(
                        isolate,
                        DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(Isolate::factory(
                            isolate,
                        )
                            as *mut FactoryBase_Factory)),
                    ),
                );
            }
            //  e. If method is not undefined, then
            if !IsUndefined(method.op_deref()) {
                if call_type == dispose_method_call_type::kValueIsReceiver {
                    result = MaybeDirectHandle_Object::new_Object_MaybeHandle_Object(Execution::Call(
                        isolate,
                        method,
                        value,
                        Vector_const_DirectHandle_Object::new(),
                    ));
                } else if call_type == dispose_method_call_type::kValueIsArgument {
                    result = MaybeDirectHandle_Object::new_Object_MaybeHandle_Object(Execution::Call(
                        isolate,
                        method,
                        DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(Isolate::factory(
                            isolate,
                        )
                            as *mut FactoryBase_Factory)),
                        base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_7ce69(
                            &raw mut args,
                        )
                        .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
                    ));
                }
                let mut result_handle = DirectHandle_Object::new();
                //    ii. If result is a normal completion and hint is async-dispose, then
                //      1. Set result to Completion(Await(result.[[Value]])).
                //      2. Set hasAwaited to true.
                if result.ToHandle_Object(&raw mut result_handle) {
                    if hint == dispose_method_hint::kAsyncDispose {
                        Self::set_length(disposable_stack.op_arrow().op_arrow().op_arrow(), length);
                        Self::set_has_awaited(disposable_stack.op_arrow().op_arrow().op_arrow(), true);
                        let resolved_promise = Self::ResolveAPromiseWithValueAndReturnIt(isolate, result_handle);
                        if resolved_promise.is_null() {
                            let current_error = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                                Isolate::exception(isolate),
                                isolate,
                            );
                            let current_error_message = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                                Isolate::pending_message(isolate),
                                isolate,
                            );
                            if !Isolate::is_catchable_by_javascript(isolate, current_error.op_deref()) {
                                return MaybeDirectHandle_Object::new();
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
                            return MaybeDirectHandle_Object::new_JSReceiver_MaybeDirectHandle_JSReceiver(
                                resolved_promise,
                            );
                        }
                    }
                } else {
                    let current_error =
                        DirectHandle_Object::new_Tagged_Object_Isolate_ptr(Isolate::exception(isolate), isolate);
                    let current_error_message =
                        DirectHandle_Object::new_Tagged_Object_Isolate_ptr(Isolate::pending_message(isolate), isolate);
                    if !Isolate::is_catchable_by_javascript(isolate, current_error.op_deref()) {
                        return MaybeDirectHandle_Object::new();
                    }
                    Isolate::clear_internal_exception(isolate);
                    Isolate::clear_pending_message(isolate);
                    Self::HandleErrorInDisposal(isolate, disposable_stack, current_error, current_error_message);
                }
            } else {
                //    ii. Set needsAwait to true.
                //    iii. NOTE: This can only indicate a case where either null or
                //    undefined was the initialized value of an await using declaration.
                Self::set_length(disposable_stack.op_arrow().op_arrow().op_arrow(), length);
                Self::set_needs_await(disposable_stack.op_arrow().op_arrow().op_arrow(), true);
            }
        }
        // 4. If needsAwait is true and hasAwaited is false, then
        //   a. Perform ! Await(undefined).
        if Self::needs_await(disposable_stack.op_arrow().op_arrow().op_arrow()) == true
            && Self::has_awaited(disposable_stack.op_arrow().op_arrow().op_arrow()) == false
        {
            Self::set_length(disposable_stack.op_arrow().op_arrow().op_arrow(), length);
            Self::set_has_awaited(disposable_stack.op_arrow().op_arrow().op_arrow(), true);
            return MaybeDirectHandle_Object::new_JSReceiver_MaybeDirectHandle_JSReceiver(
                Self::ResolveAPromiseWithValueAndReturnIt(
                    isolate,
                    DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory
                    )),
                ),
            );
        }
        // 5. NOTE: After disposeCapability has been disposed, it will never be used
        // again. The contents of disposeCapability.[[DisposableResourceStack]] can be
        // discarded in implementations, such as by garbage collection, at this point.
        // 6. Set disposeCapability.[[DisposableResourceStack]] to a new empty List.
        Self::set_stack(
            disposable_stack.op_arrow().op_arrow().op_arrow(),
            Tagged_FixedArray::new_ReadOnly_FixedArray(ReadOnlyRoots::new_Isolate_ptr(isolate).empty_fixed_array()),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_length(disposable_stack.op_arrow().op_arrow().op_arrow(), 0);
        let existing_error_handle = Handle_Object::new_Tagged_Object_Isolate_ptr(
            Self::error(disposable_stack.op_arrow().op_arrow().op_arrow()).base,
            isolate,
        );
        let existing_error_message_handle = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            Self::error_message(disposable_stack.op_arrow().op_arrow().op_arrow()).base,
            isolate,
        );
        Self::set_error(
            disposable_stack.op_arrow().op_arrow().op_arrow(),
            Tagged_Union_Object_Hole::new_UninitializedHole(
                FactoryBase_Factory::uninitialized_value(Isolate::factory(isolate) as *mut FactoryBase_Factory)
                    .op_deref(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_error_message(
            disposable_stack.op_arrow().op_arrow().op_arrow(),
            Tagged_Union_Object_Hole::new_UninitializedHole(
                FactoryBase_Factory::uninitialized_value(Isolate::factory(isolate) as *mut FactoryBase_Factory)
                    .op_deref(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        // 7. Return ? completion.
        if !IsUninitializedHole(existing_error_handle.op_deref()) {
            if Self::suppressed_error_created(disposable_stack.op_arrow().op_arrow().op_arrow()) == true {
                // Created SuppressedError is intentionally suppressed here for debug.
                let _while_processing = rt::scoped(SuppressDebug::new(Isolate::debug(isolate)));
                Isolate::Throw(
                    isolate,
                    existing_error_handle.op_deref(),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
            } else {
                Isolate::ReThrow_Tagged_Object(
                    isolate,
                    existing_error_handle.op_deref(),
                    existing_error_message_handle.op_deref(),
                );
            }
            return MaybeDirectHandle_Object::new();
        }
        MaybeDirectHandle_Object::new_True(FactoryBase_Factory::true_value(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        ))
    }

    pub unsafe fn ResolveAPromiseWithValueAndReturnIt(
        isolate: *mut Isolate,
        value: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSReceiver {
        let promise_function = DirectHandle_JSFunction::new_JSFunction(Isolate::promise_function(isolate));
        let mut args: [DirectHandle_Object; 1] = [value];
        let mut result = DirectHandle_Object::new();
        if !Execution::CallBuiltin(
            isolate,
            DirectHandle_JSFunction::new_JSFunction(Isolate::promise_resolve(isolate)),
            DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(promise_function),
            base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_7ce69(&raw mut args)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        )
        .To_Object_DirectHandle_Object_ptr(&raw mut result)
        {
            return MaybeDirectHandle_JSReceiver::new_NullMaybeType(kNullMaybe);
        }
        MaybeDirectHandle_JSReceiver::new_JSReceiver_DirectHandle_JSReceiver(Cast_JSReceiver_Object_DirectHandle(
            result,
            SourceLocation::CurrentIfDebug(),
        ))
    }
}

impl JSAsyncDisposableStack {
    pub unsafe fn NextDisposeAsyncIteration(
        isolate: *mut Isolate,
        async_disposable_stack: DirectHandle_JSDisposableStackBase,
        outer_promise: DirectHandle_JSPromise,
    ) -> Maybe_bool {
        let mut result = MaybeDirectHandle_Object::new();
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
            let mut result_handle = DirectHandle_Object::new();
            if result.ToHandle_Object(&raw mut result_handle) {
                if !IsTrue(result_handle.op_deref()) {
                    let async_disposable_stack_context = Factory::NewBuiltinContext(
                        Isolate::factory(isolate),
                        DirectHandle_NativeContext::new_NativeContext(Isolate::native_context(isolate)),
                        js_disposable_stack_base_async_disposable_stack_context_slots::kLength,
                    );
                    Context::SetNoCell(
                        async_disposable_stack_context.op_arrow().op_arrow().op_arrow(),
                        js_disposable_stack_base_async_disposable_stack_context_slots::kStack,
                        Tagged_Object::new_TaggedImpl_1_usize(async_disposable_stack.op_deref().base.base),
                        UPDATE_WRITE_BARRIER,
                    );
                    Context::SetNoCell(
                        async_disposable_stack_context.op_arrow().op_arrow().op_arrow(),
                        js_disposable_stack_base_async_disposable_stack_context_slots::kOuterPromise,
                        Tagged_Object::new_TaggedImpl_1_usize(outer_promise.op_deref().base.base),
                        UPDATE_WRITE_BARRIER,
                    );
                    let on_fulfilled: DirectHandle_JSFunction = {
                        let mut t_1 = rt::room!(Factory_JSFunctionBuilder);
                        Factory_JSFunctionBuilder::ctor(
                            &raw mut t_1,
                            isolate,
                            DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(
                                Factory::async_disposable_stack_on_fulfilled_shared_fun(Isolate::factory(isolate)),
                            ),
                            async_disposable_stack_context,
                        );
                        DirectHandle_JSFunction::new_JSFunction(Factory_JSFunctionBuilder::Build(&raw mut t_1))
                    };
                    let on_rejected: DirectHandle_JSFunction = {
                        let mut t_2 = rt::room!(Factory_JSFunctionBuilder);
                        Factory_JSFunctionBuilder::ctor(
                            &raw mut t_2,
                            isolate,
                            DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(
                                Factory::async_disposable_stack_on_rejected_shared_fun(Isolate::factory(isolate)),
                            ),
                            async_disposable_stack_context,
                        );
                        DirectHandle_JSFunction::new_JSFunction(Factory_JSFunctionBuilder::Build(&raw mut t_2))
                    };
                    let mut args: [DirectHandle_Object; 2] = [
                        DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(on_fulfilled),
                        DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(on_rejected),
                    ];
                    if Execution::CallBuiltin(
                        isolate,
                        DirectHandle_JSFunction::new_JSFunction(Isolate::perform_promise_then(isolate)),
                        DirectHandle_Object::new_JSPromise_DirectHandle_JSPromise(Cast_JSPromise_Object_DirectHandle(
                            result_handle,
                            SourceLocation::CurrentIfDebug(),
                        )),
                        base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_16f7b(
                            &raw mut args,
                        )
                        .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
                    )
                    .base
                    .is_null()
                    {
                        let current_error =
                            DirectHandle_Object::new_Tagged_Object_Isolate_ptr(Isolate::exception(isolate), isolate);
                        let current_error_message = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                            Isolate::pending_message(isolate),
                            isolate,
                        );
                        if !Isolate::is_catchable_by_javascript(isolate, current_error.op_deref()) {
                            return Nothing_bool();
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
                        DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(Isolate::factory(
                            isolate,
                        )
                            as *mut FactoryBase_Factory)),
                    )
                    .base
                    .is_null()
                    {
                        let current_error =
                            DirectHandle_Object::new_Tagged_Object_Isolate_ptr(Isolate::exception(isolate), isolate);
                        let current_error_message = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                            Isolate::pending_message(isolate),
                            isolate,
                        );
                        if !Isolate::is_catchable_by_javascript(isolate, current_error.op_deref()) {
                            return Nothing_bool();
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
                    DirectHandle_Object::new_Tagged_Object_Isolate_ptr(Isolate::exception(isolate), isolate);
                if !Isolate::is_catchable_by_javascript(isolate, exception.op_deref()) {
                    return Nothing_bool();
                }
                Isolate::clear_internal_exception(isolate);
                Isolate::clear_pending_message(isolate);
                if JSPromise::Reject(outer_promise, exception, true).IsEmpty() {
                    return Nothing_bool();
                }
            }
            if done {
                break;
            }
        }
        Just_bool_148(true)
    }
}

// Valid states for a DisposableStack.
// https://arai-a.github.io/ecma262-compare/?pr=3000&id=sec-disposablestack-objects
pub type DisposableStackState = i32;
pub mod disposable_stack_state {
    pub const kDisposed: i32 = 0;
    pub const kPending: i32 = 1;
}

// kValueIsReceiver: Call the method with no argument
// kValueIsArgument: Pass the value as the argument to the dispose method,
// `disposablestack.prototype.adopt` is the only method that uses
// kValueIsArgument as DisposeMethodCallType.
pub type DisposeMethodCallType = i32;
pub mod dispose_method_call_type {
    pub const kValueIsReceiver: i32 = 0;
    pub const kValueIsArgument: i32 = 1;
}

// Valid hints for a DisposableStack.
// https://arai-a.github.io/ecma262-compare/?pr=3000&id=sec-disposableresource-records
pub type DisposeMethodHint = i32;
pub mod dispose_method_hint {
    pub const kSyncDispose: i32 = 0;
    pub const kAsyncDispose: i32 = 1;
}

// Types of disposable resources in a DisposableStack.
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
    pub status_: SmiBitFieldMember_Status,
    pub error_: TaggedMember_Union_Object_Hole,
    pub error_message_: TaggedMember_Union_Object_Hole,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDisposableStackBase_Status {
    pub base: BitFieldGroup_Status_u32,
}

impl JSDisposableStackBase_Status {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup_Status_u32::new(p1) } }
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
