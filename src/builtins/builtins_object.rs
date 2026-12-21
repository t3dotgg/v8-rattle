// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-object.cc

use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_maybe::{Maybe, just};
use crate::src::base::logging::{check, unreachable};
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::globals::{AllocationType, NewJSObjectType, ShouldThrow};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::{
    Isolate, assign_return_failure_on_exception, assign_return_failure_on_exception_2,
    assign_return_failure_on_exception_5, maybe_return, return_failure_if_exception, return_result_or_failure,
    throw_new_error_return_failure,
};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2};
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::heap_object::{is_accessor_pair, is_js_receiver};
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::keys::{GetKeysConversion, KeyAccumulator, KeyCollectionMode};
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration, LookupIteratorState, PropertyKey};
use crate::src::objects::module::JSDeferredModuleNamespace;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{AccessorComponent, Object, is_callable};
use crate::src::objects::oddball_predicates::{is_null, is_null_object, is_null_or_undefined};
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::property_details::{
    ABSENT, ALL_PROPERTIES, DONT_ENUM, FROZEN, PropertyFilter, SEALED, SKIP_STRINGS,
};
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::union::{JSAny, JSPrototype};
use crate::src::roots::roots::ReadOnlyRoots;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_accessor_info, src::objects::heap_object::is_context_heap_object};

// -----------------------------------------------------------------------------
// ES6 section 19.1 Object Objects

// -----------------------------------------------------------------------------
// ES6 section 19.1 Object Objects

/// ES6 section 19.1.3.4 Object.prototype.propertyIsEnumerable ( V )
pub unsafe fn builtin_impl_object_prototype_property_is_enumerable(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut object = <DirectHandle<JSReceiver>>::new();
    let mut name = <DirectHandle<Name>>::new();
    assign_return_failure_on_exception_2!(
        isolate,
        name.p(),
        Object::to_name_handle(isolate, args.at_or_undefined(isolate, 1))
    );
    assign_return_failure_on_exception_2!(
        isolate,
        object.p(),
        Object::to_object_js_any_handle(isolate, args.receiver(), Ptr::null())
    );
    let maybe = JSReceiver::get_own_property_attributes(isolate, object, name);
    if maybe.is_nothing() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    if maybe.from_just() == ABSENT {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).false_value().base.base.base);
    }
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate).boolean_value((maybe.from_just() & DONT_ENUM) == 0).base.base.base,
    )
}

impl CppBuiltin {
    pub unsafe fn ObjectPrototypePropertyIsEnumerable(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // -----------------------------------------------------------------------------
        // ES6 section 19.1 Object Objects

        // ES6 section 19.1.3.4 Object.prototype.propertyIsEnumerable ( V )
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_object_prototype_property_is_enumerable(args, isolate).ptr()
    }
}

/// ES6 section 19.1.2.3 Object.defineProperties
pub unsafe fn builtin_impl_object_define_properties(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::dcheck!(3 <= args.length());
    let target = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Handle<Object>>(1));
    let properties = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Handle<Object>>(2));
    return_result_or_failure!(isolate, JSReceiver::define_properties(isolate, target, properties));
}

impl CppBuiltin {
    pub unsafe fn ObjectDefineProperties(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // ES6 section 19.1.2.3 Object.defineProperties
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_object_define_properties(args, isolate).ptr()
    }
}

/// ES6 section 19.1.2.4 Object.defineProperty
pub unsafe fn builtin_impl_object_define_property(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::dcheck!(4 <= args.length());
    let target = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Handle<Object>>(1));
    let key = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Handle<Object>>(2));
    let attributes = args.at::<Handle<Object>>(3);
    JSReceiver::define_property(isolate, target, key, attributes)
}

impl CppBuiltin {
    pub unsafe fn ObjectDefineProperty(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // ES6 section 19.1.2.4 Object.defineProperty
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_object_define_property(args, isolate).ptr()
    }
}

