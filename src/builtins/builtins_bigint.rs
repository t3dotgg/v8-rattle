// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-bigint.cc

use crate::include::v8_maybe::{Maybe_f64, kNullMaybe};
use crate::include::v8_source_location::SourceLocation;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::globals::{allocation_type, kThrowOnError, to_primitive_hint};
use crate::src::common::message_template::message_template;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{
    DirectHandle_BigInt, DirectHandle_Object, DirectHandle_String_, HandleScope, Handle_BigInt, Handle_Object,
    Handle_String_, handle_BigInt,
};
use crate::src::handles::maybe_handles::MaybeHandle_BigInt;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::{
    Cast_BigInt_Object_Handle, Cast_BigInt_Object_Tagged, Cast_JSPrimitiveWrapper_Object_Tagged,
    Cast_JSReceiver_Object_Handle,
};
use crate::src::objects::heap_object::{IsBigInt, IsJSPrimitiveWrapper, IsJSReceiver};
use crate::src::objects::intl_objects::Intl;
use crate::src::objects::js_objects::{JSPrimitiveWrapper, JSReceiver};
use crate::src::objects::object_predicates::IsNumber;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball_predicates::{IsUndefined, IsUndefined_Tagged_HeapObject};
use crate::src::objects::tagged::Tagged_Object;
use crate::src::roots::roots::ReadOnlyRoots;

impl CppBuiltin {
    pub unsafe fn BigIntConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_BigIntConstructor(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_BigIntConstructor(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kBigInt);
    if !IsUndefined_Tagged_HeapObject(BuiltinArguments::new_target(&raw const args).op_deref()) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_InternalizedString(
                    Isolate::factory(isolate__),
                    message_template::kNotConstructor,
                    FactoryBase_Factory::BigInt_string(Isolate::factory(isolate) as *mut FactoryBase_Factory),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // [[Call]]
    let mut value = BuiltinArguments::atOrUndefined(&raw const args, isolate, 1);
    if IsJSReceiver(value.op_deref()) {
        let isolate___2 = isolate;
        if !JSReceiver::ToPrimitive_Handle(
            isolate,
            Cast_JSReceiver_Object_Handle(value, SourceLocation::CurrentIfDebug()),
            to_primitive_hint::kNumber,
        )
        .To_Object(&raw mut value)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
            );
        }
    }
    if IsNumber(value.op_deref()) {
        let mut result__ = Handle_BigInt::new();
        let isolate___3 = isolate;
        if !BigInt::FromNumber(isolate, DirectHandle_Object::new_Object(value)).To_BigInt(&raw mut result__) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
            );
        }
        Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
    } else {
        let mut result___2 = Handle_BigInt::new();
        let isolate___4 = isolate;
        if !BigInt::FromObject_Handle(isolate, value).To_BigInt(&raw mut result___2) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___4).exception().base.base.base,
            );
        }
        Tagged_Object::new_TaggedImpl_1_usize(result___2.op_deref().base.base)
    }
}

