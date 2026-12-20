// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-disposable-stack-inl.h, src/objects/js-disposable-stack.cc, src/objects/js-disposable-stack.h

use crate::include::v8_maybe::{Maybe, NULL_MAYBE, just};
use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_1, BIT_FIELD_SHIFT_2, BIT_FIELD_SHIFT_3, BIT_FIELD_SHIFT_4, BitField, DisposeCallTypeBit,
    DisposeHintBit,
};
use crate::src::base::vector::{ConstVector, vector_of_array_ref};
use crate::src::common::message_template::MessageTemplate;
use crate::src::copies::include::v8_maybe::nothing_bool;
use crate::src::debug::debug::SuppressDebug;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::{Isolate, assign_return_on_exception};
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::{Factory, JSFunctionBuilder};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::bit_field_group::{BitFieldGroup, New};
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::{Context, ContextField, NativeContext};
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::heap_object::is_js_receiver;
use crate::src::objects::hole::{Hole, UninitializedHole};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, WriteBarrierMode, is_callable};
use crate::src::objects::oddball::{True, Undefined};
use crate::src::objects::oddball_predicates::{
    is_null_or_undefined, is_true_object, is_undefined_object, is_uninitialized_hole_object,
};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi, TaggedUnion};
use crate::src::objects::tagged_field::{SmiBitFieldMember, TaggedMember};
use crate::src::objects::union::{JSAny, Union};
use crate::src::roots::roots::ReadOnlyRoots;

impl DisposableStackState {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Disposed as i32 || number > Self::Pending as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DisposableStackState {
    Disposed,
    Pending,
}

impl DisposeMethodCallType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::ValueIsReceiver as i32 || number > Self::ValueIsArgument as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DisposeMethodCallType {
    ValueIsReceiver = 0,
    ValueIsArgument = 1,
}

impl DisposeMethodHint {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::SyncDispose as i32 || number > Self::AsyncDispose as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DisposeMethodHint {
    SyncDispose = 0,
    AsyncDispose = 1,
}

impl DisposableStackResourcesType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::AllSync as i32 || number > Self::AtLeastOneAsync as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DisposableStackResourcesType {
    AllSync,
    AtLeastOneAsync,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDisposableStackBase {
    pub base: JSObject,
    pub stack: TaggedMember<FixedArray>,
    pub status: SmiBitFieldMember<JSDisposableStackBaseStatus>,
    pub error: TaggedMember<Union<Object, Hole>>,
    pub error_message: TaggedMember<Union<Object, Hole>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDisposableStackBaseStatus {
    pub base: BitFieldGroup<JSDisposableStackBaseStatus, u32>,
}

pub type AsyncDisposableStackContextSlots = i32;
pub mod async_disposable_stack_context_slots {
    pub const STACK: i32 = super::ContextField::MIN_CONTEXT_SLOTS as i32;
    pub const OUTER_PROMISE: i32 = STACK + 1;
    pub const LENGTH: i32 = OUTER_PROMISE + 1;
}

pub type AsyncDisposeFromSyncDisposeContextSlots = i32;
pub mod async_dispose_from_sync_dispose_context_slots {
    pub const METHOD: i32 = super::ContextField::MIN_CONTEXT_SLOTS as i32;
    pub const LENGTH: i32 = METHOD + 1;
}

impl JSDisposableStackBaseStatus {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::from_value(p1) } }
}

rt::forward!(JSDisposableStackBaseStatus as New<u32>: new(p1: u32) -> Self = Self::new);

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

impl JSDisposableStackBase {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn stack(this: *const Self) -> Tagged<FixedArray> { (*this).stack.load() }