pub unsafe fn object_define_accessor<const WHICH_ACCESSOR: u32>(
    isolate: Ptr<Isolate>,
    object: DirectHandle<JSAny, Handle<JSAny>>,
    mut name: DirectHandle<Object, Handle<Object>>,
    accessor: DirectHandle<Object, Handle<Object>>,
) -> TaggedObject {
    // 1. Let O be ? ToObject(this value).
    let mut receiver = <DirectHandle<JSReceiver>>::new();
    // DCHECK((isolate)->has_exception());
    assign_return_failure_on_exception!(
        isolate,
        receiver.p(),
        Object::to_object_js_any_direct_handle(isolate, object, Ptr::null())
    );
    // 2. If IsCallable(getter) is false, throw a TypeError exception.
    if !is_callable(accessor.deref_object()) {
        let message: MessageTemplate = if WHICH_ACCESSOR == AccessorComponent::ACCESSOR_GETTER as u32 {
            MessageTemplate::ObjectGetterExpectingFunction
        } else {
            MessageTemplate::ObjectSetterExpectingFunction
        };
        throw_new_error_return_failure!(isolate, new_type_error(message));
    }
    // 3. Let desc be PropertyDescriptor{[[Get]]: getter, [[Enumerable]]: true,
    //                                   [[Configurable]]: true}.
    let mut desc = PropertyDescriptor::new();
    if WHICH_ACCESSOR == AccessorComponent::ACCESSOR_GETTER as u32 {
        desc.set_get(DirectHandle::from_direct_handle_js_any(cast::<JSAny, Object, _, _>(accessor)));
    } else {
        // DCHECK(which_accessor == ACCESSOR_SETTER);
        desc.set_set(DirectHandle::from_direct_handle_js_any(cast::<JSAny, Object, _, _>(accessor)));
    }
    desc.set_enumerable(true);
    desc.set_configurable(true);
    // 4. Let key be ? ToPropertyKey(P).
    // DCHECK((isolate)->has_exception());
    assign_return_failure_on_exception_5!(isolate, name.p(), Object::to_property_key(isolate, name));
    // 5. Perform ? DefinePropertyOrThrow(O, key, desc).
    // To preserve legacy behavior, we ignore errors silently rather than
    // throwing an exception.
    let success = JSReceiver::define_own_property(isolate, receiver, name, desc.p(), just(ShouldThrow::ThrowOnError));
    maybe_return!(
        success,
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    if !success.from_just() {
        isolate.count_usage(UseCounterFeature::DefineGetterOrSetterWouldThrow);
    }
    // 6. Return undefined.
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn object_lookup_accessor(
    isolate: Ptr<Isolate>,
    mut object: DirectHandle<JSAny, Handle<JSAny>>,
    mut key: DirectHandle<Object, Handle<Object>>,
    component: AccessorComponent,
) -> TaggedObject {
    if !Object::to_object_js_any_direct_handle(isolate, object, Ptr::null()).to_js_receiver_js_any(object.p()) {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    // TODO(jkummerow/verwaest): PropertyKey(..., bool*) performs a
    // functionally equivalent conversion, but handles element indices slightly
    // differently. Does one of the approaches have a performance advantage?
    assign_return_failure_on_exception_5!(isolate, key.p(), Object::to_property_key(isolate, key));
    rt::local!(PropertyKey, lookup_key = PropertyKey::construct_direct_handle_2::<Object>(isolate, key));
    rt::local!(
        it = LookupIterator::construct_with_key(
            isolate,
            object,
            *lookup_key,
            LookupIteratorConfiguration::PROTOTYPE_CHAIN_SKIP_INTERCEPTOR
        )
    );
    loop {
        'next: {
            match it.state() {
                LookupIteratorState::INTERCEPTOR
                | LookupIteratorState::TRANSITION
                | LookupIteratorState::STRING_LOOKUP_START_OBJECT => {
                    unreachable!();
                }
                LookupIteratorState::ACCESS_CHECK => {
                    if it.has_access() {
                        break 'next;
                    }
                    if isolate.report_failed_access_check(it.get_holder::<JSObject, Handle_2<JSObject>>()).is_empty() {
                        rt::dcheck!(isolate.has_exception());
                        return TaggedObject::from_tagged_impl(
                            ReadOnlyRoots::from_isolate(isolate).exception().base.base.base,
                        );
                    }
                    unreachable!();
                }
                LookupIteratorState::JSPROXY => {
                    let mut desc = PropertyDescriptor::new();
                    let found = JSProxy::get_own_property_descriptor(
                        isolate,
                        it.get_holder::<JSProxy, Handle_2<JSProxy>>(),
                        it.get_name(),
                        desc.p(),
                    );
                    maybe_return!(
                        found,
                        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
                    );
                    if found.from_just() {
                        if matches!(component, AccessorComponent::ACCESSOR_GETTER) && desc.has_get() {
                            return desc.get().deref().base;
                        }
                        if matches!(component, AccessorComponent::ACCESSOR_SETTER) && desc.has_set() {
                            return desc.set().deref().base;
                        }
                        return TaggedObject::from_tagged_impl(
                            ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base,
                        );
                    }
                    let mut prototype = DirectHandle::<JSPrototype, Handle<JSPrototype>>::new();
                    assign_return_failure_on_exception_5!(
                        isolate,
                        prototype.p(),
                        JSProxy::get_prototype(it.get_holder::<JSProxy, Handle_2<JSProxy>>())
                    );
                    if is_null(prototype.deref_2().base) {
                        return TaggedObject::from_tagged_impl(
                            ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base,
                        );
                    }
                    return object_lookup_accessor(
                        isolate,
                        DirectHandle::from_direct_handle_js_prototype(prototype),
                        key,
                        component,
                    );
                }
                LookupIteratorState::WASM_OBJECT => {
                    // Continue to the prototype, if present.
                }
                LookupIteratorState::TYPED_ARRAY_INDEX_NOT_FOUND
                | LookupIteratorState::DATA
                | LookupIteratorState::NOT_FOUND => {
                    return TaggedObject::from_tagged_impl(
                        ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base,
                    );
                }
                LookupIteratorState::MODULE_NAMESPACE => {
                    // We need to trigger evaluation due to [[GetOwnProperty]].
                    // https://tc39.es/ecma262/#sec-object.prototype.__lookupGetter__
                    // https://tc39.es/ecma262/#sec-object.prototype.__lookupSetter__
                    if JSDeferredModuleNamespace::triggers_evaluation(it) {
                        let holder = it.get_holder::<JSDeferredModuleNamespace, Handle_2<JSDeferredModuleNamespace>>();
                        JSDeferredModuleNamespace::evaluate_module_sync(isolate, holder);
                        return_failure_if_exception!(isolate);
                        return TaggedObject::from_tagged_impl(
                            ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base,
                        );
                    }
                }
                LookupIteratorState::ACCESSOR => {
                    let maybe_pair = LookupIterator::get_accessors(it.raw());
                    if is_accessor_pair(maybe_pair.deref_object()) {
                        let holder_realm = <DirectHandle<NativeContext>>::with_object(
                            *Ptr::to(&mut it.get_holder::<JSReceiver, Handle_2<JSReceiver>>().get_creation_context())
                                .value_move(),
                            isolate,
                        );
                        return AccessorPair::get_component(
                            isolate,
                            holder_realm,
                            cast::<AccessorPair, Object, _, _>(maybe_pair),
                            component,
                        )
                        .deref()
                        .base;
                    }
                    rt::dcheck!(is_accessor_info(maybe_pair.deref_object()));
                    return TaggedObject::from_tagged_impl(
                        ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base,
                    );
                }
            }
        }
        it.next();
    }
}

/// ES6 B.2.2.2 a.k.a.
/// https://tc39.es/ecma262/#sec-object.prototype.__defineGetter__
pub unsafe fn builtin_impl_object_define_getter(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(args.at::<Handle<JSAny>>(0)); // Receiver.
    let name = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Handle<Object>>(1));
    let getter = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Handle<Object>>(2));
    object_define_accessor::<{ AccessorComponent::ACCESSOR_GETTER as u32 }>(isolate, object, name, getter)
}

