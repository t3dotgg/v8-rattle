// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/api/api-natives.cc, src/api/api-natives.h

use crate::builtin_definitions::builtin;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function_callback::FunctionCallbackInfo_Value;
use crate::include::v8_local_handle::{Local_Data, Local_FunctionTemplate, Local_Signature, Local_Value};
use crate::include::v8_maybe::{Just_ShouldThrow_148, kNullMaybe};
use crate::include::v8_object::SideEffectType;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::{
    FunctionTemplate, Intrinsic, constructor_behavior, kArrayProto_entries, kArrayProto_forEach, kArrayProto_keys,
    kArrayProto_values, kArrayPrototype, kAsyncIteratorPrototype, kErrorPrototype, kIteratorPrototype,
    kMapIteratorPrototype, kObjProto_valueOf, kSetIteratorPrototype,
};
use crate::src::api::api::Utils;
use crate::src::base::logging::{CmpEQImpl_i32_i32, V8_Fatal};
use crate::src::base::vector::{
    Vector_DirectHandle_Object, base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_2ddb6,
    base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_a369b,
};
use crate::src::builtins::builtins::Builtins;
use crate::src::common::globals::{
    AllocationHint, NewJSObjectType, allocation_type, extended_map_kind, kEmbedderDataSlotSize, kThrowOnError,
    new_js_object_type, store_origin,
};
use crate::src::execution::isolate::{Isolate, SaveContext};
use crate::src::execution::protectors::Protectors;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle_AccessorInfo, DirectHandle_AllocationSite, DirectHandle_ArrayList, DirectHandle_Code,
    DirectHandle_Context, DirectHandle_FixedArray, DirectHandle_FunctionTemplateInfo, DirectHandle_JSAny,
    DirectHandle_JSFunction, DirectHandle_JSObject, DirectHandle_JSPrototype, DirectHandle_JSReceiver,
    DirectHandle_Map, DirectHandle_Name, DirectHandle_NativeContext, DirectHandle_Object,
    DirectHandle_ObjectTemplateInfo, DirectHandle_SharedFunctionInfo, DirectHandle_TemplateInfo,
    DirectHandle_TemplateInfoWithProperties, HandleScope, Handle_JSFunction, Handle_JSObject, Handle_Object,
    direct_handle_ArrayList, direct_handle_FunctionTemplateInfo, direct_handle_JSFunction, direct_handle_Name,
    direct_handle_Object, direct_handle_ObjectTemplateInfo, direct_handle_Smi, handle_Object,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle_AllocationSite, MaybeDirectHandle_JSObject, MaybeDirectHandle_Name, MaybeDirectHandle_Object,
    MaybeHandle_JSFunction, MaybeHandle_JSObject,
};
use crate::src::heap::factory::{Factory, Factory_JSFunctionBuilder};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::casting::{
    Cast_0593, Cast_7bc5, Cast_8bd2, Cast_AccessorInfo_Object_Tagged, Cast_ArrayList_Object_Tagged,
    Cast_InterceptorInfo_b0f1, Cast_JSFunction_JSObject_Handle, Cast_JSFunction_JSReceiver_Tagged,
    Cast_JSFunction_Object_DirectHandle, Cast_JSFunction_d281, Cast_JSInterceptorMap_cc9f,
    Cast_JSObject_Object_DirectHandle, Cast_Name_Name_Tagged, Cast_Name_Object_Tagged, Cast_Object_Undefined_Handle,
    Cast_Smi_Object_Tagged, Cast_String__Name_DirectHandle, Cast_bb8f, Cast_fe82,
    TryCast_JSPrototype_Object_DirectHandle,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::TERMINAL_FAST_ELEMENTS_KIND;
use crate::src::objects::fixed_array::{
    ArrayList, TaggedArrayBase_ArrayList_Object_HeapObject, TaggedArrayBase_FixedArray_Object,
};
use crate::src::objects::heap_object::{
    HeapObject, IsArrayList, IsFunctionTemplateInfo, IsJSFunction_Tagged_HeapObject, IsObjectTemplateInfo,
    IsObjectTemplateInfo_Tagged_HeapObject, IsString_Tagged_HeapObject,
};
use crate::src::objects::instance_type::{
    InstanceType, IsJSApiWrapperObjectMap, JS_API_OBJECT_TYPE, JS_SPECIAL_API_OBJECT_TYPE,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_interceptor_map::JSInterceptorMap;
use crate::src::objects::js_objects::{JSObject, JSReceiver, JSSpecialObject};
use crate::src::objects::lookup::{LookupIterator, PropertyKey};
use crate::src::objects::map::Map;
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::objects::{Object, SPECIAL_TRANSITION, UPDATE_WRITE_BARRIER, enforce_define_semantics};
use crate::src::objects::oddball_predicates::{IsTheHole, IsUndefined, IsUndefined_Tagged_HeapObject};
use crate::src::objects::property_details::{
    DONT_ENUM, PropertyAttributes, PropertyDetails, PropertyKind, property_constness, property_kind,
};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{
    Tagged_Cell, Tagged_FunctionTemplateInfo, Tagged_InterceptorInfo, Tagged_JSReceiver, Tagged_Object,
    Tagged_ObjectTemplateInfo, Tagged_Union_ArrayList_Undefined,
};
use crate::src::objects::templates::{
    FunctionTemplateInfo, ObjectTemplateInfo, TemplateInfo, TemplateInfoWithProperties, template_info_caching_mode,
};
use crate::src::roots::roots::ReadOnlyRoots;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InvokeScope {
    pub isolate_: *mut Isolate,
    pub save_context_: SaveContext,
}

impl rt::Destroy for InvokeScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut InvokeScope) { InvokeScope::dtor(this) }
}

impl InvokeScope {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        SaveContext::ctor(&raw mut (*this).save_context_, isolate);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        let has_exception = Isolate::has_exception((*this).isolate_);
        if has_exception {
            Isolate::ReportPendingMessages((*this).isolate_, true);
        } else {
            Isolate::clear_pending_message((*this).isolate_);
        }
        SaveContext::dtor(&raw mut (*this).save_context_);
    }
}

pub unsafe fn InstantiateFunction(
    isolate: *mut Isolate,
    data: DirectHandle_FunctionTemplateInfo,
    maybe_name: MaybeDirectHandle_Name,
) -> MaybeHandle_JSFunction {
    InstantiateFunction_DirectHandle_NativeContext(
        isolate,
        DirectHandle_NativeContext::new_NativeContext(Isolate::native_context(isolate)),
        data,
        maybe_name,
    )
}

pub unsafe fn Instantiate(
    isolate: *mut Isolate,
    data: DirectHandle_Object,
    maybe_name: MaybeDirectHandle_Name,
) -> MaybeDirectHandle_Object {
    if IsFunctionTemplateInfo(data.op_deref()) {
        MaybeDirectHandle_Object::new_JSFunction(InstantiateFunction(
            isolate,
            Cast_fe82(data, SourceLocation::CurrentIfDebug()),
            maybe_name,
        ))
    } else if IsObjectTemplateInfo(data.op_deref()) {
        MaybeDirectHandle_Object::new_JSObject_MaybeHandle_JSObject(InstantiateObject(
            isolate,
            Cast_8bd2(data, SourceLocation::CurrentIfDebug()),
            DirectHandle_JSReceiver::new(),
            false,
        ))
    } else {
        MaybeDirectHandle_Object::new_Object_DirectHandle_Object(data)
    }
}

