// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-sharedarraybuffer.cc

use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_maybe::{Maybe, NULL_MAYBE, just, just_move, nothing_2};
use crate::lib::math::{isfinite_f64, isnan_f64};
use crate::opaque::SharedFlagTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::globals::{
    AllocationType, EXTERNAL_BIGINT64_ARRAY, EXTERNAL_FLOAT32_ARRAY, EXTERNAL_FLOAT64_ARRAY, EXTERNAL_INT32_ARRAY,
    EXTERNAL_UINT8_CLAMPED_ARRAY, MAX_UINT32,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::futex_emulation::{FutexEmulation, WaitMode};
use crate::src::execution::isolate::{Isolate, assign_return_failure_on_exception, assign_return_failure_on_exception_4};
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::numbers::conversions::{number_to_int32, try_number_to_size};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::is_js_typed_array;
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSArrayBufferView, JSTypedArray};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::object_predicates::{is_number, is_smi_object};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball_predicates::is_undefined_object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::roots::roots::ReadOnlyRoots;

// See builtins-arraybuffer.cc for implementations of
// SharedArrayBuffer.prototype.byteLength and SharedArrayBuffer.prototype.slice

/// https://tc39.es/ecma262/#sec-atomics.islockfree
#[inline]
pub unsafe fn atomic_is_lock_free(size: f64) -> bool {
    // According to the standard, 1, 2, and 4 byte atomics are supposed to be
    // 'lock free' on every platform. 'Lock free' means that all possible uses of
    // those atomics guarantee forward progress for the agent cluster (i.e. all
    // threads in contrast with a single thread).
    //
    // This property is often, but not always, aligned with whether atomic
    // accesses are implemented with software locks such as mutexes.
    //
    // V8 has lock free atomics for all sizes on all supported first-class
    // architectures: ia32, x64, ARM32 variants, and ARM64. Further, this property
    // is depended upon by WebAssembly, which prescribes that all atomic accesses
    // are always lock free.
    size == 1.0 || size == 2.0 || size == 4.0 || size == 8.0
}

