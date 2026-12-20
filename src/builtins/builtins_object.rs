// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-object.cc

use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_maybe::{Maybe, just_move};
use crate::lib::optional::optional;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::logging::{check, unreachable};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::globals::{AllocationType, NewJSObjectType, ShouldThrow};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::{
    Isolate, assign_return_failure_on_exception, assign_return_failure_on_exception_2, maybe_return,
    return_failure_if_exception, return_result_or_failure,
};
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, DirectHandleNullJSPrototype, HandleScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::{is_accessor_pair, is_js_receiver};
use crate::src::objects::js_function::JSFunction;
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
use crate::src::objects::union::{UnionHeapNumberBigInt, UnionHeapNumberFunctionTemplateInfo};
use crate::src::roots::roots::ReadOnlyRoots;

// -----------------------------------------------------------------------------
// ES6 section 19.1 Object Objects

// -----------------------------------------------------------------------------
// ES6 section 19.1 Object Objects

/// ES6 section 19.1.3.4 Object.prototype.propertyIsEnumerable ( V )
pub unsafe fn builtin_impl_object_prototype_property_is_enumerable(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut object = DirectHandle::<JSReceiver>::new();
    let mut name = DirectHandle::<Name>::new();
    assign_return_failure_on_exception_2!(
        &raw mut name,
        Object::to_name_handle(isolate, args.at_or_undefined(isolate, 1)),
        isolate
    );
    assign_return_failure_on_exception_2!(
        &raw mut object,
        Object::to_object_js_any_handle(isolate, args.receiver(), std::ptr::null::<i8>()),
        isolate
    );
    let maybe = JSReceiver::get_own_property_attributes(isolate, object, name);
    if maybe.is_nothing() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    if Maybe::<u32>::from_just(&raw const maybe) == ABSENT {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).false_value().base.base.base);
    }
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate)
            .boolean_value((Maybe::<u32>::from_just(&raw const maybe) & DONT_ENUM) == 0)
            .base
            .base
            .base,
    )
}

impl CppBuiltin {
    pub unsafe fn ObjectPrototypePropertyIsEnumerable(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // -----------------------------------------------------------------------------
        // ES6 section 19.1 Object Objects

        // ES6 section 19.1.3.4 Object.prototype.propertyIsEnumerable ( V )
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_object_prototype_property_is_enumerable(args, isolate).base.ptr()
    }
}

/// ES6 section 19.1.2.3 Object.defineProperties
pub unsafe fn builtin_impl_object_define_properties(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let target = DirectHandle::<Object>::from_handle(args.at::<Object>(1));
    let properties = DirectHandle::<Object>::from_handle(args.at::<Object>(2));
    return_result_or_failure!(JSReceiver::define_properties(isolate, target, properties), isolate);
}

impl CppBuiltin {
    pub unsafe fn ObjectDefineProperties(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 19.1.2.3 Object.defineProperties
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_object_define_properties(args, isolate).base.ptr()
    }
}

/// ES6 section 19.1.2.4 Object.defineProperty
pub unsafe fn builtin_impl_object_define_property(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let target = DirectHandle::<Object>::from_handle(args.at::<Object>(1));
    let key = DirectHandle::<Object>::from_handle(args.at::<Object>(2));
    let attributes = args.at::<Object>(3);
    JSReceiver::define_property(isolate, target, key, attributes)
}

impl CppBuiltin {
    pub unsafe fn ObjectDefineProperty(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 19.1.2.4 Object.defineProperty
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_object_define_property(args, isolate).base.ptr()
    }
}

