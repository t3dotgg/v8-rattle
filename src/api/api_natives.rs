// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/api/api-natives.cc, src/api/api-natives.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_isolate;
use crate::include::v8_data::Data;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::{NULL_MAYBE, just};
use crate::include::v8_object::SideEffectType;
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, Intrinsic, Signature};
use crate::include::v8_value::Value;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, check_eq};
use crate::src::base::vector::{Vector, vector_of_array_ref};
use crate::src::builtins::builtins::Builtins;
use crate::src::common::globals::{
    AllocationHint, AllocationType, EMBEDDER_DATA_SLOT_SIZE, ExtendedMapKind, NewJSObjectType, ShouldThrow, StoreOrigin,
};
use crate::src::execution::isolate::{
    Isolate, SaveContext, assign_return_on_exception, maybe_return_null, return_on_exception,
};
use crate::src::execution::protectors::Protectors;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, direct_handle_tagged, handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::{Factory, JSFunctionBuilder};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::casting::{CastTraitsImpl, cast, try_cast_object_direct_handle};
use crate::src::objects::cell::Cell;
use crate::src::objects::code::Code;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::fixed_array::{ArrayList, FixedArray, TaggedArrayBase};
use crate::src::objects::heap_object::{
    HeapObject, is_array_list, is_function_template_info, is_js_function_heap_object, is_object_template_info,
    is_object_template_info_heap_object, is_string_heap_object,
};
use crate::src::objects::instance_type::{InstanceType, is_js_api_wrapper_object_map};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_interceptor_map::JSInterceptorMap;
use crate::src::objects::js_objects::{JSObject, JSReceiver, JSSpecialObject};
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration, PropertyKey};
use crate::src::objects::map::{ExtendedMap, Map};
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::{
    CastTraitsJSReceiver, EnforceDefineSemantics, Object, TransitionKindFlag, WriteBarrierMode,
};
use crate::src::objects::oddball::{CastTraitsNull, Null, Undefined};
use crate::src::objects::oddball_predicates::{is_the_hole_object, is_undefined, is_undefined_object};
use crate::src::objects::property_details::{
    DONT_ENUM, PropertyAttributes, PropertyConstness, PropertyDetails, PropertyKind,
};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi, TaggedUnion};
use crate::src::objects::templates::{
    CachingMode, FunctionTemplateInfo, ObjectTemplateInfo, TemplateInfo, TemplateInfoWithProperties,
};
use crate::src::objects::union::{JSAny, JSPrototype, Union};
use crate::src::roots::roots::ReadOnlyRoots;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiNatives {
    pub _empty: u8,
}

impl ApiNatives {
    pub const INITIAL_FUNCTION_CACHE_SIZE: i32 = 256;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InvokeScope {
    pub isolate: *mut Isolate,
    pub save_context: SaveContext,
}

impl InvokeScope {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate = isolate;
        SaveContext::construct(&raw mut (*this).save_context, isolate);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        let has_exception = Isolate::has_exception((*this).isolate);
        if has_exception {
            Isolate::report_pending_messages((*this).isolate, true);
        } else {
            Isolate::clear_pending_message((*this).isolate);
        }
        SaveContext::destroy(&raw mut (*this).save_context);
    }
}

impl rt::Destroy for InvokeScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut InvokeScope) { InvokeScope::destroy(this) }
}

pub unsafe fn instantiate_function(
    isolate: *mut Isolate,
    data: DirectHandle<FunctionTemplateInfo>,
    maybe_name: MaybeDirectHandle<Name>,
) -> MaybeHandle<JSFunction> {
    instantiate_function_native_context(
        isolate,
        DirectHandle::<NativeContext>::from_handle(Isolate::native_context(isolate)),
        data,
        maybe_name,
    )
}

pub unsafe fn instantiate(
    isolate: *mut Isolate,
    data: DirectHandle<Object>,
    maybe_name: MaybeDirectHandle<Name>,
) -> MaybeDirectHandle<Object> {
    if is_function_template_info(data.deref_object()) {
        MaybeDirectHandle::<Object>::from_maybe_handle_2::<JSFunction>(instantiate_function(
            isolate,
            cast::<DirectHandle<Object>, DirectHandle<FunctionTemplateInfo>, FunctionTemplateInfo, Object>(data),
            maybe_name,
        ))
    } else if is_object_template_info(data.deref_object()) {
        MaybeDirectHandle::<Object>::from_maybe_handle_2::<JSObject>(instantiate_object(
            isolate,
            cast::<DirectHandle<Object>, DirectHandle<ObjectTemplateInfo>, ObjectTemplateInfo, Object>(data),
            DirectHandle::<JSReceiver>::new(),
            false,
        ))
    } else {
        MaybeDirectHandle::<Object>::from_direct_handle(data)
    }
}

