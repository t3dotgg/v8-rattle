// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-sharedarraybuffer.cc

use crate::include::v8_maybe::{Maybe, kNullMaybe, v8_Just_T_140_d378b, v8_Just_T_148_b0ff5, v8_Nothing_135_11e2f};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__math::traits::{isfinite_f64, isnan_f64};
use crate::opaque::SharedFlagTag;
use crate::src::base::strong_alias::StrongAlias;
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
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::numbers::conversions::{NumberToInt32, TryNumberToSize};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::internal_Cast_T_SourceLocation_520_d4b93;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::IsJSTypedArray;
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSArrayBufferView, JSTypedArray};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::object_predicates::{IsNumber, IsSmi_Tagged_Object};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball_predicates::IsUndefined;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::roots::roots::ReadOnlyRoots;

// See builtins-arraybuffer.cc for implementations of
// SharedArrayBuffer.prototype.byteLength and SharedArrayBuffer.prototype.slice

/// https://tc39.es/ecma262/#sec-atomics.islockfree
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
    /// https://tc39.es/ecma262/#sec-atomics.islockfree
    pub unsafe fn AtomicsIsLockFree(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma262/#sec-atomics.islockfree
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_AtomicsIsLockFree(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_AtomicsIsLockFree(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut size = args.atOrUndefined(isolate, 1);
    let isolate_2 = isolate;
    if !Object::ToNumber_Object_Handle(isolate, size).internal_To_T_const_80_6436d::<Object>(&raw mut size) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase::<Factory>::internal_ToBoolean_bool_3796a(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            AtomicIsLockFree(Object::NumberValue_Tagged_Object(size.internal_op_deref_const_2e33d())),
        )
        .internal_op_deref_const_a21ff()
        .base
        .base,
    )
}

/// https://tc39.es/ecma262/#sec-validatesharedintegertypedarray
pub unsafe fn ValidateIntegerTypedArray(
    isolate: *mut Isolate,
    object: Handle<Object>,
    method_name: *const i8,
    only_int32_and_big_int64: bool,
) -> MaybeDirectHandle<JSTypedArray> {
    if IsJSTypedArray(object.internal_op_deref_const_2e33d()) {
        let typed_array =
            DirectHandle::<JSTypedArray>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                Object,
                JSTypedArray,
            >(
                object, SourceLocation::CurrentIfDebug()
            ));
        if JSArrayBufferView::IsDetachedOrOutOfBounds(
            typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
        ) {
            let isolate_2 = isolate;
            Isolate::Throw(
                isolate_2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                        Isolate::factory(isolate_2),
                        message_template::kTypedArrayValidateErrorOperation,
                        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            method_name,
                            allocation_type::kYoung,
                        ),
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<JSTypedArray>::new_NullMaybeType(kNullMaybe);
        }
        if only_int32_and_big_int64 {
            if JSTypedArray::type_(typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                == kExternalInt32Array
                || JSTypedArray::type_(typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                    == kExternalBigInt64Array
            {
                return MaybeDirectHandle::<JSTypedArray>::new_T_259::<JSTypedArray>(typed_array);
            }
        } else if JSTypedArray::type_(typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            != kExternalFloat32Array
            && JSTypedArray::type_(typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                != kExternalFloat64Array
            && JSTypedArray::type_(typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                != kExternalUint8ClampedArray
        {
            return MaybeDirectHandle::<JSTypedArray>::new_T_259::<JSTypedArray>(typed_array);
        }
    }
    let isolate_3 = isolate;
    Isolate::Throw(
        isolate_3,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewTypeError_Handle_Object(
                Isolate::factory(isolate_3),
                if only_int32_and_big_int64 {
                    message_template::kNotInt32OrBigInt64TypedArray
                } else {
                    message_template::kNotIntegerTypedArray
                },
                object,
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    MaybeDirectHandle::<JSTypedArray>::new_NullMaybeType(kNullMaybe)
}

/// https://tc39.es/ecma262/#sec-validateatomicaccess
/// ValidateAtomicAccess( typedArray, requestIndex )
pub unsafe fn ValidateAtomicAccess(
    isolate: *mut Isolate,
    typed_array: DirectHandle<JSTypedArray>,
    request_index: Handle<Object>,
) -> Maybe<usize> {
    let typed_array_length = JSTypedArray::GetLength(typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let mut access_index_obj = DirectHandle::<Object>::new();
    if !Object::ToIndex_Object_Handle(isolate, request_index, message_template::kInvalidAtomicAccessIndex)
        .internal_To_T_const_85_50569(&raw mut access_index_obj)
    {
        return Maybe::<usize>::v8_new_NullMaybeType_86f7c(kNullMaybe);
    }
    let mut access_index: usize = 0;
    if !TryNumberToSize(access_index_obj.internal_op_deref_const_1a7e3(), &raw mut access_index)
        || access_index >= typed_array_length
    {
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_DirectHandle_Object(
                    Isolate::factory(isolate),
                    message_template::kInvalidAtomicAccessIndex,
                    access_index_obj,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return v8_Nothing_135_11e2f();
    }
    v8_Just_T_140_d378b::<usize>(access_index)
}

#[inline]
pub unsafe fn GetAddress64(index: usize, byte_offset: usize) -> usize { (index << 3).wrapping_add(byte_offset) }

#[inline]
pub unsafe fn GetAddress32(index: usize, byte_offset: usize) -> usize { (index << 2).wrapping_add(byte_offset) }

impl CppBuiltin {
    /// https://tc39.es/ecma262/#sec-atomics.notify
    /// Atomics.notify( typedArray, index, count )
    pub unsafe fn AtomicsNotify(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma262/#sec-atomics.notify
        // Atomics.notify( typedArray, index, count )
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_AtomicsNotify(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_AtomicsNotify(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    // TODO(clemensb): This builtin only allocates (an exception) in the case of
    // an error; we could try to avoid allocating the HandleScope in the non-error
    // case.
    let _scope = rt::scoped(HandleScope::new(isolate));
    let array = args.atOrUndefined(isolate, 1);
    let index = args.atOrUndefined(isolate, 2);
    let count = args.atOrUndefined(isolate, 3);
    let mut sta = DirectHandle::<JSTypedArray>::new();
    let isolate_2 = isolate;
    if !ValidateIntegerTypedArray(isolate, array, c"Atomics.notify".as_ptr(), true)
        .internal_To_T_const_289_0bbc7(&raw mut sta)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    // 2. Let i be ? ValidateAtomicAccess(typedArray, index).
    let maybe_index = ValidateAtomicAccess(isolate, sta, index);
    if maybe_index.v8_IsNothing_const_179c1() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    let i = Maybe::<usize>::v8_FromJust_const_fc48b(&raw const maybe_index);
    // 3. If count is undefined, let c be +∞.
    // 4. Else,
    //   a. Let intCount be ? ToInteger(count).
    //   b. Let c be max(intCount, 0).
    let c: u32 = if IsUndefined(count.internal_op_deref_const_2e33d()) {
        kMaxUInt32
    } else {
        let mut count_double = 0.0f64;
        let isolate_3 = isolate;
        if !Maybe::<f64>::v8_To_T_const_78c1d(
            &Object::IntegerValue_Object_Handle(isolate, count),
            &raw mut count_double,
        ) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
            );
        }
        if count_double < 0.0 {
            count_double = 0.0;
        } else if count_double > kMaxUInt32 as f64 {
            count_double = kMaxUInt32 as f64;
        }
        rt::f64_to_u32(count_double)
    };
    // Steps 5-9 performed in FutexEmulation::Wake.

    // 10. If IsSharedArrayBuffer(buffer) is false, return 0.
    let array_buffer = DirectHandle::<JSArrayBuffer>::internal_new_T_674_f08ef(JSTypedArray::GetBuffer(
        sta.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        isolate,
    ));
    if !*StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&JSArrayBuffer::is_shared(
        array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
    )) {
        return Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base);
    }
    // Steps 11-17 performed in FutexEmulation::Wake.
    let wake_addr: usize =
        if JSTypedArray::type_(sta.op_arrow().internal_op_arrow_const_e867b().op_arrow()) == kExternalBigInt64Array {
            GetAddress64(
                i,
                JSArrayBufferView::byte_offset(
                    sta.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
                ),
            )
        } else {
            GetAddress32(
                i,
                JSArrayBufferView::byte_offset(
                    sta.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
                ),
            )
        };
    let num_waiters_woken =
        FutexEmulation::Wake_Tagged_JSArrayBuffer(array_buffer.internal_op_deref_const_6bcd5(), wake_addr, c);
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(num_waiters_woken).base)
}

pub unsafe fn DoWait(
    isolate: *mut Isolate,
    mode: FutexEmulation_WaitMode,
    array: Handle<Object>,
    index: Handle<Object>,
    mut value: Handle<Object>,
    mut timeout: Handle<Object>,
) -> Tagged_Object {
    // 1. Let buffer be ? ValidateIntegerTypedArray(typedArray, true).
    let mut sta = DirectHandle::<JSTypedArray>::new();
    let isolate_2 = isolate;
    if !ValidateIntegerTypedArray(isolate, array, c"Atomics.wait".as_ptr(), true)
        .internal_To_T_const_289_0bbc7(&raw mut sta)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    // 2. If IsSharedArrayBuffer(buffer) is false, throw a TypeError exception.
    if !*StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&JSArrayBuffer::is_shared(
        JSTypedArray::GetBuffer(sta.op_arrow().internal_op_arrow_const_e867b().op_arrow(), isolate)
            .internal_op_arrow_const_e867b()
            .op_arrow(),
    )) {
        let isolate_3 = isolate;
        return Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_Object(
                    Isolate::factory(isolate_3),
                    message_template::kNotSharedTypedArray,
                    array,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // 3. Let i be ? ValidateAtomicAccess(typedArray, index).
    let maybe_index = ValidateAtomicAccess(isolate, sta, index);
    if maybe_index.v8_IsNothing_const_179c1() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    let i = Maybe::<usize>::v8_FromJust_const_fc48b(&raw const maybe_index);
    // 4. Let arrayTypeName be typedArray.[[TypedArrayName]].
    // 5. If arrayTypeName is "BigInt64Array", let v be ? ToBigInt64(value).
    // 6. Otherwise, let v be ? ToInt32(value).
    if JSTypedArray::type_(sta.op_arrow().internal_op_arrow_const_e867b().op_arrow()) == kExternalBigInt64Array {
        let isolate_4 = isolate;
        if !BigInt::FromObject_Handle(isolate, value).internal_To_T_const_80_6436d::<Object>(&raw mut value) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
            );
        }
    } else {
        let isolate_5 = isolate;
        if !Object::ToInt32_Object_Handle(isolate, value).internal_To_T_const_80_6436d::<Object>(&raw mut value) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_5).exception().base.base.base,
            );
        }
    }
    // 7. Let q be ? ToNumber(timeout).
    // 8. If q is NaN, let t be +∞, else let t be max(q, 0).
    let mut timeout_number: f64;
    if IsUndefined(timeout.internal_op_deref_const_2e33d()) {
        timeout_number = Object::NumberValue_Tagged_HeapNumber(
            internal_Tagged_c3d49::<HeapNumber, Tagged_HeapObject>::internal_new_T_768_ad19d::<HeapNumber>(
                ReadOnlyRoots::new_Isolate_ptr(isolate).infinity_value(),
            ),
        );
    } else {
        let isolate_6 = isolate;
        if !Object::ToNumber_Object_Handle(isolate, timeout).internal_To_T_const_80_6436d::<Object>(&raw mut timeout) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_6).exception().base.base.base,
            );
        }
        timeout_number = Object::NumberValue_Tagged_Object(timeout.internal_op_deref_const_2e33d());
        if isnan_f64(timeout_number) {
            timeout_number = Object::NumberValue_Tagged_HeapNumber(internal_Tagged_c3d49::<
                HeapNumber,
                Tagged_HeapObject,
            >::internal_new_T_768_ad19d::<HeapNumber>(
                ReadOnlyRoots::new_Isolate_ptr(isolate).infinity_value(),
            ));
        } else if timeout_number < 0.0 {
            timeout_number = 0.0;
        }
    }
    // 9. If mode is sync, then
    //   a. Let B be AgentCanSuspend().
    //   b. If B is false, throw a TypeError exception.
    if mode == FutexEmulation::kSync && !Isolate::allow_atomics_wait(isolate) {
        let isolate_7 = isolate;
        return Isolate::Throw(
            isolate_7,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_7),
                    message_template::kAtomicsOperationNotAllowed,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Atomics.wait".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let array_buffer = DirectHandle::<JSArrayBuffer>::internal_new_T_674_f08ef(JSTypedArray::GetBuffer(
        sta.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        isolate,
    ));
    if JSTypedArray::type_(sta.op_arrow().internal_op_arrow_const_e867b().op_arrow()) == kExternalBigInt64Array {
        FutexEmulation::WaitJs64(
            isolate,
            mode,
            array_buffer,
            GetAddress64(
                i,
                JSArrayBufferView::byte_offset(
                    sta.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
                ),
            ),
            BigInt::AsInt64(
                internal_Cast_T_SourceLocation_520_d4b93::<Object, BigInt>(value, SourceLocation::CurrentIfDebug())
                    .internal_op_arrow_const_e867b()
                    .op_arrow(),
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
                JSArrayBufferView::byte_offset(
                    sta.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
                ),
            ),
            NumberToInt32(value.internal_op_deref_const_2e33d()),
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
        Builtin_Impl_AtomicsWait(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_AtomicsWait(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let array = args.atOrUndefined(isolate, 1);
    let index = args.atOrUndefined(isolate, 2);
    let value = args.atOrUndefined(isolate, 3);
    let timeout = args.atOrUndefined(isolate, 4);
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
    let array = args.atOrUndefined(isolate, 1);
    let index = args.atOrUndefined(isolate, 2);
    let value = args.atOrUndefined(isolate, 3);
    let timeout = args.atOrUndefined(isolate, 4);
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kAtomicsWaitAsync);
    DoWait(isolate, FutexEmulation::kAsync, array, index, value, timeout)
}

#[inline(never)]
pub unsafe fn CheckAtomicsPauseIterationNumber(
    isolate: *mut Isolate,
    iteration_number: DirectHandle<Object>,
) -> Maybe<bool> {
    // 1. If N is neither undefined nor an integral Number, throw a TypeError
    // exception.
    if IsNumber(iteration_number.internal_op_deref_const_1a7e3()) {
        let iter = Object::NumberValue_Tagged_Object(iteration_number.internal_op_deref_const_1a7e3());
        if isfinite_f64(iter) && rt::math::nearbyint(iter) == iter {
            return v8_Just_T_148_b0ff5::<bool>(true);
        }
    }
    let isolate_2 = isolate;
    Isolate::Throw(
        isolate_2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewError_Handle_String_(
                Isolate::factory(isolate_2),
                DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::type_error_function(isolate)),
                message_template::kArgumentIsNotUndefinedOrInteger,
                FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    CheckAtomicsPauseIterationNumber_method_name.p() as *const i8,
                    allocation_type::kYoung,
                ),
            )
            .internal_op_deref_const_6bcd5()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe)
}

pub static CheckAtomicsPauseIterationNumber_method_name: rt::Const<[i8; 14]> =
    rt::Const::new(rt::chars(b"Atomics.pause"));

impl CppBuiltin {
    /// https://tc39.es/proposal-atomics-microwait/
    pub unsafe fn AtomicsPause(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/proposal-atomics-microwait/
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_AtomicsPause(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_AtomicsPause(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let iteration_number = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kAtomicsPause);
    // 1. If N is neither undefined nor an integral Number, throw a TypeError
    // exception.
    if !IsUndefined(iteration_number.internal_op_deref_const_1a7e3())
        && !IsSmi_Tagged_Object(iteration_number.internal_op_deref_const_1a7e3())
    {
        if CheckAtomicsPauseIterationNumber(isolate, iteration_number).v8_IsEmpty_const_ccf13() {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
            );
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
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}