pub unsafe fn object_define_accessor<const WHICH_ACCESSOR: u32>(
    isolate: *mut Isolate,
    object: DirectHandle<UnionHeapNumberBigInt>,
    mut name: DirectHandle<Object>,
    accessor: DirectHandle<Object>,
) -> TaggedObject {
    // 1. Let O be ? ToObject(this value).
    let mut receiver = DirectHandle::<JSReceiver>::new();
    assign_return_failure_on_exception!(
        &raw mut receiver,
        Object::to_object_js_any_direct_handle(isolate, object, std::ptr::null::<i8>()),
        isolate
    );
    // 2. If IsCallable(getter) is false, throw a TypeError exception.
    if !is_callable(accessor.deref_object()) {
        let message: MessageTemplate = if WHICH_ACCESSOR == AccessorComponent::ACCESSOR_GETTER as u32 {
            MessageTemplate::ObjectGetterExpectingFunction
        } else {
            MessageTemplate::ObjectSetterExpectingFunction
        };
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error(Isolate::factory(isolate), message).deref().base.base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // 3. Let desc be PropertyDescriptor{[[Get]]: getter, [[Enumerable]]: true,
    //                                   [[Configurable]]: true}.
    let mut desc = PropertyDescriptor::new();
    if WHICH_ACCESSOR == AccessorComponent::ACCESSOR_GETTER as u32 {
        PropertyDescriptor::set_get(
            &raw mut desc,
            DirectHandle::<UnionHeapNumberFunctionTemplateInfo>::from_direct_handle_js_any(cast::<
                DirectHandle<Object>,
                DirectHandle<UnionHeapNumberBigInt>,
                UnionHeapNumberBigInt,
                Object,
            >(accessor)),
        );
    } else {
        PropertyDescriptor::set_set(
            &raw mut desc,
            DirectHandle::<UnionHeapNumberFunctionTemplateInfo>::from_direct_handle_js_any(cast::<
                DirectHandle<Object>,
                DirectHandle<UnionHeapNumberBigInt>,
                UnionHeapNumberBigInt,
                Object,
            >(accessor)),
        );
    }
    PropertyDescriptor::set_enumerable(&raw mut desc, true);
    PropertyDescriptor::set_configurable(&raw mut desc, true);
    // 4. Let key be ? ToPropertyKey(P).
    assign_return_failure_on_exception!(&raw mut name, Object::to_property_key(isolate, name), isolate);
    // 5. Perform ? DefinePropertyOrThrow(O, key, desc).
    // To preserve legacy behavior, we ignore errors silently rather than
    // throwing an exception.
    let success = JSReceiver::define_own_property(
        isolate,
        receiver,
        name,
        &raw mut desc,
        just_move::<ShouldThrow>(ShouldThrow::ThrowOnError),
    );
    maybe_return!(
        success,
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    if !Maybe::<bool>::from_just(&raw const success) {
        Isolate::count_usage(isolate, UseCounterFeature::DefineGetterOrSetterWouldThrow);
    }
    // 6. Return undefined.
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn object_lookup_accessor(
    isolate: *mut Isolate,
    mut object: DirectHandle<UnionHeapNumberBigInt>,
    mut key: DirectHandle<Object>,
    component: AccessorComponent,
) -> TaggedObject {
    if !Object::to_object_js_any_direct_handle(isolate, object, std::ptr::null::<i8>()).to_js_any(&raw mut object) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    // TODO(jkummerow/verwaest): PropertyKey(..., bool*) performs a
    // functionally equivalent conversion, but handles element indices slightly
    // differently. Does one of the approaches have a performance advantage?
    assign_return_failure_on_exception!(&raw mut key, Object::to_property_key(isolate, key), isolate);
    rt::local!(PropertyKey, lookup_key = PropertyKey::construct::<Object>(isolate, key));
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
            match LookupIterator::state(it) {
                LookupIteratorState::INTERCEPTOR
                | LookupIteratorState::TRANSITION
                | LookupIteratorState::STRING_LOOKUP_START_OBJECT => {
                    unreachable!();
                }
                LookupIteratorState::ACCESS_CHECK => {
                    if LookupIterator::has_access(it) {
                        break 'next;
                    }
                    if Isolate::report_failed_access_check(isolate, LookupIterator::get_holder::<JSObject>(it))
                        .is_empty()
                    {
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
                        LookupIterator::get_holder::<JSProxy>(it),
                        LookupIterator::get_name(it),
                        &raw mut desc,
                    );
                    maybe_return!(
                        found,
                        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
                    );
                    if Maybe::<bool>::from_just(&raw const found) {
                        if matches!(component, AccessorComponent::ACCESSOR_GETTER)
                            && PropertyDescriptor::has_get(&raw const desc)
                        {
                            return PropertyDescriptor::get(&raw const desc).deref_3().base;
                        }
                        if matches!(component, AccessorComponent::ACCESSOR_SETTER)
                            && PropertyDescriptor::has_set(&raw const desc)
                        {
                            return PropertyDescriptor::set(&raw const desc).deref_3().base;
                        }
                        return TaggedObject::from_tagged_impl(
                            ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base,
                        );
                    }
                    let mut prototype = DirectHandleNullJSPrototype::new();
                    assign_return_failure_on_exception!(
                        &raw mut prototype,
                        JSProxy::get_prototype(LookupIterator::get_holder::<JSProxy>(it)),
                        isolate
                    );
                    if is_null(prototype.deref_2().base) {
                        return TaggedObject::from_tagged_impl(
                            ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base,
                        );
                    }
                    return object_lookup_accessor(
                        isolate,
                        DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_prototype(prototype),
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
                        let holder = LookupIterator::get_holder::<JSDeferredModuleNamespace>(it);
                        JSDeferredModuleNamespace::evaluate_module_sync(isolate, holder);
                        return_failure_if_exception!(isolate);
                        return TaggedObject::from_tagged_impl(
                            ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base,
                        );
                    }
                }
                LookupIteratorState::ACCESSOR => {
                    let maybe_pair = LookupIterator::get_accessors(it);
                    if is_accessor_pair(maybe_pair.deref_object()) {
                        let holder_realm = DirectHandle::<NativeContext>::with_object(
                            *optional::<Tagged<NativeContext>>::value_mut_3(&mut JSReceiver::get_creation_context(
                                LookupIterator::get_holder::<JSReceiver>(it).arrow().arrow().arrow(),
                            )),
                            isolate,
                        );
                        return AccessorPair::get_component(
                            isolate,
                            holder_realm,
                            cast::<DirectHandle<Object>, DirectHandle<AccessorPair>, AccessorPair, Object>(maybe_pair),
                            component,
                        )
                        .deref_3()
                        .base;
                    }
                    return TaggedObject::from_tagged_impl(
                        ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base,
                    );
                }
            }
        }
        LookupIterator::next(it);
    }
}

/// ES6 B.2.2.2 a.k.a.
/// https://tc39.es/ecma262/#sec-object.prototype.__defineGetter__
pub unsafe fn builtin_impl_object_define_getter(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<UnionHeapNumberBigInt>::from_handle(args.at::<UnionHeapNumberBigInt>(0)); // Receiver.
    let name = DirectHandle::<Object>::from_handle(args.at::<Object>(1));
    let getter = DirectHandle::<Object>::from_handle(args.at::<Object>(2));
    object_define_accessor::<{ AccessorComponent::ACCESSOR_GETTER as u32 }>(isolate, object, name, getter)
}

impl CppBuiltin {
    pub unsafe fn ObjectDefineGetter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 B.2.2.2 a.k.a.
        // https://tc39.es/ecma262/#sec-object.prototype.__defineGetter__
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_object_define_getter(args, isolate).base.ptr()
    }
}