impl CppBuiltin {
    /// https://tc39.es/ecma262/#sec-atomics.islockfree
    pub unsafe fn AtomicsIsLockFree(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma262/#sec-atomics.islockfree
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_atomics_is_lock_free(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_atomics_is_lock_free(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut size = args.at_or_undefined(isolate, 1);
    if !Object::to_number_object_handle(isolate, size).to_object(&raw mut size) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(
        FactoryBase::<Factory>::to_boolean(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            atomic_is_lock_free(Object::number_value_object(size.deref_object())),
        )
        .deref()
        .base
        .base,
    )
}

/// https://tc39.es/ecma262/#sec-validatesharedintegertypedarray
pub unsafe fn validate_integer_typed_array(
    isolate: *mut Isolate,
    object: Handle<Object>,
    method_name: *const i8,
    only_int32_and_big_int64: bool,
) -> MaybeDirectHandle<JSTypedArray> {
    if is_js_typed_array(object.deref_object()) {
        let typed_array =
            DirectHandle::<JSTypedArray>::from_handle(
                cast::<Handle<Object>, Handle<JSTypedArray>, JSTypedArray, Object>(object),
            );
        if JSArrayBufferView::is_detached_or_out_of_bounds(
            typed_array.arrow().arrow().arrow() as *const JSArrayBufferView
        ) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args_string(
                        Isolate::factory(isolate),
                        MessageTemplate::TypedArrayValidateErrorOperation,
                        FactoryBase::<Factory>::new_string_from_ascii_checked(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            method_name,
                            AllocationType::Young,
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
        if only_int32_and_big_int64 {
            if JSTypedArray::type_(typed_array.arrow().arrow().arrow()) == EXTERNAL_INT32_ARRAY
                || JSTypedArray::type_(typed_array.arrow().arrow().arrow()) == EXTERNAL_BIGINT64_ARRAY
            {
                return MaybeDirectHandle::from_direct_handle(typed_array);
            }
        } else if JSTypedArray::type_(typed_array.arrow().arrow().arrow()) != EXTERNAL_FLOAT32_ARRAY
            && JSTypedArray::type_(typed_array.arrow().arrow().arrow()) != EXTERNAL_FLOAT64_ARRAY
            && JSTypedArray::type_(typed_array.arrow().arrow().arrow()) != EXTERNAL_UINT8_CLAMPED_ARRAY
        {
            return MaybeDirectHandle::from_direct_handle(typed_array);
        }
    }
    Isolate::throw(
        isolate,
        TaggedObject::from_tagged_impl(
            Factory::new_type_error_with_args::<Handle<Object>, Object>(
                Isolate::factory(isolate),
                if only_int32_and_big_int64 {
                    MessageTemplate::NotInt32OrBigInt64TypedArray
                } else {
                    MessageTemplate::NotIntegerTypedArray
                },
                object,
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

/// https://tc39.es/ecma262/#sec-validateatomicaccess
/// validate_atomic_access( typedArray, requestIndex )
pub unsafe fn validate_atomic_access(
    isolate: *mut Isolate,
    typed_array: DirectHandle<JSTypedArray>,
    request_index: Handle<Object>,
) -> Maybe<usize> {
    let typed_array_length = JSTypedArray::get_length(typed_array.arrow().arrow().arrow());
    let mut access_index_obj = DirectHandle::<Object>::new();
    if !Object::to_index_handle(isolate, request_index, MessageTemplate::InvalidAtomicAccessIndex)
        .to_direct_handle(&raw mut access_index_obj)
    {
        return Maybe::<usize>::from_null_maybe_type_usize(NULL_MAYBE);
    }
    let mut access_index: usize = 0;
    if !try_number_to_size(access_index_obj.deref_object(), &raw mut access_index) || access_index >= typed_array_length
    {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_range_error_with_args_object(
                    Isolate::factory(isolate),
                    MessageTemplate::InvalidAtomicAccessIndex,
                    access_index_obj,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return nothing_2();
    }
    just::<usize>(access_index)
}

#[inline]
pub unsafe fn get_address64(index: usize, byte_offset: usize) -> usize { (index << 3).wrapping_add(byte_offset) }

#[inline]
pub unsafe fn get_address32(index: usize, byte_offset: usize) -> usize { (index << 2).wrapping_add(byte_offset) }

impl CppBuiltin {
    /// https://tc39.es/ecma262/#sec-atomics.notify
    /// Atomics.notify( typedArray, index, count )
    pub unsafe fn AtomicsNotify(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma262/#sec-atomics.notify
        // Atomics.notify( typedArray, index, count )
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_atomics_notify(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_atomics_notify(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    // TODO(clemensb): This builtin only allocates (an exception) in the case of
    // an error; we could try to avoid allocating the HandleScope in the non-error
    // case.
    let _scope = rt::scoped(HandleScope::new(isolate));
    let array = args.at_or_undefined(isolate, 1);
    let index = args.at_or_undefined(isolate, 2);
    let count = args.at_or_undefined(isolate, 3);
    let mut sta = DirectHandle::<JSTypedArray>::new();
    assign_return_failure_on_exception!(
        &raw mut sta,
        validate_integer_typed_array(isolate, array, c"Atomics.notify".as_ptr(), true),
        isolate
    );
    // 2. Let i be ? ValidateAtomicAccess(typedArray, index).
    let maybe_index = validate_atomic_access(isolate, sta, index);
    if maybe_index.is_nothing() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    let i = Maybe::<usize>::from_just(&raw const maybe_index);
    // 3. If count is undefined, let c be +∞.
    // 4. Else,
    //   a. Let intCount be ? ToInteger(count).
    //   b. Let c be max(intCount, 0).
    let c: u32 = if is_undefined_object(count.deref_object()) {
        MAX_UINT32
    } else {
        let mut count_double = 0.0f64;
        assign_return_failure_on_exception_4!(
            &raw mut count_double,
            Object::integer_value_handle(isolate, count),
            isolate
        );
        if count_double < 0.0 {
            count_double = 0.0;
        } else if count_double > MAX_UINT32 as f64 {
            count_double = MAX_UINT32 as f64;
        }
        rt::f64_to_u32(count_double)
    };
    // Steps 5-9 performed in FutexEmulation::wake.

    // 10. If IsSharedArrayBuffer(buffer) is false, return 0.
    let array_buffer =
        DirectHandle::<JSArrayBuffer>::from_handle(JSTypedArray::get_buffer(sta.arrow().arrow().arrow(), isolate));
    if !*StrongAlias::<SharedFlagTag, bool>::to_bool(&JSArrayBuffer::is_shared(array_buffer.arrow().arrow().arrow())) {
        return TaggedObject::from_tagged_impl(Smi::zero().base);
    }
    // Steps 11-17 performed in FutexEmulation::wake.
    let wake_addr: usize = if JSTypedArray::type_(sta.arrow().arrow().arrow()) == EXTERNAL_BIGINT64_ARRAY {
        get_address64(i, JSArrayBufferView::byte_offset(sta.arrow().arrow().arrow() as *const JSArrayBufferView))
    } else {
        get_address32(i, JSArrayBufferView::byte_offset(sta.arrow().arrow().arrow() as *const JSArrayBufferView))
    };
    let num_waiters_woken = FutexEmulation::wake_js_array_buffer(array_buffer.deref(), wake_addr, c);
    TaggedObject::from_tagged_impl(Smi::from_int(num_waiters_woken).base)
}

pub unsafe fn do_wait(
    isolate: *mut Isolate,
    mode: WaitMode,
    array: Handle<Object>,
    index: Handle<Object>,
    mut value: Handle<Object>,
    mut timeout: Handle<Object>,
) -> TaggedObject {
    // 1. Let buffer be ? ValidateIntegerTypedArray(typedArray, true).
    let mut sta = DirectHandle::<JSTypedArray>::new();
    assign_return_failure_on_exception!(
        &raw mut sta,
        validate_integer_typed_array(isolate, array, c"Atomics.wait".as_ptr(), true),
        isolate
    );
    // 2. If IsSharedArrayBuffer(buffer) is false, throw a TypeError exception.
    if !*StrongAlias::<SharedFlagTag, bool>::to_bool(&JSArrayBuffer::is_shared(
        JSTypedArray::get_buffer(sta.arrow().arrow().arrow(), isolate).arrow().arrow(),
    )) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args::<Handle<Object>, Object>(
                    Isolate::factory(isolate),
                    MessageTemplate::NotSharedTypedArray,
                    array,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // 3. Let i be ? ValidateAtomicAccess(typedArray, index).
    let maybe_index = validate_atomic_access(isolate, sta, index);
    if maybe_index.is_nothing() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    let i = Maybe::<usize>::from_just(&raw const maybe_index);
    // 4. Let arrayTypeName be typedArray.[[TypedArrayName]].
    // 5. If arrayTypeName is "BigInt64Array", let v be ? ToBigInt64(value).
    // 6. Otherwise, let v be ? ToInt32(value).
    if JSTypedArray::type_(sta.arrow().arrow().arrow()) == EXTERNAL_BIGINT64_ARRAY {
        if !BigInt::from_object_handle(isolate, value).to_object(&raw mut value) {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
    } else if !Object::to_int32_handle(isolate, value).to_object(&raw mut value) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    // 7. Let q be ? ToNumber(timeout).
    // 8. If q is NaN, let t be +∞, else let t be max(q, 0).
    let mut timeout_number: f64;
    if is_undefined_object(timeout.deref_object()) {
        timeout_number = Object::number_value_heap_number(<Tagged<HeapNumber>>::from_tagged_read_only(
            ReadOnlyRoots::from_isolate(isolate).infinity_value(),
        ));
    } else {
        if !Object::to_number_object_handle(isolate, timeout).to_object(&raw mut timeout) {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
        timeout_number = Object::number_value_object(timeout.deref_object());
        if isnan_f64(timeout_number) {
            timeout_number = Object::number_value_heap_number(<Tagged<HeapNumber>>::from_tagged_read_only(
                ReadOnlyRoots::from_isolate(isolate).infinity_value(),
            ));
        } else if timeout_number < 0.0 {
            timeout_number = 0.0;
        }
    }
    // 9. If mode is sync, then
    //   a. Let B be AgentCanSuspend().
    //   b. If B is false, throw a TypeError exception.
    if matches!(mode, WaitMode::Sync) && !Isolate::allow_atomics_wait(isolate) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string(
                    Isolate::factory(isolate),
                    MessageTemplate::AtomicsOperationNotAllowed,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Atomics.wait".as_ptr(),
                        AllocationType::Young,
                    ),
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let array_buffer =
        DirectHandle::<JSArrayBuffer>::from_handle(JSTypedArray::get_buffer(sta.arrow().arrow().arrow(), isolate));
    if JSTypedArray::type_(sta.arrow().arrow().arrow()) == EXTERNAL_BIGINT64_ARRAY {
        FutexEmulation::wait_js64(
            isolate,
            mode,
            array_buffer,
            get_address64(i, JSArrayBufferView::byte_offset(sta.arrow().arrow().arrow() as *const JSArrayBufferView)),
            BigInt::as_int64(
                cast::<Handle<Object>, Handle<BigInt>, BigInt, Object>(value).arrow().arrow(),
                std::ptr::null_mut::<bool>(),
            ),
            timeout_number,
        )
    } else {
        FutexEmulation::wait_js32(
            isolate,
            mode,
            array_buffer,
            get_address32(i, JSArrayBufferView::byte_offset(sta.arrow().arrow().arrow() as *const JSArrayBufferView)),
            number_to_int32(value.deref_object()),
            timeout_number,
        )
    }
}

impl CppBuiltin {
    /// https://tc39.es/ecma262/#sec-atomics.wait
    /// Atomics.wait( typedArray, index, value, timeout )
    pub unsafe fn AtomicsWait(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma262/#sec-atomics.wait
        // Atomics.wait( typedArray, index, value, timeout )
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_atomics_wait(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_atomics_wait(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let array = args.at_or_undefined(isolate, 1);
    let index = args.at_or_undefined(isolate, 2);
    let value = args.at_or_undefined(isolate, 3);
    let timeout = args.at_or_undefined(isolate, 4);
    do_wait(isolate, WaitMode::Sync, array, index, value, timeout)
}

impl CppBuiltin {
    pub unsafe fn AtomicsWaitAsync(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_atomics_wait_async(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_atomics_wait_async(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let array = args.at_or_undefined(isolate, 1);
    let index = args.at_or_undefined(isolate, 2);
    let value = args.at_or_undefined(isolate, 3);
    let timeout = args.at_or_undefined(isolate, 4);
    Isolate::count_usage(isolate, UseCounterFeature::AtomicsWaitAsync);
    do_wait(isolate, WaitMode::Async, array, index, value, timeout)
}

#[inline(never)]
pub unsafe fn check_atomics_pause_iteration_number(
    isolate: *mut Isolate,
    iteration_number: DirectHandle<Object>,
) -> Maybe<bool> {
    // 1. If N is neither undefined nor an integral Number, throw a TypeError
    // exception.
    if is_number(iteration_number.deref_object()) {
        let iter = Object::number_value_object(iteration_number.deref_object());
        if isfinite_f64(iter) && rt::math::nearbyint(iter) == iter {
            return just_move::<bool>(true);
        }
    }
    Isolate::throw(
        isolate,
        TaggedObject::from_tagged_impl(
            Factory::new_error_js_function_string(
                Isolate::factory(isolate),
                DirectHandle::<JSFunction>::from_handle(Isolate::type_error_function(isolate)),
                MessageTemplate::ArgumentIsNotUndefinedOrInteger,
                FactoryBase::<Factory>::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    METHOD_NAME.p() as *const i8,
                    AllocationType::Young,
                ),
            )
            .deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
}

pub static METHOD_NAME: rt::Const<[i8; 14]> = rt::Const::new(rt::chars(b"Atomics.pause"));

impl CppBuiltin {
    /// https://tc39.es/proposal-atomics-microwait/
    pub unsafe fn AtomicsPause(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/proposal-atomics-microwait/
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_atomics_pause(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_atomics_pause(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let iteration_number = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1));
    Isolate::count_usage(isolate, UseCounterFeature::AtomicsPause);
    // 1. If N is neither undefined nor an integral Number, throw a TypeError
    // exception.
    if !is_undefined_object(iteration_number.deref_object()) && !is_smi_object(iteration_number.deref_object()) {
        if check_atomics_pause_iteration_number(isolate, iteration_number).is_empty() {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
    }
    // 2. If the execution environment of the ECMAScript implementation supports
    //    signaling to the operating system or CPU that the current executing code
    //    is in a spin-wait loop, such as executing a pause CPU instruction, send
    //    that signal. When N is not undefined, it determines the number of times
    //    that signal is sent. The number of times the signal is sent for an
    //    integral Number N is less than or equal to the number times it is sent
    //    for N + 1 if both N and N + 1 have the same sign.
    //
    // In the non-inlined version, JS call overhead is sufficiently expensive that
    // iterationNumber is not used to determine how many times YIELD_PROCESSOR is
    // performed.
    //
    // TODO(352359899): Try to estimate the call overhead and adjust the yield
    // count while taking iterationNumber into account.
    rt::pause();
    // 3. Return undefined.
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}