pub unsafe fn define_accessor_property(
    isolate: *mut Isolate,
    object: DirectHandle<JSObject>,
    name: DirectHandle<Name>,
    mut getter: DirectHandle<Object>,
    mut setter: DirectHandle<Object>,
    attributes: PropertyAttributes,
) -> MaybeDirectHandle<Object> {
    if is_function_template_info(getter.deref_object())
        && FunctionTemplateInfo::break_at_entry(
            cast::<TaggedObject, Tagged<FunctionTemplateInfo>, FunctionTemplateInfo, Object>(getter.deref_object())
                .arrow(),
            isolate,
        )
    {
        if !instantiate_function(
            isolate,
            cast::<DirectHandle<Object>, DirectHandle<FunctionTemplateInfo>, FunctionTemplateInfo, Object>(getter),
            MaybeDirectHandle::<Name>::new(),
        )
        .to_direct_handle_2::<Object>(&raw mut getter)
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let trampoline = DirectHandle::<Code>::from_handle(Builtins::code_handle(
            Isolate::builtins(isolate),
            builtin::DebugBreakTrampoline,
        ));
        JSFunction::update_code(
            cast::<DirectHandle<Object>, DirectHandle<JSFunction>, JSFunction, Object>(getter).arrow().arrow().arrow(),
            isolate,
            trampoline.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
    if is_function_template_info(setter.deref_object())
        && FunctionTemplateInfo::break_at_entry(
            cast::<TaggedObject, Tagged<FunctionTemplateInfo>, FunctionTemplateInfo, Object>(setter.deref_object())
                .arrow(),
            isolate,
        )
    {
        if !instantiate_function(
            isolate,
            cast::<DirectHandle<Object>, DirectHandle<FunctionTemplateInfo>, FunctionTemplateInfo, Object>(setter),
            MaybeDirectHandle::<Name>::new(),
        )
        .to_direct_handle_2::<Object>(&raw mut setter)
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let trampoline = DirectHandle::<Code>::from_handle(Builtins::code_handle(
            Isolate::builtins(isolate),
            builtin::DebugBreakTrampoline,
        ));
        JSFunction::update_code(
            cast::<DirectHandle<Object>, DirectHandle<JSFunction>, JSFunction, Object>(setter).arrow().arrow().arrow(),
            isolate,
            trampoline.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
    if JSObject::define_own_accessor_ignore_attributes_js_object(object, name, getter, setter, attributes).is_empty() {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    MaybeDirectHandle::from_direct_handle_js_object(object)
}

pub unsafe fn define_data_property(
    isolate: *mut Isolate,
    object: DirectHandle<JSObject>,
    name: DirectHandle<Name>,
    prop_data: DirectHandle<Object>,
    attributes: PropertyAttributes,
) -> MaybeDirectHandle<Object> {
    let mut value = DirectHandle::<Object>::new();
    if !instantiate(isolate, prop_data, MaybeDirectHandle::<Name>::from_direct_handle(name)).to(&raw mut value) {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    rt::local!(key = PropertyKey::construct_direct_handle(isolate, name));
    rt::local!(
        it = LookupIterator::construct_with_key(
            isolate,
            DirectHandle::<JSAny>::from_direct_handle_js_object(object),
            *key,
            LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
        )
    );
    maybe_return_null!(Object::add_data_property(
        it,
        value,
        attributes,
        just::<ShouldThrow>(ShouldThrow::ThrowOnError),
        StoreOrigin::Named,
        EnforceDefineSemantics::Set
    ));
    MaybeDirectHandle::from_direct_handle(value)
}

pub unsafe fn disable_access_checks(isolate: *mut Isolate, object: DirectHandle<JSObject>) {
    let old_map =
        DirectHandle::<Map>::with_object(HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject), isolate);
    // Copy map so it won't interfere constructor's initial map.
    let new_map = DirectHandle::<Map>::from_handle(Map::copy(
        isolate,
        old_map,
        c"DisableAccessChecks".as_ptr(),
        TransitionKindFlag::SPECIAL_TRANSITION,
    ));
    Map::set_is_access_check_needed(new_map.arrow().arrow().arrow(), false);
    JSObject::migrate_to_map(isolate, object, new_map, 0);
}

pub unsafe fn enable_access_checks(isolate: *mut Isolate, object: DirectHandle<JSObject>) {
    let old_map =
        DirectHandle::<Map>::with_object(HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject), isolate);
    // Copy map so it won't interfere constructor's initial map.
    let new_map = DirectHandle::<Map>::from_handle(Map::copy(
        isolate,
        old_map,
        c"EnableAccessChecks".as_ptr(),
        TransitionKindFlag::SPECIAL_TRANSITION,
    ));
    Map::set_is_access_check_needed(new_map.arrow().arrow().arrow(), true);
    Map::set_may_have_interesting_properties(new_map.arrow().arrow().arrow(), true);
    JSObject::migrate_to_map(isolate, object, new_map, 0);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckDisableScope {
    pub isolate: *mut Isolate,
    pub disabled: bool,
    pub obj: DirectHandle<JSObject>,
}

impl AccessCheckDisableScope {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, obj: DirectHandle<JSObject>) -> Self {
        let this = Self {
            isolate,
            disabled: Map::is_access_check_needed(
                HeapObject::map(obj.arrow().arrow().arrow() as *const HeapObject).arrow(),
            ),
            obj,
        };
        if this.disabled {
            disable_access_checks(this.isolate, this.obj);
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*this).disabled {
            enable_access_checks((*this).isolate, (*this).obj);
        }
    }
}

impl rt::Destroy for AccessCheckDisableScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut AccessCheckDisableScope) { AccessCheckDisableScope::destroy(this) }
}

pub unsafe fn get_intrinsic(isolate: *mut Isolate, intrinsic: Intrinsic) -> TaggedObject {
    let native_context = DirectHandle::<Context>::from_handle_native_context(Isolate::native_context(isolate));
    match intrinsic {
        Intrinsic::ArrayProto_entries => TaggedObject::from_tagged_impl(
            Context::array_entries_iterator(native_context.arrow().arrow().arrow()).base.base,
        ),
        Intrinsic::ArrayProto_forEach => TaggedObject::from_tagged_impl(
            Context::array_for_each_iterator(native_context.arrow().arrow().arrow()).base.base,
        ),
        Intrinsic::ArrayProto_keys => TaggedObject::from_tagged_impl(
            Context::array_keys_iterator(native_context.arrow().arrow().arrow()).base.base,
        ),
        Intrinsic::ArrayProto_values => TaggedObject::from_tagged_impl(
            Context::array_values_iterator(native_context.arrow().arrow().arrow()).base.base,
        ),
        Intrinsic::ArrayPrototype => TaggedObject::from_tagged_impl(
            Context::initial_array_prototype(native_context.arrow().arrow().arrow()).base.base,
        ),
        Intrinsic::AsyncIteratorPrototype => TaggedObject::from_tagged_impl(
            Context::initial_async_iterator_prototype(native_context.arrow().arrow().arrow()).base.base,
        ),
        Intrinsic::ErrorPrototype => TaggedObject::from_tagged_impl(
            Context::initial_error_prototype(native_context.arrow().arrow().arrow()).base.base,
        ),
        Intrinsic::IteratorPrototype => TaggedObject::from_tagged_impl(
            Context::initial_iterator_prototype(native_context.arrow().arrow().arrow()).base.base,
        ),
        Intrinsic::MapIteratorPrototype => TaggedObject::from_tagged_impl(
            Context::initial_map_iterator_prototype(native_context.arrow().arrow().arrow()).base.base,
        ),
        Intrinsic::ObjProto_valueOf => TaggedObject::from_tagged_impl(
            Context::object_value_of_function(native_context.arrow().arrow().arrow()).base.base,
        ),
        Intrinsic::SetIteratorPrototype => TaggedObject::from_tagged_impl(
            Context::initial_set_iterator_prototype(native_context.arrow().arrow().arrow()).base.base,
        ),
    }
}

pub unsafe fn configure_instance<TemplateInfoT: Copy>(
    isolate: *mut Isolate,
    obj: Handle<JSObject>,
    data: DirectHandle<TemplateInfoT>,
) -> MaybeHandle<JSObject>
where
    TemplateInfoT: GetParent,
{
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Disable access checks while instantiating the object.
    let _access_check_scope =
        rt::scoped(AccessCheckDisableScope::new(isolate, DirectHandle::<JSObject>::from_handle(obj)));
    // Walk the inheritance chain and copy all accessors to current object.
    let mut max_number_of_properties: i32 = 0;
    let mut info = data.deref();
    while !info.base.is_null() {
        let props = TaggedObject::from_tagged_impl(
            TemplateInfoWithProperties::property_accessors(info.arrow() as *const TemplateInfoWithProperties).base.base,
        );
        if !is_undefined_object(props) {
            max_number_of_properties = max_number_of_properties.wrapping_add(ArrayList::length(
                cast::<TaggedObject, Tagged<ArrayList>, ArrayList, Object>(props).arrow(),
            ));
        }
        info = <TemplateInfoT as GetParent>::get_parent(info.arrow(), isolate);
    }
    if max_number_of_properties > 0 {
        let mut valid_descriptors: i32 = 0;
        // Use a temporary FixedArray to accumulate unique accessors.
        let array = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            max_number_of_properties as u32,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        // TODO(leszeks): Avoid creating unnecessary handles for cases where we
        // don't need to append anything.
        let mut temp = DirectHandle::<TemplateInfoT>::with_object(data.deref(), isolate);
        while !temp.deref().base.is_null() {
            // Accumulate accessors.
            let maybe_properties = TaggedObject::from_tagged_impl(
                TemplateInfoWithProperties::property_accessors(
                    temp.arrow().arrow().arrow() as *const TemplateInfoWithProperties
                )
                .base
                .base,
            );
            if !is_undefined_object(maybe_properties) {
                valid_descriptors = AccessorInfo::append_unique(
                    isolate,
                    direct_handle_tagged::<TaggedObject, Object>(maybe_properties, isolate),
                    array,
                    valid_descriptors,
                );
            }
            temp = direct_handle_tagged::<Tagged<TemplateInfoT>, TemplateInfoT>(
                <TemplateInfoT as GetParent>::get_parent(temp.arrow().arrow().arrow(), isolate),
                isolate,
            );
        }
        // Install accumulated accessors.
        for i in 0..valid_descriptors {
            let accessor = DirectHandle::<AccessorInfo>::with_object(
                cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(
                    <TaggedArrayBase<FixedArray, Object>>::get(
                        array.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i as u32,
                    ),
                ),
                isolate,
            );
            let name = DirectHandle::<Name>::with_object(
                cast::<Tagged<Name>, Tagged<Name>, Name, Name>(AccessorInfo::name(accessor.arrow().arrow().arrow())),
                isolate,
            );
            JSObject::set_accessor(
                DirectHandle::<JSObject>::from_handle(obj),
                name,
                accessor,
                AccessorInfo::initial_property_attributes(accessor.arrow().arrow().arrow()),
            )
            .assert();
        }
    }
    let maybe_property_list = TaggedObject::from_tagged_impl(
        TemplateInfoWithProperties::property_list(data.arrow().arrow().arrow() as *const TemplateInfoWithProperties)
            .base
            .base,
    );
    if is_undefined_object(maybe_property_list) {
        return MaybeHandle::from_handle::<JSObject>(obj);
    }
    let properties = DirectHandle::<ArrayList>::with_object(
        cast::<TaggedObject, Tagged<ArrayList>, ArrayList, Object>(maybe_property_list),
        isolate,
    );
    // The properties list consists of tuples describing each property:
    //  - <name, property details, property value> (data property),
    //  - <name, property details, getter, setter> (accessor property),
    //  - <name, intrinsic marker, property details, property value>
    //    (intrinsic data property).
    // See ApiNatives::add_data_property()/AddAccessorProperty() for details.
    let properties_length = ArrayList::length(properties.arrow().arrow().arrow());
    if properties_length == 0 {
        return MaybeHandle::from_handle::<JSObject>(obj);
    }
    let mut properties_count: i32 = 0;
    let mut i: i32 = 0;
    while i < properties_length {
        let name = direct_handle_tagged::<Tagged<Name>, Name>(
            cast::<TaggedObject, Tagged<Name>, Name, Object>(TaggedArrayBase::<ArrayList, Object, HeapObject>::get(
                properties.arrow().arrow().arrow() as *const TaggedArrayBase<ArrayList, Object, HeapObject>,
                i as u32,
            )),
            isolate,
        );
        i += 1;
        let bit = TaggedArrayBase::<ArrayList, Object, HeapObject>::get(
            properties.arrow().arrow().arrow() as *const TaggedArrayBase<ArrayList, Object, HeapObject>,
            i as u32,
        );
        i = i.wrapping_add(1);
        if is_smi_object(bit) {
            let details = PropertyDetails::from_smi(cast::<TaggedObject, TaggedSmi, Smi, Object>(bit));
            let attributes = details.attributes();
            let kind = details.kind();
            if matches!(kind, PropertyKind::Data) {
                let prop_data = handle::<TaggedObject, Object>(
                    TaggedArrayBase::<ArrayList, Object, HeapObject>::get(
                        properties.arrow().arrow().arrow() as *const TaggedArrayBase<ArrayList, Object, HeapObject>,
                        i as u32,
                    ),
                    isolate,
                );
                i = i.wrapping_add(1);
                return_on_exception!(define_data_property(
                    isolate,
                    DirectHandle::<JSObject>::from_handle(obj),
                    name,
                    DirectHandle::<Object>::from_handle(prop_data),
                    attributes
                ));
            } else {
                let getter = direct_handle_tagged::<TaggedObject, Object>(
                    TaggedArrayBase::<ArrayList, Object, HeapObject>::get(
                        properties.arrow().arrow().arrow() as *const TaggedArrayBase<ArrayList, Object, HeapObject>,
                        i as u32,
                    ),
                    isolate,
                );
                i = i.wrapping_add(1);
                let setter = direct_handle_tagged::<TaggedObject, Object>(
                    TaggedArrayBase::<ArrayList, Object, HeapObject>::get(
                        properties.arrow().arrow().arrow() as *const TaggedArrayBase<ArrayList, Object, HeapObject>,
                        i as u32,
                    ),
                    isolate,
                );
                i = i.wrapping_add(1);
                return_on_exception!(define_accessor_property(
                    isolate,
                    DirectHandle::<JSObject>::from_handle(obj),
                    name,
                    getter,
                    setter,
                    attributes
                ));
            }
        } else {
            // Intrinsic data property --- Get appropriate value from the current
            // context.
            let details = PropertyDetails::from_smi(cast::<TaggedObject, TaggedSmi, Smi, Object>(TaggedArrayBase::<
                ArrayList,
                Object,
                HeapObject,
            >::get(
                properties.arrow().arrow().arrow() as *const TaggedArrayBase<ArrayList, Object, HeapObject>,
                i as u32,
            )));
            i = i.wrapping_add(1);
            let attributes = details.attributes();
            let intrinsic = Intrinsic::from_raw(Smi::to_int(TaggedArrayBase::<ArrayList, Object, HeapObject>::get(
                properties.arrow().arrow().arrow() as *const TaggedArrayBase<ArrayList, Object, HeapObject>,
                i as u32,
            )) as u32);
            i = i.wrapping_add(1);
            let prop_data = handle::<TaggedObject, Object>(get_intrinsic(isolate, intrinsic), isolate);
            return_on_exception!(define_data_property(
                isolate,
                DirectHandle::<JSObject>::from_handle(obj),
                name,
                DirectHandle::<Object>::from_handle(prop_data),
                attributes
            ));
        }
        properties_count = properties_count.wrapping_add(1);
    }
    check_eq!(
        properties_count,
        TemplateInfoWithProperties::number_of_properties(
            data.arrow().arrow().arrow() as *const TemplateInfoWithProperties
        ),
        c"properties_count == data->number_of_properties()"
    );
    MaybeHandle::from_handle::<JSObject>(obj)
}

pub trait GetParent: Sized {
    unsafe fn get_parent(this: *mut Self, isolate: *mut Isolate) -> Tagged<Self>;
}

pub unsafe fn is_simple_instantiation(
    isolate: *mut Isolate,
    info: Tagged<ObjectTemplateInfo>,
    new_target: Tagged<JSReceiver>,
) -> bool {
    if !is_js_function_heap_object(new_target.base) {
        return false;
    }
    let fun = cast::<Tagged<JSReceiver>, Tagged<JSFunction>, JSFunction, JSReceiver>(new_target);
    if !SharedFunctionInfo::is_api_function(JSFunction::shared(fun.arrow()).arrow()) {
        return false;
    }
    if SharedFunctionInfo::api_func_data(JSFunction::shared(fun.arrow()).arrow())
        .base
        .base
        .ne(ObjectTemplateInfo::constructor(info.arrow()).base.base)
    {
        return false;
    }
    if ObjectTemplateInfo::immutable_proto(info.arrow()) {
        return false;
    }
    JSFunction::native_context(fun.arrow()).base.base.eq(Isolate::raw_native_context(isolate).base.base)
}

pub unsafe fn instantiate_object(
    isolate: *mut Isolate,
    info: DirectHandle<ObjectTemplateInfo>,
    mut new_target: DirectHandle<JSReceiver>,
    is_prototype: bool,
) -> MaybeHandle<JSObject> {
    let mut constructor = DirectHandle::<JSFunction>::new();
    let mut should_cache = TemplateInfo::is_cacheable(info.arrow().arrow().arrow() as *const TemplateInfo);
    if !new_target.is_null() {
        if is_simple_instantiation(isolate, info.deref(), new_target.deref()) {
            constructor =
                cast::<DirectHandle<JSReceiver>, DirectHandle<JSFunction>, JSFunction, JSReceiver>(new_target);
        } else {
            // Disable caching for subclass instantiation.
            should_cache = false;
        }
    }
    // Fast path.
    let mut result = Handle::<JSObject>::new();
    if should_cache {
        if TemplateInfo::probe_instantiations_cache_as::<JSObject>(
            isolate,
            DirectHandle::<NativeContext>::from_handle(Isolate::native_context(isolate)),
            DirectHandle::<TemplateInfo>::from_direct_handle_object_template_info(info),
            CachingMode::Limited,
        )
        .to_handle(&raw mut result)
        {
            return MaybeHandle::from_handle::<JSObject>(Factory::copy_js_object(
                Isolate::factory(isolate),
                DirectHandle::<JSObject>::from_handle(result),
            ));
        }
    }
    if constructor.is_null() {
        let maybe_constructor_info =
            TaggedObject::from_tagged_impl(ObjectTemplateInfo::constructor(info.arrow().arrow().arrow()).base.base);
        if is_undefined_object(maybe_constructor_info) {
            constructor = DirectHandle::<JSFunction>::from_handle(Isolate::object_function(isolate));
        } else {
            // Enter a new scope.  Recursion could otherwise create a lot of handles.
            rt::scoped!(HandleScope, scope = HandleScope::new(isolate));
            let cons_templ = DirectHandle::<FunctionTemplateInfo>::with_object(
                cast::<TaggedObject, Tagged<FunctionTemplateInfo>, FunctionTemplateInfo, Object>(
                    maybe_constructor_info,
                ),
                isolate,
            );
            let mut tmp_constructor = DirectHandle::<JSFunction>::new();
            if !instantiate_function(isolate, cons_templ, MaybeDirectHandle::<Name>::new())
                .to_direct_handle(&raw mut tmp_constructor)
            {
                return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
            }
            constructor = HandleScope::close_and_escape_direct_handle::<JSFunction>(&raw mut scope, tmp_constructor);
        }
        if new_target.is_null() {
            new_target = DirectHandle::<JSReceiver>::from_direct_handle_js_function(constructor);
        }
    }
    let new_js_object_type: NewJSObjectType = if JSFunction::has_initial_map(constructor.arrow().arrow().arrow())
        && is_js_api_wrapper_object_map(JSFunction::initial_map(constructor.arrow().arrow().arrow()))
    {
        NewJSObjectType::MaybeEmbedderFieldsAndApiWrapper
    } else {
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper
    };
    let mut object = Handle::<JSObject>::new();
    if !JSObject::make(constructor, new_target, DirectHandle::<AllocationSite>::new(), new_js_object_type)
        .to(&raw mut object)
    {
        return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
    }
    if is_prototype {
        JSObject::optimize_as_prototype(DirectHandle::<JSObject>::from_handle(object), true);
    }
    if !configure_instance::<ObjectTemplateInfo>(isolate, object, info).to(&raw mut result) {
        return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
    }
    if ObjectTemplateInfo::immutable_proto(info.arrow().arrow().arrow()) {
        JSObject::set_immutable_proto(isolate, DirectHandle::<JSObject>::from_handle(object));
    }
    if !is_prototype {
        // Keep prototypes in slow-mode. Let them be lazily turned fast later on.
        // TODO(dcarney): is this necessary?
        JSObject::migrate_slow_to_fast(
            DirectHandle::<JSObject>::from_handle(result),
            0,
            c"ApiNatives::InstantiateObject".as_ptr(),
        );
        // Don't cache prototypes.
        if should_cache {
            TemplateInfo::cache_template_instantiation(
                isolate,
                DirectHandle::<NativeContext>::from_handle(Isolate::native_context(isolate)),
                DirectHandle::<TemplateInfo>::from_direct_handle_object_template_info(info),
                CachingMode::Limited,
                DirectHandle::<Object>::from_handle_js_object(result),
            );
            result = Factory::copy_js_object(Isolate::factory(isolate), DirectHandle::<JSObject>::from_handle(result));
        }
    }
    MaybeHandle::from_handle::<JSObject>(result)
}

pub unsafe fn get_instance_prototype(
    isolate: *mut Isolate,
    function_template: DirectHandle<Object>,
) -> MaybeDirectHandle<Object> {
    // Enter a new scope.  Recursion could otherwise create a lot of handles.
    rt::scoped!(HandleScope, scope = HandleScope::new(isolate));
    let mut parent_instance = DirectHandle::<JSFunction>::new();
    assign_return_on_exception!(
        &raw mut parent_instance,
        instantiate_function(
            isolate,
            cast::<DirectHandle<Object>, DirectHandle<FunctionTemplateInfo>, FunctionTemplateInfo, Object>(
                function_template
            ),
            MaybeDirectHandle::<Name>::new()
        )
    );
    let mut instance_prototype = Handle::<Object>::new();
    // TODO(cbruni): decide what to do here.
    if !JSReceiver::get_property(
        isolate,
        DirectHandle::<JSReceiver>::from_direct_handle_js_function(parent_instance),
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::prototype_string(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
    )
    .to(&raw mut instance_prototype)
    {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    MaybeDirectHandle::from_handle::<Object>(HandleScope::close_and_escape_object_handle(
        &raw mut scope,
        instance_prototype,
    ))
}

pub unsafe fn instantiate_function_native_context(
    isolate: *mut Isolate,
    native_context: DirectHandle<NativeContext>,
    info: DirectHandle<FunctionTemplateInfo>,
    maybe_name: MaybeDirectHandle<Name>,
) -> MaybeHandle<JSFunction> {
    let should_cache = TemplateInfo::is_cacheable(info.arrow().arrow().arrow() as *const TemplateInfo);
    if should_cache {
        let mut result = Handle::<JSObject>::new();
        if TemplateInfo::probe_instantiations_cache_as::<JSObject>(
            isolate,
            native_context,
            DirectHandle::<TemplateInfo>::from_direct_handle_function_template_info(info),
            CachingMode::Unlimited,
        )
        .to_handle(&raw mut result)
        {
            return MaybeHandle::from_handle::<JSFunction>(cast::<
                Handle<JSObject>,
                Handle<JSFunction>,
                JSFunction,
                JSObject,
            >(result));
        }
    }
    let mut prototype = DirectHandle::<Object>::new();
    if !FunctionTemplateInfo::remove_prototype(info.arrow().arrow().arrow()) {
        let prototype_templ = DirectHandle::<Object>::with_object_object(
            TaggedObject::from_tagged_impl(
                FunctionTemplateInfo::get_prototype_template(info.arrow().arrow().arrow()).base.base,
            ),
            isolate,
        );
        if is_undefined_object(prototype_templ.deref_object()) {
            let protoype_provider_templ = DirectHandle::<Object>::with_object_object(
                TaggedObject::from_tagged_impl(
                    FunctionTemplateInfo::get_prototype_provider_template(info.arrow().arrow().arrow()).base.base,
                ),
                isolate,
            );
            if is_undefined_object(protoype_provider_templ.deref_object()) {
                prototype = DirectHandle::<Object>::from_handle_js_object(Factory::new_js_object(
                    Isolate::factory(isolate),
                    direct_handle_tagged::<Tagged<JSFunction>, JSFunction>(
                        Context::object_function(native_context.arrow().arrow().arrow() as *const Context),
                        isolate,
                    ),
                    AllocationType::Young,
                    NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
                ));
            } else if !get_instance_prototype(isolate, protoype_provider_templ).to(&raw mut prototype) {
                return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
            }
        } else if !instantiate_object(
            isolate,
            cast::<DirectHandle<Object>, DirectHandle<ObjectTemplateInfo>, ObjectTemplateInfo, Object>(prototype_templ),
            DirectHandle::<JSReceiver>::new(),
            true,
        )
        .to_direct_handle_2::<Object>(&raw mut prototype)
        {
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let parent = DirectHandle::<Object>::with_object_object(
            TaggedObject::from_tagged_impl(
                FunctionTemplateInfo::get_parent_template(info.arrow().arrow().arrow()).base.base,
            ),
            isolate,
        );
        if !is_undefined_object(parent.deref_object()) {
            let mut parent_prototype = DirectHandle::<Object>::new();
            if !get_instance_prototype(isolate, parent).to(&raw mut parent_prototype) {
                return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
            }
            let mut checked_parent_prototype = DirectHandle::<JSPrototype>::new();
            check!(
                try_cast_object_direct_handle::<
                    JSPrototype,
                    CastTraitsImpl<JSReceiver>,
                    CastTraitsJSReceiver,
                    CastTraitsImpl<Null>,
                    CastTraitsNull,
                >(parent_prototype, &raw mut checked_parent_prototype),
                c"TryCast(parent_prototype, &checked_parent_prototype)"
            );
            JSObject::force_set_prototype(
                isolate,
                cast::<DirectHandle<Object>, DirectHandle<JSObject>, JSObject, Object>(prototype),
                checked_parent_prototype,
            );
        }
    }
    let mut function_type = instance_types::JS_SPECIAL_API_OBJECT_TYPE;
    if !FunctionTemplateInfo::needs_access_check(info.arrow().arrow().arrow())
        && is_undefined(FunctionTemplateInfo::get_named_property_handler(info.arrow().arrow().arrow()).base)
        && is_undefined(FunctionTemplateInfo::get_indexed_property_handler(info.arrow().arrow().arrow()).base)
    {
        function_type = instance_types::JS_API_OBJECT_TYPE;
    }
    let function = ApiNatives::create_api_function(isolate, native_context, info, prototype, function_type, maybe_name);
    if should_cache {
        // Cache the function.
        TemplateInfo::cache_template_instantiation(
            isolate,
            native_context,
            DirectHandle::<TemplateInfo>::from_direct_handle_function_template_info(info),
            CachingMode::Unlimited,
            DirectHandle::<Object>::from_handle_js_function(function),
        );
    }
    let mut result = MaybeDirectHandle::<JSObject>::from_maybe_handle(configure_instance::<FunctionTemplateInfo>(
        isolate,
        Handle::<JSObject>::from_handle::<JSFunction>(function),
        info,
    ));
    if result.is_null() {
        // Uncache on error.
        TemplateInfo::uncache_template_instantiation(
            isolate,
            native_context,
            DirectHandle::<TemplateInfo>::from_direct_handle_function_template_info(info),
            CachingMode::Unlimited,
        );
        return MaybeHandle::new();
    }
    FunctionTemplateInfo::set_published(info.arrow().arrow().arrow(), true);
    MaybeHandle::from_handle::<JSFunction>(function)
}

pub unsafe fn add_property_to_property_list(
    isolate: *mut Isolate,
    info: DirectHandle<TemplateInfoWithProperties>,
    data: Vector<DirectHandle<Object>>,
) {
    let maybe_list = TaggedObject::from_tagged_impl(
        TemplateInfoWithProperties::property_list(info.arrow().arrow().arrow()).base.base,
    );
    let mut list: DirectHandle<ArrayList> = if is_undefined_object(maybe_list) {
        ArrayList::make_isolate(isolate, data.size() as u32, AllocationType::Old)
    } else {
        direct_handle_tagged::<Tagged<ArrayList>, ArrayList>(
            cast::<TaggedObject, Tagged<ArrayList>, ArrayList, Object>(maybe_list),
            isolate,
        )
    };
    TemplateInfoWithProperties::set_number_of_properties(
        info.arrow().arrow().arrow(),
        TemplateInfoWithProperties::number_of_properties(info.arrow().arrow().arrow()).wrapping_add(1),
    );
    for mut value in rt::values(data.begin(), data.end()) {
        if value.is_null() {
            value = DirectHandle::<Object>::from_handle(cast::<Handle<Undefined>, Handle<Object>, Object, Undefined>(
                FactoryBase::<Factory>::undefined_value(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
            ));
        }
        list = ArrayList::add_object(isolate, list, value, AllocationType::Young);
    }
    TemplateInfoWithProperties::set_property_list(
        info.arrow().arrow().arrow(),
        <TaggedUnion<Union<ArrayList, Undefined>>>::from_tagged::<ArrayList>(list.deref()),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
}

impl ApiNatives {
    #[cfg(not(feature = "libv8.so"))]
    /// A convenient internal wrapper around FunctionTemplate::New() for creating
    /// getter/setter callback function templates.
    pub unsafe fn create_accessor_function_template_info(
        i_isolate: *mut Isolate,
        callback: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
        length: i32,
        side_effect_type: SideEffectType,
    ) -> DirectHandle<FunctionTemplateInfo> {
        // TODO(v8:5962): move function_template_new() from api.cc here.
        let isolate = i_isolate as *mut v8_isolate::Isolate;
        let func_template = FunctionTemplate::make(
            isolate,
            callback,
            Local::<Data>::from_local_value(Local::<Value>::new()),
            Local::<Signature>::new(),
            length,
            ConstructorBehavior::Throw,
            side_effect_type,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        Utils::open_direct_handle_function_template(Local::<FunctionTemplate>::deref(&raw const func_template))
    }

    pub unsafe fn instantiate_function_native_context(
        isolate: *mut Isolate,
        native_context: DirectHandle<NativeContext>,
        data: DirectHandle<FunctionTemplateInfo>,
        maybe_name: MaybeDirectHandle<Name>,
    ) -> MaybeHandle<JSFunction> {
        rt::object!(invoke_scope = InvokeScope::construct(isolate));
        instantiate_function_native_context(isolate, native_context, data, maybe_name)
    }

    pub unsafe fn instantiate_function(
        isolate: *mut Isolate,
        data: DirectHandle<FunctionTemplateInfo>,
        maybe_name: MaybeDirectHandle<Name>,
    ) -> MaybeHandle<JSFunction> {
        rt::object!(invoke_scope = InvokeScope::construct(isolate));
        instantiate_function(isolate, data, maybe_name)
    }

    pub unsafe fn instantiate_object(
        isolate: *mut Isolate,
        data: DirectHandle<ObjectTemplateInfo>,
        new_target: DirectHandle<JSReceiver>,
    ) -> MaybeHandle<JSObject> {
        rt::object!(invoke_scope = InvokeScope::construct(isolate));
        instantiate_object(isolate, data, new_target, false)
    }

    pub unsafe fn instantiate_remote_object(data: DirectHandle<ObjectTemplateInfo>) -> MaybeHandle<JSObject> {
        let isolate = Isolate::Current();
        rt::object!(invoke_scope = InvokeScope::construct(isolate));
        let constructor = DirectHandle::<FunctionTemplateInfo>::with_object(
            cast::<
                TaggedUnion<Union<FunctionTemplateInfo, Undefined>>,
                Tagged<FunctionTemplateInfo>,
                FunctionTemplateInfo,
                Union<FunctionTemplateInfo, Undefined>,
            >(ObjectTemplateInfo::constructor(data.arrow().arrow().arrow())),
            isolate,
        );
        let object_map = DirectHandle::<Map>::from_handle(Factory::new_contextless_map(
            Isolate::factory(isolate),
            instance_types::JS_SPECIAL_API_OBJECT_TYPE,
            JSSpecialObject::HEADER_SIZE.wrapping_add(
                ObjectTemplateInfo::embedder_field_count(data.arrow().arrow().arrow())
                    .wrapping_mul(EMBEDDER_DATA_SLOT_SIZE),
            ),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        ));
        Map::set_constructor(
            object_map.arrow().arrow().arrow(),
            TaggedObject::from_tagged_impl(constructor.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Map::set_is_access_check_needed(object_map.arrow().arrow().arrow(), true);
        Map::set_may_have_interesting_properties(object_map.arrow().arrow().arrow(), true);
        let object = Factory::new_js_object_from_map(
            Isolate::factory(isolate),
            object_map,
            AllocationType::Young,
            MaybeDirectHandle::<AllocationSite>::from_direct_handle(DirectHandle::<AllocationSite>::null()),
            NewJSObjectType::MaybeEmbedderFieldsAndApiWrapper,
        );
        JSObject::force_set_prototype(
            isolate,
            DirectHandle::<JSObject>::from_handle(object),
            DirectHandle::<JSPrototype>::from_handle_null(FactoryBase::<Factory>::null_value(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
        );
        MaybeHandle::from_handle::<JSObject>(object)
    }

    pub unsafe fn add_data_property(
        isolate: *mut Isolate,
        info: DirectHandle<TemplateInfoWithProperties>,
        mut name: DirectHandle<Name>,
        value: DirectHandle<Object>,
        attributes: PropertyAttributes,
    ) {
        if is_string_heap_object(name.deref().base) {
            name = DirectHandle::<Name>::from_direct_handle(Factory::internalize_string_direct_handle_string(
                Isolate::factory(isolate),
                cast::<DirectHandle<Name>, DirectHandle<String>, String, Name>(name),
            ));
        }
        let details =
            PropertyDetails::with_kind_and_constness(PropertyKind::Data, attributes, PropertyConstness::Mutable, 0);
        let mut data: [DirectHandle<Object>; 3] = [
            DirectHandle::<Object>::from_direct_handle_name(name),
            DirectHandle::<Object>::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(
                details.as_smi(),
                isolate,
            )),
            value,
        ];
        add_property_to_property_list(isolate, info, vector_of_array_ref::<DirectHandle<Object>, 3>(&raw mut data));
    }

    pub unsafe fn add_data_property_intrinsic(
        isolate: *mut Isolate,
        info: DirectHandle<TemplateInfoWithProperties>,
        mut name: DirectHandle<Name>,
        intrinsic: Intrinsic,
        attributes: PropertyAttributes,
    ) {
        if is_string_heap_object(name.deref().base) {
            name = DirectHandle::<Name>::from_direct_handle(Factory::internalize_string_direct_handle_string(
                Isolate::factory(isolate),
                cast::<DirectHandle<Name>, DirectHandle<String>, String, Name>(name),
            ));
        }
        let value = direct_handle_tagged::<TaggedSmi, Smi>(Smi::from_int(intrinsic as i32), isolate);
        let intrinsic_marker =
            FactoryBase::<Factory>::true_value(Isolate::factory(isolate) as *mut FactoryBase<Factory>);
        let details =
            PropertyDetails::with_kind_and_constness(PropertyKind::Data, attributes, PropertyConstness::Mutable, 0);
        let mut data: [DirectHandle<Object>; 4] = [
            DirectHandle::<Object>::from_direct_handle_name(name),
            DirectHandle::<Object>::from_handle_true(intrinsic_marker),
            DirectHandle::<Object>::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(
                details.as_smi(),
                isolate,
            )),
            DirectHandle::<Object>::from_direct_handle_smi(value),
        ];
        add_property_to_property_list(isolate, info, vector_of_array_ref::<DirectHandle<Object>, 4>(&raw mut data));
    }

    pub unsafe fn add_accessor_property(
        isolate: *mut Isolate,
        info: DirectHandle<TemplateInfoWithProperties>,
        mut name: DirectHandle<Name>,
        getter: DirectHandle<FunctionTemplateInfo>,
        setter: DirectHandle<FunctionTemplateInfo>,
        attributes: PropertyAttributes,
    ) {
        if is_string_heap_object(name.deref().base) {
            name = DirectHandle::<Name>::from_direct_handle(Factory::internalize_string_direct_handle_string(
                Isolate::factory(isolate),
                cast::<DirectHandle<Name>, DirectHandle<String>, String, Name>(name),
            ));
        }
        if !getter.is_null() {
            FunctionTemplateInfo::set_published(getter.arrow().arrow().arrow(), true);
        }
        if !setter.is_null() {
            FunctionTemplateInfo::set_published(setter.arrow().arrow().arrow(), true);
        }
        let details =
            PropertyDetails::with_kind_and_constness(PropertyKind::Accessor, attributes, PropertyConstness::Mutable, 0);
        let mut data: [DirectHandle<Object>; 4] = [
            DirectHandle::<Object>::from_direct_handle_name(name),
            DirectHandle::<Object>::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(
                details.as_smi(),
                isolate,
            )),
            DirectHandle::<Object>::from_direct_handle_function_template_info(getter),
            DirectHandle::<Object>::from_direct_handle_function_template_info(setter),
        ];
        add_property_to_property_list(isolate, info, vector_of_array_ref::<DirectHandle<Object>, 4>(&raw mut data));
    }

    pub unsafe fn add_native_data_property(
        isolate: *mut Isolate,
        info: DirectHandle<TemplateInfoWithProperties>,
        property: DirectHandle<AccessorInfo>,
    ) {
        let maybe_list = TaggedObject::from_tagged_impl(
            TemplateInfoWithProperties::property_accessors(info.arrow().arrow().arrow()).base.base,
        );
        let mut list: DirectHandle<ArrayList> = if is_undefined_object(maybe_list) {
            ArrayList::make_isolate(isolate, 1, AllocationType::Old)
        } else {
            direct_handle_tagged::<Tagged<ArrayList>, ArrayList>(
                cast::<TaggedObject, Tagged<ArrayList>, ArrayList, Object>(maybe_list),
                isolate,
            )
        };
        list = ArrayList::add_object(
            isolate,
            list,
            DirectHandle::<Object>::from_direct_handle_accessor_info(property),
            AllocationType::Young,
        );
        TemplateInfoWithProperties::set_property_accessors(
            info.arrow().arrow().arrow(),
            <TaggedUnion<Union<ArrayList, Undefined>>>::from_tagged::<ArrayList>(list.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn create_api_function(
        isolate: *mut Isolate,
        native_context: DirectHandle<NativeContext>,
        obj: DirectHandle<FunctionTemplateInfo>,
        mut prototype: DirectHandle<Object>,
        type_: InstanceType,
        maybe_name: MaybeDirectHandle<Name>,
    ) -> Handle<JSFunction> {
        let shared = DirectHandle::<SharedFunctionInfo>::from_handle(
            FunctionTemplateInfo::get_or_create_shared_function_info_isolate(isolate, obj, maybe_name),
        );
        // To simplify things, API functions always have shared name.
        let result: Handle<JSFunction> = {
            rt::local!(
                t = JSFunctionBuilder::construct(
                    isolate,
                    shared,
                    DirectHandle::<Context>::from_direct_handle_native_context(native_context)
                )
            );
            JSFunctionBuilder::build(t)
        };
        if FunctionTemplateInfo::remove_prototype(obj.arrow().arrow().arrow()) {
            return result;
        }
        // Down from here is only valid for API functions that can be used as a
        // constructor (don't set the "remove prototype" flag).
        if FunctionTemplateInfo::read_only_prototype(obj.arrow().arrow().arrow()) {
            HeapObject::set_map(
                result.arrow().arrow() as *mut HeapObject,
                isolate,
                Isolate::function_with_readonly_prototype_map(isolate).deref(),
            );
        }
        if is_the_hole_object(prototype.deref_object()) {
            prototype = DirectHandle::<Object>::from_direct_handle_js_object(Factory::new_function_prototype(
                Isolate::factory(isolate),
                DirectHandle::<JSFunction>::from_handle(result),
            ));
        } else if is_undefined(FunctionTemplateInfo::get_prototype_provider_template(obj.arrow().arrow().arrow()).base)
        {
            JSObject::add_property(
                isolate,
                cast::<DirectHandle<Object>, DirectHandle<JSObject>, JSObject, Object>(prototype),
                DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::constructor_string(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                )),
                DirectHandle::<Object>::from_handle_js_function(result),
                DONT_ENUM,
            );
        }
        let mut embedder_field_count: i32 = 0;
        let mut immutable_proto = false;
        if !is_undefined(FunctionTemplateInfo::get_instance_template(obj.arrow().arrow().arrow()).base) {
            let get_instance_template = DirectHandle::<ObjectTemplateInfo>::with_object(
                cast::<
                    TaggedUnion<Union<Undefined, ObjectTemplateInfo>>,
                    Tagged<ObjectTemplateInfo>,
                    ObjectTemplateInfo,
                    Union<Undefined, ObjectTemplateInfo>,
                >(FunctionTemplateInfo::get_instance_template(obj.arrow().arrow().arrow())),
                isolate,
            );
            embedder_field_count =
                ObjectTemplateInfo::embedder_field_count(get_instance_template.arrow().arrow().arrow());
            immutable_proto = ObjectTemplateInfo::immutable_proto(get_instance_template.arrow().arrow().arrow());
        }
        // JSFunction requires information about the prototype slot.
        let instance_size = JSObject::get_header_size_instance_type(type_)
            .wrapping_add(EMBEDDER_DATA_SLOT_SIZE.wrapping_mul(embedder_field_count));
        let map = cast::<DirectHandle<ExtendedMap>, DirectHandle<JSInterceptorMap>, JSInterceptorMap, ExtendedMap>(
            Factory::new_contextful_map_native_context_extended_map_kind(
                Isolate::factory(isolate),
                native_context,
                ExtendedMapKind::JSInterceptorMap,
                type_,
                instance_size,
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                0,
                AllocationType::Map,
            ),
        );
        JSInterceptorMap::init_flags_and_clear_extended_padding(map.arrow().arrow().arrow());
        // Complete initialization of map's interceptor fields and set interceptor
        // related bits.
        let mut maybe_interceptor = FunctionTemplateInfo::get_named_property_handler(obj.arrow().arrow().arrow());
        if !is_undefined(maybe_interceptor.base) {
            Map::set_has_named_interceptor(map.arrow().arrow().arrow() as *mut Map, true);
            Map::set_may_have_interesting_properties(map.arrow().arrow().arrow() as *mut Map, true);
            JSInterceptorMap::set_named_interceptor(
                map.arrow().arrow().arrow(),
                cast::<
                    TaggedUnion<Union<Undefined, InterceptorInfo>>,
                    Tagged<InterceptorInfo>,
                    InterceptorInfo,
                    Union<Undefined, InterceptorInfo>,
                >(maybe_interceptor),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else {
            JSInterceptorMap::set_named_interceptor(
                map.arrow().arrow().arrow(),
                <Tagged<InterceptorInfo>>::from_tagged_read_only(
                    ReadOnlyRoots::from_isolate(isolate).noop_named_interceptor_info(),
                ),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        maybe_interceptor = FunctionTemplateInfo::get_indexed_property_handler(obj.arrow().arrow().arrow());
        if !is_undefined(maybe_interceptor.base) {
            Map::set_has_indexed_interceptor(map.arrow().arrow().arrow() as *mut Map, true);
            let info = cast::<
                TaggedUnion<Union<Undefined, InterceptorInfo>>,
                Tagged<InterceptorInfo>,
                InterceptorInfo,
                Union<Undefined, InterceptorInfo>,
            >(maybe_interceptor);
            JSInterceptorMap::set_indexed_interceptor(
                map.arrow().arrow().arrow(),
                info,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            if V8_FLAGS.fast_api_iterable_to_list.to_bool()
                && InterceptorInfo::has_indexed_iterable_to_list(info.arrow())
            {
                let is_valid = !FunctionTemplateInfo::needs_access_check(obj.arrow().arrow().arrow())
                    && is_object_template_info_heap_object(
                        FunctionTemplateInfo::get_prototype_template(obj.arrow().arrow().arrow()).base,
                    )
                    && is_array_list(
                        TemplateInfoWithProperties::property_list(
                            cast::<
                                TaggedUnion<Union<Undefined, ObjectTemplateInfo>>,
                                Tagged<ObjectTemplateInfo>,
                                ObjectTemplateInfo,
                                Union<Undefined, ObjectTemplateInfo>,
                            >(FunctionTemplateInfo::get_prototype_template(
                                obj.arrow().arrow().arrow(),
                            ))
                            .arrow() as *const TemplateInfoWithProperties,
                        )
                        .base,
                    );
                if is_valid {
                    JSInterceptorMap::set_supports_fast_iterable_to_list(map.arrow().arrow().arrow(), true);
                }
            }
        } else {
            JSInterceptorMap::set_indexed_interceptor(
                map.arrow().arrow().arrow(),
                <Tagged<InterceptorInfo>>::from_tagged_read_only(
                    ReadOnlyRoots::from_isolate(isolate).noop_indexed_interceptor_info(),
                ),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        // Initialize with invalidated cell, it'll be healed lazily upon the
        // first usage.
        JSInterceptorMap::set_fast_case_validity_cell(
            map.arrow().arrow().arrow(),
            <Tagged<Cell>>::from_tagged_read_only(
                ReadOnlyRoots::from_isolate(isolate).invalid_prototype_validity_cell(),
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // Mark as undetectable if needed.
        if FunctionTemplateInfo::undetectable(obj.arrow().arrow().arrow()) {
            // We only allow callable undetectable receivers here, since this whole
            // undetectable business is only to support document.all, which is both
            // undetectable and callable. If we ever see the need to have an object
            // that is undetectable but not callable, we need to update the types.h
            // to allow encoding this.
            check!(
                !is_undefined(FunctionTemplateInfo::get_instance_call_handler(obj.arrow().arrow().arrow()).base),
                c"!IsUndefined(obj->GetInstanceCallHandler())"
            );
            if Protectors::is_no_undetectable_objects_intact(isolate) {
                Protectors::invalidate_no_undetectable_objects(isolate);
            }
            Map::set_is_undetectable(map.arrow().arrow().arrow() as *mut Map, true);
        }
        // Mark as needs_access_check if needed.
        if FunctionTemplateInfo::needs_access_check(obj.arrow().arrow().arrow()) {
            Map::set_is_access_check_needed(map.arrow().arrow().arrow() as *mut Map, true);
            Map::set_may_have_interesting_properties(map.arrow().arrow().arrow() as *mut Map, true);
        }
        // Mark instance as callable in the map.
        if !is_undefined(FunctionTemplateInfo::get_instance_call_handler(obj.arrow().arrow().arrow()).base) {
            Map::set_is_callable(map.arrow().arrow().arrow() as *mut Map, true);
            Map::set_is_constructor(
                map.arrow().arrow().arrow() as *mut Map,
                !FunctionTemplateInfo::undetectable(obj.arrow().arrow().arrow()),
            );
        }
        if immutable_proto {
            Map::set_is_immutable_proto(map.arrow().arrow().arrow() as *mut Map, true);
        }
        JSFunction::set_initial_map(
            isolate,
            DirectHandle::<JSFunction>::from_handle(result),
            DirectHandle::<Map>::from_direct_handle_js_interceptor_map(map),
            DirectHandle::<JSPrototype>::from_direct_handle_js_object(cast::<
                DirectHandle<Object>,
                DirectHandle<JSObject>,
                JSObject,
                Object,
            >(prototype)),
        );
        result
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/api/api_natives.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