/// ES6 B.2.2.3 a.k.a.
/// https://tc39.es/ecma262/#sec-object.prototype.__defineSetter__
pub unsafe fn builtin_impl_object_define_setter(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<UnionHeapNumberBigInt>::from_handle(args.at::<UnionHeapNumberBigInt>(0)); // Receiver.
    let name = DirectHandle::<Object>::from_handle(args.at::<Object>(1));
    let setter = DirectHandle::<Object>::from_handle(args.at::<Object>(2));
    object_define_accessor::<{ AccessorComponent::ACCESSOR_SETTER as u32 }>(isolate, object, name, setter)
}

impl CppBuiltin {
    pub unsafe fn ObjectDefineSetter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 B.2.2.3 a.k.a.
        // https://tc39.es/ecma262/#sec-object.prototype.__defineSetter__
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_object_define_setter(args, isolate).base.ptr()
    }
}

/// ES6 B.2.2.4 a.k.a.
/// https://tc39.es/ecma262/#sec-object.prototype.__lookupGetter__
pub unsafe fn builtin_impl_object_lookup_getter(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<UnionHeapNumberBigInt>::from_handle(args.at::<UnionHeapNumberBigInt>(0));
    let name = DirectHandle::<Object>::from_handle(args.at::<Object>(1));
    object_lookup_accessor(isolate, object, name, AccessorComponent::ACCESSOR_GETTER)
}

impl CppBuiltin {
    pub unsafe fn ObjectLookupGetter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 B.2.2.4 a.k.a.
        // https://tc39.es/ecma262/#sec-object.prototype.__lookupGetter__
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_object_lookup_getter(args, isolate).base.ptr()
    }
}

