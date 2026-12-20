// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-object.cc

use crate::include::v8_maybe::{Maybe, v8_Just_T_148_b0ff5};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::optional::optional_Tagged_NativeContext;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::globals::{ShouldThrow, allocation_type, kDontThrow, kThrowOnError, new_js_object_type};
use crate::src::common::message_template::{MessageTemplate, message_template};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, DirectHandle_JSPrototype, HandleScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_cef79, internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::elements_kind::TERMINAL_FAST_ELEMENTS_KIND;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase_FixedArray_Object};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::{IsAccessorPair, IsJSReceiver};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::keys::{KeyAccumulator, get_keys_conversion, key_collection_mode};
use crate::src::objects::lookup::{LookupIterator, PropertyKey};
use crate::src::objects::module::JSDeferredModuleNamespace;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{ACCESSOR_GETTER, ACCESSOR_SETTER, AccessorComponent, IsCallable, Object};
use crate::src::objects::oddball::Null;
use crate::src::objects::oddball_predicates::{IsNull, IsNullOrUndefined, IsNull_Tagged_HeapObject};
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::property_details::{
    ABSENT, ALL_PROPERTIES, DONT_ENUM, FROZEN, PropertyFilter, SEALED, SKIP_STRINGS,
};
use crate::src::objects::string::String_;
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::objects::union::{JSAny, Union_Smi_HeapNumber_7edb, internal_Union_e13b5};
use crate::src::roots::roots::ReadOnlyRoots;

// -----------------------------------------------------------------------------
// ES6 section 19.1 Object Objects

// -----------------------------------------------------------------------------
// ES6 section 19.1 Object Objects

/// ES6 section 19.1.3.4 Object.prototype.propertyIsEnumerable ( V )
pub unsafe fn Builtin_Impl_ObjectPrototypePropertyIsEnumerable(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut object = DirectHandle::<JSReceiver>::new();
    let mut name = DirectHandle::<Name>::new();
    let isolate_2 = isolate;
    if !Object::ToName_Handle(isolate, args.atOrUndefined(isolate, 1)).internal_To_T_const_85_50569(&raw mut name) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    let isolate_3 = isolate;
    if !Object::ToObject_JSAny_Handle(isolate, args.receiver(), std::ptr::null::<i8>())
        .internal_To_T_const_85_50569(&raw mut object)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    let maybe = JSReceiver::GetOwnPropertyAttributes_DirectHandle_Name(isolate, object, name);
    if maybe.v8_IsNothing_const_179c1() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    if Maybe::<u32>::v8_FromJust_const_fc48b(&raw const maybe) == ABSENT {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).false_value().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate)
            .boolean_value((Maybe::<u32>::v8_FromJust_const_fc48b(&raw const maybe) & DONT_ENUM) == 0)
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
        Builtin_Impl_ObjectPrototypePropertyIsEnumerable(args, isolate).base.ptr()
    }
}

/// ES6 section 19.1.2.3 Object.defineProperties
pub unsafe fn Builtin_Impl_ObjectDefineProperties(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let target = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    let properties = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(2));
    let mut result = DirectHandle::<Object>::new();
    let isolate_2 = isolate;
    if !JSReceiver::DefineProperties(isolate, target, properties).internal_To_T_const_289_0bbc7(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_1a7e3()
}

impl CppBuiltin {
    pub unsafe fn ObjectDefineProperties(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 19.1.2.3 Object.defineProperties
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ObjectDefineProperties(args, isolate).base.ptr()
    }
}

/// ES6 section 19.1.2.4 Object.defineProperty
pub unsafe fn Builtin_Impl_ObjectDefineProperty(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let target = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    let key = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(2));
    let attributes = args.at::<Object>(3);
    JSReceiver::DefineProperty(isolate, target, key, attributes)
}

impl CppBuiltin {
    pub unsafe fn ObjectDefineProperty(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 19.1.2.4 Object.defineProperty
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ObjectDefineProperty(args, isolate).base.ptr()
    }
}