pub unsafe fn DefineAccessorProperty(
    isolate: *mut Isolate,
    object: DirectHandle_JSObject,
    name: DirectHandle_Name,
    mut getter: DirectHandle_Object,
    mut setter: DirectHandle_Object,
    attributes: PropertyAttributes,
) -> MaybeDirectHandle_Object {
    if IsFunctionTemplateInfo(getter.op_deref())
        && FunctionTemplateInfo::BreakAtEntry(
            Cast_0593(getter.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
            isolate,
        )
    {
        if !InstantiateFunction(
            isolate,
            Cast_fe82(getter, SourceLocation::CurrentIfDebug()),
            MaybeDirectHandle_Name::new(),
        )
        .To_Object(&raw mut getter)
        {
            return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        let trampoline = DirectHandle_Code::new_Code(Builtins::code_handle(
            Isolate::builtins(isolate),
            builtin::DebugBreakTrampoline,
        ));
        JSFunction::UpdateCode(
            Cast_JSFunction_Object_DirectHandle(getter, SourceLocation::CurrentIfDebug())
                .op_arrow()
                .op_arrow()
                .op_arrow(),
            isolate,
            trampoline.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
    }
    if IsFunctionTemplateInfo(setter.op_deref())
        && FunctionTemplateInfo::BreakAtEntry(
            Cast_0593(setter.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
            isolate,
        )
    {
        if !InstantiateFunction(
            isolate,
            Cast_fe82(setter, SourceLocation::CurrentIfDebug()),
            MaybeDirectHandle_Name::new(),
        )
        .To_Object(&raw mut setter)
        {
            return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        let trampoline = DirectHandle_Code::new_Code(Builtins::code_handle(
            Isolate::builtins(isolate),
            builtin::DebugBreakTrampoline,
        ));
        JSFunction::UpdateCode(
            Cast_JSFunction_Object_DirectHandle(setter, SourceLocation::CurrentIfDebug())
                .op_arrow()
                .op_arrow()
                .op_arrow(),
            isolate,
            trampoline.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
    }
    if JSObject::DefineOwnAccessorIgnoreAttributes_DirectHandle_JSObject(object, name, getter, setter, attributes)
        .IsEmpty()
    {
        return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
    }
    MaybeDirectHandle_Object::new_JSObject_DirectHandle_JSObject(object)
}

pub unsafe fn DefineDataProperty(
    isolate: *mut Isolate,
    object: DirectHandle_JSObject,
    name: DirectHandle_Name,
    prop_data: DirectHandle_Object,
    attributes: PropertyAttributes,
) -> MaybeDirectHandle_Object {
    let mut value = DirectHandle_Object::new();
    if !Instantiate(isolate, prop_data, MaybeDirectHandle_Name::new_Name(name)).To_Object(&raw mut value) {
        return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
    }
    let mut key = rt::room!(PropertyKey);
    PropertyKey::ctor_DirectHandle(&raw mut key, isolate, name);
    let mut it = rt::room!(LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
        &raw mut it,
        isolate,
        DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(object),
        key,
        LookupIterator::OWN_SKIP_INTERCEPTOR,
    );
    if Object::AddDataProperty(
        &raw mut it,
        value,
        attributes,
        Just_ShouldThrow_148(kThrowOnError),
        store_origin::kNamed,
        enforce_define_semantics::kSet,
    )
    .IsEmpty()
    {
        return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
    }
    MaybeDirectHandle_Object::new_Object_DirectHandle_Object(value)
}

pub unsafe fn DisableAccessChecks(isolate: *mut Isolate, object: DirectHandle_JSObject) {
    let old_map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
        HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base),
        isolate,
    );
    // Copy map so it won't interfere constructor's initial map.
    let new_map =
        DirectHandle_Map::new_Map(Map::Copy_(isolate, old_map, c"DisableAccessChecks".as_ptr(), SPECIAL_TRANSITION));
    Map::set_is_access_check_needed(new_map.op_arrow().op_arrow().op_arrow(), false);
    JSObject::MigrateToMap(isolate, object, new_map, 0);
}

pub unsafe fn EnableAccessChecks(isolate: *mut Isolate, object: DirectHandle_JSObject) {
    let old_map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
        HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base),
        isolate,
    );
    // Copy map so it won't interfere constructor's initial map.
    let new_map =
        DirectHandle_Map::new_Map(Map::Copy_(isolate, old_map, c"EnableAccessChecks".as_ptr(), SPECIAL_TRANSITION));
    Map::set_is_access_check_needed(new_map.op_arrow().op_arrow().op_arrow(), true);
    Map::set_may_have_interesting_properties(new_map.op_arrow().op_arrow().op_arrow(), true);
    JSObject::MigrateToMap(isolate, object, new_map, 0);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckDisableScope {
    pub isolate_: *mut Isolate,
    pub disabled_: bool,
    pub obj_: DirectHandle_JSObject,
}

impl rt::Destroy for AccessCheckDisableScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut AccessCheckDisableScope) { AccessCheckDisableScope::dtor(this) }
}

impl AccessCheckDisableScope {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, obj: DirectHandle_JSObject) -> Self {
        let this = Self {
            isolate_: isolate,
            disabled_: Map::is_access_check_needed(
                HeapObject::map(&raw const (*obj.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
            ),
            obj_: obj,
        };
        if this.disabled_ {
            DisableAccessChecks(this.isolate_, this.obj_);
        }
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).disabled_ {
            EnableAccessChecks((*this).isolate_, (*this).obj_);
        }
    }
}

pub unsafe fn GetIntrinsic(isolate: *mut Isolate, intrinsic: Intrinsic) -> Tagged_Object {
    let native_context = DirectHandle_Context::new_NativeContext(Isolate::native_context(isolate));
    match intrinsic {
        kArrayProto_entries => {
            return Tagged_Object::new_TaggedImpl_1_usize(
                Context::array_entries_iterator(native_context.op_arrow().op_arrow().op_arrow()).base.base,
            );
        }
        kArrayProto_forEach => {
            return Tagged_Object::new_TaggedImpl_1_usize(
                Context::array_for_each_iterator(native_context.op_arrow().op_arrow().op_arrow()).base.base,
            );
        }
        kArrayProto_keys => {
            return Tagged_Object::new_TaggedImpl_1_usize(
                Context::array_keys_iterator(native_context.op_arrow().op_arrow().op_arrow()).base.base,
            );
        }
        kArrayProto_values => {
            return Tagged_Object::new_TaggedImpl_1_usize(
                Context::array_values_iterator(native_context.op_arrow().op_arrow().op_arrow()).base.base,
            );
        }
        kArrayPrototype => {
            return Tagged_Object::new_TaggedImpl_1_usize(
                Context::initial_array_prototype(native_context.op_arrow().op_arrow().op_arrow()).base.base,
            );
        }
        kAsyncIteratorPrototype => {
            return Tagged_Object::new_TaggedImpl_1_usize(
                Context::initial_async_iterator_prototype(native_context.op_arrow().op_arrow().op_arrow()).base.base,
            );
        }
        kErrorPrototype => {
            return Tagged_Object::new_TaggedImpl_1_usize(
                Context::initial_error_prototype(native_context.op_arrow().op_arrow().op_arrow()).base.base,
            );
        }
        kIteratorPrototype => {
            return Tagged_Object::new_TaggedImpl_1_usize(
                Context::initial_iterator_prototype(native_context.op_arrow().op_arrow().op_arrow()).base.base,
            );
        }
        kMapIteratorPrototype => {
            return Tagged_Object::new_TaggedImpl_1_usize(
                Context::initial_map_iterator_prototype(native_context.op_arrow().op_arrow().op_arrow()).base.base,
            );
        }
        kObjProto_valueOf => {
            return Tagged_Object::new_TaggedImpl_1_usize(
                Context::object_value_of_function(native_context.op_arrow().op_arrow().op_arrow()).base.base,
            );
        }
        kSetIteratorPrototype => {
            return Tagged_Object::new_TaggedImpl_1_usize(
                Context::initial_set_iterator_prototype(native_context.op_arrow().op_arrow().op_arrow()).base.base,
            );
        }
        _ => {}
    }
    Tagged_Object::new()
}

pub unsafe fn ConfigureInstance_FunctionTemplateInfo(
    isolate: *mut Isolate,
    obj: Handle_JSObject,
    data: DirectHandle_FunctionTemplateInfo,
) -> MaybeHandle_JSObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Disable access checks while instantiating the object.
    let _access_check_scope =
        rt::scoped(AccessCheckDisableScope::new(isolate, DirectHandle_JSObject::new_JSObject(obj)));
    // Walk the inheritance chain and copy all accessors to current object.
    let mut max_number_of_properties: i32 = 0;
    let mut info: Tagged_FunctionTemplateInfo = data.op_deref();
    while !info.base.is_null() {
        let props = Tagged_Object::new_TaggedImpl_1_usize(
            TemplateInfoWithProperties::property_accessors(info.op_arrow() as *const TemplateInfoWithProperties)
                .base
                .base,
        );
        if !IsUndefined(props) {
            max_number_of_properties = max_number_of_properties.wrapping_add(ArrayList::length(
                Cast_ArrayList_Object_Tagged(props, SourceLocation::CurrentIfDebug()).op_arrow(),
            ));
        }
        info = FunctionTemplateInfo::GetParent(info.op_arrow(), isolate);
    }
    if max_number_of_properties > 0 {
        let mut valid_descriptors: i32 = 0;
        // Use a temporary FixedArray to accumulate unique accessors.
        let array = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            max_number_of_properties as u32,
            allocation_type::kYoung,
            AllocationHint::new(),
        ));
        // TODO(leszeks): Avoid creating unnecessary handles for cases where we
        // don't need to append anything.
        let mut temp = DirectHandle_FunctionTemplateInfo::new_Tagged_FunctionTemplateInfo(data.op_deref(), isolate);
        while !temp.op_deref().base.is_null() {
            // Accumulate accessors.
            let maybe_properties = Tagged_Object::new_TaggedImpl_1_usize(
                TemplateInfoWithProperties::property_accessors(
                    temp.op_arrow().op_arrow().op_arrow() as *const TemplateInfoWithProperties
                )
                .base
                .base,
            );
            if !IsUndefined(maybe_properties) {
                valid_descriptors = AccessorInfo::AppendUnique(
                    isolate,
                    direct_handle_Object(maybe_properties, isolate),
                    array,
                    valid_descriptors,
                );
            }
            temp = direct_handle_FunctionTemplateInfo(
                FunctionTemplateInfo::GetParent(temp.op_arrow().op_arrow().op_arrow(), isolate),
                isolate,
            );
        }
        // Install accumulated accessors.
        for i in 0..valid_descriptors {
            let accessor = DirectHandle_AccessorInfo::new_Tagged_AccessorInfo(
                Cast_AccessorInfo_Object_Tagged(
                    TaggedArrayBase_FixedArray_Object::get(
                        array.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        i as u32,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            let name = DirectHandle_Name::new_Tagged_Name_Isolate_ptr(
                Cast_Name_Name_Tagged(
                    AccessorInfo::name(accessor.op_arrow().op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            JSObject::SetAccessor(
                DirectHandle_JSObject::new_JSObject(obj),
                name,
                accessor,
                AccessorInfo::initial_property_attributes(accessor.op_arrow().op_arrow().op_arrow()),
            )
            .Assert();
        }
    }
    let maybe_property_list = Tagged_Object::new_TaggedImpl_1_usize(
        TemplateInfoWithProperties::property_list(
            data.op_arrow().op_arrow().op_arrow() as *const TemplateInfoWithProperties
        )
        .base
        .base,
    );
    if IsUndefined(maybe_property_list) {
        return MaybeHandle_JSObject::new_JSObject(obj);
    }
    let properties = DirectHandle_ArrayList::new_Tagged_ArrayList(
        Cast_ArrayList_Object_Tagged(maybe_property_list, SourceLocation::CurrentIfDebug()),
        isolate,
    );
    // The properties list consists of tuples describing each property:
    //  - <name, property details, property value> (data property),
    //  - <name, property details, getter, setter> (accessor property),
    //  - <name, intrinsic marker, property details, property value>
    //    (intrinsic data property).
    // See ApiNatives::AddDataProperty()/AddAccessorProperty() for details.
    let properties_length = ArrayList::length(properties.op_arrow().op_arrow().op_arrow());
    if properties_length == 0 {
        return MaybeHandle_JSObject::new_JSObject(obj);
    }
    let mut properties_count: i32 = 0;
    let mut i: i32 = 0;
    while i < properties_length {
        let name = direct_handle_Name(
            Cast_Name_Object_Tagged(
                TaggedArrayBase_ArrayList_Object_HeapObject::get(
                    properties.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_ArrayList_Object_HeapObject,
                    i as u32,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        i = i.wrapping_add(1);
        let bit = TaggedArrayBase_ArrayList_Object_HeapObject::get(
            properties.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_ArrayList_Object_HeapObject,
            i as u32,
        );
        i = i.wrapping_add(1);
        if IsSmi_Tagged_Object(bit) {
            let details =
                PropertyDetails::new_Tagged_Smi(Cast_Smi_Object_Tagged(bit, SourceLocation::CurrentIfDebug()));
            let attributes: PropertyAttributes = details.attributes();
            let kind: PropertyKind = details.kind();
            if kind == property_kind::kData {
                let prop_data = handle_Object(
                    TaggedArrayBase_ArrayList_Object_HeapObject::get(
                        properties.op_arrow().op_arrow().op_arrow()
                            as *const TaggedArrayBase_ArrayList_Object_HeapObject,
                        i as u32,
                    ),
                    isolate,
                );
                i = i.wrapping_add(1);
                if DefineDataProperty(
                    isolate,
                    DirectHandle_JSObject::new_JSObject(obj),
                    name,
                    DirectHandle_Object::new_Object(prop_data),
                    attributes,
                )
                .IsEmpty()
                {
                    return MaybeHandle_JSObject::new_NullMaybeType(kNullMaybe);
                }
            } else {
                let getter = direct_handle_Object(
                    TaggedArrayBase_ArrayList_Object_HeapObject::get(
                        properties.op_arrow().op_arrow().op_arrow()
                            as *const TaggedArrayBase_ArrayList_Object_HeapObject,
                        i as u32,
                    ),
                    isolate,
                );
                i = i.wrapping_add(1);
                let setter = direct_handle_Object(
                    TaggedArrayBase_ArrayList_Object_HeapObject::get(
                        properties.op_arrow().op_arrow().op_arrow()
                            as *const TaggedArrayBase_ArrayList_Object_HeapObject,
                        i as u32,
                    ),
                    isolate,
                );
                i = i.wrapping_add(1);
                if DefineAccessorProperty(
                    isolate,
                    DirectHandle_JSObject::new_JSObject(obj),
                    name,
                    getter,
                    setter,
                    attributes,
                )
                .IsEmpty()
                {
                    return MaybeHandle_JSObject::new_NullMaybeType(kNullMaybe);
                }
            }
        } else {
            // Intrinsic data property --- Get appropriate value from the current
            // context.
            let details = PropertyDetails::new_Tagged_Smi(Cast_Smi_Object_Tagged(
                TaggedArrayBase_ArrayList_Object_HeapObject::get(
                    properties.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_ArrayList_Object_HeapObject,
                    i as u32,
                ),
                SourceLocation::CurrentIfDebug(),
            ));
            i = i.wrapping_add(1);
            let attributes: PropertyAttributes = details.attributes();
            let intrinsic = Smi::ToInt(TaggedArrayBase_ArrayList_Object_HeapObject::get(
                properties.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_ArrayList_Object_HeapObject,
                i as u32,
            )) as Intrinsic;
            i = i.wrapping_add(1);
            let prop_data = handle_Object(GetIntrinsic(isolate, intrinsic), isolate);
            if DefineDataProperty(
                isolate,
                DirectHandle_JSObject::new_JSObject(obj),
                name,
                DirectHandle_Object::new_Object(prop_data),
                attributes,
            )
            .IsEmpty()
            {
                return MaybeHandle_JSObject::new_NullMaybeType(kNullMaybe);
            }
        }
        properties_count = properties_count.wrapping_add(1);
    }
    let _cmp = CmpEQImpl_i32_i32(
        properties_count,
        TemplateInfoWithProperties::number_of_properties(
            data.op_arrow().op_arrow().op_arrow() as *const TemplateInfoWithProperties
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"properties_count == data->number_of_properties()");
    MaybeHandle_JSObject::new_JSObject(obj)
}

pub unsafe fn ConfigureInstance_ObjectTemplateInfo(
    isolate: *mut Isolate,
    obj: Handle_JSObject,
    data: DirectHandle_ObjectTemplateInfo,
) -> MaybeHandle_JSObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Disable access checks while instantiating the object.
    let _access_check_scope =
        rt::scoped(AccessCheckDisableScope::new(isolate, DirectHandle_JSObject::new_JSObject(obj)));
    // Walk the inheritance chain and copy all accessors to current object.
    let mut max_number_of_properties: i32 = 0;
    let mut info: Tagged_ObjectTemplateInfo = data.op_deref();
    while !info.base.is_null() {
        let props = Tagged_Object::new_TaggedImpl_1_usize(
            TemplateInfoWithProperties::property_accessors(info.op_arrow() as *const TemplateInfoWithProperties)
                .base
                .base,
        );
        if !IsUndefined(props) {
            max_number_of_properties = max_number_of_properties.wrapping_add(ArrayList::length(
                Cast_ArrayList_Object_Tagged(props, SourceLocation::CurrentIfDebug()).op_arrow(),
            ));
        }
        info = ObjectTemplateInfo::GetParent(info.op_arrow(), isolate);
    }
    if max_number_of_properties > 0 {
        let mut valid_descriptors: i32 = 0;
        // Use a temporary FixedArray to accumulate unique accessors.
        let array = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            max_number_of_properties as u32,
            allocation_type::kYoung,
            AllocationHint::new(),
        ));
        // TODO(leszeks): Avoid creating unnecessary handles for cases where we
        // don't need to append anything.
        let mut temp = DirectHandle_ObjectTemplateInfo::new_Tagged_ObjectTemplateInfo(data.op_deref(), isolate);
        while !temp.op_deref().base.is_null() {
            // Accumulate accessors.
            let maybe_properties = Tagged_Object::new_TaggedImpl_1_usize(
                TemplateInfoWithProperties::property_accessors(
                    temp.op_arrow().op_arrow().op_arrow() as *const TemplateInfoWithProperties
                )
                .base
                .base,
            );
            if !IsUndefined(maybe_properties) {
                valid_descriptors = AccessorInfo::AppendUnique(
                    isolate,
                    direct_handle_Object(maybe_properties, isolate),
                    array,
                    valid_descriptors,
                );
            }
            temp = direct_handle_ObjectTemplateInfo(
                ObjectTemplateInfo::GetParent(temp.op_arrow().op_arrow().op_arrow(), isolate),
                isolate,
            );
        }
        // Install accumulated accessors.
        for i in 0..valid_descriptors {
            let accessor = DirectHandle_AccessorInfo::new_Tagged_AccessorInfo(
                Cast_AccessorInfo_Object_Tagged(
                    TaggedArrayBase_FixedArray_Object::get(
                        array.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        i as u32,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            let name = DirectHandle_Name::new_Tagged_Name_Isolate_ptr(
                Cast_Name_Name_Tagged(
                    AccessorInfo::name(accessor.op_arrow().op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            JSObject::SetAccessor(
                DirectHandle_JSObject::new_JSObject(obj),
                name,
                accessor,
                AccessorInfo::initial_property_attributes(accessor.op_arrow().op_arrow().op_arrow()),
            )
            .Assert();
        }
    }
    let maybe_property_list = Tagged_Object::new_TaggedImpl_1_usize(
        TemplateInfoWithProperties::property_list(
            data.op_arrow().op_arrow().op_arrow() as *const TemplateInfoWithProperties
        )
        .base
        .base,
    );
    if IsUndefined(maybe_property_list) {
        return MaybeHandle_JSObject::new_JSObject(obj);
    }
    let properties = DirectHandle_ArrayList::new_Tagged_ArrayList(
        Cast_ArrayList_Object_Tagged(maybe_property_list, SourceLocation::CurrentIfDebug()),
        isolate,
    );
    // The properties list consists of tuples describing each property:
    //  - <name, property details, property value> (data property),
    //  - <name, property details, getter, setter> (accessor property),
    //  - <name, intrinsic marker, property details, property value>
    //    (intrinsic data property).
    // See ApiNatives::AddDataProperty()/AddAccessorProperty() for details.
    let properties_length = ArrayList::length(properties.op_arrow().op_arrow().op_arrow());
    if properties_length == 0 {
        return MaybeHandle_JSObject::new_JSObject(obj);
    }
    let mut properties_count: i32 = 0;
    let mut i: i32 = 0;
    while i < properties_length {
        let name = direct_handle_Name(
            Cast_Name_Object_Tagged(
                TaggedArrayBase_ArrayList_Object_HeapObject::get(
                    properties.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_ArrayList_Object_HeapObject,
                    i as u32,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        i = i.wrapping_add(1);
        let bit = TaggedArrayBase_ArrayList_Object_HeapObject::get(
            properties.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_ArrayList_Object_HeapObject,
            i as u32,
        );
        i = i.wrapping_add(1);
        if IsSmi_Tagged_Object(bit) {
            let details =
                PropertyDetails::new_Tagged_Smi(Cast_Smi_Object_Tagged(bit, SourceLocation::CurrentIfDebug()));
            let attributes: PropertyAttributes = details.attributes();
            let kind: PropertyKind = details.kind();
            if kind == property_kind::kData {
                let prop_data = handle_Object(
                    TaggedArrayBase_ArrayList_Object_HeapObject::get(
                        properties.op_arrow().op_arrow().op_arrow()
                            as *const TaggedArrayBase_ArrayList_Object_HeapObject,
                        i as u32,
                    ),
                    isolate,
                );
                i = i.wrapping_add(1);
                if DefineDataProperty(
                    isolate,
                    DirectHandle_JSObject::new_JSObject(obj),
                    name,
                    DirectHandle_Object::new_Object(prop_data),
                    attributes,
                )
                .IsEmpty()
                {
                    return MaybeHandle_JSObject::new_NullMaybeType(kNullMaybe);
                }
            } else {
                let getter = direct_handle_Object(
                    TaggedArrayBase_ArrayList_Object_HeapObject::get(
                        properties.op_arrow().op_arrow().op_arrow()
                            as *const TaggedArrayBase_ArrayList_Object_HeapObject,
                        i as u32,
                    ),
                    isolate,
                );
                i = i.wrapping_add(1);
                let setter = direct_handle_Object(
                    TaggedArrayBase_ArrayList_Object_HeapObject::get(
                        properties.op_arrow().op_arrow().op_arrow()
                            as *const TaggedArrayBase_ArrayList_Object_HeapObject,
                        i as u32,
                    ),
                    isolate,
                );
                i = i.wrapping_add(1);
                if DefineAccessorProperty(
                    isolate,
                    DirectHandle_JSObject::new_JSObject(obj),
                    name,
                    getter,
                    setter,
                    attributes,
                )
                .IsEmpty()
                {
                    return MaybeHandle_JSObject::new_NullMaybeType(kNullMaybe);
                }
            }
        } else {
            // Intrinsic data property --- Get appropriate value from the current
            // context.
            let details = PropertyDetails::new_Tagged_Smi(Cast_Smi_Object_Tagged(
                TaggedArrayBase_ArrayList_Object_HeapObject::get(
                    properties.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_ArrayList_Object_HeapObject,
                    i as u32,
                ),
                SourceLocation::CurrentIfDebug(),
            ));
            i = i.wrapping_add(1);
            let attributes: PropertyAttributes = details.attributes();
            let intrinsic = Smi::ToInt(TaggedArrayBase_ArrayList_Object_HeapObject::get(
                properties.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_ArrayList_Object_HeapObject,
                i as u32,
            )) as Intrinsic;
            i = i.wrapping_add(1);
            let prop_data = handle_Object(GetIntrinsic(isolate, intrinsic), isolate);
            if DefineDataProperty(
                isolate,
                DirectHandle_JSObject::new_JSObject(obj),
                name,
                DirectHandle_Object::new_Object(prop_data),
                attributes,
            )
            .IsEmpty()
            {
                return MaybeHandle_JSObject::new_NullMaybeType(kNullMaybe);
            }
        }
        properties_count = properties_count.wrapping_add(1);
    }
    let _cmp = CmpEQImpl_i32_i32(
        properties_count,
        TemplateInfoWithProperties::number_of_properties(
            data.op_arrow().op_arrow().op_arrow() as *const TemplateInfoWithProperties
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"properties_count == data->number_of_properties()");
    MaybeHandle_JSObject::new_JSObject(obj)
}

pub unsafe fn IsSimpleInstantiation(
    isolate: *mut Isolate,
    info: Tagged_ObjectTemplateInfo,
    new_target: Tagged_JSReceiver,
) -> bool {
    if !IsJSFunction_Tagged_HeapObject(new_target.base) {
        return false;
    }
    let fun = Cast_JSFunction_JSReceiver_Tagged(new_target, SourceLocation::CurrentIfDebug());
    if !SharedFunctionInfo::IsApiFunction(JSFunction::shared(fun.op_arrow()).op_arrow()) {
        return false;
    }
    if SharedFunctionInfo::api_func_data(JSFunction::shared(fun.op_arrow()).op_arrow())
        .base
        .base
        .op_ne_1_usize(ObjectTemplateInfo::constructor(info.op_arrow()).base.base)
    {
        return false;
    }
    if ObjectTemplateInfo::immutable_proto(info.op_arrow()) {
        return false;
    }
    JSFunction::native_context(fun.op_arrow()).base.base.op_eq_1_usize(Isolate::raw_native_context(isolate).base.base)
}

pub unsafe fn InstantiateObject(
    isolate: *mut Isolate,
    info: DirectHandle_ObjectTemplateInfo,
    mut new_target: DirectHandle_JSReceiver,
    is_prototype: bool,
) -> MaybeHandle_JSObject {
    let mut constructor = DirectHandle_JSFunction::new();
    let mut should_cache = TemplateInfo::is_cacheable(&raw const (*info.op_arrow().op_arrow().op_arrow()).base.base);
    if !new_target.is_null() {
        if IsSimpleInstantiation(isolate, info.op_deref(), new_target.op_deref()) {
            constructor = Cast_JSFunction_d281(new_target, SourceLocation::CurrentIfDebug());
        } else {
            // Disable caching for subclass instantiation.
            should_cache = false;
        }
    }
    // Fast path.
    let mut result = Handle_JSObject::new();
    if should_cache {
        if TemplateInfo::ProbeInstantiationsCache_JSObject(
            isolate,
            DirectHandle_NativeContext::new_NativeContext(Isolate::native_context(isolate)),
            DirectHandle_TemplateInfo::new_ObjectTemplateInfo(info),
            template_info_caching_mode::kLimited,
        )
        .ToHandle_JSObject(&raw mut result)
        {
            return MaybeHandle_JSObject::new_JSObject(Factory::CopyJSObject(
                Isolate::factory(isolate),
                DirectHandle_JSObject::new_JSObject(result),
            ));
        }
    }
    if constructor.is_null() {
        let maybe_constructor_info = Tagged_Object::new_TaggedImpl_1_usize(
            ObjectTemplateInfo::constructor(info.op_arrow().op_arrow().op_arrow()).base.base,
        );
        if IsUndefined(maybe_constructor_info) {
            constructor = DirectHandle_JSFunction::new_JSFunction(Isolate::object_function(isolate));
        } else {
            // Enter a new scope.  Recursion could otherwise create a lot of handles.
            let mut scope = HandleScope::new(isolate);
            let _scope = rt::guard(&raw mut scope);
            let cons_templ = DirectHandle_FunctionTemplateInfo::new_Tagged_FunctionTemplateInfo(
                Cast_0593(maybe_constructor_info, SourceLocation::CurrentIfDebug()),
                isolate,
            );
            let mut tmp_constructor = DirectHandle_JSFunction::new();
            if !InstantiateFunction(isolate, cons_templ, MaybeDirectHandle_Name::new())
                .To_JSFunction(&raw mut tmp_constructor)
            {
                return MaybeHandle_JSObject::new_NullMaybeType(kNullMaybe);
            }
            constructor = HandleScope::CloseAndEscape_JSFunction_DirectHandle(&raw mut scope, tmp_constructor);
        }
        if new_target.is_null() {
            new_target = DirectHandle_JSReceiver::new_JSFunction_DirectHandle_JSFunction(constructor);
        }
    }
    let new_js_object_type: NewJSObjectType =
        if JSFunction::has_initial_map(constructor.op_arrow().op_arrow().op_arrow())
            && IsJSApiWrapperObjectMap(JSFunction::initial_map(constructor.op_arrow().op_arrow().op_arrow()))
        {
            new_js_object_type::kMaybeEmbedderFieldsAndApiWrapper
        } else {
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper
        };
    let mut object = Handle_JSObject::new();
    if !JSObject::New(constructor, new_target, DirectHandle_AllocationSite::new(), new_js_object_type)
        .To_JSObject(&raw mut object)
    {
        return MaybeHandle_JSObject::new_NullMaybeType(kNullMaybe);
    }
    if is_prototype {
        JSObject::OptimizeAsPrototype(DirectHandle_JSObject::new_JSObject(object), true);
    }
    if !ConfigureInstance_ObjectTemplateInfo(isolate, object, info).To_JSObject(&raw mut result) {
        return MaybeHandle_JSObject::new_NullMaybeType(kNullMaybe);
    }
    if ObjectTemplateInfo::immutable_proto(info.op_arrow().op_arrow().op_arrow()) {
        JSObject::SetImmutableProto(isolate, DirectHandle_JSObject::new_JSObject(object));
    }
    if !is_prototype {
        // Keep prototypes in slow-mode. Let them be lazily turned fast later on.
        // TODO(dcarney): is this necessary?
        JSObject::MigrateSlowToFast(
            DirectHandle_JSObject::new_JSObject(result),
            0,
            c"ApiNatives::InstantiateObject".as_ptr(),
        );
        // Don't cache prototypes.
        if should_cache {
            TemplateInfo::CacheTemplateInstantiation(
                isolate,
                DirectHandle_NativeContext::new_NativeContext(Isolate::native_context(isolate)),
                DirectHandle_TemplateInfo::new_ObjectTemplateInfo(info),
                template_info_caching_mode::kLimited,
                DirectHandle_Object::new_JSObject(result),
            );
            result = Factory::CopyJSObject(Isolate::factory(isolate), DirectHandle_JSObject::new_JSObject(result));
        }
    }
    MaybeHandle_JSObject::new_JSObject(result)
}

pub unsafe fn GetInstancePrototype(
    isolate: *mut Isolate,
    function_template: DirectHandle_Object,
) -> MaybeDirectHandle_Object {
    // Enter a new scope.  Recursion could otherwise create a lot of handles.
    let mut scope = HandleScope::new(isolate);
    let _scope = rt::guard(&raw mut scope);
    let mut parent_instance = DirectHandle_JSFunction::new();
    if !InstantiateFunction(
        isolate,
        Cast_fe82(function_template, SourceLocation::CurrentIfDebug()),
        MaybeDirectHandle_Name::new(),
    )
    .To_JSFunction(&raw mut parent_instance)
    {
        return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
    }
    let mut instance_prototype = Handle_Object::new();
    if !JSReceiver::GetProperty_DirectHandle_Name(
        isolate,
        DirectHandle_JSReceiver::new_JSFunction_DirectHandle_JSFunction(parent_instance),
        DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::prototype_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
    )
    .To_Object(&raw mut instance_prototype)
    {
        return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
    }
    MaybeDirectHandle_Object::new_Object(HandleScope::CloseAndEscape_Object_Handle(&raw mut scope, instance_prototype))
}

pub unsafe fn InstantiateFunction_DirectHandle_NativeContext(
    isolate: *mut Isolate,
    native_context: DirectHandle_NativeContext,
    info: DirectHandle_FunctionTemplateInfo,
    maybe_name: MaybeDirectHandle_Name,
) -> MaybeHandle_JSFunction {
    let should_cache = TemplateInfo::is_cacheable(&raw const (*info.op_arrow().op_arrow().op_arrow()).base.base);
    if should_cache {
        let mut result = Handle_JSObject::new();
        if TemplateInfo::ProbeInstantiationsCache_JSObject(
            isolate,
            native_context,
            DirectHandle_TemplateInfo::new_FunctionTemplateInfo(info),
            template_info_caching_mode::kUnlimited,
        )
        .ToHandle_JSObject(&raw mut result)
        {
            return MaybeHandle_JSFunction::new_JSFunction(Cast_JSFunction_JSObject_Handle(
                result,
                SourceLocation::CurrentIfDebug(),
            ));
        }
    }
    let mut prototype = DirectHandle_Object::new();
    if !FunctionTemplateInfo::remove_prototype(info.op_arrow().op_arrow().op_arrow()) {
        let prototype_templ = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(
                FunctionTemplateInfo::GetPrototypeTemplate(info.op_arrow().op_arrow().op_arrow()).base.base,
            ),
            isolate,
        );
        if IsUndefined(prototype_templ.op_deref()) {
            let protoype_provider_templ = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                Tagged_Object::new_TaggedImpl_1_usize(
                    FunctionTemplateInfo::GetPrototypeProviderTemplate(info.op_arrow().op_arrow().op_arrow()).base.base,
                ),
                isolate,
            );
            if IsUndefined(protoype_provider_templ.op_deref()) {
                prototype = DirectHandle_Object::new_JSObject(Factory::NewJSObject(
                    Isolate::factory(isolate),
                    direct_handle_JSFunction(
                        Context::object_function(native_context.op_arrow().op_arrow().op_arrow() as *const Context),
                        isolate,
                    ),
                    allocation_type::kYoung,
                    new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
                ));
            } else if !GetInstancePrototype(isolate, protoype_provider_templ).To_Object(&raw mut prototype) {
                return MaybeHandle_JSFunction::new_NullMaybeType(kNullMaybe);
            }
        } else if !InstantiateObject(
            isolate,
            Cast_8bd2(prototype_templ, SourceLocation::CurrentIfDebug()),
            DirectHandle_JSReceiver::new(),
            true,
        )
        .To_Object(&raw mut prototype)
        {
            return MaybeHandle_JSFunction::new_NullMaybeType(kNullMaybe);
        }
        let parent = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(
                FunctionTemplateInfo::GetParentTemplate(info.op_arrow().op_arrow().op_arrow()).base.base,
            ),
            isolate,
        );
        if !IsUndefined(parent.op_deref()) {
            let mut parent_prototype = DirectHandle_Object::new();
            if !GetInstancePrototype(isolate, parent).To_Object(&raw mut parent_prototype) {
                return MaybeHandle_JSFunction::new_NullMaybeType(kNullMaybe);
            }
            let mut checked_parent_prototype = DirectHandle_JSPrototype::new();
            rt::check!(
                TryCast_JSPrototype_Object_DirectHandle(parent_prototype, &raw mut checked_parent_prototype),
                V8_Fatal,
                c"TryCast(parent_prototype, &checked_parent_prototype)"
            );
            JSObject::ForceSetPrototype(
                isolate,
                Cast_JSObject_Object_DirectHandle(prototype, SourceLocation::CurrentIfDebug()),
                checked_parent_prototype,
            );
        }
    }
    let mut function_type: InstanceType = JS_SPECIAL_API_OBJECT_TYPE;
    if !FunctionTemplateInfo::needs_access_check(info.op_arrow().op_arrow().op_arrow())
        && IsUndefined_Tagged_HeapObject(
            FunctionTemplateInfo::GetNamedPropertyHandler(info.op_arrow().op_arrow().op_arrow()).base,
        )
        && IsUndefined_Tagged_HeapObject(
            FunctionTemplateInfo::GetIndexedPropertyHandler(info.op_arrow().op_arrow().op_arrow()).base,
        )
    {
        function_type = JS_API_OBJECT_TYPE;
    }
    let function = ApiNatives::CreateApiFunction(isolate, native_context, info, prototype, function_type, maybe_name);
    if should_cache {
        // Cache the function.
        TemplateInfo::CacheTemplateInstantiation(
            isolate,
            native_context,
            DirectHandle_TemplateInfo::new_FunctionTemplateInfo(info),
            template_info_caching_mode::kUnlimited,
            DirectHandle_Object::new_JSFunction(function),
        );
    }
    let mut result = MaybeDirectHandle_JSObject::new_JSObject_MaybeHandle_JSObject(
        ConfigureInstance_FunctionTemplateInfo(isolate, Handle_JSObject::new_JSFunction(function), info),
    );
    if result.is_null() {
        // Uncache on error.
        TemplateInfo::UncacheTemplateInstantiation(
            isolate,
            native_context,
            DirectHandle_TemplateInfo::new_FunctionTemplateInfo(info),
            template_info_caching_mode::kUnlimited,
        );
        return MaybeHandle_JSFunction::new();
    }
    FunctionTemplateInfo::set_published(info.op_arrow().op_arrow().op_arrow(), true);
    MaybeHandle_JSFunction::new_JSFunction(function)
}

pub unsafe fn AddPropertyToPropertyList(
    isolate: *mut Isolate,
    info: DirectHandle_TemplateInfoWithProperties,
    data: Vector_DirectHandle_Object,
) {
    let maybe_list = Tagged_Object::new_TaggedImpl_1_usize(
        TemplateInfoWithProperties::property_list(info.op_arrow().op_arrow().op_arrow()).base.base,
    );
    let mut list = DirectHandle_ArrayList::new();
    if IsUndefined(maybe_list) {
        list = ArrayList::New_Isolate(isolate, data.size() as u32, allocation_type::kOld);
    } else {
        list = direct_handle_ArrayList(
            Cast_ArrayList_Object_Tagged(maybe_list, SourceLocation::CurrentIfDebug()),
            isolate,
        );
    }
    TemplateInfoWithProperties::set_number_of_properties(
        info.op_arrow().op_arrow().op_arrow(),
        TemplateInfoWithProperties::number_of_properties(info.op_arrow().op_arrow().op_arrow()).wrapping_add(1),
    );
    for mut value in rt::values(data.begin(), data.end()) {
        if value.is_null() {
            value = DirectHandle_Object::new_Object(Cast_Object_Undefined_Handle(
                FactoryBase_Factory::undefined_value(Isolate::factory(isolate) as *mut FactoryBase_Factory),
                SourceLocation::CurrentIfDebug(),
            ));
        }
        list = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_ae33a(
            isolate,
            list,
            value,
            allocation_type::kYoung,
        );
    }
    TemplateInfoWithProperties::set_property_list(
        info.op_arrow().op_arrow().op_arrow(),
        Tagged_Union_ArrayList_Undefined::new_ArrayList(list.op_deref()),
        UPDATE_WRITE_BARRIER,
    );
}

impl ApiNatives {
    // static
    pub unsafe fn CreateAccessorFunctionTemplateInfo(
        i_isolate: *mut Isolate,
        callback: Option<unsafe fn(*const FunctionCallbackInfo_Value)>,
        length: i32,
        side_effect_type: SideEffectType,
    ) -> DirectHandle_FunctionTemplateInfo {
        // TODO(v8:5962): move FunctionTemplateNew() from api.cc here.
        let isolate = i_isolate as *mut crate::include::v8_isolate::Isolate;
        let func_template = FunctionTemplate::New(
            isolate,
            callback,
            Local_Data::new_Value(Local_Value::new()),
            Local_Signature::new(),
            length,
            constructor_behavior::kThrow,
            side_effect_type,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        Utils::OpenDirectHandle_FunctionTemplate_ptr(Local_FunctionTemplate::op_deref(&raw const func_template), false)
    }

    pub unsafe fn InstantiateFunction_DirectHandle_NativeContext(
        isolate: *mut Isolate,
        native_context: DirectHandle_NativeContext,
        data: DirectHandle_FunctionTemplateInfo,
        maybe_name: MaybeDirectHandle_Name,
    ) -> MaybeHandle_JSFunction {
        let mut invoke_scope = rt::room!(InvokeScope);
        InvokeScope::ctor(&raw mut invoke_scope, isolate);
        let _invoke_scope = rt::guard(&raw mut invoke_scope);
        InstantiateFunction_DirectHandle_NativeContext(isolate, native_context, data, maybe_name)
    }

    pub unsafe fn InstantiateFunction(
        isolate: *mut Isolate,
        data: DirectHandle_FunctionTemplateInfo,
        maybe_name: MaybeDirectHandle_Name,
    ) -> MaybeHandle_JSFunction {
        let mut invoke_scope = rt::room!(InvokeScope);
        InvokeScope::ctor(&raw mut invoke_scope, isolate);
        let _invoke_scope = rt::guard(&raw mut invoke_scope);
        InstantiateFunction(isolate, data, maybe_name)
    }

    pub unsafe fn InstantiateObject(
        isolate: *mut Isolate,
        data: DirectHandle_ObjectTemplateInfo,
        new_target: DirectHandle_JSReceiver,
    ) -> MaybeHandle_JSObject {
        let mut invoke_scope = rt::room!(InvokeScope);
        InvokeScope::ctor(&raw mut invoke_scope, isolate);
        let _invoke_scope = rt::guard(&raw mut invoke_scope);
        InstantiateObject(isolate, data, new_target, false)
    }

    pub unsafe fn InstantiateRemoteObject(data: DirectHandle_ObjectTemplateInfo) -> MaybeHandle_JSObject {
        let isolate = Isolate::Current();
        let mut invoke_scope = rt::room!(InvokeScope);
        InvokeScope::ctor(&raw mut invoke_scope, isolate);
        let _invoke_scope = rt::guard(&raw mut invoke_scope);
        let constructor = DirectHandle_FunctionTemplateInfo::new_Tagged_FunctionTemplateInfo(
            Cast_7bc5(
                ObjectTemplateInfo::constructor(data.op_arrow().op_arrow().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let object_map = DirectHandle_Map::new_Map(Factory::NewContextlessMap(
            Isolate::factory(isolate),
            JS_SPECIAL_API_OBJECT_TYPE,
            JSSpecialObject::kHeaderSize.wrapping_add(
                ObjectTemplateInfo::embedder_field_count(data.op_arrow().op_arrow().op_arrow())
                    .wrapping_mul(kEmbedderDataSlotSize),
            ),
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
            allocation_type::kMap,
        ));
        Map::SetConstructor(
            object_map.op_arrow().op_arrow().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(constructor.op_deref().base.base),
            UPDATE_WRITE_BARRIER,
        );
        Map::set_is_access_check_needed(object_map.op_arrow().op_arrow().op_arrow(), true);
        Map::set_may_have_interesting_properties(object_map.op_arrow().op_arrow().op_arrow(), true);
        let object = Factory::NewJSObjectFromMap(
            Isolate::factory(isolate),
            object_map,
            allocation_type::kYoung,
            MaybeDirectHandle_AllocationSite::new_AllocationSite(DirectHandle_AllocationSite::null()),
            new_js_object_type::kMaybeEmbedderFieldsAndApiWrapper,
        );
        JSObject::ForceSetPrototype(
            isolate,
            DirectHandle_JSObject::new_JSObject(object),
            DirectHandle_JSPrototype::new_Null(FactoryBase_Factory::null_value(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
        );
        MaybeHandle_JSObject::new_JSObject(object)
    }

    pub unsafe fn AddDataProperty_DirectHandle_Object(
        isolate: *mut Isolate,
        info: DirectHandle_TemplateInfoWithProperties,
        mut name: DirectHandle_Name,
        value: DirectHandle_Object,
        attributes: PropertyAttributes,
    ) {
        if IsString_Tagged_HeapObject(name.op_deref().base) {
            name = DirectHandle_Name::new_String__DirectHandle_String_(
                Factory::InternalizeString_String__DirectHandle_String_(
                    Isolate::factory(isolate),
                    Cast_String__Name_DirectHandle(name, SourceLocation::CurrentIfDebug()),
                ),
            );
        }
        let details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
            property_kind::kData,
            attributes,
            property_constness::kMutable,
            0,
        );
        let mut data: [DirectHandle_Object; 3] = [
            DirectHandle_Object::new_Name_DirectHandle_Name(name),
            DirectHandle_Object::new_Smi_DirectHandle_Smi(direct_handle_Smi(details.AsSmi(), isolate)),
            value,
        ];
        AddPropertyToPropertyList(
            isolate,
            info,
            base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_a369b(&raw mut data),
        );
    }

    pub unsafe fn AddDataProperty(
        isolate: *mut Isolate,
        info: DirectHandle_TemplateInfoWithProperties,
        mut name: DirectHandle_Name,
        intrinsic: Intrinsic,
        attributes: PropertyAttributes,
    ) {
        if IsString_Tagged_HeapObject(name.op_deref().base) {
            name = DirectHandle_Name::new_String__DirectHandle_String_(
                Factory::InternalizeString_String__DirectHandle_String_(
                    Isolate::factory(isolate),
                    Cast_String__Name_DirectHandle(name, SourceLocation::CurrentIfDebug()),
                ),
            );
        }
        let value = direct_handle_Smi(Smi::FromInt(intrinsic as i32), isolate);
        let intrinsic_marker = FactoryBase_Factory::true_value(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
            property_kind::kData,
            attributes,
            property_constness::kMutable,
            0,
        );
        let mut data: [DirectHandle_Object; 4] = [
            DirectHandle_Object::new_Name_DirectHandle_Name(name),
            DirectHandle_Object::new_True(intrinsic_marker),
            DirectHandle_Object::new_Smi_DirectHandle_Smi(direct_handle_Smi(details.AsSmi(), isolate)),
            DirectHandle_Object::new_Smi_DirectHandle_Smi(value),
        ];
        AddPropertyToPropertyList(
            isolate,
            info,
            base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_2ddb6(&raw mut data),
        );
    }

    pub unsafe fn AddAccessorProperty(
        isolate: *mut Isolate,
        info: DirectHandle_TemplateInfoWithProperties,
        mut name: DirectHandle_Name,
        getter: DirectHandle_FunctionTemplateInfo,
        setter: DirectHandle_FunctionTemplateInfo,
        attributes: PropertyAttributes,
    ) {
        if IsString_Tagged_HeapObject(name.op_deref().base) {
            name = DirectHandle_Name::new_String__DirectHandle_String_(
                Factory::InternalizeString_String__DirectHandle_String_(
                    Isolate::factory(isolate),
                    Cast_String__Name_DirectHandle(name, SourceLocation::CurrentIfDebug()),
                ),
            );
        }
        if !getter.is_null() {
            FunctionTemplateInfo::set_published(getter.op_arrow().op_arrow().op_arrow(), true);
        }
        if !setter.is_null() {
            FunctionTemplateInfo::set_published(setter.op_arrow().op_arrow().op_arrow(), true);
        }
        let details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
            property_kind::kAccessor,
            attributes,
            property_constness::kMutable,
            0,
        );
        let mut data: [DirectHandle_Object; 4] = [
            DirectHandle_Object::new_Name_DirectHandle_Name(name),
            DirectHandle_Object::new_Smi_DirectHandle_Smi(direct_handle_Smi(details.AsSmi(), isolate)),
            DirectHandle_Object::new_FunctionTemplateInfo(getter),
            DirectHandle_Object::new_FunctionTemplateInfo(setter),
        ];
        AddPropertyToPropertyList(
            isolate,
            info,
            base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_2ddb6(&raw mut data),
        );
    }

    pub unsafe fn AddNativeDataProperty(
        isolate: *mut Isolate,
        info: DirectHandle_TemplateInfoWithProperties,
        property: DirectHandle_AccessorInfo,
    ) {
        let maybe_list = Tagged_Object::new_TaggedImpl_1_usize(
            TemplateInfoWithProperties::property_accessors(info.op_arrow().op_arrow().op_arrow()).base.base,
        );
        let mut list = DirectHandle_ArrayList::new();
        if IsUndefined(maybe_list) {
            list = ArrayList::New_Isolate(isolate, 1, allocation_type::kOld);
        } else {
            list = direct_handle_ArrayList(
                Cast_ArrayList_Object_Tagged(maybe_list, SourceLocation::CurrentIfDebug()),
                isolate,
            );
        }
        list = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_ae33a(
            isolate,
            list,
            DirectHandle_Object::new_AccessorInfo_DirectHandle_AccessorInfo(property),
            allocation_type::kYoung,
        );
        TemplateInfoWithProperties::set_property_accessors(
            info.op_arrow().op_arrow().op_arrow(),
            Tagged_Union_ArrayList_Undefined::new_ArrayList(list.op_deref()),
            UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn CreateApiFunction(
        isolate: *mut Isolate,
        native_context: DirectHandle_NativeContext,
        obj: DirectHandle_FunctionTemplateInfo,
        mut prototype: DirectHandle_Object,
        type_: InstanceType,
        maybe_name: MaybeDirectHandle_Name,
    ) -> Handle_JSFunction {
        let shared = DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(
            FunctionTemplateInfo::GetOrCreateSharedFunctionInfo(isolate, obj, maybe_name),
        );
        let result: Handle_JSFunction = {
            let mut t_1 = rt::room!(Factory_JSFunctionBuilder);
            Factory_JSFunctionBuilder::ctor(
                &raw mut t_1,
                isolate,
                shared,
                DirectHandle_Context::new_NativeContext_DirectHandle_NativeContext(native_context),
            );
            Factory_JSFunctionBuilder::Build(&raw mut t_1)
        };
        if FunctionTemplateInfo::remove_prototype(obj.op_arrow().op_arrow().op_arrow()) {
            return result;
        }
        if FunctionTemplateInfo::read_only_prototype(obj.op_arrow().op_arrow().op_arrow()) {
            HeapObject::set_map(
                &raw mut (*result.op_arrow().op_arrow()).base.base.base.base,
                isolate,
                Isolate::function_with_readonly_prototype_map(isolate).op_deref(),
            );
        }
        if IsTheHole(prototype.op_deref()) {
            prototype = DirectHandle_Object::new_JSObject_DirectHandle_JSObject(Factory::NewFunctionPrototype(
                Isolate::factory(isolate),
                DirectHandle_JSFunction::new_JSFunction(result),
            ));
        } else if IsUndefined_Tagged_HeapObject(
            FunctionTemplateInfo::GetPrototypeProviderTemplate(obj.op_arrow().op_arrow().op_arrow()).base,
        ) {
            JSObject::AddProperty_DirectHandle_Name(
                isolate,
                Cast_JSObject_Object_DirectHandle(prototype, SourceLocation::CurrentIfDebug()),
                DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::constructor_string(Isolate::factory(
                    isolate,
                )
                    as *mut FactoryBase_Factory)),
                DirectHandle_Object::new_JSFunction(result),
                DONT_ENUM,
            );
        }
        let mut embedder_field_count: i32 = 0;
        let mut immutable_proto: bool = false;
        if !IsUndefined_Tagged_HeapObject(
            FunctionTemplateInfo::GetInstanceTemplate(obj.op_arrow().op_arrow().op_arrow()).base,
        ) {
            let GetInstanceTemplate = DirectHandle_ObjectTemplateInfo::new_Tagged_ObjectTemplateInfo(
                Cast_bb8f(
                    FunctionTemplateInfo::GetInstanceTemplate(obj.op_arrow().op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            embedder_field_count =
                ObjectTemplateInfo::embedder_field_count(GetInstanceTemplate.op_arrow().op_arrow().op_arrow());
            immutable_proto = ObjectTemplateInfo::immutable_proto(GetInstanceTemplate.op_arrow().op_arrow().op_arrow());
        }
        let instance_size: i32 = JSObject::GetHeaderSize_InstanceType(type_)
            .wrapping_add(kEmbedderDataSlotSize.wrapping_mul(embedder_field_count));
        let map = Cast_JSInterceptorMap_cc9f(
            Factory::NewContextfulMap_DirectHandle_NativeContext_ExtendedMapKind_Inst(
                Isolate::factory(isolate),
                native_context,
                extended_map_kind::kJSInterceptorMap,
                type_,
                instance_size,
                TERMINAL_FAST_ELEMENTS_KIND,
                0,
                allocation_type::kMap,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        JSInterceptorMap::init_flags_and_clear_extended_padding(map.op_arrow().op_arrow().op_arrow());
        // Complete initialization of map's interceptor fields and set interceptor
        // related bits.
        let mut maybe_interceptor = FunctionTemplateInfo::GetNamedPropertyHandler(obj.op_arrow().op_arrow().op_arrow());
        if !IsUndefined_Tagged_HeapObject(maybe_interceptor.base) {
            Map::set_has_named_interceptor(map.op_arrow().op_arrow().op_arrow() as *mut Map, true);
            Map::set_may_have_interesting_properties(map.op_arrow().op_arrow().op_arrow() as *mut Map, true);
            JSInterceptorMap::set_named_interceptor(
                map.op_arrow().op_arrow().op_arrow(),
                Cast_InterceptorInfo_b0f1(maybe_interceptor, SourceLocation::CurrentIfDebug()),
                UPDATE_WRITE_BARRIER,
            );
        } else {
            JSInterceptorMap::set_named_interceptor(
                map.op_arrow().op_arrow().op_arrow(),
                Tagged_InterceptorInfo::new_ReadOnly_InterceptorInfo(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).noop_named_interceptor_info(),
                ),
                UPDATE_WRITE_BARRIER,
            );
        }
        maybe_interceptor = FunctionTemplateInfo::GetIndexedPropertyHandler(obj.op_arrow().op_arrow().op_arrow());
        if !IsUndefined_Tagged_HeapObject(maybe_interceptor.base) {
            Map::set_has_indexed_interceptor(map.op_arrow().op_arrow().op_arrow() as *mut Map, true);
            let info = Cast_InterceptorInfo_b0f1(maybe_interceptor, SourceLocation::CurrentIfDebug());
            JSInterceptorMap::set_indexed_interceptor(map.op_arrow().op_arrow().op_arrow(), info, UPDATE_WRITE_BARRIER);
            if (*v8_flags.p()).fast_api_iterable_to_list.to_bool()
                && InterceptorInfo::has_indexed_iterable_to_list(info.op_arrow())
            {
                let is_valid: bool = !FunctionTemplateInfo::needs_access_check(obj.op_arrow().op_arrow().op_arrow())
                    && IsObjectTemplateInfo_Tagged_HeapObject(
                        FunctionTemplateInfo::GetPrototypeTemplate(obj.op_arrow().op_arrow().op_arrow()).base,
                    )
                    && IsArrayList(
                        TemplateInfoWithProperties::property_list(
                            Cast_bb8f(
                                FunctionTemplateInfo::GetPrototypeTemplate(obj.op_arrow().op_arrow().op_arrow()),
                                SourceLocation::CurrentIfDebug(),
                            )
                            .op_arrow() as *const TemplateInfoWithProperties,
                        )
                        .base,
                    );
                if is_valid {
                    JSInterceptorMap::set_supports_fast_iterable_to_list(map.op_arrow().op_arrow().op_arrow(), true);
                }
            }
        } else {
            JSInterceptorMap::set_indexed_interceptor(
                map.op_arrow().op_arrow().op_arrow(),
                Tagged_InterceptorInfo::new_ReadOnly_InterceptorInfo(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).noop_indexed_interceptor_info(),
                ),
                UPDATE_WRITE_BARRIER,
            );
        }
        // Initialize with invalidated cell, it'll be healed lazily upon the
        // first usage.
        JSInterceptorMap::set_fast_case_validity_cell(
            map.op_arrow().op_arrow().op_arrow(),
            Tagged_Cell::new_ReadOnly_Cell(ReadOnlyRoots::new_Isolate_ptr(isolate).invalid_prototype_validity_cell()),
            UPDATE_WRITE_BARRIER,
        );
        // Mark as undetectable if needed.
        if FunctionTemplateInfo::undetectable(obj.op_arrow().op_arrow().op_arrow()) {
            rt::check!(
                !IsUndefined_Tagged_HeapObject(
                    FunctionTemplateInfo::GetInstanceCallHandler(obj.op_arrow().op_arrow().op_arrow()).base
                ),
                V8_Fatal,
                c"!IsUndefined(obj->GetInstanceCallHandler())"
            );
            if Protectors::IsNoUndetectableObjectsIntact(isolate) {
                Protectors::InvalidateNoUndetectableObjects(isolate);
            }
            Map::set_is_undetectable(map.op_arrow().op_arrow().op_arrow() as *mut Map, true);
        }
        // Mark as needs_access_check if needed.
        if FunctionTemplateInfo::needs_access_check(obj.op_arrow().op_arrow().op_arrow()) {
            Map::set_is_access_check_needed(map.op_arrow().op_arrow().op_arrow() as *mut Map, true);
            Map::set_may_have_interesting_properties(map.op_arrow().op_arrow().op_arrow() as *mut Map, true);
        }
        // Mark instance as callable in the map.
        if !IsUndefined_Tagged_HeapObject(
            FunctionTemplateInfo::GetInstanceCallHandler(obj.op_arrow().op_arrow().op_arrow()).base,
        ) {
            Map::set_is_callable(map.op_arrow().op_arrow().op_arrow() as *mut Map, true);
            Map::set_is_constructor(
                map.op_arrow().op_arrow().op_arrow() as *mut Map,
                !FunctionTemplateInfo::undetectable(obj.op_arrow().op_arrow().op_arrow()),
            );
        }
        if immutable_proto {
            Map::set_is_immutable_proto(map.op_arrow().op_arrow().op_arrow() as *mut Map, true);
        }
        JSFunction::SetInitialMap(
            isolate,
            DirectHandle_JSFunction::new_JSFunction(result),
            DirectHandle_Map::new_JSInterceptorMap(map),
            DirectHandle_JSPrototype::new_JSObject_DirectHandle_JSObject(Cast_JSObject_Object_DirectHandle(
                prototype,
                SourceLocation::CurrentIfDebug(),
            )),
        );
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiNatives {
    pub _empty: u8,
}

impl ApiNatives {
    pub const kInitialFunctionCacheSize: i32 = 256;
}
