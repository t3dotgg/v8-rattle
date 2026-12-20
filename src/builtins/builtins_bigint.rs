// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-bigint.cc

use crate::include::v8_maybe::{Maybe, kNullMaybe};
use crate::include::v8_source_location::SourceLocation;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::globals::{allocation_type, kThrowOnError, to_primitive_hint};
use crate::src::common::message_template::message_template;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, internal_handle_T_Isolate_ptr_72_3c72b};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_d4b93, internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::heap_object::{IsBigInt, IsJSPrimitiveWrapper, IsJSReceiver};
use crate::src::objects::intl_objects::Intl;
use crate::src::objects::js_objects::{JSPrimitiveWrapper, JSReceiver};
use crate::src::objects::object_predicates::IsNumber;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball_predicates::{IsUndefined, IsUndefined_Tagged_HeapObject};
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::Tagged_Object;
use crate::src::objects::union::JSAny;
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
    if !IsUndefined_Tagged_HeapObject(args.new_target().internal_op_deref_const_34859()) {
        // [[Construct]]
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<InternalizedString>(
                    Isolate::factory(isolate_2),
                    message_template::kNotConstructor,
                    FactoryBase::<Factory>::internal_BigInt_string_e2e96(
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
    }
    // [[Call]]
    let mut value = args.atOrUndefined(isolate, 1);
    if IsJSReceiver(value.internal_op_deref_const_2e33d()) {
        let isolate_3 = isolate;
        if !JSReceiver::ToPrimitive_Handle(
            isolate,
            internal_Cast_T_SourceLocation_520_d4b93::<Object, JSReceiver>(value, SourceLocation::CurrentIfDebug()),
            to_primitive_hint::kNumber,
        )
        .internal_To_T_const_80_722a3(&raw mut value)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
            );
        }
    }
    if IsNumber(value.internal_op_deref_const_2e33d()) {
        let mut result = Handle::<BigInt>::new();
        let isolate_4 = isolate;
        if !BigInt::FromNumber(isolate, DirectHandle::<Object>::internal_new_T_674_f08ef(value))
            .internal_To_T_const_80_722a3(&raw mut result)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
            );
        }
        Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_a21ff().base.base)
    } else {
        let mut result_2 = Handle::<BigInt>::new();
        let isolate_5 = isolate;
        if !BigInt::FromObject_Handle(isolate, value).internal_To_T_const_80_722a3(&raw mut result_2) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_5).exception().base.base.base,
            );
        }
        Tagged_Object::new_TaggedImpl_1_usize(result_2.internal_op_deref_const_a21ff().base.base)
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
    let bits_obj = args.atOrUndefined(isolate, 1);
    let bigint_obj = args.atOrUndefined(isolate, 2);
    let mut bits = DirectHandle::<Object>::new();
    let isolate_2 = isolate;
    if !Object::ToIndex_Object_Handle(isolate, bits_obj, message_template::kInvalidIndex)
        .internal_To_T_const_85_50569(&raw mut bits)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    let mut bigint = DirectHandle::<BigInt>::new();
    let isolate_3 = isolate;
    if !BigInt::FromObject_Handle(isolate, bigint_obj).internal_To_T_const_85_50569(&raw mut bigint) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    let mut result = DirectHandle::<BigInt>::new();
    let isolate_4 = isolate;
    if !BigInt::AsUintN(
        isolate,
        rt::f64_to_usize(Object::NumberValue_Tagged_Object(bits.internal_op_deref_const_1a7e3())),
        bigint,
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn BigIntAsIntN(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_BigIntAsIntN(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_BigIntAsIntN(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let bits_obj = args.atOrUndefined(isolate, 1);
    let bigint_obj = args.atOrUndefined(isolate, 2);
    let mut bits = DirectHandle::<Object>::new();
    let isolate_2 = isolate;
    if !Object::ToIndex_Object_Handle(isolate, bits_obj, message_template::kInvalidIndex)
        .internal_To_T_const_85_50569(&raw mut bits)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    let mut bigint = DirectHandle::<BigInt>::new();
    let isolate_3 = isolate;
    if !BigInt::FromObject_Handle(isolate, bigint_obj).internal_To_T_const_85_50569(&raw mut bigint) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        BigInt::AsIntN(
            isolate,
            rt::f64_to_usize(Object::NumberValue_Tagged_Object(bits.internal_op_deref_const_1a7e3())),
            bigint,
        )
        .internal_op_deref_const_6bcd5()
        .base
        .base,
    )
}

pub unsafe fn ThisBigIntValue(isolate: *mut Isolate, value: Handle<Object>, caller: *const i8) -> MaybeHandle<BigInt> {
    // 1. If Type(value) is BigInt, return value.
    if IsBigInt(value.internal_op_deref_const_2e33d()) {
        return MaybeHandle::<BigInt>::new_T_39::<BigInt>(internal_Cast_T_SourceLocation_520_d4b93::<Object, BigInt>(
            value,
            SourceLocation::CurrentIfDebug(),
        ));
    }
    // 2. If Type(value) is Object and value has a [[BigIntData]] internal slot:
    if IsJSPrimitiveWrapper(value.internal_op_deref_const_2e33d()) {
        // 2a. Assert: value.[[BigIntData]] is a BigInt value.
        // 2b. Return value.[[BigIntData]].
        let data = JSPrimitiveWrapper::value(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSPrimitiveWrapper>(
                value.internal_op_deref_const_2e33d(),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
        )
        .base;
        if IsBigInt(data) {
            return MaybeHandle::<BigInt>::new_T_39::<BigInt>(internal_handle_T_Isolate_ptr_72_3c72b::<BigInt>(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<BigInt>(data, SourceLocation::CurrentIfDebug()),
                isolate,
            ));
        }
    }
    // 3. Throw a TypeError exception.
    let isolate_2 = isolate;
    Isolate::Throw(
        isolate_2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, InternalizedString>(
                Isolate::factory(isolate_2),
                message_template::kNotGeneric,
                FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    caller,
                    allocation_type::kYoung,
                ),
                FactoryBase::<Factory>::internal_BigInt_string_e2e96(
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
    MaybeHandle::<BigInt>::new_NullMaybeType(kNullMaybe)
}

pub unsafe fn BigIntToStringImpl(
    receiver: Handle<Object>,
    radix: Handle<Object>,
    isolate: *mut Isolate,
    builtin_name: *const i8,
) -> Tagged_Object {
    // 1. Let x be ? thisBigIntValue(this value).
    let mut x = DirectHandle::<BigInt>::new();
    let isolate_2 = isolate;
    if !ThisBigIntValue(isolate, receiver, builtin_name).internal_To_T_const_85_50569(&raw mut x) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    // 2. If radix is not present, let radixNumber be 10.
    // 3. Else if radix is undefined, let radixNumber be 10.
    let mut radix_number: i32 = 10;
    if !IsUndefined(radix.internal_op_deref_const_2e33d()) {
        // 4. Else, let radixNumber be ? ToInteger(radix).
        let mut radix_double = 0.0f64;
        let isolate_3 = isolate;
        if !Maybe::<f64>::v8_To_T_const_78c1d(
            &Object::IntegerValue_Object_Handle(isolate, radix),
            &raw mut radix_double,
        ) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
            );
        }
        // 5. If radixNumber < 2 or radixNumber > 36, throw a RangeError exception.
        if radix_double < 2.0 || radix_double > 36.0 {
            let isolate_4 = isolate;
            return Isolate::Throw(
                isolate_4,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate_4), message_template::kToRadixFormatRange)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        radix_number = rt::f64_to_i32(radix_double);
    }
    // Return the String representation of this Number value using the radix
    // specified by radixNumber.
    let mut result = Handle::<String_>::new();
    let isolate_5 = isolate;
    if !BigInt::ToString(isolate, x, radix_number, kThrowOnError).internal_To_T_const_80_722a3(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_5).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_a21ff().base.base)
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
    let mut x = Handle::<BigInt>::new();
    let isolate_2 = isolate;
    if !ThisBigIntValue(isolate, Handle::<Object>::new_T_172::<JSAny>(args.receiver()), method_name)
        .internal_To_T_const_80_722a3(&raw mut x)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    let mut result = DirectHandle::<String_>::new();
    let isolate_3 = isolate;
    if !Intl::NumberToLocaleString(
        isolate,
        Handle::<Object>::new_T_172::<BigInt>(x),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
        method_name,
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn BigIntPrototypeToString(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_BigIntPrototypeToString(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_BigIntPrototypeToString(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let radix = args.atOrUndefined(isolate, 1);
    BigIntToStringImpl(
        Handle::<Object>::new_T_172::<JSAny>(args.receiver()),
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
    let mut result = Handle::<BigInt>::new();
    let isolate_2 = isolate;
    if !ThisBigIntValue(
        isolate,
        Handle::<Object>::new_T_172::<JSAny>(args.receiver()),
        c"BigInt.prototype.valueOf".as_ptr(),
    )
    .internal_To_T_const_80_722a3(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_a21ff().base.base)
}