pub unsafe fn ObjectDefineAccessor<const WHICH_ACCESSOR: u32>(
    isolate: *mut Isolate,
    object: DirectHandle<JSAny>,
    mut name: DirectHandle<Object>,
    accessor: DirectHandle<Object>,
) -> Tagged_Object {
    // 1. Let O be ? ToObject(this value).
    let mut receiver = DirectHandle::<JSReceiver>::new();
    let isolate_2 = isolate;
    if !Object::ToObject_JSAny_DirectHandle(isolate, object, std::ptr::null::<i8>())
        .internal_To_T_const_289_0bbc7(&raw mut receiver)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    // 2. If IsCallable(getter) is false, throw a TypeError exception.
    if !IsCallable(accessor.internal_op_deref_const_1a7e3()) {
        let message: MessageTemplate = if WHICH_ACCESSOR == ACCESSOR_GETTER {
            message_template::kObjectGetterExpectingFunction
        } else {
            message_template::kObjectSetterExpectingFunction
        };
        let isolate_3 = isolate;
        return Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate_3), message).internal_op_deref_const_a21ff().base.base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // 3. Let desc be PropertyDescriptor{[[Get]]: getter, [[Enumerable]]: true,
    //                                   [[Configurable]]: true}.
    let mut desc = PropertyDescriptor::new();
    if WHICH_ACCESSOR == ACCESSOR_GETTER {
        PropertyDescriptor::set_get(
            &raw mut desc,
            DirectHandle::<Union_Smi_HeapNumber_7edb>::new_T_669::<JSAny>(internal_Cast_T_SourceLocation_520_cef79::<
                Object,
                JSAny,
            >(
                accessor, SourceLocation::CurrentIfDebug()
            )),
        );
    } else {
        PropertyDescriptor::set_set(
            &raw mut desc,
            DirectHandle::<Union_Smi_HeapNumber_7edb>::new_T_669::<JSAny>(internal_Cast_T_SourceLocation_520_cef79::<
                Object,
                JSAny,
            >(
                accessor, SourceLocation::CurrentIfDebug()
            )),
        );
    }
    PropertyDescriptor::set_enumerable(&raw mut desc, true);
    PropertyDescriptor::set_configurable(&raw mut desc, true);
    // 4. Let key be ? ToPropertyKey(P).
    let isolate_4 = isolate;
    if !Object::ToPropertyKey_Object_DirectHandle(isolate, name).internal_To_T_const_289_0bbc7(&raw mut name) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
        );
    }
    // 5. Perform ? DefinePropertyOrThrow(O, key, desc).
    // To preserve legacy behavior, we ignore errors silently rather than
    // throwing an exception.
    let success = JSReceiver::DefineOwnProperty(
        isolate,
        receiver,
        name,
        &raw mut desc,
        v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError),
    );
    if success.v8_IsEmpty_const_ccf13() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    if !Maybe::<bool>::v8_FromJust_const_fc48b(&raw const success) {
        Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kDefineGetterOrSetterWouldThrow);
    }
    // 6. Return undefined.
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn ObjectLookupAccessor(
    isolate: *mut Isolate,
    mut object: DirectHandle<JSAny>,
    mut key: DirectHandle<Object>,
    component: AccessorComponent,
) -> Tagged_Object {
    let isolate_2 = isolate;
    if !Object::ToObject_JSAny_DirectHandle(isolate, object, std::ptr::null::<i8>())
        .internal_To_T_const_289_76f8d::<JSAny>(&raw mut object)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    // TODO(jkummerow/verwaest): PropertyKey(..., bool*) performs a
    // functionally equivalent conversion, but handles element indices slightly
    // differently. Does one of the approaches have a performance advantage?
    let isolate_3 = isolate;
    if !Object::ToPropertyKey_Object_DirectHandle(isolate, key).internal_To_T_const_289_0bbc7(&raw mut key) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    rt::local!(lookup_key, PropertyKey);
    PropertyKey::internal_ctor_Isolate_ptr_T_171_d0afd::<Object>(lookup_key, isolate, key);
    rt::local!(it, LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
        it,
        isolate,
        object,
        *lookup_key,
        LookupIterator::PROTOTYPE_CHAIN_SKIP_INTERCEPTOR,
    );
    loop {
        'next: {
            match LookupIterator::state(it) {
                LookupIterator::INTERCEPTOR
                | LookupIterator::TRANSITION
                | LookupIterator::STRING_LOOKUP_START_OBJECT => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                LookupIterator::ACCESS_CHECK => {
                    if LookupIterator::HasAccess(it) {
                        break 'next;
                    }
                    let isolate_4 = isolate;
                    if Isolate::ReportFailedAccessCheck(isolate, LookupIterator::GetHolder::<JSObject>(it)).IsEmpty() {
                        return Tagged_Object::new_TaggedImpl_1_usize(
                            ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
                        );
                    }
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                LookupIterator::JSPROXY => {
                    let mut desc = PropertyDescriptor::new();
                    let found = JSProxy::GetOwnPropertyDescriptor(
                        isolate,
                        LookupIterator::GetHolder::<JSProxy>(it),
                        LookupIterator::GetName(it),
                        &raw mut desc,
                    );
                    if found.v8_IsEmpty_const_ccf13() {
                        return Tagged_Object::new_TaggedImpl_1_usize(
                            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
                        );
                    }
                    if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const found) {
                        if component == ACCESSOR_GETTER && PropertyDescriptor::has_get(&raw const desc) {
                            return PropertyDescriptor::get(&raw const desc).internal_op_deref_const_fd519().base;
                        }
                        if component == ACCESSOR_SETTER && PropertyDescriptor::has_set(&raw const desc) {
                            return PropertyDescriptor::set(&raw const desc).internal_op_deref_const_fd519().base;
                        }
                        return Tagged_Object::new_TaggedImpl_1_usize(
                            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
                        );
                    }
                    let mut prototype = DirectHandle_JSPrototype::new();
                    let isolate_5 = isolate;
                    if !JSProxy::GetPrototype(LookupIterator::GetHolder::<JSProxy>(it))
                        .internal_To_T_const_289_0bbc7(&raw mut prototype)
                    {
                        return Tagged_Object::new_TaggedImpl_1_usize(
                            ReadOnlyRoots::new_Isolate_ptr(isolate_5).exception().base.base.base,
                        );
                    }
                    if IsNull_Tagged_HeapObject(prototype.internal_op_deref_const_5a375().base) {
                        return Tagged_Object::new_TaggedImpl_1_usize(
                            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
                        );
                    }
                    return ObjectLookupAccessor(
                        isolate,
                        DirectHandle::<JSAny>::new_T_669::<internal_Union_e13b5<JSReceiver, Null>>(prototype),
                        key,
                        component,
                    );
                }
                LookupIterator::WASM_OBJECT => {
                    // Continue to the prototype, if present.
                    break 'next;
                }
                LookupIterator::TYPED_ARRAY_INDEX_NOT_FOUND | LookupIterator::DATA | LookupIterator::NOT_FOUND => {
                    return Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
                    );
                }
                LookupIterator::MODULE_NAMESPACE => {
                    // We need to trigger evaluation due to [[GetOwnProperty]].
                    // https://tc39.es/ecma262/#sec-object.prototype.__lookupGetter__
                    // https://tc39.es/ecma262/#sec-object.prototype.__lookupSetter__
                    if JSDeferredModuleNamespace::TriggersEvaluation(it) {
                        let holder = LookupIterator::GetHolder::<JSDeferredModuleNamespace>(it);
                        JSDeferredModuleNamespace::EvaluateModuleSync(isolate, holder);
                        let isolate_6 = isolate;
                        if Isolate::has_exception(isolate_6) {
                            return Tagged_Object::new_TaggedImpl_1_usize(
                                ReadOnlyRoots::new_Isolate_ptr(isolate_6).exception().base.base.base,
                            );
                        }
                        return Tagged_Object::new_TaggedImpl_1_usize(
                            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
                        );
                    }
                    break 'next;
                }
                LookupIterator::ACCESSOR => {
                    let maybe_pair = LookupIterator::GetAccessors(it);
                    if IsAccessorPair(maybe_pair.internal_op_deref_const_1a7e3()) {
                        let holder_realm = DirectHandle::<NativeContext>::internal_new_T_Isolate_ptr_439a9(
                            *optional_Tagged_NativeContext::__Cr_value_35947(&mut JSReceiver::GetCreationContext(
                                LookupIterator::GetHolder::<JSReceiver>(it)
                                    .op_arrow()
                                    .internal_op_arrow_const_e867b()
                                    .op_arrow(),
                            )),
                            isolate,
                        );
                        return AccessorPair::GetComponent(
                            isolate,
                            holder_realm,
                            internal_Cast_T_SourceLocation_520_cef79::<Object, AccessorPair>(
                                maybe_pair,
                                SourceLocation::CurrentIfDebug(),
                            ),
                            component,
                        )
                        .internal_op_deref_const_fd519()
                        .base;
                    }
                    return Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
                    );
                }
                _ => {}
            }
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        LookupIterator::Next(it);
    }
}