impl CppBuiltin {
    pub unsafe fn BigIntAsUintN(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_BigIntAsUintN(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_BigIntAsUintN(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let bits_obj = BuiltinArguments::atOrUndefined(&raw const args, isolate, 1);
    let bigint_obj = BuiltinArguments::atOrUndefined(&raw const args, isolate, 2);
    let mut bits = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !Object::ToIndex_Object_Handle(isolate, bits_obj, message_template::kInvalidIndex)
        .To_Object_DirectHandle_Object_ptr(&raw mut bits)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    let mut bigint = DirectHandle_BigInt::new();
    let isolate___2 = isolate;
    if !BigInt::FromObject_Handle(isolate, bigint_obj).To_BigInt_DirectHandle_BigInt_ptr(&raw mut bigint) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    let mut result__ = DirectHandle_BigInt::new();
    let isolate___3 = isolate;
    if !BigInt::AsUintN(isolate, rt::f64_to_usize(Object::NumberValue_Tagged_Object(bits.op_deref())), bigint)
        .To_BigInt(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn BigIntAsIntN(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_BigIntAsIntN(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_BigIntAsIntN(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let bits_obj = BuiltinArguments::atOrUndefined(&raw const args, isolate, 1);
    let bigint_obj = BuiltinArguments::atOrUndefined(&raw const args, isolate, 2);
    let mut bits = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !Object::ToIndex_Object_Handle(isolate, bits_obj, message_template::kInvalidIndex)
        .To_Object_DirectHandle_Object_ptr(&raw mut bits)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    let mut bigint = DirectHandle_BigInt::new();
    let isolate___2 = isolate;
    if !BigInt::FromObject_Handle(isolate, bigint_obj).To_BigInt_DirectHandle_BigInt_ptr(&raw mut bigint) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        BigInt::AsIntN(isolate, rt::f64_to_usize(Object::NumberValue_Tagged_Object(bits.op_deref())), bigint)
            .op_deref()
            .base
            .base,
    )
}

pub unsafe fn ThisBigIntValue(isolate: *mut Isolate, value: Handle_Object, caller: *const i8) -> MaybeHandle_BigInt {
    // 1. If Type(value) is BigInt, return value.
    if IsBigInt(value.op_deref()) {
        return MaybeHandle_BigInt::new_BigInt(Cast_BigInt_Object_Handle(value, SourceLocation::CurrentIfDebug()));
    }
    // 2. If Type(value) is Object and value has a [[BigIntData]] internal slot:
    if IsJSPrimitiveWrapper(value.op_deref()) {
        // 2a. Assert: value.[[BigIntData]] is a BigInt value.
        // 2b. Return value.[[BigIntData]].
        let data = JSPrimitiveWrapper::value(
            Cast_JSPrimitiveWrapper_Object_Tagged(value.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
        )
        .base;
        if IsBigInt(data) {
            return MaybeHandle_BigInt::new_BigInt(handle_BigInt(
                Cast_BigInt_Object_Tagged(data, SourceLocation::CurrentIfDebug()),
                isolate,
            ));
        }
    }
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewTypeError_Handle_String__6550(
                Isolate::factory(isolate__),
                message_template::kNotGeneric,
                FactoryBase_Factory::NewStringFromAsciiChecked(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    caller,
                    allocation_type::kYoung,
                ),
                FactoryBase_Factory::BigInt_string(Isolate::factory(isolate) as *mut FactoryBase_Factory),
            )
            .op_deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    MaybeHandle_BigInt::new_NullMaybeType(kNullMaybe)
}

pub unsafe fn BigIntToStringImpl(
    receiver: Handle_Object,
    radix: Handle_Object,
    isolate: *mut Isolate,
    builtin_name: *const i8,
) -> Tagged_Object {
    // 1. Let x be ? thisBigIntValue(this value).
    let mut x = DirectHandle_BigInt::new();
    let isolate__ = isolate;
    if !ThisBigIntValue(isolate, receiver, builtin_name).To_BigInt_DirectHandle_BigInt_ptr(&raw mut x) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    // 2. If radix is not present, let radixNumber be 10.
    // 3. Else if radix is undefined, let radixNumber be 10.
    let mut radix_number: i32 = 10;
    if !IsUndefined(radix.op_deref()) {
        // 4. Else, let radixNumber be ? ToInteger(radix).
        let mut radix_double = 0.0f64;
        let isolate___2 = isolate;
        if !Maybe_f64::To(&Object::IntegerValue_Object_Handle(isolate, radix), &raw mut radix_double) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
            );
        }
        // 5. If radixNumber < 2 or radixNumber > 36, throw a RangeError exception.
        if radix_double < 2.0 || radix_double > 36.0 {
            let isolate___3 = isolate;
            return Isolate::Throw(
                isolate___3,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate___3), message_template::kToRadixFormatRange)
                        .op_deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        radix_number = rt::f64_to_i32(radix_double);
    }
    let mut result__ = Handle_String_::new();
    let isolate___4 = isolate;
    if !BigInt::ToString(isolate, x, radix_number, kThrowOnError).To_String_(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___4).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn BigIntPrototypeToLocaleString(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_BigIntPrototypeToLocaleString(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_BigIntPrototypeToLocaleString(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let method_name: *const i8 = c"BigInt.prototype.toLocaleString".as_ptr();
    // 1. Let x be ? thisBigIntValue(this value).
    let mut x = Handle_BigInt::new();
    let isolate__ = isolate;
    if !ThisBigIntValue(isolate, Handle_Object::new_JSAny(BuiltinArguments::receiver(&raw const args)), method_name)
        .To_BigInt(&raw mut x)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    let mut result__ = DirectHandle_String_::new();
    let isolate___2 = isolate;
    if !Intl::NumberToLocaleString(
        isolate,
        Handle_Object::new_BigInt(x),
        DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1)),
        DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 2)),
        method_name,
    )
    .To_String_(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn BigIntPrototypeToString(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_BigIntPrototypeToString(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_BigIntPrototypeToString(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let radix = BuiltinArguments::atOrUndefined(&raw const args, isolate, 1);
    BigIntToStringImpl(
        Handle_Object::new_JSAny(BuiltinArguments::receiver(&raw const args)),
        radix,
        isolate,
        c"BigInt.prototype.toString".as_ptr(),
    )
}

impl CppBuiltin {
    pub unsafe fn BigIntPrototypeValueOf(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_BigIntPrototypeValueOf(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_BigIntPrototypeValueOf(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result__ = Handle_BigInt::new();
    let isolate__ = isolate;
    if !ThisBigIntValue(
        isolate,
        Handle_Object::new_JSAny(BuiltinArguments::receiver(&raw const args)),
        c"BigInt.prototype.valueOf".as_ptr(),
    )
    .To_BigInt(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}
