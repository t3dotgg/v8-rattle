// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/debug/debug-wasm-objects-inl.h, src/debug/debug-wasm-objects.cc, src/debug/debug-wasm-objects.h

use crate::instance_types;
use crate::include::v8_container::Array;
use crate::include::v8_data::Data;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function_callback::{PropertyCallbackInfo, ReturnValue};
use crate::include::v8_internal::kNullAddress;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::{kNullMaybe, v8_Just_T_148_b0ff5, v8_Nothing_135_f3b17};
use crate::include::v8_object::{DontDelete, None_, ReadOnly, side_effect_type};
use crate::include::v8_primitive::{Integer, Number, new_string_type};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::{
    FunctionTemplate, IndexedPropertyHandlerConfiguration, Intercepted, NamedPropertyHandlerConfiguration,
    ObjectTemplate, Signature, Template, constructor_behavior, intercepted, property_handler_flags,
};
use crate::include::v8_value::Value;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_ScopeIterator};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{vector_WasmFunction, vector_WasmGlobal};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string_view::basic_string_view;
use crate::opaque::HeapObjectSizeTag;
use crate::src::api::api::Utils;
use crate::src::api::api_natives::ApiNatives;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::memory::Memory;
use crate::src::base::strings::SNPrintF;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{
    AllocationHint, ShouldThrow, USE_DEFAULT_MINIMUM_CAPACITY, allocation_type, kDontThrow, kTaggedSize, kThrowOnError,
    new_js_object_type, store_origin,
};
use crate::src::common::simd128::Simd128;
use crate::src::copies::base::logging::CmpLEImpl_u32_u32;
use crate::src::debug::debug_interface::{
    ScopeIterator, ScopeIterator_ScopeType, ScopeIterator_VariableInfo, scope_iterator_variable_info,
};
use crate::src::debug::interface_types::Location;
use crate::src::execution::frame_constants::TypedFrameConstants;
use crate::src::execution::frames::{StackFrame, WasmFrame, WasmFrame_vtable};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandle, DirectHandle_JSPrototype, HandleScope, direct_handle_Object,
    internal_direct_handle_T_Isolate_ptr_140_6c2a3,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, kNullMaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::{
    Cast_HeapObject_Object_Tagged, Cast_Smi_Object_Tagged, internal_Cast_T_SourceLocation_520_bf315,
    internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d4b93,
    internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::dictionary::{BaseNameDictionary, Dictionary, NameDictionary, NameDictionaryShape};
use crate::src::objects::elements_kind::{PACKED_ELEMENTS, PACKED_SMI_ELEMENTS, TERMINAL_FAST_ELEMENTS_KIND};
use crate::src::objects::fixed_array::{ArrayList, FixedArray, TaggedArrayBase, kDefaultMode};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::hash_table::HashTable;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{
    HeapObject, IsJSFunction, IsString, IsWasmArray, IsWasmCustomMap, IsWasmFuncRef, IsWasmStruct,
};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::managed::CppGCManaged_Ptr;
use crate::src::objects::map::Map;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::oddball::Null;
use crate::src::objects::oddball_predicates::{IsNull, IsUndefined, IsWasmNull};
use crate::src::objects::property::Descriptor;
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::property_details::{FROZEN, PropertyDetails, Representation, property_cell_type};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::tagged_field::TaggedField;
use crate::src::objects::union::{JSAny, internal_Union_e13b5};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::wasm::canonical_types::{GetTypeCanonicalizer, TypeCanonicalizer};
use crate::src::wasm::module_instantiate::kPrecreateExternal;
use crate::src::wasm::names_provider::{CanonicalTypeNamesProvider, NamesProvider};
use crate::src::wasm::string_builder::StringBuilder;
use crate::src::wasm::struct_types::StructTypeBase;
use crate::src::wasm::value_type::{
    CanonicalValueType, generic_kind, kBottom, kF16, kF32, kF64, kI16, kI32, kI64, kI8, kRef, kRefNull, kS128, kTop,
    kVoid,
};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_debug::DebugInfo;
use crate::src::wasm::wasm_engine::GetCanonicalTypeNamesProvider;
use crate::src::wasm::wasm_module::{GetExports, GetImports, WasmModule};
use crate::src::wasm::wasm_objects::{
    WasmArray, WasmCustomMap, WasmFuncRef, WasmInstanceObject, WasmInternalFunction, WasmMemoryObject,
    WasmModuleObject, WasmStruct, WasmTableObject, WasmTrustedInstanceData, WasmTypeInfo,
};
use crate::src::wasm::wasm_value::WasmValue;

impl WasmValueObject {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn set_type(this: *mut Self, value: internal_Tagged_c3d49<String_>, mode: WriteBarrierMode) {
        <TaggedField<String_, 12>>::store::<12>(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::ForValue_CompressedMaybeObjectSlot::<String_>(
            &raw mut (*this).base.base.base,
            HeapObject::RawMaybeWeakField(&raw const (*this).base.base.base, Self::kTypeOffset as i32),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn type_(this: *const Self) -> internal_Tagged_c3d49<String_> {
        let value = <TaggedField<String_, 12>>::internal_load_Tagged_HeapObject_i32_bc127::<12>(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            0,
        );
        value
    }

    #[inline]
    pub unsafe fn set_value(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        <TaggedField<Object, 16>>::store_Tagged_Object::<16>(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::ForValue_Object_CompressedMaybeObjectSlot(
            &raw mut (*this).base.base.base,
            HeapObject::RawMaybeWeakField(&raw const (*this).base.base.base, Self::kValueOffset as i32),
            value,
            mode,
        );
    }
}

pub unsafe fn ToInternalString(sb: *mut StringBuilder, isolate: *mut Isolate) -> DirectHandle<String_> {
    DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        basic_string_view::<i8, char_traits_i8>::new_T(StringBuilder::start(sb), StringBuilder::length(sb)),
    ))
}

pub unsafe fn GetDebugBreakFp(frame: *mut WasmFrame) -> usize {
    let callee_fp = StackFrame::callee_fp(frame as *const StackFrame);
    if callee_fp == kNullAddress {
        return kNullAddress;
    }
    let marker = *Memory::<isize>(callee_fp.wrapping_add(TypedFrameConstants::kFrameTypeOffset as usize));
    if marker != StackFrame::TypeToMarker(StackFrame::WASM_DEBUG_BREAK) as isize {
        return kNullAddress;
    }
    callee_fp
}

pub type DebugProxyId = u32;
pub const kFunctionsProxy: DebugProxyId = 0;
pub const kGlobalsProxy: DebugProxyId = 1;
pub const kMemoriesProxy: DebugProxyId = 2;
pub const kTablesProxy: DebugProxyId = 3;
pub const kLastInstanceProxyId: DebugProxyId = kTablesProxy;
pub const kContextProxy: DebugProxyId = kLastInstanceProxyId + 1;
pub const kLocalsProxy: DebugProxyId = kContextProxy + 1;
pub const kStackProxy: DebugProxyId = kLocalsProxy + 1;
pub const kStructProxy: DebugProxyId = kStackProxy + 1;
pub const kCustomMapProxy: DebugProxyId = kStructProxy + 1;
pub const kArrayProxy: DebugProxyId = kCustomMapProxy + 1;
pub const kLastProxyId: DebugProxyId = kArrayProxy;
pub const kNumProxies: DebugProxyId = kLastProxyId.wrapping_add(1);
pub const kNumInstanceProxies: DebugProxyId = kLastInstanceProxyId.wrapping_add(1);

pub const kWasmValueMapIndex: i32 = kNumProxies as i32;

pub const kNumDebugMaps: i32 = kWasmValueMapIndex + 1;

pub unsafe fn GetOrCreateDebugMaps(isolate: *mut Isolate) -> DirectHandle<FixedArray> {
    let mut maps = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(Isolate::wasm_debug_maps(isolate));
    if *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
        maps.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
    )) == 0
    {
        maps = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFixedArrayWithHoles_u32_AllocationType_83282(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                kNumDebugMaps as u32,
                allocation_type::kYoung,
            ),
        );
        Context::set_wasm_debug_maps(
            Isolate::native_context(isolate).internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            maps.internal_op_deref_const_6bcd5(),
        );
    }
    maps
}

/// Creates a Map for the given debug proxy |id| using the |create_template_fn|
/// on-demand and caches this map in the global object. The map is derived from
/// the FunctionTemplate returned by |create_template_fn| and has its prototype
/// set to |null| and is marked non-extensible (by default).
/// TODO(bmeurer): remove the extensibility opt-out and replace it with a proper
/// way to add non-intercepted named properties.
pub unsafe fn GetOrCreateDebugProxyMap(
    isolate: *mut Isolate,
    id: DebugProxyId,
    create_template_fn: Option<unsafe fn(*mut crate::include::v8_isolate::Isolate) -> Local<FunctionTemplate>>,
    make_non_extensible: bool,
) -> DirectHandle<Map> {
    let maps = GetOrCreateDebugMaps(isolate);
    let _cmp = CmpLEImpl_u32_u32(
        kNumProxies,
        *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            maps.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"static_cast<uint32_t>(kNumProxies) <= maps->ulength().value()");
    if !FixedArray::is_the_hole(maps.op_arrow().internal_op_arrow_const_e867b().op_arrow(), isolate, id) {
        return internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
                <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                    maps.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase<FixedArray, Object>,
                    id,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
    }
    let tmp: Local<FunctionTemplate> =
        rt::known(create_template_fn)(isolate as *mut crate::include::v8_isolate::Isolate);
    let fun = ApiNatives::InstantiateFunction(
        isolate,
        Utils::OpenDirectHandle_FunctionTemplate_ptr(Local::<FunctionTemplate>::op_deref(&raw const tmp), false),
        MaybeDirectHandle::<Name>::new(),
    )
    .ToHandleChecked();
    let map = JSFunction::GetDerivedMap(
        isolate,
        DirectHandle::<JSFunction>::internal_new_T_674_f08ef(fun),
        DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSFunction>(fun),
    )
    .ToHandleChecked();
    Map::SetPrototype(
        isolate,
        DirectHandle::<Map>::internal_new_T_674_f08ef(map),
        DirectHandle_JSPrototype::internal_new_T_674_84c5b::<Null>(FactoryBase::<Factory>::internal_null_value_df4cf(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        true,
    );
    if make_non_extensible {
        Map::set_is_extensible(map.internal_op_arrow_const_e867b().op_arrow(), false);
    }
    <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
        maps.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        id,
        Tagged_Object::new_TaggedImpl_1_usize(map.internal_op_deref_const_a21ff().base.base),
        kDefaultMode,
    );
    DirectHandle::<Map>::internal_new_T_674_f08ef(map)
}

/// Base class for debug proxies, offers indexed access. The subclasses
/// need to implement |Count| and |Get| methods appropriately.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexedDebugProxy<T, const ID: u32, Provider> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(T, Provider)>,
}

pub type IndexedDebugProxy_FunctionsProxy_0_e7f0 = IndexedDebugProxy<FunctionsProxy, 0, WasmInstanceObject>;

pub type IndexedDebugProxy_GlobalsProxy_1_a672 = IndexedDebugProxy<GlobalsProxy, 1, WasmInstanceObject>;

pub type IndexedDebugProxy_LocalsProxy_5_FixedArray = IndexedDebugProxy<LocalsProxy, 5, FixedArray>;

pub type IndexedDebugProxy_MemoriesProxy_2_acf6 = IndexedDebugProxy<MemoriesProxy, 2, WasmInstanceObject>;

pub type IndexedDebugProxy_StackProxy_6_FixedArray = IndexedDebugProxy<StackProxy, 6, FixedArray>;

pub type IndexedDebugProxy_TablesProxy_3_WasmInstanceObject = IndexedDebugProxy<TablesProxy, 3, WasmInstanceObject>;

pub type IndexedDebugProxy_ArrayProxy_9_WasmArray = IndexedDebugProxy<ArrayProxy, 9, WasmArray>;

pub type IndexedDebugProxy_CustomMapProxy_8_WasmCustomMap = IndexedDebugProxy<CustomMapProxy, 8, WasmCustomMap>;

pub type IndexedDebugProxy_StructProxy_7_WasmStruct = IndexedDebugProxy<StructProxy, 7, WasmStruct>;

impl IndexedDebugProxy_FunctionsProxy_0_e7f0 {
    pub const local_kId_c9490: DebugProxyId = 0;

    #[inline]
    pub unsafe fn local_Create_Isolate_ptr_DirectHandle_WasmInstanceObject_boo_ae67b(
        isolate: *mut Isolate,
        provider: DirectHandle<WasmInstanceObject>,
        make_map_non_extensible: bool,
    ) -> DirectHandle<JSObject> {
        let object_map = GetOrCreateDebugProxyMap(
            isolate,
            Self::local_kId_c9490,
            Some(<NamedDebugProxy<FunctionsProxy, 0>>::local_CreateTemplate_Isolate_ptr_4be11),
            make_map_non_extensible,
        );
        let object = Factory::NewFastOrSlowJSObjectFromMap_i32(
            Isolate::factory(isolate),
            object_map,
            0,
            allocation_type::kYoung,
            MaybeDirectHandle::<AllocationSite>::new_T_259::<AllocationSite>(DirectHandle::<AllocationSite>::null()),
            new_js_object_type::kMaybeEmbedderFieldsAndApiWrapper,
        );
        JSObject::SetEmbedderField_Tagged_Object(
            object.internal_op_arrow_const_e867b().op_arrow(),
            kProviderField as i32,
            Tagged_Object::new_TaggedImpl_1_usize(provider.internal_op_deref_const_6bcd5().base.base),
        );
        DirectHandle::<JSObject>::internal_new_T_674_f08ef(object)
    }