/// ES6 B.2.2.2 a.k.a.
/// https://tc39.es/ecma262/#sec-object.prototype.__defineGetter__
pub unsafe fn Builtin_Impl_ObjectDefineGetter(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<JSAny>::internal_new_T_674_f08ef(args.at::<JSAny>(0)); // Receiver.
    let name = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    let getter = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(2));
    ObjectDefineAccessor::<0>(isolate, object, name, getter)
}

impl CppBuiltin {
    pub unsafe fn ObjectDefineGetter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 B.2.2.2 a.k.a.
        // https://tc39.es/ecma262/#sec-object.prototype.__defineGetter__
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ObjectDefineGetter(args, isolate).base.ptr()
    }
}

/// ES6 B.2.2.3 a.k.a.
/// https://tc39.es/ecma262/#sec-object.prototype.__defineSetter__
pub unsafe fn Builtin_Impl_ObjectDefineSetter(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<JSAny>::internal_new_T_674_f08ef(args.at::<JSAny>(0)); // Receiver.
    let name = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    let setter = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(2));
    ObjectDefineAccessor::<1>(isolate, object, name, setter)
}

impl CppBuiltin {
    pub unsafe fn ObjectDefineSetter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 B.2.2.3 a.k.a.
        // https://tc39.es/ecma262/#sec-object.prototype.__defineSetter__
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ObjectDefineSetter(args, isolate).base.ptr()
    }
}