impl CppBuiltin {
    pub unsafe fn ObjectDefineGetter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // ES6 B.2.2.2 a.k.a.
        // https://tc39.es/ecma262/#sec-object.prototype.__defineGetter__
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_object_define_getter(args, isolate).ptr()
    }
}

/// ES6 B.2.2.3 a.k.a.
/// https://tc39.es/ecma262/#sec-object.prototype.__defineSetter__
pub unsafe fn builtin_impl_object_define_setter(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(args.at::<Handle<JSAny>>(0)); // Receiver.
    let name = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Handle<Object>>(1));
    let setter = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Handle<Object>>(2));
    object_define_accessor::<{ AccessorComponent::ACCESSOR_SETTER as u32 }>(isolate, object, name, setter)
}

impl CppBuiltin {
    pub unsafe fn ObjectDefineSetter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // ES6 B.2.2.3 a.k.a.
        // https://tc39.es/ecma262/#sec-object.prototype.__defineSetter__
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_object_define_setter(args, isolate).ptr()
    }
}

/// ES6 B.2.2.4 a.k.a.
/// https://tc39.es/ecma262/#sec-object.prototype.__lookupGetter__
pub unsafe fn builtin_impl_object_lookup_getter(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(args.at::<Handle<JSAny>>(0));
    let name = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Handle<Object>>(1));
    object_lookup_accessor(isolate, object, name, AccessorComponent::ACCESSOR_GETTER)
}

