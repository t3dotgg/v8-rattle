// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-sharedarraybuffer.cc

use crate::include::v8_maybe::{Just_bool_148, Just_usize, Maybe_bool, Maybe_f64, Maybe_usize, Nothing_usize, kNullMaybe};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__math::traits::{isfinite_f64, isnan_f64};
use crate::src::base::strong_alias::SharedFlag;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::globals::{
    allocation_type, kExternalBigInt64Array, kExternalFloat32Array, kExternalFloat64Array, kExternalInt32Array,
    kExternalUint8ClampedArray, kMaxUInt32,
};
use crate::src::common::message_template::message_template;
use crate::src::execution::futex_emulation::{FutexEmulation, FutexEmulation_WaitMode};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{
    DirectHandle_JSArrayBuffer, DirectHandle_JSFunction, DirectHandle_JSTypedArray, DirectHandle_Object, HandleScope,
    Handle_Object,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle_JSTypedArray;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::numbers::conversions::{NumberToInt32, TryNumberToSize};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::{Cast_BigInt_Object_Handle, Cast_JSTypedArray_Object_Handle};
use crate::src::objects::heap_object::IsJSTypedArray;
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSArrayBufferView, JSTypedArray};
use crate::src::objects::object_predicates::{IsNumber, IsSmi_Tagged_Object};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball_predicates::IsUndefined;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged_HeapNumber, Tagged_Object};
use crate::src::roots::roots::ReadOnlyRoots;