/// ES6 B.2.2.4 a.k.a.
/// https://tc39.es/ecma262/#sec-object.prototype.__lookupGetter__
pub unsafe fn Builtin_Impl_ObjectLookupGetter(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<JSAny>::internal_new_T_674_f08ef(args.at::<JSAny>(0));
    let name = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    ObjectLookupAccessor(isolate, object, name, ACCESSOR_GETTER)
}

impl CppBuiltin {
    pub unsafe fn ObjectLookupGetter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 B.2.2.4 a.k.a.
        // https://tc39.es/ecma262/#sec-object.prototype.__lookupGetter__
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ObjectLookupGetter(args, isolate).base.ptr()
    }
}

/// ES6 B.2.2.5 a.k.a.
/// https://tc39.es/ecma262/#sec-object.prototype.__lookupSetter__
pub unsafe fn Builtin_Impl_ObjectLookupSetter(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<JSAny>::internal_new_T_674_f08ef(args.at::<JSAny>(0));
    let name = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    ObjectLookupAccessor(isolate, object, name, ACCESSOR_SETTER)
}

impl CppBuiltin {
    pub unsafe fn ObjectLookupSetter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 B.2.2.5 a.k.a.
        // https://tc39.es/ecma262/#sec-object.prototype.__lookupSetter__
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ObjectLookupSetter(args, isolate).base.ptr()
    }
}

/// ES6 section 19.1.2.5 Object.freeze ( O )
pub unsafe fn Builtin_Impl_ObjectFreeze(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    if IsJSReceiver(object.internal_op_deref_const_1a7e3()) {
        if JSReceiver::SetIntegrityLevel(
            isolate,
            internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(object, SourceLocation::CurrentIfDebug()),
            FROZEN,
            kThrowOnError,
        )
        .v8_IsEmpty_const_ccf13()
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
            );
        }
    }
    object.internal_op_deref_const_1a7e3()
}

impl CppBuiltin {
    pub unsafe fn ObjectFreeze(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 19.1.2.5 Object.freeze ( O )
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ObjectFreeze(args, isolate).base.ptr()
    }
}