impl CppBuiltin {
    pub unsafe fn ObjectLookupGetter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // ES6 B.2.2.4 a.k.a.
        // https://tc39.es/ecma262/#sec-object.prototype.__lookupGetter__
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_object_lookup_getter(args, isolate).ptr()
    }
}

/// ES6 B.2.2.5 a.k.a.
/// https://tc39.es/ecma262/#sec-object.prototype.__lookupSetter__
pub unsafe fn builtin_impl_object_lookup_setter(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(args.at::<Handle<JSAny>>(0));
    let name = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Handle<Object>>(1));
    object_lookup_accessor(isolate, object, name, AccessorComponent::ACCESSOR_SETTER)
}

impl CppBuiltin {
    pub unsafe fn ObjectLookupSetter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // ES6 B.2.2.5 a.k.a.
        // https://tc39.es/ecma262/#sec-object.prototype.__lookupSetter__
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_object_lookup_setter(args, isolate).ptr()
    }
}

/// ES6 section 19.1.2.5 Object.freeze ( O )
pub unsafe fn builtin_impl_object_freeze(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    if is_js_receiver(object.deref_object()) {
        maybe_return!(
            JSReceiver::set_integrity_level(
                isolate,
                cast::<JSReceiver, Object, _, _>(object),
                FROZEN,
                ShouldThrow::ThrowOnError
            ),
            TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
        );
    }
    object.deref_object()
}

impl CppBuiltin {
    pub unsafe fn ObjectFreeze(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // ES6 section 19.1.2.5 Object.freeze ( O )
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_object_freeze(args, isolate).ptr()
    }
}

/// ES6 section B.2.2.1.1 get Object.prototype.__proto__
pub unsafe fn builtin_impl_object_prototype_get_proto(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. Let O be ? ToObject(this value).
    let mut receiver = <DirectHandle<JSReceiver>>::new();
    assign_return_failure_on_exception_2!(
        isolate,
        receiver.p(),
        Object::to_object_js_any_handle(isolate, args.receiver(), Ptr::null())
    );
    // 2. Return ? O.[[GetPrototypeOf]]().
    let mut result = DirectHandle::<JSPrototype, Handle<JSPrototype>>::new();
    if !JSReceiver::get_prototype(isolate, receiver).to_direct_handle_ptr(result.p()) {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!isolate.has_exception());
    return TaggedObject::from_tagged_impl(result.deref_2().base.base);
}

impl CppBuiltin {
    pub unsafe fn ObjectPrototypeGetProto(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // ES6 section B.2.2.1.1 get Object.prototype.__proto__
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_object_prototype_get_proto(args, isolate).ptr()
    }
}