    #[inline]
    pub unsafe fn local_CreateTemplate_Isolate_ptr_7d585(
        isolate: *mut crate::include::v8_isolate::Isolate,
    ) -> Local<FunctionTemplate> {
        let templ = FunctionTemplate::New(
            isolate,
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        FunctionTemplate::SetClassName(
            Local::<FunctionTemplate>::op_arrow(&raw const templ),
            MaybeLocal::<crate::include::v8_primitive::String_>::ToLocalChecked(
                &mut crate::include::v8_primitive::String_::NewFromUtf8(
                    isolate,
                    *FunctionsProxy_kClassName.p(),
                    new_string_type::kNormal,
                    -1,
                ),
            ),
        );
        ObjectTemplate::SetInternalFieldCount(
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const templ),
            )),
            kFieldCount as i32,
        );
        ObjectTemplate::SetHandler_IndexedPropertyHandlerConfiguration_ref(
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const templ),
            )),
            &IndexedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandler(
                Some(Self::local_IndexedGetter_u32_PropertyCallbackInfo_Value_ref_5bf3f),
                None,
                Some(Self::local_IndexedQuery_u32_PropertyCallbackInfo_Integer_ref_15c4a),
                None,
                Some(
                    <NamedDebugProxy<FunctionsProxy, 0>>::local_IndexedEnumerator_PropertyCallbackInfo_Array_ref_d546c,
                ),
                None,
                Some(Self::local_IndexedDescriptor_u32_PropertyCallbackInfo_Value_ref_c376f),
                Local::<Data>::new(),
                property_handler_flags::kHasNoSideEffect,
            ),
        );
        templ
    }

    #[inline]
    pub unsafe fn local_IndexedGetter_u32_PropertyCallbackInfo_Value_ref_5bf3f(
        index: u32,
        info: *const PropertyCallbackInfo<Value>,
    ) -> Intercepted {
        let isolate = Self::GetIsolate::<
            Value,
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let provider = Self::GetProvider::<
            Value,
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        if index < FunctionsProxy::Count(isolate, provider) {
            let value = FunctionsProxy::Get(isolate, provider, index);
            ReturnValue::<Value>::Set_T::<Value>(
                &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                    { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
                >(info),
                Utils::ToLocal_DirectHandle_Object(value),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }

    #[inline]
    pub unsafe fn local_IndexedDescriptor_u32_PropertyCallbackInfo_Value_ref_c376f(
        index: u32,
        info: *const PropertyCallbackInfo<Value>,
    ) -> Intercepted {
        let isolate = Self::GetIsolate::<
            Value,
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let provider = Self::GetProvider::<
            Value,
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        if index < FunctionsProxy::Count(isolate, provider) {
            let mut descriptor = PropertyDescriptor::new();
            PropertyDescriptor::set_configurable(&raw mut descriptor, false);
            PropertyDescriptor::set_enumerable(&raw mut descriptor, true);
            PropertyDescriptor::set_writable(&raw mut descriptor, false);
            PropertyDescriptor::set_value(
                &raw mut descriptor,
                internal_Cast_T_SourceLocation_520_cef79::<Object, JSAny>(
                    FunctionsProxy::Get(isolate, provider, index),
                    SourceLocation::CurrentIfDebug(),
                ),
            );
            ReturnValue::<Value>::Set_T::<crate::include::v8_object::Object>(
                &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                    { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
                >(info),
                Utils::ToLocal_DirectHandle_JSObject(PropertyDescriptor::ToObject(&raw mut descriptor, isolate)),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }

    #[inline]
    pub unsafe fn local_IndexedQuery_u32_PropertyCallbackInfo_Integer_ref_15c4a(
        index: u32,
        info: *const PropertyCallbackInfo<Integer>,
    ) -> Intercepted {
        if index
            < FunctionsProxy::Count(
                Self::GetIsolate::<
                    Integer,
                    { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
                >(info),
                Self::GetProvider::<
                    Integer,
                    { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kHolderIndex },
                    { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
                >(info),
            )
        {
            ReturnValue::<Integer>::Set_Integer(
                &mut PropertyCallbackInfo::<Integer>::GetReturnValue::<
                    { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kReturnValueIndex },
                >(info),
                Integer::New(
                    PropertyCallbackInfo::<Integer>::GetIsolate::<
                        { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
                    >(info),
                    DontDelete as i32 | ReadOnly as i32,
                ),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }
}

impl IndexedDebugProxy_GlobalsProxy_1_a672 {
    pub const local_kId_be190: DebugProxyId = 1;

    #[inline]
    pub unsafe fn local_Create_Isolate_ptr_DirectHandle_WasmInstanceObject_boo_76153(
        isolate: *mut Isolate,
        provider: DirectHandle<WasmInstanceObject>,
        make_map_non_extensible: bool,
    ) -> DirectHandle<JSObject> {
        let object_map = GetOrCreateDebugProxyMap(
            isolate,
            Self::local_kId_be190,
            Some(<NamedDebugProxy<GlobalsProxy, 1>>::local_CreateTemplate_Isolate_ptr_8c32f),
            make_map_non_extensible,
        );
        let object = Factory::NewFastOrSlowJSObjectFromMap_i32(
            Isolate::factory(isolate),
            object_map,
            0,
            allocation_type::kYoung,
            MaybeDirectHandle::<AllocationSite>::new_T_259::<AllocationSite>(DirectHandle::<AllocationSite>::null()),
            new_js_object_type::kMaybeEmbedderFieldsAndApiWrapper,
        );
        JSObject::SetEmbedderField_Tagged_Object(
            object.internal_op_arrow_const_e867b().op_arrow(),
            kProviderField as i32,
            Tagged_Object::new_TaggedImpl_1_usize(provider.internal_op_deref_const_6bcd5().base.base),
        );
        DirectHandle::<JSObject>::internal_new_T_674_f08ef(object)
    }

    #[inline]
    pub unsafe fn local_CreateTemplate_Isolate_ptr_e0792(
        isolate: *mut crate::include::v8_isolate::Isolate,
    ) -> Local<FunctionTemplate> {
        let templ = FunctionTemplate::New(
            isolate,
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        FunctionTemplate::SetClassName(
            Local::<FunctionTemplate>::op_arrow(&raw const templ),
            MaybeLocal::<crate::include::v8_primitive::String_>::ToLocalChecked(
                &mut crate::include::v8_primitive::String_::NewFromUtf8(
                    isolate,
                    *GlobalsProxy_kClassName.p(),
                    new_string_type::kNormal,
                    -1,
                ),
            ),
        );
        ObjectTemplate::SetInternalFieldCount(
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const templ),
            )),
            kFieldCount as i32,
        );
        ObjectTemplate::SetHandler_IndexedPropertyHandlerConfiguration_ref(
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const templ),
            )),
            &IndexedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandler(
                Some(Self::local_IndexedGetter_u32_PropertyCallbackInfo_Value_ref_9c320),
                None,
                Some(Self::local_IndexedQuery_u32_PropertyCallbackInfo_Integer_ref_a8214),
                None,
                Some(<NamedDebugProxy<GlobalsProxy, 1>>::local_IndexedEnumerator_PropertyCallbackInfo_Array_ref_24825),
                None,
                Some(Self::local_IndexedDescriptor_u32_PropertyCallbackInfo_Value_ref_ceae3),
                Local::<Data>::new(),
                property_handler_flags::kHasNoSideEffect,
            ),
        );
        templ
    }

    #[inline]
    pub unsafe fn local_IndexedGetter_u32_PropertyCallbackInfo_Value_ref_9c320(
        index: u32,
        info: *const PropertyCallbackInfo<Value>,
    ) -> Intercepted {
        let isolate = Self::GetIsolate::<
            Value,
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let provider = Self::GetProvider::<
            Value,
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        if index < GlobalsProxy::Count(isolate, provider) {
            let value = GlobalsProxy::Get(isolate, provider, index);
            ReturnValue::<Value>::Set_T::<Value>(
                &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                    { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
                >(info),
                Utils::ToLocal_DirectHandle_Object(value),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }

    #[inline]
    pub unsafe fn local_IndexedDescriptor_u32_PropertyCallbackInfo_Value_ref_ceae3(
        index: u32,
        info: *const PropertyCallbackInfo<Value>,
    ) -> Intercepted {
        let isolate = Self::GetIsolate::<
            Value,
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let provider = Self::GetProvider::<
            Value,
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        if index < GlobalsProxy::Count(isolate, provider) {
            let mut descriptor = PropertyDescriptor::new();
            PropertyDescriptor::set_configurable(&raw mut descriptor, false);
            PropertyDescriptor::set_enumerable(&raw mut descriptor, true);
            PropertyDescriptor::set_writable(&raw mut descriptor, false);
            PropertyDescriptor::set_value(
                &raw mut descriptor,
                internal_Cast_T_SourceLocation_520_cef79::<Object, JSAny>(
                    GlobalsProxy::Get(isolate, provider, index),
                    SourceLocation::CurrentIfDebug(),
                ),
            );
            ReturnValue::<Value>::Set_T::<crate::include::v8_object::Object>(
                &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                    { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
                >(info),
                Utils::ToLocal_DirectHandle_JSObject(PropertyDescriptor::ToObject(&raw mut descriptor, isolate)),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }

    #[inline]
    pub unsafe fn local_IndexedQuery_u32_PropertyCallbackInfo_Integer_ref_a8214(
        index: u32,
        info: *const PropertyCallbackInfo<Integer>,
    ) -> Intercepted {
        if index
            < GlobalsProxy::Count(
                Self::GetIsolate::<
                    Integer,
                    { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
                >(info),
                Self::GetProvider::<
                    Integer,
                    { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kHolderIndex },
                    { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
                >(info),
            )
        {
            ReturnValue::<Integer>::Set_Integer(
                &mut PropertyCallbackInfo::<Integer>::GetReturnValue::<
                    { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kReturnValueIndex },
                >(info),
                Integer::New(
                    PropertyCallbackInfo::<Integer>::GetIsolate::<
                        { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
                    >(info),
                    DontDelete as i32 | ReadOnly as i32,
                ),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }
}

impl IndexedDebugProxy_LocalsProxy_5_FixedArray {
    pub const local_kId_12eee: DebugProxyId = 5;

    #[inline]
    pub unsafe fn local_Create_Isolate_ptr_DirectHandle_FixedArray_bool_3f8d6(
        isolate: *mut Isolate,
        provider: DirectHandle<FixedArray>,
        make_map_non_extensible: bool,
    ) -> DirectHandle<JSObject> {
        let object_map = GetOrCreateDebugProxyMap(
            isolate,
            Self::local_kId_12eee,
            Some(NamedDebugProxy_LocalsProxy_5_FixedArray::local_CreateTemplate_Isolate_ptr_98512),
            make_map_non_extensible,
        );
        let object = Factory::NewFastOrSlowJSObjectFromMap_i32(
            Isolate::factory(isolate),
            object_map,
            0,
            allocation_type::kYoung,
            MaybeDirectHandle::<AllocationSite>::new_T_259::<AllocationSite>(DirectHandle::<AllocationSite>::null()),
            new_js_object_type::kMaybeEmbedderFieldsAndApiWrapper,
        );
        JSObject::SetEmbedderField_Tagged_Object(
            object.internal_op_arrow_const_e867b().op_arrow(),
            kProviderField as i32,
            Tagged_Object::new_TaggedImpl_1_usize(provider.internal_op_deref_const_6bcd5().base.base),
        );
        DirectHandle::<JSObject>::internal_new_T_674_f08ef(object)
    }

    #[inline]
    pub unsafe fn local_CreateTemplate_Isolate_ptr_9f85b(
        isolate: *mut crate::include::v8_isolate::Isolate,
    ) -> Local<FunctionTemplate> {
        let templ = FunctionTemplate::New(
            isolate,
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        FunctionTemplate::SetClassName(
            Local::<FunctionTemplate>::op_arrow(&raw const templ),
            MaybeLocal::<crate::include::v8_primitive::String_>::ToLocalChecked(
                &mut crate::include::v8_primitive::String_::NewFromUtf8(
                    isolate,
                    *LocalsProxy_kClassName.p(),
                    new_string_type::kNormal,
                    -1,
                ),
            ),
        );
        ObjectTemplate::SetInternalFieldCount(
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const templ),
            )),
            kFieldCount as i32,
        );
        ObjectTemplate::SetHandler_IndexedPropertyHandlerConfiguration_ref(Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(&raw const templ))), &IndexedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandler(Some(Self::local_IndexedGetter_u32_PropertyCallbackInfo_Value_ref_e9b17), None, Some(Self::local_IndexedQuery_u32_PropertyCallbackInfo_Integer_ref_9c203), None, Some(NamedDebugProxy_LocalsProxy_5_FixedArray::local_IndexedEnumerator_PropertyCallbackInfo_Array_ref_f62ab), None, Some(Self::local_IndexedDescriptor_u32_PropertyCallbackInfo_Value_ref_db364), Local::<Data>::new(), property_handler_flags::kHasNoSideEffect));
        templ
    }

    #[inline]
    pub unsafe fn local_IndexedGetter_u32_PropertyCallbackInfo_Value_ref_e9b17(
        index: u32,
        info: *const PropertyCallbackInfo<Value>,
    ) -> Intercepted {
        let isolate = Self::GetIsolate::<
            Value,
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let provider = Self::GetProvider::<
            Value,
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        if index < LocalsProxy::Count(isolate, provider) {
            let value = LocalsProxy::Get(isolate, provider, index);
            ReturnValue::<Value>::Set_T::<Value>(
                &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                    { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
                >(info),
                Utils::ToLocal_DirectHandle_Object(value),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }

    #[inline]
    pub unsafe fn local_IndexedDescriptor_u32_PropertyCallbackInfo_Value_ref_db364(
        index: u32,
        info: *const PropertyCallbackInfo<Value>,
    ) -> Intercepted {
        let isolate = Self::GetIsolate::<
            Value,
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let provider = Self::GetProvider::<
            Value,
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        if index < LocalsProxy::Count(isolate, provider) {
            let mut descriptor = PropertyDescriptor::new();
            PropertyDescriptor::set_configurable(&raw mut descriptor, false);
            PropertyDescriptor::set_enumerable(&raw mut descriptor, true);
            PropertyDescriptor::set_writable(&raw mut descriptor, false);
            PropertyDescriptor::set_value(
                &raw mut descriptor,
                internal_Cast_T_SourceLocation_520_cef79::<Object, JSAny>(
                    LocalsProxy::Get(isolate, provider, index),
                    SourceLocation::CurrentIfDebug(),
                ),
            );
            ReturnValue::<Value>::Set_T::<crate::include::v8_object::Object>(
                &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                    { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
                >(info),
                Utils::ToLocal_DirectHandle_JSObject(PropertyDescriptor::ToObject(&raw mut descriptor, isolate)),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }

    #[inline]
    pub unsafe fn local_IndexedQuery_u32_PropertyCallbackInfo_Integer_ref_9c203(
        index: u32,
        info: *const PropertyCallbackInfo<Integer>,
    ) -> Intercepted {
        if index
            < LocalsProxy::Count(
                Self::GetIsolate::<
                    Integer,
                    { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
                >(info),
                Self::GetProvider::<
                    Integer,
                    { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kHolderIndex },
                    { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
                >(info),
            )
        {
            ReturnValue::<Integer>::Set_Integer(
                &mut PropertyCallbackInfo::<Integer>::GetReturnValue::<
                    { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kReturnValueIndex },
                >(info),
                Integer::New(
                    PropertyCallbackInfo::<Integer>::GetIsolate::<
                        { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
                    >(info),
                    DontDelete as i32 | ReadOnly as i32,
                ),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }
}

impl IndexedDebugProxy_MemoriesProxy_2_acf6 {
    pub const local_kId_859af: DebugProxyId = 2;

    #[inline]
    pub unsafe fn local_Create_Isolate_ptr_DirectHandle_WasmInstanceObject_boo_a72d4(
        isolate: *mut Isolate,
        provider: DirectHandle<WasmInstanceObject>,
        make_map_non_extensible: bool,
    ) -> DirectHandle<JSObject> {
        let object_map = GetOrCreateDebugProxyMap(
            isolate,
            Self::local_kId_859af,
            Some(<NamedDebugProxy<MemoriesProxy, 2>>::local_CreateTemplate_Isolate_ptr_1e5e2),
            make_map_non_extensible,
        );
        let object = Factory::NewFastOrSlowJSObjectFromMap_i32(
            Isolate::factory(isolate),
            object_map,
            0,
            allocation_type::kYoung,
            MaybeDirectHandle::<AllocationSite>::new_T_259::<AllocationSite>(DirectHandle::<AllocationSite>::null()),
            new_js_object_type::kMaybeEmbedderFieldsAndApiWrapper,
        );
        JSObject::SetEmbedderField_Tagged_Object(
            object.internal_op_arrow_const_e867b().op_arrow(),
            kProviderField as i32,
            Tagged_Object::new_TaggedImpl_1_usize(provider.internal_op_deref_const_6bcd5().base.base),
        );
        DirectHandle::<JSObject>::internal_new_T_674_f08ef(object)
    }

    #[inline]
    pub unsafe fn local_CreateTemplate_Isolate_ptr_9a9fd(
        isolate: *mut crate::include::v8_isolate::Isolate,
    ) -> Local<FunctionTemplate> {
        let templ = FunctionTemplate::New(
            isolate,
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        FunctionTemplate::SetClassName(
            Local::<FunctionTemplate>::op_arrow(&raw const templ),
            MaybeLocal::<crate::include::v8_primitive::String_>::ToLocalChecked(
                &mut crate::include::v8_primitive::String_::NewFromUtf8(
                    isolate,
                    *MemoriesProxy_kClassName.p(),
                    new_string_type::kNormal,
                    -1,
                ),
            ),
        );
        ObjectTemplate::SetInternalFieldCount(
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const templ),
            )),
            kFieldCount as i32,
        );
        ObjectTemplate::SetHandler_IndexedPropertyHandlerConfiguration_ref(
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const templ),
            )),
            &IndexedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandler(
                Some(Self::local_IndexedGetter_u32_PropertyCallbackInfo_Value_ref_7ab70),
                None,
                Some(Self::local_IndexedQuery_u32_PropertyCallbackInfo_Integer_ref_061f4),
                None,
                Some(<NamedDebugProxy<MemoriesProxy, 2>>::local_IndexedEnumerator_PropertyCallbackInfo_Array_ref_7c986),
                None,
                Some(Self::local_IndexedDescriptor_u32_PropertyCallbackInfo_Value_ref_b3602),
                Local::<Data>::new(),
                property_handler_flags::kHasNoSideEffect,
            ),
        );
        templ
    }

    #[inline]
    pub unsafe fn local_IndexedGetter_u32_PropertyCallbackInfo_Value_ref_7ab70(
        index: u32,
        info: *const PropertyCallbackInfo<Value>,
    ) -> Intercepted {
        let isolate = Self::GetIsolate::<
            Value,
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let provider = Self::GetProvider::<
            Value,
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        if index < MemoriesProxy::Count(isolate, provider) {
            let value = MemoriesProxy::Get(isolate, provider, index);
            ReturnValue::<Value>::Set_T::<Value>(
                &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                    { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
                >(info),
                Utils::ToLocal_DirectHandle_Object(value),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }

    #[inline]
    pub unsafe fn local_IndexedDescriptor_u32_PropertyCallbackInfo_Value_ref_b3602(
        index: u32,
        info: *const PropertyCallbackInfo<Value>,
    ) -> Intercepted {
        let isolate = Self::GetIsolate::<
            Value,
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let provider = Self::GetProvider::<
            Value,
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        if index < MemoriesProxy::Count(isolate, provider) {
            let mut descriptor = PropertyDescriptor::new();
            PropertyDescriptor::set_configurable(&raw mut descriptor, false);
            PropertyDescriptor::set_enumerable(&raw mut descriptor, true);
            PropertyDescriptor::set_writable(&raw mut descriptor, false);
            PropertyDescriptor::set_value(
                &raw mut descriptor,
                internal_Cast_T_SourceLocation_520_cef79::<Object, JSAny>(
                    MemoriesProxy::Get(isolate, provider, index),
                    SourceLocation::CurrentIfDebug(),
                ),
            );
            ReturnValue::<Value>::Set_T::<crate::include::v8_object::Object>(
                &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                    { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
                >(info),
                Utils::ToLocal_DirectHandle_JSObject(PropertyDescriptor::ToObject(&raw mut descriptor, isolate)),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }

    #[inline]
    pub unsafe fn local_IndexedQuery_u32_PropertyCallbackInfo_Integer_ref_061f4(
        index: u32,
        info: *const PropertyCallbackInfo<Integer>,
    ) -> Intercepted {
        if index
            < MemoriesProxy::Count(
                Self::GetIsolate::<
                    Integer,
                    { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
                >(info),
                Self::GetProvider::<
                    Integer,
                    { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kHolderIndex },
                    { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
                >(info),
            )
        {
            ReturnValue::<Integer>::Set_Integer(
                &mut PropertyCallbackInfo::<Integer>::GetReturnValue::<
                    { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kReturnValueIndex },
                >(info),
                Integer::New(
                    PropertyCallbackInfo::<Integer>::GetIsolate::<
                        { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
                    >(info),
                    DontDelete as i32 | ReadOnly as i32,
                ),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }
}

impl IndexedDebugProxy_StackProxy_6_FixedArray {
    pub const local_kId_f4498: DebugProxyId = 6;

    #[inline]
    pub unsafe fn local_Create_Isolate_ptr_DirectHandle_FixedArray_bool_3eae4(
        isolate: *mut Isolate,
        provider: DirectHandle<FixedArray>,
        make_map_non_extensible: bool,
    ) -> DirectHandle<JSObject> {
        let object_map = GetOrCreateDebugProxyMap(
            isolate,
            Self::local_kId_f4498,
            Some(Self::local_CreateTemplate_Isolate_ptr_44367),
            make_map_non_extensible,
        );
        let object = Factory::NewFastOrSlowJSObjectFromMap_i32(
            Isolate::factory(isolate),
            object_map,
            0,
            allocation_type::kYoung,
            MaybeDirectHandle::<AllocationSite>::new_T_259::<AllocationSite>(DirectHandle::<AllocationSite>::null()),
            new_js_object_type::kMaybeEmbedderFieldsAndApiWrapper,
        );
        JSObject::SetEmbedderField_Tagged_Object(
            object.internal_op_arrow_const_e867b().op_arrow(),
            kProviderField as i32,
            Tagged_Object::new_TaggedImpl_1_usize(provider.internal_op_deref_const_6bcd5().base.base),
        );
        DirectHandle::<JSObject>::internal_new_T_674_f08ef(object)
    }

    #[inline]
    pub unsafe fn local_CreateTemplate_Isolate_ptr_44367(
        isolate: *mut crate::include::v8_isolate::Isolate,
    ) -> Local<FunctionTemplate> {
        let templ = FunctionTemplate::New(
            isolate,
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        FunctionTemplate::SetClassName(
            Local::<FunctionTemplate>::op_arrow(&raw const templ),
            MaybeLocal::<crate::include::v8_primitive::String_>::ToLocalChecked(
                &mut crate::include::v8_primitive::String_::NewFromUtf8(
                    isolate,
                    *StackProxy_kClassName.p(),
                    new_string_type::kNormal,
                    -1,
                ),
            ),
        );
        ObjectTemplate::SetInternalFieldCount(
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const templ),
            )),
            kFieldCount as i32,
        );
        ObjectTemplate::SetHandler_IndexedPropertyHandlerConfiguration_ref(
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const templ),
            )),
            &IndexedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandler(
                Some(Self::local_IndexedGetter_u32_PropertyCallbackInfo_Value_ref_60db4),
                None,
                Some(Self::local_IndexedQuery_u32_PropertyCallbackInfo_Integer_ref_fbd32),
                None,
                Some(Self::local_IndexedEnumerator_PropertyCallbackInfo_Array_ref_0c843),
                None,
                Some(Self::local_IndexedDescriptor_u32_PropertyCallbackInfo_Value_ref_7aa7c),
                Local::<Data>::new(),
                property_handler_flags::kHasNoSideEffect,
            ),
        );
        templ
    }

    #[inline]
    pub unsafe fn local_IndexedGetter_u32_PropertyCallbackInfo_Value_ref_60db4(
        index: u32,
        info: *const PropertyCallbackInfo<Value>,
    ) -> Intercepted {
        let isolate = Self::GetIsolate::<
            Value,
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let provider = Self::GetProvider::<
            Value,
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        if index < StackProxy::Count(isolate, provider) {
            let value = StackProxy::Get(isolate, provider, index);
            ReturnValue::<Value>::Set_T::<Value>(
                &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                    { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
                >(info),
                Utils::ToLocal_DirectHandle_Object(value),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }

    #[inline]
    pub unsafe fn local_IndexedDescriptor_u32_PropertyCallbackInfo_Value_ref_7aa7c(
        index: u32,
        info: *const PropertyCallbackInfo<Value>,
    ) -> Intercepted {
        let isolate = Self::GetIsolate::<
            Value,
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let provider = Self::GetProvider::<
            Value,
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        if index < StackProxy::Count(isolate, provider) {
            let mut descriptor = PropertyDescriptor::new();
            PropertyDescriptor::set_configurable(&raw mut descriptor, false);
            PropertyDescriptor::set_enumerable(&raw mut descriptor, true);
            PropertyDescriptor::set_writable(&raw mut descriptor, false);
            PropertyDescriptor::set_value(
                &raw mut descriptor,
                internal_Cast_T_SourceLocation_520_cef79::<Object, JSAny>(
                    StackProxy::Get(isolate, provider, index),
                    SourceLocation::CurrentIfDebug(),
                ),
            );
            ReturnValue::<Value>::Set_T::<crate::include::v8_object::Object>(
                &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                    { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
                >(info),
                Utils::ToLocal_DirectHandle_JSObject(PropertyDescriptor::ToObject(&raw mut descriptor, isolate)),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }

    #[inline]
    pub unsafe fn local_IndexedQuery_u32_PropertyCallbackInfo_Integer_ref_fbd32(
        index: u32,
        info: *const PropertyCallbackInfo<Integer>,
    ) -> Intercepted {
        if index
            < StackProxy::Count(
                Self::GetIsolate::<
                    Integer,
                    { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
                >(info),
                Self::GetProvider::<
                    Integer,
                    { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kHolderIndex },
                    { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
                >(info),
            )
        {
            ReturnValue::<Integer>::Set_Integer(
                &mut PropertyCallbackInfo::<Integer>::GetReturnValue::<
                    { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kReturnValueIndex },
                >(info),
                Integer::New(
                    PropertyCallbackInfo::<Integer>::GetIsolate::<
                        { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
                    >(info),
                    DontDelete as i32 | ReadOnly as i32,
                ),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }

    #[inline]
    pub unsafe fn local_IndexedEnumerator_PropertyCallbackInfo_Array_ref_0c843(
        info: *const PropertyCallbackInfo<Array>,
    ) {
        let isolate = Self::GetIsolate::<
            Array,
            { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
        >(info);
        let count = StackProxy::Count(
            isolate,
            Self::GetProvider::<
                Array,
                { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kHolderIndex },
                { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
            >(info),
        );
        let indices = FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            count,
            allocation_type::kYoung,
            AllocationHint::new(),
        );
        for index in 0..count {
            <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
                indices.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                index,
                Smi::FromInt(index as i32),
            );
        }
        ReturnValue::<Array>::Set_T::<Array>(
            &mut PropertyCallbackInfo::<Array>::GetReturnValue::<
                { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kReturnValueIndex },
            >(info),
            Utils::ToLocal_Handle_JSArray(Factory::NewJSArrayWithElements(
                Isolate::factory(isolate),
                DirectHandle::<FixedArrayBase>::internal_new_T_674_84c5b::<FixedArray>(indices),
                PACKED_SMI_ELEMENTS,
                allocation_type::kYoung,
            )),
        );
    }
}

impl IndexedDebugProxy_TablesProxy_3_WasmInstanceObject {
    pub const local_kId_f29ab: DebugProxyId = 3;

    #[inline]
    pub unsafe fn local_Create_Isolate_ptr_DirectHandle_WasmInstanceObject_boo_3411f(
        isolate: *mut Isolate,
        provider: DirectHandle<WasmInstanceObject>,
        make_map_non_extensible: bool,
    ) -> DirectHandle<JSObject> {
        let object_map = GetOrCreateDebugProxyMap(
            isolate,
            Self::local_kId_f29ab,
            Some(<NamedDebugProxy<TablesProxy, 3>>::local_CreateTemplate_Isolate_ptr_935dd),
            make_map_non_extensible,
        );
        let object = Factory::NewFastOrSlowJSObjectFromMap_i32(
            Isolate::factory(isolate),
            object_map,
            0,
            allocation_type::kYoung,
            MaybeDirectHandle::<AllocationSite>::new_T_259::<AllocationSite>(DirectHandle::<AllocationSite>::null()),
            new_js_object_type::kMaybeEmbedderFieldsAndApiWrapper,
        );
        JSObject::SetEmbedderField_Tagged_Object(
            object.internal_op_arrow_const_e867b().op_arrow(),
            kProviderField as i32,
            Tagged_Object::new_TaggedImpl_1_usize(provider.internal_op_deref_const_6bcd5().base.base),
        );
        DirectHandle::<JSObject>::internal_new_T_674_f08ef(object)
    }

    #[inline]
    pub unsafe fn local_CreateTemplate_Isolate_ptr_55bed(
        isolate: *mut crate::include::v8_isolate::Isolate,
    ) -> Local<FunctionTemplate> {
        let templ = FunctionTemplate::New(
            isolate,
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        FunctionTemplate::SetClassName(
            Local::<FunctionTemplate>::op_arrow(&raw const templ),
            MaybeLocal::<crate::include::v8_primitive::String_>::ToLocalChecked(
                &mut crate::include::v8_primitive::String_::NewFromUtf8(
                    isolate,
                    *TablesProxy_kClassName.p(),
                    new_string_type::kNormal,
                    -1,
                ),
            ),
        );
        ObjectTemplate::SetInternalFieldCount(
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const templ),
            )),
            kFieldCount as i32,
        );
        ObjectTemplate::SetHandler_IndexedPropertyHandlerConfiguration_ref(
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const templ),
            )),
            &IndexedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandler(
                Some(Self::local_IndexedGetter_u32_PropertyCallbackInfo_Value_ref_4f544),
                None,
                Some(Self::local_IndexedQuery_u32_PropertyCallbackInfo_Integer_ref_70d01),
                None,
                Some(<NamedDebugProxy<TablesProxy, 3>>::local_IndexedEnumerator_PropertyCallbackInfo_Array_ref_6ad5c),
                None,
                Some(Self::local_IndexedDescriptor_u32_PropertyCallbackInfo_Value_ref_d0125),
                Local::<Data>::new(),
                property_handler_flags::kHasNoSideEffect,
            ),
        );
        templ
    }

    #[inline]
    pub unsafe fn local_IndexedGetter_u32_PropertyCallbackInfo_Value_ref_4f544(
        index: u32,
        info: *const PropertyCallbackInfo<Value>,
    ) -> Intercepted {
        let isolate = Self::GetIsolate::<
            Value,
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let provider = Self::GetProvider::<
            Value,
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        if index < TablesProxy::Count(isolate, provider) {
            let value = TablesProxy::Get(isolate, provider, index);
            ReturnValue::<Value>::Set_T::<Value>(
                &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                    { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
                >(info),
                Utils::ToLocal_DirectHandle_Object(value),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }

    #[inline]
    pub unsafe fn local_IndexedDescriptor_u32_PropertyCallbackInfo_Value_ref_d0125(
        index: u32,
        info: *const PropertyCallbackInfo<Value>,
    ) -> Intercepted {
        let isolate = Self::GetIsolate::<
            Value,
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let provider = Self::GetProvider::<
            Value,
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        if index < TablesProxy::Count(isolate, provider) {
            let mut descriptor = PropertyDescriptor::new();
            PropertyDescriptor::set_configurable(&raw mut descriptor, false);
            PropertyDescriptor::set_enumerable(&raw mut descriptor, true);
            PropertyDescriptor::set_writable(&raw mut descriptor, false);
            PropertyDescriptor::set_value(
                &raw mut descriptor,
                internal_Cast_T_SourceLocation_520_cef79::<Object, JSAny>(
                    TablesProxy::Get(isolate, provider, index),
                    SourceLocation::CurrentIfDebug(),
                ),
            );
            ReturnValue::<Value>::Set_T::<crate::include::v8_object::Object>(
                &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                    { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
                >(info),
                Utils::ToLocal_DirectHandle_JSObject(PropertyDescriptor::ToObject(&raw mut descriptor, isolate)),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }

    #[inline]
    pub unsafe fn local_IndexedQuery_u32_PropertyCallbackInfo_Integer_ref_70d01(
        index: u32,
        info: *const PropertyCallbackInfo<Integer>,
    ) -> Intercepted {
        if index
            < TablesProxy::Count(
                Self::GetIsolate::<
                    Integer,
                    { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
                >(info),
                Self::GetProvider::<
                    Integer,
                    { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kHolderIndex },
                    { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
                >(info),
            )
        {
            ReturnValue::<Integer>::Set_Integer(
                &mut PropertyCallbackInfo::<Integer>::GetReturnValue::<
                    { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kReturnValueIndex },
                >(info),
                Integer::New(
                    PropertyCallbackInfo::<Integer>::GetIsolate::<
                        { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
                    >(info),
                    DontDelete as i32 | ReadOnly as i32,
                ),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }
}

impl IndexedDebugProxy_ArrayProxy_9_WasmArray {
    pub const local_kId_c44e3: DebugProxyId = 9;

    #[inline]
    pub unsafe fn Create(
        isolate: *mut Isolate,
        provider: DirectHandle<WasmArray>,
        make_map_non_extensible: bool,
    ) -> DirectHandle<JSObject> {
        let object_map = GetOrCreateDebugProxyMap(
            isolate,
            Self::local_kId_c44e3,
            Some(ArrayProxy::CreateTemplate),
            make_map_non_extensible,
        );
        let object = Factory::NewFastOrSlowJSObjectFromMap_i32(
            Isolate::factory(isolate),
            object_map,
            0,
            allocation_type::kYoung,
            MaybeDirectHandle::<AllocationSite>::new_T_259::<AllocationSite>(DirectHandle::<AllocationSite>::null()),
            new_js_object_type::kMaybeEmbedderFieldsAndApiWrapper,
        );
        JSObject::SetEmbedderField_Tagged_Object(
            object.internal_op_arrow_const_e867b().op_arrow(),
            kProviderField as i32,
            Tagged_Object::new_TaggedImpl_1_usize(provider.internal_op_deref_const_6bcd5().base.base),
        );
        DirectHandle::<JSObject>::internal_new_T_674_f08ef(object)
    }

    #[inline]
    pub unsafe fn local_CreateTemplate_Isolate_ptr_8e4cb(
        isolate: *mut crate::include::v8_isolate::Isolate,
    ) -> Local<FunctionTemplate> {
        let templ = FunctionTemplate::New(
            isolate,
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        FunctionTemplate::SetClassName(
            Local::<FunctionTemplate>::op_arrow(&raw const templ),
            MaybeLocal::<crate::include::v8_primitive::String_>::ToLocalChecked(
                &mut crate::include::v8_primitive::String_::NewFromUtf8(
                    isolate,
                    *ArrayProxy_kClassName.p(),
                    new_string_type::kNormal,
                    -1,
                ),
            ),
        );
        ObjectTemplate::SetInternalFieldCount(
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const templ),
            )),
            kFieldCount as i32,
        );
        ObjectTemplate::SetHandler_IndexedPropertyHandlerConfiguration_ref(
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const templ),
            )),
            &IndexedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandler(
                Some(Self::local_IndexedGetter_u32_PropertyCallbackInfo_Value_ref_14e73),
                None,
                Some(Self::local_IndexedQuery_u32_PropertyCallbackInfo_Integer_ref_2d874),
                None,
                Some(Self::local_IndexedEnumerator_PropertyCallbackInfo_Array_ref_f7492),
                None,
                Some(Self::local_IndexedDescriptor_u32_PropertyCallbackInfo_Value_ref_27481),
                Local::<Data>::new(),
                property_handler_flags::kHasNoSideEffect,
            ),
        );
        templ
    }

    #[inline]
    pub unsafe fn local_IndexedGetter_u32_PropertyCallbackInfo_Value_ref_14e73(
        index: u32,
        info: *const PropertyCallbackInfo<Value>,
    ) -> Intercepted {
        let isolate = Self::GetIsolate::<
            Value,
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let provider = Self::GetProvider::<
            Value,
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        if index < ArrayProxy::Count(isolate, provider) {
            let value = ArrayProxy::Get(isolate, provider, index);
            ReturnValue::<Value>::Set_T::<Value>(
                &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                    { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
                >(info),
                Utils::ToLocal_DirectHandle_Object(value),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }

    #[inline]
    pub unsafe fn local_IndexedDescriptor_u32_PropertyCallbackInfo_Value_ref_27481(
        index: u32,
        info: *const PropertyCallbackInfo<Value>,
    ) -> Intercepted {
        let isolate = Self::GetIsolate::<
            Value,
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let provider = Self::GetProvider::<
            Value,
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        if index < ArrayProxy::Count(isolate, provider) {
            let mut descriptor = PropertyDescriptor::new();
            PropertyDescriptor::set_configurable(&raw mut descriptor, false);
            PropertyDescriptor::set_enumerable(&raw mut descriptor, true);
            PropertyDescriptor::set_writable(&raw mut descriptor, false);
            PropertyDescriptor::set_value(
                &raw mut descriptor,
                internal_Cast_T_SourceLocation_520_cef79::<Object, JSAny>(
                    ArrayProxy::Get(isolate, provider, index),
                    SourceLocation::CurrentIfDebug(),
                ),
            );
            ReturnValue::<Value>::Set_T::<crate::include::v8_object::Object>(
                &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                    { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
                >(info),
                Utils::ToLocal_DirectHandle_JSObject(PropertyDescriptor::ToObject(&raw mut descriptor, isolate)),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }

    #[inline]
    pub unsafe fn local_IndexedQuery_u32_PropertyCallbackInfo_Integer_ref_2d874(
        index: u32,
        info: *const PropertyCallbackInfo<Integer>,
    ) -> Intercepted {
        if index
            < ArrayProxy::Count(
                Self::GetIsolate::<
                    Integer,
                    { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
                >(info),
                Self::GetProvider::<
                    Integer,
                    { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kHolderIndex },
                    { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
                >(info),
            )
        {
            ReturnValue::<Integer>::Set_Integer(
                &mut PropertyCallbackInfo::<Integer>::GetReturnValue::<
                    { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kReturnValueIndex },
                >(info),
                Integer::New(
                    PropertyCallbackInfo::<Integer>::GetIsolate::<
                        { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
                    >(info),
                    DontDelete as i32 | ReadOnly as i32,
                ),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }

    #[inline]
    pub unsafe fn local_IndexedEnumerator_PropertyCallbackInfo_Array_ref_f7492(
        info: *const PropertyCallbackInfo<Array>,
    ) {
        let isolate = Self::GetIsolate::<
            Array,
            { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
        >(info);
        let count = ArrayProxy::Count(
            isolate,
            Self::GetProvider::<
                Array,
                { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kHolderIndex },
                { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
            >(info),
        );
        let indices = FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            count,
            allocation_type::kYoung,
            AllocationHint::new(),
        );
        for index in 0..count {
            <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
                indices.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                index,
                Smi::FromInt(index as i32),
            );
        }
        ReturnValue::<Array>::Set_T::<Array>(
            &mut PropertyCallbackInfo::<Array>::GetReturnValue::<
                { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kReturnValueIndex },
            >(info),
            Utils::ToLocal_Handle_JSArray(Factory::NewJSArrayWithElements(
                Isolate::factory(isolate),
                DirectHandle::<FixedArrayBase>::internal_new_T_674_84c5b::<FixedArray>(indices),
                PACKED_SMI_ELEMENTS,
                allocation_type::kYoung,
            )),
        );
    }
}

impl IndexedDebugProxy_CustomMapProxy_8_WasmCustomMap {
    pub const local_kId_361ac: DebugProxyId = 8;

    #[inline]
    pub unsafe fn Create_DirectHandle_WasmCustomMap(
        isolate: *mut Isolate,
        provider: DirectHandle<WasmCustomMap>,
        make_map_non_extensible: bool,
    ) -> DirectHandle<JSObject> {
        let object_map = GetOrCreateDebugProxyMap(
            isolate,
            Self::local_kId_361ac,
            Some(NamedDebugProxy_CustomMapProxy_8_WasmCustomMap::local_CreateTemplate_Isolate_ptr_e1423),
            make_map_non_extensible,
        );
        let object = Factory::NewFastOrSlowJSObjectFromMap_i32(
            Isolate::factory(isolate),
            object_map,
            0,
            allocation_type::kYoung,
            MaybeDirectHandle::<AllocationSite>::new_T_259::<AllocationSite>(DirectHandle::<AllocationSite>::null()),
            new_js_object_type::kMaybeEmbedderFieldsAndApiWrapper,
        );
        JSObject::SetEmbedderField_Tagged_Object(
            object.internal_op_arrow_const_e867b().op_arrow(),
            kProviderField as i32,
            Tagged_Object::new_TaggedImpl_1_usize(provider.internal_op_deref_const_6bcd5().base.base),
        );
        DirectHandle::<JSObject>::internal_new_T_674_f08ef(object)
    }

    #[inline]
    pub unsafe fn local_CreateTemplate_Isolate_ptr_aaaa2(
        isolate: *mut crate::include::v8_isolate::Isolate,
    ) -> Local<FunctionTemplate> {
        let templ = FunctionTemplate::New(
            isolate,
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        FunctionTemplate::SetClassName(
            Local::<FunctionTemplate>::op_arrow(&raw const templ),
            MaybeLocal::<crate::include::v8_primitive::String_>::ToLocalChecked(
                &mut crate::include::v8_primitive::String_::NewFromUtf8(
                    isolate,
                    *StructProxyImpl_kClassName.p(),
                    new_string_type::kNormal,
                    -1,
                ),
            ),
        );
        ObjectTemplate::SetInternalFieldCount(
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const templ),
            )),
            kFieldCount as i32,
        );
        ObjectTemplate::SetHandler_IndexedPropertyHandlerConfiguration_ref(Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(&raw const templ))), &IndexedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandler(Some(Self::local_IndexedGetter_u32_PropertyCallbackInfo_Value_ref_d78a1), None, Some(Self::local_IndexedQuery_u32_PropertyCallbackInfo_Integer_ref_add04), None, Some(NamedDebugProxy_CustomMapProxy_8_WasmCustomMap::local_IndexedEnumerator_PropertyCallbackInfo_Array_ref_9c130), None, Some(Self::local_IndexedDescriptor_u32_PropertyCallbackInfo_Value_ref_e3248), Local::<Data>::new(), property_handler_flags::kHasNoSideEffect));
        templ
    }

    #[inline]
    pub unsafe fn local_IndexedGetter_u32_PropertyCallbackInfo_Value_ref_d78a1(
        index: u32,
        info: *const PropertyCallbackInfo<Value>,
    ) -> Intercepted {
        let isolate = Self::GetIsolate::<
            Value,
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let provider = Self::GetProvider::<
            Value,
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        if index < StructProxyImpl_CustomMapProxy_8_WasmCustomMap::Count(isolate, provider) {
            let value = StructProxyImpl_CustomMapProxy_8_WasmCustomMap::Get_DirectHandle_WasmCustomMap(
                isolate, provider, index,
            );
            ReturnValue::<Value>::Set_T::<Value>(
                &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                    { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
                >(info),
                Utils::ToLocal_DirectHandle_Object(value),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }

    #[inline]
    pub unsafe fn local_IndexedDescriptor_u32_PropertyCallbackInfo_Value_ref_e3248(
        index: u32,
        info: *const PropertyCallbackInfo<Value>,
    ) -> Intercepted {
        let isolate = Self::GetIsolate::<
            Value,
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let provider = Self::GetProvider::<
            Value,
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        if index < StructProxyImpl_CustomMapProxy_8_WasmCustomMap::Count(isolate, provider) {
            let mut descriptor = PropertyDescriptor::new();
            PropertyDescriptor::set_configurable(&raw mut descriptor, false);
            PropertyDescriptor::set_enumerable(&raw mut descriptor, true);
            PropertyDescriptor::set_writable(&raw mut descriptor, false);
            PropertyDescriptor::set_value(
                &raw mut descriptor,
                internal_Cast_T_SourceLocation_520_cef79::<Object, JSAny>(
                    StructProxyImpl_CustomMapProxy_8_WasmCustomMap::Get_DirectHandle_WasmCustomMap(
                        isolate, provider, index,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
            );
            ReturnValue::<Value>::Set_T::<crate::include::v8_object::Object>(
                &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                    { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
                >(info),
                Utils::ToLocal_DirectHandle_JSObject(PropertyDescriptor::ToObject(&raw mut descriptor, isolate)),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }

    #[inline]
    pub unsafe fn local_IndexedQuery_u32_PropertyCallbackInfo_Integer_ref_add04(
        index: u32,
        info: *const PropertyCallbackInfo<Integer>,
    ) -> Intercepted {
        if index
            < StructProxyImpl_CustomMapProxy_8_WasmCustomMap::Count(
                Self::GetIsolate::<
                    Integer,
                    { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
                >(info),
                Self::GetProvider::<
                    Integer,
                    { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kHolderIndex },
                    { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
                >(info),
            )
        {
            ReturnValue::<Integer>::Set_Integer(
                &mut PropertyCallbackInfo::<Integer>::GetReturnValue::<
                    { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kReturnValueIndex },
                >(info),
                Integer::New(
                    PropertyCallbackInfo::<Integer>::GetIsolate::<
                        { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
                    >(info),
                    DontDelete as i32 | ReadOnly as i32,
                ),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }
}

impl IndexedDebugProxy_StructProxy_7_WasmStruct {
    pub const local_kId_51cb2: DebugProxyId = 7;

    #[inline]
    pub unsafe fn Create_DirectHandle_WasmStruct(
        isolate: *mut Isolate,
        provider: DirectHandle<WasmStruct>,
        make_map_non_extensible: bool,
    ) -> DirectHandle<JSObject> {
        let object_map = GetOrCreateDebugProxyMap(
            isolate,
            Self::local_kId_51cb2,
            Some(NamedDebugProxy_StructProxy_7_WasmStruct::local_CreateTemplate_Isolate_ptr_d81fb),
            make_map_non_extensible,
        );
        let object = Factory::NewFastOrSlowJSObjectFromMap_i32(
            Isolate::factory(isolate),
            object_map,
            0,
            allocation_type::kYoung,
            MaybeDirectHandle::<AllocationSite>::new_T_259::<AllocationSite>(DirectHandle::<AllocationSite>::null()),
            new_js_object_type::kMaybeEmbedderFieldsAndApiWrapper,
        );
        JSObject::SetEmbedderField_Tagged_Object(
            object.internal_op_arrow_const_e867b().op_arrow(),
            kProviderField as i32,
            Tagged_Object::new_TaggedImpl_1_usize(provider.internal_op_deref_const_6bcd5().base.base),
        );
        DirectHandle::<JSObject>::internal_new_T_674_f08ef(object)
    }

    #[inline]
    pub unsafe fn local_CreateTemplate_Isolate_ptr_651dc(
        isolate: *mut crate::include::v8_isolate::Isolate,
    ) -> Local<FunctionTemplate> {
        let templ = FunctionTemplate::New(
            isolate,
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        FunctionTemplate::SetClassName(
            Local::<FunctionTemplate>::op_arrow(&raw const templ),
            MaybeLocal::<crate::include::v8_primitive::String_>::ToLocalChecked(
                &mut crate::include::v8_primitive::String_::NewFromUtf8(
                    isolate,
                    *StructProxyImpl_kClassName.p(),
                    new_string_type::kNormal,
                    -1,
                ),
            ),
        );
        ObjectTemplate::SetInternalFieldCount(
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const templ),
            )),
            kFieldCount as i32,
        );
        ObjectTemplate::SetHandler_IndexedPropertyHandlerConfiguration_ref(Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(&raw const templ))), &IndexedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandler(Some(Self::local_IndexedGetter_u32_PropertyCallbackInfo_Value_ref_08abf), None, Some(Self::local_IndexedQuery_u32_PropertyCallbackInfo_Integer_ref_778d6), None, Some(NamedDebugProxy_StructProxy_7_WasmStruct::local_IndexedEnumerator_PropertyCallbackInfo_Array_ref_9ea38), None, Some(Self::local_IndexedDescriptor_u32_PropertyCallbackInfo_Value_ref_000a2), Local::<Data>::new(), property_handler_flags::kHasNoSideEffect));
        templ
    }

    #[inline]
    pub unsafe fn local_IndexedGetter_u32_PropertyCallbackInfo_Value_ref_08abf(
        index: u32,
        info: *const PropertyCallbackInfo<Value>,
    ) -> Intercepted {
        let isolate = Self::GetIsolate::<
            Value,
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let provider = Self::GetProvider::<
            Value,
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        if index < StructProxyImpl_StructProxy_7_WasmStruct::Count(isolate, provider) {
            let value = StructProxyImpl_StructProxy_7_WasmStruct::Get(isolate, provider, index);
            ReturnValue::<Value>::Set_T::<Value>(
                &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                    { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
                >(info),
                Utils::ToLocal_DirectHandle_Object(value),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }

    #[inline]
    pub unsafe fn local_IndexedDescriptor_u32_PropertyCallbackInfo_Value_ref_000a2(
        index: u32,
        info: *const PropertyCallbackInfo<Value>,
    ) -> Intercepted {
        let isolate = Self::GetIsolate::<
            Value,
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let provider = Self::GetProvider::<
            Value,
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        if index < StructProxyImpl_StructProxy_7_WasmStruct::Count(isolate, provider) {
            let mut descriptor = PropertyDescriptor::new();
            PropertyDescriptor::set_configurable(&raw mut descriptor, false);
            PropertyDescriptor::set_enumerable(&raw mut descriptor, true);
            PropertyDescriptor::set_writable(&raw mut descriptor, false);
            PropertyDescriptor::set_value(
                &raw mut descriptor,
                internal_Cast_T_SourceLocation_520_cef79::<Object, JSAny>(
                    StructProxyImpl_StructProxy_7_WasmStruct::Get(isolate, provider, index),
                    SourceLocation::CurrentIfDebug(),
                ),
            );
            ReturnValue::<Value>::Set_T::<crate::include::v8_object::Object>(
                &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                    { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
                >(info),
                Utils::ToLocal_DirectHandle_JSObject(PropertyDescriptor::ToObject(&raw mut descriptor, isolate)),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }

    #[inline]
    pub unsafe fn local_IndexedQuery_u32_PropertyCallbackInfo_Integer_ref_778d6(
        index: u32,
        info: *const PropertyCallbackInfo<Integer>,
    ) -> Intercepted {
        if index
            < StructProxyImpl_StructProxy_7_WasmStruct::Count(
                Self::GetIsolate::<
                    Integer,
                    { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
                >(info),
                Self::GetProvider::<
                    Integer,
                    { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kHolderIndex },
                    { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
                >(info),
            )
        {
            ReturnValue::<Integer>::Set_Integer(
                &mut PropertyCallbackInfo::<Integer>::GetReturnValue::<
                    { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kReturnValueIndex },
                >(info),
                Integer::New(
                    PropertyCallbackInfo::<Integer>::GetIsolate::<
                        { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
                    >(info),
                    DontDelete as i32 | ReadOnly as i32,
                ),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }
}

pub type IndexedDebugProxy_Enum = u32;
pub const kProviderField: IndexedDebugProxy_Enum = 0;
pub const kFieldCount: IndexedDebugProxy_Enum = 1;

impl<T: Copy, const ID: u32, Provider: Copy> IndexedDebugProxy<T, ID, Provider> {
    #[inline]
    pub unsafe fn GetIsolate<V: Copy, const N: u32>(info: *const PropertyCallbackInfo<V>) -> *mut Isolate {
        PropertyCallbackInfo::<V>::GetIsolate::<N>(info) as *mut Isolate
    }

    #[inline]
    pub unsafe fn GetHolder<V: Copy, const N: u32>(info: *const PropertyCallbackInfo<V>) -> DirectHandle<JSObject> {
        DirectHandle::<JSObject>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
            JSReceiver,
            JSObject,
        >(
            Utils::OpenHandle_Object_ptr(
                Local::<crate::include::v8_object::Object>::op_deref(&PropertyCallbackInfo::<V>::Holder::<N>(info)),
                false,
            ),
            SourceLocation::CurrentIfDebug(),
        ))
    }

    #[inline]
    pub unsafe fn GetProvider_DirectHandle_JSObject(
        holder: DirectHandle<JSObject>,
        isolate: *mut Isolate,
    ) -> DirectHandle<Provider> {
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Provider>(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<Provider>(
                JSObject::GetEmbedderField(
                    holder.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    kProviderField as i32,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        )
    }

    #[inline]
    pub unsafe fn GetProvider<V: Copy, const N: u32, const M: u32>(
        info: *const PropertyCallbackInfo<V>,
    ) -> DirectHandle<Provider> {
        Self::GetProvider_DirectHandle_JSObject(Self::GetHolder::<V, N>(info), Self::GetIsolate::<V, M>(info))
    }
}

/// Extends |IndexedDebugProxy| with named access, where the names are computed
/// on-demand, and all names are assumed to start with a dollar char ($). This
/// is important in order to scale to Wasm modules with hundreds of thousands
/// of functions in them.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamedDebugProxy<T, const ID: u32, Provider = WasmInstanceObject> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(T, Provider)>,
}

pub type NamedDebugProxy_LocalsProxy_5_FixedArray = NamedDebugProxy<LocalsProxy, 5, FixedArray>;

pub type NamedDebugProxy_CustomMapProxy_8_WasmCustomMap = NamedDebugProxy<CustomMapProxy, 8, WasmCustomMap>;

pub type NamedDebugProxy_StructProxy_7_WasmStruct = NamedDebugProxy<StructProxy, 7, WasmStruct>;

impl NamedDebugProxy<FunctionsProxy, 0> {
    #[inline]
    pub unsafe fn local_CreateTemplate_Isolate_ptr_4be11(
        isolate: *mut crate::include::v8_isolate::Isolate,
    ) -> Local<FunctionTemplate> {
        let templ = IndexedDebugProxy_FunctionsProxy_0_e7f0::local_CreateTemplate_Isolate_ptr_7d585(isolate);
        ObjectTemplate::SetHandler(
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const templ),
            )),
            &NamedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandler(
                Some(Self::local_NamedGetter_plain_Local_Name_PropertyCallbackInfo_Value_ref_e2235),
                None,
                Some(Self::local_NamedQuery_plain_Local_Name_PropertyCallbackInfo_Integer_ref_edc42),
                None,
                Some(Self::local_NamedEnumerator_PropertyCallbackInfo_Array_ref_84520),
                None,
                Some(Self::local_NamedDescriptor_plain_Local_Name_PropertyCallbackInfo_Value_ref_d417f),
                Local::<Data>::new(),
                property_handler_flags::kHasNoSideEffect,
            ),
        );
        templ
    }

    #[inline]
    pub unsafe fn local_IndexedEnumerator_PropertyCallbackInfo_Array_ref_d546c(
        info: *const PropertyCallbackInfo<Array>,
    ) {
        ReturnValue::<Array>::Set_T::<Array>(
            &mut PropertyCallbackInfo::<Array>::GetReturnValue::<
                { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kReturnValueIndex },
            >(info),
            Array::New(
                PropertyCallbackInfo::<Array>::GetIsolate::<
                    { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
                >(info),
                0,
            ),
        );
    }

    #[inline]
    pub unsafe fn local_GetNameTable_DirectHandle_JSObject_Isolate_ptr_a645d(
        holder: DirectHandle<JSObject>,
        isolate: *mut Isolate,
    ) -> DirectHandle<NameDictionary> {
        let symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_wasm_debug_proxy_names_symbol_17de0(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        );
        let table_or_undefined = DirectHandle::<Object>::internal_new_T_674_f08ef(
            JSReceiver::GetProperty_DirectHandle_Name(
                isolate,
                DirectHandle::<JSReceiver>::new_T_669::<JSObject>(holder),
                DirectHandle::<Name>::new_T_669::<Symbol>(symbol),
            )
            .ToHandleChecked(),
        );
        if !IsUndefined(table_or_undefined.internal_op_deref_const_1a7e3()) {
            return internal_Cast_T_SourceLocation_520_cef79::<Object, NameDictionary>(
                table_or_undefined,
                SourceLocation::CurrentIfDebug(),
            );
        }
        let provider = IndexedDebugProxy_FunctionsProxy_0_e7f0::GetProvider_DirectHandle_JSObject(holder, isolate);
        let count = FunctionsProxy::Count(isolate, provider);
        let mut table =
            NameDictionary::New_Isolate(isolate, count as i32, allocation_type::kYoung, USE_DEFAULT_MINIMUM_CAPACITY);
        for index in 0..count {
            let _scope = rt::scoped(HandleScope::new(isolate));
            let key = FunctionsProxy::GetName(isolate, provider, index);
            if HashTable::<NameDictionary, NameDictionaryShape>::FindEntry_DirectHandle_Name::<
                { NameDictionaryShape::kMatchNeedsHoleCheck },
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
            >(
                table.internal_op_arrow_const_e867b().op_arrow() as *mut HashTable<NameDictionary, NameDictionaryShape>,
                isolate,
                DirectHandle::<Name>::new_T_669::<String_>(key),
            )
            .is_found()
            {
                continue;
            }
            let value = DirectHandle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(index as i32), isolate);
            table = BaseNameDictionary::<NameDictionary, NameDictionaryShape>::Add_Handle(
                isolate,
                table,
                DirectHandle::<Name>::new_T_669::<String_>(key),
                DirectHandle::<Object>::new_T_669::<Smi>(value),
                PropertyDetails::Empty(property_cell_type::kNoCell),
                std::ptr::null_mut::<InternalIndex>(),
            )
            .ToHandleChecked();
        }
        Object::SetProperty_Isolate_ptr(
            isolate,
            DirectHandle::<JSAny>::new_T_669::<JSObject>(holder),
            DirectHandle::<Name>::new_T_669::<Symbol>(symbol),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<NameDictionary>(table),
            store_origin::kMaybeKeyed,
            v8_Nothing_135_f3b17(),
        )
        .Check();
        DirectHandle::<NameDictionary>::internal_new_T_674_f08ef(table)
    }

    #[inline]
    pub unsafe fn local_NamedGetter_Local_Name_PropertyCallbackInfo_Value_ref_1ccf7(
        name: Local<crate::include::v8_primitive::Name>,
        info: *const PropertyCallbackInfo<Value>,
    ) -> Intercepted {
        let mut index = Self::local_FindName_Local_Name_T_264_98e1b::<
            Value,
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
        >(name, info);
        if index.__Cr_to_bool_const_b2e93() {
            return IndexedDebugProxy_FunctionsProxy_0_e7f0::local_IndexedGetter_u32_PropertyCallbackInfo_Value_ref_5bf3f(*__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut index), info);
        }
        intercepted::kNo
    }

    pub unsafe fn local_NamedGetter_plain_Local_Name_PropertyCallbackInfo_Value_ref_e2235(
        p0: usize,
        p1: *const PropertyCallbackInfo<Value>,
    ) -> Intercepted {
        Self::local_NamedGetter_Local_Name_PropertyCallbackInfo_Value_ref_1ccf7(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn local_NamedQuery_Local_Name_PropertyCallbackInfo_Integer_ref_4407b(
        name: Local<crate::include::v8_primitive::Name>,
        info: *const PropertyCallbackInfo<Integer>,
    ) -> Intercepted {
        let mut index = Self::local_FindName_Local_Name_T_264_98e1b::<
            Integer,
            { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
            { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kHolderIndex },
        >(name, info);
        if index.__Cr_to_bool_const_b2e93() {
            return IndexedDebugProxy_FunctionsProxy_0_e7f0::local_IndexedQuery_u32_PropertyCallbackInfo_Integer_ref_15c4a(*__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut index), info);
        }
        intercepted::kNo
    }

    pub unsafe fn local_NamedQuery_plain_Local_Name_PropertyCallbackInfo_Integer_ref_edc42(
        p0: usize,
        p1: *const PropertyCallbackInfo<Integer>,
    ) -> Intercepted {
        Self::local_NamedQuery_Local_Name_PropertyCallbackInfo_Integer_ref_4407b(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn local_NamedDescriptor_Local_Name_PropertyCallbackInfo_Value_ref_c6be4(
        name: Local<crate::include::v8_primitive::Name>,
        info: *const PropertyCallbackInfo<Value>,
    ) -> Intercepted {
        let mut index = Self::local_FindName_Local_Name_T_264_98e1b::<
            Value,
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
        >(name, info);
        if index.__Cr_to_bool_const_b2e93() {
            return IndexedDebugProxy_FunctionsProxy_0_e7f0::local_IndexedDescriptor_u32_PropertyCallbackInfo_Value_ref_c376f(*__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut index), info);
        }
        intercepted::kNo
    }

    pub unsafe fn local_NamedDescriptor_plain_Local_Name_PropertyCallbackInfo_Value_ref_d417f(
        p0: usize,
        p1: *const PropertyCallbackInfo<Value>,
    ) -> Intercepted {
        Self::local_NamedDescriptor_Local_Name_PropertyCallbackInfo_Value_ref_c6be4(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn local_NamedEnumerator_PropertyCallbackInfo_Array_ref_84520(info: *const PropertyCallbackInfo<Array>) {
        let isolate = IndexedDebugProxy_FunctionsProxy_0_e7f0::GetIsolate::<
            Array,
            { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
        >(info);
        let table = Self::local_GetNameTable_DirectHandle_JSObject_Isolate_ptr_a645d(
            IndexedDebugProxy_FunctionsProxy_0_e7f0::GetHolder::<
                Array,
                { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kHolderIndex },
            >(info),
            isolate,
        );
        let names = BaseNameDictionary::<NameDictionary, NameDictionaryShape>::IterationIndices(isolate, table);
        let names_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            names.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ));
        for i in 0..names_len {
            let entry =
                InternalIndex::new(Smi::ToInt(<TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                    names.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                )) as usize);
            <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                names.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i,
                Tagged_Object::new_TaggedImpl_1_usize(
                    NameDictionary::NameAt(table.op_arrow().internal_op_arrow_const_e867b().op_arrow(), entry)
                        .base
                        .base,
                ),
                kDefaultMode,
            );
        }
        ReturnValue::<Array>::Set_T::<Array>(
            &mut PropertyCallbackInfo::<Array>::GetReturnValue::<
                { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kReturnValueIndex },
            >(info),
            Utils::ToLocal_Handle_JSArray(Factory::NewJSArrayWithElements(
                Isolate::factory(isolate),
                DirectHandle::<FixedArrayBase>::new_T_669::<FixedArray>(names),
                PACKED_ELEMENTS,
                allocation_type::kYoung,
            )),
        );
    }
}

impl NamedDebugProxy<GlobalsProxy, 1> {
    #[inline]
    pub unsafe fn local_CreateTemplate_Isolate_ptr_8c32f(
        isolate: *mut crate::include::v8_isolate::Isolate,
    ) -> Local<FunctionTemplate> {
        let templ = IndexedDebugProxy_GlobalsProxy_1_a672::local_CreateTemplate_Isolate_ptr_e0792(isolate);
        ObjectTemplate::SetHandler(
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const templ),
            )),
            &NamedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandler(
                Some(Self::local_NamedGetter_plain_Local_Name_PropertyCallbackInfo_Value_ref_5ceb7),
                None,
                Some(Self::local_NamedQuery_plain_Local_Name_PropertyCallbackInfo_Integer_ref_9cdcd),
                None,
                Some(Self::local_NamedEnumerator_PropertyCallbackInfo_Array_ref_34ac0),
                None,
                Some(Self::local_NamedDescriptor_plain_Local_Name_PropertyCallbackInfo_Value_ref_fa2c8),
                Local::<Data>::new(),
                property_handler_flags::kHasNoSideEffect,
            ),
        );
        templ
    }

    #[inline]
    pub unsafe fn local_IndexedEnumerator_PropertyCallbackInfo_Array_ref_24825(
        info: *const PropertyCallbackInfo<Array>,
    ) {
        ReturnValue::<Array>::Set_T::<Array>(
            &mut PropertyCallbackInfo::<Array>::GetReturnValue::<
                { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kReturnValueIndex },
            >(info),
            Array::New(
                PropertyCallbackInfo::<Array>::GetIsolate::<
                    { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
                >(info),
                0,
            ),
        );
    }

    #[inline]
    pub unsafe fn local_GetNameTable_DirectHandle_JSObject_Isolate_ptr_305c0(
        holder: DirectHandle<JSObject>,
        isolate: *mut Isolate,
    ) -> DirectHandle<NameDictionary> {
        let symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_wasm_debug_proxy_names_symbol_17de0(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        );
        let table_or_undefined = DirectHandle::<Object>::internal_new_T_674_f08ef(
            JSReceiver::GetProperty_DirectHandle_Name(
                isolate,
                DirectHandle::<JSReceiver>::new_T_669::<JSObject>(holder),
                DirectHandle::<Name>::new_T_669::<Symbol>(symbol),
            )
            .ToHandleChecked(),
        );
        if !IsUndefined(table_or_undefined.internal_op_deref_const_1a7e3()) {
            return internal_Cast_T_SourceLocation_520_cef79::<Object, NameDictionary>(
                table_or_undefined,
                SourceLocation::CurrentIfDebug(),
            );
        }
        let provider = IndexedDebugProxy_GlobalsProxy_1_a672::GetProvider_DirectHandle_JSObject(holder, isolate);
        let count = GlobalsProxy::Count(isolate, provider);
        let mut table =
            NameDictionary::New_Isolate(isolate, count as i32, allocation_type::kYoung, USE_DEFAULT_MINIMUM_CAPACITY);
        for index in 0..count {
            let _scope = rt::scoped(HandleScope::new(isolate));
            let key = GlobalsProxy::GetName(isolate, provider, index);
            if HashTable::<NameDictionary, NameDictionaryShape>::FindEntry_DirectHandle_Name::<
                { NameDictionaryShape::kMatchNeedsHoleCheck },
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
            >(
                table.internal_op_arrow_const_e867b().op_arrow() as *mut HashTable<NameDictionary, NameDictionaryShape>,
                isolate,
                DirectHandle::<Name>::new_T_669::<String_>(key),
            )
            .is_found()
            {
                continue;
            }
            let value = DirectHandle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(index as i32), isolate);
            table = BaseNameDictionary::<NameDictionary, NameDictionaryShape>::Add_Handle(
                isolate,
                table,
                DirectHandle::<Name>::new_T_669::<String_>(key),
                DirectHandle::<Object>::new_T_669::<Smi>(value),
                PropertyDetails::Empty(property_cell_type::kNoCell),
                std::ptr::null_mut::<InternalIndex>(),
            )
            .ToHandleChecked();
        }
        Object::SetProperty_Isolate_ptr(
            isolate,
            DirectHandle::<JSAny>::new_T_669::<JSObject>(holder),
            DirectHandle::<Name>::new_T_669::<Symbol>(symbol),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<NameDictionary>(table),
            store_origin::kMaybeKeyed,
            v8_Nothing_135_f3b17(),
        )
        .Check();
        DirectHandle::<NameDictionary>::internal_new_T_674_f08ef(table)
    }

    #[inline]
    pub unsafe fn local_NamedGetter_Local_Name_PropertyCallbackInfo_Value_ref_898e7(
        name: Local<crate::include::v8_primitive::Name>,
        info: *const PropertyCallbackInfo<Value>,
    ) -> Intercepted {
        let mut index = Self::local_FindName_Local_Name_T_264_ca2e5::<
            Value,
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
        >(name, info);
        if index.__Cr_to_bool_const_b2e93() {
            return IndexedDebugProxy_GlobalsProxy_1_a672::local_IndexedGetter_u32_PropertyCallbackInfo_Value_ref_9c320(
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut index),
                info,
            );
        }
        intercepted::kNo
    }

    pub unsafe fn local_NamedGetter_plain_Local_Name_PropertyCallbackInfo_Value_ref_5ceb7(
        p0: usize,
        p1: *const PropertyCallbackInfo<Value>,
    ) -> Intercepted {
        Self::local_NamedGetter_Local_Name_PropertyCallbackInfo_Value_ref_898e7(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn local_NamedQuery_Local_Name_PropertyCallbackInfo_Integer_ref_c7835(
        name: Local<crate::include::v8_primitive::Name>,
        info: *const PropertyCallbackInfo<Integer>,
    ) -> Intercepted {
        let mut index = Self::local_FindName_Local_Name_T_264_ca2e5::<
            Integer,
            { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
            { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kHolderIndex },
        >(name, info);
        if index.__Cr_to_bool_const_b2e93() {
            return IndexedDebugProxy_GlobalsProxy_1_a672::local_IndexedQuery_u32_PropertyCallbackInfo_Integer_ref_a8214(*__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut index), info);
        }
        intercepted::kNo
    }

    pub unsafe fn local_NamedQuery_plain_Local_Name_PropertyCallbackInfo_Integer_ref_9cdcd(
        p0: usize,
        p1: *const PropertyCallbackInfo<Integer>,
    ) -> Intercepted {
        Self::local_NamedQuery_Local_Name_PropertyCallbackInfo_Integer_ref_c7835(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn local_NamedDescriptor_Local_Name_PropertyCallbackInfo_Value_ref_25cc7(
        name: Local<crate::include::v8_primitive::Name>,
        info: *const PropertyCallbackInfo<Value>,
    ) -> Intercepted {
        let mut index = Self::local_FindName_Local_Name_T_264_ca2e5::<
            Value,
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
        >(name, info);
        if index.__Cr_to_bool_const_b2e93() {
            return IndexedDebugProxy_GlobalsProxy_1_a672::local_IndexedDescriptor_u32_PropertyCallbackInfo_Value_ref_ceae3(*__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut index), info);
        }
        intercepted::kNo
    }

    pub unsafe fn local_NamedDescriptor_plain_Local_Name_PropertyCallbackInfo_Value_ref_fa2c8(
        p0: usize,
        p1: *const PropertyCallbackInfo<Value>,
    ) -> Intercepted {
        Self::local_NamedDescriptor_Local_Name_PropertyCallbackInfo_Value_ref_25cc7(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn local_NamedEnumerator_PropertyCallbackInfo_Array_ref_34ac0(info: *const PropertyCallbackInfo<Array>) {
        let isolate = IndexedDebugProxy_GlobalsProxy_1_a672::GetIsolate::<
            Array,
            { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
        >(info);
        let table = Self::local_GetNameTable_DirectHandle_JSObject_Isolate_ptr_305c0(
            IndexedDebugProxy_GlobalsProxy_1_a672::GetHolder::<
                Array,
                { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kHolderIndex },
            >(info),
            isolate,
        );
        let names = BaseNameDictionary::<NameDictionary, NameDictionaryShape>::IterationIndices(isolate, table);
        let names_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            names.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ));
        for i in 0..names_len {
            let entry =
                InternalIndex::new(Smi::ToInt(<TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                    names.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                )) as usize);
            <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                names.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i,
                Tagged_Object::new_TaggedImpl_1_usize(
                    NameDictionary::NameAt(table.op_arrow().internal_op_arrow_const_e867b().op_arrow(), entry)
                        .base
                        .base,
                ),
                kDefaultMode,
            );
        }
        ReturnValue::<Array>::Set_T::<Array>(
            &mut PropertyCallbackInfo::<Array>::GetReturnValue::<
                { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kReturnValueIndex },
            >(info),
            Utils::ToLocal_Handle_JSArray(Factory::NewJSArrayWithElements(
                Isolate::factory(isolate),
                DirectHandle::<FixedArrayBase>::new_T_669::<FixedArray>(names),
                PACKED_ELEMENTS,
                allocation_type::kYoung,
            )),
        );
    }
}

impl NamedDebugProxy_LocalsProxy_5_FixedArray {
    #[inline]
    pub unsafe fn local_CreateTemplate_Isolate_ptr_98512(
        isolate: *mut crate::include::v8_isolate::Isolate,
    ) -> Local<FunctionTemplate> {
        let templ = IndexedDebugProxy_LocalsProxy_5_FixedArray::local_CreateTemplate_Isolate_ptr_9f85b(isolate);
        ObjectTemplate::SetHandler(
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const templ),
            )),
            &NamedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandler(
                Some(Self::local_NamedGetter_plain_Local_Name_PropertyCallbackInfo_Value_ref_33f5d),
                None,
                Some(Self::local_NamedQuery_plain_Local_Name_PropertyCallbackInfo_Integer_ref_3ff82),
                None,
                Some(Self::local_NamedEnumerator_PropertyCallbackInfo_Array_ref_fa857),
                None,
                Some(Self::local_NamedDescriptor_plain_Local_Name_PropertyCallbackInfo_Value_ref_b7b15),
                Local::<Data>::new(),
                property_handler_flags::kHasNoSideEffect,
            ),
        );
        templ
    }

    #[inline]
    pub unsafe fn local_IndexedEnumerator_PropertyCallbackInfo_Array_ref_f62ab(
        info: *const PropertyCallbackInfo<Array>,
    ) {
        ReturnValue::<Array>::Set_T::<Array>(
            &mut PropertyCallbackInfo::<Array>::GetReturnValue::<
                { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kReturnValueIndex },
            >(info),
            Array::New(
                PropertyCallbackInfo::<Array>::GetIsolate::<
                    { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
                >(info),
                0,
            ),
        );
    }

    #[inline]
    pub unsafe fn local_GetNameTable_DirectHandle_JSObject_Isolate_ptr_c99ea(
        holder: DirectHandle<JSObject>,
        isolate: *mut Isolate,
    ) -> DirectHandle<NameDictionary> {
        let symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_wasm_debug_proxy_names_symbol_17de0(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        );
        let table_or_undefined = DirectHandle::<Object>::internal_new_T_674_f08ef(
            JSReceiver::GetProperty_DirectHandle_Name(
                isolate,
                DirectHandle::<JSReceiver>::new_T_669::<JSObject>(holder),
                DirectHandle::<Name>::new_T_669::<Symbol>(symbol),
            )
            .ToHandleChecked(),
        );
        if !IsUndefined(table_or_undefined.internal_op_deref_const_1a7e3()) {
            return internal_Cast_T_SourceLocation_520_cef79::<Object, NameDictionary>(
                table_or_undefined,
                SourceLocation::CurrentIfDebug(),
            );
        }
        let provider = IndexedDebugProxy_LocalsProxy_5_FixedArray::GetProvider_DirectHandle_JSObject(holder, isolate);
        let count = LocalsProxy::Count(isolate, provider);
        let mut table =
            NameDictionary::New_Isolate(isolate, count as i32, allocation_type::kYoung, USE_DEFAULT_MINIMUM_CAPACITY);
        for index in 0..count {
            let _scope = rt::scoped(HandleScope::new(isolate));
            let key = LocalsProxy::GetName(isolate, provider, index);
            if HashTable::<NameDictionary, NameDictionaryShape>::FindEntry_DirectHandle_Name::<
                { NameDictionaryShape::kMatchNeedsHoleCheck },
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
            >(
                table.internal_op_arrow_const_e867b().op_arrow() as *mut HashTable<NameDictionary, NameDictionaryShape>,
                isolate,
                DirectHandle::<Name>::new_T_669::<String_>(key),
            )
            .is_found()
            {
                continue;
            }
            let value = DirectHandle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(index as i32), isolate);
            table = BaseNameDictionary::<NameDictionary, NameDictionaryShape>::Add_Handle(
                isolate,
                table,
                DirectHandle::<Name>::new_T_669::<String_>(key),
                DirectHandle::<Object>::new_T_669::<Smi>(value),
                PropertyDetails::Empty(property_cell_type::kNoCell),
                std::ptr::null_mut::<InternalIndex>(),
            )
            .ToHandleChecked();
        }
        Object::SetProperty_Isolate_ptr(
            isolate,
            DirectHandle::<JSAny>::new_T_669::<JSObject>(holder),
            DirectHandle::<Name>::new_T_669::<Symbol>(symbol),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<NameDictionary>(table),
            store_origin::kMaybeKeyed,
            v8_Nothing_135_f3b17(),
        )
        .Check();
        DirectHandle::<NameDictionary>::internal_new_T_674_f08ef(table)
    }

    #[inline]
    pub unsafe fn local_NamedGetter_Local_Name_PropertyCallbackInfo_Value_ref_3691f(
        name: Local<crate::include::v8_primitive::Name>,
        info: *const PropertyCallbackInfo<Value>,
    ) -> Intercepted {
        let mut index = Self::local_FindName_Local_Name_T_264_d7f2d::<
            Value,
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
        >(name, info);
        if index.__Cr_to_bool_const_b2e93() {
            return IndexedDebugProxy_LocalsProxy_5_FixedArray::local_IndexedGetter_u32_PropertyCallbackInfo_Value_ref_e9b17(*__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut index), info);
        }
        intercepted::kNo
    }

    pub unsafe fn local_NamedGetter_plain_Local_Name_PropertyCallbackInfo_Value_ref_33f5d(
        p0: usize,
        p1: *const PropertyCallbackInfo<Value>,
    ) -> Intercepted {
        Self::local_NamedGetter_Local_Name_PropertyCallbackInfo_Value_ref_3691f(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn local_NamedQuery_Local_Name_PropertyCallbackInfo_Integer_ref_2cf67(
        name: Local<crate::include::v8_primitive::Name>,
        info: *const PropertyCallbackInfo<Integer>,
    ) -> Intercepted {
        let mut index = Self::local_FindName_Local_Name_T_264_d7f2d::<
            Integer,
            { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
            { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kHolderIndex },
        >(name, info);
        if index.__Cr_to_bool_const_b2e93() {
            return IndexedDebugProxy_LocalsProxy_5_FixedArray::local_IndexedQuery_u32_PropertyCallbackInfo_Integer_ref_9c203(*__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut index), info);
        }
        intercepted::kNo
    }

    pub unsafe fn local_NamedQuery_plain_Local_Name_PropertyCallbackInfo_Integer_ref_3ff82(
        p0: usize,
        p1: *const PropertyCallbackInfo<Integer>,
    ) -> Intercepted {
        Self::local_NamedQuery_Local_Name_PropertyCallbackInfo_Integer_ref_2cf67(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn local_NamedDescriptor_Local_Name_PropertyCallbackInfo_Value_ref_7f448(
        name: Local<crate::include::v8_primitive::Name>,
        info: *const PropertyCallbackInfo<Value>,
    ) -> Intercepted {
        let mut index = Self::local_FindName_Local_Name_T_264_d7f2d::<
            Value,
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
        >(name, info);
        if index.__Cr_to_bool_const_b2e93() {
            return IndexedDebugProxy_LocalsProxy_5_FixedArray::local_IndexedDescriptor_u32_PropertyCallbackInfo_Value_ref_db364(*__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut index), info);
        }
        intercepted::kNo
    }

    pub unsafe fn local_NamedDescriptor_plain_Local_Name_PropertyCallbackInfo_Value_ref_b7b15(
        p0: usize,
        p1: *const PropertyCallbackInfo<Value>,
    ) -> Intercepted {
        Self::local_NamedDescriptor_Local_Name_PropertyCallbackInfo_Value_ref_7f448(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn local_NamedEnumerator_PropertyCallbackInfo_Array_ref_fa857(info: *const PropertyCallbackInfo<Array>) {
        let isolate = IndexedDebugProxy_LocalsProxy_5_FixedArray::GetIsolate::<
            Array,
            { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
        >(info);
        let table = Self::local_GetNameTable_DirectHandle_JSObject_Isolate_ptr_c99ea(
            IndexedDebugProxy_LocalsProxy_5_FixedArray::GetHolder::<
                Array,
                { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kHolderIndex },
            >(info),
            isolate,
        );
        let names = BaseNameDictionary::<NameDictionary, NameDictionaryShape>::IterationIndices(isolate, table);
        let names_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            names.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ));
        for i in 0..names_len {
            let entry =
                InternalIndex::new(Smi::ToInt(<TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                    names.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                )) as usize);
            <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                names.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i,
                Tagged_Object::new_TaggedImpl_1_usize(
                    NameDictionary::NameAt(table.op_arrow().internal_op_arrow_const_e867b().op_arrow(), entry)
                        .base
                        .base,
                ),
                kDefaultMode,
            );
        }
        ReturnValue::<Array>::Set_T::<Array>(
            &mut PropertyCallbackInfo::<Array>::GetReturnValue::<
                { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kReturnValueIndex },
            >(info),
            Utils::ToLocal_Handle_JSArray(Factory::NewJSArrayWithElements(
                Isolate::factory(isolate),
                DirectHandle::<FixedArrayBase>::new_T_669::<FixedArray>(names),
                PACKED_ELEMENTS,
                allocation_type::kYoung,
            )),
        );
    }
}

impl NamedDebugProxy<MemoriesProxy, 2> {
    #[inline]
    pub unsafe fn local_CreateTemplate_Isolate_ptr_1e5e2(
        isolate: *mut crate::include::v8_isolate::Isolate,
    ) -> Local<FunctionTemplate> {
        let templ = IndexedDebugProxy_MemoriesProxy_2_acf6::local_CreateTemplate_Isolate_ptr_9a9fd(isolate);
        ObjectTemplate::SetHandler(
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const templ),
            )),
            &NamedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandler(
                Some(Self::local_NamedGetter_plain_Local_Name_PropertyCallbackInfo_Value_ref_bc1d7),
                None,
                Some(Self::local_NamedQuery_plain_Local_Name_PropertyCallbackInfo_Integer_ref_22ba6),
                None,
                Some(Self::local_NamedEnumerator_PropertyCallbackInfo_Array_ref_2f8f0),
                None,
                Some(Self::local_NamedDescriptor_plain_Local_Name_PropertyCallbackInfo_Value_ref_55f0e),
                Local::<Data>::new(),
                property_handler_flags::kHasNoSideEffect,
            ),
        );
        templ
    }

    #[inline]
    pub unsafe fn local_IndexedEnumerator_PropertyCallbackInfo_Array_ref_7c986(
        info: *const PropertyCallbackInfo<Array>,
    ) {
        ReturnValue::<Array>::Set_T::<Array>(
            &mut PropertyCallbackInfo::<Array>::GetReturnValue::<
                { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kReturnValueIndex },
            >(info),
            Array::New(
                PropertyCallbackInfo::<Array>::GetIsolate::<
                    { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
                >(info),
                0,
            ),
        );
    }

    #[inline]
    pub unsafe fn local_GetNameTable_DirectHandle_JSObject_Isolate_ptr_74b72(
        holder: DirectHandle<JSObject>,
        isolate: *mut Isolate,
    ) -> DirectHandle<NameDictionary> {
        let symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_wasm_debug_proxy_names_symbol_17de0(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        );
        let table_or_undefined = DirectHandle::<Object>::internal_new_T_674_f08ef(
            JSReceiver::GetProperty_DirectHandle_Name(
                isolate,
                DirectHandle::<JSReceiver>::new_T_669::<JSObject>(holder),
                DirectHandle::<Name>::new_T_669::<Symbol>(symbol),
            )
            .ToHandleChecked(),
        );
        if !IsUndefined(table_or_undefined.internal_op_deref_const_1a7e3()) {
            return internal_Cast_T_SourceLocation_520_cef79::<Object, NameDictionary>(
                table_or_undefined,
                SourceLocation::CurrentIfDebug(),
            );
        }
        let provider = IndexedDebugProxy_MemoriesProxy_2_acf6::GetProvider_DirectHandle_JSObject(holder, isolate);
        let count = MemoriesProxy::Count(isolate, provider);
        let mut table =
            NameDictionary::New_Isolate(isolate, count as i32, allocation_type::kYoung, USE_DEFAULT_MINIMUM_CAPACITY);
        for index in 0..count {
            let _scope = rt::scoped(HandleScope::new(isolate));
            let key = MemoriesProxy::GetName(isolate, provider, index);
            if HashTable::<NameDictionary, NameDictionaryShape>::FindEntry_DirectHandle_Name::<
                { NameDictionaryShape::kMatchNeedsHoleCheck },
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
            >(
                table.internal_op_arrow_const_e867b().op_arrow() as *mut HashTable<NameDictionary, NameDictionaryShape>,
                isolate,
                DirectHandle::<Name>::new_T_669::<String_>(key),
            )
            .is_found()
            {
                continue;
            }
            let value = DirectHandle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(index as i32), isolate);
            table = BaseNameDictionary::<NameDictionary, NameDictionaryShape>::Add_Handle(
                isolate,
                table,
                DirectHandle::<Name>::new_T_669::<String_>(key),
                DirectHandle::<Object>::new_T_669::<Smi>(value),
                PropertyDetails::Empty(property_cell_type::kNoCell),
                std::ptr::null_mut::<InternalIndex>(),
            )
            .ToHandleChecked();
        }
        Object::SetProperty_Isolate_ptr(
            isolate,
            DirectHandle::<JSAny>::new_T_669::<JSObject>(holder),
            DirectHandle::<Name>::new_T_669::<Symbol>(symbol),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<NameDictionary>(table),
            store_origin::kMaybeKeyed,
            v8_Nothing_135_f3b17(),
        )
        .Check();
        DirectHandle::<NameDictionary>::internal_new_T_674_f08ef(table)
    }

    #[inline]
    pub unsafe fn local_NamedGetter_Local_Name_PropertyCallbackInfo_Value_ref_4a535(
        name: Local<crate::include::v8_primitive::Name>,
        info: *const PropertyCallbackInfo<Value>,
    ) -> Intercepted {
        let mut index = Self::local_FindName_Local_Name_T_264_2b1f5::<
            Value,
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
        >(name, info);
        if index.__Cr_to_bool_const_b2e93() {
            return IndexedDebugProxy_MemoriesProxy_2_acf6::local_IndexedGetter_u32_PropertyCallbackInfo_Value_ref_7ab70(*__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut index), info);
        }
        intercepted::kNo
    }

    pub unsafe fn local_NamedGetter_plain_Local_Name_PropertyCallbackInfo_Value_ref_bc1d7(
        p0: usize,
        p1: *const PropertyCallbackInfo<Value>,
    ) -> Intercepted {
        Self::local_NamedGetter_Local_Name_PropertyCallbackInfo_Value_ref_4a535(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn local_NamedQuery_Local_Name_PropertyCallbackInfo_Integer_ref_ec850(
        name: Local<crate::include::v8_primitive::Name>,
        info: *const PropertyCallbackInfo<Integer>,
    ) -> Intercepted {
        let mut index = Self::local_FindName_Local_Name_T_264_2b1f5::<
            Integer,
            { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
            { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kHolderIndex },
        >(name, info);
        if index.__Cr_to_bool_const_b2e93() {
            return IndexedDebugProxy_MemoriesProxy_2_acf6::local_IndexedQuery_u32_PropertyCallbackInfo_Integer_ref_061f4(*__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut index), info);
        }
        intercepted::kNo
    }

    pub unsafe fn local_NamedQuery_plain_Local_Name_PropertyCallbackInfo_Integer_ref_22ba6(
        p0: usize,
        p1: *const PropertyCallbackInfo<Integer>,
    ) -> Intercepted {
        Self::local_NamedQuery_Local_Name_PropertyCallbackInfo_Integer_ref_ec850(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn local_NamedDescriptor_Local_Name_PropertyCallbackInfo_Value_ref_d9f5e(
        name: Local<crate::include::v8_primitive::Name>,
        info: *const PropertyCallbackInfo<Value>,
    ) -> Intercepted {
        let mut index = Self::local_FindName_Local_Name_T_264_2b1f5::<
            Value,
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
        >(name, info);
        if index.__Cr_to_bool_const_b2e93() {
            return IndexedDebugProxy_MemoriesProxy_2_acf6::local_IndexedDescriptor_u32_PropertyCallbackInfo_Value_ref_b3602(*__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut index), info);
        }
        intercepted::kNo
    }

    pub unsafe fn local_NamedDescriptor_plain_Local_Name_PropertyCallbackInfo_Value_ref_55f0e(
        p0: usize,
        p1: *const PropertyCallbackInfo<Value>,
    ) -> Intercepted {
        Self::local_NamedDescriptor_Local_Name_PropertyCallbackInfo_Value_ref_d9f5e(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn local_NamedEnumerator_PropertyCallbackInfo_Array_ref_2f8f0(info: *const PropertyCallbackInfo<Array>) {
        let isolate = IndexedDebugProxy_MemoriesProxy_2_acf6::GetIsolate::<
            Array,
            { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
        >(info);
        let table = Self::local_GetNameTable_DirectHandle_JSObject_Isolate_ptr_74b72(
            IndexedDebugProxy_MemoriesProxy_2_acf6::GetHolder::<
                Array,
                { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kHolderIndex },
            >(info),
            isolate,
        );
        let names = BaseNameDictionary::<NameDictionary, NameDictionaryShape>::IterationIndices(isolate, table);
        let names_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            names.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ));
        for i in 0..names_len {
            let entry =
                InternalIndex::new(Smi::ToInt(<TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                    names.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                )) as usize);
            <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                names.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i,
                Tagged_Object::new_TaggedImpl_1_usize(
                    NameDictionary::NameAt(table.op_arrow().internal_op_arrow_const_e867b().op_arrow(), entry)
                        .base
                        .base,
                ),
                kDefaultMode,
            );
        }
        ReturnValue::<Array>::Set_T::<Array>(
            &mut PropertyCallbackInfo::<Array>::GetReturnValue::<
                { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kReturnValueIndex },
            >(info),
            Utils::ToLocal_Handle_JSArray(Factory::NewJSArrayWithElements(
                Isolate::factory(isolate),
                DirectHandle::<FixedArrayBase>::new_T_669::<FixedArray>(names),
                PACKED_ELEMENTS,
                allocation_type::kYoung,
            )),
        );
    }
}

impl NamedDebugProxy<TablesProxy, 3> {
    #[inline]
    pub unsafe fn local_CreateTemplate_Isolate_ptr_935dd(
        isolate: *mut crate::include::v8_isolate::Isolate,
    ) -> Local<FunctionTemplate> {
        let templ = IndexedDebugProxy_TablesProxy_3_WasmInstanceObject::local_CreateTemplate_Isolate_ptr_55bed(isolate);
        ObjectTemplate::SetHandler(
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const templ),
            )),
            &NamedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandler(
                Some(Self::local_NamedGetter_plain_Local_Name_PropertyCallbackInfo_Value_ref_ded86),
                None,
                Some(Self::local_NamedQuery_plain_Local_Name_PropertyCallbackInfo_Integer_ref_14491),
                None,
                Some(Self::local_NamedEnumerator_PropertyCallbackInfo_Array_ref_106af),
                None,
                Some(Self::local_NamedDescriptor_plain_Local_Name_PropertyCallbackInfo_Value_ref_5ddc0),
                Local::<Data>::new(),
                property_handler_flags::kHasNoSideEffect,
            ),
        );
        templ
    }

    #[inline]
    pub unsafe fn local_IndexedEnumerator_PropertyCallbackInfo_Array_ref_6ad5c(
        info: *const PropertyCallbackInfo<Array>,
    ) {
        ReturnValue::<Array>::Set_T::<Array>(
            &mut PropertyCallbackInfo::<Array>::GetReturnValue::<
                { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kReturnValueIndex },
            >(info),
            Array::New(
                PropertyCallbackInfo::<Array>::GetIsolate::<
                    { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
                >(info),
                0,
            ),
        );
    }

    #[inline]
    pub unsafe fn local_GetNameTable_DirectHandle_JSObject_Isolate_ptr_cf2d4(
        holder: DirectHandle<JSObject>,
        isolate: *mut Isolate,
    ) -> DirectHandle<NameDictionary> {
        let symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_wasm_debug_proxy_names_symbol_17de0(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        );
        let table_or_undefined = DirectHandle::<Object>::internal_new_T_674_f08ef(
            JSReceiver::GetProperty_DirectHandle_Name(
                isolate,
                DirectHandle::<JSReceiver>::new_T_669::<JSObject>(holder),
                DirectHandle::<Name>::new_T_669::<Symbol>(symbol),
            )
            .ToHandleChecked(),
        );
        if !IsUndefined(table_or_undefined.internal_op_deref_const_1a7e3()) {
            return internal_Cast_T_SourceLocation_520_cef79::<Object, NameDictionary>(
                table_or_undefined,
                SourceLocation::CurrentIfDebug(),
            );
        }
        let provider =
            IndexedDebugProxy_TablesProxy_3_WasmInstanceObject::GetProvider_DirectHandle_JSObject(holder, isolate);
        let count = TablesProxy::Count(isolate, provider);
        let mut table =
            NameDictionary::New_Isolate(isolate, count as i32, allocation_type::kYoung, USE_DEFAULT_MINIMUM_CAPACITY);
        for index in 0..count {
            let _scope = rt::scoped(HandleScope::new(isolate));
            let key = TablesProxy::GetName(isolate, provider, index);
            if HashTable::<NameDictionary, NameDictionaryShape>::FindEntry_DirectHandle_Name::<
                { NameDictionaryShape::kMatchNeedsHoleCheck },
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
            >(
                table.internal_op_arrow_const_e867b().op_arrow() as *mut HashTable<NameDictionary, NameDictionaryShape>,
                isolate,
                DirectHandle::<Name>::new_T_669::<String_>(key),
            )
            .is_found()
            {
                continue;
            }
            let value = DirectHandle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(index as i32), isolate);
            table = BaseNameDictionary::<NameDictionary, NameDictionaryShape>::Add_Handle(
                isolate,
                table,
                DirectHandle::<Name>::new_T_669::<String_>(key),
                DirectHandle::<Object>::new_T_669::<Smi>(value),
                PropertyDetails::Empty(property_cell_type::kNoCell),
                std::ptr::null_mut::<InternalIndex>(),
            )
            .ToHandleChecked();
        }
        Object::SetProperty_Isolate_ptr(
            isolate,
            DirectHandle::<JSAny>::new_T_669::<JSObject>(holder),
            DirectHandle::<Name>::new_T_669::<Symbol>(symbol),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<NameDictionary>(table),
            store_origin::kMaybeKeyed,
            v8_Nothing_135_f3b17(),
        )
        .Check();
        DirectHandle::<NameDictionary>::internal_new_T_674_f08ef(table)
    }

    #[inline]
    pub unsafe fn local_NamedGetter_Local_Name_PropertyCallbackInfo_Value_ref_cd8b0(
        name: Local<crate::include::v8_primitive::Name>,
        info: *const PropertyCallbackInfo<Value>,
    ) -> Intercepted {
        let mut index = Self::local_FindName_Local_Name_T_264_e00ef::<
            Value,
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
        >(name, info);
        if index.__Cr_to_bool_const_b2e93() {
            return IndexedDebugProxy_TablesProxy_3_WasmInstanceObject::local_IndexedGetter_u32_PropertyCallbackInfo_Value_ref_4f544(*__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut index), info);
        }
        intercepted::kNo
    }

    pub unsafe fn local_NamedGetter_plain_Local_Name_PropertyCallbackInfo_Value_ref_ded86(
        p0: usize,
        p1: *const PropertyCallbackInfo<Value>,
    ) -> Intercepted {
        Self::local_NamedGetter_Local_Name_PropertyCallbackInfo_Value_ref_cd8b0(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn local_NamedQuery_Local_Name_PropertyCallbackInfo_Integer_ref_89bb2(
        name: Local<crate::include::v8_primitive::Name>,
        info: *const PropertyCallbackInfo<Integer>,
    ) -> Intercepted {
        let mut index = Self::local_FindName_Local_Name_T_264_e00ef::<
            Integer,
            { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
            { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kHolderIndex },
        >(name, info);
        if index.__Cr_to_bool_const_b2e93() {
            return IndexedDebugProxy_TablesProxy_3_WasmInstanceObject::local_IndexedQuery_u32_PropertyCallbackInfo_Integer_ref_70d01(*__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut index), info);
        }
        intercepted::kNo
    }

    pub unsafe fn local_NamedQuery_plain_Local_Name_PropertyCallbackInfo_Integer_ref_14491(
        p0: usize,
        p1: *const PropertyCallbackInfo<Integer>,
    ) -> Intercepted {
        Self::local_NamedQuery_Local_Name_PropertyCallbackInfo_Integer_ref_89bb2(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn local_NamedDescriptor_Local_Name_PropertyCallbackInfo_Value_ref_ccf93(
        name: Local<crate::include::v8_primitive::Name>,
        info: *const PropertyCallbackInfo<Value>,
    ) -> Intercepted {
        let mut index = Self::local_FindName_Local_Name_T_264_e00ef::<
            Value,
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
        >(name, info);
        if index.__Cr_to_bool_const_b2e93() {
            return IndexedDebugProxy_TablesProxy_3_WasmInstanceObject::local_IndexedDescriptor_u32_PropertyCallbackInfo_Value_ref_d0125(*__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut index), info);
        }
        intercepted::kNo
    }

    pub unsafe fn local_NamedDescriptor_plain_Local_Name_PropertyCallbackInfo_Value_ref_5ddc0(
        p0: usize,
        p1: *const PropertyCallbackInfo<Value>,
    ) -> Intercepted {
        Self::local_NamedDescriptor_Local_Name_PropertyCallbackInfo_Value_ref_ccf93(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn local_NamedEnumerator_PropertyCallbackInfo_Array_ref_106af(info: *const PropertyCallbackInfo<Array>) {
        let isolate = IndexedDebugProxy_TablesProxy_3_WasmInstanceObject::GetIsolate::<
            Array,
            { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
        >(info);
        let table = Self::local_GetNameTable_DirectHandle_JSObject_Isolate_ptr_cf2d4(
            IndexedDebugProxy_TablesProxy_3_WasmInstanceObject::GetHolder::<
                Array,
                { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kHolderIndex },
            >(info),
            isolate,
        );
        let names = BaseNameDictionary::<NameDictionary, NameDictionaryShape>::IterationIndices(isolate, table);
        let names_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            names.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ));
        for i in 0..names_len {
            let entry =
                InternalIndex::new(Smi::ToInt(<TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                    names.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                )) as usize);
            <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                names.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i,
                Tagged_Object::new_TaggedImpl_1_usize(
                    NameDictionary::NameAt(table.op_arrow().internal_op_arrow_const_e867b().op_arrow(), entry)
                        .base
                        .base,
                ),
                kDefaultMode,
            );
        }
        ReturnValue::<Array>::Set_T::<Array>(
            &mut PropertyCallbackInfo::<Array>::GetReturnValue::<
                { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kReturnValueIndex },
            >(info),
            Utils::ToLocal_Handle_JSArray(Factory::NewJSArrayWithElements(
                Isolate::factory(isolate),
                DirectHandle::<FixedArrayBase>::new_T_669::<FixedArray>(names),
                PACKED_ELEMENTS,
                allocation_type::kYoung,
            )),
        );
    }
}

impl NamedDebugProxy_CustomMapProxy_8_WasmCustomMap {
    #[inline]
    pub unsafe fn local_CreateTemplate_Isolate_ptr_e1423(
        isolate: *mut crate::include::v8_isolate::Isolate,
    ) -> Local<FunctionTemplate> {
        let templ = IndexedDebugProxy_CustomMapProxy_8_WasmCustomMap::local_CreateTemplate_Isolate_ptr_aaaa2(isolate);
        ObjectTemplate::SetHandler(
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const templ),
            )),
            &NamedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandler(
                Some(Self::local_NamedGetter_plain_Local_Name_PropertyCallbackInfo_Value_ref_6dd16),
                None,
                Some(Self::local_NamedQuery_plain_Local_Name_PropertyCallbackInfo_Integer_ref_0f891),
                None,
                Some(Self::local_NamedEnumerator_PropertyCallbackInfo_Array_ref_9a4f2),
                None,
                Some(Self::local_NamedDescriptor_plain_Local_Name_PropertyCallbackInfo_Value_ref_7a788),
                Local::<Data>::new(),
                property_handler_flags::kHasNoSideEffect,
            ),
        );
        templ
    }

    #[inline]
    pub unsafe fn local_IndexedEnumerator_PropertyCallbackInfo_Array_ref_9c130(
        info: *const PropertyCallbackInfo<Array>,
    ) {
        ReturnValue::<Array>::Set_T::<Array>(
            &mut PropertyCallbackInfo::<Array>::GetReturnValue::<
                { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kReturnValueIndex },
            >(info),
            Array::New(
                PropertyCallbackInfo::<Array>::GetIsolate::<
                    { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
                >(info),
                0,
            ),
        );
    }

    #[inline]
    pub unsafe fn local_NamedGetter_Local_Name_PropertyCallbackInfo_Value_ref_51860(
        name: Local<crate::include::v8_primitive::Name>,
        info: *const PropertyCallbackInfo<Value>,
    ) -> Intercepted {
        let mut index = Self::local_FindName_Local_Name_T_264_abecd::<
            Value,
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
        >(name, info);
        if index.__Cr_to_bool_const_b2e93() {
            return IndexedDebugProxy_CustomMapProxy_8_WasmCustomMap::local_IndexedGetter_u32_PropertyCallbackInfo_Value_ref_d78a1(*__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut index), info);
        }
        intercepted::kNo
    }

    pub unsafe fn local_NamedGetter_plain_Local_Name_PropertyCallbackInfo_Value_ref_6dd16(
        p0: usize,
        p1: *const PropertyCallbackInfo<Value>,
    ) -> Intercepted {
        Self::local_NamedGetter_Local_Name_PropertyCallbackInfo_Value_ref_51860(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn local_NamedQuery_Local_Name_PropertyCallbackInfo_Integer_ref_83c58(
        name: Local<crate::include::v8_primitive::Name>,
        info: *const PropertyCallbackInfo<Integer>,
    ) -> Intercepted {
        let mut index = Self::local_FindName_Local_Name_T_264_abecd::<
            Integer,
            { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
            { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kHolderIndex },
        >(name, info);
        if index.__Cr_to_bool_const_b2e93() {
            return IndexedDebugProxy_CustomMapProxy_8_WasmCustomMap::local_IndexedQuery_u32_PropertyCallbackInfo_Integer_ref_add04(*__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut index), info);
        }
        intercepted::kNo
    }

    pub unsafe fn local_NamedQuery_plain_Local_Name_PropertyCallbackInfo_Integer_ref_0f891(
        p0: usize,
        p1: *const PropertyCallbackInfo<Integer>,
    ) -> Intercepted {
        Self::local_NamedQuery_Local_Name_PropertyCallbackInfo_Integer_ref_83c58(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn local_NamedDescriptor_Local_Name_PropertyCallbackInfo_Value_ref_7400e(
        name: Local<crate::include::v8_primitive::Name>,
        info: *const PropertyCallbackInfo<Value>,
    ) -> Intercepted {
        let mut index = Self::local_FindName_Local_Name_T_264_abecd::<
            Value,
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
        >(name, info);
        if index.__Cr_to_bool_const_b2e93() {
            return IndexedDebugProxy_CustomMapProxy_8_WasmCustomMap::local_IndexedDescriptor_u32_PropertyCallbackInfo_Value_ref_e3248(*__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut index), info);
        }
        intercepted::kNo
    }

    pub unsafe fn local_NamedDescriptor_plain_Local_Name_PropertyCallbackInfo_Value_ref_7a788(
        p0: usize,
        p1: *const PropertyCallbackInfo<Value>,
    ) -> Intercepted {
        Self::local_NamedDescriptor_Local_Name_PropertyCallbackInfo_Value_ref_7400e(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn local_NamedEnumerator_PropertyCallbackInfo_Array_ref_9a4f2(info: *const PropertyCallbackInfo<Array>) {
        let isolate = IndexedDebugProxy_CustomMapProxy_8_WasmCustomMap::GetIsolate::<
            Array,
            { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
        >(info);
        let table = Self::local_GetNameTable_DirectHandle_JSObject_Isolate_ptr_0f4af(
            IndexedDebugProxy_CustomMapProxy_8_WasmCustomMap::GetHolder::<
                Array,
                { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kHolderIndex },
            >(info),
            isolate,
        );
        let names = BaseNameDictionary::<NameDictionary, NameDictionaryShape>::IterationIndices(isolate, table);
        let names_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            names.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ));
        for i in 0..names_len {
            let entry =
                InternalIndex::new(Smi::ToInt(<TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                    names.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                )) as usize);
            <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                names.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i,
                Tagged_Object::new_TaggedImpl_1_usize(
                    NameDictionary::NameAt(table.op_arrow().internal_op_arrow_const_e867b().op_arrow(), entry)
                        .base
                        .base,
                ),
                kDefaultMode,
            );
        }
        ReturnValue::<Array>::Set_T::<Array>(
            &mut PropertyCallbackInfo::<Array>::GetReturnValue::<
                { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kReturnValueIndex },
            >(info),
            Utils::ToLocal_Handle_JSArray(Factory::NewJSArrayWithElements(
                Isolate::factory(isolate),
                DirectHandle::<FixedArrayBase>::new_T_669::<FixedArray>(names),
                PACKED_ELEMENTS,
                allocation_type::kYoung,
            )),
        );
    }
}

impl NamedDebugProxy_StructProxy_7_WasmStruct {
    #[inline]
    pub unsafe fn local_CreateTemplate_Isolate_ptr_d81fb(
        isolate: *mut crate::include::v8_isolate::Isolate,
    ) -> Local<FunctionTemplate> {
        let templ = IndexedDebugProxy_StructProxy_7_WasmStruct::local_CreateTemplate_Isolate_ptr_651dc(isolate);
        ObjectTemplate::SetHandler(
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const templ),
            )),
            &NamedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandler(
                Some(Self::local_NamedGetter_plain_Local_Name_PropertyCallbackInfo_Value_ref_9f275),
                None,
                Some(Self::local_NamedQuery_plain_Local_Name_PropertyCallbackInfo_Integer_ref_f0b45),
                None,
                Some(Self::local_NamedEnumerator_PropertyCallbackInfo_Array_ref_984c3),
                None,
                Some(Self::local_NamedDescriptor_plain_Local_Name_PropertyCallbackInfo_Value_ref_6bc5a),
                Local::<Data>::new(),
                property_handler_flags::kHasNoSideEffect,
            ),
        );
        templ
    }

    #[inline]
    pub unsafe fn local_IndexedEnumerator_PropertyCallbackInfo_Array_ref_9ea38(
        info: *const PropertyCallbackInfo<Array>,
    ) {
        ReturnValue::<Array>::Set_T::<Array>(
            &mut PropertyCallbackInfo::<Array>::GetReturnValue::<
                { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kReturnValueIndex },
            >(info),
            Array::New(
                PropertyCallbackInfo::<Array>::GetIsolate::<
                    { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
                >(info),
                0,
            ),
        );
    }

    #[inline]
    pub unsafe fn local_NamedGetter_Local_Name_PropertyCallbackInfo_Value_ref_c3da7(
        name: Local<crate::include::v8_primitive::Name>,
        info: *const PropertyCallbackInfo<Value>,
    ) -> Intercepted {
        let mut index = Self::local_FindName_Local_Name_T_264_abecd::<
            Value,
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
        >(name, info);
        if index.__Cr_to_bool_const_b2e93() {
            return IndexedDebugProxy_StructProxy_7_WasmStruct::local_IndexedGetter_u32_PropertyCallbackInfo_Value_ref_08abf(*__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut index), info);
        }
        intercepted::kNo
    }

    pub unsafe fn local_NamedGetter_plain_Local_Name_PropertyCallbackInfo_Value_ref_9f275(
        p0: usize,
        p1: *const PropertyCallbackInfo<Value>,
    ) -> Intercepted {
        Self::local_NamedGetter_Local_Name_PropertyCallbackInfo_Value_ref_c3da7(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn local_NamedQuery_Local_Name_PropertyCallbackInfo_Integer_ref_2e0b6(
        name: Local<crate::include::v8_primitive::Name>,
        info: *const PropertyCallbackInfo<Integer>,
    ) -> Intercepted {
        let mut index = Self::local_FindName_Local_Name_T_264_abecd::<
            Integer,
            { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kIsolateIndex },
            { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kHolderIndex },
        >(name, info);
        if index.__Cr_to_bool_const_b2e93() {
            return IndexedDebugProxy_StructProxy_7_WasmStruct::local_IndexedQuery_u32_PropertyCallbackInfo_Integer_ref_778d6(*__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut index), info);
        }
        intercepted::kNo
    }

    pub unsafe fn local_NamedQuery_plain_Local_Name_PropertyCallbackInfo_Integer_ref_f0b45(
        p0: usize,
        p1: *const PropertyCallbackInfo<Integer>,
    ) -> Intercepted {
        Self::local_NamedQuery_Local_Name_PropertyCallbackInfo_Integer_ref_2e0b6(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn local_NamedDescriptor_Local_Name_PropertyCallbackInfo_Value_ref_797b3(
        name: Local<crate::include::v8_primitive::Name>,
        info: *const PropertyCallbackInfo<Value>,
    ) -> Intercepted {
        let mut index = Self::local_FindName_Local_Name_T_264_abecd::<
            Value,
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
        >(name, info);
        if index.__Cr_to_bool_const_b2e93() {
            return IndexedDebugProxy_StructProxy_7_WasmStruct::local_IndexedDescriptor_u32_PropertyCallbackInfo_Value_ref_000a2(*__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut index), info);
        }
        intercepted::kNo
    }

    pub unsafe fn local_NamedDescriptor_plain_Local_Name_PropertyCallbackInfo_Value_ref_6bc5a(
        p0: usize,
        p1: *const PropertyCallbackInfo<Value>,
    ) -> Intercepted {
        Self::local_NamedDescriptor_Local_Name_PropertyCallbackInfo_Value_ref_797b3(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn local_NamedEnumerator_PropertyCallbackInfo_Array_ref_984c3(info: *const PropertyCallbackInfo<Array>) {
        let isolate = IndexedDebugProxy_StructProxy_7_WasmStruct::GetIsolate::<
            Array,
            { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
        >(info);
        let table = Self::local_GetNameTable_DirectHandle_JSObject_Isolate_ptr_0f4af(
            IndexedDebugProxy_StructProxy_7_WasmStruct::GetHolder::<
                Array,
                { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kHolderIndex },
            >(info),
            isolate,
        );
        let names = BaseNameDictionary::<NameDictionary, NameDictionaryShape>::IterationIndices(isolate, table);
        let names_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            names.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ));
        for i in 0..names_len {
            let entry =
                InternalIndex::new(Smi::ToInt(<TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                    names.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                )) as usize);
            <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                names.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i,
                Tagged_Object::new_TaggedImpl_1_usize(
                    NameDictionary::NameAt(table.op_arrow().internal_op_arrow_const_e867b().op_arrow(), entry)
                        .base
                        .base,
                ),
                kDefaultMode,
            );
        }
        ReturnValue::<Array>::Set_T::<Array>(
            &mut PropertyCallbackInfo::<Array>::GetReturnValue::<
                { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kReturnValueIndex },
            >(info),
            Utils::ToLocal_Handle_JSArray(Factory::NewJSArrayWithElements(
                Isolate::factory(isolate),
                DirectHandle::<FixedArrayBase>::new_T_669::<FixedArray>(names),
                PACKED_ELEMENTS,
                allocation_type::kYoung,
            )),
        );
    }
}

impl<T: Copy, const ID: u32, Provider: Copy> NamedDebugProxy<T, ID, Provider> {
    #[inline]
    pub unsafe fn local_GetNameTable_DirectHandle_JSObject_Isolate_ptr_0f4af(
        holder: DirectHandle<JSObject>,
        isolate: *mut Isolate,
    ) -> DirectHandle<NameDictionary> {
        let symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_wasm_debug_proxy_names_symbol_17de0(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        );
        let table_or_undefined = DirectHandle::<Object>::internal_new_T_674_f08ef(
            JSReceiver::GetProperty_DirectHandle_Name(
                isolate,
                DirectHandle::<JSReceiver>::new_T_669::<JSObject>(holder),
                DirectHandle::<Name>::new_T_669::<Symbol>(symbol),
            )
            .ToHandleChecked(),
        );
        if !IsUndefined(table_or_undefined.internal_op_deref_const_1a7e3()) {
            return internal_Cast_T_SourceLocation_520_cef79::<Object, NameDictionary>(
                table_or_undefined,
                SourceLocation::CurrentIfDebug(),
            );
        }
        let provider = IndexedDebugProxy::<T, ID, Provider>::GetProvider_DirectHandle_JSObject(holder, isolate);
        let count = StructProxyImpl::<T, ID, Provider>::Count(isolate, provider);
        let mut table =
            NameDictionary::New_Isolate(isolate, count as i32, allocation_type::kYoung, USE_DEFAULT_MINIMUM_CAPACITY);
        for index in 0..count {
            let _scope = rt::scoped(HandleScope::new(isolate));
            let key = StructProxyImpl::<T, ID, Provider>::GetName(isolate, provider, index);
            if HashTable::<NameDictionary, NameDictionaryShape>::FindEntry_DirectHandle_Name::<
                { NameDictionaryShape::kMatchNeedsHoleCheck },
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
            >(
                table.internal_op_arrow_const_e867b().op_arrow() as *mut HashTable<NameDictionary, NameDictionaryShape>,
                isolate,
                DirectHandle::<Name>::new_T_669::<String_>(key),
            )
            .is_found()
            {
                continue;
            }
            let value = DirectHandle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(index as i32), isolate);
            table = BaseNameDictionary::<NameDictionary, NameDictionaryShape>::Add_Handle(
                isolate,
                table,
                DirectHandle::<Name>::new_T_669::<String_>(key),
                DirectHandle::<Object>::new_T_669::<Smi>(value),
                PropertyDetails::Empty(property_cell_type::kNoCell),
                std::ptr::null_mut::<InternalIndex>(),
            )
            .ToHandleChecked();
        }
        Object::SetProperty_Isolate_ptr(
            isolate,
            DirectHandle::<JSAny>::new_T_669::<JSObject>(holder),
            DirectHandle::<Name>::new_T_669::<Symbol>(symbol),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<NameDictionary>(table),
            store_origin::kMaybeKeyed,
            v8_Nothing_135_f3b17(),
        )
        .Check();
        DirectHandle::<NameDictionary>::internal_new_T_674_f08ef(table)
    }

    #[inline]
    pub unsafe fn local_FindName_Local_Name_T_264_abecd<V: Copy, const N: u32, const M: u32>(
        name: Local<crate::include::v8_primitive::Name>,
        info: *const PropertyCallbackInfo<V>,
    ) -> __Cr_optional_15d95<u32> {
        if !Value::IsString(Local::<crate::include::v8_primitive::Name>::op_arrow(&raw const name) as *const Value) {
            return __Cr_optional_15d95::<u32>::__Cr_new_dfa05();
        }
        let name_str = Utils::OpenHandle_String__ptr(
            Local::<crate::include::v8_primitive::String_>::op_deref(
                &name.v8_As_const_432_fa655::<crate::include::v8_primitive::String_>(),
            ),
            false,
        );
        if String_::length(name_str.internal_op_arrow_const_e867b().op_arrow()) == 0
            || String_::Get(name_str.internal_op_arrow_const_e867b().op_arrow(), 0) != b'$' as u16
        {
            return __Cr_optional_15d95::<u32>::__Cr_new_dfa05();
        }
        let isolate = IndexedDebugProxy::<T, ID, Provider>::GetIsolate::<V, N>(info);
        let table = Self::local_GetNameTable_DirectHandle_JSObject_Isolate_ptr_0f4af(
            IndexedDebugProxy::<T, ID, Provider>::GetHolder::<V, M>(info),
            isolate,
        );
        let entry = HashTable::<NameDictionary, NameDictionaryShape>::FindEntry_DirectHandle_Name::<
            { NameDictionaryShape::kMatchNeedsHoleCheck },
            { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
            { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
        >(
            table.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut HashTable<NameDictionary, NameDictionaryShape>,
            isolate,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(name_str),
        );
        if entry.is_found() {
            return __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(Smi::ToInt(
                Dictionary::<NameDictionary, NameDictionaryShape>::internal_ValueAt_InternalIndex_cb55b::<
                    { NameDictionary::kEntryValueIndex },
                    { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                    { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
                >(
                    table.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                    entry,
                ),
            ));
        }
        __Cr_optional_15d95::<u32>::__Cr_new_dfa05()
    }
}

impl NamedDebugProxy<FunctionsProxy, 0> {
    #[inline]
    pub unsafe fn local_FindName_Local_Name_T_264_98e1b<V: Copy, const N: u32, const M: u32>(
        name: Local<crate::include::v8_primitive::Name>,
        info: *const PropertyCallbackInfo<V>,
    ) -> __Cr_optional_15d95<u32> {
        if !Value::IsString(Local::<crate::include::v8_primitive::Name>::op_arrow(&raw const name) as *const Value) {
            return __Cr_optional_15d95::<u32>::__Cr_new_dfa05();
        }
        let name_str = Utils::OpenHandle_String__ptr(
            Local::<crate::include::v8_primitive::String_>::op_deref(
                &name.v8_As_const_432_fa655::<crate::include::v8_primitive::String_>(),
            ),
            false,
        );
        if String_::length(name_str.internal_op_arrow_const_e867b().op_arrow()) == 0
            || String_::Get(name_str.internal_op_arrow_const_e867b().op_arrow(), 0) != b'$' as u16
        {
            return __Cr_optional_15d95::<u32>::__Cr_new_dfa05();
        }
        let isolate = IndexedDebugProxy_FunctionsProxy_0_e7f0::GetIsolate::<V, N>(info);
        let table = <NamedDebugProxy<FunctionsProxy, 0>>::local_GetNameTable_DirectHandle_JSObject_Isolate_ptr_a645d(
            IndexedDebugProxy_FunctionsProxy_0_e7f0::GetHolder::<V, M>(info),
            isolate,
        );
        let entry = HashTable::<NameDictionary, NameDictionaryShape>::FindEntry_DirectHandle_Name::<
            { NameDictionaryShape::kMatchNeedsHoleCheck },
            { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
            { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
        >(
            table.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut HashTable<NameDictionary, NameDictionaryShape>,
            isolate,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(name_str),
        );
        if entry.is_found() {
            return __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(Smi::ToInt(
                Dictionary::<NameDictionary, NameDictionaryShape>::internal_ValueAt_InternalIndex_cb55b::<
                    { NameDictionary::kEntryValueIndex },
                    { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                    { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
                >(
                    table.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                    entry,
                ),
            ));
        }
        __Cr_optional_15d95::<u32>::__Cr_new_dfa05()
    }
}

impl NamedDebugProxy<GlobalsProxy, 1> {
    #[inline]
    pub unsafe fn local_FindName_Local_Name_T_264_ca2e5<V: Copy, const N: u32, const M: u32>(
        name: Local<crate::include::v8_primitive::Name>,
        info: *const PropertyCallbackInfo<V>,
    ) -> __Cr_optional_15d95<u32> {
        if !Value::IsString(Local::<crate::include::v8_primitive::Name>::op_arrow(&raw const name) as *const Value) {
            return __Cr_optional_15d95::<u32>::__Cr_new_dfa05();
        }
        let name_str = Utils::OpenHandle_String__ptr(
            Local::<crate::include::v8_primitive::String_>::op_deref(
                &name.v8_As_const_432_fa655::<crate::include::v8_primitive::String_>(),
            ),
            false,
        );
        if String_::length(name_str.internal_op_arrow_const_e867b().op_arrow()) == 0
            || String_::Get(name_str.internal_op_arrow_const_e867b().op_arrow(), 0) != b'$' as u16
        {
            return __Cr_optional_15d95::<u32>::__Cr_new_dfa05();
        }
        let isolate = IndexedDebugProxy_GlobalsProxy_1_a672::GetIsolate::<V, N>(info);
        let table = <NamedDebugProxy<GlobalsProxy, 1>>::local_GetNameTable_DirectHandle_JSObject_Isolate_ptr_305c0(
            IndexedDebugProxy_GlobalsProxy_1_a672::GetHolder::<V, M>(info),
            isolate,
        );
        let entry = HashTable::<NameDictionary, NameDictionaryShape>::FindEntry_DirectHandle_Name::<
            { NameDictionaryShape::kMatchNeedsHoleCheck },
            { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
            { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
        >(
            table.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut HashTable<NameDictionary, NameDictionaryShape>,
            isolate,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(name_str),
        );
        if entry.is_found() {
            return __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(Smi::ToInt(
                Dictionary::<NameDictionary, NameDictionaryShape>::internal_ValueAt_InternalIndex_cb55b::<
                    { NameDictionary::kEntryValueIndex },
                    { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                    { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
                >(
                    table.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                    entry,
                ),
            ));
        }
        __Cr_optional_15d95::<u32>::__Cr_new_dfa05()
    }
}

impl NamedDebugProxy_LocalsProxy_5_FixedArray {
    #[inline]
    pub unsafe fn local_FindName_Local_Name_T_264_d7f2d<V: Copy, const N: u32, const M: u32>(
        name: Local<crate::include::v8_primitive::Name>,
        info: *const PropertyCallbackInfo<V>,
    ) -> __Cr_optional_15d95<u32> {
        if !Value::IsString(Local::<crate::include::v8_primitive::Name>::op_arrow(&raw const name) as *const Value) {
            return __Cr_optional_15d95::<u32>::__Cr_new_dfa05();
        }
        let name_str = Utils::OpenHandle_String__ptr(
            Local::<crate::include::v8_primitive::String_>::op_deref(
                &name.v8_As_const_432_fa655::<crate::include::v8_primitive::String_>(),
            ),
            false,
        );
        if String_::length(name_str.internal_op_arrow_const_e867b().op_arrow()) == 0
            || String_::Get(name_str.internal_op_arrow_const_e867b().op_arrow(), 0) != b'$' as u16
        {
            return __Cr_optional_15d95::<u32>::__Cr_new_dfa05();
        }
        let isolate = IndexedDebugProxy_LocalsProxy_5_FixedArray::GetIsolate::<V, N>(info);
        let table =
            NamedDebugProxy_LocalsProxy_5_FixedArray::local_GetNameTable_DirectHandle_JSObject_Isolate_ptr_c99ea(
                IndexedDebugProxy_LocalsProxy_5_FixedArray::GetHolder::<V, M>(info),
                isolate,
            );
        let entry = HashTable::<NameDictionary, NameDictionaryShape>::FindEntry_DirectHandle_Name::<
            { NameDictionaryShape::kMatchNeedsHoleCheck },
            { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
            { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
        >(
            table.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut HashTable<NameDictionary, NameDictionaryShape>,
            isolate,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(name_str),
        );
        if entry.is_found() {
            return __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(Smi::ToInt(
                Dictionary::<NameDictionary, NameDictionaryShape>::internal_ValueAt_InternalIndex_cb55b::<
                    { NameDictionary::kEntryValueIndex },
                    { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                    { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
                >(
                    table.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                    entry,
                ),
            ));
        }
        __Cr_optional_15d95::<u32>::__Cr_new_dfa05()
    }
}

impl NamedDebugProxy<MemoriesProxy, 2> {
    #[inline]
    pub unsafe fn local_FindName_Local_Name_T_264_2b1f5<V: Copy, const N: u32, const M: u32>(
        name: Local<crate::include::v8_primitive::Name>,
        info: *const PropertyCallbackInfo<V>,
    ) -> __Cr_optional_15d95<u32> {
        if !Value::IsString(Local::<crate::include::v8_primitive::Name>::op_arrow(&raw const name) as *const Value) {
            return __Cr_optional_15d95::<u32>::__Cr_new_dfa05();
        }
        let name_str = Utils::OpenHandle_String__ptr(
            Local::<crate::include::v8_primitive::String_>::op_deref(
                &name.v8_As_const_432_fa655::<crate::include::v8_primitive::String_>(),
            ),
            false,
        );
        if String_::length(name_str.internal_op_arrow_const_e867b().op_arrow()) == 0
            || String_::Get(name_str.internal_op_arrow_const_e867b().op_arrow(), 0) != b'$' as u16
        {
            return __Cr_optional_15d95::<u32>::__Cr_new_dfa05();
        }
        let isolate = IndexedDebugProxy_MemoriesProxy_2_acf6::GetIsolate::<V, N>(info);
        let table = <NamedDebugProxy<MemoriesProxy, 2>>::local_GetNameTable_DirectHandle_JSObject_Isolate_ptr_74b72(
            IndexedDebugProxy_MemoriesProxy_2_acf6::GetHolder::<V, M>(info),
            isolate,
        );
        let entry = HashTable::<NameDictionary, NameDictionaryShape>::FindEntry_DirectHandle_Name::<
            { NameDictionaryShape::kMatchNeedsHoleCheck },
            { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
            { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
        >(
            table.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut HashTable<NameDictionary, NameDictionaryShape>,
            isolate,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(name_str),
        );
        if entry.is_found() {
            return __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(Smi::ToInt(
                Dictionary::<NameDictionary, NameDictionaryShape>::internal_ValueAt_InternalIndex_cb55b::<
                    { NameDictionary::kEntryValueIndex },
                    { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                    { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
                >(
                    table.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                    entry,
                ),
            ));
        }
        __Cr_optional_15d95::<u32>::__Cr_new_dfa05()
    }
}

impl NamedDebugProxy<TablesProxy, 3> {
    #[inline]
    pub unsafe fn local_FindName_Local_Name_T_264_e00ef<V: Copy, const N: u32, const M: u32>(
        name: Local<crate::include::v8_primitive::Name>,
        info: *const PropertyCallbackInfo<V>,
    ) -> __Cr_optional_15d95<u32> {
        if !Value::IsString(Local::<crate::include::v8_primitive::Name>::op_arrow(&raw const name) as *const Value) {
            return __Cr_optional_15d95::<u32>::__Cr_new_dfa05();
        }
        let name_str = Utils::OpenHandle_String__ptr(
            Local::<crate::include::v8_primitive::String_>::op_deref(
                &name.v8_As_const_432_fa655::<crate::include::v8_primitive::String_>(),
            ),
            false,
        );
        if String_::length(name_str.internal_op_arrow_const_e867b().op_arrow()) == 0
            || String_::Get(name_str.internal_op_arrow_const_e867b().op_arrow(), 0) != b'$' as u16
        {
            return __Cr_optional_15d95::<u32>::__Cr_new_dfa05();
        }
        let isolate = IndexedDebugProxy_TablesProxy_3_WasmInstanceObject::GetIsolate::<V, N>(info);
        let table = <NamedDebugProxy<TablesProxy, 3>>::local_GetNameTable_DirectHandle_JSObject_Isolate_ptr_cf2d4(
            IndexedDebugProxy_TablesProxy_3_WasmInstanceObject::GetHolder::<V, M>(info),
            isolate,
        );
        let entry = HashTable::<NameDictionary, NameDictionaryShape>::FindEntry_DirectHandle_Name::<
            { NameDictionaryShape::kMatchNeedsHoleCheck },
            { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
            { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
        >(
            table.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut HashTable<NameDictionary, NameDictionaryShape>,
            isolate,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(name_str),
        );
        if entry.is_found() {
            return __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(Smi::ToInt(
                Dictionary::<NameDictionary, NameDictionaryShape>::internal_ValueAt_InternalIndex_cb55b::<
                    { NameDictionary::kEntryValueIndex },
                    { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                    { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
                >(
                    table.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                    entry,
                ),
            ));
        }
        __Cr_optional_15d95::<u32>::__Cr_new_dfa05()
    }
}

/// This class implements the "functions" proxy.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionsProxy {
    pub _empty: u8,
}

pub static FunctionsProxy_kClassName: rt::Const<*const i8> = rt::Const::new(c"Functions".as_ptr());

impl FunctionsProxy {
    #[inline]
    pub unsafe fn Count(isolate: *mut Isolate, instance: DirectHandle<WasmInstanceObject>) -> u32 {
        vector_WasmFunction::size(
            &raw const (*WasmTrustedInstanceData::module(
                WasmInstanceObject::trusted_data(
                    instance.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    IsolateForSandbox::new_Isolate(isolate),
                )
                .op_arrow(),
            ))
            .functions,
        ) as u32
    }

    #[inline]
    pub unsafe fn Get(
        isolate: *mut Isolate,
        instance: DirectHandle<WasmInstanceObject>,
        index: u32,
    ) -> DirectHandle<Object> {
        let trusted_data = DirectHandle::<WasmTrustedInstanceData>::internal_new_T_Isolate_ptr_439a9(
            WasmInstanceObject::trusted_data(
                instance.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            ),
            isolate,
        );
        let func_ref =
            WasmTrustedInstanceData::GetOrCreateFuncRef(isolate, trusted_data, index as i32, kPrecreateExternal);
        let internal_function = DirectHandle::<WasmInternalFunction>::internal_new_T_Isolate_ptr_439a9(
            WasmFuncRef::internal(
                func_ref.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            ),
            isolate,
        );
        DirectHandle::<Object>::new_T_669::<JSFunction>(WasmInternalFunction::GetOrCreateExternal(internal_function))
    }

    #[inline]
    pub unsafe fn GetName(
        isolate: *mut Isolate,
        instance: DirectHandle<WasmInstanceObject>,
        index: u32,
    ) -> DirectHandle<String_> {
        let instance_data = DirectHandle::<WasmTrustedInstanceData>::internal_new_T_Isolate_ptr_439a9(
            WasmInstanceObject::trusted_data(
                instance.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            ),
            isolate,
        );
        GetWasmFunctionDebugName(isolate, instance_data, index)
    }
}

/// This class implements the "globals" proxy.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalsProxy {
    pub _empty: u8,
}

pub static GlobalsProxy_kClassName: rt::Const<*const i8> = rt::Const::new(c"Globals".as_ptr());

impl GlobalsProxy {
    #[inline]
    pub unsafe fn Count(isolate: *mut Isolate, instance: DirectHandle<WasmInstanceObject>) -> u32 {
        vector_WasmGlobal::size(
            &raw const (*WasmTrustedInstanceData::module(
                WasmInstanceObject::trusted_data(
                    instance.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    IsolateForSandbox::new_Isolate(isolate),
                )
                .op_arrow(),
            ))
            .globals,
        ) as u32
    }

    #[inline]
    pub unsafe fn Get(
        isolate: *mut Isolate,
        instance: DirectHandle<WasmInstanceObject>,
        index: u32,
    ) -> DirectHandle<Object> {
        let trusted_instance_data = WasmInstanceObject::trusted_data(
            instance.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            IsolateForSandbox::new_Isolate(isolate),
        );
        DirectHandle::<Object>::new_T_669::<WasmValueObject>(WasmValueObject::New(
            isolate,
            &WasmTrustedInstanceData::GetGlobalValue(
                trusted_instance_data.op_arrow(),
                isolate,
                vector_WasmGlobal::op_index_const(
                    &raw const (*WasmTrustedInstanceData::module(trusted_instance_data.op_arrow())).globals,
                    index as usize,
                ),
            ),
        ))
    }

    #[inline]
    pub unsafe fn GetName(
        isolate: *mut Isolate,
        instance: DirectHandle<WasmInstanceObject>,
        index: u32,
    ) -> DirectHandle<String_> {
        let mut native_module = WasmModuleObject::native_module(
            WasmInstanceObject::module_object(instance.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                .op_arrow(),
        );
        let _native_module = rt::guard(&raw mut native_module);
        let names = NativeModule::GetNamesProvider(CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut native_module));
        rt::local!(sb, StringBuilder);
        StringBuilder::ctor(sb);
        let _sb = rt::guard(sb);
        NamesProvider::PrintGlobalName(names, sb, index, NamesProvider::kDontPrintIndex);
        ToInternalString(sb, isolate)
    }
}

/// This class implements the "memories" proxy.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoriesProxy {
    pub _empty: u8,
}

pub static MemoriesProxy_kClassName: rt::Const<*const i8> = rt::Const::new(c"Memories".as_ptr());

impl MemoriesProxy {
    #[inline]
    pub unsafe fn Count(isolate: *mut Isolate, instance: DirectHandle<WasmInstanceObject>) -> u32 {
        *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            WasmTrustedInstanceData::memory_objects(
                WasmInstanceObject::trusted_data(
                    instance.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    IsolateForSandbox::new_Isolate(isolate),
                )
                .op_arrow(),
            )
            .op_arrow() as *const FixedArrayBase,
        ))
    }

    #[inline]
    pub unsafe fn Get(
        isolate: *mut Isolate,
        instance: DirectHandle<WasmInstanceObject>,
        index: u32,
    ) -> DirectHandle<Object> {
        DirectHandle::<Object>::new_T_669::<WasmMemoryObject>(internal_direct_handle_T_Isolate_ptr_140_6c2a3::<
            WasmMemoryObject,
        >(
            WasmTrustedInstanceData::memory_object(
                WasmInstanceObject::trusted_data(
                    instance.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    IsolateForSandbox::new_Isolate(isolate),
                )
                .op_arrow(),
                index as i32,
            ),
            isolate,
        ))
    }

    #[inline]
    pub unsafe fn GetName(
        isolate: *mut Isolate,
        instance: DirectHandle<WasmInstanceObject>,
        index: u32,
    ) -> DirectHandle<String_> {
        let mut native_module = WasmModuleObject::native_module(
            WasmInstanceObject::module_object(instance.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                .op_arrow(),
        );
        let _native_module = rt::guard(&raw mut native_module);
        let names = NativeModule::GetNamesProvider(CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut native_module));
        rt::local!(sb, StringBuilder);
        StringBuilder::ctor(sb);
        let _sb = rt::guard(sb);
        NamesProvider::PrintMemoryName(names, sb, index, NamesProvider::kDontPrintIndex);
        ToInternalString(sb, isolate)
    }
}

/// This class implements the "tables" proxy.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TablesProxy {
    pub _empty: u8,
}

pub static TablesProxy_kClassName: rt::Const<*const i8> = rt::Const::new(c"Tables".as_ptr());

impl TablesProxy {
    #[inline]
    pub unsafe fn Count(isolate: *mut Isolate, instance: DirectHandle<WasmInstanceObject>) -> u32 {
        *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            WasmTrustedInstanceData::tables(
                WasmInstanceObject::trusted_data(
                    instance.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    IsolateForSandbox::new_Isolate(isolate),
                )
                .op_arrow(),
            )
            .op_arrow() as *const FixedArrayBase,
        ))
    }

    #[inline]
    pub unsafe fn Get(
        isolate: *mut Isolate,
        instance: DirectHandle<WasmInstanceObject>,
        index: u32,
    ) -> DirectHandle<Object> {
        direct_handle_Object(
            <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                WasmTrustedInstanceData::tables(
                    WasmInstanceObject::trusted_data(
                        instance.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        IsolateForSandbox::new_Isolate(isolate),
                    )
                    .op_arrow(),
                )
                .op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
                index,
            ),
            isolate,
        )
    }

    #[inline]
    pub unsafe fn GetName(
        isolate: *mut Isolate,
        instance: DirectHandle<WasmInstanceObject>,
        index: u32,
    ) -> DirectHandle<String_> {
        let mut native_module = WasmModuleObject::native_module(
            WasmInstanceObject::module_object(instance.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                .op_arrow(),
        );
        let _native_module = rt::guard(&raw mut native_module);
        let names = NativeModule::GetNamesProvider(CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut native_module));
        rt::local!(sb, StringBuilder);
        StringBuilder::ctor(sb);
        let _sb = rt::guard(sb);
        NamesProvider::PrintTableName(names, sb, index, NamesProvider::kDontPrintIndex);
        ToInternalString(sb, isolate)
    }
}

/// This class implements the "locals" proxy.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalsProxy {
    pub _empty: u8,
}

pub static LocalsProxy_kClassName: rt::Const<*const i8> = rt::Const::new(c"Locals".as_ptr());

impl LocalsProxy {
    #[inline]
    pub unsafe fn Create(frame: *mut WasmFrame) -> DirectHandle<JSObject> {
        let isolate = StackFrame::isolate(frame as *const StackFrame);
        let debug_info = NativeModule::GetDebugInfo(WasmFrame::native_module(frame));
        // TODO(bmeurer): Check if pc is inspectable.
        let count = DebugInfo::GetNumLocals(debug_info, StackFrame::pc(frame as *const StackFrame), isolate);
        let function =
            *DebugInfo::GetFunctionAtAddress(debug_info, StackFrame::pc(frame as *const StackFrame), isolate);
        let values = FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            count.wrapping_add(2) as u32,
            allocation_type::kYoung,
            AllocationHint::new(),
        );
        for i in 0..count {
            let value = WasmValueObject::New(
                isolate,
                &DebugInfo::GetLocalValue(
                    debug_info,
                    i,
                    StackFrame::pc(frame as *const StackFrame),
                    StackFrame::fp(frame as *const StackFrame),
                    GetDebugBreakFp(frame),
                    isolate,
                ),
            );
            <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                values.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i as u32,
                Tagged_Object::new_TaggedImpl_1_usize(value.internal_op_deref_const_6bcd5().base.base),
                kDefaultMode,
            );
        }
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            values.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            count as u32,
            Tagged_Object::new_TaggedImpl_1_usize(
                WasmInstanceObject::module_object(
                    ((**(frame as *const *const WasmFrame_vtable)).wasm_instance)(frame).op_arrow(),
                )
                .base
                .base,
            ),
            kDefaultMode,
        );
        <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
            values.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            count.wrapping_add(1) as u32,
            Smi::FromInt(function.func_index as i32),
        );
        IndexedDebugProxy_LocalsProxy_5_FixedArray::local_Create_Isolate_ptr_DirectHandle_FixedArray_bool_3f8d6(
            isolate,
            DirectHandle::<FixedArray>::internal_new_T_674_f08ef(values),
            true,
        )
    }

    #[inline]
    pub unsafe fn Count(isolate: *mut Isolate, values: DirectHandle<FixedArray>) -> u32 {
        let len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            values.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ));
        len.wrapping_sub(2)
    }

    #[inline]
    pub unsafe fn Get(isolate: *mut Isolate, values: DirectHandle<FixedArray>, index: u32) -> DirectHandle<Object> {
        direct_handle_Object(
            <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                values.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
                index,
            ),
            isolate,
        )
    }

    #[inline]
    pub unsafe fn GetName(
        isolate: *mut Isolate,
        values: DirectHandle<FixedArray>,
        index: u32,
    ) -> DirectHandle<String_> {
        let count = Self::Count(isolate, values);
        let mut native_module = WasmModuleObject::native_module(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmModuleObject>(
                <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                    values.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase<FixedArray, Object>,
                    count,
                ),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
        );
        let _native_module = rt::guard(&raw mut native_module);
        let function_index = Smi::ToInt(Tagged_Object::new_TaggedImpl_1_usize(
            Cast_Smi_Object_Tagged(
                <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                    values.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase<FixedArray, Object>,
                    count.wrapping_add(1),
                ),
                SourceLocation::CurrentIfDebug(),
            )
            .base,
        ));
        let names = NativeModule::GetNamesProvider(CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut native_module));
        rt::local!(sb, StringBuilder);
        StringBuilder::ctor(sb);
        let _sb = rt::guard(sb);
        NamesProvider::PrintLocalName(names, sb, function_index as u32, index, NamesProvider::kDontPrintIndex);
        ToInternalString(sb, isolate)
    }
}

/// This class implements the "stack" proxy (which offers only indexed access).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackProxy {
    pub _empty: u8,
}

pub static StackProxy_kClassName: rt::Const<*const i8> = rt::Const::new(c"Stack".as_ptr());

impl StackProxy {
    #[inline]
    pub unsafe fn Create(frame: *mut WasmFrame) -> DirectHandle<JSObject> {
        let isolate = StackFrame::isolate(frame as *const StackFrame);
        let debug_info = NativeModule::GetDebugInfo(WasmTrustedInstanceData::native_module(
            ((**(frame as *const *const WasmFrame_vtable)).trusted_instance_data)(frame).op_arrow(),
        ));
        let count = DebugInfo::GetStackDepth(debug_info, StackFrame::pc(frame as *const StackFrame), isolate);
        let values = FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            count as u32,
            allocation_type::kYoung,
            AllocationHint::new(),
        );
        for i in 0..count {
            let value = WasmValueObject::New(
                isolate,
                &DebugInfo::GetStackValue(
                    debug_info,
                    i,
                    StackFrame::pc(frame as *const StackFrame),
                    StackFrame::fp(frame as *const StackFrame),
                    GetDebugBreakFp(frame),
                    isolate,
                ),
            );
            <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                values.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i as u32,
                Tagged_Object::new_TaggedImpl_1_usize(value.internal_op_deref_const_6bcd5().base.base),
                kDefaultMode,
            );
        }
        IndexedDebugProxy_StackProxy_6_FixedArray::local_Create_Isolate_ptr_DirectHandle_FixedArray_bool_3eae4(
            isolate,
            DirectHandle::<FixedArray>::internal_new_T_674_f08ef(values),
            true,
        )
    }

    #[inline]
    pub unsafe fn Count(isolate: *mut Isolate, values: DirectHandle<FixedArray>) -> u32 {
        *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            values.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ))
    }

    #[inline]
    pub unsafe fn Get(isolate: *mut Isolate, values: DirectHandle<FixedArray>, index: u32) -> DirectHandle<Object> {
        direct_handle_Object(
            <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                values.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
                index,
            ),
            isolate,
        )
    }
}

/// Creates FixedArray with size |kNumInstanceProxies| as cache on-demand
/// on the |instance|, stored under the |wasm_debug_proxy_cache_symbol|.
/// This is used to cache the various instance debug proxies (functions,
/// globals, tables, and memories) on the WasmInstanceObject.
pub unsafe fn GetOrCreateInstanceProxyCache(
    isolate: *mut Isolate,
    instance: DirectHandle<WasmInstanceObject>,
) -> DirectHandle<FixedArray> {
    let mut cache = DirectHandle::<Object>::new();
    let symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_wasm_debug_proxy_cache_symbol_a22b8(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        ),
    );
    if !Object::GetProperty_Isolate_ptr(
        isolate,
        DirectHandle::<JSAny>::new_T_669::<WasmInstanceObject>(instance),
        DirectHandle::<Name>::new_T_669::<Symbol>(symbol),
    )
    .internal_ToHandle_T_const_35_257d1(&raw mut cache)
        || IsUndefined(cache.internal_op_deref_const_1a7e3())
    {
        cache = DirectHandle::<Object>::internal_new_T_674_84c5b::<FixedArray>(
            FactoryBase::<Factory>::internal_NewFixedArrayWithHoles_u32_AllocationType_83282(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                kNumInstanceProxies,
                allocation_type::kYoung,
            ),
        );
        Object::SetProperty_Isolate_ptr(
            isolate,
            DirectHandle::<JSAny>::new_T_669::<WasmInstanceObject>(instance),
            DirectHandle::<Name>::new_T_669::<Symbol>(symbol),
            cache,
            store_origin::kMaybeKeyed,
            v8_Nothing_135_f3b17(),
        )
        .Check();
    }
    internal_Cast_T_SourceLocation_520_cef79::<Object, FixedArray>(cache, SourceLocation::CurrentIfDebug())
}

/// Creates an instance of the |Proxy| on-demand and caches that on the
/// |instance|.
pub unsafe fn GetOrCreateInstanceProxy_FunctionsProxy(
    isolate: *mut Isolate,
    instance: DirectHandle<WasmInstanceObject>,
) -> DirectHandle<JSObject> {
    let proxies = GetOrCreateInstanceProxyCache(isolate, instance);
    if !FixedArray::is_the_hole(
        proxies.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        isolate,
        IndexedDebugProxy_FunctionsProxy_0_e7f0::local_kId_c9490,
    ) {
        return internal_direct_handle_T_Isolate_ptr_140_6c2a3::<JSObject>(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSObject>(
                <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                    proxies.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase<FixedArray, Object>,
                    IndexedDebugProxy_FunctionsProxy_0_e7f0::local_kId_c9490,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
    }
    let proxy =
        IndexedDebugProxy_FunctionsProxy_0_e7f0::local_Create_Isolate_ptr_DirectHandle_WasmInstanceObject_boo_ae67b(
            isolate, instance, true,
        );
    <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
        proxies.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        IndexedDebugProxy_FunctionsProxy_0_e7f0::local_kId_c9490,
        Tagged_Object::new_TaggedImpl_1_usize(proxy.internal_op_deref_const_6bcd5().base.base),
        kDefaultMode,
    );
    proxy
}

pub unsafe fn GetOrCreateInstanceProxy_GlobalsProxy(
    isolate: *mut Isolate,
    instance: DirectHandle<WasmInstanceObject>,
) -> DirectHandle<JSObject> {
    let proxies = GetOrCreateInstanceProxyCache(isolate, instance);
    if !FixedArray::is_the_hole(
        proxies.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        isolate,
        IndexedDebugProxy_GlobalsProxy_1_a672::local_kId_be190,
    ) {
        return internal_direct_handle_T_Isolate_ptr_140_6c2a3::<JSObject>(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSObject>(
                <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                    proxies.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase<FixedArray, Object>,
                    IndexedDebugProxy_GlobalsProxy_1_a672::local_kId_be190,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
    }
    let proxy =
        IndexedDebugProxy_GlobalsProxy_1_a672::local_Create_Isolate_ptr_DirectHandle_WasmInstanceObject_boo_76153(
            isolate, instance, true,
        );
    <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
        proxies.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        IndexedDebugProxy_GlobalsProxy_1_a672::local_kId_be190,
        Tagged_Object::new_TaggedImpl_1_usize(proxy.internal_op_deref_const_6bcd5().base.base),
        kDefaultMode,
    );
    proxy
}

pub unsafe fn GetOrCreateInstanceProxy_MemoriesProxy(
    isolate: *mut Isolate,
    instance: DirectHandle<WasmInstanceObject>,
) -> DirectHandle<JSObject> {
    let proxies = GetOrCreateInstanceProxyCache(isolate, instance);
    if !FixedArray::is_the_hole(
        proxies.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        isolate,
        IndexedDebugProxy_MemoriesProxy_2_acf6::local_kId_859af,
    ) {
        return internal_direct_handle_T_Isolate_ptr_140_6c2a3::<JSObject>(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSObject>(
                <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                    proxies.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase<FixedArray, Object>,
                    IndexedDebugProxy_MemoriesProxy_2_acf6::local_kId_859af,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
    }
    let proxy =
        IndexedDebugProxy_MemoriesProxy_2_acf6::local_Create_Isolate_ptr_DirectHandle_WasmInstanceObject_boo_a72d4(
            isolate, instance, true,
        );
    <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
        proxies.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        IndexedDebugProxy_MemoriesProxy_2_acf6::local_kId_859af,
        Tagged_Object::new_TaggedImpl_1_usize(proxy.internal_op_deref_const_6bcd5().base.base),
        kDefaultMode,
    );
    proxy
}

pub unsafe fn GetOrCreateInstanceProxy_TablesProxy(
    isolate: *mut Isolate,
    instance: DirectHandle<WasmInstanceObject>,
) -> DirectHandle<JSObject> {
    let proxies = GetOrCreateInstanceProxyCache(isolate, instance);
    if !FixedArray::is_the_hole(
        proxies.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        isolate,
        IndexedDebugProxy_TablesProxy_3_WasmInstanceObject::local_kId_f29ab,
    ) {
        return internal_direct_handle_T_Isolate_ptr_140_6c2a3::<JSObject>(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSObject>(
                <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                    proxies.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase<FixedArray, Object>,
                    IndexedDebugProxy_TablesProxy_3_WasmInstanceObject::local_kId_f29ab,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
    }
    let proxy = IndexedDebugProxy_TablesProxy_3_WasmInstanceObject::local_Create_Isolate_ptr_DirectHandle_WasmInstanceObject_boo_3411f(isolate, instance, true);
    <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
        proxies.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        IndexedDebugProxy_TablesProxy_3_WasmInstanceObject::local_kId_f29ab,
        Tagged_Object::new_TaggedImpl_1_usize(proxy.internal_op_deref_const_6bcd5().base.base),
        kDefaultMode,
    );
    proxy
}

/// This class implements the debug proxy for a given Wasm frame. The debug
/// proxy is used when evaluating JavaScript expressions on a wasm frame via
/// the inspector |Runtime.evaluateOnCallFrame()| API and enables developers
/// and extensions to inspect the WebAssembly engine state from JavaScript.
/// The proxy provides the following interface:
///
/// type WasmValue = {
///   type: string;
///   value: number | bigint | object | string;
/// };
/// type WasmFunction = (... args : WasmValue[]) = > WasmValue;
/// interface WasmInterface {
///   $globalX: WasmValue;
///   $varX: WasmValue;
///   $funcX(a : WasmValue /*, ...*/) : WasmValue;
///   readonly $memoryX : WebAssembly.Memory;
///   readonly $tableX : WebAssembly.Table;
///
///   readonly instance : WebAssembly.Instance;
///   readonly module : WebAssembly.Module;
///
///   readonly memories : {[nameOrIndex:string | number] : WebAssembly.Memory};
///   readonly tables : {[nameOrIndex:string | number] : WebAssembly.Table};
///   readonly stack : WasmValue[];
///   readonly globals : {[nameOrIndex:string | number] : WasmValue};
///   readonly locals : {[nameOrIndex:string | number] : WasmValue};
///   readonly functions : {[nameOrIndex:string | number] : WasmFunction};
/// }
///
/// The wasm index spaces memories, tables, stack, globals, locals, and
/// functions are JSObjects with interceptors that lazily produce values
/// either by index or by name (except for stack).
/// Only the names are reported by APIs such as Object.keys() and
/// Object.getOwnPropertyNames(), since the indices are not meant to be
/// used interactively by developers (in Chrome DevTools), but are provided
/// for WebAssembly language extensions. Also note that these JSObjects
/// all have null prototypes, to not confuse context lookup and to make
/// their purpose as dictionaries clear.
///
/// See http://doc/1VZOJrU2VsqOZe3IUzbwQWQQSZwgGySsm5119Ust1gUA and
/// http://bit.ly/devtools-wasm-entities for more details.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextProxy {
    pub _empty: u8,
}

impl ContextProxy {
    #[inline]
    pub unsafe fn Create(frame: *mut WasmFrame) -> DirectHandle<JSObject> {
        let isolate = StackFrame::isolate(frame as *const StackFrame);
        // leave map extensible
        let object_map = GetOrCreateDebugProxyMap(isolate, kContextProxy, Some(Self::CreateTemplate), false);
        let object = Factory::NewJSObjectFromMap(
            Isolate::factory(isolate),
            object_map,
            allocation_type::kYoung,
            MaybeDirectHandle::<AllocationSite>::new_T_259::<AllocationSite>(DirectHandle::<AllocationSite>::null()),
            new_js_object_type::kMaybeEmbedderFieldsAndApiWrapper,
        );
        let instance = DirectHandle::<WasmInstanceObject>::internal_new_T_Isolate_ptr_439a9(
            ((**(frame as *const *const WasmFrame_vtable)).wasm_instance)(frame),
            isolate,
        );
        JSObject::AddProperty(
            isolate,
            DirectHandle::<JSObject>::internal_new_T_674_f08ef(object),
            c"instance".as_ptr(),
            DirectHandle::<Object>::new_T_669::<WasmInstanceObject>(instance),
            FROZEN,
        );
        let module_object = DirectHandle::<WasmModuleObject>::internal_new_T_Isolate_ptr_439a9(
            WasmInstanceObject::module_object(instance.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        JSObject::AddProperty(
            isolate,
            DirectHandle::<JSObject>::internal_new_T_674_f08ef(object),
            c"module".as_ptr(),
            DirectHandle::<Object>::new_T_669::<WasmModuleObject>(module_object),
            FROZEN,
        );
        let locals = LocalsProxy::Create(frame);
        JSObject::AddProperty(
            isolate,
            DirectHandle::<JSObject>::internal_new_T_674_f08ef(object),
            c"locals".as_ptr(),
            DirectHandle::<Object>::new_T_669::<JSObject>(locals),
            FROZEN,
        );
        let stack = StackProxy::Create(frame);
        JSObject::AddProperty(
            isolate,
            DirectHandle::<JSObject>::internal_new_T_674_f08ef(object),
            c"stack".as_ptr(),
            DirectHandle::<Object>::new_T_669::<JSObject>(stack),
            FROZEN,
        );
        let memories = GetOrCreateInstanceProxy_MemoriesProxy(isolate, instance);
        JSObject::AddProperty(
            isolate,
            DirectHandle::<JSObject>::internal_new_T_674_f08ef(object),
            c"memories".as_ptr(),
            DirectHandle::<Object>::new_T_669::<JSObject>(memories),
            FROZEN,
        );
        let tables = GetOrCreateInstanceProxy_TablesProxy(isolate, instance);
        JSObject::AddProperty(
            isolate,
            DirectHandle::<JSObject>::internal_new_T_674_f08ef(object),
            c"tables".as_ptr(),
            DirectHandle::<Object>::new_T_669::<JSObject>(tables),
            FROZEN,
        );
        let globals = GetOrCreateInstanceProxy_GlobalsProxy(isolate, instance);
        JSObject::AddProperty(
            isolate,
            DirectHandle::<JSObject>::internal_new_T_674_f08ef(object),
            c"globals".as_ptr(),
            DirectHandle::<Object>::new_T_669::<JSObject>(globals),
            FROZEN,
        );
        let functions = GetOrCreateInstanceProxy_FunctionsProxy(isolate, instance);
        JSObject::AddProperty(
            isolate,
            DirectHandle::<JSObject>::internal_new_T_674_f08ef(object),
            c"functions".as_ptr(),
            DirectHandle::<Object>::new_T_669::<JSObject>(functions),
            FROZEN,
        );
        DirectHandle::<JSObject>::internal_new_T_674_f08ef(object)
    }

    #[inline]
    pub unsafe fn CreateTemplate(isolate: *mut crate::include::v8_isolate::Isolate) -> Local<FunctionTemplate> {
        let templ = FunctionTemplate::New(
            isolate,
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        ObjectTemplate::SetHandler(
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const templ),
            )),
            &NamedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandler(
                Some(Self::NamedGetter_plain),
                None,
                None,
                None,
                None,
                None,
                None,
                Local::<Data>::new(),
                property_handler_flags::kOnlyInterceptStrings | property_handler_flags::kHasNoSideEffect,
            ),
        );
        templ
    }

    #[inline]
    pub unsafe fn GetNamedProperty(
        isolate: *mut Isolate,
        receiver: DirectHandle<JSObject>,
        name: DirectHandle<String_>,
    ) -> MaybeDirectHandle<Object> {
        if String_::length(name.op_arrow().internal_op_arrow_const_e867b().op_arrow()) != 0
            && String_::Get(name.op_arrow().internal_op_arrow_const_e867b().op_arrow(), 0) == b'$' as u16
        {
            let kDelegateNames: [*const i8; 5] = [
                c"memories".as_ptr(),
                c"locals".as_ptr(),
                c"tables".as_ptr(),
                c"functions".as_ptr(),
                c"globals".as_ptr(),
            ];
            for delegate_name in rt::values_in(&raw const kDelegateNames) {
                let mut delegate = DirectHandle::<JSAny>::new();
                if !internal_Cast_T_SourceLocation_520_bf315::<Object, JSAny>(
                    JSReceiver::GetProperty(
                        isolate,
                        DirectHandle::<JSReceiver>::new_T_669::<JSObject>(receiver),
                        delegate_name,
                    ),
                    SourceLocation::CurrentIfDebug(),
                )
                .internal_To_T_const_85_50569(&raw mut delegate)
                {
                    return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
                }
                if !IsUndefined(delegate.internal_op_deref_const_8c205().base) {
                    let mut value = DirectHandle::<Object>::new();
                    if !Object::GetProperty_Isolate_ptr(
                        isolate,
                        delegate,
                        DirectHandle::<Name>::new_T_669::<String_>(name),
                    )
                    .internal_To_T_const_85_50569(&raw mut value)
                    {
                        return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
                    }
                    if !IsUndefined(value.internal_op_deref_const_1a7e3()) {
                        return MaybeDirectHandle::<Object>::new_T_259::<Object>(value);
                    }
                }
            }
        }
        MaybeDirectHandle::<Object>::new()
    }

    #[inline]
    pub unsafe fn NamedGetter(
        name: Local<crate::include::v8_primitive::Name>,
        info: *const PropertyCallbackInfo<Value>,
    ) -> Intercepted {
        let name_string = internal_Cast_T_SourceLocation_520_d4b93::<Name, String_>(
            Utils::OpenHandle_Name_ptr(Local::<crate::include::v8_primitive::Name>::op_deref(&raw const name), false),
            SourceLocation::CurrentIfDebug(),
        );
        let isolate = PropertyCallbackInfo::<Value>::GetIsolate::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info) as *mut Isolate;
        let holder = internal_Cast_T_SourceLocation_520_d4b93::<JSReceiver, JSObject>(
            Utils::OpenHandle_Object_ptr(
                Local::<crate::include::v8_object::Object>::op_deref(&PropertyCallbackInfo::<Value>::Holder::<
                    { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
                >(info)),
                false,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let mut value = DirectHandle::<Object>::new();
        if Self::GetNamedProperty(
            isolate,
            DirectHandle::<JSObject>::internal_new_T_674_f08ef(holder),
            DirectHandle::<String_>::internal_new_T_674_f08ef(name_string),
        )
        .internal_ToHandle_T_const_282_87837(&raw mut value)
        {
            ReturnValue::<Value>::Set_T::<Value>(
                &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                    { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
                >(info),
                Utils::ToLocal_DirectHandle_Object(value),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }

    pub unsafe fn NamedGetter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> Intercepted {
        Self::NamedGetter(rt::same_bytes(p0), p1)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugWasmScopeIterator {
    pub base: ScopeIterator,
    pub frame_: *mut WasmFrame,
    pub type_: ScopeIterator_ScopeType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugWasmScopeIterator_vtable {
    pub destroy: unsafe fn(*mut DebugWasmScopeIterator),
    pub delete: unsafe fn(*mut DebugWasmScopeIterator),
    pub Done: unsafe fn(*mut DebugWasmScopeIterator) -> bool,
    pub Advance: unsafe fn(*mut DebugWasmScopeIterator),
    pub GetType: unsafe fn(*mut DebugWasmScopeIterator) -> ScopeIterator_ScopeType,
    pub GetObject: unsafe fn(*mut DebugWasmScopeIterator) -> Local<crate::include::v8_object::Object>,
    pub GetFunctionDebugName: unsafe fn(*mut DebugWasmScopeIterator) -> Local<Value>,
    pub GetScriptId: unsafe fn(*mut DebugWasmScopeIterator) -> i32,
    pub HasLocationInfo: unsafe fn(*mut DebugWasmScopeIterator) -> bool,
    pub GetStartLocation: unsafe fn(*mut DebugWasmScopeIterator) -> Location,
    pub GetEndLocation: unsafe fn(*mut DebugWasmScopeIterator) -> Location,
    pub GetVariableInfo: unsafe fn(*mut DebugWasmScopeIterator) -> ScopeIterator_VariableInfo,
    pub SetVariableValue: unsafe fn(*mut DebugWasmScopeIterator, usize, usize) -> bool,
}

pub static DebugWasmScopeIterator_VTABLE: rt::Const<(rt::VTable<DebugWasmScopeIterator_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DebugWasmScopeIterator_vtable {
            destroy: DebugWasmScopeIterator::dtor,
            delete: |p0| unsafe {
                DebugWasmScopeIterator::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Done: DebugWasmScopeIterator::Done,
            Advance: DebugWasmScopeIterator::Advance,
            GetType: DebugWasmScopeIterator::GetType,
            GetObject: DebugWasmScopeIterator::GetObject,
            GetFunctionDebugName: DebugWasmScopeIterator::GetFunctionDebugName,
            GetScriptId: DebugWasmScopeIterator::GetScriptId,
            HasLocationInfo: DebugWasmScopeIterator::HasLocationInfo,
            GetStartLocation: DebugWasmScopeIterator::GetStartLocation,
            GetEndLocation: DebugWasmScopeIterator::GetEndLocation,
            GetVariableInfo: DebugWasmScopeIterator::GetVariableInfo,
            SetVariableValue: |p0, p1, p2| unsafe {
                DebugWasmScopeIterator::SetVariableValue(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
        },
    },));

impl DebugWasmScopeIterator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ScopeIterator::dtor(this as *mut ScopeIterator); }

    #[inline]
    pub unsafe fn new(frame: *mut WasmFrame) -> Self {
        let mut this =
            Self { base: ScopeIterator::new(), frame_: frame, type_: ScopeIterator::ScopeTypeWasmExpressionStack };
        this.base.vptr = &raw const DebugWasmScopeIterator_VTABLE.0.0.slots as *const rt::Table;
        // Skip local scope and expression stack scope if the frame is not
        // inspectable.
        if !WasmFrame::is_inspectable(frame) {
            this.type_ = ScopeIterator::ScopeTypeModule;
        }
        this
    }

    #[inline]
    pub unsafe fn Done(this: *mut Self) -> bool { (*this).type_ == ScopeIterator::ScopeTypeWith }

    #[inline]
    pub unsafe fn Advance(this: *mut Self) {
        match (*this).type_ {
            ScopeIterator::ScopeTypeWasmExpressionStack => {
                (*this).type_ = ScopeIterator::ScopeTypeLocal;
            }
            ScopeIterator::ScopeTypeLocal => {
                (*this).type_ = ScopeIterator::ScopeTypeModule;
            }
            ScopeIterator::ScopeTypeModule => {
                // We use ScopeTypeWith type as marker for done.
                (*this).type_ = ScopeIterator::ScopeTypeWith;
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    #[inline]
    pub unsafe fn GetType(this: *mut Self) -> ScopeIterator_ScopeType { (*this).type_ }

    #[inline]
    pub unsafe fn GetVariableInfo(this: *mut Self) -> ScopeIterator_VariableInfo {
        scope_iterator_variable_info::kAvailable
    }

    #[inline]
    pub unsafe fn GetObject(this: *mut Self) -> Local<crate::include::v8_object::Object> {
        let isolate = StackFrame::isolate((*this).frame_ as *const StackFrame);
        match (*this).type_ {
            ScopeIterator::ScopeTypeModule => {
                let instance = DirectHandle::<WasmInstanceObject>::internal_new_T_Isolate_ptr_439a9(
                    ((**((*this).frame_ as *const *const WasmFrame_vtable)).wasm_instance)((*this).frame_),
                    isolate,
                );
                let object = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewSlowJSObjectWithNullProto(
                    Isolate::factory(isolate),
                ));
                JSObject::AddProperty(
                    isolate,
                    object,
                    c"instance".as_ptr(),
                    DirectHandle::<Object>::new_T_669::<WasmInstanceObject>(instance),
                    FROZEN,
                );
                let module_object = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
                    <internal_Tagged_c3d49<JSObject>>::internal_new_T_768_2b277::<WasmModuleObject>(
                        WasmInstanceObject::module_object(
                            instance.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        ),
                    ),
                    isolate,
                );
                JSObject::AddProperty(
                    isolate,
                    object,
                    c"module".as_ptr(),
                    DirectHandle::<Object>::new_T_669::<JSObject>(module_object),
                    FROZEN,
                );
                if FunctionsProxy::Count(isolate, instance) != 0 {
                    JSObject::AddProperty(
                        isolate,
                        object,
                        c"functions".as_ptr(),
                        DirectHandle::<Object>::new_T_669::<JSObject>(GetOrCreateInstanceProxy_FunctionsProxy(
                            isolate, instance,
                        )),
                        FROZEN,
                    );
                }
                if GlobalsProxy::Count(isolate, instance) != 0 {
                    JSObject::AddProperty(
                        isolate,
                        object,
                        c"globals".as_ptr(),
                        DirectHandle::<Object>::new_T_669::<JSObject>(GetOrCreateInstanceProxy_GlobalsProxy(
                            isolate, instance,
                        )),
                        FROZEN,
                    );
                }
                if MemoriesProxy::Count(isolate, instance) != 0 {
                    JSObject::AddProperty(
                        isolate,
                        object,
                        c"memories".as_ptr(),
                        DirectHandle::<Object>::new_T_669::<JSObject>(GetOrCreateInstanceProxy_MemoriesProxy(
                            isolate, instance,
                        )),
                        FROZEN,
                    );
                }
                if TablesProxy::Count(isolate, instance) != 0 {
                    JSObject::AddProperty(
                        isolate,
                        object,
                        c"tables".as_ptr(),
                        DirectHandle::<Object>::new_T_669::<JSObject>(GetOrCreateInstanceProxy_TablesProxy(
                            isolate, instance,
                        )),
                        FROZEN,
                    );
                }
                Utils::ToLocal_DirectHandle_JSObject(object)
            }
            ScopeIterator::ScopeTypeLocal => Utils::ToLocal_DirectHandle_JSObject(LocalsProxy::Create((*this).frame_)),
            ScopeIterator::ScopeTypeWasmExpressionStack => {
                let object = Factory::NewSlowJSObjectWithNullProto(Isolate::factory(isolate));
                let stack = StackProxy::Create((*this).frame_);
                JSObject::AddProperty(
                    isolate,
                    DirectHandle::<JSObject>::internal_new_T_674_f08ef(object),
                    c"stack".as_ptr(),
                    DirectHandle::<Object>::new_T_669::<JSObject>(stack),
                    FROZEN,
                );
                Utils::ToLocal_Handle_JSObject(object)
            }
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    #[inline]
    pub unsafe fn GetFunctionDebugName(this: *mut Self) -> Local<Value> {
        Local::<Value>::new_T_373::<crate::include::v8_primitive::String_>(Utils::ToLocal_Handle_InternalizedString(
            FactoryBase::<Factory>::internal_empty_string_2ea47(Isolate::factory(StackFrame::isolate(
                (*this).frame_ as *const StackFrame,
            )) as *mut FactoryBase<Factory>),
        ))
    }

    #[inline]
    pub unsafe fn GetScriptId(this: *mut Self) -> i32 { -1 }

    #[inline]
    pub unsafe fn HasLocationInfo(this: *mut Self) -> bool { false }

    #[inline]
    pub unsafe fn GetStartLocation(this: *mut Self) -> Location {
        rt::local!(v_1, Location);
        Location::ctor(v_1);
        *v_1
    }

    #[inline]
    pub unsafe fn GetEndLocation(this: *mut Self) -> Location {
        rt::local!(v_1, Location);
        Location::ctor(v_1);
        *v_1
    }

    #[inline]
    pub unsafe fn SetVariableValue(
        this: *mut Self,
        name: Local<crate::include::v8_primitive::String_>,
        value: Local<Value>,
    ) -> bool {
        false
    }
}

pub unsafe fn WasmSimd128ToString(isolate: *mut Isolate, s128: Simd128) -> DirectHandle<String_> {
    // We use the canonical format as described in:
    // https://github.com/WebAssembly/simd/blob/master/proposals/simd/TextSIMD.md
    rt::local!(buffer, __Cr_array_b7f31<i8, 50>);
    let mut i32x4 = Simd128::to_i32x4(&raw const s128);
    SNPrintF(
        <__Cr_span_af3c9<i8>>::__Cr_new_T_456_04e8d::<50>(buffer),
        c"i32x4 0x%08X 0x%08X 0x%08X 0x%08X".as_ptr(),
        rt::va!(
            *__Cr_array_b7f31::<i32, 4>::op_index(&raw mut i32x4, 0),
            *__Cr_array_b7f31::<i32, 4>::op_index(&raw mut i32x4, 1),
            *__Cr_array_b7f31::<i32, 4>::op_index(&raw mut i32x4, 2),
            *__Cr_array_b7f31::<i32, 4>::op_index(&raw mut i32x4, 3)
        ),
    );
    DirectHandle::<String_>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            __Cr_array_b7f31::<i8, 50>::data(buffer),
            allocation_type::kYoung,
        ),
    )
}

pub unsafe fn GetRefTypeName(isolate: *mut Isolate, type_: CanonicalValueType) -> DirectHandle<String_> {
    rt::local!(name, StringBuilder);
    StringBuilder::ctor(name);
    let _name = rt::guard(name);
    CanonicalTypeNamesProvider::PrintValueType(GetCanonicalTypeNamesProvider(), name, type_);
    ToInternalString(name, isolate)
}

impl WasmValueObject {
    pub unsafe fn New_DirectHandle_String_(
        isolate: *mut Isolate,
        type_: DirectHandle<String_>,
        value: DirectHandle<Object>,
    ) -> DirectHandle<Self> {
        let maps = GetOrCreateDebugMaps(isolate);
        if FixedArray::is_the_hole(
            maps.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            isolate,
            kWasmValueMapIndex as u32,
        ) {
            let map = DirectHandle::<Map>::internal_new_T_674_f08ef(Factory::NewContextfulMapForCurrentContext(
                Isolate::factory(isolate),
                instance_types::WASM_VALUE_OBJECT_TYPE,
                Self::kSize as i32,
                TERMINAL_FAST_ELEMENTS_KIND,
                2,
                allocation_type::kMap,
            ));
            Map::EnsureDescriptorSlack(isolate, map, 2);
            Map::SetConstructor(
                map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                Tagged_Object::new_TaggedImpl_1_usize(
                    Isolate::object_function(isolate).internal_op_deref_const_a21ff().base.base,
                ),
                UPDATE_WRITE_BARRIER,
            );
            // type
            let mut d = Descriptor::DataField(
                isolate,
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_InternalizeString_string_view_d7074(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"type".as_ptr(),
                            __size_: 4,
                            _of: std::marker::PhantomData,
                        },
                    ),
                ),
                Self::kTypeOffset as i32,
                FROZEN,
                Representation::Tagged(),
                true,
            );
            Map::AppendDescriptor(map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), isolate, &raw mut d);
            // value
            let mut d = Descriptor::DataField(
                isolate,
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_InternalizeString_string_view_d7074(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"value".as_ptr(),
                            __size_: 5,
                            _of: std::marker::PhantomData,
                        },
                    ),
                ),
                Self::kValueOffset as i32,
                FROZEN,
                Representation::Tagged(),
                true,
            );
            Map::AppendDescriptor(map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), isolate, &raw mut d);
            Map::set_is_extensible(map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), false);
            <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                maps.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                kWasmValueMapIndex as u32,
                Tagged_Object::new_TaggedImpl_1_usize(map.internal_op_deref_const_6bcd5().base.base),
                kDefaultMode,
            );
        }
        let value_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
                <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                    maps.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase<FixedArray, Object>,
                    kWasmValueMapIndex as u32,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let object = internal_Cast_T_SourceLocation_520_d4b93::<JSObject, Self>(
            Factory::NewJSObjectFromMap(
                Isolate::factory(isolate),
                value_map,
                allocation_type::kYoung,
                MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        Self::set_type(
            object.internal_op_arrow_const_e867b().op_arrow(),
            type_.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_value(
            object.internal_op_arrow_const_e867b().op_arrow(),
            value.internal_op_deref_const_1a7e3(),
            UPDATE_WRITE_BARRIER,
        );
        DirectHandle::<Self>::internal_new_T_674_f08ef(object)
    }
}

/// This class implements a proxy for a single inspectable Wasm struct.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructProxyImpl<Subclass, const ID: u32, Struct> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Subclass, Struct)>,
}

pub type StructProxyImpl_CustomMapProxy_8_WasmCustomMap = StructProxyImpl<CustomMapProxy, 8, WasmCustomMap>;

pub type StructProxyImpl_StructProxy_7_WasmStruct = StructProxyImpl<StructProxy, 7, WasmStruct>;

pub static StructProxyImpl_kClassName: rt::Const<*const i8> = rt::Const::new(c"Struct".as_ptr());

impl StructProxyImpl_CustomMapProxy_8_WasmCustomMap {
    #[inline]
    pub unsafe fn Create_DirectHandle_WasmCustomMap(
        isolate: *mut Isolate,
        value: DirectHandle<WasmCustomMap>,
    ) -> DirectHandle<JSObject> {
        IndexedDebugProxy_CustomMapProxy_8_WasmCustomMap::Create_DirectHandle_WasmCustomMap(isolate, value, true)
    }

    #[inline]
    pub unsafe fn Get_DirectHandle_WasmCustomMap(
        isolate: *mut Isolate,
        obj: DirectHandle<WasmCustomMap>,
        index: u32,
    ) -> DirectHandle<Object> {
        DirectHandle::<Object>::new_T_669::<WasmValueObject>(WasmValueObject::New(
            isolate,
            &WasmCustomMap::GetFieldValue(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow(), index),
        ))
    }
}

impl StructProxyImpl_StructProxy_7_WasmStruct {
    #[inline]
    pub unsafe fn Create(isolate: *mut Isolate, value: DirectHandle<WasmStruct>) -> DirectHandle<JSObject> {
        IndexedDebugProxy_StructProxy_7_WasmStruct::Create_DirectHandle_WasmStruct(isolate, value, true)
    }

    #[inline]
    pub unsafe fn Get(isolate: *mut Isolate, obj: DirectHandle<WasmStruct>, index: u32) -> DirectHandle<Object> {
        DirectHandle::<Object>::new_T_669::<WasmValueObject>(WasmValueObject::New(
            isolate,
            &WasmStruct::GetFieldValue(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow(), index),
        ))
    }
}

impl<Subclass: Copy, const ID: u32, Struct: Copy> StructProxyImpl<Subclass, ID, Struct> {
    #[inline]
    pub unsafe fn Count(isolate: *mut Isolate, obj: DirectHandle<Struct>) -> u32 {
        let type_index = WasmTypeInfo::type_(
            Map::wasm_type_info(
                HeapObject::map(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            )
            .op_arrow(),
        )
        .ref_index();
        StructTypeBase::field_count(
            TypeCanonicalizer::LookupStruct(GetTypeCanonicalizer(), type_index) as *const StructTypeBase
        )
    }

    #[inline]
    pub unsafe fn GetName(isolate: *mut Isolate, obj: DirectHandle<Struct>, index: u32) -> DirectHandle<String_> {
        let struct_index = WasmTypeInfo::type_(
            Map::wasm_type_info(
                HeapObject::map(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            )
            .op_arrow(),
        )
        .ref_index();
        rt::local!(sb, StringBuilder);
        StringBuilder::ctor(sb);
        let _sb = rt::guard(sb);
        CanonicalTypeNamesProvider::PrintFieldName(GetCanonicalTypeNamesProvider(), sb, struct_index, index);
        ToInternalString(sb, isolate)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructProxy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomMapProxy {
    pub _empty: u8,
}

/// This class implements a proxy for a single inspectable Wasm array.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayProxy {
    pub _empty: u8,
}

pub static ArrayProxy_kClassName: rt::Const<*const i8> = rt::Const::new(c"Array".as_ptr());

impl ArrayProxy {
    #[inline]
    pub unsafe fn Create(isolate: *mut Isolate, value: DirectHandle<WasmArray>) -> DirectHandle<JSObject> {
        // leave map extensible
        let proxy = IndexedDebugProxy_ArrayProxy_9_WasmArray::Create(isolate, value, false);
        let length = WasmArray::length(value.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let length_obj = DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(
            FactoryBase::<Factory>::NewNumberFromUint::<0>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                length,
            ),
        );
        Object::SetProperty_Isolate_ptr(
            isolate,
            DirectHandle::<JSAny>::new_T_669::<JSObject>(proxy),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_length_string_e82f3(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            length_obj,
            store_origin::kNamed,
            v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError),
        )
        .Check();
        proxy
    }

    #[inline]
    pub unsafe fn CreateTemplate(isolate: *mut crate::include::v8_isolate::Isolate) -> Local<FunctionTemplate> {
        let templ = IndexedDebugProxy_ArrayProxy_9_WasmArray::local_CreateTemplate_Isolate_ptr_8e4cb(isolate);
        Template::Set_Isolate_ptr(
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(
                &raw const templ,
            ))) as *mut Template,
            isolate,
            c"length".as_ptr(),
            Local::<Data>::new_T_373::<Number>(Number::New_i32(isolate, 0)),
            None_,
        );
        templ
    }

    #[inline]
    pub unsafe fn Count(isolate: *mut Isolate, array: DirectHandle<WasmArray>) -> u32 {
        WasmArray::length(array.op_arrow().internal_op_arrow_const_e867b().op_arrow())
    }

    #[inline]
    pub unsafe fn Get(isolate: *mut Isolate, array: DirectHandle<WasmArray>, index: u32) -> DirectHandle<Object> {
        DirectHandle::<Object>::new_T_669::<WasmValueObject>(WasmValueObject::New(
            isolate,
            &WasmArray::GetElement(array.op_arrow().internal_op_arrow_const_e867b().op_arrow(), index),
        ))
    }
}

impl WasmValueObject {
    pub unsafe fn New(isolate: *mut Isolate, value: *const WasmValue) -> DirectHandle<Self> {
        let mut t = DirectHandle::<String_>::new();
        let mut v = DirectHandle::<Object>::new();
        match WasmValue::type_(value).base.kind() {
            kI8 => {
                // This can't be reached for most "top-level" things, only via nested
                // calls for struct/array fields.
                t = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_InternalizeString_string_view_d7074(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"i8".as_ptr(),
                            __size_: 2,
                            _of: std::marker::PhantomData,
                        },
                    ),
                );
                v = DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::NewNumber::<0>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        WasmValue::to_i8_unchecked(value) as f64,
                    ),
                );
            }
            kI16 => {
                // This can't be reached for most "top-level" things, only via nested
                // calls for struct/array fields.
                t = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_InternalizeString_string_view_d7074(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"i16".as_ptr(),
                            __size_: 3,
                            _of: std::marker::PhantomData,
                        },
                    ),
                );
                v = DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::NewNumber::<0>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        WasmValue::to_i16_unchecked(value) as f64,
                    ),
                );
            }
            kI32 => {
                t = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_InternalizeString_string_view_d7074(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"i32".as_ptr(),
                            __size_: 3,
                            _of: std::marker::PhantomData,
                        },
                    ),
                );
                v = DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::NewNumberFromInt_0(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        WasmValue::to_i32_unchecked(value),
                    ),
                );
            }
            kI64 => {
                t = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_InternalizeString_string_view_d7074(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"i64".as_ptr(),
                            __size_: 3,
                            _of: std::marker::PhantomData,
                        },
                    ),
                );
                v = DirectHandle::<Object>::internal_new_T_674_84c5b::<BigInt>(BigInt::FromInt64_Isolate(
                    isolate,
                    WasmValue::to_i64_unchecked(value),
                    allocation_type::kYoung,
                ));
            }
            kF16 => {
                // This can't be reached for most "top-level" things, only via nested
                // calls for struct/array fields.
                t = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_InternalizeString_string_view_d7074(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"f16".as_ptr(),
                            __size_: 3,
                            _of: std::marker::PhantomData,
                        },
                    ),
                );
                v = DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::NewNumber::<0>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        WasmValue::to_f16_unchecked(value) as f64,
                    ),
                );
            }
            kF32 => {
                t = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_InternalizeString_string_view_d7074(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"f32".as_ptr(),
                            __size_: 3,
                            _of: std::marker::PhantomData,
                        },
                    ),
                );
                v = DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::NewNumber::<0>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        WasmValue::to_f32_unchecked(value) as f64,
                    ),
                );
            }
            kF64 => {
                t = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_InternalizeString_string_view_d7074(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"f64".as_ptr(),
                            __size_: 3,
                            _of: std::marker::PhantomData,
                        },
                    ),
                );
                v = DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::NewNumber::<0>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        WasmValue::to_f64_unchecked(value),
                    ),
                );
            }
            kS128 => {
                t = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_InternalizeString_string_view_d7074(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"v128".as_ptr(),
                            __size_: 4,
                            _of: std::marker::PhantomData,
                        },
                    ),
                );
                v = DirectHandle::<Object>::new_T_669::<String_>(WasmSimd128ToString(
                    isolate,
                    WasmValue::to_s128_unchecked(value),
                ));
            }
            kRefNull | kRef => 'switch: {
                let ref_ = WasmValue::to_ref(value);
                if IsWasmNull(ref_.internal_op_deref_const_1a7e3()) {
                    v = DirectHandle::<Object>::internal_new_T_674_84c5b::<Null>(
                        FactoryBase::<Factory>::internal_null_value_df4cf(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>
                        ),
                    );
                    t = GetRefTypeName(isolate, WasmValue::type_(value));
                    break 'switch;
                }
                if IsWasmStruct(ref_.internal_op_deref_const_1a7e3()) {
                    let type_info = Map::wasm_type_info(
                        HeapObject::map(
                            Cast_HeapObject_Object_Tagged(
                                ref_.internal_op_deref_const_1a7e3(),
                                SourceLocation::CurrentIfDebug(),
                            )
                            .op_arrow(),
                        )
                        .op_arrow(),
                    );
                    t = GetRefTypeName(isolate, WasmTypeInfo::type_(type_info.op_arrow()));
                    v = DirectHandle::<Object>::new_T_669::<JSObject>(
                        StructProxyImpl_StructProxy_7_WasmStruct::Create(
                            isolate,
                            internal_Cast_T_SourceLocation_520_cef79::<Object, WasmStruct>(
                                ref_,
                                SourceLocation::CurrentIfDebug(),
                            ),
                        ),
                    );
                } else if IsWasmCustomMap(ref_.internal_op_deref_const_1a7e3()) {
                    let type_info = Map::wasm_type_info(
                        HeapObject::map(
                            Cast_HeapObject_Object_Tagged(
                                ref_.internal_op_deref_const_1a7e3(),
                                SourceLocation::CurrentIfDebug(),
                            )
                            .op_arrow(),
                        )
                        .op_arrow(),
                    );
                    t = GetRefTypeName(isolate, WasmTypeInfo::type_(type_info.op_arrow()));
                    v = DirectHandle::<Object>::new_T_669::<JSObject>(
                        StructProxyImpl_CustomMapProxy_8_WasmCustomMap::Create_DirectHandle_WasmCustomMap(
                            isolate,
                            internal_Cast_T_SourceLocation_520_cef79::<Object, WasmCustomMap>(
                                ref_,
                                SourceLocation::CurrentIfDebug(),
                            ),
                        ),
                    );
                } else if IsWasmArray(ref_.internal_op_deref_const_1a7e3()) {
                    let type_info = Map::wasm_type_info(
                        HeapObject::map(
                            Cast_HeapObject_Object_Tagged(
                                ref_.internal_op_deref_const_1a7e3(),
                                SourceLocation::CurrentIfDebug(),
                            )
                            .op_arrow(),
                        )
                        .op_arrow(),
                    );
                    t = GetRefTypeName(isolate, WasmTypeInfo::type_(type_info.op_arrow()));
                    v = DirectHandle::<Object>::new_T_669::<JSObject>(ArrayProxy::Create(
                        isolate,
                        internal_Cast_T_SourceLocation_520_cef79::<Object, WasmArray>(
                            ref_,
                            SourceLocation::CurrentIfDebug(),
                        ),
                    ));
                } else if IsWasmFuncRef(ref_.internal_op_deref_const_1a7e3()) {
                    let internal_fct = DirectHandle::<WasmInternalFunction>::internal_new_T_Isolate_ptr_439a9(
                        WasmFuncRef::internal(
                            internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmFuncRef>(
                                ref_.internal_op_deref_const_1a7e3(),
                                SourceLocation::CurrentIfDebug(),
                            )
                            .op_arrow(),
                            IsolateForSandbox::new_Isolate(isolate),
                        ),
                        isolate,
                    );
                    v = DirectHandle::<Object>::new_T_669::<JSFunction>(WasmInternalFunction::GetOrCreateExternal(
                        internal_fct,
                    ));
                    t = GetRefTypeName(isolate, WasmValue::type_(value));
                } else if IsJSFunction(ref_.internal_op_deref_const_1a7e3())
                    || HeapObject::IsSmi_Object(ref_.internal_op_deref_const_1a7e3())
                    || IsNull(ref_.internal_op_deref_const_1a7e3())
                    || IsString(ref_.internal_op_deref_const_1a7e3())
                    || WasmValue::type_(value).base.is_reference_to(generic_kind::kExtern)
                    || WasmValue::type_(value).base.is_reference_to(generic_kind::kAny)
                    || WasmValue::type_(value).base.is_reference_to(generic_kind::kExn)
                {
                    t = GetRefTypeName(isolate, WasmValue::type_(value));
                    v = ref_;
                } else {
                    // Fail gracefully.
                    rt::local!(error, __Cr_array_b7f31<i8, 64>);
                    let len = SNPrintF(
                        <__Cr_span_af3c9<i8>>::__Cr_new_T_456_04e8d::<64>(error),
                        c"unimplemented object type: %d".as_ptr(),
                        rt::va!(Map::instance_type(
                            HeapObject::map(
                                Cast_HeapObject_Object_Tagged(
                                    ref_.internal_op_deref_const_1a7e3(),
                                    SourceLocation::CurrentIfDebug()
                                )
                                .op_arrow()
                            )
                            .op_arrow()
                        ) as i32),
                    );
                    t = GetRefTypeName(isolate, WasmValue::type_(value));
                    v = DirectHandle::<Object>::internal_new_T_674_84c5b::<InternalizedString>(
                        FactoryBase::<Factory>::internal_InternalizeString_string_view_d7074(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            basic_string_view::<i8, char_traits_i8>::new_T(
                                __Cr_array_b7f31::<i8, 64>::data(error),
                                len as usize,
                            ),
                        ),
                    );
                }
            }
            kVoid | kTop | kBottom => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        Self::New_DirectHandle_String_(isolate, t, v)
    }
}

pub unsafe fn GetWasmDebugProxy(frame: *mut WasmFrame) -> DirectHandle<JSObject> { ContextProxy::Create(frame) }

pub unsafe fn GetWasmScopeIterator(frame: *mut WasmFrame) -> unique_ptr_ScopeIterator {
    unique_ptr_ScopeIterator::__Cr_new_T_192_5224d::<DebugWasmScopeIterator>(
        &mut rt::scoped(make_unique_T_712::<DebugWasmScopeIterator>(DebugWasmScopeIterator::new(frame))).0,
    )
}

pub unsafe fn GetWasmFunctionDebugName(
    isolate: *mut Isolate,
    instance_data: DirectHandle<WasmTrustedInstanceData>,
    func_index: u32,
) -> DirectHandle<String_> {
    let native_module =
        WasmTrustedInstanceData::native_module(instance_data.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let names = NativeModule::GetNamesProvider(native_module);
    rt::local!(sb, StringBuilder);
    StringBuilder::ctor(sb);
    let _sb = rt::guard(sb);
    let behavior = NamesProvider::kDevTools;
    NamesProvider::PrintFunctionName(names, sb, func_index, behavior, NamesProvider::kDontPrintIndex);
    ToInternalString(sb, isolate)
}

pub unsafe fn AddWasmInstanceObjectInternalProperties(
    isolate: *mut Isolate,
    mut result: DirectHandle<ArrayList>,
    instance: DirectHandle<WasmInstanceObject>,
) -> DirectHandle<ArrayList> {
    result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
        isolate,
        result,
        DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                c"[[Module]]".as_ptr(),
                allocation_type::kYoung,
            ),
        ),
        DirectHandle::<Object>::new_T_669::<WasmModuleObject>(internal_direct_handle_T_Isolate_ptr_140_6c2a3::<
            WasmModuleObject,
        >(
            WasmInstanceObject::module_object(instance.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        )),
        allocation_type::kYoung,
    );
    if FunctionsProxy::Count(isolate, instance) != 0 {
        result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
            isolate,
            result,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
                FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"[[Functions]]".as_ptr(),
                    allocation_type::kYoung,
                ),
            ),
            DirectHandle::<Object>::new_T_669::<JSObject>(GetOrCreateInstanceProxy_FunctionsProxy(isolate, instance)),
            allocation_type::kYoung,
        );
    }
    if GlobalsProxy::Count(isolate, instance) != 0 {
        result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
            isolate,
            result,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
                FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"[[Globals]]".as_ptr(),
                    allocation_type::kYoung,
                ),
            ),
            DirectHandle::<Object>::new_T_669::<JSObject>(GetOrCreateInstanceProxy_GlobalsProxy(isolate, instance)),
            allocation_type::kYoung,
        );
    }
    if MemoriesProxy::Count(isolate, instance) != 0 {
        result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
            isolate,
            result,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
                FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"[[Memories]]".as_ptr(),
                    allocation_type::kYoung,
                ),
            ),
            DirectHandle::<Object>::new_T_669::<JSObject>(GetOrCreateInstanceProxy_MemoriesProxy(isolate, instance)),
            allocation_type::kYoung,
        );
    }
    if TablesProxy::Count(isolate, instance) != 0 {
        result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
            isolate,
            result,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
                FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"[[Tables]]".as_ptr(),
                    allocation_type::kYoung,
                ),
            ),
            DirectHandle::<Object>::new_T_669::<JSObject>(GetOrCreateInstanceProxy_TablesProxy(isolate, instance)),
            allocation_type::kYoung,
        );
    }
    result
}

pub unsafe fn AddWasmModuleObjectInternalProperties(
    isolate: *mut Isolate,
    mut result: DirectHandle<ArrayList>,
    module_object: DirectHandle<WasmModuleObject>,
) -> DirectHandle<ArrayList> {
    result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
        isolate,
        result,
        DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(Factory::NewStringFromStaticChars::<12>(
            Isolate::factory(isolate),
            rt::literal(b"[[Exports]]\0"),
            allocation_type::kYoung,
        )),
        DirectHandle::<Object>::new_T_669::<JSArray>(GetExports(isolate, module_object)),
        allocation_type::kYoung,
    );
    result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
        isolate,
        result,
        DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(Factory::NewStringFromStaticChars::<12>(
            Isolate::factory(isolate),
            rt::literal(b"[[Imports]]\0"),
            allocation_type::kYoung,
        )),
        DirectHandle::<Object>::new_T_669::<JSArray>(GetImports(isolate, module_object)),
        allocation_type::kYoung,
    );
    result
}

pub unsafe fn AddWasmTableObjectInternalProperties(
    isolate: *mut Isolate,
    mut result: DirectHandle<ArrayList>,
    table: DirectHandle<WasmTableObject>,
) -> DirectHandle<ArrayList> {
    let int_length = WasmTableObject::current_length(table.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let length = int_length as u32;
    let entries = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            length,
            allocation_type::kYoung,
            AllocationHint::new(),
        ),
    );
    for i in 0..length {
        let entry = WasmTableObject::Get(isolate, table, i);
        let mut mod_: *const WasmModule = std::ptr::null::<WasmModule>();
        if WasmTableObject::has_trusted_data(table.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            mod_ = WasmTrustedInstanceData::module(
                WasmTableObject::trusted_data(
                    table.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    IsolateForSandbox::new_Isolate(isolate),
                )
                .op_arrow(),
            );
        }
        rt::local!(wasm_value, WasmValue);
        WasmValue::ctor_DirectHandle_Object(
            wasm_value,
            entry,
            WasmTableObject::canonical_type(table.op_arrow().internal_op_arrow_const_e867b().op_arrow(), mod_),
        );
        let debug_value =
            DirectHandle::<Object>::new_T_669::<WasmValueObject>(WasmValueObject::New(isolate, wasm_value));
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            entries.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            i,
            debug_value.internal_op_deref_const_1a7e3(),
            kDefaultMode,
        );
    }
    let final_entries = DirectHandle::<JSArray>::internal_new_T_674_f08ef(Factory::NewJSArrayWithElements_u32(
        Isolate::factory(isolate),
        DirectHandle::<FixedArrayBase>::new_T_669::<FixedArray>(entries),
        PACKED_ELEMENTS,
        length,
        allocation_type::kYoung,
    ));
    JSObject::SetPrototype(
        isolate,
        DirectHandle::<JSObject>::new_T_669::<JSArray>(final_entries),
        DirectHandle::<Object>::internal_new_T_674_84c5b::<Null>(FactoryBase::<Factory>::internal_null_value_df4cf(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        false,
        kDontThrow,
    )
    .Check();
    let entries_string = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::NewStringFromStaticChars::<12>(
        Isolate::factory(isolate),
        rt::literal(b"[[Entries]]\0"),
        allocation_type::kYoung,
    ));
    result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
        isolate,
        result,
        DirectHandle::<Object>::new_T_669::<String_>(entries_string),
        DirectHandle::<Object>::new_T_669::<JSArray>(final_entries),
        allocation_type::kYoung,
    );
    result
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmValueObject {
    pub base: JSObject,
}

pub type WasmValueObject_Enum = u32;
impl WasmValueObject {
    pub const WASM_VALUE_FIELDS_StartOffset: WasmValueObject_Enum = (JSObject::kHeaderSize - 1) as u32;
    pub const kTypeOffset: WasmValueObject_Enum = Self::WASM_VALUE_FIELDS_StartOffset + 1;
    pub const kTypeOffsetEnd: WasmValueObject_Enum = Self::kTypeOffset.wrapping_add(kTaggedSize as u32).wrapping_sub(1);
    pub const kValueOffset: WasmValueObject_Enum = Self::kTypeOffsetEnd + 1;
    pub const kValueOffsetEnd: WasmValueObject_Enum =
        Self::kValueOffset.wrapping_add(kTaggedSize as u32).wrapping_sub(1);
    pub const kSize: WasmValueObject_Enum = Self::kValueOffsetEnd + 1;
    pub const kSizeEnd: WasmValueObject_Enum = Self::kSize.wrapping_add(0).wrapping_sub(1);
}