/// ES6 section B.2.2.1.1 get Object.prototype.__proto__
pub unsafe fn Builtin_Impl_ObjectPrototypeGetProto(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. Let O be ? ToObject(this value).
    let mut receiver = DirectHandle::<JSReceiver>::new();
    let isolate_2 = isolate;
    if !Object::ToObject_JSAny_Handle(isolate, args.receiver(), std::ptr::null::<i8>())
        .internal_To_T_const_85_50569(&raw mut receiver)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    // 2. Return ? O.[[GetPrototypeOf]]().
    let mut result = DirectHandle_JSPrototype::new();
    let isolate_3 = isolate;
    if !JSReceiver::GetPrototype(isolate, receiver).internal_To_T_const_289_0bbc7(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_5a375().base.base)
}

impl CppBuiltin {
    pub unsafe fn ObjectPrototypeGetProto(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section B.2.2.1.1 get Object.prototype.__proto__
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ObjectPrototypeGetProto(args, isolate).base.ptr()
    }
}

/// ES6 section B.2.2.1.2 set Object.prototype.__proto__
pub unsafe fn Builtin_Impl_ObjectPrototypeSetProto(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. Let O be ? RequireObjectCoercible(this value).
    let object = DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(args.receiver());
    if IsNullOrUndefined(object.internal_op_deref_const_1a7e3()) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_2),
                    message_template::kCalledOnNullOrUndefined,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"set Object.prototype.__proto__".as_ptr(),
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
    // 2. If Type(proto) is neither Object nor Null, return undefined.
    let proto = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    if !IsNull(proto.internal_op_deref_const_1a7e3()) && !IsJSReceiver(proto.internal_op_deref_const_1a7e3()) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    // 3. If Type(O) is not Object, return undefined.
    if !IsJSReceiver(object.internal_op_deref_const_1a7e3()) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    let receiver =
        internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(object, SourceLocation::CurrentIfDebug());
    // 4. Let status be ? O.[[SetPrototypeOf]](proto).
    // 5. If status is false, throw a TypeError exception.
    if JSReceiver::SetPrototype(isolate, receiver, proto, true, kThrowOnError).v8_IsEmpty_const_ccf13() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    // Return undefined.
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

impl CppBuiltin {
    pub unsafe fn ObjectPrototypeSetProto(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section B.2.2.1.2 set Object.prototype.__proto__
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ObjectPrototypeSetProto(args, isolate).base.ptr()
    }
}

pub unsafe fn GetOwnPropertyKeys(
    isolate: *mut Isolate,
    args: BuiltinArguments,
    filter: PropertyFilter,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let mut receiver = DirectHandle::<JSReceiver>::new();
    let isolate_2 = isolate;
    if !Object::ToObject_Object_DirectHandle(isolate, object, std::ptr::null::<i8>())
        .internal_To_T_const_289_0bbc7(&raw mut receiver)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    let mut keys = DirectHandle::<FixedArray>::new();
    let isolate_3 = isolate;
    if !KeyAccumulator::GetKeys_Isolate_ptr(
        isolate,
        receiver,
        key_collection_mode::kOwnOnly,
        filter,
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

/// ES6 section 19.1.2.8 Object.getOwnPropertySymbols ( O )
pub unsafe fn Builtin_Impl_ObjectGetOwnPropertySymbols(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    GetOwnPropertyKeys(isolate, args, SKIP_STRINGS)
}

impl CppBuiltin {
    pub unsafe fn ObjectGetOwnPropertySymbols(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // ES6 section 19.1.2.8 Object.getOwnPropertySymbols ( O )
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ObjectGetOwnPropertySymbols(args, isolate).base.ptr()
    }
}

/// ES6 section 19.1.2.12 Object.isFrozen ( O )
pub unsafe fn Builtin_Impl_ObjectIsFrozen(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let result: Maybe<bool> = if IsJSReceiver(object.internal_op_deref_const_1a7e3()) {
        JSReceiver::TestIntegrityLevel(
            isolate,
            internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(object, SourceLocation::CurrentIfDebug()),
            FROZEN,
        )
    } else {
        v8_Just_T_148_b0ff5::<bool>(true)
    };
    if result.v8_IsEmpty_const_ccf13() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate)
            .boolean_value(Maybe::<bool>::v8_FromJust_const_fc48b(&raw const result))
            .base
            .base
            .base,
    )
}

