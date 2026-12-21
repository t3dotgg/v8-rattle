// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-reflect.cc

use crate::include::v8_maybe::just;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::globals::{AllocationType, ShouldThrow, StoreOrigin};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::{
    Isolate, assign_return_failure_on_exception, assign_return_failure_on_exception_2, maybe_return,
    throw_new_error_return_failure,
};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, direct_handle};
use crate::src::objects::casting::{CastTraitsImpl, cast, try_cast_direct_handle};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::heap_object::is_js_receiver;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::keys::{GetKeysConversion, KeyAccumulator, KeyCollectionMode};
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration, PropertyKey};
use crate::src::objects::name::Name;
use crate::src::objects::objects::{CastTraitsJSReceiver, Object};
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::property_details::ALL_PROPERTIES;
use crate::src::objects::tagged::TaggedObject;
use crate::src::objects::union::JSAny;
use crate::src::roots::roots::ReadOnlyRoots;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object};

// -----------------------------------------------------------------------------
// ES6 section 26.1 The Reflect Object

// -----------------------------------------------------------------------------
// ES6 section 26.1 The Reflect Object

/// ES6 section 26.1.3 Reflect.defineProperty
pub unsafe fn builtin_impl_reflect_define_property(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::dcheck!(4 <= args.length());
    let target = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Handle<Object>>(1));
    let key = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Handle<Object>>(2));
    let attributes = args.at::<Handle<JSAny>>(3);
    if !is_js_receiver(target.deref_object()) {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_args_string_handle(
                MessageTemplate::CalledOnNonObject,
                isolate.factory().new_string_from_ascii_checked(c"Reflect.defineProperty".p(), AllocationType::Young)
            )
        );
    }
    let mut name = <DirectHandle<Name>>::new();
    assign_return_failure_on_exception!(isolate, name.p(), Object::to_name_direct_handle(isolate, key));
    let mut desc = PropertyDescriptor::new();
    if !PropertyDescriptor::to_property_descriptor(isolate, attributes, desc.p()) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    let result = JSReceiver::define_own_property(
        isolate,
        cast::<JSReceiver, Object, _, _>(target),
        DirectHandle::from_direct_handle_name(name),
        desc.p(),
        just(ShouldThrow::DontThrow),
    );
    maybe_return!(
        result,
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    TaggedObject::from_tagged_impl(isolate.factory().to_boolean(result.from_just()).deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn ReflectDefineProperty(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // -----------------------------------------------------------------------------
        // ES6 section 26.1 The Reflect Object

        // ES6 section 26.1.3 Reflect.defineProperty
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_reflect_define_property(args, isolate).ptr()
    }
}

/// ES6 section 26.1.11 Reflect.ownKeys
pub unsafe fn builtin_impl_reflect_own_keys(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::dcheck!(2 <= args.length());
    let target = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Handle<Object>>(1));
    if !is_js_receiver(target.deref_object()) {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_args_string_handle(
                MessageTemplate::CalledOnNonObject,
                isolate.factory().new_string_from_ascii_checked(c"Reflect.ownKeys".p(), AllocationType::Young)
            )
        );
    }
    let mut keys = <DirectHandle<FixedArray>>::new();
    assign_return_failure_on_exception_2!(
        isolate,
        keys.p(),
        KeyAccumulator::get_keys_isolate(
            isolate,
            cast::<JSReceiver, Object, _, _>(target),
            KeyCollectionMode::OwnOnly,
            ALL_PROPERTIES,
            GetKeysConversion::ConvertToString,
            false,
            false
        )
    );
    TaggedObject::from_tagged_impl(
        isolate
            .factory()
            .new_js_array_with_elements(
                DirectHandle::from_direct_handle_fixed_array(keys),
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                AllocationType::Young,
            )
            .deref()
            .base
            .base,
    )
}

impl CppBuiltin {
    pub unsafe fn ReflectOwnKeys(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // ES6 section 26.1.11 Reflect.ownKeys
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_reflect_own_keys(args, isolate).ptr()
    }
}

/// ES6 section 26.1.13 Reflect.set
pub unsafe fn builtin_impl_reflect_set(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let target = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    let key = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 2));
    let value = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 3));
    let mut target_recv = <DirectHandle<JSReceiver>>::new();
    if !try_cast_direct_handle::<
        _,
        _,
        _,
        _,
        TaggedObject,
        CastTraitsImpl<JSReceiver>,
        CastTraitsJSReceiver,
        CastTraitsJSReceiver,
        (),
        _,
        _,
    >(target, target_recv.p())
    {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_args_string_handle(
                MessageTemplate::CalledOnNonObject,
                isolate.factory().new_string_from_ascii_checked(c"Reflect.set".p(), AllocationType::Young)
            )
        );
    }
    let receiver: DirectHandle<JSAny, Handle<JSAny>> = if args.length() > 4 {
        direct_handle::<JSAny, _>(args.at::<Handle<JSAny>>(4))
    } else {
        DirectHandle::<JSAny, Handle<JSAny>>::from_direct_handle_js_receiver(target_recv)
    };
    let mut name = <DirectHandle<Name>>::new();
    assign_return_failure_on_exception!(isolate, name.p(), Object::to_name_direct_handle(isolate, key));
    rt::local!(lookup_key = PropertyKey::construct_direct_handle(isolate, name));
    rt::local!(
        it = LookupIterator::construct_with_key_and_lookup_start_object(
            isolate,
            receiver,
            *lookup_key,
            DirectHandle::from_direct_handle_js_receiver(target_recv),
            LookupIteratorConfiguration::DEFAULT
        )
    );
    let result = Object::set_super_property(it, value, StoreOrigin::MaybeKeyed, just(ShouldThrow::DontThrow));
    maybe_return!(
        result,
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    TaggedObject::from_tagged_impl(isolate.factory().to_boolean(result.from_just()).deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn ReflectSet(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // ES6 section 26.1.13 Reflect.set
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_reflect_set(args, isolate).ptr()
    }
}