// https://tc39.es/ecma262/#sec-atomics.islockfree
#[inline]
pub unsafe fn AtomicIsLockFree(size: f64) -> bool {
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
    pub unsafe fn AtomicsIsLockFree(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_AtomicsIsLockFree(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_AtomicsIsLockFree(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut size = BuiltinArguments::atOrUndefined(&raw const args, isolate, 1);
    let isolate__ = isolate;
    if !Object::ToNumber_Object_Handle(isolate, size).To_Object(&raw mut size) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase_Factory::ToBoolean(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            AtomicIsLockFree(Object::NumberValue_Tagged_Object(size.op_deref())),
        )
        .op_deref()
        .base
        .base,
    )
}

pub unsafe fn ValidateIntegerTypedArray(
    isolate: *mut Isolate,
    object: Handle_Object,
    method_name: *const i8,
    only_int32_and_big_int64: bool,
) -> MaybeDirectHandle_JSTypedArray {
    if IsJSTypedArray(object.op_deref()) {
        let typed_array = DirectHandle_JSTypedArray::new_JSTypedArray(Cast_JSTypedArray_Object_Handle(
            object,
            SourceLocation::CurrentIfDebug(),
        ));
        if JSArrayBufferView::IsDetachedOrOutOfBounds(
            typed_array.op_arrow().op_arrow().op_arrow() as *const JSArrayBufferView
        ) {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_String_(
                        Isolate::factory(isolate__),
                        message_template::kTypedArrayValidateErrorOperation,
                        FactoryBase_Factory::NewStringFromAsciiChecked(
                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                            method_name,
                            allocation_type::kYoung,
                        ),
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle_JSTypedArray::new(kNullMaybe);
        }
        if only_int32_and_big_int64 {
            if JSTypedArray::type_(typed_array.op_arrow().op_arrow().op_arrow()) as i32 == kExternalInt32Array as i32
                || JSTypedArray::type_(typed_array.op_arrow().op_arrow().op_arrow()) as i32
                    == kExternalBigInt64Array as i32
            {
                return MaybeDirectHandle_JSTypedArray::new_JSTypedArray(typed_array);
            }
        } else if JSTypedArray::type_(typed_array.op_arrow().op_arrow().op_arrow()) as i32
            != kExternalFloat32Array as i32
            && JSTypedArray::type_(typed_array.op_arrow().op_arrow().op_arrow()) as i32 != kExternalFloat64Array as i32
            && JSTypedArray::type_(typed_array.op_arrow().op_arrow().op_arrow()) as i32
                != kExternalUint8ClampedArray as i32
        {
            return MaybeDirectHandle_JSTypedArray::new_JSTypedArray(typed_array);
        }
    }
    let isolate___2 = isolate;
    Isolate::Throw(
        isolate___2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewTypeError_Handle_Object(
                Isolate::factory(isolate___2),
                if only_int32_and_big_int64 {
                    message_template::kNotInt32OrBigInt64TypedArray
                } else {
                    message_template::kNotIntegerTypedArray
                },
                object,
            )
            .op_deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    MaybeDirectHandle_JSTypedArray::new(kNullMaybe)
}

pub unsafe fn ValidateAtomicAccess(
    isolate: *mut Isolate,
    typed_array: DirectHandle_JSTypedArray,
    request_index: Handle_Object,
) -> Maybe_usize {
    let typed_array_length = JSTypedArray::GetLength(typed_array.op_arrow().op_arrow().op_arrow());
    let mut access_index_obj = DirectHandle_Object::new();
    if !Object::ToIndex_Object_Handle(isolate, request_index, message_template::kInvalidAtomicAccessIndex)
        .To_Object_DirectHandle_Object_ptr(&raw mut access_index_obj)
    {
        return Maybe_usize::new_NullMaybeType(kNullMaybe);
    }
    let mut access_index: usize = 0;
    if !TryNumberToSize(access_index_obj.op_deref(), &raw mut access_index) || access_index >= typed_array_length {
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_DirectHandle_Object(
                    Isolate::factory(isolate),
                    message_template::kInvalidAtomicAccessIndex,
                    access_index_obj,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Nothing_usize();
    }
    Just_usize(access_index)
}

#[inline]
pub unsafe fn GetAddress64(index: usize, byte_offset: usize) -> usize { (index << 3).wrapping_add(byte_offset) }

#[inline]
pub unsafe fn GetAddress32(index: usize, byte_offset: usize) -> usize { (index << 2).wrapping_add(byte_offset) }

impl CppBuiltin {
    pub unsafe fn AtomicsNotify(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_AtomicsNotify(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_AtomicsNotify(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    // TODO(clemensb): This builtin only allocates (an exception) in the case of
    // an error; we could try to avoid allocating the HandleScope in the non-error
    // case.
    let _scope = rt::scoped(HandleScope::new(isolate));
    let array = BuiltinArguments::atOrUndefined(&raw const args, isolate, 1);
    let index = BuiltinArguments::atOrUndefined(&raw const args, isolate, 2);
    let count = BuiltinArguments::atOrUndefined(&raw const args, isolate, 3);
    let mut sta = DirectHandle_JSTypedArray::new();
    let isolate__ = isolate;
    if !ValidateIntegerTypedArray(isolate, array, c"Atomics.notify".as_ptr(), true).To_JSTypedArray(&raw mut sta) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    // 2. Let i be ? ValidateAtomicAccess(typedArray, index).
    let maybe_index = ValidateAtomicAccess(isolate, sta, index);
    if maybe_index.IsNothing() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    let i = Maybe_usize::FromJust(&raw const maybe_index);
    // 3. If count is undefined, let c be +∞.
    // 4. Else,
    //   a. Let intCount be ? ToInteger(count).
    //   b. Let c be max(intCount, 0).
    let mut c: u32 = 0;
    if IsUndefined(count.op_deref()) {
        c = kMaxUInt32;
    } else {
        let mut count_double = 0.0f64;
        let isolate___2 = isolate;
        if !Maybe_f64::To(&Object::IntegerValue_Object_Handle(isolate, count), &raw mut count_double) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
            );
        }
        if count_double < 0.0 {
            count_double = 0.0;
        } else if count_double > kMaxUInt32 as f64 {
            count_double = kMaxUInt32 as f64;
        }
        c = rt::f64_to_u32(count_double);
    }
    // 10. If IsSharedArrayBuffer(buffer) is false, return 0.
    let array_buffer = DirectHandle_JSArrayBuffer::new_JSArrayBuffer(JSTypedArray::GetBuffer(
        sta.op_arrow().op_arrow().op_arrow(),
        isolate,
    ));
    if !*SharedFlag::to_bool_ref(&JSArrayBuffer::is_shared(array_buffer.op_arrow().op_arrow().op_arrow())) {
        return Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base);
    }
    // Steps 11-17 performed in FutexEmulation::Wake.
    let mut wake_addr: usize = 0;
    if JSTypedArray::type_(sta.op_arrow().op_arrow().op_arrow()) as i32 == kExternalBigInt64Array as i32 {
        wake_addr = GetAddress64(
            i,
            JSArrayBufferView::byte_offset(sta.op_arrow().op_arrow().op_arrow() as *const JSArrayBufferView),
        );
    } else {
        wake_addr = GetAddress32(
            i,
            JSArrayBufferView::byte_offset(sta.op_arrow().op_arrow().op_arrow() as *const JSArrayBufferView),
        );
    }
    let num_waiters_woken = FutexEmulation::Wake_Tagged_JSArrayBuffer(array_buffer.op_deref(), wake_addr, c);
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(num_waiters_woken).base)
}

pub unsafe fn DoWait(
    isolate: *mut Isolate,
    mode: FutexEmulation_WaitMode,
    array: Handle_Object,
    index: Handle_Object,
    mut value: Handle_Object,
    mut timeout: Handle_Object,
) -> Tagged_Object {
    // 1. Let buffer be ? ValidateIntegerTypedArray(typedArray, true).
    let mut sta = DirectHandle_JSTypedArray::new();
    let isolate__ = isolate;
    if !ValidateIntegerTypedArray(isolate, array, c"Atomics.wait".as_ptr(), true).To_JSTypedArray(&raw mut sta) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    // 2. If IsSharedArrayBuffer(buffer) is false, throw a TypeError exception.
    if !*SharedFlag::to_bool_ref(&JSArrayBuffer::is_shared(
        JSTypedArray::GetBuffer(sta.op_arrow().op_arrow().op_arrow(), isolate).op_arrow().op_arrow(),
    )) {
        let isolate___2 = isolate;
        return Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_Object(
                    Isolate::factory(isolate___2),
                    message_template::kNotSharedTypedArray,
                    array,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // 3. Let i be ? ValidateAtomicAccess(typedArray, index).
    let maybe_index = ValidateAtomicAccess(isolate, sta, index);
    if maybe_index.IsNothing() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    let i = Maybe_usize::FromJust(&raw const maybe_index);
    // 4. Let arrayTypeName be typedArray.[[TypedArrayName]].
    // 5. If arrayTypeName is "BigInt64Array", let v be ? ToBigInt64(value).
    // 6. Otherwise, let v be ? ToInt32(value).
    if JSTypedArray::type_(sta.op_arrow().op_arrow().op_arrow()) as i32 == kExternalBigInt64Array as i32 {
        let isolate___3 = isolate;
        if !BigInt::FromObject_Handle(isolate, value).To_Object(&raw mut value) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
            );
        }
    } else {
        let isolate___4 = isolate;
        if !Object::ToInt32_Object_Handle(isolate, value).To_Object(&raw mut value) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___4).exception().base.base.base,
            );
        }
    }
    // 7. Let q be ? ToNumber(timeout).
    // 8. If q is NaN, let t be +∞, else let t be max(q, 0).
    let mut timeout_number = 0.0f64;
    if IsUndefined(timeout.op_deref()) {
        timeout_number = Object::NumberValue_Tagged_HeapNumber(Tagged_HeapNumber::new_ReadOnly_HeapNumber(
            ReadOnlyRoots::new_Isolate_ptr(isolate).infinity_value(),
        ));
    } else {
        let isolate___5 = isolate;
        if !Object::ToNumber_Object_Handle(isolate, timeout).To_Object(&raw mut timeout) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___5).exception().base.base.base,
            );
        }
        timeout_number = Object::NumberValue_Tagged_Object(timeout.op_deref());
        if isnan_f64(timeout_number) {
            timeout_number = Object::NumberValue_Tagged_HeapNumber(Tagged_HeapNumber::new_ReadOnly_HeapNumber(
                ReadOnlyRoots::new_Isolate_ptr(isolate).infinity_value(),
            ));
        } else if timeout_number < 0.0 {
            timeout_number = 0.0;
        }
    }
    // 9. If mode is sync, then
    //   a. Let B be AgentCanSuspend().
    //   b. If B is false, throw a TypeError exception.
    if mode as i32 == FutexEmulation::kSync as i32 && !Isolate::allow_atomics_wait(isolate) {
        let isolate___6 = isolate;
        return Isolate::Throw(
            isolate___6,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate___6),
                    message_template::kAtomicsOperationNotAllowed,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Atomics.wait".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let array_buffer = DirectHandle_JSArrayBuffer::new_JSArrayBuffer(JSTypedArray::GetBuffer(
        sta.op_arrow().op_arrow().op_arrow(),
        isolate,
    ));
    if JSTypedArray::type_(sta.op_arrow().op_arrow().op_arrow()) as i32 == kExternalBigInt64Array as i32 {
        FutexEmulation::WaitJs64(
            isolate,
            mode,
            array_buffer,
            GetAddress64(
                i,
                JSArrayBufferView::byte_offset(sta.op_arrow().op_arrow().op_arrow() as *const JSArrayBufferView),
            ),
            BigInt::AsInt64(
                Cast_BigInt_Object_Handle(value, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow(),
                std::ptr::null_mut::<bool>(),
            ),
            timeout_number,
        )
    } else {
        FutexEmulation::WaitJs32(
            isolate,
            mode,
            array_buffer,
            GetAddress32(
                i,
                JSArrayBufferView::byte_offset(sta.op_arrow().op_arrow().op_arrow() as *const JSArrayBufferView),
            ),
            NumberToInt32(value.op_deref()),
            timeout_number,
        )
    }
}

