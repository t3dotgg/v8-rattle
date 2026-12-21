// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/api/api-natives.cc, src/api/api-natives.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_isolate;
use crate::include::v8_data::Data;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::{NULL_MAYBE, just};
use crate::include::v8_object::SideEffectType;
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, Intrinsic};
use crate::include::v8_value::Value;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, check_eq};
use crate::src::base::vector::{Vector, vector_of_2};
use crate::src::common::globals::{
    AllocationHint, AllocationType, EMBEDDER_DATA_SLOT_SIZE, ExtendedMapKind, NewJSObjectType, ShouldThrow, StoreOrigin,
};
use crate::src::execution::isolate::{
    Isolate, SaveContext, assign_return_on_exception_3, assign_return_on_exception_6, maybe_return_null,
    return_on_exception, return_on_exception_2,
};
use crate::src::execution::protectors::Protectors;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2, direct_handle_tagged, handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::JSFunctionBuilder;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::casting::{CastTraitsImpl, CastTraitsImplUnion, cast, try_cast_direct_handle};
use crate::src::objects::code::Code;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::fixed_array::{ArrayList, FixedArray};
use crate::src::objects::heap_object::{
    is_array_list, is_function_template_info, is_js_function_heap_object, is_object_template_info,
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
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnion};
use crate::src::objects::templates::{
    CachingMode, FunctionTemplateInfo, ObjectTemplateInfo, TemplateInfo, TemplateInfoWithProperties,
};
use crate::src::objects::union::{JSPrototype, Union};
use crate::src::roots::roots::ReadOnlyRoots;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::instance_type::is_js_api_object, src::objects::instance_type::is_js_function};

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
    pub isolate: Ptr<Isolate>,
    pub save_context: SaveContext,
}

impl InvokeScope {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.m().isolate = isolate;
        self.save_context.construct(isolate);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        let has_exception = self.isolate.has_exception();
        if has_exception {
            self.isolate.report_pending_messages(true);
        } else {
            self.isolate.clear_pending_message();
        }
        self.save_context.destroy();
    }
}

impl rt::Destroy for InvokeScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut InvokeScope) { InvokeScope::destroy(&*this) }
}

pub unsafe fn instantiate_function(
    isolate: Ptr<Isolate>,
    data: DirectHandle<FunctionTemplateInfo>,
    maybe_name: MaybeDirectHandle<Name>,
) -> MaybeHandle<JSFunction> {
    instantiate_function_native_context(isolate, DirectHandle::from_handle(isolate.native_context()), data, maybe_name)
}

pub unsafe fn instantiate(
    isolate: Ptr<Isolate>,
    data: DirectHandle<Object, Handle<Object>>,
    maybe_name: MaybeDirectHandle<Name>,
) -> MaybeDirectHandle<Object> {
    if is_function_template_info(data.deref_object()) {
        MaybeDirectHandle::<Object>::from_maybe_handle_2(instantiate_function(
            isolate,
            cast::<FunctionTemplateInfo, Object, _, _>(data),
            maybe_name,
        ))
    } else if is_object_template_info(data.deref_object()) {
        MaybeDirectHandle::<Object>::from_maybe_handle_2(instantiate_object(
            isolate,
            cast::<ObjectTemplateInfo, Object, _, _>(data),
            DirectHandle::new(),
            false,
        ))
    } else {
        MaybeDirectHandle::from_direct_handle_2(data)
    }
}