impl CppBuiltin {
    pub unsafe fn ObjectIsFrozen(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 19.1.2.12 Object.isFrozen ( O )
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ObjectIsFrozen(args, isolate).base.ptr()
    }
}

/// ES6 section 19.1.2.13 Object.isSealed ( O )
pub unsafe fn Builtin_Impl_ObjectIsSealed(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let result: Maybe<bool> = if IsJSReceiver(object.internal_op_deref_const_1a7e3()) {
        JSReceiver::TestIntegrityLevel(
            isolate,
            internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(object, SourceLocation::CurrentIfDebug()),
            SEALED,
        )
    } else {
        v8_Just_T_148_b0ff5::<bool>(true)
    };
    if result.v8_IsEmpty_const_ccf13() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate)
            .boolean_value(Maybe::<bool>::v8_FromJust_const_fc48b(&raw const result))
            .base
            .base
            .base,
    )
}

impl CppBuiltin {
    pub unsafe fn ObjectIsSealed(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 19.1.2.13 Object.isSealed ( O )
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ObjectIsSealed(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ObjectGetOwnPropertyDescriptors(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let mut receiver = DirectHandle::<JSReceiver>::new();
    let isolate_2 = isolate;
    if !Object::ToObject_Object_DirectHandle(isolate, object, std::ptr::null::<i8>())
        .internal_To_T_const_289_0bbc7(&raw mut receiver)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    let mut keys = DirectHandle::<FixedArray>::new();
    let isolate_3 = isolate;
    if !KeyAccumulator::GetKeys_Isolate_ptr(
        isolate,
        receiver,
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
    let descriptors = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
        Isolate::factory(isolate),
        DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(isolate)),
        allocation_type::kYoung,
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    ));
    let keys_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
        keys.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
    ));
    for i in 0..keys_len {
        let key = DirectHandle::<Name>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<Name>(
                TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    keys.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase_FixedArray_Object,
                    i,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let mut descriptor = PropertyDescriptor::new();
        let did_get_descriptor = JSReceiver::GetOwnPropertyDescriptor_Isolate_ptr(
            isolate,
            receiver,
            DirectHandle::<Object>::new_T_669::<Name>(key),
            &raw mut descriptor,
        );
        if did_get_descriptor.v8_IsEmpty_const_ccf13() {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
            );
        }
        if !Maybe::<bool>::v8_FromJust_const_fc48b(&raw const did_get_descriptor) {
            continue;
        }
        let from_descriptor =
            DirectHandle::<Object>::new_T_669::<JSObject>(PropertyDescriptor::ToObject(&raw mut descriptor, isolate));
        let success = JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
            isolate,
            DirectHandle::<JSReceiver>::new_T_669::<JSObject>(descriptors),
            key,
            from_descriptor,
            v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
        );
        rt::check!(Maybe::<bool>::v8_FromJust_const_fc48b(&raw const success), V8_Fatal, c"success.FromJust()");
    }
    Tagged_Object::new_TaggedImpl_1_usize(descriptors.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn ObjectGetOwnPropertyDescriptors(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ObjectGetOwnPropertyDescriptors(args, isolate).base.ptr()
    }
}

/// ES6 section 19.1.2.17 Object.seal ( O )
pub unsafe fn Builtin_Impl_ObjectSeal(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    if IsJSReceiver(object.internal_op_deref_const_1a7e3()) {
        if JSReceiver::SetIntegrityLevel(
            isolate,
            internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(object, SourceLocation::CurrentIfDebug()),
            SEALED,
            kThrowOnError,
        )
        .v8_IsEmpty_const_ccf13()
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
            );
        }
    }
    object.internal_op_deref_const_1a7e3()
}

impl CppBuiltin {
    pub unsafe fn ObjectSeal(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 19.1.2.17 Object.seal ( O )
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ObjectSeal(args, isolate).base.ptr()
    }
}