impl CppBuiltin {
    pub unsafe fn AtomicsWait(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_AtomicsWait(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_AtomicsWait(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let array = BuiltinArguments::atOrUndefined(&raw const args, isolate, 1);
    let index = BuiltinArguments::atOrUndefined(&raw const args, isolate, 2);
    let value = BuiltinArguments::atOrUndefined(&raw const args, isolate, 3);
    let timeout = BuiltinArguments::atOrUndefined(&raw const args, isolate, 4);
    DoWait(isolate, FutexEmulation::kSync, array, index, value, timeout)
}

impl CppBuiltin {
    pub unsafe fn AtomicsWaitAsync(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_AtomicsWaitAsync(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_AtomicsWaitAsync(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let array = BuiltinArguments::atOrUndefined(&raw const args, isolate, 1);
    let index = BuiltinArguments::atOrUndefined(&raw const args, isolate, 2);
    let value = BuiltinArguments::atOrUndefined(&raw const args, isolate, 3);
    let timeout = BuiltinArguments::atOrUndefined(&raw const args, isolate, 4);
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kAtomicsWaitAsync);
    DoWait(isolate, FutexEmulation::kAsync, array, index, value, timeout)
}

#[inline(never)]
pub unsafe fn CheckAtomicsPauseIterationNumber(
    isolate: *mut Isolate,
    iteration_number: DirectHandle_Object,
) -> Maybe_bool {
    // 1. If N is neither undefined nor an integral Number, throw a TypeError
    // exception.
    if IsNumber(iteration_number.op_deref()) {
        let iter = Object::NumberValue_Tagged_Object(iteration_number.op_deref());
        if isfinite_f64(iter) && rt::math::nearbyint(iter) == iter {
            return Just_bool_148(true);
        }
    }
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewError_Handle_String_(
                Isolate::factory(isolate__),
                DirectHandle_JSFunction::new_JSFunction(Isolate::type_error_function(isolate)),
                message_template::kArgumentIsNotUndefinedOrInteger,
                FactoryBase_Factory::NewStringFromAsciiChecked(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    CheckAtomicsPauseIterationNumber_method_name.p() as *const i8,
                    allocation_type::kYoung,
                ),
            )
            .op_deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    Maybe_bool::new_NullMaybeType(kNullMaybe)
}

pub static CheckAtomicsPauseIterationNumber_method_name: rt::Const<[i8; 14]> =
    rt::Const::new(rt::chars(b"Atomics.pause"));

impl CppBuiltin {
    pub unsafe fn AtomicsPause(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_AtomicsPause(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_AtomicsPause(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let iteration_number =
        DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kAtomicsPause);
    // 1. If N is neither undefined nor an integral Number, throw a TypeError
    // exception.
    if !IsUndefined(iteration_number.op_deref()) && !IsSmi_Tagged_Object(iteration_number.op_deref()) {
        if CheckAtomicsPauseIterationNumber(isolate, iteration_number).IsEmpty() {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
            );
        }
    }
    rt::pause();
    // 3. Return undefined.
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}