pub unsafe fn define_accessor_property(
    isolate: Ptr<Isolate>,
    object: DirectHandle<JSObject>,
    name: DirectHandle<Name>,
    mut getter: DirectHandle<Object, Handle<Object>>,
    mut setter: DirectHandle<Object, Handle<Object>>,
    attributes: PropertyAttributes,
) -> MaybeDirectHandle<Object> {
    // DCHECK_IMPLIES(is_function_template_info(*getter), Cast<FunctionTemplateInfo>(*getter)->is_cacheable());
    // DCHECK_IMPLIES(is_function_template_info(*setter), Cast<FunctionTemplateInfo>(*setter)->is_cacheable());
    if is_function_template_info(getter.deref_object())
        && cast::<FunctionTemplateInfo, Object, _, Tagged<FunctionTemplateInfo>>(getter.deref_object())
            .break_at_entry(isolate)
    {
        if !instantiate_function(isolate, cast::<FunctionTemplateInfo, Object, _, _>(getter), MaybeDirectHandle::new())
            .to_direct_handle_js_function(getter.p())
        {
            rt::dcheck!(isolate.has_exception());
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let trampoline =
            <DirectHandle<Code>>::from_handle(isolate.builtins().code_handle(builtin::DebugBreakTrampoline));
        cast::<JSFunction, Object, _, DirectHandle<JSFunction>>(getter).update_code(
            isolate,
            trampoline.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
    if is_function_template_info(setter.deref_object())
        && cast::<FunctionTemplateInfo, Object, _, Tagged<FunctionTemplateInfo>>(setter.deref_object())
            .break_at_entry(isolate)
    {
        if !instantiate_function(isolate, cast::<FunctionTemplateInfo, Object, _, _>(setter), MaybeDirectHandle::new())
            .to_direct_handle_js_function(setter.p())
        {
            rt::dcheck!(isolate.has_exception());
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let trampoline =
            <DirectHandle<Code>>::from_handle(isolate.builtins().code_handle(builtin::DebugBreakTrampoline));
        cast::<JSFunction, Object, _, DirectHandle<JSFunction>>(setter).update_code(
            isolate,
            trampoline.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
    return_on_exception!(JSObject::define_own_accessor_ignore_attributes_js_object(
        object, name, getter, setter, attributes
    ));
    MaybeDirectHandle::from_direct_handle_js_object(object)
}

pub unsafe fn define_data_property(
    isolate: Ptr<Isolate>,
    object: DirectHandle<JSObject>,
    name: DirectHandle<Name>,
    prop_data: DirectHandle<Object, Handle<Object>>,
    attributes: PropertyAttributes,
) -> MaybeDirectHandle<Object> {
    let mut value = DirectHandle::<Object, Handle<Object>>::new();
    // DCHECK((isolate)->has_exception());
    assign_return_on_exception_6!(
        value.p(),
        instantiate(isolate, prop_data, MaybeDirectHandle::from_direct_handle(name))
    );
    rt::local!(key = PropertyKey::construct_direct_handle(isolate, name));
    rt::local!(
        it = LookupIterator::construct_with_key(
            isolate,
            DirectHandle::from_direct_handle_js_object(object),
            *key,
            LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
        )
    );
    maybe_return_null!(Object::add_data_property(
        it,
        value,
        attributes,
        just(ShouldThrow::ThrowOnError),
        StoreOrigin::Named,
        EnforceDefineSemantics::Set
    ));
    MaybeDirectHandle::from_direct_handle_2(value)
}

pub unsafe fn disable_access_checks(isolate: Ptr<Isolate>, object: DirectHandle<JSObject>) {
    let old_map = <DirectHandle<Map>>::with_object(object.map(), isolate);
    // Copy map so it won't interfere constructor's initial map.
    let new_map = <DirectHandle<Map>>::from_handle(Map::copy(
        isolate,
        old_map,
        c"DisableAccessChecks".p(),
        TransitionKindFlag::SPECIAL_TRANSITION,
    ));
    new_map.set_is_access_check_needed(false);
    JSObject::migrate_to_map(isolate, object, new_map, 0);
}

pub unsafe fn enable_access_checks(isolate: Ptr<Isolate>, object: DirectHandle<JSObject>) {
    let old_map = <DirectHandle<Map>>::with_object(object.map(), isolate);
    // Copy map so it won't interfere constructor's initial map.
    let new_map = <DirectHandle<Map>>::from_handle(Map::copy(
        isolate,
        old_map,
        c"EnableAccessChecks".p(),
        TransitionKindFlag::SPECIAL_TRANSITION,
    ));
    new_map.set_is_access_check_needed(true);
    new_map.set_may_have_interesting_properties(true);
    JSObject::migrate_to_map(isolate, object, new_map, 0);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckDisableScope {
    pub isolate: Ptr<Isolate>,
    pub disabled: bool,
    pub obj: DirectHandle<JSObject>,
}

impl AccessCheckDisableScope {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, obj: DirectHandle<JSObject>) -> Self {
        let this = Self { isolate, disabled: obj.map().is_access_check_needed(), obj };
        if this.disabled {
            disable_access_checks(this.isolate, this.obj);
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        if self.disabled {
            enable_access_checks(self.isolate, self.obj);
        }
    }
}

impl rt::Destroy for AccessCheckDisableScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut AccessCheckDisableScope) { AccessCheckDisableScope::destroy(&*this) }
}

pub unsafe fn get_intrinsic(isolate: Ptr<Isolate>, intrinsic: Intrinsic) -> TaggedObject {
    let native_context = <DirectHandle<Context>>::from_handle_native_context(isolate.native_context());
    // DCHECK(!native_context.is_null());
    match intrinsic {
        Intrinsic::ArrayProto_entries => {
            TaggedObject::from_tagged_impl(native_context.array_entries_iterator().base.base)
        }
        Intrinsic::ArrayProto_forEach => {
            TaggedObject::from_tagged_impl(native_context.array_for_each_iterator().base.base)
        }
        Intrinsic::ArrayProto_keys => TaggedObject::from_tagged_impl(native_context.array_keys_iterator().base.base),
        Intrinsic::ArrayProto_values => {
            TaggedObject::from_tagged_impl(native_context.array_values_iterator().base.base)
        }
        Intrinsic::ArrayPrototype => TaggedObject::from_tagged_impl(native_context.initial_array_prototype().base.base),
        Intrinsic::AsyncIteratorPrototype => {
            TaggedObject::from_tagged_impl(native_context.initial_async_iterator_prototype().base.base)
        }
        Intrinsic::ErrorPrototype => TaggedObject::from_tagged_impl(native_context.initial_error_prototype().base.base),
        Intrinsic::IteratorPrototype => {
            TaggedObject::from_tagged_impl(native_context.initial_iterator_prototype().base.base)
        }
        Intrinsic::MapIteratorPrototype => {
            TaggedObject::from_tagged_impl(native_context.initial_map_iterator_prototype().base.base)
        }
        Intrinsic::ObjProto_valueOf => {
            TaggedObject::from_tagged_impl(native_context.object_value_of_function().base.base)
        }
        Intrinsic::SetIteratorPrototype => {
            TaggedObject::from_tagged_impl(native_context.initial_set_iterator_prototype().base.base)
        }
    }
}

pub unsafe fn configure_instance_function_template_info(
    isolate: Ptr<Isolate>,
    obj: Handle_2<JSObject>,
    data: DirectHandle<FunctionTemplateInfo>,
) -> MaybeHandle<JSObject> {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Disable access checks while instantiating the object.
    let _access_check_scope = rt::scoped(AccessCheckDisableScope::new(isolate, DirectHandle::from_handle(obj)));
    // Walk the inheritance chain and copy all accessors to current object.
    let mut max_number_of_properties: i32 = 0;
    let mut info = data.deref();
    while !info.base.is_null() {
        let props = TaggedObject::from_tagged_impl(info.property_accessors().base.base);
        if !is_undefined_object(props) {
            max_number_of_properties =
                max_number_of_properties.wrapping_add(cast::<ArrayList, Object, _, Tagged<ArrayList>>(props).length());
        }
        info = info.get_parent(isolate);
    }
    if max_number_of_properties > 0 {
        let mut valid_descriptors: i32 = 0;
        // Use a temporary FixedArray to accumulate unique accessors.
        let array = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
            max_number_of_properties as u32,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        // TODO(leszeks): Avoid creating unnecessary handles for cases where we
        // don't need to append anything.
        let mut temp = <DirectHandle<FunctionTemplateInfo>>::with_object(data.deref(), isolate);
        while !temp.deref().base.is_null() {
            // Accumulate accessors.
            let maybe_properties = TaggedObject::from_tagged_impl(temp.property_accessors().base.base);
            if !is_undefined_object(maybe_properties) {
                valid_descriptors = AccessorInfo::append_unique(
                    isolate,
                    direct_handle_tagged(maybe_properties, isolate),
                    array,
                    valid_descriptors,
                );
            }
            temp = direct_handle_tagged::<FunctionTemplateInfo, _, Handle_2<FunctionTemplateInfo>>(
                temp.get_parent(isolate),
                isolate,
            );
        }
        // Install accumulated accessors.
        for i in 0..valid_descriptors {
            let accessor = <DirectHandle<AccessorInfo>>::with_object(
                cast::<AccessorInfo, Object, _, Tagged<AccessorInfo>>(array.get(i as u32)),
                isolate,
            );
            let name = <DirectHandle<Name>>::with_object(cast::<Name, Name, _, Tagged<Name>>(accessor.name()), isolate);
            JSObject::set_accessor(
                DirectHandle::from_handle(obj),
                name,
                accessor,
                accessor.initial_property_attributes(),
            )
            .assert();
        }
    }
    let maybe_property_list = TaggedObject::from_tagged_impl(data.property_list().base.base);
    if is_undefined_object(maybe_property_list) {
        return MaybeHandle::from_handle(obj);
    }
    let properties = <DirectHandle<ArrayList>>::with_object(
        cast::<ArrayList, Object, _, Tagged<ArrayList>>(maybe_property_list),
        isolate,
    );
    // The properties list consists of tuples describing each property:
    //  - <name, property details, property value> (data property),
    //  - <name, property details, getter, setter> (accessor property),
    //  - <name, intrinsic marker, property details, property value>
    //    (intrinsic data property).
    // See ApiNatives::add_data_property()/AddAccessorProperty() for details.
    let properties_length = properties.length();
    if properties_length == 0 {
        return MaybeHandle::from_handle(obj);
    }
    let mut properties_count: i32 = 0;
    let mut i: i32 = 0;
    while i < properties_length {
        let name = direct_handle_tagged::<Name, _, Handle_2<Name>>(
            cast::<Name, Object, _, Tagged<Name>>(properties.get(i as u32)),
            isolate,
        );
        i += 1;
        let bit = properties.get(i as u32);
        i = i.wrapping_add(1);
        if is_smi_object(bit) {
            let details = PropertyDetails::from_smi(cast::<Smi, Object, _, _>(bit));
            let attributes = details.attributes();
            let kind = details.kind();
            if matches!(kind, PropertyKind::Data) {
                let prop_data = handle::<_, Handle<Object>>(properties.get(i as u32), isolate);
                i = i.wrapping_add(1);
                return_on_exception_2!(define_data_property(
                    isolate,
                    DirectHandle::from_handle(obj),
                    name,
                    DirectHandle::from_handle(prop_data),
                    attributes
                ));
            } else {
                let getter = direct_handle_tagged::<Object, _, Handle<Object>>(properties.get(i as u32), isolate);
                i = i.wrapping_add(1);
                let setter = direct_handle_tagged::<Object, _, Handle<Object>>(properties.get(i as u32), isolate);
                i = i.wrapping_add(1);
                return_on_exception_2!(define_accessor_property(
                    isolate,
                    DirectHandle::from_handle(obj),
                    name,
                    getter,
                    setter,
                    attributes
                ));
            }
        } else {
            // Intrinsic data property --- Get appropriate value from the current
            // context.
            let details = PropertyDetails::from_smi(cast::<Smi, Object, _, _>(properties.get(i as u32)));
            i = i.wrapping_add(1);
            let attributes = details.attributes();
            // DCHECK_EQ(PropertyKind::Data, details.kind());
            let intrinsic = Intrinsic::from_raw(Smi::to_int(properties.get(i as u32)) as u32);
            i = i.wrapping_add(1);
            let prop_data = handle::<_, Handle<Object>>(get_intrinsic(isolate, intrinsic), isolate);
            return_on_exception_2!(define_data_property(
                isolate,
                DirectHandle::from_handle(obj),
                name,
                DirectHandle::from_handle(prop_data),
                attributes
            ));
        }
        // DCHECK_LE(i, properties_length);
        properties_count = properties_count.wrapping_add(1);
    }
    check_eq!(properties_count, data.number_of_properties(), c"properties_count == data->number_of_properties()");
    MaybeHandle::from_handle(obj)
}

pub unsafe fn configure_instance_object_template_info(
    isolate: Ptr<Isolate>,
    obj: Handle_2<JSObject>,
    data: DirectHandle<ObjectTemplateInfo>,
) -> MaybeHandle<JSObject> {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Disable access checks while instantiating the object.
    let _access_check_scope = rt::scoped(AccessCheckDisableScope::new(isolate, DirectHandle::from_handle(obj)));
    // Walk the inheritance chain and copy all accessors to current object.
    let mut max_number_of_properties: i32 = 0;
    let mut info = data.deref();
    while !info.base.is_null() {
        let props = TaggedObject::from_tagged_impl(info.property_accessors().base.base);
        if !is_undefined_object(props) {
            max_number_of_properties =
                max_number_of_properties.wrapping_add(cast::<ArrayList, Object, _, Tagged<ArrayList>>(props).length());
        }
        info = info.get_parent(isolate);
    }
    if max_number_of_properties > 0 {
        let mut valid_descriptors: i32 = 0;
        // Use a temporary FixedArray to accumulate unique accessors.
        let array = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
            max_number_of_properties as u32,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        // TODO(leszeks): Avoid creating unnecessary handles for cases where we
        // don't need to append anything.
        let mut temp = <DirectHandle<ObjectTemplateInfo>>::with_object(data.deref(), isolate);
        while !temp.deref().base.is_null() {
            // Accumulate accessors.
            let maybe_properties = TaggedObject::from_tagged_impl(temp.property_accessors().base.base);
            if !is_undefined_object(maybe_properties) {
                valid_descriptors = AccessorInfo::append_unique(
                    isolate,
                    direct_handle_tagged(maybe_properties, isolate),
                    array,
                    valid_descriptors,
                );
            }
            temp = direct_handle_tagged::<ObjectTemplateInfo, _, Handle_2<ObjectTemplateInfo>>(
                temp.get_parent(isolate),
                isolate,
            );
        }
        // Install accumulated accessors.
        for i in 0..valid_descriptors {
            let accessor = <DirectHandle<AccessorInfo>>::with_object(
                cast::<AccessorInfo, Object, _, Tagged<AccessorInfo>>(array.get(i as u32)),
                isolate,
            );
            let name = <DirectHandle<Name>>::with_object(cast::<Name, Name, _, Tagged<Name>>(accessor.name()), isolate);
            JSObject::set_accessor(
                DirectHandle::from_handle(obj),
                name,
                accessor,
                accessor.initial_property_attributes(),
            )
            .assert();
        }
    }
    let maybe_property_list = TaggedObject::from_tagged_impl(data.property_list().base.base);
    if is_undefined_object(maybe_property_list) {
        return MaybeHandle::from_handle(obj);
    }
    let properties = <DirectHandle<ArrayList>>::with_object(
        cast::<ArrayList, Object, _, Tagged<ArrayList>>(maybe_property_list),
        isolate,
    );
    // The properties list consists of tuples describing each property:
    //  - <name, property details, property value> (data property),
    //  - <name, property details, getter, setter> (accessor property),
    //  - <name, intrinsic marker, property details, property value>
    //    (intrinsic data property).
    // See ApiNatives::add_data_property()/AddAccessorProperty() for details.
    let properties_length = properties.length();
    if properties_length == 0 {
        return MaybeHandle::from_handle(obj);
    }
    let mut properties_count: i32 = 0;
    let mut i: i32 = 0;
    while i < properties_length {
        let name = direct_handle_tagged::<Name, _, Handle_2<Name>>(
            cast::<Name, Object, _, Tagged<Name>>(properties.get(i as u32)),
            isolate,
        );
        i += 1;
        let bit = properties.get(i as u32);
        i = i.wrapping_add(1);
        if is_smi_object(bit) {
            let details = PropertyDetails::from_smi(cast::<Smi, Object, _, _>(bit));
            let attributes = details.attributes();
            let kind = details.kind();
            if matches!(kind, PropertyKind::Data) {
                let prop_data = handle::<_, Handle<Object>>(properties.get(i as u32), isolate);
                i = i.wrapping_add(1);
                return_on_exception_2!(define_data_property(
                    isolate,
                    DirectHandle::from_handle(obj),
                    name,
                    DirectHandle::from_handle(prop_data),
                    attributes
                ));
            } else {
                let getter = direct_handle_tagged::<Object, _, Handle<Object>>(properties.get(i as u32), isolate);
                i = i.wrapping_add(1);
                let setter = direct_handle_tagged::<Object, _, Handle<Object>>(properties.get(i as u32), isolate);
                i = i.wrapping_add(1);
                return_on_exception_2!(define_accessor_property(
                    isolate,
                    DirectHandle::from_handle(obj),
                    name,
                    getter,
                    setter,
                    attributes
                ));
            }
        } else {
            // Intrinsic data property --- Get appropriate value from the current
            // context.
            let details = PropertyDetails::from_smi(cast::<Smi, Object, _, _>(properties.get(i as u32)));
            i = i.wrapping_add(1);
            let attributes = details.attributes();
            // DCHECK_EQ(PropertyKind::Data, details.kind());
            let intrinsic = Intrinsic::from_raw(Smi::to_int(properties.get(i as u32)) as u32);
            i = i.wrapping_add(1);
            let prop_data = handle::<_, Handle<Object>>(get_intrinsic(isolate, intrinsic), isolate);
            return_on_exception_2!(define_data_property(
                isolate,
                DirectHandle::from_handle(obj),
                name,
                DirectHandle::from_handle(prop_data),
                attributes
            ));
        }
        // DCHECK_LE(i, properties_length);
        properties_count = properties_count.wrapping_add(1);
    }
    check_eq!(properties_count, data.number_of_properties(), c"properties_count == data->number_of_properties()");
    MaybeHandle::from_handle(obj)
}

pub unsafe fn is_simple_instantiation(
    isolate: Ptr<Isolate>,
    info: Tagged<ObjectTemplateInfo>,
    new_target: Tagged<JSReceiver>,
) -> bool {
    if !is_js_function_heap_object(new_target.base) {
        return false;
    }
    let fun = cast::<JSFunction, JSReceiver, _, Tagged<JSFunction>>(new_target);
    if !fun.shared().is_api_function() {
        return false;
    }
    if fun.shared().api_func_data().base.base.ne(info.constructor().base.base) {
        return false;
    }
    if info.immutable_proto() {
        return false;
    }
    fun.native_context().base.base.eq(isolate.raw_native_context().base.base)
}

pub unsafe fn instantiate_object(
    isolate: Ptr<Isolate>,
    info: DirectHandle<ObjectTemplateInfo>,
    mut new_target: DirectHandle<JSReceiver>,
    is_prototype: bool,
) -> MaybeHandle<JSObject> {
    let mut constructor = <DirectHandle<JSFunction>>::new();
    let mut should_cache = info.is_cacheable();
    if !new_target.is_null() {
        if is_simple_instantiation(isolate, info.deref(), new_target.deref()) {
            constructor = cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(new_target);
        } else {
            // Disable caching for subclass instantiation.
            should_cache = false;
        }
    }
    // Fast path.
    let mut result = Handle_2::<JSObject>::new();
    if should_cache {
        if TemplateInfo::probe_instantiations_cache_as::<JSObject>(
            isolate,
            DirectHandle::from_handle(isolate.native_context()),
            DirectHandle::from_direct_handle_object_template_info(info),
            CachingMode::Limited,
        )
        .to_handle(result.p())
        {
            return MaybeHandle::from_handle(isolate.factory().copy_js_object(DirectHandle::from_handle(result)));
        }
    }
    if constructor.is_null() {
        let maybe_constructor_info = TaggedObject::from_tagged_impl(info.constructor().base.base);
        if is_undefined_object(maybe_constructor_info) {
            constructor = <DirectHandle<JSFunction>>::from_handle(isolate.object_function());
        } else {
            // Enter a new scope.  Recursion could otherwise create a lot of handles.
            rt::scoped!(HandleScope, scope = HandleScope::new(isolate));
            let cons_templ = <DirectHandle<FunctionTemplateInfo>>::with_object(
                cast::<FunctionTemplateInfo, Object, _, Tagged<FunctionTemplateInfo>>(maybe_constructor_info),
                isolate,
            );
            let mut tmp_constructor = <DirectHandle<JSFunction>>::new();
            if !instantiate_function(isolate, cons_templ, MaybeDirectHandle::new())
                .to_direct_handle_direct_handle_ptr(tmp_constructor.p())
            {
                rt::dcheck!(isolate.has_exception());
                return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
            }
            constructor = scope.close_and_escape_direct_handle::<_, _, Tagged<JSFunction>>(tmp_constructor);
        }
        if new_target.is_null() {
            new_target = <DirectHandle<JSReceiver>>::from_direct_handle_js_function(constructor);
        }
    }
    let new_js_object_type: NewJSObjectType =
        if constructor.has_initial_map() && is_js_api_wrapper_object_map(constructor.initial_map()) {
            NewJSObjectType::MaybeEmbedderFieldsAndApiWrapper
        } else {
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper
        };
    let mut object = Handle_2::<JSObject>::new();
    // DCHECK((isolate)->has_exception());
    assign_return_on_exception_3!(
        object.p(),
        JSObject::make(constructor, new_target, DirectHandle::new(), new_js_object_type)
    );
    if is_prototype {
        JSObject::optimize_as_prototype(DirectHandle::from_handle(object), true);
    }
    // DCHECK((isolate)->has_exception());
    assign_return_on_exception_3!(result.p(), configure_instance_object_template_info(isolate, object, info));
    if info.immutable_proto() {
        JSObject::set_immutable_proto(isolate, DirectHandle::from_handle(object));
    }
    if !is_prototype {
        // Keep prototypes in slow-mode. Let them be lazily turned fast later on.
        // TODO(dcarney): is this necessary?
        JSObject::migrate_slow_to_fast(DirectHandle::from_handle(result), 0, c"ApiNatives::InstantiateObject".p());
        // Don't cache prototypes.
        if should_cache {
            TemplateInfo::cache_template_instantiation(
                isolate,
                DirectHandle::from_handle(isolate.native_context()),
                DirectHandle::from_direct_handle_object_template_info(info),
                CachingMode::Limited,
                DirectHandle::from_handle_js_object(result),
            );
            result = isolate.factory().copy_js_object(DirectHandle::from_handle(result));
        }
    }
    MaybeHandle::from_handle(result)
}

pub unsafe fn get_instance_prototype(
    isolate: Ptr<Isolate>,
    function_template: DirectHandle<Object, Handle<Object>>,
) -> MaybeDirectHandle<Object> {
    // Enter a new scope.  Recursion could otherwise create a lot of handles.
    rt::scoped!(HandleScope, scope = HandleScope::new(isolate));
    let mut parent_instance = <DirectHandle<JSFunction>>::new();
    if !instantiate_function(
        isolate,
        cast::<FunctionTemplateInfo, Object, _, _>(function_template),
        MaybeDirectHandle::new(),
    )
    .to_direct_handle_direct_handle_ptr(parent_instance.p())
    {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    let mut instance_prototype = Handle::<Object>::new();
    // TODO(cbruni): decide what to do here.
    if !JSReceiver::get_property(
        isolate,
        DirectHandle::from_direct_handle_js_function(parent_instance),
        DirectHandle::from_handle_internalized_string(isolate.factory().prototype_string()),
    )
    .to_2(instance_prototype.p())
    {
        rt::dcheck!(isolate.has_exception());
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    MaybeDirectHandle::from_handle::<Object, _>(scope.close_and_escape_handle::<_, TaggedObject>(instance_prototype))
}

pub unsafe fn instantiate_function_native_context(
    isolate: Ptr<Isolate>,
    native_context: DirectHandle<NativeContext>,
    info: DirectHandle<FunctionTemplateInfo>,
    maybe_name: MaybeDirectHandle<Name>,
) -> MaybeHandle<JSFunction> {
    let should_cache = info.is_cacheable();
    if should_cache {
        let mut result = Handle_2::<JSObject>::new();
        if TemplateInfo::probe_instantiations_cache_as::<JSObject>(
            isolate,
            native_context,
            DirectHandle::from_direct_handle_function_template_info(info),
            CachingMode::Unlimited,
        )
        .to_handle(result.p())
        {
            return MaybeHandle::from_handle(cast::<JSFunction, JSObject, _, Handle_2<JSFunction>>(result));
        }
    }
    let mut prototype = DirectHandle::<Object, Handle<Object>>::new();
    if !info.remove_prototype() {
        let prototype_templ = DirectHandle::<Object, Handle<Object>>::with_object_object(
            TaggedObject::from_tagged_impl(info.get_prototype_template().base.base),
            isolate,
        );
        if is_undefined_object(prototype_templ.deref_object()) {
            let protoype_provider_templ = DirectHandle::<Object, Handle<Object>>::with_object_object(
                TaggedObject::from_tagged_impl(info.get_prototype_provider_template().base.base),
                isolate,
            );
            if is_undefined_object(protoype_provider_templ.deref_object()) {
                prototype =
                    DirectHandle::<Object, Handle<Object>>::from_handle_js_object(isolate.factory().new_js_object(
                        direct_handle_tagged(native_context.object_function(), isolate),
                        AllocationType::Young,
                        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
                    ));
            } else if !get_instance_prototype(isolate, protoype_provider_templ).to_direct_handle_ptr(prototype.p()) {
                rt::dcheck!(isolate.has_exception());
                return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
            }
        } else if !instantiate_object(
            isolate,
            cast::<ObjectTemplateInfo, Object, _, _>(prototype_templ),
            DirectHandle::new(),
            true,
        )
        .to_direct_handle_js_object(prototype.p())
        {
            rt::dcheck!(isolate.has_exception());
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let parent = DirectHandle::<Object, Handle<Object>>::with_object_object(
            TaggedObject::from_tagged_impl(info.get_parent_template().base.base),
            isolate,
        );
        if !is_undefined_object(parent.deref_object()) {
            let mut parent_prototype = DirectHandle::<Object, Handle<Object>>::new();
            if !get_instance_prototype(isolate, parent).to_direct_handle_ptr(parent_prototype.p()) {
                rt::dcheck!(isolate.has_exception());
                return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
            }
            let mut checked_parent_prototype = DirectHandle::<JSPrototype, Handle<JSPrototype>>::new();
            check!(
                try_cast_direct_handle::<
                    _,
                    _,
                    _,
                    _,
                    TaggedObject,
                    CastTraitsImplUnion<JSPrototype>,
                    (),
                    CastTraitsImpl<JSReceiver>,
                    CastTraitsJSReceiver,
                    CastTraitsImpl<Null>,
                    CastTraitsNull,
                >(parent_prototype, checked_parent_prototype.p()),
                c"TryCast(parent_prototype, &checked_parent_prototype)"
            );
            JSObject::force_set_prototype(isolate, cast::<JSObject, Object, _, _>(prototype), checked_parent_prototype);
        }
    }
    let mut function_type = instance_types::JS_SPECIAL_API_OBJECT_TYPE;
    if !info.needs_access_check()
        && is_undefined(info.get_named_property_handler().base)
        && is_undefined(info.get_indexed_property_handler().base)
    {
        function_type = instance_types::JS_API_OBJECT_TYPE;
        rt::dcheck!(is_js_api_object(function_type));
    }
    let function = ApiNatives::create_api_function(isolate, native_context, info, prototype, function_type, maybe_name);
    if should_cache {
        // Cache the function.
        TemplateInfo::cache_template_instantiation(
            isolate,
            native_context,
            DirectHandle::from_direct_handle_function_template_info(info),
            CachingMode::Unlimited,
            DirectHandle::from_handle_js_function(function),
        );
    }
    let mut result = MaybeDirectHandle::from_maybe_handle(configure_instance_function_template_info(
        isolate,
        Handle_2::from_handle(function),
        info,
    ));
    if result.is_null() {
        // Uncache on error.
        TemplateInfo::uncache_template_instantiation(
            isolate,
            native_context,
            DirectHandle::from_direct_handle_function_template_info(info),
            CachingMode::Unlimited,
        );
        return MaybeHandle::new();
    }
    info.set_published(true);
    MaybeHandle::from_handle(function)
}

pub unsafe fn add_property_to_property_list(
    isolate: Ptr<Isolate>,
    info: DirectHandle<TemplateInfoWithProperties>,
    data: Vector<DirectHandle<Object, Handle<Object>>>,
) {
    let maybe_list = TaggedObject::from_tagged_impl(info.property_list().base.base);
    let mut list: DirectHandle<ArrayList> = if is_undefined_object(maybe_list) {
        ArrayList::make_isolate(isolate, data.size() as u32, AllocationType::Old)
    } else {
        direct_handle_tagged::<ArrayList, _, Handle_2<ArrayList>>(
            cast::<ArrayList, Object, _, Tagged<ArrayList>>(maybe_list),
            isolate,
        )
    };
    info.set_number_of_properties(info.number_of_properties().wrapping_add(1));
    for mut value in rt::values(data.begin(), data.end()) {
        if value.is_null() {
            value = DirectHandle::<Object, Handle<Object>>::from_handle(cast::<Object, Undefined, _, Handle<Object>>(
                isolate.factory().undefined_value(),
            ));
        }
        list = ArrayList::add_object(isolate, list, value, AllocationType::Young);
    }
    info.set_property_list(TaggedUnion::from_tagged(list.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
}

impl ApiNatives {
    #[cfg(not(feature = "libv8.so"))]
    /// A convenient internal wrapper around FunctionTemplate::New() for creating
    /// getter/setter callback function templates.
    pub unsafe fn create_accessor_function_template_info(
        i_isolate: Ptr<Isolate>,
        callback: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
        length: i32,
        side_effect_type: SideEffectType,
    ) -> DirectHandle<FunctionTemplateInfo> {
        // TODO(v8:5962): move function_template_new() from api.cc here.
        let isolate = i_isolate.cast::<v8_isolate::Isolate>();
        let func_template = FunctionTemplate::make(
            isolate,
            callback,
            Local::<Data>::from_local_value(Local::new()),
            Local::new(),
            length,
            ConstructorBehavior::Throw,
            side_effect_type,
            Ptr::null(),
            0,
            0,
            0,
        );
        Utils::open_direct_handle_function_template(func_template.deref())
    }

    pub unsafe fn instantiate_function_native_context(
        isolate: Ptr<Isolate>,
        native_context: DirectHandle<NativeContext>,
        data: DirectHandle<FunctionTemplateInfo>,
        maybe_name: MaybeDirectHandle<Name>,
    ) -> MaybeHandle<JSFunction> {
        rt::object!(invoke_scope = InvokeScope::construct(isolate));
        instantiate_function_native_context(isolate, native_context, data, maybe_name)
    }

    pub unsafe fn instantiate_function(
        isolate: Ptr<Isolate>,
        data: DirectHandle<FunctionTemplateInfo>,
        maybe_name: MaybeDirectHandle<Name>,
    ) -> MaybeHandle<JSFunction> {
        rt::object!(invoke_scope = InvokeScope::construct(isolate));
        instantiate_function(isolate, data, maybe_name)
    }

    pub unsafe fn instantiate_object(
        isolate: Ptr<Isolate>,
        data: DirectHandle<ObjectTemplateInfo>,
        new_target: DirectHandle<JSReceiver>,
    ) -> MaybeHandle<JSObject> {
        rt::object!(invoke_scope = InvokeScope::construct(isolate));
        instantiate_object(isolate, data, new_target, false)
    }

    pub unsafe fn instantiate_remote_object(data: DirectHandle<ObjectTemplateInfo>) -> MaybeHandle<JSObject> {
        let isolate = Isolate::Current();
        rt::object!(invoke_scope = InvokeScope::construct(isolate));
        let constructor = <DirectHandle<FunctionTemplateInfo>>::with_object(
            cast::<FunctionTemplateInfo, Union<FunctionTemplateInfo, Undefined>, _, Tagged<FunctionTemplateInfo>>(
                data.constructor(),
            ),
            isolate,
        );
        let object_map = <DirectHandle<Map>>::from_handle(
            isolate.factory().new_contextless_map(
                instance_types::JS_SPECIAL_API_OBJECT_TYPE,
                JSSpecialObject::HEADER_SIZE
                    .wrapping_add(data.embedder_field_count().wrapping_mul(EMBEDDER_DATA_SLOT_SIZE)),
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                0,
                AllocationType::Map,
            ),
        );
        object_map.set_constructor(
            TaggedObject::from_tagged_impl(constructor.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        object_map.set_is_access_check_needed(true);
        object_map.set_may_have_interesting_properties(true);
        let object = isolate.factory().new_js_object_from_map(
            object_map,
            AllocationType::Young,
            MaybeDirectHandle::from_direct_handle(<DirectHandle<AllocationSite>>::null()),
            NewJSObjectType::MaybeEmbedderFieldsAndApiWrapper,
        );
        JSObject::force_set_prototype(
            isolate,
            DirectHandle::from_handle(object),
            DirectHandle::from_handle_null(isolate.factory().null_value()),
        );
        MaybeHandle::from_handle(object)
    }

    pub unsafe fn add_data_property(
        isolate: Ptr<Isolate>,
        info: DirectHandle<TemplateInfoWithProperties>,
        mut name: DirectHandle<Name>,
        value: DirectHandle<Object, Handle<Object>>,
        attributes: PropertyAttributes,
    ) {
        if is_string_heap_object(name.deref().base) {
            name = <DirectHandle<Name>>::from_direct_handle(
                isolate.factory().internalize_string_direct_handle_string(cast::<String, Name, _, _>(name)),
            );
        }
        let details =
            PropertyDetails::with_kind_and_constness(PropertyKind::Data, attributes, PropertyConstness::Mutable, 0);
        let mut data: [DirectHandle<Object, Handle<Object>>; 3] = [
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_name(name),
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_smi(direct_handle_tagged(
                details.as_smi(),
                isolate,
            )),
            value,
        ];
        add_property_to_property_list(isolate, info, vector_of_2(data.p()));
    }

    pub unsafe fn add_data_property_intrinsic(
        isolate: Ptr<Isolate>,
        info: DirectHandle<TemplateInfoWithProperties>,
        mut name: DirectHandle<Name>,
        intrinsic: Intrinsic,
        attributes: PropertyAttributes,
    ) {
        if is_string_heap_object(name.deref().base) {
            name = <DirectHandle<Name>>::from_direct_handle(
                isolate.factory().internalize_string_direct_handle_string(cast::<String, Name, _, _>(name)),
            );
        }
        let value = direct_handle_tagged::<Smi, _, Handle<Smi>>(Smi::from_int(intrinsic as i32), isolate);
        let intrinsic_marker = isolate.factory().true_value();
        let details =
            PropertyDetails::with_kind_and_constness(PropertyKind::Data, attributes, PropertyConstness::Mutable, 0);
        let mut data: [DirectHandle<Object, Handle<Object>>; 4] = [
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_name(name),
            DirectHandle::<Object, Handle<Object>>::from_handle_true(intrinsic_marker),
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_smi(direct_handle_tagged(
                details.as_smi(),
                isolate,
            )),
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_smi(value),
        ];
        add_property_to_property_list(isolate, info, vector_of_2(data.p()));
    }

    pub unsafe fn add_accessor_property(
        isolate: Ptr<Isolate>,
        info: DirectHandle<TemplateInfoWithProperties>,
        mut name: DirectHandle<Name>,
        getter: DirectHandle<FunctionTemplateInfo>,
        setter: DirectHandle<FunctionTemplateInfo>,
        attributes: PropertyAttributes,
    ) {
        if is_string_heap_object(name.deref().base) {
            name = <DirectHandle<Name>>::from_direct_handle(
                isolate.factory().internalize_string_direct_handle_string(cast::<String, Name, _, _>(name)),
            );
        }
        if !getter.is_null() {
            getter.set_published(true);
        }
        if !setter.is_null() {
            setter.set_published(true);
        }
        let details =
            PropertyDetails::with_kind_and_constness(PropertyKind::Accessor, attributes, PropertyConstness::Mutable, 0);
        let mut data: [DirectHandle<Object, Handle<Object>>; 4] = [
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_name(name),
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_smi(direct_handle_tagged(
                details.as_smi(),
                isolate,
            )),
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_function_template_info(getter),
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_function_template_info(setter),
        ];
        add_property_to_property_list(isolate, info, vector_of_2(data.p()));
    }

    pub unsafe fn add_native_data_property(
        isolate: Ptr<Isolate>,
        info: DirectHandle<TemplateInfoWithProperties>,
        property: DirectHandle<AccessorInfo>,
    ) {
        let maybe_list = TaggedObject::from_tagged_impl(info.property_accessors().base.base);
        let mut list: DirectHandle<ArrayList> = if is_undefined_object(maybe_list) {
            ArrayList::make_isolate(isolate, 1, AllocationType::Old)
        } else {
            direct_handle_tagged::<ArrayList, _, Handle_2<ArrayList>>(
                cast::<ArrayList, Object, _, Tagged<ArrayList>>(maybe_list),
                isolate,
            )
        };
        list = ArrayList::add_object(
            isolate,
            list,
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_accessor_info(property),
            AllocationType::Young,
        );
        info.set_property_accessors(TaggedUnion::from_tagged(list.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    pub unsafe fn create_api_function(
        isolate: Ptr<Isolate>,
        native_context: DirectHandle<NativeContext>,
        obj: DirectHandle<FunctionTemplateInfo>,
        mut prototype: DirectHandle<Object, Handle<Object>>,
        type_: InstanceType,
        maybe_name: MaybeDirectHandle<Name>,
    ) -> Handle_2<JSFunction> {
        let shared = <DirectHandle<SharedFunctionInfo>>::from_handle(
            FunctionTemplateInfo::get_or_create_shared_function_info_isolate(isolate, obj, maybe_name),
        );
        // To simplify things, API functions always have shared name.
        // DCHECK(shared->has_shared_name());
        let result: Handle_2<JSFunction> = {
            rt::local!(
                t = JSFunctionBuilder::construct(
                    isolate,
                    shared,
                    DirectHandle::from_direct_handle_native_context(native_context)
                )
            );
            t.build()
        };
        if obj.remove_prototype() {
            // DCHECK(prototype.is_null());
            // DCHECK(result->shared()->is_api_function());
            // DCHECK(!IsConstructor(*result));
            // DCHECK(!result->has_prototype_slot());
            return result;
        }
        // Down from here is only valid for API functions that can be used as a
        // constructor (don't set the "remove prototype" flag).
        // DCHECK(result->has_prototype_slot());
        if obj.read_only_prototype() {
            result.set_map(isolate, isolate.function_with_readonly_prototype_map().deref());
        }
        if is_the_hole_object(prototype.deref_object()) {
            prototype = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_object(
                isolate.factory().new_function_prototype(DirectHandle::from_handle(result)),
            );
        } else if is_undefined(obj.get_prototype_provider_template().base) {
            JSObject::add_property(
                isolate,
                cast::<JSObject, Object, _, _>(prototype),
                DirectHandle::from_handle_internalized_string(isolate.factory().constructor_string()),
                DirectHandle::from_handle_js_function(result),
                DONT_ENUM,
            );
        }
        let mut embedder_field_count: i32 = 0;
        let mut immutable_proto = false;
        if !is_undefined(obj.get_instance_template().base) {
            let get_instance_template = <DirectHandle<ObjectTemplateInfo>>::with_object(
                cast::<ObjectTemplateInfo, Union<Undefined, ObjectTemplateInfo>, _, Tagged<ObjectTemplateInfo>>(
                    obj.get_instance_template(),
                ),
                isolate,
            );
            embedder_field_count = get_instance_template.embedder_field_count();
            immutable_proto = get_instance_template.immutable_proto();
        }
        // JSFunction requires information about the prototype slot.
        rt::dcheck!(!is_js_function(type_));
        let instance_size = JSObject::get_header_size_instance_type(type_)
            .wrapping_add(EMBEDDER_DATA_SLOT_SIZE.wrapping_mul(embedder_field_count));
        let map = cast::<JSInterceptorMap, ExtendedMap, _, DirectHandle<JSInterceptorMap>>(
            isolate.factory().new_contextful_map_native_context_extended_map_kind(
                native_context,
                ExtendedMapKind::JSInterceptorMap,
                type_,
                instance_size,
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                0,
                AllocationType::Map,
            ),
        );
        map.init_flags_and_clear_extended_padding();
        // Complete initialization of map's interceptor fields and set interceptor
        // related bits.
        let mut maybe_interceptor = obj.get_named_property_handler();
        if !is_undefined(maybe_interceptor.base) {
            map.set_has_named_interceptor(true);
            map.set_may_have_interesting_properties(true);
            map.set_named_interceptor(
                cast::<InterceptorInfo, Union<Undefined, InterceptorInfo>, _, _>(maybe_interceptor),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else {
            map.set_named_interceptor(
                Tagged::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).noop_named_interceptor_info()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        maybe_interceptor = obj.get_indexed_property_handler();
        if !is_undefined(maybe_interceptor.base) {
            map.set_has_indexed_interceptor(true);
            let info = cast::<InterceptorInfo, Union<Undefined, InterceptorInfo>, _, Tagged<InterceptorInfo>>(
                maybe_interceptor,
            );
            map.set_indexed_interceptor(info, WriteBarrierMode::UPDATE_WRITE_BARRIER);
            if V8_FLAGS.fast_api_iterable_to_list.to_value() && info.has_indexed_iterable_to_list() {
                let is_valid =
                    !obj.needs_access_check()
                        && is_object_template_info_heap_object(obj.get_prototype_template().base)
                        && is_array_list(
                            cast::<
                                ObjectTemplateInfo,
                                Union<Undefined, ObjectTemplateInfo>,
                                _,
                                Tagged<ObjectTemplateInfo>,
                            >(obj.get_prototype_template())
                            .property_list()
                            .base,
                        );
                // DCHECK(!obj->needs_access_check());
                // DCHECK(is_object_template_info(obj->get_prototype_template()));
                // DCHECK(is_array_list(Cast<ObjectTemplateInfo>(obj->get_prototype_template()) ->property_list()));
                if is_valid {
                    map.set_supports_fast_iterable_to_list(true);
                }
            }
        } else {
            map.set_indexed_interceptor(
                Tagged::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).noop_indexed_interceptor_info()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        // Initialize with invalidated cell, it'll be healed lazily upon the
        // first usage.
        map.set_fast_case_validity_cell(
            Tagged::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).invalid_prototype_validity_cell()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // Mark as undetectable if needed.
        if obj.undetectable() {
            // We only allow callable undetectable receivers here, since this whole
            // undetectable business is only to support document.all, which is both
            // undetectable and callable. If we ever see the need to have an object
            // that is undetectable but not callable, we need to update the types.h
            // to allow encoding this.
            check!(!is_undefined(obj.get_instance_call_handler().base), c"!IsUndefined(obj->GetInstanceCallHandler())");
            if Protectors::is_no_undetectable_objects_intact(isolate) {
                Protectors::invalidate_no_undetectable_objects(isolate);
            }
            map.set_is_undetectable(true);
        }
        // Mark as needs_access_check if needed.
        if obj.needs_access_check() {
            map.set_is_access_check_needed(true);
            map.set_may_have_interesting_properties(true);
        }
        // Mark instance as callable in the map.
        if !is_undefined(obj.get_instance_call_handler().base) {
            map.set_is_callable(true);
            map.set_is_constructor(!obj.undetectable());
        }
        if immutable_proto {
            map.set_is_immutable_proto(true);
        }
        JSFunction::set_initial_map(
            isolate,
            DirectHandle::from_handle(result),
            <DirectHandle<Map>>::from_direct_handle_js_interceptor_map(map),
            DirectHandle::from_direct_handle_js_object(cast::<JSObject, Object, _, _>(prototype)),
        );
        result
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/api/api_natives.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