    #[inline]
    pub unsafe fn set_stack(this: *mut Self, value: Tagged<FixedArray>, mode: WriteBarrierMode) {
        <TaggedMember<FixedArray>>::store(&raw mut (*this).stack, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn status(this: *const Self) -> JSDisposableStackBaseStatus { (*this).status.load() }

    #[inline]
    pub unsafe fn set_status(this: *mut Self, value: JSDisposableStackBaseStatus) {
        SmiBitFieldMember::<JSDisposableStackBaseStatus>::store(&raw mut (*this).status, value);
    }

    #[inline]
    pub unsafe fn error(this: *const Self) -> TaggedUnion<Union<Object, Hole>, TaggedObject> { (*this).error.load_3() }

    #[inline]
    pub unsafe fn set_error(
        this: *mut Self,
        value: TaggedUnion<Union<Object, Hole>, TaggedObject>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union<Object, Hole>>>::store_heap_object_ptr_2(
            &raw mut (*this).error,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn error_message(this: *const Self) -> TaggedUnion<Union<Object, Hole>, TaggedObject> {
        (*this).error_message.load_3()
    }

    #[inline]
    pub unsafe fn set_error_message(
        this: *mut Self,
        value: TaggedUnion<Union<Object, Hole>, TaggedObject>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union<Object, Hole>>>::store_heap_object_ptr_2(
            &raw mut (*this).error_message,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_state(this: *mut Self, value: DisposableStackState) {
        Self::set_status(this, Self::status(this).base.with_disposable_stack_state(value));
    }

    #[inline]
    pub unsafe fn state(this: *const Self) -> DisposableStackState {
        Self::status(this).base.get::<DisposableStackState, 0, 1, 0, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn needs_await(this: *const Self) -> bool {
        Self::status(this).base.get::<bool, 1, 1, { <BitField<bool, 1, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_needs_await(this: *mut Self, value: bool) {
        Self::set_status(
            this,
            Self::status(this)
                .base
                .with::<bool, 1, 1, { <BitField<bool, 1, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_1 }, 0, 0, 0>(value),
        );
    }

    #[inline]
    pub unsafe fn has_awaited(this: *const Self) -> bool {
        Self::status(this).base.get::<bool, 2, 1, { <BitField<bool, 2, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_has_awaited(this: *mut Self, value: bool) {
        Self::set_status(
            this,
            Self::status(this)
                .base
                .with::<bool, 2, 1, { <BitField<bool, 2, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_2 }, 0, 0, 0>(value),
        );
    }

    #[inline]
    pub unsafe fn set_suppressed_error_created(this: *mut Self, value: bool) {
        Self::set_status(
            this,
            Self::status(this)
                .base
                .with::<bool, 3, 1, { <BitField<bool, 3, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_3 }, 0, 0, 0>(value),
        );
    }

    #[inline]
    pub unsafe fn suppressed_error_created(this: *const Self) -> bool {
        Self::status(this).base.get::<bool, 3, 1, { <BitField<bool, 3, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn length(this: *const Self) -> i32 {
        Self::status(this).base.get::<i32, 4, 27, { <BitField<i32, 4, 27>>::MASK_I32 }, { BIT_FIELD_SHIFT_4 }, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_length(this: *mut Self, value: i32) {
        Self::set_status(this, Self::status(this).base.with_i32::<4, 27, { <BitField<i32, 4, 27>>::MASK_I32 }, { <BitField<i32, 4, 27>>::MAX }, { BIT_FIELD_SHIFT_4 }>(value));
    }

    #[inline]
    pub unsafe fn add(
        isolate: *mut Isolate,
        disposable_stack: DirectHandle<Self>,
        value: DirectHandle<Object>,
        method: DirectHandle<Object>,
        type_: DisposeMethodCallType,
        hint: DisposeMethodHint,
    ) {
        let int_length = Self::length(disposable_stack.arrow().arrow().arrow());
        let mut length = int_length as u32;
        let stack_type = (DisposeCallTypeBit::encode(type_) | DisposeHintBit::encode(hint)) as i32;
        let stack_type_handle = DirectHandle::<Smi>::with_object_smi(Smi::from_int(stack_type), isolate);
        let mut array =
            Handle::<FixedArray>::with_object(Self::stack(disposable_stack.arrow().arrow().arrow()), isolate);
        array = FixedArray::set_and_grow_handle(isolate, array, length, value);
        length = length.wrapping_add(1);
        array = FixedArray::set_and_grow_handle(isolate, array, length, method);
        length = length.wrapping_add(1);
        array = FixedArray::set_and_grow_handle(
            isolate,
            array,
            length,
            DirectHandle::<Object>::from_direct_handle_smi(stack_type_handle),
        );
        length = length.wrapping_add(1);
        Self::set_length(disposable_stack.arrow().arrow().arrow(), length as i32);
        Self::set_stack(
            disposable_stack.arrow().arrow().arrow(),
            array.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    /// part of
    /// https://arai-a.github.io/ecma262-compare/?pr=3000&id=sec-createdisposableresource
    #[inline]
    pub unsafe fn check_value_and_get_dispose_method(
        isolate: *mut Isolate,
        value: DirectHandle<JSAny>,
        hint: DisposeMethodHint,
    ) -> MaybeDirectHandle<Object> {
        let mut method = DirectHandle::<Object>::new();
        if matches!(hint, DisposeMethodHint::SyncDispose) {
            // 1. If method is not present, then
            //   a. If V is either null or undefined, then
            //    i. Set V to undefined.
            //    ii. Set method to undefined.
            // We has already returned from the caller if V is null or undefined, when
            // hint is `SyncDispose`.
            //   b. Else,
            //    i. If V is not an Object, throw a TypeError exception.
            if !is_js_receiver(value.deref_2().base) {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::ExpectAnObjectWithUsing)
                            .deref()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            //   ii. Set method to ? GetDisposeMethod(V, hint).
            assign_return_on_exception!(
                &raw mut method,
                Object::get_property_isolate(
                    isolate,
                    value,
                    DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::dispose_symbol::<Isolate>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ))
                )
            );
            //   (get_method)3. If is_callable(func) is false, throw a type_error
            //   exception.
            if !is_callable(method.deref_object()) {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_type_error_with_args_symbol(
                            Isolate::factory(isolate),
                            MessageTemplate::NotCallable,
                            FactoryBase::<Factory>::dispose_symbol::<Isolate>(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>
                            ),
                        )
                        .deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            //   iii. If method is undefined, throw a TypeError exception.
            //   It is already checked in step ii.
        } else if matches!(hint, DisposeMethodHint::AsyncDispose) {
            // 1. If method is not present, then
            //   a. If V is either null or undefined, then
            //    i. Set V to undefined.
            //    ii. Set method to undefined.
            if is_null_or_undefined(value.deref_2().base) {
                return MaybeDirectHandle::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                ));
            }
            //   b. Else,
            //    i. If V is not an Object, throw a TypeError exception.
            if !is_js_receiver(value.deref_2().base) {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::ExpectAnObjectWithUsing)
                            .deref()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            // https://tc39.es/proposal-explicit-resource-management/#sec-getdisposemethod
            // 1. If hint is async-dispose, then
            //   a. Let method be ? GetMethod(V, @@asyncDispose).
            assign_return_on_exception!(
                &raw mut method,
                Object::get_property_isolate(
                    isolate,
                    value,
                    DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::async_dispose_symbol::<Isolate>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ))
                )
            );
            //   b. If method is undefined, then
            if is_null_or_undefined(method.deref_object()) {
                //    i. Set method to ? GetMethod(V, @@dispose).
                assign_return_on_exception!(
                    &raw mut method,
                    Object::get_property_isolate(
                        isolate,
                        value,
                        DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::dispose_symbol::<Isolate>(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>
                        ))
                    )
                );
                //   (get_method)3. If is_callable(func) is false, throw a type_error
                //   exception.
                if !is_callable(method.deref_object()) {
                    Isolate::throw(
                        isolate,
                        TaggedObject::from_tagged_impl(
                            Factory::new_type_error_with_args_symbol(
                                Isolate::factory(isolate),
                                MessageTemplate::NotCallable,
                                FactoryBase::<Factory>::dispose_symbol::<Isolate>(
                                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                                ),
                            )
                            .deref()
                            .base
                            .base,
                        ),
                        std::ptr::null_mut::<MessageLocation>(),
                        false,
                    );
                    return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
                }
                //    ii. If method is not undefined, then
                if !is_undefined_object(method.deref_object()) {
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
                    let async_dispose_from_sync_dispose_context = Factory::new_builtin_context(
                        Isolate::factory(isolate),
                        DirectHandle::<NativeContext>::from_handle(Isolate::native_context(isolate)),
                        async_dispose_from_sync_dispose_context_slots::LENGTH,
                    );
                    Context::set_no_cell(
                        async_dispose_from_sync_dispose_context.arrow().arrow().arrow(),
                        async_dispose_from_sync_dispose_context_slots::METHOD,
                        method.deref_object(),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                    {
                        rt::local!(
                            t = JSFunctionBuilder::construct(
                                isolate,
                                DirectHandle::<SharedFunctionInfo>::from_handle(
                                    Factory::async_dispose_from_sync_dispose_shared_fun(Isolate::factory(isolate))
                                ),
                                async_dispose_from_sync_dispose_context
                            )
                        );
                        method = DirectHandle::<Object>::from_handle_js_function(JSFunctionBuilder::build(t));
                    }
                }
            }
            //   (get_method)3. If is_callable(func) is false, throw a type_error
            //   exception.
            if !is_callable(method.deref_object()) {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_type_error_with_args_symbol(
                            Isolate::factory(isolate),
                            MessageTemplate::NotCallable,
                            FactoryBase::<Factory>::async_dispose_symbol::<Isolate>(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>
                            ),
                        )
                        .deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
        }
        MaybeDirectHandle::from_direct_handle(method)
    }

    #[inline]
    pub unsafe fn handle_error_in_disposal(
        isolate: *mut Isolate,
        disposable_stack: DirectHandle<Self>,
        current_error: DirectHandle<Object>,
        current_error_message: DirectHandle<Object>,
    ) {
        let mut maybe_error = DirectHandle::<Object>::with_object_object(
            Self::error(disposable_stack.arrow().arrow().arrow()).base,
            isolate,
        );
        //   i. If completion is a throw completion, then
        if !is_uninitialized_hole_object(maybe_error.deref_object()) {
            //    1. Set result to result.[[Value]].
            //    2. Let suppressed be completion.[[Value]].
            //    3. Let error be a newly created SuppressedError object.
            //    4. Perform CreateNonEnumerableDataPropertyOrThrow(error, "error",
            //    result).
            //    5. Perform CreateNonEnumerableDataPropertyOrThrow(error,
            //    "suppressed", suppressed).
            //    6. Set completion to ThrowCompletion(error).
            maybe_error =
                DirectHandle::<Object>::from_direct_handle_js_object(Factory::new_suppressed_error_at_disposal(
                    Isolate::factory(isolate),
                    isolate,
                    current_error,
                    maybe_error,
                ));
            Self::set_suppressed_error_created(disposable_stack.arrow().arrow().arrow(), true);
        } else {
            //   ii. Else,
            //    1. Set completion to result.
            maybe_error = current_error;
        }
        Self::set_error(
            disposable_stack.arrow().arrow().arrow(),
            TaggedUnion::<Union<Object, Hole>, TaggedObject>::from_tagged_object(maybe_error.deref_object()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_error_message(
            disposable_stack.arrow().arrow().arrow(),
            TaggedUnion::<Union<Object, Hole>, TaggedObject>::from_tagged_object(current_error_message.deref_object()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
}

macro_rules! check_exception_on_disposal {
    ($isolate:expr, $disposable_stack:expr, $return_value:expr) => {
        let current_error =
            crate::src::handles::handles::DirectHandle::<crate::src::objects::objects::Object>::with_object_object(
                crate::src::execution::isolate::Isolate::exception($isolate),
                $isolate,
            );
        let current_error_message =
            crate::src::handles::handles::DirectHandle::<crate::src::objects::objects::Object>::with_object_object(
                crate::src::execution::isolate::Isolate::pending_message($isolate),
                $isolate,
            );
        if !crate::src::execution::isolate::Isolate::is_catchable_by_javascript($isolate, current_error.deref_object())
        {
            return $return_value;
        }
        crate::src::execution::isolate::Isolate::clear_internal_exception($isolate);
        crate::src::execution::isolate::Isolate::clear_pending_message($isolate);
        crate::src::objects::js_disposable_stack::JSDisposableStackBase::handle_error_in_disposal(
            $isolate,
            $disposable_stack,
            current_error,
            current_error_message,
        );
    };
}
pub(crate) use check_exception_on_disposal;

impl JSDisposableStackBase {
    /// https://arai-a.github.io/ecma262-compare/?pr=3000&id=sec-disposeresources
    pub unsafe fn dispose_resources(
        isolate: *mut Isolate,
        disposable_stack: DirectHandle<Self>,
        resources_type: DisposableStackResourcesType,
    ) -> MaybeDirectHandle<Object> {
        let stack =
            DirectHandle::<FixedArray>::with_object(Self::stack(disposable_stack.arrow().arrow().arrow()), isolate);
        // 1. Let needsAwait be false.
        // 2. Let hasAwaited be false.
        // `false` is assigned to both in the initialization of the DisposableStack.

        let mut length = Self::length(disposable_stack.arrow().arrow().arrow());
        let mut result = MaybeDirectHandle::<Object>::new();
        // 3. For each element resource of
        // disposeCapability.[[DisposableResourceStack]], in reverse list order, do
        while length > 0 {
            //  a. Let value be resource.[[ResourceValue]].
            //  b. Let hint be resource.[[Hint]].
            //  c. Let method be resource.[[DisposeMethod]].
            length -= 1;
            let stack_type = <TaggedArrayBase<FixedArray, Object>>::get(
                stack.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                length as u32,
            );
            length = length.wrapping_sub(1);
            let tagged_method = <TaggedArrayBase<FixedArray, Object>>::get(
                stack.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                length as u32,
            );
            let method = DirectHandle::<Object>::with_object_object(tagged_method, isolate);
            length = length.wrapping_sub(1);
            let tagged_value = <TaggedArrayBase<FixedArray, Object>>::get(
                stack.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                length as u32,
            );
            let value = DirectHandle::<Object>::with_object_object(tagged_value, isolate);
            let mut args: [DirectHandle<Object>; 1] = [value];
            let stack_type_case = cast::<TaggedObject, TaggedSmi, Smi, Object>(stack_type).value();
            let call_type = DisposeCallTypeBit::decode(stack_type_case as u32);
            let hint = DisposeHintBit::decode(stack_type_case as u32);
            //  d. If hint is sync-dispose and needsAwait is true and hasAwaited is
            //  false, then
            //    i. Perform ! Await(undefined).
            //    ii. Set needsAwait to false.

            if matches!(hint, DisposeMethodHint::SyncDispose)
                && Self::needs_await(disposable_stack.arrow().arrow().arrow()) == true
                && Self::has_awaited(disposable_stack.arrow().arrow().arrow()) == false
            {
                //  i. Perform ! Await(undefined).
                //  ii. Set needsAwait to false.
                Self::set_needs_await(disposable_stack.arrow().arrow().arrow(), false);
                return MaybeDirectHandle::from_maybe_direct_handle::<JSReceiver>(
                    Self::resolve_a_promise_with_value_and_return_it(
                        isolate,
                        DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        )),
                    ),
                );
            }
            //  e. If method is not undefined, then
            if !is_undefined_object(method.deref_object()) {
                //    i. Let result be Completion(Call(method, value)).

                if matches!(call_type, DisposeMethodCallType::ValueIsReceiver) {
                    result = MaybeDirectHandle::<Object>::from_maybe_handle(Execution::call(
                        isolate,
                        method,
                        value,
                        ConstVector::<DirectHandle<Object>>::new(),
                    ));
                } else if matches!(call_type, DisposeMethodCallType::ValueIsArgument) {
                    result = MaybeDirectHandle::<Object>::from_maybe_handle(Execution::call(
                        isolate,
                        method,
                        DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        )),
                        vector_of_array_ref::<DirectHandle<Object>, 1>(&raw mut args).to_object_direct_handle_vector(),
                    ));
                }
                let mut result_handle = DirectHandle::<Object>::new();
                //    ii. If result is a normal completion and hint is async-dispose, then
                //      1. Set result to Completion(Await(result.[[Value]])).
                //      2. Set hasAwaited to true.
                if result.to_handle(&raw mut result_handle) {
                    if matches!(hint, DisposeMethodHint::AsyncDispose) {
                        Self::set_length(disposable_stack.arrow().arrow().arrow(), length);
                        Self::set_has_awaited(disposable_stack.arrow().arrow().arrow(), true);
                        let resolved_promise = Self::resolve_a_promise_with_value_and_return_it(isolate, result_handle);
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
                            check_exception_on_disposal!(isolate, disposable_stack, MaybeDirectHandle::<Object>::new());
                        } else {
                            return MaybeDirectHandle::from_maybe_direct_handle::<JSReceiver>(resolved_promise);
                        }
                    }
                } else {
                    check_exception_on_disposal!(isolate, disposable_stack, MaybeDirectHandle::<Object>::new());
                }
            } else {
                //  Else,
                //    i. Assert: hint is async-dispose.
                //    ii. Set needsAwait to true.
                //    iii. NOTE: This can only indicate a case where either null or
                //    undefined was the initialized value of an await using declaration.
                Self::set_length(disposable_stack.arrow().arrow().arrow(), length);
                Self::set_needs_await(disposable_stack.arrow().arrow().arrow(), true);
            }
        }
        // 4. If needsAwait is true and hasAwaited is false, then
        //   a. Perform ! Await(undefined).
        if Self::needs_await(disposable_stack.arrow().arrow().arrow()) == true
            && Self::has_awaited(disposable_stack.arrow().arrow().arrow()) == false
        {
            Self::set_length(disposable_stack.arrow().arrow().arrow(), length);
            Self::set_has_awaited(disposable_stack.arrow().arrow().arrow(), true);
            return MaybeDirectHandle::from_maybe_direct_handle::<JSReceiver>(
                Self::resolve_a_promise_with_value_and_return_it(
                    isolate,
                    DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    )),
                ),
            );
        }
        // 5. NOTE: After disposeCapability has been disposed, it will never be used
        // again. The contents of disposeCapability.[[DisposableResourceStack]] can be
        // discarded in implementations, such as by garbage collection, at this point.
        // 6. Set disposeCapability.[[DisposableResourceStack]] to a new empty List.
        Self::set_stack(
            disposable_stack.arrow().arrow().arrow(),
            <Tagged<FixedArray>>::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).empty_fixed_array()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_length(disposable_stack.arrow().arrow().arrow(), 0);
        let existing_error_handle =
            Handle::<Object>::with_object_object(Self::error(disposable_stack.arrow().arrow().arrow()).base, isolate);
        let existing_error_message_handle = DirectHandle::<Object>::with_object_object(
            Self::error_message(disposable_stack.arrow().arrow().arrow()).base,
            isolate,
        );
        Self::set_error(
            disposable_stack.arrow().arrow().arrow(),
            TaggedUnion::<Union<Object, Hole>, TaggedObject>::from_tagged::<UninitializedHole>(
                FactoryBase::<Factory>::uninitialized_value(Isolate::factory(isolate) as *mut FactoryBase<Factory>)
                    .deref(),
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_error_message(
            disposable_stack.arrow().arrow().arrow(),
            TaggedUnion::<Union<Object, Hole>, TaggedObject>::from_tagged::<UninitializedHole>(
                FactoryBase::<Factory>::uninitialized_value(Isolate::factory(isolate) as *mut FactoryBase<Factory>)
                    .deref(),
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // 7. Return ? completion.
        if !is_uninitialized_hole_object(existing_error_handle.deref_object()) {
            if Self::suppressed_error_created(disposable_stack.arrow().arrow().arrow()) == true {
                // Created SuppressedError is intentionally suppressed here for debug.
                let _while_processing = rt::scoped(SuppressDebug::new(Isolate::debug(isolate)));
                Isolate::throw(
                    isolate,
                    existing_error_handle.deref_object(),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
            } else {
                Isolate::re_throw_with_message(
                    isolate,
                    existing_error_handle.deref_object(),
                    existing_error_message_handle.deref_object(),
                );
            }
            return MaybeDirectHandle::new();
        }
        MaybeDirectHandle::from_handle::<True>(FactoryBase::<Factory>::true_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        ))
    }

    pub unsafe fn resolve_a_promise_with_value_and_return_it(
        isolate: *mut Isolate,
        value: DirectHandle<Object>,
    ) -> MaybeDirectHandle<JSReceiver> {
        let promise_function = DirectHandle::<JSFunction>::from_handle(Isolate::promise_function(isolate));
        let mut args: [DirectHandle<Object>; 1] = [value];
        let mut result = DirectHandle::<Object>::new();
        if !Execution::call_builtin(
            isolate,
            DirectHandle::<JSFunction>::from_handle(Isolate::promise_resolve(isolate)),
            DirectHandle::<Object>::from_direct_handle_js_function(promise_function),
            vector_of_array_ref::<DirectHandle<Object>, 1>(&raw mut args).to_object_direct_handle_vector(),
        )
        .to_direct_handle(&raw mut result)
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        MaybeDirectHandle::from_direct_handle(
            cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(result),
        )
    }
}

impl JSAsyncDisposableStack {
    pub unsafe fn next_dispose_async_iteration(
        isolate: *mut Isolate,
        async_disposable_stack: DirectHandle<JSDisposableStackBase>,
        outer_promise: DirectHandle<JSPromise>,
    ) -> Maybe<bool> {
        let mut result = MaybeDirectHandle::<Object>::new();
        let mut done = false;
        loop {
            done = true;
            // 6. Let result be
            //   dispose_resources(asyncDisposableStack.[[DisposeCapability]],
            //   NormalCompletion(undefined)).
            result = JSDisposableStackBase::dispose_resources(
                isolate,
                async_disposable_stack,
                DisposableStackResourcesType::AtLeastOneAsync,
            );
            let mut result_handle = DirectHandle::<Object>::new();
            if result.to_handle(&raw mut result_handle) {
                if !is_true_object(result_handle.deref_object()) {
                    let async_disposable_stack_context = Factory::new_builtin_context(
                        Isolate::factory(isolate),
                        DirectHandle::<NativeContext>::from_handle(Isolate::native_context(isolate)),
                        async_disposable_stack_context_slots::LENGTH,
                    );
                    Context::set_no_cell(
                        async_disposable_stack_context.arrow().arrow().arrow(),
                        async_disposable_stack_context_slots::STACK,
                        TaggedObject::from_tagged_impl(async_disposable_stack.deref().base.base),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                    Context::set_no_cell(
                        async_disposable_stack_context.arrow().arrow().arrow(),
                        async_disposable_stack_context_slots::OUTER_PROMISE,
                        TaggedObject::from_tagged_impl(outer_promise.deref().base.base),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                    let on_fulfilled: DirectHandle<JSFunction> = {
                        rt::local!(
                            t = JSFunctionBuilder::construct(
                                isolate,
                                DirectHandle::<SharedFunctionInfo>::from_handle(
                                    Factory::async_disposable_stack_on_fulfilled_shared_fun(Isolate::factory(isolate))
                                ),
                                async_disposable_stack_context
                            )
                        );
                        DirectHandle::<JSFunction>::from_handle(JSFunctionBuilder::build(t))
                    };
                    let on_rejected: DirectHandle<JSFunction> = {
                        rt::local!(
                            t = JSFunctionBuilder::construct(
                                isolate,
                                DirectHandle::<SharedFunctionInfo>::from_handle(
                                    Factory::async_disposable_stack_on_rejected_shared_fun(Isolate::factory(isolate))
                                ),
                                async_disposable_stack_context
                            )
                        );
                        DirectHandle::<JSFunction>::from_handle(JSFunctionBuilder::build(t))
                    };
                    let mut args: [DirectHandle<Object>; 2] = [
                        DirectHandle::<Object>::from_direct_handle_js_function(on_fulfilled),
                        DirectHandle::<Object>::from_direct_handle_js_function(on_rejected),
                    ];
                    if Execution::call_builtin(
                        isolate,
                        DirectHandle::<JSFunction>::from_handle(Isolate::perform_promise_then(isolate)),
                        DirectHandle::<Object>::from_direct_handle_js_promise(cast::<
                            DirectHandle<Object>,
                            DirectHandle<JSPromise>,
                            JSPromise,
                            Object,
                        >(result_handle)),
                        vector_of_array_ref::<DirectHandle<Object>, 2>(&raw mut args).to_object_direct_handle_vector(),
                    )
                    .base
                    .is_null()
                    {
                        check_exception_on_disposal!(isolate, async_disposable_stack, nothing_bool());
                        done = false;
                    }
                } else {
                    // 8. Perform ! Call(promiseCapability.[[Resolve]], undefined, « result
                    // »).
                    if JSPromise::resolve(
                        outer_promise,
                        DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        )),
                    )
                    .base
                    .is_null()
                    {
                        check_exception_on_disposal!(isolate, async_disposable_stack, nothing_bool());
                        done = false;
                    }
                }
            } else {
                // 7. IfAbruptRejectPromise(result, promiseCapability).
                let exception = DirectHandle::<Object>::with_object_object(Isolate::exception(isolate), isolate);
                if !Isolate::is_catchable_by_javascript(isolate, exception.deref_object()) {
                    return nothing_bool();
                }
                Isolate::clear_internal_exception(isolate);
                Isolate::clear_pending_message(isolate);
                if JSPromise::reject(outer_promise, exception, true).is_empty() {
                    return nothing_bool();
                }
            }
            if done {
                break;
            }
        }
        just::<bool>(true)
    }
}
