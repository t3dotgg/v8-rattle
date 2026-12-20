// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-reflect.cc

use crate::include::v8_maybe::{Maybe, v8_Just_T_148_b0ff5};
use crate::include::v8_source_location::SourceLocation;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::globals::{ShouldThrow, allocation_type, kDontThrow, store_origin};
use crate::src::common::message_template::message_template;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, HandleScope, direct_handle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::{TryCast_JSReceiver_Object_DirectHandle, internal_Cast_T_SourceLocation_520_cef79};
use crate::src::objects::elements_kind::TERMINAL_FAST_ELEMENTS_KIND;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::IsJSReceiver;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::keys::{KeyAccumulator, get_keys_conversion, key_collection_mode};
use crate::src::objects::lookup::{LookupIterator, PropertyKey};
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::property_details::ALL_PROPERTIES;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::objects::union::JSAny;
use crate::src::roots::roots::ReadOnlyRoots;

// -----------------------------------------------------------------------------
// ES6 section 26.1 The Reflect Object

// -----------------------------------------------------------------------------
// ES6 section 26.1 The Reflect Object

/// ES6 section 26.1.3 Reflect.defineProperty
pub unsafe fn Builtin_Impl_ReflectDefineProperty(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let target = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    let key = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(2));
    let attributes = args.at::<JSAny>(3);
    if !IsJSReceiver(target.internal_op_deref_const_1a7e3()) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_2),
                    message_template::kCalledOnNonObject,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Reflect.defineProperty".as_ptr(),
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
    let mut name = DirectHandle::<Name>::new();
    let isolate_3 = isolate;
    if !Object::ToName_DirectHandle(isolate, key).internal_To_T_const_289_0bbc7(&raw mut name) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    let mut desc = PropertyDescriptor::new();
    if !PropertyDescriptor::ToPropertyDescriptor(isolate, attributes, &raw mut desc) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    let result = JSReceiver::DefineOwnProperty(
        isolate,
        internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(target, SourceLocation::CurrentIfDebug()),
        DirectHandle::<Object>::new_T_669::<Name>(name),
        &raw mut desc,
        v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
    );
    if result.v8_IsEmpty_const_ccf13() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase::<Factory>::internal_ToBoolean_bool_3796a(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            Maybe::<bool>::v8_FromJust_const_fc48b(&raw const result),
        )
        .internal_op_deref_const_a21ff()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn ReflectDefineProperty(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // -----------------------------------------------------------------------------
        // ES6 section 26.1 The Reflect Object

        // ES6 section 26.1.3 Reflect.defineProperty
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ReflectDefineProperty(args, isolate).base.ptr()
    }
}

/// ES6 section 26.1.11 Reflect.ownKeys
pub unsafe fn Builtin_Impl_ReflectOwnKeys(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let target = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    if !IsJSReceiver(target.internal_op_deref_const_1a7e3()) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_2),
                    message_template::kCalledOnNonObject,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Reflect.ownKeys".as_ptr(),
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
    let mut keys = DirectHandle::<FixedArray>::new();
    let isolate_3 = isolate;
    if !KeyAccumulator::GetKeys_Isolate_ptr(
        isolate,
        internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(target, SourceLocation::CurrentIfDebug()),
        key_collection_mode::kOwnOnly,
        ALL_PROPERTIES,
        get_keys_conversion::kConvertToString,
        false,
        false,
    )
    .internal_To_T_const_85_50569(&raw mut keys)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewJSArrayWithElements(
            Isolate::factory(isolate),
            DirectHandle::<FixedArrayBase>::new_T_669::<FixedArray>(keys),
            TERMINAL_FAST_ELEMENTS_KIND,
            allocation_type::kYoung,
        )
        .internal_op_deref_const_a21ff()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn ReflectOwnKeys(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 26.1.11 Reflect.ownKeys
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ReflectOwnKeys(args, isolate).base.ptr()
    }
}

/// ES6 section 26.1.13 Reflect.set
pub unsafe fn Builtin_Impl_ReflectSet(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let target = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let key = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2));
    let value = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 3));
    let mut target_recv = DirectHandle::<JSReceiver>::new();
    if !TryCast_JSReceiver_Object_DirectHandle(target, &raw mut target_recv) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_2),
                    message_template::kCalledOnNonObject,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Reflect.set".as_ptr(),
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
    let receiver: DirectHandle<JSAny> = if args.length() > 4 {
        direct_handle::<JSAny>(args.at::<JSAny>(4))
    } else {
        DirectHandle::<JSAny>::new_T_669::<JSReceiver>(target_recv)
    };
    let mut name = DirectHandle::<Name>::new();
    let isolate_3 = isolate;
    if !Object::ToName_DirectHandle(isolate, key).internal_To_T_const_289_0bbc7(&raw mut name) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    rt::local!(lookup_key, PropertyKey);
    PropertyKey::ctor_DirectHandle(lookup_key, isolate, name);
    rt::local!(it, LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__c02d8(
        it,
        isolate,
        receiver,
        *lookup_key,
        DirectHandle::<JSAny>::new_T_669::<JSReceiver>(target_recv),
        LookupIterator::DEFAULT,
    );
    let result =
        Object::SetSuperProperty(it, value, store_origin::kMaybeKeyed, v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow));
    if result.v8_IsEmpty_const_ccf13() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase::<Factory>::internal_ToBoolean_bool_3796a(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            Maybe::<bool>::v8_FromJust_const_fc48b(&raw const result),
        )
        .internal_op_deref_const_a21ff()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn ReflectSet(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 26.1.13 Reflect.set
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ReflectSet(args, isolate).base.ptr()
    }
}