/// ES6 B.2.2.5 a.k.a.
/// https://tc39.es/ecma262/#sec-object.prototype.__lookupSetter__
pub unsafe fn builtin_impl_object_lookup_setter(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<UnionHeapNumberBigInt>::from_handle(args.at::<UnionHeapNumberBigInt>(0));
    let name = DirectHandle::<Object>::from_handle(args.at::<Object>(1));
    object_lookup_accessor(isolate, object, name, AccessorComponent::ACCESSOR_SETTER)
}

impl CppBuiltin {
    pub unsafe fn ObjectLookupSetter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 B.2.2.5 a.k.a.
        // https://tc39.es/ecma262/#sec-object.prototype.__lookupSetter__
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_object_lookup_setter(args, isolate).base.ptr()
    }
}

/// ES6 section 19.1.2.5 Object.freeze ( O )
pub unsafe fn builtin_impl_object_freeze(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1));
    if is_js_receiver(object.deref_object()) {
        maybe_return!(
            JSReceiver::set_integrity_level(
                isolate,
                cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(object),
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
        // ES6 section 19.1.2.5 Object.freeze ( O )
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_object_freeze(args, isolate).base.ptr()
    }
}

/// ES6 section B.2.2.1.1 get Object.prototype.__proto__
pub unsafe fn builtin_impl_object_prototype_get_proto(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. Let O be ? ToObject(this value).
    let mut receiver = DirectHandle::<JSReceiver>::new();
    assign_return_failure_on_exception_2!(
        &raw mut receiver,
        Object::to_object_js_any_handle(isolate, args.receiver(), std::ptr::null::<i8>()),
        isolate
    );
    // 2. Return ? O.[[GetPrototypeOf]]().
    let mut result = DirectHandleNullJSPrototype::new();
    if !JSReceiver::get_prototype(isolate, receiver).to(&raw mut result) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    return TaggedObject::from_tagged_impl(result.deref_2().base.base);
}

impl CppBuiltin {
    pub unsafe fn ObjectPrototypeGetProto(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section B.2.2.1.1 get Object.prototype.__proto__
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_object_prototype_get_proto(args, isolate).base.ptr()
    }
}

/// ES6 section B.2.2.1.2 set Object.prototype.__proto__
pub unsafe fn builtin_impl_object_prototype_set_proto(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. Let O be ? RequireObjectCoercible(this value).
    let object = DirectHandle::<Object>::from_handle_js_any(args.receiver());
    if is_null_or_undefined(object.deref_object()) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string(
                    Isolate::factory(isolate),
                    MessageTemplate::CalledOnNullOrUndefined,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"set Object.prototype.__proto__".as_ptr(),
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
    // 2. If Type(proto) is neither Object nor Null, return undefined.
    let proto = DirectHandle::<Object>::from_handle(args.at::<Object>(1));
    if !is_null_object(proto.deref_object()) && !is_js_receiver(proto.deref_object()) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    // 3. If Type(O) is not Object, return undefined.
    if !is_js_receiver(object.deref_object()) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    let receiver = cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(object);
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
        // ES6 section B.2.2.1.2 set Object.prototype.__proto__
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_object_prototype_set_proto(args, isolate).base.ptr()
    }
}

pub unsafe fn get_own_property_keys(
    isolate: *mut Isolate,
    args: BuiltinArguments,
    filter: PropertyFilter,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1));
    let mut receiver = DirectHandle::<JSReceiver>::new();
    assign_return_failure_on_exception!(
        &raw mut receiver,
        Object::to_object_object_direct_handle(isolate, object, std::ptr::null::<i8>()),
        isolate
    );
    let mut keys = DirectHandle::<FixedArray>::new();
    assign_return_failure_on_exception_2!(
        &raw mut keys,
        KeyAccumulator::get_keys_isolate(
            isolate,
            receiver,
            KeyCollectionMode::OwnOnly,
            filter,
            GetKeysConversion::ConvertToString,
            false,
            false
        ),
        isolate
    );
    TaggedObject::from_tagged_impl(
        Factory::new_js_array_with_elements(
            Isolate::factory(isolate),
            DirectHandle::<FixedArrayBase>::from_direct_handle_fixed_array(keys),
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
    isolate: *mut Isolate,
) -> TaggedObject {
    get_own_property_keys(isolate, args, SKIP_STRINGS)
}

impl CppBuiltin {
    pub unsafe fn ObjectGetOwnPropertySymbols(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // ES6 section 19.1.2.8 Object.getOwnPropertySymbols ( O )
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_object_get_own_property_symbols(args, isolate).base.ptr()
    }
}

/// ES6 section 19.1.2.12 Object.isFrozen ( O )
pub unsafe fn builtin_impl_object_is_frozen(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1));
    let result: Maybe<bool> = if is_js_receiver(object.deref_object()) {
        JSReceiver::test_integrity_level(
            isolate,
            cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(object),
            FROZEN,
        )
    } else {
        just_move::<bool>(true)
    };
    maybe_return!(
        result,
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate).boolean_value(Maybe::<bool>::from_just(&raw const result)).base.base.base,
    )
}

