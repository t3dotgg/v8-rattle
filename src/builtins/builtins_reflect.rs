// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-reflect.cc

use crate::include::v8_maybe::{Maybe, just};
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::globals::{AllocationType, ShouldThrow, StoreOrigin};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::{
    Isolate, assign_return_failure_on_exception, assign_return_failure_on_exception_2, maybe_return,
    throw_new_error_return_failure,
};
use crate::src::handles::handles::{DirectHandle, HandleScope, direct_handle};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::{cast, try_cast_direct_handle};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::heap_object::is_js_receiver;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::keys::{GetKeysConversion, KeyAccumulator, KeyCollectionMode};
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration, PropertyKey};
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::property_details::ALL_PROPERTIES;
use crate::src::objects::string::String;
use crate::src::objects::tagged::TaggedObject;
use crate::src::objects::union::JSAny;
use crate::src::roots::roots::ReadOnlyRoots;
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object};

// -----------------------------------------------------------------------------
// ES6 section 26.1 The Reflect Object

// -----------------------------------------------------------------------------
// ES6 section 26.1 The Reflect Object

/// ES6 section 26.1.3 Reflect.defineProperty
pub unsafe fn builtin_impl_reflect_define_property(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::dcheck!(4 <= args.length());
    let target = DirectHandle::from_handle(args.at::<Object>(1));
    let key = DirectHandle::from_handle(args.at::<Object>(2));
    let attributes = args.at::<JSAny>(3);
    if !is_js_receiver(target.deref_object()) {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_args_string_handle(
                MessageTemplate::CalledOnNonObject,
                FactoryBase::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"Reflect.defineProperty".as_ptr(),
                    AllocationType::Young
                )
            )
        );
    }
    let mut name = DirectHandle::<Name>::new();
    assign_return_failure_on_exception!(
        isolate,
        &raw mut name,
        Object::to_name::<
            _,
            MaybeDirectHandle<Name>,
            DirectHandle<Name>,
            MaybeDirectHandle<Object>,
            _,
            _,
            DirectHandle<String>,
        >(isolate, key)
    );
    let mut desc = PropertyDescriptor::new();
    if !PropertyDescriptor::to_property_descriptor(isolate, attributes, &raw mut desc) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    let result = JSReceiver::define_own_property(
        isolate,
        cast::<JSReceiver, Object, _, _>(target),
        DirectHandle::from_direct_handle_name(name),
        &raw mut desc,
        just(ShouldThrow::DontThrow),
    );
    maybe_return!(
        result,
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    TaggedObject::from_tagged_impl(
        FactoryBase::to_boolean(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            Maybe::from_just(&raw const result),
        )
        .deref()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn ReflectDefineProperty(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // -----------------------------------------------------------------------------
        // ES6 section 26.1 The Reflect Object

        // ES6 section 26.1.3 Reflect.defineProperty
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_reflect_define_property(args, isolate).base.ptr()
    }
}

/// ES6 section 26.1.11 Reflect.ownKeys
pub unsafe fn builtin_impl_reflect_own_keys(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::dcheck!(2 <= args.length());
    let target = DirectHandle::from_handle(args.at::<Object>(1));
    if !is_js_receiver(target.deref_object()) {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_args_string_handle(
                MessageTemplate::CalledOnNonObject,
                FactoryBase::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"Reflect.ownKeys".as_ptr(),
                    AllocationType::Young
                )
            )
        );
    }
    let mut keys = DirectHandle::<FixedArray>::new();
    assign_return_failure_on_exception_2!(
        isolate,
        &raw mut keys,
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
        Factory::new_js_array_with_elements(
            Isolate::factory(isolate),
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
        // ES6 section 26.1.11 Reflect.ownKeys
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_reflect_own_keys(args, isolate).base.ptr()
    }
}

/// ES6 section 26.1.13 Reflect.set
pub unsafe fn builtin_impl_reflect_set(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let target = DirectHandle::from_handle(args.at_or_undefined(isolate, 1));
    let key = DirectHandle::from_handle(args.at_or_undefined(isolate, 2));
    let value = DirectHandle::from_handle(args.at_or_undefined(isolate, 3));
    let mut target_recv = DirectHandle::<JSReceiver>::new();
    if !try_cast_direct_handle::<_, _, TaggedObject, _, _, _, _>(target, &raw mut target_recv) {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_args_string_handle(
                MessageTemplate::CalledOnNonObject,
                FactoryBase::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"Reflect.set".as_ptr(),
                    AllocationType::Young
                )
            )
        );
    }
    let receiver: DirectHandle<JSAny> = if args.length() > 4 {
        direct_handle(args.at::<JSAny>(4))
    } else {
        DirectHandle::<JSAny>::from_direct_handle_js_receiver(target_recv)
    };
    let mut name = DirectHandle::<Name>::new();
    assign_return_failure_on_exception!(
        isolate,
        &raw mut name,
        Object::to_name::<
            _,
            MaybeDirectHandle<Name>,
            DirectHandle<Name>,
            MaybeDirectHandle<Object>,
            _,
            _,
            DirectHandle<String>,
        >(isolate, key)
    );
    rt::local!(lookup_key = PropertyKey::construct_direct_handle(isolate, name));
    rt::local!(
        it = LookupIterator::construct_with_key_and_lookup_start_object(
            isolate,
            receiver,
            *lookup_key,
            DirectHandle::<JSAny>::from_direct_handle_js_receiver(target_recv),
            LookupIteratorConfiguration::DEFAULT
        )
    );
    let result = Object::set_super_property(it, value, StoreOrigin::MaybeKeyed, just(ShouldThrow::DontThrow));
    maybe_return!(
        result,
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    TaggedObject::from_tagged_impl(
        FactoryBase::to_boolean(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            Maybe::from_just(&raw const result),
        )
        .deref()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn ReflectSet(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 26.1.13 Reflect.set
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_reflect_set(args, isolate).base.ptr()
    }
}
