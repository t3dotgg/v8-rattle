// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/api/api-natives.cc, src/api/api-natives.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_data::Data;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::{kNullMaybe, v8_Just_T_148_b0ff5};
use crate::include::v8_object::SideEffectType;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::{
    FunctionTemplate, Intrinsic, Signature, constructor_behavior, kArrayProto_entries, kArrayProto_forEach,
    kArrayProto_keys, kArrayProto_values, kArrayPrototype, kAsyncIteratorPrototype, kErrorPrototype,
    kIteratorPrototype, kMapIteratorPrototype, kObjProto_valueOf, kSetIteratorPrototype,
};
use crate::include::v8_value::Value;
use crate::src::api::api::Utils;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::base::vector::{base_VectorOf_T_256_260ef, base_Vector_02473};
use crate::src::builtins::builtins::Builtins;
use crate::src::common::globals::{
    AllocationHint, NewJSObjectType, ShouldThrow, allocation_type, extended_map_kind, kEmbedderDataSlotSize,
    kThrowOnError, new_js_object_type, store_origin,
};
use crate::src::execution::isolate::{Isolate, SaveContext};
use crate::src::execution::protectors::Protectors;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle, DirectHandle_JSPrototype, Handle, HandleScope, direct_handle_Object, direct_handle_Smi,
    handle_Object, internal_direct_handle_T_Isolate_ptr_140_6c2a3,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::{Factory, Factory_JSFunctionBuilder};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::casting::{
    Cast_Smi_Object_Tagged, TryCast_JSPrototype_Object_DirectHandle, internal_Cast_T_SourceLocation_520_31341,
    internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d1ea1,
    internal_Cast_T_SourceLocation_520_d4b93, internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::cell::Cell;
use crate::src::objects::code::Code;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::elements_kind::TERMINAL_FAST_ELEMENTS_KIND;
use crate::src::objects::fixed_array::{
    ArrayList, FixedArray, TaggedArrayBase_ArrayList_Object_HeapObject, TaggedArrayBase_FixedArray_Object,
};
use crate::src::objects::heap_object::{
    HeapObject, IsArrayList, IsFunctionTemplateInfo, IsJSFunction_Tagged_HeapObject, IsObjectTemplateInfo,
    IsObjectTemplateInfo_Tagged_HeapObject, IsString_Tagged_HeapObject,
};
use crate::src::objects::instance_type::{InstanceType, IsJSApiWrapperObjectMap};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_interceptor_map::JSInterceptorMap;
use crate::src::objects::js_objects::{JSObject, JSReceiver, JSSpecialObject};
use crate::src::objects::lookup::{LookupIterator, PropertyKey};
use crate::src::objects::map::{ExtendedMap, Map};
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::objects::{Object, SPECIAL_TRANSITION, UPDATE_WRITE_BARRIER, enforce_define_semantics};
use crate::src::objects::oddball::{Null, True, Undefined};
use crate::src::objects::oddball_predicates::{IsTheHole, IsUndefined, IsUndefined_Tagged_HeapObject};
use crate::src::objects::property_details::{
    DONT_ENUM, PropertyAttributes, PropertyDetails, property_constness, property_kind,
};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::{
    Tagged_HeapObject, Tagged_Object, Tagged_Union_ArrayList_Undefined, internal_Tagged_c3d49,
};
use crate::src::objects::templates::{
    FunctionTemplateInfo, ObjectTemplateInfo, TemplateInfo, TemplateInfoWithProperties, template_info_caching_mode,
};
use crate::src::objects::union::{JSAny, internal_Union_e13b5};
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
    data: DirectHandle<FunctionTemplateInfo>,
    maybe_name: MaybeDirectHandle<Name>,
) -> MaybeHandle<JSFunction> {
    InstantiateFunction_DirectHandle_NativeContext(
        isolate,
        DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context(isolate)),
        data,
        maybe_name,
    )
}

pub unsafe fn Instantiate(
    isolate: *mut Isolate,
    data: DirectHandle<Object>,
    maybe_name: MaybeDirectHandle<Name>,
) -> MaybeDirectHandle<Object> {
    if IsFunctionTemplateInfo(data.internal_op_deref_const_1a7e3()) {
        MaybeDirectHandle::<Object>::internal_new_T_271_572d7::<JSFunction>(InstantiateFunction(
            isolate,
            internal_Cast_T_SourceLocation_520_cef79::<Object, FunctionTemplateInfo>(
                data,
                SourceLocation::CurrentIfDebug(),
            ),
            maybe_name,
        ))
    } else if IsObjectTemplateInfo(data.internal_op_deref_const_1a7e3()) {
        MaybeDirectHandle::<Object>::internal_new_T_271_572d7::<JSObject>(InstantiateObject(
            isolate,
            internal_Cast_T_SourceLocation_520_cef79::<Object, ObjectTemplateInfo>(
                data,
                SourceLocation::CurrentIfDebug(),
            ),
            DirectHandle::<JSReceiver>::new(),
            false,
        ))
    } else {
        MaybeDirectHandle::<Object>::new_T_259::<Object>(data)
    }
}

pub unsafe fn DefineAccessorProperty(
    isolate: *mut Isolate,
    object: DirectHandle<JSObject>,
    name: DirectHandle<Name>,
    mut getter: DirectHandle<Object>,
    mut setter: DirectHandle<Object>,
    attributes: PropertyAttributes,
) -> MaybeDirectHandle<Object> {
    if IsFunctionTemplateInfo(getter.internal_op_deref_const_1a7e3())
        && FunctionTemplateInfo::BreakAtEntry(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<FunctionTemplateInfo>(
                getter.internal_op_deref_const_1a7e3(),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            isolate,
        )
    {
        if !InstantiateFunction(
            isolate,
            internal_Cast_T_SourceLocation_520_cef79::<Object, FunctionTemplateInfo>(
                getter,
                SourceLocation::CurrentIfDebug(),
            ),
            MaybeDirectHandle::<Name>::new(),
        )
        .internal_To_T_const_85_94851::<Object>(&raw mut getter)
        {
            return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        let trampoline = DirectHandle::<Code>::internal_new_T_674_f08ef(Builtins::code_handle(
            Isolate::builtins(isolate),
            builtin::DebugBreakTrampoline,
        ));
        JSFunction::UpdateCode(
            internal_Cast_T_SourceLocation_520_cef79::<Object, JSFunction>(getter, SourceLocation::CurrentIfDebug())
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow(),
            isolate,
            trampoline.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
    }
    if IsFunctionTemplateInfo(setter.internal_op_deref_const_1a7e3())
        && FunctionTemplateInfo::BreakAtEntry(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<FunctionTemplateInfo>(
                setter.internal_op_deref_const_1a7e3(),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            isolate,
        )
    {
        if !InstantiateFunction(
            isolate,
            internal_Cast_T_SourceLocation_520_cef79::<Object, FunctionTemplateInfo>(
                setter,
                SourceLocation::CurrentIfDebug(),
            ),
            MaybeDirectHandle::<Name>::new(),
        )
        .internal_To_T_const_85_94851::<Object>(&raw mut setter)
        {
            return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        let trampoline = DirectHandle::<Code>::internal_new_T_674_f08ef(Builtins::code_handle(
            Isolate::builtins(isolate),
            builtin::DebugBreakTrampoline,
        ));
        JSFunction::UpdateCode(
            internal_Cast_T_SourceLocation_520_cef79::<Object, JSFunction>(setter, SourceLocation::CurrentIfDebug())
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow(),
            isolate,
            trampoline.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
    }
    if JSObject::DefineOwnAccessorIgnoreAttributes_DirectHandle_JSObject(object, name, getter, setter, attributes)
        .IsEmpty()
    {
        return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
    }
    MaybeDirectHandle::<Object>::new_T_259::<JSObject>(object)
}

pub unsafe fn DefineDataProperty(
    isolate: *mut Isolate,
    object: DirectHandle<JSObject>,
    name: DirectHandle<Name>,
    prop_data: DirectHandle<Object>,
    attributes: PropertyAttributes,
) -> MaybeDirectHandle<Object> {
    let mut value = DirectHandle::<Object>::new();
    if !Instantiate(isolate, prop_data, MaybeDirectHandle::<Name>::new_T_259::<Name>(name))
        .internal_To_T_const_289_0bbc7(&raw mut value)
    {
        return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
    }
    rt::local!(key, PropertyKey);
    PropertyKey::ctor_DirectHandle(key, isolate, name);
    rt::local!(it, LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
        it,
        isolate,
        DirectHandle::<JSAny>::new_T_669::<JSObject>(object),
        *key,
        LookupIterator::OWN_SKIP_INTERCEPTOR,
    );
    if Object::AddDataProperty(
        it,
        value,
        attributes,
        v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError),
        store_origin::kNamed,
        enforce_define_semantics::kSet,
    )
    .v8_IsEmpty_const_ccf13()
    {
        return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
    }
    MaybeDirectHandle::<Object>::new_T_259::<Object>(value)
}

pub unsafe fn DisableAccessChecks(isolate: *mut Isolate, object: DirectHandle<JSObject>) {
    let old_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
        HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
        isolate,
    );
    // Copy map so it won't interfere constructor's initial map.
    let new_map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Copy_(
        isolate,
        old_map,
        c"DisableAccessChecks".as_ptr(),
        SPECIAL_TRANSITION,
    ));
    Map::set_is_access_check_needed(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), false);
    JSObject::MigrateToMap(isolate, object, new_map, 0);
}

pub unsafe fn EnableAccessChecks(isolate: *mut Isolate, object: DirectHandle<JSObject>) {
    let old_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
        HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
        isolate,
    );
    // Copy map so it won't interfere constructor's initial map.
    let new_map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Copy_(
        isolate,
        old_map,
        c"EnableAccessChecks".as_ptr(),
        SPECIAL_TRANSITION,
    ));
    Map::set_is_access_check_needed(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), true);
    Map::set_may_have_interesting_properties(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), true);
    JSObject::MigrateToMap(isolate, object, new_map, 0);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckDisableScope {
    pub isolate_: *mut Isolate,
    pub disabled_: bool,
    pub obj_: DirectHandle<JSObject>,
}