impl CppBuiltin {
    pub unsafe fn ObjectIsFrozen(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 19.1.2.12 Object.isFrozen ( O )
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_object_is_frozen(args, isolate).base.ptr()
    }
}

/// ES6 section 19.1.2.13 Object.isSealed ( O )
pub unsafe fn builtin_impl_object_is_sealed(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1));
    let result: Maybe<bool> = if is_js_receiver(object.deref_object()) {
        JSReceiver::test_integrity_level(
            isolate,
            cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(object),
            SEALED,
        )
    } else {
        just_move::<bool>(true)
    };
    maybe_return!(
        result,
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate).boolean_value(Maybe::<bool>::from_just(&raw const result)).base.base.base,
    )
}

impl CppBuiltin {
    pub unsafe fn ObjectIsSealed(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 19.1.2.13 Object.isSealed ( O )
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_object_is_sealed(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_object_get_own_property_descriptors(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1));
    let mut receiver = DirectHandle::<JSReceiver>::new();
    assign_return_failure_on_exception!(
        &raw mut receiver,
        Object::to_object_object_direct_handle(isolate, object, std::ptr::null::<i8>()),
        isolate
    );
    let mut keys = DirectHandle::<FixedArray>::new();
    assign_return_failure_on_exception_2!(
        &raw mut keys,
        KeyAccumulator::get_keys_isolate(
            isolate,
            receiver,
            KeyCollectionMode::OwnOnly,
            ALL_PROPERTIES,
            GetKeysConversion::ConvertToString,
            false,
            false
        ),
        isolate
    );
    let descriptors = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
        Isolate::factory(isolate),
        DirectHandle::<JSFunction>::from_handle(Isolate::object_function(isolate)),
        AllocationType::Young,
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    ));
    let keys_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
        keys.arrow().arrow().arrow() as *const FixedArrayBase,
    ));
    for i in 0..keys_len {
        let key = DirectHandle::<Name>::with_object(
            cast::<TaggedObject, Tagged<Name>, Name, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                keys.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i,
            )),
            isolate,
        );
        let mut descriptor = PropertyDescriptor::new();
        let did_get_descriptor = JSReceiver::get_own_property_descriptor_isolate(
            isolate,
            receiver,
            DirectHandle::<Object>::from_direct_handle_name(key),
            &raw mut descriptor,
        );
        maybe_return!(
            did_get_descriptor,
            TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
        );
        if !Maybe::<bool>::from_just(&raw const did_get_descriptor) {
            continue;
        }
        let from_descriptor = DirectHandle::<Object>::from_direct_handle_js_object(PropertyDescriptor::to_object(
            &raw mut descriptor,
            isolate,
        ));
        let success = JSReceiver::create_data_property(
            isolate,
            DirectHandle::<JSReceiver>::from_direct_handle_js_object(descriptors),
            key,
            from_descriptor,
            just_move::<ShouldThrow>(ShouldThrow::DontThrow),
        );
        check!(Maybe::<bool>::from_just(&raw const success), c"success.FromJust()");
    }
    TaggedObject::from_tagged_impl(descriptors.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn ObjectGetOwnPropertyDescriptors(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_object_get_own_property_descriptors(args, isolate).base.ptr()
    }
}

/// ES6 section 19.1.2.17 Object.seal ( O )
pub unsafe fn builtin_impl_object_seal(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1));
    if is_js_receiver(object.deref_object()) {
        if JSReceiver::set_integrity_level(
            isolate,
            cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(object),
            SEALED,
            ShouldThrow::ThrowOnError,
        )
        .is_empty()
        {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
    }
    object.deref_object()
}

impl CppBuiltin {
    pub unsafe fn ObjectSeal(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 19.1.2.17 Object.seal ( O )
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_object_seal(args, isolate).base.ptr()
    }
}