/// ES6 section B.2.2.1.2 set Object.prototype.__proto__
pub unsafe fn builtin_impl_object_prototype_set_proto(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. Let O be ? RequireObjectCoercible(this value).
    let object = DirectHandle::<Object, Handle<Object>>::from_handle_js_any(args.receiver());
    if is_null_or_undefined(object.deref_object()) {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_args_string_handle(
                MessageTemplate::CalledOnNullOrUndefined,
                isolate
                    .factory()
                    .new_string_from_ascii_checked(c"set Object.prototype.__proto__".p(), AllocationType::Young)
            )
        );
    }
    // 2. If Type(proto) is neither Object nor Null, return undefined.
    let proto = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Handle<Object>>(1));
    if !is_null_object(proto.deref_object()) && !is_js_receiver(proto.deref_object()) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    // 3. If Type(O) is not Object, return undefined.
    if !is_js_receiver(object.deref_object()) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    let receiver = cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(object);
    // 4. Let status be ? O.[[SetPrototypeOf]](proto).
    // 5. If status is false, throw a TypeError exception.
    maybe_return!(
        JSReceiver::set_prototype(isolate, receiver, proto, true, ShouldThrow::ThrowOnError),
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    // Return undefined.
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

impl CppBuiltin {
    pub unsafe fn ObjectPrototypeSetProto(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // ES6 section B.2.2.1.2 set Object.prototype.__proto__
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_object_prototype_set_proto(args, isolate).ptr()
    }
}

pub unsafe fn get_own_property_keys(
    isolate: Ptr<Isolate>,
    args: BuiltinArguments,
    filter: PropertyFilter,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    let mut receiver = <DirectHandle<JSReceiver>>::new();
    assign_return_failure_on_exception!(
        isolate,
        receiver.p(),
        Object::to_object_object_direct_handle(isolate, object, Ptr::null())
    );
    let mut keys = <DirectHandle<FixedArray>>::new();
    assign_return_failure_on_exception_2!(
        isolate,
        keys.p(),
        KeyAccumulator::get_keys_isolate(
            isolate,
            receiver,
            KeyCollectionMode::OwnOnly,
            filter,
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

/// ES6 section 19.1.2.8 Object.getOwnPropertySymbols ( O )
pub unsafe fn builtin_impl_object_get_own_property_symbols(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    get_own_property_keys(isolate, args, SKIP_STRINGS)
}

impl CppBuiltin {
    pub unsafe fn ObjectGetOwnPropertySymbols(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // ES6 section 19.1.2.8 Object.getOwnPropertySymbols ( O )
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_object_get_own_property_symbols(args, isolate).ptr()
    }
}

/// ES6 section 19.1.2.12 Object.isFrozen ( O )
pub unsafe fn builtin_impl_object_is_frozen(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    let result: Maybe<bool> = if is_js_receiver(object.deref_object()) {
        JSReceiver::test_integrity_level(isolate, cast::<JSReceiver, Object, _, _>(object), FROZEN)
    } else {
        just(true)
    };
    maybe_return!(
        result,
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate).boolean_value(result.from_just()).base.base.base,
    )
}

impl CppBuiltin {
    pub unsafe fn ObjectIsFrozen(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // ES6 section 19.1.2.12 Object.isFrozen ( O )
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_object_is_frozen(args, isolate).ptr()
    }
}

/// ES6 section 19.1.2.13 Object.isSealed ( O )
pub unsafe fn builtin_impl_object_is_sealed(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    let result: Maybe<bool> = if is_js_receiver(object.deref_object()) {
        JSReceiver::test_integrity_level(isolate, cast::<JSReceiver, Object, _, _>(object), SEALED)
    } else {
        just(true)
    };
    maybe_return!(
        result,
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate).boolean_value(result.from_just()).base.base.base,
    )
}

impl CppBuiltin {
    pub unsafe fn ObjectIsSealed(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // ES6 section 19.1.2.13 Object.isSealed ( O )
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_object_is_sealed(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_object_get_own_property_descriptors(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    let mut receiver = <DirectHandle<JSReceiver>>::new();
    assign_return_failure_on_exception!(
        isolate,
        receiver.p(),
        Object::to_object_object_direct_handle(isolate, object, Ptr::null())
    );
    let mut keys = <DirectHandle<FixedArray>>::new();
    assign_return_failure_on_exception_2!(
        isolate,
        keys.p(),
        KeyAccumulator::get_keys_isolate(
            isolate,
            receiver,
            KeyCollectionMode::OwnOnly,
            ALL_PROPERTIES,
            GetKeysConversion::ConvertToString,
            false,
            false
        )
    );
    let descriptors = <DirectHandle<JSObject>>::from_handle(isolate.factory().new_js_object(
        DirectHandle::from_handle(isolate.object_function()),
        AllocationType::Young,
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    ));
    let keys_len = *Ptr::to(&mut keys.ulength()).value_move();
    for i in 0..keys_len {
        let key = <DirectHandle<Name>>::with_object(cast::<Name, Object, _, Tagged<Name>>(keys.get(i)), isolate);
        let mut descriptor = PropertyDescriptor::new();
        let did_get_descriptor = JSReceiver::get_own_property_descriptor_isolate(
            isolate,
            receiver,
            DirectHandle::from_direct_handle_name(key),
            descriptor.p(),
        );
        maybe_return!(
            did_get_descriptor,
            TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
        );
        if !did_get_descriptor.from_just() {
            continue;
        }
        let from_descriptor =
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_object(descriptor.to_object(isolate));
        let success = JSReceiver::create_data_property(
            isolate,
            DirectHandle::from_direct_handle_js_object(descriptors),
            key,
            from_descriptor,
            just(ShouldThrow::DontThrow),
        );
        check!(success.from_just(), c"success.FromJust()");
    }
    TaggedObject::from_tagged_impl(descriptors.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn ObjectGetOwnPropertyDescriptors(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_object_get_own_property_descriptors(args, isolate).ptr()
    }
}

/// ES6 section 19.1.2.17 Object.seal ( O )
pub unsafe fn builtin_impl_object_seal(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    if is_js_receiver(object.deref_object()) {
        maybe_return!(
            JSReceiver::set_integrity_level(
                isolate,
                cast::<JSReceiver, Object, _, _>(object),
                SEALED,
                ShouldThrow::ThrowOnError
            ),
            TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
        );
    }
    object.deref_object()
}

impl CppBuiltin {
    pub unsafe fn ObjectSeal(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // ES6 section 19.1.2.17 Object.seal ( O )
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_object_seal(args, isolate).ptr()
    }
}