impl rt::Destroy for AccessCheckDisableScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut AccessCheckDisableScope) { AccessCheckDisableScope::dtor(this) }
}

impl AccessCheckDisableScope {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, obj: DirectHandle<JSObject>) -> Self {
        let this = Self {
            isolate_: isolate,
            disabled_: Map::is_access_check_needed(
                HeapObject::map(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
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
    let native_context =
        DirectHandle::<Context>::internal_new_T_674_84c5b::<NativeContext>(Isolate::native_context(isolate));
    match intrinsic {
        kArrayProto_entries => {
            return Tagged_Object::new_TaggedImpl_1_usize(
                Context::array_entries_iterator(native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                    .base
                    .base,
            );
        }
        kArrayProto_forEach => {
            return Tagged_Object::new_TaggedImpl_1_usize(
                Context::array_for_each_iterator(native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                    .base
                    .base,
            );
        }
        kArrayProto_keys => {
            return Tagged_Object::new_TaggedImpl_1_usize(
                Context::array_keys_iterator(native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                    .base
                    .base,
            );
        }
        kArrayProto_values => {
            return Tagged_Object::new_TaggedImpl_1_usize(
                Context::array_values_iterator(native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                    .base
                    .base,
            );
        }
        kArrayPrototype => {
            return Tagged_Object::new_TaggedImpl_1_usize(
                Context::initial_array_prototype(native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                    .base
                    .base,
            );
        }
        kAsyncIteratorPrototype => {
            return Tagged_Object::new_TaggedImpl_1_usize(
                Context::initial_async_iterator_prototype(
                    native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )
                .base
                .base,
            );
        }
        kErrorPrototype => {
            return Tagged_Object::new_TaggedImpl_1_usize(
                Context::initial_error_prototype(native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                    .base
                    .base,
            );
        }
        kIteratorPrototype => {
            return Tagged_Object::new_TaggedImpl_1_usize(
                Context::initial_iterator_prototype(
                    native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )
                .base
                .base,
            );
        }
        kMapIteratorPrototype => {
            return Tagged_Object::new_TaggedImpl_1_usize(
                Context::initial_map_iterator_prototype(
                    native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )
                .base
                .base,
            );
        }
        kObjProto_valueOf => {
            return Tagged_Object::new_TaggedImpl_1_usize(
                Context::object_value_of_function(native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                    .base
                    .base,
            );
        }
        kSetIteratorPrototype => {
            return Tagged_Object::new_TaggedImpl_1_usize(
                Context::initial_set_iterator_prototype(
                    native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )
                .base
                .base,
            );
        }
        _ => {}
    }
    Tagged_Object::new()
}

pub unsafe fn ConfigureInstance_FunctionTemplateInfo(
    isolate: *mut Isolate,
    obj: Handle<JSObject>,
    data: DirectHandle<FunctionTemplateInfo>,
) -> MaybeHandle<JSObject> {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Disable access checks while instantiating the object.
    let _access_check_scope =
        rt::scoped(AccessCheckDisableScope::new(isolate, DirectHandle::<JSObject>::internal_new_T_674_f08ef(obj)));
    // Walk the inheritance chain and copy all accessors to current object.
    let mut max_number_of_properties: i32 = 0;
    let mut info = data.internal_op_deref_const_6bcd5();
    while !info.base.is_null() {
        let props = Tagged_Object::new_TaggedImpl_1_usize(
            TemplateInfoWithProperties::property_accessors(info.op_arrow() as *const TemplateInfoWithProperties)
                .base
                .base,
        );
        if !IsUndefined(props) {
            max_number_of_properties = max_number_of_properties.wrapping_add(ArrayList::length(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<ArrayList>(
                    props,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            ));
        }
        info = FunctionTemplateInfo::GetParent(info.op_arrow(), isolate);
    }
    if max_number_of_properties > 0 {
        let mut valid_descriptors: i32 = 0;
        // Use a temporary FixedArray to accumulate unique accessors.
        let array = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                max_number_of_properties as u32,
                allocation_type::kYoung,
                AllocationHint::new(),
            ),
        );
        // TODO(leszeks): Avoid creating unnecessary handles for cases where we
        // don't need to append anything.
        let mut temp = DirectHandle::<FunctionTemplateInfo>::internal_new_T_Isolate_ptr_439a9(
            data.internal_op_deref_const_6bcd5(),
            isolate,
        );
        while !temp.internal_op_deref_const_6bcd5().base.is_null() {
            // Accumulate accessors.
            let maybe_properties = Tagged_Object::new_TaggedImpl_1_usize(
                TemplateInfoWithProperties::property_accessors(
                    temp.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TemplateInfoWithProperties,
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
            temp = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<FunctionTemplateInfo>(
                FunctionTemplateInfo::GetParent(temp.op_arrow().internal_op_arrow_const_e867b().op_arrow(), isolate),
                isolate,
            );
        }
        // Install accumulated accessors.
        for i in 0..valid_descriptors {
            let accessor = DirectHandle::<AccessorInfo>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<AccessorInfo>(
                    TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                        array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_FixedArray_Object,
                        i as u32,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            let name = DirectHandle::<Name>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_T_SourceLocation_520_d1ea1::<Name, Name>(
                    AccessorInfo::name(accessor.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            JSObject::SetAccessor(
                DirectHandle::<JSObject>::internal_new_T_674_f08ef(obj),
                name,
                accessor,
                AccessorInfo::initial_property_attributes(
                    accessor.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ),
            )
            .Assert();
        }
    }
    let maybe_property_list = Tagged_Object::new_TaggedImpl_1_usize(
        TemplateInfoWithProperties::property_list(
            data.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TemplateInfoWithProperties
        )
        .base
        .base,
    );
    if IsUndefined(maybe_property_list) {
        return MaybeHandle::<JSObject>::new_T_39::<JSObject>(obj);
    }
    let properties = DirectHandle::<ArrayList>::internal_new_T_Isolate_ptr_439a9(
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<ArrayList>(
            maybe_property_list,
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    // The properties list consists of tuples describing each property:
    //  - <name, property details, property value> (data property),
    //  - <name, property details, getter, setter> (accessor property),
    //  - <name, intrinsic marker, property details, property value>
    //    (intrinsic data property).
    // See ApiNatives::AddDataProperty()/AddAccessorProperty() for details.
    let properties_length = ArrayList::length(properties.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    if properties_length == 0 {
        return MaybeHandle::<JSObject>::new_T_39::<JSObject>(obj);
    }
    let mut properties_count: i32 = 0;
    let mut i: i32 = 0;
    while i < properties_length {
        let name = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Name>(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<Name>(
                TaggedArrayBase_ArrayList_Object_HeapObject::internal_get_u32_const_0ad11(
                    properties.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase_ArrayList_Object_HeapObject,
                    i as u32,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        i = i.wrapping_add(1);
        let bit = TaggedArrayBase_ArrayList_Object_HeapObject::internal_get_u32_const_0ad11(
            properties.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *const TaggedArrayBase_ArrayList_Object_HeapObject,
            i as u32,
        );
        i = i.wrapping_add(1);
        if IsSmi_Tagged_Object(bit) {
            let details =
                PropertyDetails::new_Tagged_Smi(Cast_Smi_Object_Tagged(bit, SourceLocation::CurrentIfDebug()));
            let attributes = details.attributes();
            let kind = details.kind();
            if kind == property_kind::kData {
                let prop_data = handle_Object(
                    TaggedArrayBase_ArrayList_Object_HeapObject::internal_get_u32_const_0ad11(
                        properties.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_ArrayList_Object_HeapObject,
                        i as u32,
                    ),
                    isolate,
                );
                i = i.wrapping_add(1);
                if DefineDataProperty(
                    isolate,
                    DirectHandle::<JSObject>::internal_new_T_674_f08ef(obj),
                    name,
                    DirectHandle::<Object>::internal_new_T_674_f08ef(prop_data),
                    attributes,
                )
                .IsEmpty()
                {
                    return MaybeHandle::<JSObject>::new_NullMaybeType(kNullMaybe);
                }
            } else {
                let getter = direct_handle_Object(
                    TaggedArrayBase_ArrayList_Object_HeapObject::internal_get_u32_const_0ad11(
                        properties.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_ArrayList_Object_HeapObject,
                        i as u32,
                    ),
                    isolate,
                );
                i = i.wrapping_add(1);
                let setter = direct_handle_Object(
                    TaggedArrayBase_ArrayList_Object_HeapObject::internal_get_u32_const_0ad11(
                        properties.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_ArrayList_Object_HeapObject,
                        i as u32,
                    ),
                    isolate,
                );
                i = i.wrapping_add(1);
                if DefineAccessorProperty(
                    isolate,
                    DirectHandle::<JSObject>::internal_new_T_674_f08ef(obj),
                    name,
                    getter,
                    setter,
                    attributes,
                )
                .IsEmpty()
                {
                    return MaybeHandle::<JSObject>::new_NullMaybeType(kNullMaybe);
                }
            }
        } else {
            // Intrinsic data property --- Get appropriate value from the current
            // context.
            let details = PropertyDetails::new_Tagged_Smi(Cast_Smi_Object_Tagged(
                TaggedArrayBase_ArrayList_Object_HeapObject::internal_get_u32_const_0ad11(
                    properties.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase_ArrayList_Object_HeapObject,
                    i as u32,
                ),
                SourceLocation::CurrentIfDebug(),
            ));
            i = i.wrapping_add(1);
            let attributes = details.attributes();
            let intrinsic = Smi::ToInt(TaggedArrayBase_ArrayList_Object_HeapObject::internal_get_u32_const_0ad11(
                properties.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const TaggedArrayBase_ArrayList_Object_HeapObject,
                i as u32,
            )) as Intrinsic;
            i = i.wrapping_add(1);
            let prop_data = handle_Object(GetIntrinsic(isolate, intrinsic), isolate);
            if DefineDataProperty(
                isolate,
                DirectHandle::<JSObject>::internal_new_T_674_f08ef(obj),
                name,
                DirectHandle::<Object>::internal_new_T_674_f08ef(prop_data),
                attributes,
            )
            .IsEmpty()
            {
                return MaybeHandle::<JSObject>::new_NullMaybeType(kNullMaybe);
            }
        }
        properties_count = properties_count.wrapping_add(1);
    }
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        properties_count,
        TemplateInfoWithProperties::number_of_properties(
            data.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TemplateInfoWithProperties
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"properties_count == data->number_of_properties()");
    MaybeHandle::<JSObject>::new_T_39::<JSObject>(obj)
}

pub unsafe fn ConfigureInstance_ObjectTemplateInfo(
    isolate: *mut Isolate,
    obj: Handle<JSObject>,
    data: DirectHandle<ObjectTemplateInfo>,
) -> MaybeHandle<JSObject> {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Disable access checks while instantiating the object.
    let _access_check_scope =
        rt::scoped(AccessCheckDisableScope::new(isolate, DirectHandle::<JSObject>::internal_new_T_674_f08ef(obj)));
    // Walk the inheritance chain and copy all accessors to current object.
    let mut max_number_of_properties: i32 = 0;
    let mut info = data.internal_op_deref_const_6bcd5();
    while !info.base.is_null() {
        let props = Tagged_Object::new_TaggedImpl_1_usize(
            TemplateInfoWithProperties::property_accessors(info.op_arrow() as *const TemplateInfoWithProperties)
                .base
                .base,
        );
        if !IsUndefined(props) {
            max_number_of_properties = max_number_of_properties.wrapping_add(ArrayList::length(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<ArrayList>(
                    props,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            ));
        }
        info = ObjectTemplateInfo::GetParent(info.op_arrow(), isolate);
    }
    if max_number_of_properties > 0 {
        let mut valid_descriptors: i32 = 0;
        // Use a temporary FixedArray to accumulate unique accessors.
        let array = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                max_number_of_properties as u32,
                allocation_type::kYoung,
                AllocationHint::new(),
            ),
        );
        // TODO(leszeks): Avoid creating unnecessary handles for cases where we
        // don't need to append anything.
        let mut temp = DirectHandle::<ObjectTemplateInfo>::internal_new_T_Isolate_ptr_439a9(
            data.internal_op_deref_const_6bcd5(),
            isolate,
        );
        while !temp.internal_op_deref_const_6bcd5().base.is_null() {
            // Accumulate accessors.
            let maybe_properties = Tagged_Object::new_TaggedImpl_1_usize(
                TemplateInfoWithProperties::property_accessors(
                    temp.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TemplateInfoWithProperties,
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
            temp = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<ObjectTemplateInfo>(
                ObjectTemplateInfo::GetParent(temp.op_arrow().internal_op_arrow_const_e867b().op_arrow(), isolate),
                isolate,
            );
        }
        // Install accumulated accessors.
        for i in 0..valid_descriptors {
            let accessor = DirectHandle::<AccessorInfo>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<AccessorInfo>(
                    TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                        array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_FixedArray_Object,
                        i as u32,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            let name = DirectHandle::<Name>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_T_SourceLocation_520_d1ea1::<Name, Name>(
                    AccessorInfo::name(accessor.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            JSObject::SetAccessor(
                DirectHandle::<JSObject>::internal_new_T_674_f08ef(obj),
                name,
                accessor,
                AccessorInfo::initial_property_attributes(
                    accessor.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ),
            )
            .Assert();
        }
    }
    let maybe_property_list = Tagged_Object::new_TaggedImpl_1_usize(
        TemplateInfoWithProperties::property_list(
            data.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TemplateInfoWithProperties
        )
        .base
        .base,
    );
    if IsUndefined(maybe_property_list) {
        return MaybeHandle::<JSObject>::new_T_39::<JSObject>(obj);
    }
    let properties = DirectHandle::<ArrayList>::internal_new_T_Isolate_ptr_439a9(
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<ArrayList>(
            maybe_property_list,
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    // The properties list consists of tuples describing each property:
    //  - <name, property details, property value> (data property),
    //  - <name, property details, getter, setter> (accessor property),
    //  - <name, intrinsic marker, property details, property value>
    //    (intrinsic data property).
    // See ApiNatives::AddDataProperty()/AddAccessorProperty() for details.
    let properties_length = ArrayList::length(properties.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    if properties_length == 0 {
        return MaybeHandle::<JSObject>::new_T_39::<JSObject>(obj);
    }
    let mut properties_count: i32 = 0;
    let mut i: i32 = 0;
    while i < properties_length {
        let name = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Name>(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<Name>(
                TaggedArrayBase_ArrayList_Object_HeapObject::internal_get_u32_const_0ad11(
                    properties.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase_ArrayList_Object_HeapObject,
                    i as u32,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        i = i.wrapping_add(1);
        let bit = TaggedArrayBase_ArrayList_Object_HeapObject::internal_get_u32_const_0ad11(
            properties.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *const TaggedArrayBase_ArrayList_Object_HeapObject,
            i as u32,
        );
        i = i.wrapping_add(1);
        if IsSmi_Tagged_Object(bit) {
            let details =
                PropertyDetails::new_Tagged_Smi(Cast_Smi_Object_Tagged(bit, SourceLocation::CurrentIfDebug()));
            let attributes = details.attributes();
            let kind = details.kind();
            if kind == property_kind::kData {
                let prop_data = handle_Object(
                    TaggedArrayBase_ArrayList_Object_HeapObject::internal_get_u32_const_0ad11(
                        properties.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_ArrayList_Object_HeapObject,
                        i as u32,
                    ),
                    isolate,
                );
                i = i.wrapping_add(1);
                if DefineDataProperty(
                    isolate,
                    DirectHandle::<JSObject>::internal_new_T_674_f08ef(obj),
                    name,
                    DirectHandle::<Object>::internal_new_T_674_f08ef(prop_data),
                    attributes,
                )
                .IsEmpty()
                {
                    return MaybeHandle::<JSObject>::new_NullMaybeType(kNullMaybe);
                }
            } else {
                let getter = direct_handle_Object(
                    TaggedArrayBase_ArrayList_Object_HeapObject::internal_get_u32_const_0ad11(
                        properties.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_ArrayList_Object_HeapObject,
                        i as u32,
                    ),
                    isolate,
                );
                i = i.wrapping_add(1);
                let setter = direct_handle_Object(
                    TaggedArrayBase_ArrayList_Object_HeapObject::internal_get_u32_const_0ad11(
                        properties.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_ArrayList_Object_HeapObject,
                        i as u32,
                    ),
                    isolate,
                );
                i = i.wrapping_add(1);
                if DefineAccessorProperty(
                    isolate,
                    DirectHandle::<JSObject>::internal_new_T_674_f08ef(obj),
                    name,
                    getter,
                    setter,
                    attributes,
                )
                .IsEmpty()
                {
                    return MaybeHandle::<JSObject>::new_NullMaybeType(kNullMaybe);
                }
            }
        } else {
            // Intrinsic data property --- Get appropriate value from the current
            // context.
            let details = PropertyDetails::new_Tagged_Smi(Cast_Smi_Object_Tagged(
                TaggedArrayBase_ArrayList_Object_HeapObject::internal_get_u32_const_0ad11(
                    properties.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase_ArrayList_Object_HeapObject,
                    i as u32,
                ),
                SourceLocation::CurrentIfDebug(),
            ));
            i = i.wrapping_add(1);
            let attributes = details.attributes();
            let intrinsic = Smi::ToInt(TaggedArrayBase_ArrayList_Object_HeapObject::internal_get_u32_const_0ad11(
                properties.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const TaggedArrayBase_ArrayList_Object_HeapObject,
                i as u32,
            )) as Intrinsic;
            i = i.wrapping_add(1);
            let prop_data = handle_Object(GetIntrinsic(isolate, intrinsic), isolate);
            if DefineDataProperty(
                isolate,
                DirectHandle::<JSObject>::internal_new_T_674_f08ef(obj),
                name,
                DirectHandle::<Object>::internal_new_T_674_f08ef(prop_data),
                attributes,
            )
            .IsEmpty()
            {
                return MaybeHandle::<JSObject>::new_NullMaybeType(kNullMaybe);
            }
        }
        properties_count = properties_count.wrapping_add(1);
    }
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        properties_count,
        TemplateInfoWithProperties::number_of_properties(
            data.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TemplateInfoWithProperties
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"properties_count == data->number_of_properties()");
    MaybeHandle::<JSObject>::new_T_39::<JSObject>(obj)
}

pub unsafe fn IsSimpleInstantiation(
    isolate: *mut Isolate,
    info: internal_Tagged_c3d49<ObjectTemplateInfo, Tagged_HeapObject>,
    new_target: internal_Tagged_c3d49<JSReceiver, Tagged_HeapObject>,
) -> bool {
    if !IsJSFunction_Tagged_HeapObject(new_target.base) {
        return false;
    }
    let fun = internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSFunction>(
        new_target,
        SourceLocation::CurrentIfDebug(),
    );
    if !SharedFunctionInfo::IsApiFunction(JSFunction::shared(fun.op_arrow()).op_arrow()) {
        return false;
    }
    if SharedFunctionInfo::api_func_data(JSFunction::shared(fun.op_arrow()).op_arrow())
        .base
        .base
        .op_ne::<1>(ObjectTemplateInfo::constructor(info.op_arrow()).base.base)
    {
        return false;
    }
    if ObjectTemplateInfo::immutable_proto(info.op_arrow()) {
        return false;
    }
    JSFunction::native_context(fun.op_arrow()).base.base.op_eq::<1>(Isolate::raw_native_context(isolate).base.base)
}

pub unsafe fn InstantiateObject(
    isolate: *mut Isolate,
    info: DirectHandle<ObjectTemplateInfo>,
    mut new_target: DirectHandle<JSReceiver>,
    is_prototype: bool,
) -> MaybeHandle<JSObject> {
    let mut constructor = DirectHandle::<JSFunction>::new();
    let mut should_cache =
        TemplateInfo::is_cacheable(info.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TemplateInfo);
    if !new_target.is_null() {
        if IsSimpleInstantiation(
            isolate,
            info.internal_op_deref_const_6bcd5(),
            new_target.internal_op_deref_const_6bcd5(),
        ) {
            constructor = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSFunction>(
                new_target,
                SourceLocation::CurrentIfDebug(),
            );
        } else {
            // Disable caching for subclass instantiation.
            should_cache = false;
        }
    }
    // Fast path.
    let mut result = Handle::<JSObject>::new();
    if should_cache {
        if TemplateInfo::ProbeInstantiationsCache_93::<JSObject>(
            isolate,
            DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context(isolate)),
            DirectHandle::<TemplateInfo>::new_T_669::<ObjectTemplateInfo>(info),
            template_info_caching_mode::kLimited,
        )
        .internal_ToHandle_T_const_64_1503d(&raw mut result)
        {
            return MaybeHandle::<JSObject>::new_T_39::<JSObject>(Factory::CopyJSObject(
                Isolate::factory(isolate),
                DirectHandle::<JSObject>::internal_new_T_674_f08ef(result),
            ));
        }
    }
    if constructor.is_null() {
        let maybe_constructor_info = Tagged_Object::new_TaggedImpl_1_usize(
            ObjectTemplateInfo::constructor(info.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base.base,
        );
        if IsUndefined(maybe_constructor_info) {
            constructor = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(isolate));
        } else {
            // Enter a new scope.  Recursion could otherwise create a lot of handles.
            let mut scope = HandleScope::new(isolate);
            let _scope = rt::guard(&raw mut scope);
            let cons_templ = DirectHandle::<FunctionTemplateInfo>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<FunctionTemplateInfo>(
                    maybe_constructor_info,
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            let mut tmp_constructor = DirectHandle::<JSFunction>::new();
            if !InstantiateFunction(isolate, cons_templ, MaybeDirectHandle::<Name>::new())
                .internal_To_T_const_85_50569(&raw mut tmp_constructor)
            {
                return MaybeHandle::<JSObject>::new_NullMaybeType(kNullMaybe);
            }
            constructor =
                HandleScope::internal_CloseAndEscape_T_254_693d5::<JSFunction>(&raw mut scope, tmp_constructor);
        }
        if new_target.is_null() {
            new_target = DirectHandle::<JSReceiver>::new_T_669::<JSFunction>(constructor);
        }
    }
    let new_js_object_type: NewJSObjectType =
        if JSFunction::has_initial_map(constructor.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            && IsJSApiWrapperObjectMap(JSFunction::initial_map(
                constructor.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ))
        {
            new_js_object_type::kMaybeEmbedderFieldsAndApiWrapper
        } else {
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper
        };
    let mut object = Handle::<JSObject>::new();
    if !JSObject::New(constructor, new_target, DirectHandle::<AllocationSite>::new(), new_js_object_type)
        .internal_To_T_const_80_722a3(&raw mut object)
    {
        return MaybeHandle::<JSObject>::new_NullMaybeType(kNullMaybe);
    }
    if is_prototype {
        JSObject::OptimizeAsPrototype(DirectHandle::<JSObject>::internal_new_T_674_f08ef(object), true);
    }
    if !ConfigureInstance_ObjectTemplateInfo(isolate, object, info).internal_To_T_const_80_722a3(&raw mut result) {
        return MaybeHandle::<JSObject>::new_NullMaybeType(kNullMaybe);
    }
    if ObjectTemplateInfo::immutable_proto(info.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
        JSObject::SetImmutableProto(isolate, DirectHandle::<JSObject>::internal_new_T_674_f08ef(object));
    }
    if !is_prototype {
        // Keep prototypes in slow-mode. Let them be lazily turned fast later on.
        // TODO(dcarney): is this necessary?
        JSObject::MigrateSlowToFast(
            DirectHandle::<JSObject>::internal_new_T_674_f08ef(result),
            0,
            c"ApiNatives::InstantiateObject".as_ptr(),
        );
        // Don't cache prototypes.
        if should_cache {
            TemplateInfo::CacheTemplateInstantiation(
                isolate,
                DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context(isolate)),
                DirectHandle::<TemplateInfo>::new_T_669::<ObjectTemplateInfo>(info),
                template_info_caching_mode::kLimited,
                DirectHandle::<Object>::internal_new_T_674_84c5b::<JSObject>(result),
            );
            result = Factory::CopyJSObject(
                Isolate::factory(isolate),
                DirectHandle::<JSObject>::internal_new_T_674_f08ef(result),
            );
        }
    }
    MaybeHandle::<JSObject>::new_T_39::<JSObject>(result)
}

pub unsafe fn GetInstancePrototype(
    isolate: *mut Isolate,
    function_template: DirectHandle<Object>,
) -> MaybeDirectHandle<Object> {
    // Enter a new scope.  Recursion could otherwise create a lot of handles.
    let mut scope = HandleScope::new(isolate);
    let _scope = rt::guard(&raw mut scope);
    let mut parent_instance = DirectHandle::<JSFunction>::new();
    if !InstantiateFunction(
        isolate,
        internal_Cast_T_SourceLocation_520_cef79::<Object, FunctionTemplateInfo>(
            function_template,
            SourceLocation::CurrentIfDebug(),
        ),
        MaybeDirectHandle::<Name>::new(),
    )
    .internal_To_T_const_85_50569(&raw mut parent_instance)
    {
        return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
    }
    let mut instance_prototype = Handle::<Object>::new();
    // TODO(cbruni): decide what to do here.
    if !JSReceiver::GetProperty_DirectHandle_Name(
        isolate,
        DirectHandle::<JSReceiver>::new_T_669::<JSFunction>(parent_instance),
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_prototype_string_dca74(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
    )
    .internal_To_T_const_80_722a3(&raw mut instance_prototype)
    {
        return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
    }
    MaybeDirectHandle::<Object>::new_T_263::<Object>(HandleScope::CloseAndEscape_Object_Handle(
        &raw mut scope,
        instance_prototype,
    ))
}

pub unsafe fn InstantiateFunction_DirectHandle_NativeContext(
    isolate: *mut Isolate,
    native_context: DirectHandle<NativeContext>,
    info: DirectHandle<FunctionTemplateInfo>,
    maybe_name: MaybeDirectHandle<Name>,
) -> MaybeHandle<JSFunction> {
    let should_cache =
        TemplateInfo::is_cacheable(info.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TemplateInfo);
    if should_cache {
        let mut result = Handle::<JSObject>::new();
        if TemplateInfo::ProbeInstantiationsCache_93::<JSObject>(
            isolate,
            native_context,
            DirectHandle::<TemplateInfo>::new_T_669::<FunctionTemplateInfo>(info),
            template_info_caching_mode::kUnlimited,
        )
        .internal_ToHandle_T_const_64_1503d(&raw mut result)
        {
            return MaybeHandle::<JSFunction>::new_T_39::<JSFunction>(internal_Cast_T_SourceLocation_520_d4b93::<
                JSObject,
                JSFunction,
            >(
                result, SourceLocation::CurrentIfDebug()
            ));
        }
    }
    let mut prototype = DirectHandle::<Object>::new();
    if !FunctionTemplateInfo::remove_prototype(info.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
        let prototype_templ = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(
                FunctionTemplateInfo::GetPrototypeTemplate(info.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                    .base
                    .base,
            ),
            isolate,
        );
        if IsUndefined(prototype_templ.internal_op_deref_const_1a7e3()) {
            let protoype_provider_templ = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                Tagged_Object::new_TaggedImpl_1_usize(
                    FunctionTemplateInfo::GetPrototypeProviderTemplate(
                        info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    )
                    .base
                    .base,
                ),
                isolate,
            );
            if IsUndefined(protoype_provider_templ.internal_op_deref_const_1a7e3()) {
                prototype = DirectHandle::<Object>::internal_new_T_674_84c5b::<JSObject>(Factory::NewJSObject(
                    Isolate::factory(isolate),
                    internal_direct_handle_T_Isolate_ptr_140_6c2a3::<JSFunction>(
                        Context::object_function(
                            native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context
                        ),
                        isolate,
                    ),
                    allocation_type::kYoung,
                    new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
                ));
            } else if !GetInstancePrototype(isolate, protoype_provider_templ)
                .internal_To_T_const_289_0bbc7(&raw mut prototype)
            {
                return MaybeHandle::<JSFunction>::new_NullMaybeType(kNullMaybe);
            }
        } else if !InstantiateObject(
            isolate,
            internal_Cast_T_SourceLocation_520_cef79::<Object, ObjectTemplateInfo>(
                prototype_templ,
                SourceLocation::CurrentIfDebug(),
            ),
            DirectHandle::<JSReceiver>::new(),
            true,
        )
        .internal_To_T_const_85_94851::<Object>(&raw mut prototype)
        {
            return MaybeHandle::<JSFunction>::new_NullMaybeType(kNullMaybe);
        }
        let parent = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(
                FunctionTemplateInfo::GetParentTemplate(info.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                    .base
                    .base,
            ),
            isolate,
        );
        if !IsUndefined(parent.internal_op_deref_const_1a7e3()) {
            let mut parent_prototype = DirectHandle::<Object>::new();
            if !GetInstancePrototype(isolate, parent).internal_To_T_const_289_0bbc7(&raw mut parent_prototype) {
                return MaybeHandle::<JSFunction>::new_NullMaybeType(kNullMaybe);
            }
            let mut checked_parent_prototype = DirectHandle_JSPrototype::new();
            rt::check!(
                TryCast_JSPrototype_Object_DirectHandle(parent_prototype, &raw mut checked_parent_prototype),
                V8_Fatal,
                c"TryCast(parent_prototype, &checked_parent_prototype)"
            );
            JSObject::ForceSetPrototype(
                isolate,
                internal_Cast_T_SourceLocation_520_cef79::<Object, JSObject>(
                    prototype,
                    SourceLocation::CurrentIfDebug(),
                ),
                checked_parent_prototype,
            );
        }
    }
    let mut function_type = instance_types::JS_SPECIAL_API_OBJECT_TYPE;
    if !FunctionTemplateInfo::needs_access_check(info.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        && IsUndefined_Tagged_HeapObject(
            FunctionTemplateInfo::GetNamedPropertyHandler(info.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                .base,
        )
        && IsUndefined_Tagged_HeapObject(
            FunctionTemplateInfo::GetIndexedPropertyHandler(info.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                .base,
        )
    {
        function_type = instance_types::JS_API_OBJECT_TYPE;
    }
    let function = ApiNatives::CreateApiFunction(isolate, native_context, info, prototype, function_type, maybe_name);
    if should_cache {
        // Cache the function.
        TemplateInfo::CacheTemplateInstantiation(
            isolate,
            native_context,
            DirectHandle::<TemplateInfo>::new_T_669::<FunctionTemplateInfo>(info),
            template_info_caching_mode::kUnlimited,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSFunction>(function),
        );
    }
    let mut result = MaybeDirectHandle::<JSObject>::internal_new_T_271_1b3f5(ConfigureInstance_FunctionTemplateInfo(
        isolate,
        Handle::<JSObject>::new_T_172::<JSFunction>(function),
        info,
    ));
    if result.is_null() {
        // Uncache on error.
        TemplateInfo::UncacheTemplateInstantiation(
            isolate,
            native_context,
            DirectHandle::<TemplateInfo>::new_T_669::<FunctionTemplateInfo>(info),
            template_info_caching_mode::kUnlimited,
        );
        return MaybeHandle::<JSFunction>::new();
    }
    FunctionTemplateInfo::set_published(info.op_arrow().internal_op_arrow_const_e867b().op_arrow(), true);
    MaybeHandle::<JSFunction>::new_T_39::<JSFunction>(function)
}

pub unsafe fn AddPropertyToPropertyList(
    isolate: *mut Isolate,
    info: DirectHandle<TemplateInfoWithProperties>,
    data: base_Vector_02473<DirectHandle<Object>>,
) {
    let maybe_list = Tagged_Object::new_TaggedImpl_1_usize(
        TemplateInfoWithProperties::property_list(info.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base.base,
    );
    let mut list: DirectHandle<ArrayList> = if IsUndefined(maybe_list) {
        ArrayList::New_Isolate(isolate, data.size() as u32, allocation_type::kOld)
    } else {
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<ArrayList>(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<ArrayList>(
                maybe_list,
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        )
    };
    TemplateInfoWithProperties::set_number_of_properties(
        info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        TemplateInfoWithProperties::number_of_properties(info.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            .wrapping_add(1),
    );
    for mut value in rt::values(data.begin(), data.end()) {
        if value.is_null() {
            value = DirectHandle::<Object>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                Undefined,
                Object,
            >(
                FactoryBase::<Factory>::internal_undefined_value_cd139(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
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
        info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        Tagged_Union_ArrayList_Undefined::internal_new_T_674_418ab::<ArrayList>(list.internal_op_deref_const_6bcd5()),
        UPDATE_WRITE_BARRIER,
    );
}

impl ApiNatives {
    /// A convenient internal wrapper around FunctionTemplate::New() for creating
    /// getter/setter callback function templates.
    pub unsafe fn CreateAccessorFunctionTemplateInfo(
        i_isolate: *mut Isolate,
        callback: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
        length: i32,
        side_effect_type: SideEffectType,
    ) -> DirectHandle<FunctionTemplateInfo> {
        // TODO(v8:5962): move FunctionTemplateNew() from api.cc here.
        let isolate = i_isolate as *mut crate::include::v8_isolate::Isolate;
        let func_template = FunctionTemplate::New(
            isolate,
            callback,
            Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
            Local::<Signature>::new(),
            length,
            constructor_behavior::kThrow,
            side_effect_type,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        Utils::OpenDirectHandle_FunctionTemplate_ptr(
            Local::<FunctionTemplate>::op_deref(&raw const func_template),
            false,
        )
    }

    pub unsafe fn InstantiateFunction_DirectHandle_NativeContext(
        isolate: *mut Isolate,
        native_context: DirectHandle<NativeContext>,
        data: DirectHandle<FunctionTemplateInfo>,
        maybe_name: MaybeDirectHandle<Name>,
    ) -> MaybeHandle<JSFunction> {
        rt::local!(invoke_scope, InvokeScope);
        InvokeScope::ctor(invoke_scope, isolate);
        let _invoke_scope = rt::guard(invoke_scope);
        InstantiateFunction_DirectHandle_NativeContext(isolate, native_context, data, maybe_name)
    }

    pub unsafe fn InstantiateFunction(
        isolate: *mut Isolate,
        data: DirectHandle<FunctionTemplateInfo>,
        maybe_name: MaybeDirectHandle<Name>,
    ) -> MaybeHandle<JSFunction> {
        rt::local!(invoke_scope, InvokeScope);
        InvokeScope::ctor(invoke_scope, isolate);
        let _invoke_scope = rt::guard(invoke_scope);
        InstantiateFunction(isolate, data, maybe_name)
    }

    pub unsafe fn InstantiateObject(
        isolate: *mut Isolate,
        data: DirectHandle<ObjectTemplateInfo>,
        new_target: DirectHandle<JSReceiver>,
    ) -> MaybeHandle<JSObject> {
        rt::local!(invoke_scope, InvokeScope);
        InvokeScope::ctor(invoke_scope, isolate);
        let _invoke_scope = rt::guard(invoke_scope);
        InstantiateObject(isolate, data, new_target, false)
    }

    pub unsafe fn InstantiateRemoteObject(data: DirectHandle<ObjectTemplateInfo>) -> MaybeHandle<JSObject> {
        let isolate = Isolate::Current();
        rt::local!(invoke_scope, InvokeScope);
        InvokeScope::ctor(invoke_scope, isolate);
        let _invoke_scope = rt::guard(invoke_scope);
        let constructor = DirectHandle::<FunctionTemplateInfo>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_31341::<
                internal_Union_e13b5<FunctionTemplateInfo, Undefined>,
                FunctionTemplateInfo,
            >(
                ObjectTemplateInfo::constructor(data.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let object_map = DirectHandle::<Map>::internal_new_T_674_f08ef(Factory::NewContextlessMap(
            Isolate::factory(isolate),
            instance_types::JS_SPECIAL_API_OBJECT_TYPE,
            JSSpecialObject::kHeaderSize.wrapping_add(
                ObjectTemplateInfo::embedder_field_count(data.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                    .wrapping_mul(kEmbedderDataSlotSize),
            ),
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
            allocation_type::kMap,
        ));
        Map::SetConstructor(
            object_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(constructor.internal_op_deref_const_6bcd5().base.base),
            UPDATE_WRITE_BARRIER,
        );
        Map::set_is_access_check_needed(object_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), true);
        Map::set_may_have_interesting_properties(
            object_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            true,
        );
        let object = Factory::NewJSObjectFromMap(
            Isolate::factory(isolate),
            object_map,
            allocation_type::kYoung,
            MaybeDirectHandle::<AllocationSite>::new_T_259::<AllocationSite>(DirectHandle::<AllocationSite>::null()),
            new_js_object_type::kMaybeEmbedderFieldsAndApiWrapper,
        );
        JSObject::ForceSetPrototype(
            isolate,
            DirectHandle::<JSObject>::internal_new_T_674_f08ef(object),
            DirectHandle_JSPrototype::internal_new_T_674_84c5b::<Null>(
                FactoryBase::<Factory>::internal_null_value_df4cf(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
        );
        MaybeHandle::<JSObject>::new_T_39::<JSObject>(object)
    }

    pub unsafe fn AddDataProperty_DirectHandle_Object(
        isolate: *mut Isolate,
        info: DirectHandle<TemplateInfoWithProperties>,
        mut name: DirectHandle<Name>,
        value: DirectHandle<Object>,
        attributes: PropertyAttributes,
    ) {
        if IsString_Tagged_HeapObject(name.internal_op_deref_const_6bcd5().base) {
            name = DirectHandle::<Name>::new_T_669::<String_>(Factory::InternalizeString_String__DirectHandle_String_(
                Isolate::factory(isolate),
                internal_Cast_T_SourceLocation_520_cef79::<Name, String_>(name, SourceLocation::CurrentIfDebug()),
            ));
        }
        let details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
            property_kind::kData,
            attributes,
            property_constness::kMutable,
            0,
        );
        let mut data: [DirectHandle<Object>; 3] = [
            DirectHandle::<Object>::new_T_669::<Name>(name),
            DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(details.AsSmi(), isolate)),
            value,
        ];
        AddPropertyToPropertyList(isolate, info, base_VectorOf_T_256_260ef::<DirectHandle<Object>, 3>(&raw mut data));
    }

    pub unsafe fn AddDataProperty(
        isolate: *mut Isolate,
        info: DirectHandle<TemplateInfoWithProperties>,
        mut name: DirectHandle<Name>,
        intrinsic: Intrinsic,
        attributes: PropertyAttributes,
    ) {
        if IsString_Tagged_HeapObject(name.internal_op_deref_const_6bcd5().base) {
            name = DirectHandle::<Name>::new_T_669::<String_>(Factory::InternalizeString_String__DirectHandle_String_(
                Isolate::factory(isolate),
                internal_Cast_T_SourceLocation_520_cef79::<Name, String_>(name, SourceLocation::CurrentIfDebug()),
            ));
        }
        let value = direct_handle_Smi(Smi::FromInt(intrinsic as i32), isolate);
        let intrinsic_marker =
            FactoryBase::<Factory>::internal_true_value_175bd(Isolate::factory(isolate) as *mut FactoryBase<Factory>);
        let details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
            property_kind::kData,
            attributes,
            property_constness::kMutable,
            0,
        );
        let mut data: [DirectHandle<Object>; 4] = [
            DirectHandle::<Object>::new_T_669::<Name>(name),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<True>(intrinsic_marker),
            DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(details.AsSmi(), isolate)),
            DirectHandle::<Object>::new_T_669::<Smi>(value),
        ];
        AddPropertyToPropertyList(isolate, info, base_VectorOf_T_256_260ef::<DirectHandle<Object>, 4>(&raw mut data));
    }

    pub unsafe fn AddAccessorProperty(
        isolate: *mut Isolate,
        info: DirectHandle<TemplateInfoWithProperties>,
        mut name: DirectHandle<Name>,
        getter: DirectHandle<FunctionTemplateInfo>,
        setter: DirectHandle<FunctionTemplateInfo>,
        attributes: PropertyAttributes,
    ) {
        if IsString_Tagged_HeapObject(name.internal_op_deref_const_6bcd5().base) {
            name = DirectHandle::<Name>::new_T_669::<String_>(Factory::InternalizeString_String__DirectHandle_String_(
                Isolate::factory(isolate),
                internal_Cast_T_SourceLocation_520_cef79::<Name, String_>(name, SourceLocation::CurrentIfDebug()),
            ));
        }
        if !getter.is_null() {
            FunctionTemplateInfo::set_published(getter.op_arrow().internal_op_arrow_const_e867b().op_arrow(), true);
        }
        if !setter.is_null() {
            FunctionTemplateInfo::set_published(setter.op_arrow().internal_op_arrow_const_e867b().op_arrow(), true);
        }
        let details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
            property_kind::kAccessor,
            attributes,
            property_constness::kMutable,
            0,
        );
        let mut data: [DirectHandle<Object>; 4] = [
            DirectHandle::<Object>::new_T_669::<Name>(name),
            DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(details.AsSmi(), isolate)),
            DirectHandle::<Object>::new_T_669::<FunctionTemplateInfo>(getter),
            DirectHandle::<Object>::new_T_669::<FunctionTemplateInfo>(setter),
        ];
        AddPropertyToPropertyList(isolate, info, base_VectorOf_T_256_260ef::<DirectHandle<Object>, 4>(&raw mut data));
    }

    pub unsafe fn AddNativeDataProperty(
        isolate: *mut Isolate,
        info: DirectHandle<TemplateInfoWithProperties>,
        property: DirectHandle<AccessorInfo>,
    ) {
        let maybe_list = Tagged_Object::new_TaggedImpl_1_usize(
            TemplateInfoWithProperties::property_accessors(info.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                .base
                .base,
        );
        let mut list: DirectHandle<ArrayList> = if IsUndefined(maybe_list) {
            ArrayList::New_Isolate(isolate, 1, allocation_type::kOld)
        } else {
            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<ArrayList>(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<ArrayList>(
                    maybe_list,
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            )
        };
        list = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_ae33a(
            isolate,
            list,
            DirectHandle::<Object>::new_T_669::<AccessorInfo>(property),
            allocation_type::kYoung,
        );
        TemplateInfoWithProperties::set_property_accessors(
            info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Union_ArrayList_Undefined::internal_new_T_674_418ab::<ArrayList>(
                list.internal_op_deref_const_6bcd5(),
            ),
            UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn CreateApiFunction(
        isolate: *mut Isolate,
        native_context: DirectHandle<NativeContext>,
        obj: DirectHandle<FunctionTemplateInfo>,
        mut prototype: DirectHandle<Object>,
        type_: InstanceType,
        maybe_name: MaybeDirectHandle<Name>,
    ) -> Handle<JSFunction> {
        let shared = DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(
            FunctionTemplateInfo::GetOrCreateSharedFunctionInfo(isolate, obj, maybe_name),
        );
        // To simplify things, API functions always have shared name.
        let result: Handle<JSFunction> = {
            rt::local!(t_1, Factory_JSFunctionBuilder);
            Factory_JSFunctionBuilder::ctor(
                t_1,
                isolate,
                shared,
                DirectHandle::<Context>::new_T_669::<NativeContext>(native_context),
            );
            Factory_JSFunctionBuilder::Build(t_1)
        };
        if FunctionTemplateInfo::remove_prototype(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            return result;
        }
        // Down from here is only valid for API functions that can be used as a
        // constructor (don't set the "remove prototype" flag).
        if FunctionTemplateInfo::read_only_prototype(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            HeapObject::set_map(
                result.internal_op_arrow_const_e867b().op_arrow() as *mut HeapObject,
                isolate,
                Isolate::function_with_readonly_prototype_map(isolate).internal_op_deref_const_a21ff(),
            );
        }
        if IsTheHole(prototype.internal_op_deref_const_1a7e3()) {
            prototype = DirectHandle::<Object>::new_T_669::<JSObject>(Factory::NewFunctionPrototype(
                Isolate::factory(isolate),
                DirectHandle::<JSFunction>::internal_new_T_674_f08ef(result),
            ));
        } else if IsUndefined_Tagged_HeapObject(
            FunctionTemplateInfo::GetPrototypeProviderTemplate(
                obj.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            )
            .base,
        ) {
            JSObject::AddProperty_DirectHandle_Name(
                isolate,
                internal_Cast_T_SourceLocation_520_cef79::<Object, JSObject>(
                    prototype,
                    SourceLocation::CurrentIfDebug(),
                ),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_constructor_string_80644(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                DirectHandle::<Object>::internal_new_T_674_84c5b::<JSFunction>(result),
                DONT_ENUM,
            );
        }
        let mut embedder_field_count: i32 = 0;
        let mut immutable_proto = false;
        if !IsUndefined_Tagged_HeapObject(
            FunctionTemplateInfo::GetInstanceTemplate(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
        ) {
            let GetInstanceTemplate = DirectHandle::<ObjectTemplateInfo>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_T_SourceLocation_520_31341::<
                    internal_Union_e13b5<Undefined, ObjectTemplateInfo>,
                    ObjectTemplateInfo,
                >(
                    FunctionTemplateInfo::GetInstanceTemplate(
                        obj.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            embedder_field_count = ObjectTemplateInfo::embedder_field_count(
                GetInstanceTemplate.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            );
            immutable_proto = ObjectTemplateInfo::immutable_proto(
                GetInstanceTemplate.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            );
        }
        // JSFunction requires information about the prototype slot.
        let instance_size = JSObject::GetHeaderSize_InstanceType(type_)
            .wrapping_add(kEmbedderDataSlotSize.wrapping_mul(embedder_field_count));
        let map = internal_Cast_T_SourceLocation_520_cef79::<ExtendedMap, JSInterceptorMap>(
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
        JSInterceptorMap::init_flags_and_clear_extended_padding(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        );
        // Complete initialization of map's interceptor fields and set interceptor
        // related bits.
        let mut maybe_interceptor =
            FunctionTemplateInfo::GetNamedPropertyHandler(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        if !IsUndefined_Tagged_HeapObject(maybe_interceptor.base) {
            Map::set_has_named_interceptor(map.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Map, true);
            Map::set_may_have_interesting_properties(
                map.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Map,
                true,
            );
            JSInterceptorMap::set_named_interceptor(
                map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                internal_Cast_T_SourceLocation_520_31341::<
                    internal_Union_e13b5<Undefined, InterceptorInfo>,
                    InterceptorInfo,
                >(maybe_interceptor, SourceLocation::CurrentIfDebug()),
                UPDATE_WRITE_BARRIER,
            );
        } else {
            JSInterceptorMap::set_named_interceptor(
                map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                internal_Tagged_c3d49::<InterceptorInfo, Tagged_HeapObject>::internal_new_T_768_ad19d::<InterceptorInfo>(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).noop_named_interceptor_info(),
                ),
                UPDATE_WRITE_BARRIER,
            );
        }
        maybe_interceptor =
            FunctionTemplateInfo::GetIndexedPropertyHandler(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        if !IsUndefined_Tagged_HeapObject(maybe_interceptor.base) {
            Map::set_has_indexed_interceptor(
                map.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Map,
                true,
            );
            let info = internal_Cast_T_SourceLocation_520_31341::<
                internal_Union_e13b5<Undefined, InterceptorInfo>,
                InterceptorInfo,
            >(maybe_interceptor, SourceLocation::CurrentIfDebug());
            JSInterceptorMap::set_indexed_interceptor(
                map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                info,
                UPDATE_WRITE_BARRIER,
            );
            if (*v8_flags.p()).fast_api_iterable_to_list.to_bool()
                && InterceptorInfo::has_indexed_iterable_to_list(info.op_arrow())
            {
                let is_valid = !FunctionTemplateInfo::needs_access_check(
                    obj.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ) && IsObjectTemplateInfo_Tagged_HeapObject(
                    FunctionTemplateInfo::GetPrototypeTemplate(
                        obj.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    )
                    .base,
                ) && IsArrayList(
                    TemplateInfoWithProperties::property_list(
                        internal_Cast_T_SourceLocation_520_31341::<
                            internal_Union_e13b5<Undefined, ObjectTemplateInfo>,
                            ObjectTemplateInfo,
                        >(
                            FunctionTemplateInfo::GetPrototypeTemplate(
                                obj.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                            ),
                            SourceLocation::CurrentIfDebug(),
                        )
                        .op_arrow() as *const TemplateInfoWithProperties,
                    )
                    .base,
                );
                if is_valid {
                    JSInterceptorMap::set_supports_fast_iterable_to_list(
                        map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        true,
                    );
                }
            }
        } else {
            JSInterceptorMap::set_indexed_interceptor(
                map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                internal_Tagged_c3d49::<InterceptorInfo, Tagged_HeapObject>::internal_new_T_768_ad19d::<InterceptorInfo>(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).noop_indexed_interceptor_info(),
                ),
                UPDATE_WRITE_BARRIER,
            );
        }
        // Initialize with invalidated cell, it'll be healed lazily upon the
        // first usage.
        JSInterceptorMap::set_fast_case_validity_cell(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            internal_Tagged_c3d49::<Cell, Tagged_HeapObject>::internal_new_T_768_ad19d::<Cell>(
                ReadOnlyRoots::new_Isolate_ptr(isolate).invalid_prototype_validity_cell(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        // Mark as undetectable if needed.
        if FunctionTemplateInfo::undetectable(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            // We only allow callable undetectable receivers here, since this whole
            // undetectable business is only to support document.all, which is both
            // undetectable and callable. If we ever see the need to have an object
            // that is undetectable but not callable, we need to update the types.h
            // to allow encoding this.
            rt::check!(
                !IsUndefined_Tagged_HeapObject(
                    FunctionTemplateInfo::GetInstanceCallHandler(
                        obj.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    )
                    .base
                ),
                V8_Fatal,
                c"!IsUndefined(obj->GetInstanceCallHandler())"
            );
            if Protectors::IsNoUndetectableObjectsIntact(isolate) {
                Protectors::InvalidateNoUndetectableObjects(isolate);
            }
            Map::set_is_undetectable(map.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Map, true);
        }
        // Mark as needs_access_check if needed.
        if FunctionTemplateInfo::needs_access_check(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            Map::set_is_access_check_needed(
                map.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Map,
                true,
            );
            Map::set_may_have_interesting_properties(
                map.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Map,
                true,
            );
        }
        // Mark instance as callable in the map.
        if !IsUndefined_Tagged_HeapObject(
            FunctionTemplateInfo::GetInstanceCallHandler(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                .base,
        ) {
            Map::set_is_callable(map.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Map, true);
            Map::set_is_constructor(
                map.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Map,
                !FunctionTemplateInfo::undetectable(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            );
        }
        if immutable_proto {
            Map::set_is_immutable_proto(map.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Map, true);
        }
        JSFunction::SetInitialMap(
            isolate,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(result),
            DirectHandle::<Map>::new_T_669::<JSInterceptorMap>(map),
            DirectHandle_JSPrototype::new_T_669::<JSObject>(
                internal_Cast_T_SourceLocation_520_cef79::<Object, JSObject>(
                    prototype,
                    SourceLocation::CurrentIfDebug(),
                ),
            ),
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
