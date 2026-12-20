// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-object.cc

use crate::include::v8_maybe::{Just_ShouldThrow_148, Just_bool_148, Maybe_PropertyAttributes, Maybe_bool};
use crate::include::v8_source_location::SourceLocation;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::globals::{allocation_type, kDontThrow, kThrowOnError, new_js_object_type};
use crate::src::common::message_template::{MessageTemplate, message_template};
use crate::src::copies::lib::__optional::optional::optional_Tagged_NativeContext;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{
    DirectHandle_FixedArray, DirectHandle_FixedArrayBase, DirectHandle_JSAny, DirectHandle_JSFunction,
    DirectHandle_JSObject, DirectHandle_JSPrototype, DirectHandle_JSReceiver, DirectHandle_Name,
    DirectHandle_NativeContext, DirectHandle_Object, DirectHandle_e0a8, HandleScope,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::casting::{
    Cast_AccessorPair_Object_DirectHandle, Cast_JSAny_Object_DirectHandle, Cast_JSReceiver_Object_DirectHandle,
    Cast_Name_Object_Tagged,
};
use crate::src::objects::elements_kind::TERMINAL_FAST_ELEMENTS_KIND;
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::{IsAccessorPair, IsJSReceiver};
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::keys::{KeyAccumulator, get_keys_conversion, key_collection_mode};
use crate::src::objects::lookup::{LookupIterator, PropertyKey};
use crate::src::objects::module::JSDeferredModuleNamespace;
use crate::src::objects::objects::{ACCESSOR_GETTER, ACCESSOR_SETTER, AccessorComponent, IsCallable, Object};
use crate::src::objects::oddball_predicates::{IsNull, IsNullOrUndefined, IsNull_Tagged_HeapObject};
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::property_details::{
    ABSENT, ALL_PROPERTIES, DONT_ENUM, FROZEN, PropertyFilter, SEALED, SKIP_STRINGS,
};
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::roots::roots::ReadOnlyRoots;

pub unsafe fn Builtin_Impl_ObjectPrototypePropertyIsEnumerable(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut object = DirectHandle_JSReceiver::new();
    let mut name = DirectHandle_Name::new();
    let isolate__ = isolate;
    if !Object::ToName_Handle(isolate, BuiltinArguments::atOrUndefined(&raw const args, isolate, 1))
        .To_Name(&raw mut name)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    let isolate___2 = isolate;
    if !Object::ToObject_JSAny_Handle(isolate, BuiltinArguments::receiver(&raw const args), std::ptr::null::<i8>())
        .To_JSReceiver(&raw mut object)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    let maybe = JSReceiver::GetOwnPropertyAttributes_DirectHandle_Name(isolate, object, name);
    if maybe.IsNothing() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    if Maybe_PropertyAttributes::FromJust(&raw const maybe) as i32 == ABSENT as i32 {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).false_value().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate)
            .boolean_value((Maybe_PropertyAttributes::FromJust(&raw const maybe) as i32 & DONT_ENUM as i32) == 0)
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
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ObjectPrototypePropertyIsEnumerable(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ObjectDefineProperties(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let target = DirectHandle_Object::new_Object(BuiltinArguments::at_Object(&raw const args, 1));
    let properties = DirectHandle_Object::new_Object(BuiltinArguments::at_Object(&raw const args, 2));
    let mut result__ = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !JSReceiver::DefineProperties(isolate, target, properties).To_Object(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result__.op_deref()
}

impl CppBuiltin {
    pub unsafe fn ObjectDefineProperties(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ObjectDefineProperties(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ObjectDefineProperty(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let target = DirectHandle_Object::new_Object(BuiltinArguments::at_Object(&raw const args, 1));
    let key = DirectHandle_Object::new_Object(BuiltinArguments::at_Object(&raw const args, 2));
    let attributes = BuiltinArguments::at_Object(&raw const args, 3);
    JSReceiver::DefineProperty(isolate, target, key, attributes)
}

impl CppBuiltin {
    pub unsafe fn ObjectDefineProperty(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ObjectDefineProperty(args, isolate).base.ptr()
    }
}

pub unsafe fn ObjectDefineAccessor_0(
    isolate: *mut Isolate,
    object: DirectHandle_JSAny,
    mut name: DirectHandle_Object,
    accessor: DirectHandle_Object,
) -> Tagged_Object {
    // 1. Let O be ? ToObject(this value).
    let mut receiver = DirectHandle_JSReceiver::new();
    let isolate__ = isolate;
    if !Object::ToObject_JSAny_DirectHandle(isolate, object, std::ptr::null::<i8>()).To_JSReceiver(&raw mut receiver) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    // 2. If IsCallable(getter) is false, throw a TypeError exception.
    if !IsCallable(accessor.op_deref()) {
        let message: MessageTemplate = if 0 == ACCESSOR_GETTER as i32 {
            message_template::kObjectGetterExpectingFunction
        } else {
            message_template::kObjectSetterExpectingFunction
        };
        let isolate___2 = isolate;
        return Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate___2), message).op_deref().base.base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // 3. Let desc be PropertyDescriptor{[[Get]]: getter, [[Enumerable]]: true,
    //                                   [[Configurable]]: true}.
    let mut desc = PropertyDescriptor::new();
    if 0 == ACCESSOR_GETTER as i32 {
        PropertyDescriptor::set_get(
            &raw mut desc,
            DirectHandle_e0a8::new_JSAny_DirectHandle_JSAny(Cast_JSAny_Object_DirectHandle(
                accessor,
                SourceLocation::CurrentIfDebug(),
            )),
        );
    } else {
        PropertyDescriptor::set_set(
            &raw mut desc,
            DirectHandle_e0a8::new_JSAny_DirectHandle_JSAny(Cast_JSAny_Object_DirectHandle(
                accessor,
                SourceLocation::CurrentIfDebug(),
            )),
        );
    }
    PropertyDescriptor::set_enumerable(&raw mut desc, true);
    PropertyDescriptor::set_configurable(&raw mut desc, true);
    let isolate___3 = isolate;
    if !Object::ToPropertyKey_Object_DirectHandle(isolate, name).To_Object(&raw mut name) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
        );
    }
    // 5. Perform ? DefinePropertyOrThrow(O, key, desc).
    // To preserve legacy behavior, we ignore errors silently rather than
    // throwing an exception.
    let success =
        JSReceiver::DefineOwnProperty(isolate, receiver, name, &raw mut desc, Just_ShouldThrow_148(kThrowOnError));
    if success.IsEmpty() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    if !Maybe_bool::FromJust_const(&raw const success) {
        Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kDefineGetterOrSetterWouldThrow);
    }
    // 6. Return undefined.
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn ObjectDefineAccessor_1(
    isolate: *mut Isolate,
    object: DirectHandle_JSAny,
    mut name: DirectHandle_Object,
    accessor: DirectHandle_Object,
) -> Tagged_Object {
    // 1. Let O be ? ToObject(this value).
    let mut receiver = DirectHandle_JSReceiver::new();
    let isolate__ = isolate;
    if !Object::ToObject_JSAny_DirectHandle(isolate, object, std::ptr::null::<i8>()).To_JSReceiver(&raw mut receiver) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    // 2. If IsCallable(getter) is false, throw a TypeError exception.
    if !IsCallable(accessor.op_deref()) {
        let message: MessageTemplate = if 1 == ACCESSOR_GETTER as i32 {
            message_template::kObjectGetterExpectingFunction
        } else {
            message_template::kObjectSetterExpectingFunction
        };
        let isolate___2 = isolate;
        return Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate___2), message).op_deref().base.base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // 3. Let desc be PropertyDescriptor{[[Get]]: getter, [[Enumerable]]: true,
    //                                   [[Configurable]]: true}.
    let mut desc = PropertyDescriptor::new();
    if 1 == ACCESSOR_GETTER as i32 {
        PropertyDescriptor::set_get(
            &raw mut desc,
            DirectHandle_e0a8::new_JSAny_DirectHandle_JSAny(Cast_JSAny_Object_DirectHandle(
                accessor,
                SourceLocation::CurrentIfDebug(),
            )),
        );
    } else {
        PropertyDescriptor::set_set(
            &raw mut desc,
            DirectHandle_e0a8::new_JSAny_DirectHandle_JSAny(Cast_JSAny_Object_DirectHandle(
                accessor,
                SourceLocation::CurrentIfDebug(),
            )),
        );
    }
    PropertyDescriptor::set_enumerable(&raw mut desc, true);
    PropertyDescriptor::set_configurable(&raw mut desc, true);
    let isolate___3 = isolate;
    if !Object::ToPropertyKey_Object_DirectHandle(isolate, name).To_Object(&raw mut name) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
        );
    }
    // 5. Perform ? DefinePropertyOrThrow(O, key, desc).
    // To preserve legacy behavior, we ignore errors silently rather than
    // throwing an exception.
    let success =
        JSReceiver::DefineOwnProperty(isolate, receiver, name, &raw mut desc, Just_ShouldThrow_148(kThrowOnError));
    if success.IsEmpty() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    if !Maybe_bool::FromJust_const(&raw const success) {
        Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kDefineGetterOrSetterWouldThrow);
    }
    // 6. Return undefined.
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn ObjectLookupAccessor(
    isolate: *mut Isolate,
    mut object: DirectHandle_JSAny,
    mut key: DirectHandle_Object,
    component: AccessorComponent,
) -> Tagged_Object {
    let isolate__ = isolate;
    if !Object::ToObject_JSAny_DirectHandle(isolate, object, std::ptr::null::<i8>()).To_JSAny(&raw mut object) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    let isolate___2 = isolate;
    if !Object::ToPropertyKey_Object_DirectHandle(isolate, key).To_Object(&raw mut key) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    let mut lookup_key = rt::room!(PropertyKey);
    PropertyKey::ctor_Object_DirectHandle(&raw mut lookup_key, isolate, key);
    let mut it = rt::room!(LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
        &raw mut it,
        isolate,
        object,
        lookup_key,
        LookupIterator::PROTOTYPE_CHAIN_SKIP_INTERCEPTOR,
    );
    loop {
        'next: {
            match LookupIterator::state(&raw const it) {
                LookupIterator::INTERCEPTOR
                | LookupIterator::TRANSITION
                | LookupIterator::STRING_LOOKUP_START_OBJECT => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                LookupIterator::ACCESS_CHECK => {
                    if LookupIterator::HasAccess(&raw const it) {
                        break 'next;
                    }
                    let isolate___3 = isolate;
                    if Isolate::ReportFailedAccessCheck(isolate, LookupIterator::GetHolder_JSObject(&raw const it))
                        .IsEmpty()
                    {
                        return Tagged_Object::new_TaggedImpl_1_usize(
                            ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
                        );
                    }
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                LookupIterator::JSPROXY => {
                    let mut desc = PropertyDescriptor::new();
                    let found = JSProxy::GetOwnPropertyDescriptor(
                        isolate,
                        LookupIterator::GetHolder_JSProxy(&raw const it),
                        LookupIterator::GetName(&raw mut it),
                        &raw mut desc,
                    );
                    if found.IsEmpty() {
                        return Tagged_Object::new_TaggedImpl_1_usize(
                            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
                        );
                    }
                    if Maybe_bool::FromJust_const(&raw const found) {
                        if component as i32 == ACCESSOR_GETTER as i32 && PropertyDescriptor::has_get(&raw const desc) {
                            return PropertyDescriptor::get(&raw const desc).op_deref().base;
                        }
                        if component as i32 == ACCESSOR_SETTER as i32 && PropertyDescriptor::has_set(&raw const desc) {
                            return PropertyDescriptor::set(&raw const desc).op_deref().base;
                        }
                        return Tagged_Object::new_TaggedImpl_1_usize(
                            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
                        );
                    }
                    let mut prototype = DirectHandle_JSPrototype::new();
                    let isolate___4 = isolate;
                    if !JSProxy::GetPrototype(LookupIterator::GetHolder_JSProxy(&raw const it))
                        .To_JSPrototype(&raw mut prototype)
                    {
                        return Tagged_Object::new_TaggedImpl_1_usize(
                            ReadOnlyRoots::new_Isolate_ptr(isolate___4).exception().base.base.base,
                        );
                    }
                    if IsNull_Tagged_HeapObject(prototype.op_deref().base) {
                        return Tagged_Object::new_TaggedImpl_1_usize(
                            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
                        );
                    }
                    return ObjectLookupAccessor(
                        isolate,
                        DirectHandle_JSAny::new_JSPrototype(prototype),
                        key,
                        component,
                    );
                }
                LookupIterator::WASM_OBJECT => break 'next,
                LookupIterator::TYPED_ARRAY_INDEX_NOT_FOUND | LookupIterator::DATA | LookupIterator::NOT_FOUND => {
                    return Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
                    );
                }
                LookupIterator::MODULE_NAMESPACE => {
                    // We need to trigger evaluation due to [[GetOwnProperty]].
                    // https://tc39.es/ecma262/#sec-object.prototype.__lookupGetter__
                    // https://tc39.es/ecma262/#sec-object.prototype.__lookupSetter__
                    if JSDeferredModuleNamespace::TriggersEvaluation(&raw mut it) {
                        let holder = LookupIterator::GetHolder_JSDeferredModuleNamespace(&raw const it);
                        JSDeferredModuleNamespace::EvaluateModuleSync(isolate, holder);
                        let isolate___5 = isolate;
                        if Isolate::has_exception(isolate___5) {
                            return Tagged_Object::new_TaggedImpl_1_usize(
                                ReadOnlyRoots::new_Isolate_ptr(isolate___5).exception().base.base.base,
                            );
                        }
                        return Tagged_Object::new_TaggedImpl_1_usize(
                            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
                        );
                    }
                    break 'next;
                }
                LookupIterator::ACCESSOR => {
                    let maybe_pair = LookupIterator::GetAccessors(&raw const it);
                    if IsAccessorPair(maybe_pair.op_deref()) {
                        let holder_realm = DirectHandle_NativeContext::new_Tagged_NativeContext(
                            *optional_Tagged_NativeContext::__Cr_value_51438(&mut JSReceiver::GetCreationContext(
                                LookupIterator::GetHolder_JSReceiver(&raw const it).op_arrow().op_arrow().op_arrow(),
                            )),
                            isolate,
                        );
                        return AccessorPair::GetComponent(
                            isolate,
                            holder_realm,
                            Cast_AccessorPair_Object_DirectHandle(maybe_pair, SourceLocation::CurrentIfDebug()),
                            component,
                        )
                        .op_deref()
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
        LookupIterator::Next(&raw mut it);
    }
}

pub unsafe fn Builtin_Impl_ObjectDefineGetter(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle_JSAny::new_JSAny(BuiltinArguments::at_JSAny(&raw const args, 0));
    let name = DirectHandle_Object::new_Object(BuiltinArguments::at_Object(&raw const args, 1));
    let getter = DirectHandle_Object::new_Object(BuiltinArguments::at_Object(&raw const args, 2));
    ObjectDefineAccessor_0(isolate, object, name, getter)
}

impl CppBuiltin {
    pub unsafe fn ObjectDefineGetter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ObjectDefineGetter(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ObjectDefineSetter(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle_JSAny::new_JSAny(BuiltinArguments::at_JSAny(&raw const args, 0));
    let name = DirectHandle_Object::new_Object(BuiltinArguments::at_Object(&raw const args, 1));
    let setter = DirectHandle_Object::new_Object(BuiltinArguments::at_Object(&raw const args, 2));
    ObjectDefineAccessor_1(isolate, object, name, setter)
}

impl CppBuiltin {
    pub unsafe fn ObjectDefineSetter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ObjectDefineSetter(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ObjectLookupGetter(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle_JSAny::new_JSAny(BuiltinArguments::at_JSAny(&raw const args, 0));
    let name = DirectHandle_Object::new_Object(BuiltinArguments::at_Object(&raw const args, 1));
    ObjectLookupAccessor(isolate, object, name, ACCESSOR_GETTER)
}

impl CppBuiltin {
    pub unsafe fn ObjectLookupGetter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ObjectLookupGetter(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ObjectLookupSetter(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle_JSAny::new_JSAny(BuiltinArguments::at_JSAny(&raw const args, 0));
    let name = DirectHandle_Object::new_Object(BuiltinArguments::at_Object(&raw const args, 1));
    ObjectLookupAccessor(isolate, object, name, ACCESSOR_SETTER)
}

impl CppBuiltin {
    pub unsafe fn ObjectLookupSetter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ObjectLookupSetter(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ObjectFreeze(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    if IsJSReceiver(object.op_deref()) {
        if JSReceiver::SetIntegrityLevel(
            isolate,
            Cast_JSReceiver_Object_DirectHandle(object, SourceLocation::CurrentIfDebug()),
            FROZEN,
            kThrowOnError,
        )
        .IsEmpty()
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
            );
        }
    }
    object.op_deref()
}

impl CppBuiltin {
    pub unsafe fn ObjectFreeze(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ObjectFreeze(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ObjectPrototypeGetProto(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. Let O be ? ToObject(this value).
    let mut receiver = DirectHandle_JSReceiver::new();
    let isolate__ = isolate;
    if !Object::ToObject_JSAny_Handle(isolate, BuiltinArguments::receiver(&raw const args), std::ptr::null::<i8>())
        .To_JSReceiver(&raw mut receiver)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    let mut result__ = DirectHandle_JSPrototype::new();
    let isolate___2 = isolate;
    if !JSReceiver::GetPrototype(isolate, receiver).To_JSPrototype(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn ObjectPrototypeGetProto(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ObjectPrototypeGetProto(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ObjectPrototypeSetProto(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. Let O be ? RequireObjectCoercible(this value).
    let object = DirectHandle_Object::new_JSAny(BuiltinArguments::receiver(&raw const args));
    if IsNullOrUndefined(object.op_deref()) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kCalledOnNullOrUndefined,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"set Object.prototype.__proto__".as_ptr(),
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
    // 2. If Type(proto) is neither Object nor Null, return undefined.
    let proto = DirectHandle_Object::new_Object(BuiltinArguments::at_Object(&raw const args, 1));
    if !IsNull(proto.op_deref()) && !IsJSReceiver(proto.op_deref()) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    // 3. If Type(O) is not Object, return undefined.
    if !IsJSReceiver(object.op_deref()) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    let receiver = Cast_JSReceiver_Object_DirectHandle(object, SourceLocation::CurrentIfDebug());
    if JSReceiver::SetPrototype(isolate, receiver, proto, true, kThrowOnError).IsEmpty() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    // Return undefined.
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

impl CppBuiltin {
    pub unsafe fn ObjectPrototypeSetProto(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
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
    let object = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    let mut receiver = DirectHandle_JSReceiver::new();
    let isolate__ = isolate;
    if !Object::ToObject_Object_DirectHandle(isolate, object, std::ptr::null::<i8>()).To_JSReceiver(&raw mut receiver) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    let mut keys = DirectHandle_FixedArray::new();
    let isolate___2 = isolate;
    if !KeyAccumulator::GetKeys_Isolate_ptr(
        isolate,
        receiver,
        key_collection_mode::kOwnOnly,
        filter,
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

pub unsafe fn Builtin_Impl_ObjectGetOwnPropertySymbols(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    GetOwnPropertyKeys(isolate, args, SKIP_STRINGS)
}

impl CppBuiltin {
    pub unsafe fn ObjectGetOwnPropertySymbols(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ObjectGetOwnPropertySymbols(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ObjectIsFrozen(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    let result: Maybe_bool = if IsJSReceiver(object.op_deref()) {
        JSReceiver::TestIntegrityLevel(
            isolate,
            Cast_JSReceiver_Object_DirectHandle(object, SourceLocation::CurrentIfDebug()),
            FROZEN,
        )
    } else {
        Just_bool_148(true)
    };
    if result.IsEmpty() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate)
            .boolean_value(Maybe_bool::FromJust_const(&raw const result))
            .base
            .base
            .base,
    )
}

impl CppBuiltin {
    pub unsafe fn ObjectIsFrozen(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ObjectIsFrozen(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ObjectIsSealed(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    let result: Maybe_bool = if IsJSReceiver(object.op_deref()) {
        JSReceiver::TestIntegrityLevel(
            isolate,
            Cast_JSReceiver_Object_DirectHandle(object, SourceLocation::CurrentIfDebug()),
            SEALED,
        )
    } else {
        Just_bool_148(true)
    };
    if result.IsEmpty() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate)
            .boolean_value(Maybe_bool::FromJust_const(&raw const result))
            .base
            .base
            .base,
    )
}

impl CppBuiltin {
    pub unsafe fn ObjectIsSealed(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ObjectIsSealed(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ObjectGetOwnPropertyDescriptors(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    let mut receiver = DirectHandle_JSReceiver::new();
    let isolate__ = isolate;
    if !Object::ToObject_Object_DirectHandle(isolate, object, std::ptr::null::<i8>()).To_JSReceiver(&raw mut receiver) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    let mut keys = DirectHandle_FixedArray::new();
    let isolate___2 = isolate;
    if !KeyAccumulator::GetKeys_Isolate_ptr(
        isolate,
        receiver,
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
    let descriptors = DirectHandle_JSObject::new_JSObject(Factory::NewJSObject(
        Isolate::factory(isolate),
        DirectHandle_JSFunction::new_JSFunction(Isolate::object_function(isolate)),
        allocation_type::kYoung,
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    ));
    let keys_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
        &raw const (*keys.op_arrow().op_arrow().op_arrow()).base.base,
    ));
    for i in 0..keys_len {
        let key = DirectHandle_Name::new_Tagged_Name_Isolate_ptr(
            Cast_Name_Object_Tagged(
                TaggedArrayBase_FixedArray_Object::get(
                    keys.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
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
            DirectHandle_Object::new_Name_DirectHandle_Name(key),
            &raw mut descriptor,
        );
        if did_get_descriptor.IsEmpty() {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
            );
        }
        if !Maybe_bool::FromJust_const(&raw const did_get_descriptor) {
            continue;
        }
        let from_descriptor = DirectHandle_Object::new_JSObject_DirectHandle_JSObject(PropertyDescriptor::ToObject(
            &raw mut descriptor,
            isolate,
        ));
        let success = JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
            isolate,
            DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(descriptors),
            key,
            from_descriptor,
            Just_ShouldThrow_148(kDontThrow),
        );
        rt::check!(Maybe_bool::FromJust_const(&raw const success), V8_Fatal, c"success.FromJust()");
    }
    Tagged_Object::new_TaggedImpl_1_usize(descriptors.op_deref().base.base)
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

pub unsafe fn Builtin_Impl_ObjectSeal(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    if IsJSReceiver(object.op_deref()) {
        if JSReceiver::SetIntegrityLevel(
            isolate,
            Cast_JSReceiver_Object_DirectHandle(object, SourceLocation::CurrentIfDebug()),
            SEALED,
            kThrowOnError,
        )
        .IsEmpty()
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
            );
        }
    }
    object.op_deref()
}

impl CppBuiltin {
    pub unsafe fn ObjectSeal(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ObjectSeal(args, isolate).base.ptr()
    }
}
