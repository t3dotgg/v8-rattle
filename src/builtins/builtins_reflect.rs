// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-reflect.cc

use crate::include::v8_maybe::{Just_ShouldThrow_148, Maybe_bool};
use crate::include::v8_source_location::SourceLocation;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::globals::{allocation_type, kDontThrow, store_origin};
use crate::src::common::message_template::message_template;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{
    DirectHandle_FixedArray, DirectHandle_FixedArrayBase, DirectHandle_JSAny, DirectHandle_JSReceiver,
    DirectHandle_Name, DirectHandle_Object, HandleScope, direct_handle_JSAny_Handle,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::casting::{Cast_JSReceiver_Object_DirectHandle, TryCast_JSReceiver_Object_DirectHandle};
use crate::src::objects::elements_kind::TERMINAL_FAST_ELEMENTS_KIND;
use crate::src::objects::heap_object::IsJSReceiver;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::keys::{KeyAccumulator, get_keys_conversion, key_collection_mode};
use crate::src::objects::lookup::{LookupIterator, PropertyKey};
use crate::src::objects::objects::Object;
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::property_details::ALL_PROPERTIES;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::roots::roots::ReadOnlyRoots;

pub unsafe fn Builtin_Impl_ReflectDefineProperty(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let target = DirectHandle_Object::new_Object(BuiltinArguments::at_Object(&raw const args, 1));
    let key = DirectHandle_Object::new_Object(BuiltinArguments::at_Object(&raw const args, 2));
    let attributes = BuiltinArguments::at_JSAny(&raw const args, 3);
    if !IsJSReceiver(target.op_deref()) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kCalledOnNonObject,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Reflect.defineProperty".as_ptr(),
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
    let mut name = DirectHandle_Name::new();
    let isolate___2 = isolate;
    if !Object::ToName_DirectHandle(isolate, key).To_Name(&raw mut name) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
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
        Cast_JSReceiver_Object_DirectHandle(target, SourceLocation::CurrentIfDebug()),
        DirectHandle_Object::new_Name_DirectHandle_Name(name),
        &raw mut desc,
        Just_ShouldThrow_148(kDontThrow),
    );
    if result.IsEmpty() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase_Factory::ToBoolean(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            Maybe_bool::FromJust_const(&raw const result),
        )
        .op_deref()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn ReflectDefineProperty(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ReflectDefineProperty(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ReflectOwnKeys(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let target = DirectHandle_Object::new_Object(BuiltinArguments::at_Object(&raw const args, 1));
    if !IsJSReceiver(target.op_deref()) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kCalledOnNonObject,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Reflect.ownKeys".as_ptr(),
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
    let mut keys = DirectHandle_FixedArray::new();
    let isolate___2 = isolate;
    if !KeyAccumulator::GetKeys_Isolate_ptr(
        isolate,
        Cast_JSReceiver_Object_DirectHandle(target, SourceLocation::CurrentIfDebug()),
        key_collection_mode::kOwnOnly,
        ALL_PROPERTIES,
        get_keys_conversion::kConvertToString,
        false,
        false,
    )
    .To_FixedArray_DirectHandle_FixedArray_ptr(&raw mut keys)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewJSArrayWithElements(
            Isolate::factory(isolate),
            DirectHandle_FixedArrayBase::new_FixedArray_DirectHandle_FixedArray(keys),
            TERMINAL_FAST_ELEMENTS_KIND,
            allocation_type::kYoung,
        )
        .op_deref()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn ReflectOwnKeys(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ReflectOwnKeys(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ReflectSet(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let target = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    let key = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 2));
    let value = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 3));
    let mut target_recv = DirectHandle_JSReceiver::new();
    if !TryCast_JSReceiver_Object_DirectHandle(target, &raw mut target_recv) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kCalledOnNonObject,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Reflect.set".as_ptr(),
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
    let receiver: DirectHandle_JSAny = if args.length() > 4 {
        direct_handle_JSAny_Handle(BuiltinArguments::at_JSAny(&raw const args, 4))
    } else {
        DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(target_recv)
    };
    let mut name = DirectHandle_Name::new();
    let isolate___2 = isolate;
    if !Object::ToName_DirectHandle(isolate, key).To_Name(&raw mut name) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    let mut lookup_key = rt::room!(PropertyKey);
    PropertyKey::ctor_DirectHandle(&raw mut lookup_key, isolate, name);
    let mut it = rt::room!(LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__c02d8(
        &raw mut it,
        isolate,
        receiver,
        lookup_key,
        DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(target_recv),
        LookupIterator::DEFAULT,
    );
    let result =
        Object::SetSuperProperty(&raw mut it, value, store_origin::kMaybeKeyed, Just_ShouldThrow_148(kDontThrow));
    if result.IsEmpty() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase_Factory::ToBoolean(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            Maybe_bool::FromJust_const(&raw const result),
        )
        .op_deref()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn ReflectSet(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ReflectSet(args, isolate).base.ptr()
    }
}
