// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/debug/debug-wasm-objects-inl.h, src/debug/debug-wasm-objects.cc, src/debug/debug-wasm-objects.h

use crate::instance_types;
use crate::include::v8_container::Array;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function_callback::{
    PropertyCallbackInfo_Array, PropertyCallbackInfo_Integer, PropertyCallbackInfo_Value, ReturnValue_Array,
    ReturnValue_Integer, ReturnValue_Value,
};
use crate::include::v8_internal::kNullAddress;
use crate::include::v8_local_handle::{
    Local_Data, Local_FunctionTemplate, Local_Name, Local_Object, Local_ObjectTemplate, Local_Signature, Local_String_,
    Local_Value, MaybeLocal_String_,
};
use crate::include::v8_maybe::{Just_ShouldThrow_148, Nothing_ShouldThrow, kNullMaybe};
use crate::include::v8_object::{DontDelete, None_, ReadOnly, side_effect_type};
use crate::include::v8_primitive::{Integer, Number, String_, new_string_type};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::{
    FunctionTemplate, IndexedPropertyHandlerConfiguration, Intercepted, NamedPropertyHandlerConfiguration,
    ObjectTemplate, PropertyHandlerFlags, Template, constructor_behavior, intercepted, property_handler_flags,
};
use crate::include::v8_value::Value;
use crate::lib::array::array_i32_4;
use crate::lib::span::span_i8;
use crate::lib::string_view::string_view;
use crate::src::api::api::Utils;
use crate::src::api::api_natives::ApiNatives;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::memory::Memory_isize;
use crate::src::base::strings::SNPrintF;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::common::globals::{
    AllocationHint, USE_DEFAULT_MINIMUM_CAPACITY, allocation_type, kDontThrow, kTaggedSize, kThrowOnError,
    new_js_object_type, store_origin,
};
use crate::src::common::simd128::Simd128;
use crate::src::copies::base::logging::CmpLEImpl_u32_u32;
use crate::src::copies::lib::__memory::unique_ptr::{make_unique_192a, unique_ptr_ScopeIterator};
use crate::src::copies::lib::__optional::optional::optional_u32;
use crate::src::copies::lib::__vector::vector::{vector_WasmFunction, vector_WasmGlobal};
use crate::src::copies::lib::array::{array_i8_50, array_i8_64};
use crate::src::debug::debug_interface::{
    ScopeIterator, ScopeIterator_ScopeType, ScopeIterator_VariableInfo, scope_iterator_variable_info,
};
use crate::src::debug::interface_types::Location;
use crate::src::execution::frame_constants::TypedFrameConstants;
use crate::src::execution::frames::{StackFrame, WasmFrame, WasmFrame_vtable};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandle_AllocationSite, DirectHandle_ArrayList, DirectHandle_FixedArray, DirectHandle_FixedArrayBase,
    DirectHandle_JSAny, DirectHandle_JSArray, DirectHandle_JSFunction, DirectHandle_JSObject, DirectHandle_JSPrototype,
    DirectHandle_JSReceiver, DirectHandle_Map, DirectHandle_Name, DirectHandle_NameDictionary, DirectHandle_Object,
    DirectHandle_Smi, DirectHandle_String_, DirectHandle_Symbol, DirectHandle_WasmArray, DirectHandle_WasmCustomMap,
    DirectHandle_WasmInstanceObject, DirectHandle_WasmInternalFunction, DirectHandle_WasmModuleObject,
    DirectHandle_WasmStruct, DirectHandle_WasmTableObject, DirectHandle_WasmTrustedInstanceData,
    DirectHandle_WasmValueObject, HandleScope, Handle_JSFunction, Handle_Map, direct_handle_FixedArray,
    direct_handle_JSObject, direct_handle_Map, direct_handle_Object, direct_handle_WasmArray,
    direct_handle_WasmCustomMap, direct_handle_WasmInstanceObject, direct_handle_WasmMemoryObject,
    direct_handle_WasmModuleObject, direct_handle_WasmStruct,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle_AllocationSite, MaybeDirectHandle_Name, MaybeDirectHandle_Object, kNullMaybeHandle,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::{
    Cast_FixedArray_Object_DirectHandle, Cast_FixedArray_Object_Tagged, Cast_HeapObject_Object_Tagged,
    Cast_JSAny_Object_DirectHandle, Cast_JSAny_Object_MaybeHandle, Cast_JSObject_JSReceiver_Handle,
    Cast_JSObject_Object_Tagged, Cast_Map_Object_Tagged, Cast_NameDictionary_2fca, Cast_Smi_Object_Tagged,
    Cast_String__Name_Handle, Cast_WasmArray_Object_DirectHandle, Cast_WasmArray_Object_Tagged,
    Cast_WasmCustomMap_7917, Cast_WasmCustomMap_Object_Tagged, Cast_WasmFuncRef_Object_Tagged,
    Cast_WasmInstanceObject_Object_Tagged, Cast_WasmModuleObject_Object_Tagged, Cast_WasmStruct_Object_DirectHandle,
    Cast_WasmStruct_Object_Tagged, Cast_WasmValueObject_JSObject_Handle,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::dictionary::{
    BaseNameDictionary_NameDictionary_b017, Dictionary_NameDictionary_67b6, NameDictionary,
};
use crate::src::objects::elements_kind::{PACKED_ELEMENTS, PACKED_SMI_ELEMENTS, TERMINAL_FAST_ELEMENTS_KIND};
use crate::src::objects::fixed_array::{ArrayList, FixedArray, TaggedArrayBase_FixedArray_Object};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::hash_table::HashTable_NameDictionary_bcd9;
use crate::src::objects::heap_object::{
    HeapObject, IsJSFunction, IsString, IsWasmArray, IsWasmCustomMap, IsWasmFuncRef, IsWasmStruct,
};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::managed::CppGCManaged_NativeModule_Ptr;
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::oddball_predicates::{IsNull, IsUndefined, IsWasmNull};
use crate::src::objects::property::Descriptor;
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::property_details::{FROZEN, PropertyDetails, Representation, property_cell_type};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_JSObject, Tagged_Object, Tagged_String_};
use crate::src::objects::tagged_field::{TaggedField_Object_16, TaggedField_String__12};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::wasm::canonical_types::{GetTypeCanonicalizer, TypeCanonicalizer};
use crate::src::wasm::module_instantiate::kPrecreateExternal;
use crate::src::wasm::names_provider::{CanonicalTypeNamesProvider, NamesProvider, NamesProvider_FunctionNamesBehavior};
use crate::src::wasm::string_builder::StringBuilder;
use crate::src::wasm::struct_types::StructTypeBase;
use crate::src::wasm::value_type::{
    CanonicalTypeIndex, CanonicalValueType, generic_kind, kBottom, kF16, kF32, kF64, kI16, kI32, kI64, kI8, kRef,
    kRefNull, kS128, kTop, kVoid,
};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_debug::DebugInfo;
use crate::src::wasm::wasm_engine::GetCanonicalTypeNamesProvider;
use crate::src::wasm::wasm_module::{GetExports, GetImports, WasmModule};
use crate::src::wasm::wasm_objects::{
    WasmArray, WasmCustomMap, WasmFuncRef, WasmInstanceObject, WasmInternalFunction, WasmModuleObject, WasmStruct,
    WasmTableObject, WasmTrustedInstanceData, WasmTypeInfo,
};
use crate::src::wasm::wasm_value::WasmValue;

impl WasmValueObject {
    #[inline]
    pub unsafe fn set_type(this: *mut Self, value: Tagged_String_, mode: WriteBarrierMode) {
        TaggedField_String__12::store(Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base), value);
        WriteBarrier::ForValue_String__CompressedMaybeObjectSlot(
            &raw mut (*this).base.base.base,
            HeapObject::RawMaybeWeakField(&raw const (*this).base.base.base, Self::kTypeOffset as i32),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn type_(this: *const Self) -> Tagged_String_ {
        let value =
            TaggedField_String__12::load(Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base), 0);
        value
    }

    #[inline]
    pub unsafe fn set_value(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedField_Object_16::store(Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base), value);
        WriteBarrier::ForValue_Object_CompressedMaybeObjectSlot(
            &raw mut (*this).base.base.base,
            HeapObject::RawMaybeWeakField(&raw const (*this).base.base.base, Self::kValueOffset as i32),
            value,
            mode,
        );
    }
}

pub unsafe fn ToInternalString(sb: *mut StringBuilder, isolate: *mut Isolate) -> DirectHandle_String_ {
    DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        string_view::new_i8_ptr_usize(StringBuilder::start(sb), StringBuilder::length(sb)),
    ))
}

pub unsafe fn GetDebugBreakFp(frame: *mut WasmFrame) -> usize {
    let callee_fp = StackFrame::callee_fp(frame as *const StackFrame);
    if callee_fp == kNullAddress {
        return kNullAddress;
    }
    let marker = *Memory_isize(callee_fp.wrapping_add(TypedFrameConstants::kFrameTypeOffset as usize));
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
pub const kContextProxy: DebugProxyId = 4;
pub const kLocalsProxy: DebugProxyId = 5;
pub const kStackProxy: DebugProxyId = 6;
pub const kStructProxy: DebugProxyId = 7;
pub const kCustomMapProxy: DebugProxyId = 8;
pub const kArrayProxy: DebugProxyId = 9;
pub const kLastProxyId: DebugProxyId = kArrayProxy;
pub const kNumProxies: DebugProxyId = (kLastProxyId as i32 + 1) as u32;
pub const kNumInstanceProxies: DebugProxyId = (kLastInstanceProxyId as i32 + 1) as u32;

pub const kWasmValueMapIndex: i32 = kNumProxies as i32;

pub const kNumDebugMaps: i32 = kWasmValueMapIndex + 1;

pub unsafe fn GetOrCreateDebugMaps(isolate: *mut Isolate) -> DirectHandle_FixedArray {
    let mut maps = DirectHandle_FixedArray::new_FixedArray(Isolate::wasm_debug_maps(isolate));
    if *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
        &raw const (*maps.op_arrow().op_arrow().op_arrow()).base.base,
    )) == 0
    {
        maps = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArrayWithHoles(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            kNumDebugMaps as u32,
            allocation_type::kYoung,
        ));
        Context::set_wasm_debug_maps(
            Isolate::native_context(isolate).op_arrow().op_arrow() as *mut Context,
            maps.op_deref(),
        );
    }
    maps
}

// Creates a Map for the given debug proxy |id| using the |create_template_fn|
// on-demand and caches this map in the global object. The map is derived from
// the FunctionTemplate returned by |create_template_fn| and has its prototype
// set to |null| and is marked non-extensible (by default).
// TODO(bmeurer): remove the extensibility opt-out and replace it with a proper
// way to add non-intercepted named properties.
pub unsafe fn GetOrCreateDebugProxyMap(
    isolate: *mut Isolate,
    id: DebugProxyId,
    create_template_fn: Option<unsafe fn(*mut crate::include::v8_isolate::Isolate) -> Local_FunctionTemplate>,
    make_non_extensible: bool,
) -> DirectHandle_Map {
    let maps = GetOrCreateDebugMaps(isolate);
    let _cmp = CmpLEImpl_u32_u32(
        kNumProxies,
        *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*maps.op_arrow().op_arrow().op_arrow()).base.base,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"static_cast<uint32_t>(kNumProxies) <= maps->ulength().value()");
    if !FixedArray::is_the_hole(maps.op_arrow().op_arrow().op_arrow(), isolate, id) {
        return direct_handle_Map(
            Cast_Map_Object_Tagged(
                TaggedArrayBase_FixedArray_Object::get(
                    maps.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    id,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
    }
    let tmp: Local_FunctionTemplate =
        rt::known(create_template_fn)(isolate as *mut crate::include::v8_isolate::Isolate);
    let fun: Handle_JSFunction = ApiNatives::InstantiateFunction(
        isolate,
        Utils::OpenDirectHandle_FunctionTemplate_ptr(Local_FunctionTemplate::op_deref(&raw const tmp), false),
        MaybeDirectHandle_Name::new(),
    )
    .ToHandleChecked();
    let map: Handle_Map = JSFunction::GetDerivedMap(
        isolate,
        DirectHandle_JSFunction::new_JSFunction(fun),
        DirectHandle_JSReceiver::new_JSFunction(fun),
    )
    .ToHandleChecked();
    Map::SetPrototype(
        isolate,
        DirectHandle_Map::new_Map(map),
        DirectHandle_JSPrototype::new_Null(FactoryBase_Factory::null_value(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        true,
    );
    if make_non_extensible {
        Map::set_is_extensible(map.op_arrow().op_arrow(), false);
    }
    TaggedArrayBase_FixedArray_Object::set(
        maps.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
        id,
        Tagged_Object::new_TaggedImpl_1_usize(map.op_deref().base.base),
        TaggedArrayBase_FixedArray_Object::kDefaultMode,
    );
    DirectHandle_Map::new_Map(map)
}

// Base class for debug proxies, offers indexed access. The subclasses
// need to implement |Count| and |Get| methods appropriately.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexedDebugProxy_FunctionsProxy_0_e7f0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexedDebugProxy_GlobalsProxy_1_a672 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexedDebugProxy_LocalsProxy_5_FixedArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexedDebugProxy_MemoriesProxy_2_acf6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexedDebugProxy_StackProxy_6_FixedArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexedDebugProxy_TablesProxy_3_WasmInstanceObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexedDebugProxy_ArrayProxy_9_WasmArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexedDebugProxy_CustomMapProxy_8_WasmCustomMap {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexedDebugProxy_StructProxy_7_WasmStruct {
    pub _empty: u8,
}

impl IndexedDebugProxy_FunctionsProxy_0_e7f0 {
    pub const kId: DebugProxyId = 0;
}

impl IndexedDebugProxy_GlobalsProxy_1_a672 {
    pub const kId: DebugProxyId = 1;
}

impl IndexedDebugProxy_LocalsProxy_5_FixedArray {
    pub const kId: DebugProxyId = 5;
}

impl IndexedDebugProxy_MemoriesProxy_2_acf6 {
    pub const kId: DebugProxyId = 2;
}

impl IndexedDebugProxy_StackProxy_6_FixedArray {
    pub const kId: DebugProxyId = 6;
}

impl IndexedDebugProxy_TablesProxy_3_WasmInstanceObject {
    pub const kId: DebugProxyId = 3;
}

impl IndexedDebugProxy_ArrayProxy_9_WasmArray {
    pub const kId: DebugProxyId = 9;
}

impl IndexedDebugProxy_CustomMapProxy_8_WasmCustomMap {
    pub const kId: DebugProxyId = 8;
}

impl IndexedDebugProxy_StructProxy_7_WasmStruct {
    pub const kId: DebugProxyId = 7;
}

impl IndexedDebugProxy_FunctionsProxy_0_e7f0 {
    #[inline]
    pub unsafe fn Create(
        isolate: *mut Isolate,
        provider: DirectHandle_WasmInstanceObject,
        make_map_non_extensible: bool,
    ) -> DirectHandle_JSObject {
        let object_map = GetOrCreateDebugProxyMap(
            isolate,
            Self::kId,
            Some(NamedDebugProxy_FunctionsProxy_0::CreateTemplate),
            make_map_non_extensible,
        );
        let object = Factory::NewFastOrSlowJSObjectFromMap_i32(
            Isolate::factory(isolate),
            object_map,
            0,
            allocation_type::kYoung,
            MaybeDirectHandle_AllocationSite::new_AllocationSite(DirectHandle_AllocationSite::null()),
            new_js_object_type::kMaybeEmbedderFieldsAndApiWrapper,
        );
        JSObject::SetEmbedderField_Tagged_Object(
            object.op_arrow().op_arrow(),
            Self::kProviderField as i32,
            Tagged_Object::new_TaggedImpl_1_usize(provider.op_deref().base.base),
        );
        DirectHandle_JSObject::new_JSObject(object)
    }
}

impl IndexedDebugProxy_GlobalsProxy_1_a672 {
    #[inline]
    pub unsafe fn Create(
        isolate: *mut Isolate,
        provider: DirectHandle_WasmInstanceObject,
        make_map_non_extensible: bool,
    ) -> DirectHandle_JSObject {
        let object_map = GetOrCreateDebugProxyMap(
            isolate,
            Self::kId,
            Some(NamedDebugProxy_GlobalsProxy_1::CreateTemplate),
            make_map_non_extensible,
        );
        let object = Factory::NewFastOrSlowJSObjectFromMap_i32(
            Isolate::factory(isolate),
            object_map,
            0,
            allocation_type::kYoung,
            MaybeDirectHandle_AllocationSite::new_AllocationSite(DirectHandle_AllocationSite::null()),
            new_js_object_type::kMaybeEmbedderFieldsAndApiWrapper,
        );
        JSObject::SetEmbedderField_Tagged_Object(
            object.op_arrow().op_arrow(),
            Self::kProviderField as i32,
            Tagged_Object::new_TaggedImpl_1_usize(provider.op_deref().base.base),
        );
        DirectHandle_JSObject::new_JSObject(object)
    }
}

impl IndexedDebugProxy_LocalsProxy_5_FixedArray {
    #[inline]
    pub unsafe fn Create(
        isolate: *mut Isolate,
        provider: DirectHandle_FixedArray,
        make_map_non_extensible: bool,
    ) -> DirectHandle_JSObject {
        let object_map = GetOrCreateDebugProxyMap(
            isolate,
            Self::kId,
            Some(NamedDebugProxy_LocalsProxy_5_FixedArray::CreateTemplate),
            make_map_non_extensible,
        );
        let object = Factory::NewFastOrSlowJSObjectFromMap_i32(
            Isolate::factory(isolate),
            object_map,
            0,
            allocation_type::kYoung,
            MaybeDirectHandle_AllocationSite::new_AllocationSite(DirectHandle_AllocationSite::null()),
            new_js_object_type::kMaybeEmbedderFieldsAndApiWrapper,
        );
        JSObject::SetEmbedderField_Tagged_Object(
            object.op_arrow().op_arrow(),
            Self::kProviderField as i32,
            Tagged_Object::new_TaggedImpl_1_usize(provider.op_deref().base.base),
        );
        DirectHandle_JSObject::new_JSObject(object)
    }
}

impl IndexedDebugProxy_MemoriesProxy_2_acf6 {
    #[inline]
    pub unsafe fn Create(
        isolate: *mut Isolate,
        provider: DirectHandle_WasmInstanceObject,
        make_map_non_extensible: bool,
    ) -> DirectHandle_JSObject {
        let object_map = GetOrCreateDebugProxyMap(
            isolate,
            Self::kId,
            Some(NamedDebugProxy_MemoriesProxy_2::CreateTemplate),
            make_map_non_extensible,
        );
        let object = Factory::NewFastOrSlowJSObjectFromMap_i32(
            Isolate::factory(isolate),
            object_map,
            0,
            allocation_type::kYoung,
            MaybeDirectHandle_AllocationSite::new_AllocationSite(DirectHandle_AllocationSite::null()),
            new_js_object_type::kMaybeEmbedderFieldsAndApiWrapper,
        );
        JSObject::SetEmbedderField_Tagged_Object(
            object.op_arrow().op_arrow(),
            Self::kProviderField as i32,
            Tagged_Object::new_TaggedImpl_1_usize(provider.op_deref().base.base),
        );
        DirectHandle_JSObject::new_JSObject(object)
    }
}

impl IndexedDebugProxy_StackProxy_6_FixedArray {
    #[inline]
    pub unsafe fn Create(
        isolate: *mut Isolate,
        provider: DirectHandle_FixedArray,
        make_map_non_extensible: bool,
    ) -> DirectHandle_JSObject {
        let object_map =
            GetOrCreateDebugProxyMap(isolate, Self::kId, Some(Self::CreateTemplate), make_map_non_extensible);
        let object = Factory::NewFastOrSlowJSObjectFromMap_i32(
            Isolate::factory(isolate),
            object_map,
            0,
            allocation_type::kYoung,
            MaybeDirectHandle_AllocationSite::new_AllocationSite(DirectHandle_AllocationSite::null()),
            new_js_object_type::kMaybeEmbedderFieldsAndApiWrapper,
        );
        JSObject::SetEmbedderField_Tagged_Object(
            object.op_arrow().op_arrow(),
            Self::kProviderField as i32,
            Tagged_Object::new_TaggedImpl_1_usize(provider.op_deref().base.base),
        );
        DirectHandle_JSObject::new_JSObject(object)
    }
}

impl IndexedDebugProxy_TablesProxy_3_WasmInstanceObject {
    #[inline]
    pub unsafe fn Create(
        isolate: *mut Isolate,
        provider: DirectHandle_WasmInstanceObject,
        make_map_non_extensible: bool,
    ) -> DirectHandle_JSObject {
        let object_map = GetOrCreateDebugProxyMap(
            isolate,
            Self::kId,
            Some(NamedDebugProxy_TablesProxy_3::CreateTemplate),
            make_map_non_extensible,
        );
        let object = Factory::NewFastOrSlowJSObjectFromMap_i32(
            Isolate::factory(isolate),
            object_map,
            0,
            allocation_type::kYoung,
            MaybeDirectHandle_AllocationSite::new_AllocationSite(DirectHandle_AllocationSite::null()),
            new_js_object_type::kMaybeEmbedderFieldsAndApiWrapper,
        );
        JSObject::SetEmbedderField_Tagged_Object(
            object.op_arrow().op_arrow(),
            Self::kProviderField as i32,
            Tagged_Object::new_TaggedImpl_1_usize(provider.op_deref().base.base),
        );
        DirectHandle_JSObject::new_JSObject(object)
    }
}

impl IndexedDebugProxy_ArrayProxy_9_WasmArray {
    #[inline]
    pub unsafe fn Create(
        isolate: *mut Isolate,
        provider: DirectHandle_WasmArray,
        make_map_non_extensible: bool,
    ) -> DirectHandle_JSObject {
        let object_map =
            GetOrCreateDebugProxyMap(isolate, Self::kId, Some(ArrayProxy::CreateTemplate), make_map_non_extensible);
        let object = Factory::NewFastOrSlowJSObjectFromMap_i32(
            Isolate::factory(isolate),
            object_map,
            0,
            allocation_type::kYoung,
            MaybeDirectHandle_AllocationSite::new_AllocationSite(DirectHandle_AllocationSite::null()),
            new_js_object_type::kMaybeEmbedderFieldsAndApiWrapper,
        );
        JSObject::SetEmbedderField_Tagged_Object(
            object.op_arrow().op_arrow(),
            Self::kProviderField as i32,
            Tagged_Object::new_TaggedImpl_1_usize(provider.op_deref().base.base),
        );
        DirectHandle_JSObject::new_JSObject(object)
    }
}

impl IndexedDebugProxy_CustomMapProxy_8_WasmCustomMap {
    #[inline]
    pub unsafe fn Create(
        isolate: *mut Isolate,
        provider: DirectHandle_WasmCustomMap,
        make_map_non_extensible: bool,
    ) -> DirectHandle_JSObject {
        let object_map = GetOrCreateDebugProxyMap(
            isolate,
            Self::kId,
            Some(NamedDebugProxy_CustomMapProxy_8_WasmCustomMap::CreateTemplate),
            make_map_non_extensible,
        );
        let object = Factory::NewFastOrSlowJSObjectFromMap_i32(
            Isolate::factory(isolate),
            object_map,
            0,
            allocation_type::kYoung,
            MaybeDirectHandle_AllocationSite::new_AllocationSite(DirectHandle_AllocationSite::null()),
            new_js_object_type::kMaybeEmbedderFieldsAndApiWrapper,
        );
        JSObject::SetEmbedderField_Tagged_Object(
            object.op_arrow().op_arrow(),
            Self::kProviderField as i32,
            Tagged_Object::new_TaggedImpl_1_usize(provider.op_deref().base.base),
        );
        DirectHandle_JSObject::new_JSObject(object)
    }
}

impl IndexedDebugProxy_StructProxy_7_WasmStruct {
    #[inline]
    pub unsafe fn Create(
        isolate: *mut Isolate,
        provider: DirectHandle_WasmStruct,
        make_map_non_extensible: bool,
    ) -> DirectHandle_JSObject {
        let object_map = GetOrCreateDebugProxyMap(
            isolate,
            Self::kId,
            Some(NamedDebugProxy_StructProxy_7_WasmStruct::CreateTemplate),
            make_map_non_extensible,
        );
        let object = Factory::NewFastOrSlowJSObjectFromMap_i32(
            Isolate::factory(isolate),
            object_map,
            0,
            allocation_type::kYoung,
            MaybeDirectHandle_AllocationSite::new_AllocationSite(DirectHandle_AllocationSite::null()),
            new_js_object_type::kMaybeEmbedderFieldsAndApiWrapper,
        );
        JSObject::SetEmbedderField_Tagged_Object(
            object.op_arrow().op_arrow(),
            Self::kProviderField as i32,
            Tagged_Object::new_TaggedImpl_1_usize(provider.op_deref().base.base),
        );
        DirectHandle_JSObject::new_JSObject(object)
    }
}

pub type IndexedDebugProxy_FunctionsProxy_0_e7f0_Enum = u32;
impl IndexedDebugProxy_FunctionsProxy_0_e7f0 {
    pub const kProviderField: IndexedDebugProxy_FunctionsProxy_0_e7f0_Enum = 0;
    pub const kFieldCount: IndexedDebugProxy_FunctionsProxy_0_e7f0_Enum = 1;
}

pub type IndexedDebugProxy_GlobalsProxy_1_a672_Enum = u32;
impl IndexedDebugProxy_GlobalsProxy_1_a672 {
    pub const kProviderField: IndexedDebugProxy_GlobalsProxy_1_a672_Enum = 0;
    pub const kFieldCount: IndexedDebugProxy_GlobalsProxy_1_a672_Enum = 1;
}

pub type IndexedDebugProxy_LocalsProxy_5_FixedArray_Enum = u32;
impl IndexedDebugProxy_LocalsProxy_5_FixedArray {
    pub const kProviderField: IndexedDebugProxy_LocalsProxy_5_FixedArray_Enum = 0;
    pub const kFieldCount: IndexedDebugProxy_LocalsProxy_5_FixedArray_Enum = 1;
}

pub type IndexedDebugProxy_MemoriesProxy_2_acf6_Enum = u32;
impl IndexedDebugProxy_MemoriesProxy_2_acf6 {
    pub const kProviderField: IndexedDebugProxy_MemoriesProxy_2_acf6_Enum = 0;
    pub const kFieldCount: IndexedDebugProxy_MemoriesProxy_2_acf6_Enum = 1;
}

pub type IndexedDebugProxy_StackProxy_6_FixedArray_Enum = u32;
impl IndexedDebugProxy_StackProxy_6_FixedArray {
    pub const kProviderField: IndexedDebugProxy_StackProxy_6_FixedArray_Enum = 0;
    pub const kFieldCount: IndexedDebugProxy_StackProxy_6_FixedArray_Enum = 1;
}

pub type IndexedDebugProxy_TablesProxy_3_WasmInstanceObject_Enum = u32;
impl IndexedDebugProxy_TablesProxy_3_WasmInstanceObject {
    pub const kProviderField: IndexedDebugProxy_TablesProxy_3_WasmInstanceObject_Enum = 0;
    pub const kFieldCount: IndexedDebugProxy_TablesProxy_3_WasmInstanceObject_Enum = 1;
}

pub type IndexedDebugProxy_ArrayProxy_9_WasmArray_Enum = u32;
impl IndexedDebugProxy_ArrayProxy_9_WasmArray {
    pub const kProviderField: IndexedDebugProxy_ArrayProxy_9_WasmArray_Enum = 0;
    pub const kFieldCount: IndexedDebugProxy_ArrayProxy_9_WasmArray_Enum = 1;
}

pub type IndexedDebugProxy_CustomMapProxy_8_WasmCustomMap_Enum = u32;
impl IndexedDebugProxy_CustomMapProxy_8_WasmCustomMap {
    pub const kProviderField: IndexedDebugProxy_CustomMapProxy_8_WasmCustomMap_Enum = 0;
    pub const kFieldCount: IndexedDebugProxy_CustomMapProxy_8_WasmCustomMap_Enum = 1;
}

pub type IndexedDebugProxy_StructProxy_7_WasmStruct_Enum = u32;
impl IndexedDebugProxy_StructProxy_7_WasmStruct {
    pub const kProviderField: IndexedDebugProxy_StructProxy_7_WasmStruct_Enum = 0;
    pub const kFieldCount: IndexedDebugProxy_StructProxy_7_WasmStruct_Enum = 1;
}

impl IndexedDebugProxy_FunctionsProxy_0_e7f0 {
    #[inline]
    pub unsafe fn CreateTemplate(isolate: *mut crate::include::v8_isolate::Isolate) -> Local_FunctionTemplate {
        let templ = FunctionTemplate::New(
            isolate,
            None,
            Local_Data::new(),
            Local_Signature::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        FunctionTemplate::SetClassName(
            Local_FunctionTemplate::op_arrow(&raw const templ),
            MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                isolate,
                *FunctionsProxy_kClassName.p(),
                new_string_type::kNormal,
                -1,
            )),
        );
        ObjectTemplate::SetInternalFieldCount(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(
                &raw const templ,
            ))),
            Self::kFieldCount as i32,
        );
        ObjectTemplate::SetHandler_IndexedPropertyHandlerConfiguration_ref(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(
                &raw const templ,
            ))),
            &IndexedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandler(
                Some(Self::IndexedGetter),
                None,
                Some(Self::IndexedQuery),
                None,
                Some(NamedDebugProxy_FunctionsProxy_0::IndexedEnumerator),
                None,
                Some(Self::IndexedDescriptor),
                Local_Data::new(),
                property_handler_flags::kHasNoSideEffect,
            ),
        );
        templ
    }
}

impl IndexedDebugProxy_GlobalsProxy_1_a672 {
    #[inline]
    pub unsafe fn CreateTemplate(isolate: *mut crate::include::v8_isolate::Isolate) -> Local_FunctionTemplate {
        let templ = FunctionTemplate::New(
            isolate,
            None,
            Local_Data::new(),
            Local_Signature::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        FunctionTemplate::SetClassName(
            Local_FunctionTemplate::op_arrow(&raw const templ),
            MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                isolate,
                *GlobalsProxy_kClassName.p(),
                new_string_type::kNormal,
                -1,
            )),
        );
        ObjectTemplate::SetInternalFieldCount(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(
                &raw const templ,
            ))),
            Self::kFieldCount as i32,
        );
        ObjectTemplate::SetHandler_IndexedPropertyHandlerConfiguration_ref(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(
                &raw const templ,
            ))),
            &IndexedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandler(
                Some(Self::IndexedGetter),
                None,
                Some(Self::IndexedQuery),
                None,
                Some(NamedDebugProxy_GlobalsProxy_1::IndexedEnumerator),
                None,
                Some(Self::IndexedDescriptor),
                Local_Data::new(),
                property_handler_flags::kHasNoSideEffect,
            ),
        );
        templ
    }
}

impl IndexedDebugProxy_LocalsProxy_5_FixedArray {
    #[inline]
    pub unsafe fn CreateTemplate(isolate: *mut crate::include::v8_isolate::Isolate) -> Local_FunctionTemplate {
        let templ = FunctionTemplate::New(
            isolate,
            None,
            Local_Data::new(),
            Local_Signature::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        FunctionTemplate::SetClassName(
            Local_FunctionTemplate::op_arrow(&raw const templ),
            MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                isolate,
                *LocalsProxy_kClassName.p(),
                new_string_type::kNormal,
                -1,
            )),
        );
        ObjectTemplate::SetInternalFieldCount(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(
                &raw const templ,
            ))),
            Self::kFieldCount as i32,
        );
        ObjectTemplate::SetHandler_IndexedPropertyHandlerConfiguration_ref(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(
                &raw const templ,
            ))),
            &IndexedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandler(
                Some(Self::IndexedGetter),
                None,
                Some(Self::IndexedQuery),
                None,
                Some(NamedDebugProxy_LocalsProxy_5_FixedArray::IndexedEnumerator),
                None,
                Some(Self::IndexedDescriptor),
                Local_Data::new(),
                property_handler_flags::kHasNoSideEffect,
            ),
        );
        templ
    }
}

impl IndexedDebugProxy_MemoriesProxy_2_acf6 {
    #[inline]
    pub unsafe fn CreateTemplate(isolate: *mut crate::include::v8_isolate::Isolate) -> Local_FunctionTemplate {
        let templ = FunctionTemplate::New(
            isolate,
            None,
            Local_Data::new(),
            Local_Signature::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        FunctionTemplate::SetClassName(
            Local_FunctionTemplate::op_arrow(&raw const templ),
            MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                isolate,
                *MemoriesProxy_kClassName.p(),
                new_string_type::kNormal,
                -1,
            )),
        );
        ObjectTemplate::SetInternalFieldCount(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(
                &raw const templ,
            ))),
            Self::kFieldCount as i32,
        );
        ObjectTemplate::SetHandler_IndexedPropertyHandlerConfiguration_ref(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(
                &raw const templ,
            ))),
            &IndexedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandler(
                Some(Self::IndexedGetter),
                None,
                Some(Self::IndexedQuery),
                None,
                Some(NamedDebugProxy_MemoriesProxy_2::IndexedEnumerator),
                None,
                Some(Self::IndexedDescriptor),
                Local_Data::new(),
                property_handler_flags::kHasNoSideEffect,
            ),
        );
        templ
    }
}

impl IndexedDebugProxy_StackProxy_6_FixedArray {
    #[inline]
    pub unsafe fn CreateTemplate(isolate: *mut crate::include::v8_isolate::Isolate) -> Local_FunctionTemplate {
        let templ = FunctionTemplate::New(
            isolate,
            None,
            Local_Data::new(),
            Local_Signature::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        FunctionTemplate::SetClassName(
            Local_FunctionTemplate::op_arrow(&raw const templ),
            MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                isolate,
                *StackProxy_kClassName.p(),
                new_string_type::kNormal,
                -1,
            )),
        );
        ObjectTemplate::SetInternalFieldCount(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(
                &raw const templ,
            ))),
            Self::kFieldCount as i32,
        );
        ObjectTemplate::SetHandler_IndexedPropertyHandlerConfiguration_ref(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(
                &raw const templ,
            ))),
            &IndexedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandler(
                Some(Self::IndexedGetter),
                None,
                Some(Self::IndexedQuery),
                None,
                Some(Self::IndexedEnumerator),
                None,
                Some(Self::IndexedDescriptor),
                Local_Data::new(),
                property_handler_flags::kHasNoSideEffect,
            ),
        );
        templ
    }
}

impl IndexedDebugProxy_TablesProxy_3_WasmInstanceObject {
    #[inline]
    pub unsafe fn CreateTemplate(isolate: *mut crate::include::v8_isolate::Isolate) -> Local_FunctionTemplate {
        let templ = FunctionTemplate::New(
            isolate,
            None,
            Local_Data::new(),
            Local_Signature::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        FunctionTemplate::SetClassName(
            Local_FunctionTemplate::op_arrow(&raw const templ),
            MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                isolate,
                *TablesProxy_kClassName.p(),
                new_string_type::kNormal,
                -1,
            )),
        );
        ObjectTemplate::SetInternalFieldCount(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(
                &raw const templ,
            ))),
            Self::kFieldCount as i32,
        );
        ObjectTemplate::SetHandler_IndexedPropertyHandlerConfiguration_ref(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(
                &raw const templ,
            ))),
            &IndexedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandler(
                Some(Self::IndexedGetter),
                None,
                Some(Self::IndexedQuery),
                None,
                Some(NamedDebugProxy_TablesProxy_3::IndexedEnumerator),
                None,
                Some(Self::IndexedDescriptor),
                Local_Data::new(),
                property_handler_flags::kHasNoSideEffect,
            ),
        );
        templ
    }
}

impl IndexedDebugProxy_ArrayProxy_9_WasmArray {
    #[inline]
    pub unsafe fn CreateTemplate(isolate: *mut crate::include::v8_isolate::Isolate) -> Local_FunctionTemplate {
        let templ = FunctionTemplate::New(
            isolate,
            None,
            Local_Data::new(),
            Local_Signature::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        FunctionTemplate::SetClassName(
            Local_FunctionTemplate::op_arrow(&raw const templ),
            MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                isolate,
                *ArrayProxy_kClassName.p(),
                new_string_type::kNormal,
                -1,
            )),
        );
        ObjectTemplate::SetInternalFieldCount(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(
                &raw const templ,
            ))),
            Self::kFieldCount as i32,
        );
        ObjectTemplate::SetHandler_IndexedPropertyHandlerConfiguration_ref(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(
                &raw const templ,
            ))),
            &IndexedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandler(
                Some(Self::IndexedGetter),
                None,
                Some(Self::IndexedQuery),
                None,
                Some(Self::IndexedEnumerator),
                None,
                Some(Self::IndexedDescriptor),
                Local_Data::new(),
                property_handler_flags::kHasNoSideEffect,
            ),
        );
        templ
    }
}

impl IndexedDebugProxy_CustomMapProxy_8_WasmCustomMap {
    #[inline]
    pub unsafe fn CreateTemplate(isolate: *mut crate::include::v8_isolate::Isolate) -> Local_FunctionTemplate {
        let templ = FunctionTemplate::New(
            isolate,
            None,
            Local_Data::new(),
            Local_Signature::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        FunctionTemplate::SetClassName(
            Local_FunctionTemplate::op_arrow(&raw const templ),
            MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                isolate,
                *StructProxyImpl_CustomMapProxy_8_WasmCustomMap_kClassName.p(),
                new_string_type::kNormal,
                -1,
            )),
        );
        ObjectTemplate::SetInternalFieldCount(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(
                &raw const templ,
            ))),
            Self::kFieldCount as i32,
        );
        ObjectTemplate::SetHandler_IndexedPropertyHandlerConfiguration_ref(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(
                &raw const templ,
            ))),
            &IndexedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandler(
                Some(Self::IndexedGetter),
                None,
                Some(Self::IndexedQuery),
                None,
                Some(NamedDebugProxy_CustomMapProxy_8_WasmCustomMap::IndexedEnumerator),
                None,
                Some(Self::IndexedDescriptor),
                Local_Data::new(),
                property_handler_flags::kHasNoSideEffect,
            ),
        );
        templ
    }
}

impl IndexedDebugProxy_StructProxy_7_WasmStruct {
    #[inline]
    pub unsafe fn CreateTemplate(isolate: *mut crate::include::v8_isolate::Isolate) -> Local_FunctionTemplate {
        let templ = FunctionTemplate::New(
            isolate,
            None,
            Local_Data::new(),
            Local_Signature::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        FunctionTemplate::SetClassName(
            Local_FunctionTemplate::op_arrow(&raw const templ),
            MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                isolate,
                *StructProxyImpl_StructProxy_7_WasmStruct_kClassName.p(),
                new_string_type::kNormal,
                -1,
            )),
        );
        ObjectTemplate::SetInternalFieldCount(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(
                &raw const templ,
            ))),
            Self::kFieldCount as i32,
        );
        ObjectTemplate::SetHandler_IndexedPropertyHandlerConfiguration_ref(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(
                &raw const templ,
            ))),
            &IndexedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandler(
                Some(Self::IndexedGetter),
                None,
                Some(Self::IndexedQuery),
                None,
                Some(NamedDebugProxy_StructProxy_7_WasmStruct::IndexedEnumerator),
                None,
                Some(Self::IndexedDescriptor),
                Local_Data::new(),
                property_handler_flags::kHasNoSideEffect,
            ),
        );
        templ
    }
}

impl IndexedDebugProxy_FunctionsProxy_0_e7f0 {
    #[inline]
    pub unsafe fn GetIsolate_Array(info: *const PropertyCallbackInfo_Array) -> *mut Isolate {
        PropertyCallbackInfo_Array::GetIsolate(info) as *mut Isolate
    }

    #[inline]
    pub unsafe fn GetIsolate_Integer(info: *const PropertyCallbackInfo_Integer) -> *mut Isolate {
        PropertyCallbackInfo_Integer::GetIsolate(info) as *mut Isolate
    }

    #[inline]
    pub unsafe fn GetIsolate_Value(info: *const PropertyCallbackInfo_Value) -> *mut Isolate {
        PropertyCallbackInfo_Value::GetIsolate(info) as *mut Isolate
    }
}

impl IndexedDebugProxy_GlobalsProxy_1_a672 {
    #[inline]
    pub unsafe fn GetIsolate_Array(info: *const PropertyCallbackInfo_Array) -> *mut Isolate {
        PropertyCallbackInfo_Array::GetIsolate(info) as *mut Isolate
    }

    #[inline]
    pub unsafe fn GetIsolate_Integer(info: *const PropertyCallbackInfo_Integer) -> *mut Isolate {
        PropertyCallbackInfo_Integer::GetIsolate(info) as *mut Isolate
    }

    #[inline]
    pub unsafe fn GetIsolate_Value(info: *const PropertyCallbackInfo_Value) -> *mut Isolate {
        PropertyCallbackInfo_Value::GetIsolate(info) as *mut Isolate
    }
}

impl IndexedDebugProxy_LocalsProxy_5_FixedArray {
    #[inline]
    pub unsafe fn GetIsolate_Array(info: *const PropertyCallbackInfo_Array) -> *mut Isolate {
        PropertyCallbackInfo_Array::GetIsolate(info) as *mut Isolate
    }

    #[inline]
    pub unsafe fn GetIsolate_Integer(info: *const PropertyCallbackInfo_Integer) -> *mut Isolate {
        PropertyCallbackInfo_Integer::GetIsolate(info) as *mut Isolate
    }

    #[inline]
    pub unsafe fn GetIsolate_Value(info: *const PropertyCallbackInfo_Value) -> *mut Isolate {
        PropertyCallbackInfo_Value::GetIsolate(info) as *mut Isolate
    }
}

impl IndexedDebugProxy_MemoriesProxy_2_acf6 {
    #[inline]
    pub unsafe fn GetIsolate_Array(info: *const PropertyCallbackInfo_Array) -> *mut Isolate {
        PropertyCallbackInfo_Array::GetIsolate(info) as *mut Isolate
    }

    #[inline]
    pub unsafe fn GetIsolate_Integer(info: *const PropertyCallbackInfo_Integer) -> *mut Isolate {
        PropertyCallbackInfo_Integer::GetIsolate(info) as *mut Isolate
    }

    #[inline]
    pub unsafe fn GetIsolate_Value(info: *const PropertyCallbackInfo_Value) -> *mut Isolate {
        PropertyCallbackInfo_Value::GetIsolate(info) as *mut Isolate
    }
}

impl IndexedDebugProxy_StackProxy_6_FixedArray {
    #[inline]
    pub unsafe fn GetIsolate_Array(info: *const PropertyCallbackInfo_Array) -> *mut Isolate {
        PropertyCallbackInfo_Array::GetIsolate(info) as *mut Isolate
    }

    #[inline]
    pub unsafe fn GetIsolate_Integer(info: *const PropertyCallbackInfo_Integer) -> *mut Isolate {
        PropertyCallbackInfo_Integer::GetIsolate(info) as *mut Isolate
    }

    #[inline]
    pub unsafe fn GetIsolate_Value(info: *const PropertyCallbackInfo_Value) -> *mut Isolate {
        PropertyCallbackInfo_Value::GetIsolate(info) as *mut Isolate
    }
}

impl IndexedDebugProxy_TablesProxy_3_WasmInstanceObject {
    #[inline]
    pub unsafe fn GetIsolate_Array(info: *const PropertyCallbackInfo_Array) -> *mut Isolate {
        PropertyCallbackInfo_Array::GetIsolate(info) as *mut Isolate
    }

    #[inline]
    pub unsafe fn GetIsolate_Integer(info: *const PropertyCallbackInfo_Integer) -> *mut Isolate {
        PropertyCallbackInfo_Integer::GetIsolate(info) as *mut Isolate
    }

    #[inline]
    pub unsafe fn GetIsolate_Value(info: *const PropertyCallbackInfo_Value) -> *mut Isolate {
        PropertyCallbackInfo_Value::GetIsolate(info) as *mut Isolate
    }
}

impl IndexedDebugProxy_ArrayProxy_9_WasmArray {
    #[inline]
    pub unsafe fn GetIsolate_Array(info: *const PropertyCallbackInfo_Array) -> *mut Isolate {
        PropertyCallbackInfo_Array::GetIsolate(info) as *mut Isolate
    }

    #[inline]
    pub unsafe fn GetIsolate_Integer(info: *const PropertyCallbackInfo_Integer) -> *mut Isolate {
        PropertyCallbackInfo_Integer::GetIsolate(info) as *mut Isolate
    }

    #[inline]
    pub unsafe fn GetIsolate_Value(info: *const PropertyCallbackInfo_Value) -> *mut Isolate {
        PropertyCallbackInfo_Value::GetIsolate(info) as *mut Isolate
    }
}

impl IndexedDebugProxy_CustomMapProxy_8_WasmCustomMap {
    #[inline]
    pub unsafe fn GetIsolate_Array(info: *const PropertyCallbackInfo_Array) -> *mut Isolate {
        PropertyCallbackInfo_Array::GetIsolate(info) as *mut Isolate
    }

    #[inline]
    pub unsafe fn GetIsolate_Integer(info: *const PropertyCallbackInfo_Integer) -> *mut Isolate {
        PropertyCallbackInfo_Integer::GetIsolate(info) as *mut Isolate
    }

    #[inline]
    pub unsafe fn GetIsolate_Value(info: *const PropertyCallbackInfo_Value) -> *mut Isolate {
        PropertyCallbackInfo_Value::GetIsolate(info) as *mut Isolate
    }
}

impl IndexedDebugProxy_StructProxy_7_WasmStruct {
    #[inline]
    pub unsafe fn GetIsolate_Array(info: *const PropertyCallbackInfo_Array) -> *mut Isolate {
        PropertyCallbackInfo_Array::GetIsolate(info) as *mut Isolate
    }

    #[inline]
    pub unsafe fn GetIsolate_Integer(info: *const PropertyCallbackInfo_Integer) -> *mut Isolate {
        PropertyCallbackInfo_Integer::GetIsolate(info) as *mut Isolate
    }

    #[inline]
    pub unsafe fn GetIsolate_Value(info: *const PropertyCallbackInfo_Value) -> *mut Isolate {
        PropertyCallbackInfo_Value::GetIsolate(info) as *mut Isolate
    }
}

impl IndexedDebugProxy_FunctionsProxy_0_e7f0 {
    #[inline]
    pub unsafe fn GetHolder_Array(info: *const PropertyCallbackInfo_Array) -> DirectHandle_JSObject {
        DirectHandle_JSObject::new_JSObject(Cast_JSObject_JSReceiver_Handle(
            Utils::OpenHandle_Object_ptr(Local_Object::op_deref(&PropertyCallbackInfo_Array::Holder(info)), false),
            SourceLocation::CurrentIfDebug(),
        ))
    }

    #[inline]
    pub unsafe fn GetHolder_Integer(info: *const PropertyCallbackInfo_Integer) -> DirectHandle_JSObject {
        DirectHandle_JSObject::new_JSObject(Cast_JSObject_JSReceiver_Handle(
            Utils::OpenHandle_Object_ptr(Local_Object::op_deref(&PropertyCallbackInfo_Integer::Holder(info)), false),
            SourceLocation::CurrentIfDebug(),
        ))
    }

    #[inline]
    pub unsafe fn GetHolder_Value(info: *const PropertyCallbackInfo_Value) -> DirectHandle_JSObject {
        DirectHandle_JSObject::new_JSObject(Cast_JSObject_JSReceiver_Handle(
            Utils::OpenHandle_Object_ptr(Local_Object::op_deref(&PropertyCallbackInfo_Value::Holder(info)), false),
            SourceLocation::CurrentIfDebug(),
        ))
    }
}

impl IndexedDebugProxy_GlobalsProxy_1_a672 {
    #[inline]
    pub unsafe fn GetHolder_Array(info: *const PropertyCallbackInfo_Array) -> DirectHandle_JSObject {
        DirectHandle_JSObject::new_JSObject(Cast_JSObject_JSReceiver_Handle(
            Utils::OpenHandle_Object_ptr(Local_Object::op_deref(&PropertyCallbackInfo_Array::Holder(info)), false),
            SourceLocation::CurrentIfDebug(),
        ))
    }

    #[inline]
    pub unsafe fn GetHolder_Integer(info: *const PropertyCallbackInfo_Integer) -> DirectHandle_JSObject {
        DirectHandle_JSObject::new_JSObject(Cast_JSObject_JSReceiver_Handle(
            Utils::OpenHandle_Object_ptr(Local_Object::op_deref(&PropertyCallbackInfo_Integer::Holder(info)), false),
            SourceLocation::CurrentIfDebug(),
        ))
    }

    #[inline]
    pub unsafe fn GetHolder_Value(info: *const PropertyCallbackInfo_Value) -> DirectHandle_JSObject {
        DirectHandle_JSObject::new_JSObject(Cast_JSObject_JSReceiver_Handle(
            Utils::OpenHandle_Object_ptr(Local_Object::op_deref(&PropertyCallbackInfo_Value::Holder(info)), false),
            SourceLocation::CurrentIfDebug(),
        ))
    }
}

impl IndexedDebugProxy_LocalsProxy_5_FixedArray {
    #[inline]
    pub unsafe fn GetHolder_Array(info: *const PropertyCallbackInfo_Array) -> DirectHandle_JSObject {
        DirectHandle_JSObject::new_JSObject(Cast_JSObject_JSReceiver_Handle(
            Utils::OpenHandle_Object_ptr(Local_Object::op_deref(&PropertyCallbackInfo_Array::Holder(info)), false),
            SourceLocation::CurrentIfDebug(),
        ))
    }

    #[inline]
    pub unsafe fn GetHolder_Integer(info: *const PropertyCallbackInfo_Integer) -> DirectHandle_JSObject {
        DirectHandle_JSObject::new_JSObject(Cast_JSObject_JSReceiver_Handle(
            Utils::OpenHandle_Object_ptr(Local_Object::op_deref(&PropertyCallbackInfo_Integer::Holder(info)), false),
            SourceLocation::CurrentIfDebug(),
        ))
    }

    #[inline]
    pub unsafe fn GetHolder_Value(info: *const PropertyCallbackInfo_Value) -> DirectHandle_JSObject {
        DirectHandle_JSObject::new_JSObject(Cast_JSObject_JSReceiver_Handle(
            Utils::OpenHandle_Object_ptr(Local_Object::op_deref(&PropertyCallbackInfo_Value::Holder(info)), false),
            SourceLocation::CurrentIfDebug(),
        ))
    }
}

impl IndexedDebugProxy_MemoriesProxy_2_acf6 {
    #[inline]
    pub unsafe fn GetHolder_Array(info: *const PropertyCallbackInfo_Array) -> DirectHandle_JSObject {
        DirectHandle_JSObject::new_JSObject(Cast_JSObject_JSReceiver_Handle(
            Utils::OpenHandle_Object_ptr(Local_Object::op_deref(&PropertyCallbackInfo_Array::Holder(info)), false),
            SourceLocation::CurrentIfDebug(),
        ))
    }

    #[inline]
    pub unsafe fn GetHolder_Integer(info: *const PropertyCallbackInfo_Integer) -> DirectHandle_JSObject {
        DirectHandle_JSObject::new_JSObject(Cast_JSObject_JSReceiver_Handle(
            Utils::OpenHandle_Object_ptr(Local_Object::op_deref(&PropertyCallbackInfo_Integer::Holder(info)), false),
            SourceLocation::CurrentIfDebug(),
        ))
    }

    #[inline]
    pub unsafe fn GetHolder_Value(info: *const PropertyCallbackInfo_Value) -> DirectHandle_JSObject {
        DirectHandle_JSObject::new_JSObject(Cast_JSObject_JSReceiver_Handle(
            Utils::OpenHandle_Object_ptr(Local_Object::op_deref(&PropertyCallbackInfo_Value::Holder(info)), false),
            SourceLocation::CurrentIfDebug(),
        ))
    }
}

impl IndexedDebugProxy_StackProxy_6_FixedArray {
    #[inline]
    pub unsafe fn GetHolder_Array(info: *const PropertyCallbackInfo_Array) -> DirectHandle_JSObject {
        DirectHandle_JSObject::new_JSObject(Cast_JSObject_JSReceiver_Handle(
            Utils::OpenHandle_Object_ptr(Local_Object::op_deref(&PropertyCallbackInfo_Array::Holder(info)), false),
            SourceLocation::CurrentIfDebug(),
        ))
    }

    #[inline]
    pub unsafe fn GetHolder_Integer(info: *const PropertyCallbackInfo_Integer) -> DirectHandle_JSObject {
        DirectHandle_JSObject::new_JSObject(Cast_JSObject_JSReceiver_Handle(
            Utils::OpenHandle_Object_ptr(Local_Object::op_deref(&PropertyCallbackInfo_Integer::Holder(info)), false),
            SourceLocation::CurrentIfDebug(),
        ))
    }

    #[inline]
    pub unsafe fn GetHolder_Value(info: *const PropertyCallbackInfo_Value) -> DirectHandle_JSObject {
        DirectHandle_JSObject::new_JSObject(Cast_JSObject_JSReceiver_Handle(
            Utils::OpenHandle_Object_ptr(Local_Object::op_deref(&PropertyCallbackInfo_Value::Holder(info)), false),
            SourceLocation::CurrentIfDebug(),
        ))
    }
}

impl IndexedDebugProxy_TablesProxy_3_WasmInstanceObject {
    #[inline]
    pub unsafe fn GetHolder_Array(info: *const PropertyCallbackInfo_Array) -> DirectHandle_JSObject {
        DirectHandle_JSObject::new_JSObject(Cast_JSObject_JSReceiver_Handle(
            Utils::OpenHandle_Object_ptr(Local_Object::op_deref(&PropertyCallbackInfo_Array::Holder(info)), false),
            SourceLocation::CurrentIfDebug(),
        ))
    }

    #[inline]
    pub unsafe fn GetHolder_Integer(info: *const PropertyCallbackInfo_Integer) -> DirectHandle_JSObject {
        DirectHandle_JSObject::new_JSObject(Cast_JSObject_JSReceiver_Handle(
            Utils::OpenHandle_Object_ptr(Local_Object::op_deref(&PropertyCallbackInfo_Integer::Holder(info)), false),
            SourceLocation::CurrentIfDebug(),
        ))
    }

    #[inline]
    pub unsafe fn GetHolder_Value(info: *const PropertyCallbackInfo_Value) -> DirectHandle_JSObject {
        DirectHandle_JSObject::new_JSObject(Cast_JSObject_JSReceiver_Handle(
            Utils::OpenHandle_Object_ptr(Local_Object::op_deref(&PropertyCallbackInfo_Value::Holder(info)), false),
            SourceLocation::CurrentIfDebug(),
        ))
    }
}

impl IndexedDebugProxy_ArrayProxy_9_WasmArray {
    #[inline]
    pub unsafe fn GetHolder_Array(info: *const PropertyCallbackInfo_Array) -> DirectHandle_JSObject {
        DirectHandle_JSObject::new_JSObject(Cast_JSObject_JSReceiver_Handle(
            Utils::OpenHandle_Object_ptr(Local_Object::op_deref(&PropertyCallbackInfo_Array::Holder(info)), false),
            SourceLocation::CurrentIfDebug(),
        ))
    }

    #[inline]
    pub unsafe fn GetHolder_Integer(info: *const PropertyCallbackInfo_Integer) -> DirectHandle_JSObject {
        DirectHandle_JSObject::new_JSObject(Cast_JSObject_JSReceiver_Handle(
            Utils::OpenHandle_Object_ptr(Local_Object::op_deref(&PropertyCallbackInfo_Integer::Holder(info)), false),
            SourceLocation::CurrentIfDebug(),
        ))
    }

    #[inline]
    pub unsafe fn GetHolder_Value(info: *const PropertyCallbackInfo_Value) -> DirectHandle_JSObject {
        DirectHandle_JSObject::new_JSObject(Cast_JSObject_JSReceiver_Handle(
            Utils::OpenHandle_Object_ptr(Local_Object::op_deref(&PropertyCallbackInfo_Value::Holder(info)), false),
            SourceLocation::CurrentIfDebug(),
        ))
    }
}

impl IndexedDebugProxy_CustomMapProxy_8_WasmCustomMap {
    #[inline]
    pub unsafe fn GetHolder_Array(info: *const PropertyCallbackInfo_Array) -> DirectHandle_JSObject {
        DirectHandle_JSObject::new_JSObject(Cast_JSObject_JSReceiver_Handle(
            Utils::OpenHandle_Object_ptr(Local_Object::op_deref(&PropertyCallbackInfo_Array::Holder(info)), false),
            SourceLocation::CurrentIfDebug(),
        ))
    }

    #[inline]
    pub unsafe fn GetHolder_Integer(info: *const PropertyCallbackInfo_Integer) -> DirectHandle_JSObject {
        DirectHandle_JSObject::new_JSObject(Cast_JSObject_JSReceiver_Handle(
            Utils::OpenHandle_Object_ptr(Local_Object::op_deref(&PropertyCallbackInfo_Integer::Holder(info)), false),
            SourceLocation::CurrentIfDebug(),
        ))
    }

    #[inline]
    pub unsafe fn GetHolder_Value(info: *const PropertyCallbackInfo_Value) -> DirectHandle_JSObject {
        DirectHandle_JSObject::new_JSObject(Cast_JSObject_JSReceiver_Handle(
            Utils::OpenHandle_Object_ptr(Local_Object::op_deref(&PropertyCallbackInfo_Value::Holder(info)), false),
            SourceLocation::CurrentIfDebug(),
        ))
    }
}

impl IndexedDebugProxy_StructProxy_7_WasmStruct {
    #[inline]
    pub unsafe fn GetHolder_Array(info: *const PropertyCallbackInfo_Array) -> DirectHandle_JSObject {
        DirectHandle_JSObject::new_JSObject(Cast_JSObject_JSReceiver_Handle(
            Utils::OpenHandle_Object_ptr(Local_Object::op_deref(&PropertyCallbackInfo_Array::Holder(info)), false),
            SourceLocation::CurrentIfDebug(),
        ))
    }

    #[inline]
    pub unsafe fn GetHolder_Integer(info: *const PropertyCallbackInfo_Integer) -> DirectHandle_JSObject {
        DirectHandle_JSObject::new_JSObject(Cast_JSObject_JSReceiver_Handle(
            Utils::OpenHandle_Object_ptr(Local_Object::op_deref(&PropertyCallbackInfo_Integer::Holder(info)), false),
            SourceLocation::CurrentIfDebug(),
        ))
    }

    #[inline]
    pub unsafe fn GetHolder_Value(info: *const PropertyCallbackInfo_Value) -> DirectHandle_JSObject {
        DirectHandle_JSObject::new_JSObject(Cast_JSObject_JSReceiver_Handle(
            Utils::OpenHandle_Object_ptr(Local_Object::op_deref(&PropertyCallbackInfo_Value::Holder(info)), false),
            SourceLocation::CurrentIfDebug(),
        ))
    }
}

impl IndexedDebugProxy_FunctionsProxy_0_e7f0 {
    #[inline]
    pub unsafe fn GetProvider(holder: DirectHandle_JSObject, isolate: *mut Isolate) -> DirectHandle_WasmInstanceObject {
        direct_handle_WasmInstanceObject(
            Cast_WasmInstanceObject_Object_Tagged(
                JSObject::GetEmbedderField(holder.op_arrow().op_arrow().op_arrow(), Self::kProviderField as i32),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        )
    }
}

impl IndexedDebugProxy_GlobalsProxy_1_a672 {
    #[inline]
    pub unsafe fn GetProvider(holder: DirectHandle_JSObject, isolate: *mut Isolate) -> DirectHandle_WasmInstanceObject {
        direct_handle_WasmInstanceObject(
            Cast_WasmInstanceObject_Object_Tagged(
                JSObject::GetEmbedderField(holder.op_arrow().op_arrow().op_arrow(), Self::kProviderField as i32),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        )
    }
}

impl IndexedDebugProxy_LocalsProxy_5_FixedArray {
    #[inline]
    pub unsafe fn GetProvider(holder: DirectHandle_JSObject, isolate: *mut Isolate) -> DirectHandle_FixedArray {
        direct_handle_FixedArray(
            Cast_FixedArray_Object_Tagged(
                JSObject::GetEmbedderField(holder.op_arrow().op_arrow().op_arrow(), Self::kProviderField as i32),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        )
    }
}

impl IndexedDebugProxy_MemoriesProxy_2_acf6 {
    #[inline]
    pub unsafe fn GetProvider(holder: DirectHandle_JSObject, isolate: *mut Isolate) -> DirectHandle_WasmInstanceObject {
        direct_handle_WasmInstanceObject(
            Cast_WasmInstanceObject_Object_Tagged(
                JSObject::GetEmbedderField(holder.op_arrow().op_arrow().op_arrow(), Self::kProviderField as i32),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        )
    }
}

impl IndexedDebugProxy_StackProxy_6_FixedArray {
    #[inline]
    pub unsafe fn GetProvider(holder: DirectHandle_JSObject, isolate: *mut Isolate) -> DirectHandle_FixedArray {
        direct_handle_FixedArray(
            Cast_FixedArray_Object_Tagged(
                JSObject::GetEmbedderField(holder.op_arrow().op_arrow().op_arrow(), Self::kProviderField as i32),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        )
    }
}

impl IndexedDebugProxy_TablesProxy_3_WasmInstanceObject {
    #[inline]
    pub unsafe fn GetProvider(holder: DirectHandle_JSObject, isolate: *mut Isolate) -> DirectHandle_WasmInstanceObject {
        direct_handle_WasmInstanceObject(
            Cast_WasmInstanceObject_Object_Tagged(
                JSObject::GetEmbedderField(holder.op_arrow().op_arrow().op_arrow(), Self::kProviderField as i32),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        )
    }
}

impl IndexedDebugProxy_ArrayProxy_9_WasmArray {
    #[inline]
    pub unsafe fn GetProvider(holder: DirectHandle_JSObject, isolate: *mut Isolate) -> DirectHandle_WasmArray {
        direct_handle_WasmArray(
            Cast_WasmArray_Object_Tagged(
                JSObject::GetEmbedderField(holder.op_arrow().op_arrow().op_arrow(), Self::kProviderField as i32),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        )
    }
}

impl IndexedDebugProxy_CustomMapProxy_8_WasmCustomMap {
    #[inline]
    pub unsafe fn GetProvider(holder: DirectHandle_JSObject, isolate: *mut Isolate) -> DirectHandle_WasmCustomMap {
        direct_handle_WasmCustomMap(
            Cast_WasmCustomMap_Object_Tagged(
                JSObject::GetEmbedderField(holder.op_arrow().op_arrow().op_arrow(), Self::kProviderField as i32),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        )
    }
}

impl IndexedDebugProxy_StructProxy_7_WasmStruct {
    #[inline]
    pub unsafe fn GetProvider(holder: DirectHandle_JSObject, isolate: *mut Isolate) -> DirectHandle_WasmStruct {
        direct_handle_WasmStruct(
            Cast_WasmStruct_Object_Tagged(
                JSObject::GetEmbedderField(holder.op_arrow().op_arrow().op_arrow(), Self::kProviderField as i32),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        )
    }
}

impl IndexedDebugProxy_FunctionsProxy_0_e7f0 {
    #[inline]
    pub unsafe fn GetProvider_Integer(info: *const PropertyCallbackInfo_Integer) -> DirectHandle_WasmInstanceObject {
        Self::GetProvider(Self::GetHolder_Integer(info), Self::GetIsolate_Integer(info))
    }

    #[inline]
    pub unsafe fn GetProvider_Value(info: *const PropertyCallbackInfo_Value) -> DirectHandle_WasmInstanceObject {
        Self::GetProvider(Self::GetHolder_Value(info), Self::GetIsolate_Value(info))
    }
}

impl IndexedDebugProxy_GlobalsProxy_1_a672 {
    #[inline]
    pub unsafe fn GetProvider_Integer(info: *const PropertyCallbackInfo_Integer) -> DirectHandle_WasmInstanceObject {
        Self::GetProvider(Self::GetHolder_Integer(info), Self::GetIsolate_Integer(info))
    }

    #[inline]
    pub unsafe fn GetProvider_Value(info: *const PropertyCallbackInfo_Value) -> DirectHandle_WasmInstanceObject {
        Self::GetProvider(Self::GetHolder_Value(info), Self::GetIsolate_Value(info))
    }
}

impl IndexedDebugProxy_LocalsProxy_5_FixedArray {
    #[inline]
    pub unsafe fn GetProvider_Integer(info: *const PropertyCallbackInfo_Integer) -> DirectHandle_FixedArray {
        Self::GetProvider(Self::GetHolder_Integer(info), Self::GetIsolate_Integer(info))
    }

    #[inline]
    pub unsafe fn GetProvider_Value(info: *const PropertyCallbackInfo_Value) -> DirectHandle_FixedArray {
        Self::GetProvider(Self::GetHolder_Value(info), Self::GetIsolate_Value(info))
    }
}

impl IndexedDebugProxy_MemoriesProxy_2_acf6 {
    #[inline]
    pub unsafe fn GetProvider_Integer(info: *const PropertyCallbackInfo_Integer) -> DirectHandle_WasmInstanceObject {
        Self::GetProvider(Self::GetHolder_Integer(info), Self::GetIsolate_Integer(info))
    }

    #[inline]
    pub unsafe fn GetProvider_Value(info: *const PropertyCallbackInfo_Value) -> DirectHandle_WasmInstanceObject {
        Self::GetProvider(Self::GetHolder_Value(info), Self::GetIsolate_Value(info))
    }
}

impl IndexedDebugProxy_StackProxy_6_FixedArray {
    #[inline]
    pub unsafe fn GetProvider_Array(info: *const PropertyCallbackInfo_Array) -> DirectHandle_FixedArray {
        Self::GetProvider(Self::GetHolder_Array(info), Self::GetIsolate_Array(info))
    }

    #[inline]
    pub unsafe fn GetProvider_Integer(info: *const PropertyCallbackInfo_Integer) -> DirectHandle_FixedArray {
        Self::GetProvider(Self::GetHolder_Integer(info), Self::GetIsolate_Integer(info))
    }

    #[inline]
    pub unsafe fn GetProvider_Value(info: *const PropertyCallbackInfo_Value) -> DirectHandle_FixedArray {
        Self::GetProvider(Self::GetHolder_Value(info), Self::GetIsolate_Value(info))
    }
}

impl IndexedDebugProxy_TablesProxy_3_WasmInstanceObject {
    #[inline]
    pub unsafe fn GetProvider_Integer(info: *const PropertyCallbackInfo_Integer) -> DirectHandle_WasmInstanceObject {
        Self::GetProvider(Self::GetHolder_Integer(info), Self::GetIsolate_Integer(info))
    }

    #[inline]
    pub unsafe fn GetProvider_Value(info: *const PropertyCallbackInfo_Value) -> DirectHandle_WasmInstanceObject {
        Self::GetProvider(Self::GetHolder_Value(info), Self::GetIsolate_Value(info))
    }
}

impl IndexedDebugProxy_ArrayProxy_9_WasmArray {
    #[inline]
    pub unsafe fn GetProvider_Array(info: *const PropertyCallbackInfo_Array) -> DirectHandle_WasmArray {
        Self::GetProvider(Self::GetHolder_Array(info), Self::GetIsolate_Array(info))
    }

    #[inline]
    pub unsafe fn GetProvider_Integer(info: *const PropertyCallbackInfo_Integer) -> DirectHandle_WasmArray {
        Self::GetProvider(Self::GetHolder_Integer(info), Self::GetIsolate_Integer(info))
    }

    #[inline]
    pub unsafe fn GetProvider_Value(info: *const PropertyCallbackInfo_Value) -> DirectHandle_WasmArray {
        Self::GetProvider(Self::GetHolder_Value(info), Self::GetIsolate_Value(info))
    }
}

impl IndexedDebugProxy_CustomMapProxy_8_WasmCustomMap {
    #[inline]
    pub unsafe fn GetProvider_Integer(info: *const PropertyCallbackInfo_Integer) -> DirectHandle_WasmCustomMap {
        Self::GetProvider(Self::GetHolder_Integer(info), Self::GetIsolate_Integer(info))
    }

    #[inline]
    pub unsafe fn GetProvider_Value(info: *const PropertyCallbackInfo_Value) -> DirectHandle_WasmCustomMap {
        Self::GetProvider(Self::GetHolder_Value(info), Self::GetIsolate_Value(info))
    }
}

impl IndexedDebugProxy_StructProxy_7_WasmStruct {
    #[inline]
    pub unsafe fn GetProvider_Integer(info: *const PropertyCallbackInfo_Integer) -> DirectHandle_WasmStruct {
        Self::GetProvider(Self::GetHolder_Integer(info), Self::GetIsolate_Integer(info))
    }

    #[inline]
    pub unsafe fn GetProvider_Value(info: *const PropertyCallbackInfo_Value) -> DirectHandle_WasmStruct {
        Self::GetProvider(Self::GetHolder_Value(info), Self::GetIsolate_Value(info))
    }
}

impl IndexedDebugProxy_FunctionsProxy_0_e7f0 {
    #[inline]
    pub unsafe fn IndexedGetter(index: u32, info: *const PropertyCallbackInfo_Value) -> Intercepted {
        let isolate = Self::GetIsolate_Value(info);
        let provider = Self::GetProvider_Value(info);
        if index < FunctionsProxy::Count(isolate, provider) {
            let value = FunctionsProxy::Get(isolate, provider, index);
            ReturnValue_Value::Set_Value(
                &mut PropertyCallbackInfo_Value::GetReturnValue(info),
                Utils::ToLocal_DirectHandle_Object(value),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }
}

impl IndexedDebugProxy_GlobalsProxy_1_a672 {
    #[inline]
    pub unsafe fn IndexedGetter(index: u32, info: *const PropertyCallbackInfo_Value) -> Intercepted {
        let isolate = Self::GetIsolate_Value(info);
        let provider = Self::GetProvider_Value(info);
        if index < GlobalsProxy::Count(isolate, provider) {
            let value = GlobalsProxy::Get(isolate, provider, index);
            ReturnValue_Value::Set_Value(
                &mut PropertyCallbackInfo_Value::GetReturnValue(info),
                Utils::ToLocal_DirectHandle_Object(value),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }
}

impl IndexedDebugProxy_LocalsProxy_5_FixedArray {
    #[inline]
    pub unsafe fn IndexedGetter(index: u32, info: *const PropertyCallbackInfo_Value) -> Intercepted {
        let isolate = Self::GetIsolate_Value(info);
        let provider = Self::GetProvider_Value(info);
        if index < LocalsProxy::Count(isolate, provider) {
            let value = LocalsProxy::Get(isolate, provider, index);
            ReturnValue_Value::Set_Value(
                &mut PropertyCallbackInfo_Value::GetReturnValue(info),
                Utils::ToLocal_DirectHandle_Object(value),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }
}

impl IndexedDebugProxy_MemoriesProxy_2_acf6 {
    #[inline]
    pub unsafe fn IndexedGetter(index: u32, info: *const PropertyCallbackInfo_Value) -> Intercepted {
        let isolate = Self::GetIsolate_Value(info);
        let provider = Self::GetProvider_Value(info);
        if index < MemoriesProxy::Count(isolate, provider) {
            let value = MemoriesProxy::Get(isolate, provider, index);
            ReturnValue_Value::Set_Value(
                &mut PropertyCallbackInfo_Value::GetReturnValue(info),
                Utils::ToLocal_DirectHandle_Object(value),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }
}

impl IndexedDebugProxy_StackProxy_6_FixedArray {
    #[inline]
    pub unsafe fn IndexedGetter(index: u32, info: *const PropertyCallbackInfo_Value) -> Intercepted {
        let isolate = Self::GetIsolate_Value(info);
        let provider = Self::GetProvider_Value(info);
        if index < StackProxy::Count(isolate, provider) {
            let value = StackProxy::Get(isolate, provider, index);
            ReturnValue_Value::Set_Value(
                &mut PropertyCallbackInfo_Value::GetReturnValue(info),
                Utils::ToLocal_DirectHandle_Object(value),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }
}

impl IndexedDebugProxy_TablesProxy_3_WasmInstanceObject {
    #[inline]
    pub unsafe fn IndexedGetter(index: u32, info: *const PropertyCallbackInfo_Value) -> Intercepted {
        let isolate = Self::GetIsolate_Value(info);
        let provider = Self::GetProvider_Value(info);
        if index < TablesProxy::Count(isolate, provider) {
            let value = TablesProxy::Get(isolate, provider, index);
            ReturnValue_Value::Set_Value(
                &mut PropertyCallbackInfo_Value::GetReturnValue(info),
                Utils::ToLocal_DirectHandle_Object(value),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }
}

impl IndexedDebugProxy_ArrayProxy_9_WasmArray {
    #[inline]
    pub unsafe fn IndexedGetter(index: u32, info: *const PropertyCallbackInfo_Value) -> Intercepted {
        let isolate = Self::GetIsolate_Value(info);
        let provider = Self::GetProvider_Value(info);
        if index < ArrayProxy::Count(isolate, provider) {
            let value = ArrayProxy::Get(isolate, provider, index);
            ReturnValue_Value::Set_Value(
                &mut PropertyCallbackInfo_Value::GetReturnValue(info),
                Utils::ToLocal_DirectHandle_Object(value),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }
}

impl IndexedDebugProxy_CustomMapProxy_8_WasmCustomMap {
    #[inline]
    pub unsafe fn IndexedGetter(index: u32, info: *const PropertyCallbackInfo_Value) -> Intercepted {
        let isolate = Self::GetIsolate_Value(info);
        let provider = Self::GetProvider_Value(info);
        if index < StructProxyImpl_CustomMapProxy_8_WasmCustomMap::Count(isolate, provider) {
            let value = StructProxyImpl_CustomMapProxy_8_WasmCustomMap::Get(isolate, provider, index);
            ReturnValue_Value::Set_Value(
                &mut PropertyCallbackInfo_Value::GetReturnValue(info),
                Utils::ToLocal_DirectHandle_Object(value),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }
}

impl IndexedDebugProxy_StructProxy_7_WasmStruct {
    #[inline]
    pub unsafe fn IndexedGetter(index: u32, info: *const PropertyCallbackInfo_Value) -> Intercepted {
        let isolate = Self::GetIsolate_Value(info);
        let provider = Self::GetProvider_Value(info);
        if index < StructProxyImpl_StructProxy_7_WasmStruct::Count(isolate, provider) {
            let value = StructProxyImpl_StructProxy_7_WasmStruct::Get(isolate, provider, index);
            ReturnValue_Value::Set_Value(
                &mut PropertyCallbackInfo_Value::GetReturnValue(info),
                Utils::ToLocal_DirectHandle_Object(value),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }
}

impl IndexedDebugProxy_FunctionsProxy_0_e7f0 {
    #[inline]
    pub unsafe fn IndexedDescriptor(index: u32, info: *const PropertyCallbackInfo_Value) -> Intercepted {
        let isolate = Self::GetIsolate_Value(info);
        let provider = Self::GetProvider_Value(info);
        if index < FunctionsProxy::Count(isolate, provider) {
            let mut descriptor = PropertyDescriptor::new();
            PropertyDescriptor::set_configurable(&raw mut descriptor, false);
            PropertyDescriptor::set_enumerable(&raw mut descriptor, true);
            PropertyDescriptor::set_writable(&raw mut descriptor, false);
            PropertyDescriptor::set_value(
                &raw mut descriptor,
                Cast_JSAny_Object_DirectHandle(
                    FunctionsProxy::Get(isolate, provider, index),
                    SourceLocation::CurrentIfDebug(),
                ),
            );
            ReturnValue_Value::Set_Object(
                &mut PropertyCallbackInfo_Value::GetReturnValue(info),
                Utils::ToLocal_DirectHandle_JSObject(PropertyDescriptor::ToObject(&raw mut descriptor, isolate)),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }
}

impl IndexedDebugProxy_GlobalsProxy_1_a672 {
    #[inline]
    pub unsafe fn IndexedDescriptor(index: u32, info: *const PropertyCallbackInfo_Value) -> Intercepted {
        let isolate = Self::GetIsolate_Value(info);
        let provider = Self::GetProvider_Value(info);
        if index < GlobalsProxy::Count(isolate, provider) {
            let mut descriptor = PropertyDescriptor::new();
            PropertyDescriptor::set_configurable(&raw mut descriptor, false);
            PropertyDescriptor::set_enumerable(&raw mut descriptor, true);
            PropertyDescriptor::set_writable(&raw mut descriptor, false);
            PropertyDescriptor::set_value(
                &raw mut descriptor,
                Cast_JSAny_Object_DirectHandle(
                    GlobalsProxy::Get(isolate, provider, index),
                    SourceLocation::CurrentIfDebug(),
                ),
            );
            ReturnValue_Value::Set_Object(
                &mut PropertyCallbackInfo_Value::GetReturnValue(info),
                Utils::ToLocal_DirectHandle_JSObject(PropertyDescriptor::ToObject(&raw mut descriptor, isolate)),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }
}

impl IndexedDebugProxy_LocalsProxy_5_FixedArray {
    #[inline]
    pub unsafe fn IndexedDescriptor(index: u32, info: *const PropertyCallbackInfo_Value) -> Intercepted {
        let isolate = Self::GetIsolate_Value(info);
        let provider = Self::GetProvider_Value(info);
        if index < LocalsProxy::Count(isolate, provider) {
            let mut descriptor = PropertyDescriptor::new();
            PropertyDescriptor::set_configurable(&raw mut descriptor, false);
            PropertyDescriptor::set_enumerable(&raw mut descriptor, true);
            PropertyDescriptor::set_writable(&raw mut descriptor, false);
            PropertyDescriptor::set_value(
                &raw mut descriptor,
                Cast_JSAny_Object_DirectHandle(
                    LocalsProxy::Get(isolate, provider, index),
                    SourceLocation::CurrentIfDebug(),
                ),
            );
            ReturnValue_Value::Set_Object(
                &mut PropertyCallbackInfo_Value::GetReturnValue(info),
                Utils::ToLocal_DirectHandle_JSObject(PropertyDescriptor::ToObject(&raw mut descriptor, isolate)),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }
}

impl IndexedDebugProxy_MemoriesProxy_2_acf6 {
    #[inline]
    pub unsafe fn IndexedDescriptor(index: u32, info: *const PropertyCallbackInfo_Value) -> Intercepted {
        let isolate = Self::GetIsolate_Value(info);
        let provider = Self::GetProvider_Value(info);
        if index < MemoriesProxy::Count(isolate, provider) {
            let mut descriptor = PropertyDescriptor::new();
            PropertyDescriptor::set_configurable(&raw mut descriptor, false);
            PropertyDescriptor::set_enumerable(&raw mut descriptor, true);
            PropertyDescriptor::set_writable(&raw mut descriptor, false);
            PropertyDescriptor::set_value(
                &raw mut descriptor,
                Cast_JSAny_Object_DirectHandle(
                    MemoriesProxy::Get(isolate, provider, index),
                    SourceLocation::CurrentIfDebug(),
                ),
            );
            ReturnValue_Value::Set_Object(
                &mut PropertyCallbackInfo_Value::GetReturnValue(info),
                Utils::ToLocal_DirectHandle_JSObject(PropertyDescriptor::ToObject(&raw mut descriptor, isolate)),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }
}

impl IndexedDebugProxy_StackProxy_6_FixedArray {
    #[inline]
    pub unsafe fn IndexedDescriptor(index: u32, info: *const PropertyCallbackInfo_Value) -> Intercepted {
        let isolate = Self::GetIsolate_Value(info);
        let provider = Self::GetProvider_Value(info);
        if index < StackProxy::Count(isolate, provider) {
            let mut descriptor = PropertyDescriptor::new();
            PropertyDescriptor::set_configurable(&raw mut descriptor, false);
            PropertyDescriptor::set_enumerable(&raw mut descriptor, true);
            PropertyDescriptor::set_writable(&raw mut descriptor, false);
            PropertyDescriptor::set_value(
                &raw mut descriptor,
                Cast_JSAny_Object_DirectHandle(
                    StackProxy::Get(isolate, provider, index),
                    SourceLocation::CurrentIfDebug(),
                ),
            );
            ReturnValue_Value::Set_Object(
                &mut PropertyCallbackInfo_Value::GetReturnValue(info),
                Utils::ToLocal_DirectHandle_JSObject(PropertyDescriptor::ToObject(&raw mut descriptor, isolate)),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }
}

impl IndexedDebugProxy_TablesProxy_3_WasmInstanceObject {
    #[inline]
    pub unsafe fn IndexedDescriptor(index: u32, info: *const PropertyCallbackInfo_Value) -> Intercepted {
        let isolate = Self::GetIsolate_Value(info);
        let provider = Self::GetProvider_Value(info);
        if index < TablesProxy::Count(isolate, provider) {
            let mut descriptor = PropertyDescriptor::new();
            PropertyDescriptor::set_configurable(&raw mut descriptor, false);
            PropertyDescriptor::set_enumerable(&raw mut descriptor, true);
            PropertyDescriptor::set_writable(&raw mut descriptor, false);
            PropertyDescriptor::set_value(
                &raw mut descriptor,
                Cast_JSAny_Object_DirectHandle(
                    TablesProxy::Get(isolate, provider, index),
                    SourceLocation::CurrentIfDebug(),
                ),
            );
            ReturnValue_Value::Set_Object(
                &mut PropertyCallbackInfo_Value::GetReturnValue(info),
                Utils::ToLocal_DirectHandle_JSObject(PropertyDescriptor::ToObject(&raw mut descriptor, isolate)),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }
}

impl IndexedDebugProxy_ArrayProxy_9_WasmArray {
    #[inline]
    pub unsafe fn IndexedDescriptor(index: u32, info: *const PropertyCallbackInfo_Value) -> Intercepted {
        let isolate = Self::GetIsolate_Value(info);
        let provider = Self::GetProvider_Value(info);
        if index < ArrayProxy::Count(isolate, provider) {
            let mut descriptor = PropertyDescriptor::new();
            PropertyDescriptor::set_configurable(&raw mut descriptor, false);
            PropertyDescriptor::set_enumerable(&raw mut descriptor, true);
            PropertyDescriptor::set_writable(&raw mut descriptor, false);
            PropertyDescriptor::set_value(
                &raw mut descriptor,
                Cast_JSAny_Object_DirectHandle(
                    ArrayProxy::Get(isolate, provider, index),
                    SourceLocation::CurrentIfDebug(),
                ),
            );
            ReturnValue_Value::Set_Object(
                &mut PropertyCallbackInfo_Value::GetReturnValue(info),
                Utils::ToLocal_DirectHandle_JSObject(PropertyDescriptor::ToObject(&raw mut descriptor, isolate)),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }
}

impl IndexedDebugProxy_CustomMapProxy_8_WasmCustomMap {
    #[inline]
    pub unsafe fn IndexedDescriptor(index: u32, info: *const PropertyCallbackInfo_Value) -> Intercepted {
        let isolate = Self::GetIsolate_Value(info);
        let provider = Self::GetProvider_Value(info);
        if index < StructProxyImpl_CustomMapProxy_8_WasmCustomMap::Count(isolate, provider) {
            let mut descriptor = PropertyDescriptor::new();
            PropertyDescriptor::set_configurable(&raw mut descriptor, false);
            PropertyDescriptor::set_enumerable(&raw mut descriptor, true);
            PropertyDescriptor::set_writable(&raw mut descriptor, false);
            PropertyDescriptor::set_value(
                &raw mut descriptor,
                Cast_JSAny_Object_DirectHandle(
                    StructProxyImpl_CustomMapProxy_8_WasmCustomMap::Get(isolate, provider, index),
                    SourceLocation::CurrentIfDebug(),
                ),
            );
            ReturnValue_Value::Set_Object(
                &mut PropertyCallbackInfo_Value::GetReturnValue(info),
                Utils::ToLocal_DirectHandle_JSObject(PropertyDescriptor::ToObject(&raw mut descriptor, isolate)),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }
}

impl IndexedDebugProxy_StructProxy_7_WasmStruct {
    #[inline]
    pub unsafe fn IndexedDescriptor(index: u32, info: *const PropertyCallbackInfo_Value) -> Intercepted {
        let isolate = Self::GetIsolate_Value(info);
        let provider = Self::GetProvider_Value(info);
        if index < StructProxyImpl_StructProxy_7_WasmStruct::Count(isolate, provider) {
            let mut descriptor = PropertyDescriptor::new();
            PropertyDescriptor::set_configurable(&raw mut descriptor, false);
            PropertyDescriptor::set_enumerable(&raw mut descriptor, true);
            PropertyDescriptor::set_writable(&raw mut descriptor, false);
            PropertyDescriptor::set_value(
                &raw mut descriptor,
                Cast_JSAny_Object_DirectHandle(
                    StructProxyImpl_StructProxy_7_WasmStruct::Get(isolate, provider, index),
                    SourceLocation::CurrentIfDebug(),
                ),
            );
            ReturnValue_Value::Set_Object(
                &mut PropertyCallbackInfo_Value::GetReturnValue(info),
                Utils::ToLocal_DirectHandle_JSObject(PropertyDescriptor::ToObject(&raw mut descriptor, isolate)),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }
}

impl IndexedDebugProxy_FunctionsProxy_0_e7f0 {
    #[inline]
    pub unsafe fn IndexedQuery(index: u32, info: *const PropertyCallbackInfo_Integer) -> Intercepted {
        if index < FunctionsProxy::Count(Self::GetIsolate_Integer(info), Self::GetProvider_Integer(info)) {
            ReturnValue_Integer::Set_Integer(
                &mut PropertyCallbackInfo_Integer::GetReturnValue(info),
                Integer::New(PropertyCallbackInfo_Integer::GetIsolate(info), DontDelete as i32 | ReadOnly as i32),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }
}

impl IndexedDebugProxy_GlobalsProxy_1_a672 {
    #[inline]
    pub unsafe fn IndexedQuery(index: u32, info: *const PropertyCallbackInfo_Integer) -> Intercepted {
        if index < GlobalsProxy::Count(Self::GetIsolate_Integer(info), Self::GetProvider_Integer(info)) {
            ReturnValue_Integer::Set_Integer(
                &mut PropertyCallbackInfo_Integer::GetReturnValue(info),
                Integer::New(PropertyCallbackInfo_Integer::GetIsolate(info), DontDelete as i32 | ReadOnly as i32),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }
}

impl IndexedDebugProxy_LocalsProxy_5_FixedArray {
    #[inline]
    pub unsafe fn IndexedQuery(index: u32, info: *const PropertyCallbackInfo_Integer) -> Intercepted {
        if index < LocalsProxy::Count(Self::GetIsolate_Integer(info), Self::GetProvider_Integer(info)) {
            ReturnValue_Integer::Set_Integer(
                &mut PropertyCallbackInfo_Integer::GetReturnValue(info),
                Integer::New(PropertyCallbackInfo_Integer::GetIsolate(info), DontDelete as i32 | ReadOnly as i32),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }
}

impl IndexedDebugProxy_MemoriesProxy_2_acf6 {
    #[inline]
    pub unsafe fn IndexedQuery(index: u32, info: *const PropertyCallbackInfo_Integer) -> Intercepted {
        if index < MemoriesProxy::Count(Self::GetIsolate_Integer(info), Self::GetProvider_Integer(info)) {
            ReturnValue_Integer::Set_Integer(
                &mut PropertyCallbackInfo_Integer::GetReturnValue(info),
                Integer::New(PropertyCallbackInfo_Integer::GetIsolate(info), DontDelete as i32 | ReadOnly as i32),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }
}

impl IndexedDebugProxy_StackProxy_6_FixedArray {
    #[inline]
    pub unsafe fn IndexedQuery(index: u32, info: *const PropertyCallbackInfo_Integer) -> Intercepted {
        if index < StackProxy::Count(Self::GetIsolate_Integer(info), Self::GetProvider_Integer(info)) {
            ReturnValue_Integer::Set_Integer(
                &mut PropertyCallbackInfo_Integer::GetReturnValue(info),
                Integer::New(PropertyCallbackInfo_Integer::GetIsolate(info), DontDelete as i32 | ReadOnly as i32),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }
}

impl IndexedDebugProxy_TablesProxy_3_WasmInstanceObject {
    #[inline]
    pub unsafe fn IndexedQuery(index: u32, info: *const PropertyCallbackInfo_Integer) -> Intercepted {
        if index < TablesProxy::Count(Self::GetIsolate_Integer(info), Self::GetProvider_Integer(info)) {
            ReturnValue_Integer::Set_Integer(
                &mut PropertyCallbackInfo_Integer::GetReturnValue(info),
                Integer::New(PropertyCallbackInfo_Integer::GetIsolate(info), DontDelete as i32 | ReadOnly as i32),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }
}

impl IndexedDebugProxy_ArrayProxy_9_WasmArray {
    #[inline]
    pub unsafe fn IndexedQuery(index: u32, info: *const PropertyCallbackInfo_Integer) -> Intercepted {
        if index < ArrayProxy::Count(Self::GetIsolate_Integer(info), Self::GetProvider_Integer(info)) {
            ReturnValue_Integer::Set_Integer(
                &mut PropertyCallbackInfo_Integer::GetReturnValue(info),
                Integer::New(PropertyCallbackInfo_Integer::GetIsolate(info), DontDelete as i32 | ReadOnly as i32),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }
}

impl IndexedDebugProxy_CustomMapProxy_8_WasmCustomMap {
    #[inline]
    pub unsafe fn IndexedQuery(index: u32, info: *const PropertyCallbackInfo_Integer) -> Intercepted {
        if index
            < StructProxyImpl_CustomMapProxy_8_WasmCustomMap::Count(
                Self::GetIsolate_Integer(info),
                Self::GetProvider_Integer(info),
            )
        {
            ReturnValue_Integer::Set_Integer(
                &mut PropertyCallbackInfo_Integer::GetReturnValue(info),
                Integer::New(PropertyCallbackInfo_Integer::GetIsolate(info), DontDelete as i32 | ReadOnly as i32),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }
}

impl IndexedDebugProxy_StructProxy_7_WasmStruct {
    #[inline]
    pub unsafe fn IndexedQuery(index: u32, info: *const PropertyCallbackInfo_Integer) -> Intercepted {
        if index
            < StructProxyImpl_StructProxy_7_WasmStruct::Count(
                Self::GetIsolate_Integer(info),
                Self::GetProvider_Integer(info),
            )
        {
            ReturnValue_Integer::Set_Integer(
                &mut PropertyCallbackInfo_Integer::GetReturnValue(info),
                Integer::New(PropertyCallbackInfo_Integer::GetIsolate(info), DontDelete as i32 | ReadOnly as i32),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }
}

impl IndexedDebugProxy_StackProxy_6_FixedArray {
    #[inline]
    pub unsafe fn IndexedEnumerator(info: *const PropertyCallbackInfo_Array) {
        let isolate = Self::GetIsolate_Array(info);
        let count = StackProxy::Count(isolate, Self::GetProvider_Array(info));
        let indices = FactoryBase_Factory::NewFixedArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            count,
            allocation_type::kYoung,
            AllocationHint::new(),
        );
        for index in 0..count {
            TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
                indices.op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                index,
                Smi::FromInt(index as i32),
            );
        }
        ReturnValue_Array::Set_Array(
            &mut PropertyCallbackInfo_Array::GetReturnValue(info),
            Utils::ToLocal_Handle_JSArray(Factory::NewJSArrayWithElements(
                Isolate::factory(isolate),
                DirectHandle_FixedArrayBase::new_FixedArray(indices),
                PACKED_SMI_ELEMENTS,
                allocation_type::kYoung,
            )),
        );
    }
}

impl IndexedDebugProxy_ArrayProxy_9_WasmArray {
    #[inline]
    pub unsafe fn IndexedEnumerator(info: *const PropertyCallbackInfo_Array) {
        let isolate = Self::GetIsolate_Array(info);
        let count = ArrayProxy::Count(isolate, Self::GetProvider_Array(info));
        let indices = FactoryBase_Factory::NewFixedArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            count,
            allocation_type::kYoung,
            AllocationHint::new(),
        );
        for index in 0..count {
            TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
                indices.op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                index,
                Smi::FromInt(index as i32),
            );
        }
        ReturnValue_Array::Set_Array(
            &mut PropertyCallbackInfo_Array::GetReturnValue(info),
            Utils::ToLocal_Handle_JSArray(Factory::NewJSArrayWithElements(
                Isolate::factory(isolate),
                DirectHandle_FixedArrayBase::new_FixedArray(indices),
                PACKED_SMI_ELEMENTS,
                allocation_type::kYoung,
            )),
        );
    }
}

// Extends |IndexedDebugProxy| with named access, where the names are computed
// on-demand, and all names are assumed to start with a dollar char ($). This
// is important in order to scale to Wasm modules with hundreds of thousands
// of functions in them.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamedDebugProxy_FunctionsProxy_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamedDebugProxy_GlobalsProxy_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamedDebugProxy_LocalsProxy_5_FixedArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamedDebugProxy_MemoriesProxy_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamedDebugProxy_TablesProxy_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamedDebugProxy_CustomMapProxy_8_WasmCustomMap {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamedDebugProxy_StructProxy_7_WasmStruct {
    pub _empty: u8,
}

impl NamedDebugProxy_FunctionsProxy_0 {
    #[inline]
    pub unsafe fn CreateTemplate(isolate: *mut crate::include::v8_isolate::Isolate) -> Local_FunctionTemplate {
        let templ = IndexedDebugProxy_FunctionsProxy_0_e7f0::CreateTemplate(isolate);
        ObjectTemplate::SetHandler(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(
                &raw const templ,
            ))),
            &NamedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandler(
                Some(Self::NamedGetter_plain),
                None,
                Some(Self::NamedQuery_plain),
                None,
                Some(Self::NamedEnumerator),
                None,
                Some(Self::NamedDescriptor_plain),
                Local_Data::new(),
                property_handler_flags::kHasNoSideEffect,
            ),
        );
        templ
    }
}

impl NamedDebugProxy_GlobalsProxy_1 {
    #[inline]
    pub unsafe fn CreateTemplate(isolate: *mut crate::include::v8_isolate::Isolate) -> Local_FunctionTemplate {
        let templ = IndexedDebugProxy_GlobalsProxy_1_a672::CreateTemplate(isolate);
        ObjectTemplate::SetHandler(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(
                &raw const templ,
            ))),
            &NamedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandler(
                Some(Self::NamedGetter_plain),
                None,
                Some(Self::NamedQuery_plain),
                None,
                Some(Self::NamedEnumerator),
                None,
                Some(Self::NamedDescriptor_plain),
                Local_Data::new(),
                property_handler_flags::kHasNoSideEffect,
            ),
        );
        templ
    }
}

impl NamedDebugProxy_LocalsProxy_5_FixedArray {
    #[inline]
    pub unsafe fn CreateTemplate(isolate: *mut crate::include::v8_isolate::Isolate) -> Local_FunctionTemplate {
        let templ = IndexedDebugProxy_LocalsProxy_5_FixedArray::CreateTemplate(isolate);
        ObjectTemplate::SetHandler(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(
                &raw const templ,
            ))),
            &NamedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandler(
                Some(Self::NamedGetter_plain),
                None,
                Some(Self::NamedQuery_plain),
                None,
                Some(Self::NamedEnumerator),
                None,
                Some(Self::NamedDescriptor_plain),
                Local_Data::new(),
                property_handler_flags::kHasNoSideEffect,
            ),
        );
        templ
    }
}

impl NamedDebugProxy_MemoriesProxy_2 {
    #[inline]
    pub unsafe fn CreateTemplate(isolate: *mut crate::include::v8_isolate::Isolate) -> Local_FunctionTemplate {
        let templ = IndexedDebugProxy_MemoriesProxy_2_acf6::CreateTemplate(isolate);
        ObjectTemplate::SetHandler(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(
                &raw const templ,
            ))),
            &NamedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandler(
                Some(Self::NamedGetter_plain),
                None,
                Some(Self::NamedQuery_plain),
                None,
                Some(Self::NamedEnumerator),
                None,
                Some(Self::NamedDescriptor_plain),
                Local_Data::new(),
                property_handler_flags::kHasNoSideEffect,
            ),
        );
        templ
    }
}

impl NamedDebugProxy_TablesProxy_3 {
    #[inline]
    pub unsafe fn CreateTemplate(isolate: *mut crate::include::v8_isolate::Isolate) -> Local_FunctionTemplate {
        let templ = IndexedDebugProxy_TablesProxy_3_WasmInstanceObject::CreateTemplate(isolate);
        ObjectTemplate::SetHandler(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(
                &raw const templ,
            ))),
            &NamedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandler(
                Some(Self::NamedGetter_plain),
                None,
                Some(Self::NamedQuery_plain),
                None,
                Some(Self::NamedEnumerator),
                None,
                Some(Self::NamedDescriptor_plain),
                Local_Data::new(),
                property_handler_flags::kHasNoSideEffect,
            ),
        );
        templ
    }
}

impl NamedDebugProxy_CustomMapProxy_8_WasmCustomMap {
    #[inline]
    pub unsafe fn CreateTemplate(isolate: *mut crate::include::v8_isolate::Isolate) -> Local_FunctionTemplate {
        let templ = IndexedDebugProxy_CustomMapProxy_8_WasmCustomMap::CreateTemplate(isolate);
        ObjectTemplate::SetHandler(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(
                &raw const templ,
            ))),
            &NamedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandler(
                Some(Self::NamedGetter_plain),
                None,
                Some(Self::NamedQuery_plain),
                None,
                Some(Self::NamedEnumerator),
                None,
                Some(Self::NamedDescriptor_plain),
                Local_Data::new(),
                property_handler_flags::kHasNoSideEffect,
            ),
        );
        templ
    }
}

impl NamedDebugProxy_StructProxy_7_WasmStruct {
    #[inline]
    pub unsafe fn CreateTemplate(isolate: *mut crate::include::v8_isolate::Isolate) -> Local_FunctionTemplate {
        let templ = IndexedDebugProxy_StructProxy_7_WasmStruct::CreateTemplate(isolate);
        ObjectTemplate::SetHandler(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(
                &raw const templ,
            ))),
            &NamedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandler(
                Some(Self::NamedGetter_plain),
                None,
                Some(Self::NamedQuery_plain),
                None,
                Some(Self::NamedEnumerator),
                None,
                Some(Self::NamedDescriptor_plain),
                Local_Data::new(),
                property_handler_flags::kHasNoSideEffect,
            ),
        );
        templ
    }
}

impl NamedDebugProxy_FunctionsProxy_0 {
    #[inline]
    pub unsafe fn IndexedEnumerator(info: *const PropertyCallbackInfo_Array) {
        ReturnValue_Array::Set_Array(
            &mut PropertyCallbackInfo_Array::GetReturnValue(info),
            Array::New(PropertyCallbackInfo_Array::GetIsolate(info), 0),
        );
    }
}

impl NamedDebugProxy_GlobalsProxy_1 {
    #[inline]
    pub unsafe fn IndexedEnumerator(info: *const PropertyCallbackInfo_Array) {
        ReturnValue_Array::Set_Array(
            &mut PropertyCallbackInfo_Array::GetReturnValue(info),
            Array::New(PropertyCallbackInfo_Array::GetIsolate(info), 0),
        );
    }
}

impl NamedDebugProxy_LocalsProxy_5_FixedArray {
    #[inline]
    pub unsafe fn IndexedEnumerator(info: *const PropertyCallbackInfo_Array) {
        ReturnValue_Array::Set_Array(
            &mut PropertyCallbackInfo_Array::GetReturnValue(info),
            Array::New(PropertyCallbackInfo_Array::GetIsolate(info), 0),
        );
    }
}

impl NamedDebugProxy_MemoriesProxy_2 {
    #[inline]
    pub unsafe fn IndexedEnumerator(info: *const PropertyCallbackInfo_Array) {
        ReturnValue_Array::Set_Array(
            &mut PropertyCallbackInfo_Array::GetReturnValue(info),
            Array::New(PropertyCallbackInfo_Array::GetIsolate(info), 0),
        );
    }
}

impl NamedDebugProxy_TablesProxy_3 {
    #[inline]
    pub unsafe fn IndexedEnumerator(info: *const PropertyCallbackInfo_Array) {
        ReturnValue_Array::Set_Array(
            &mut PropertyCallbackInfo_Array::GetReturnValue(info),
            Array::New(PropertyCallbackInfo_Array::GetIsolate(info), 0),
        );
    }
}

impl NamedDebugProxy_CustomMapProxy_8_WasmCustomMap {
    #[inline]
    pub unsafe fn IndexedEnumerator(info: *const PropertyCallbackInfo_Array) {
        ReturnValue_Array::Set_Array(
            &mut PropertyCallbackInfo_Array::GetReturnValue(info),
            Array::New(PropertyCallbackInfo_Array::GetIsolate(info), 0),
        );
    }
}

impl NamedDebugProxy_StructProxy_7_WasmStruct {
    #[inline]
    pub unsafe fn IndexedEnumerator(info: *const PropertyCallbackInfo_Array) {
        ReturnValue_Array::Set_Array(
            &mut PropertyCallbackInfo_Array::GetReturnValue(info),
            Array::New(PropertyCallbackInfo_Array::GetIsolate(info), 0),
        );
    }
}

impl NamedDebugProxy_FunctionsProxy_0 {
    #[inline]
    pub unsafe fn GetNameTable(holder: DirectHandle_JSObject, isolate: *mut Isolate) -> DirectHandle_NameDictionary {
        let symbol = DirectHandle_Symbol::new_Symbol(FactoryBase_Factory::wasm_debug_proxy_names_symbol(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
        let table_or_undefined = DirectHandle_Object::new_Object(
            JSReceiver::GetProperty_DirectHandle_Name(
                isolate,
                DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(holder),
                DirectHandle_Name::new_Symbol_DirectHandle_Symbol(symbol),
            )
            .ToHandleChecked(),
        );
        if !IsUndefined(table_or_undefined.op_deref()) {
            return Cast_NameDictionary_2fca(table_or_undefined, SourceLocation::CurrentIfDebug());
        }
        let provider = IndexedDebugProxy_FunctionsProxy_0_e7f0::GetProvider(holder, isolate);
        let count = FunctionsProxy::Count(isolate, provider);
        let mut table =
            NameDictionary::New_Isolate(isolate, count as i32, allocation_type::kYoung, USE_DEFAULT_MINIMUM_CAPACITY);
        for index in 0..count {
            let _scope = rt::scoped(HandleScope::new(isolate));
            let key = FunctionsProxy::GetName(isolate, provider, index);
            if HashTable_NameDictionary_bcd9::FindEntry_Isolate(
                &raw mut (*table.op_arrow().op_arrow()).base.base.base,
                isolate,
                DirectHandle_Name::new_String__DirectHandle_String_(key),
            )
            .is_found()
            {
                continue;
            }
            let value = DirectHandle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(index as i32), isolate);
            table = BaseNameDictionary_NameDictionary_b017::Add_Handle(
                isolate,
                table,
                DirectHandle_Name::new_String__DirectHandle_String_(key),
                DirectHandle_Object::new_Smi_DirectHandle_Smi(value),
                PropertyDetails::Empty(property_cell_type::kNoCell),
                std::ptr::null_mut::<InternalIndex>(),
            )
            .ToHandleChecked();
        }
        Object::SetProperty_Isolate_ptr(
            isolate,
            DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(holder),
            DirectHandle_Name::new_Symbol_DirectHandle_Symbol(symbol),
            DirectHandle_Object::new_NameDictionary(table),
            store_origin::kMaybeKeyed,
            Nothing_ShouldThrow(),
        )
        .Check();
        DirectHandle_NameDictionary::new_NameDictionary(table)
    }
}

impl NamedDebugProxy_GlobalsProxy_1 {
    #[inline]
    pub unsafe fn GetNameTable(holder: DirectHandle_JSObject, isolate: *mut Isolate) -> DirectHandle_NameDictionary {
        let symbol = DirectHandle_Symbol::new_Symbol(FactoryBase_Factory::wasm_debug_proxy_names_symbol(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
        let table_or_undefined = DirectHandle_Object::new_Object(
            JSReceiver::GetProperty_DirectHandle_Name(
                isolate,
                DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(holder),
                DirectHandle_Name::new_Symbol_DirectHandle_Symbol(symbol),
            )
            .ToHandleChecked(),
        );
        if !IsUndefined(table_or_undefined.op_deref()) {
            return Cast_NameDictionary_2fca(table_or_undefined, SourceLocation::CurrentIfDebug());
        }
        let provider = IndexedDebugProxy_GlobalsProxy_1_a672::GetProvider(holder, isolate);
        let count = GlobalsProxy::Count(isolate, provider);
        let mut table =
            NameDictionary::New_Isolate(isolate, count as i32, allocation_type::kYoung, USE_DEFAULT_MINIMUM_CAPACITY);
        for index in 0..count {
            let _scope = rt::scoped(HandleScope::new(isolate));
            let key = GlobalsProxy::GetName(isolate, provider, index);
            if HashTable_NameDictionary_bcd9::FindEntry_Isolate(
                &raw mut (*table.op_arrow().op_arrow()).base.base.base,
                isolate,
                DirectHandle_Name::new_String__DirectHandle_String_(key),
            )
            .is_found()
            {
                continue;
            }
            let value = DirectHandle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(index as i32), isolate);
            table = BaseNameDictionary_NameDictionary_b017::Add_Handle(
                isolate,
                table,
                DirectHandle_Name::new_String__DirectHandle_String_(key),
                DirectHandle_Object::new_Smi_DirectHandle_Smi(value),
                PropertyDetails::Empty(property_cell_type::kNoCell),
                std::ptr::null_mut::<InternalIndex>(),
            )
            .ToHandleChecked();
        }
        Object::SetProperty_Isolate_ptr(
            isolate,
            DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(holder),
            DirectHandle_Name::new_Symbol_DirectHandle_Symbol(symbol),
            DirectHandle_Object::new_NameDictionary(table),
            store_origin::kMaybeKeyed,
            Nothing_ShouldThrow(),
        )
        .Check();
        DirectHandle_NameDictionary::new_NameDictionary(table)
    }
}

impl NamedDebugProxy_LocalsProxy_5_FixedArray {
    #[inline]
    pub unsafe fn GetNameTable(holder: DirectHandle_JSObject, isolate: *mut Isolate) -> DirectHandle_NameDictionary {
        let symbol = DirectHandle_Symbol::new_Symbol(FactoryBase_Factory::wasm_debug_proxy_names_symbol(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
        let table_or_undefined = DirectHandle_Object::new_Object(
            JSReceiver::GetProperty_DirectHandle_Name(
                isolate,
                DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(holder),
                DirectHandle_Name::new_Symbol_DirectHandle_Symbol(symbol),
            )
            .ToHandleChecked(),
        );
        if !IsUndefined(table_or_undefined.op_deref()) {
            return Cast_NameDictionary_2fca(table_or_undefined, SourceLocation::CurrentIfDebug());
        }
        let provider = IndexedDebugProxy_LocalsProxy_5_FixedArray::GetProvider(holder, isolate);
        let count = LocalsProxy::Count(isolate, provider);
        let mut table =
            NameDictionary::New_Isolate(isolate, count as i32, allocation_type::kYoung, USE_DEFAULT_MINIMUM_CAPACITY);
        for index in 0..count {
            let _scope = rt::scoped(HandleScope::new(isolate));
            let key = LocalsProxy::GetName(isolate, provider, index);
            if HashTable_NameDictionary_bcd9::FindEntry_Isolate(
                &raw mut (*table.op_arrow().op_arrow()).base.base.base,
                isolate,
                DirectHandle_Name::new_String__DirectHandle_String_(key),
            )
            .is_found()
            {
                continue;
            }
            let value = DirectHandle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(index as i32), isolate);
            table = BaseNameDictionary_NameDictionary_b017::Add_Handle(
                isolate,
                table,
                DirectHandle_Name::new_String__DirectHandle_String_(key),
                DirectHandle_Object::new_Smi_DirectHandle_Smi(value),
                PropertyDetails::Empty(property_cell_type::kNoCell),
                std::ptr::null_mut::<InternalIndex>(),
            )
            .ToHandleChecked();
        }
        Object::SetProperty_Isolate_ptr(
            isolate,
            DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(holder),
            DirectHandle_Name::new_Symbol_DirectHandle_Symbol(symbol),
            DirectHandle_Object::new_NameDictionary(table),
            store_origin::kMaybeKeyed,
            Nothing_ShouldThrow(),
        )
        .Check();
        DirectHandle_NameDictionary::new_NameDictionary(table)
    }
}

impl NamedDebugProxy_MemoriesProxy_2 {
    #[inline]
    pub unsafe fn GetNameTable(holder: DirectHandle_JSObject, isolate: *mut Isolate) -> DirectHandle_NameDictionary {
        let symbol = DirectHandle_Symbol::new_Symbol(FactoryBase_Factory::wasm_debug_proxy_names_symbol(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
        let table_or_undefined = DirectHandle_Object::new_Object(
            JSReceiver::GetProperty_DirectHandle_Name(
                isolate,
                DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(holder),
                DirectHandle_Name::new_Symbol_DirectHandle_Symbol(symbol),
            )
            .ToHandleChecked(),
        );
        if !IsUndefined(table_or_undefined.op_deref()) {
            return Cast_NameDictionary_2fca(table_or_undefined, SourceLocation::CurrentIfDebug());
        }
        let provider = IndexedDebugProxy_MemoriesProxy_2_acf6::GetProvider(holder, isolate);
        let count = MemoriesProxy::Count(isolate, provider);
        let mut table =
            NameDictionary::New_Isolate(isolate, count as i32, allocation_type::kYoung, USE_DEFAULT_MINIMUM_CAPACITY);
        for index in 0..count {
            let _scope = rt::scoped(HandleScope::new(isolate));
            let key = MemoriesProxy::GetName(isolate, provider, index);
            if HashTable_NameDictionary_bcd9::FindEntry_Isolate(
                &raw mut (*table.op_arrow().op_arrow()).base.base.base,
                isolate,
                DirectHandle_Name::new_String__DirectHandle_String_(key),
            )
            .is_found()
            {
                continue;
            }
            let value = DirectHandle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(index as i32), isolate);
            table = BaseNameDictionary_NameDictionary_b017::Add_Handle(
                isolate,
                table,
                DirectHandle_Name::new_String__DirectHandle_String_(key),
                DirectHandle_Object::new_Smi_DirectHandle_Smi(value),
                PropertyDetails::Empty(property_cell_type::kNoCell),
                std::ptr::null_mut::<InternalIndex>(),
            )
            .ToHandleChecked();
        }
        Object::SetProperty_Isolate_ptr(
            isolate,
            DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(holder),
            DirectHandle_Name::new_Symbol_DirectHandle_Symbol(symbol),
            DirectHandle_Object::new_NameDictionary(table),
            store_origin::kMaybeKeyed,
            Nothing_ShouldThrow(),
        )
        .Check();
        DirectHandle_NameDictionary::new_NameDictionary(table)
    }
}

impl NamedDebugProxy_TablesProxy_3 {
    #[inline]
    pub unsafe fn GetNameTable(holder: DirectHandle_JSObject, isolate: *mut Isolate) -> DirectHandle_NameDictionary {
        let symbol = DirectHandle_Symbol::new_Symbol(FactoryBase_Factory::wasm_debug_proxy_names_symbol(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
        let table_or_undefined = DirectHandle_Object::new_Object(
            JSReceiver::GetProperty_DirectHandle_Name(
                isolate,
                DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(holder),
                DirectHandle_Name::new_Symbol_DirectHandle_Symbol(symbol),
            )
            .ToHandleChecked(),
        );
        if !IsUndefined(table_or_undefined.op_deref()) {
            return Cast_NameDictionary_2fca(table_or_undefined, SourceLocation::CurrentIfDebug());
        }
        let provider = IndexedDebugProxy_TablesProxy_3_WasmInstanceObject::GetProvider(holder, isolate);
        let count = TablesProxy::Count(isolate, provider);
        let mut table =
            NameDictionary::New_Isolate(isolate, count as i32, allocation_type::kYoung, USE_DEFAULT_MINIMUM_CAPACITY);
        for index in 0..count {
            let _scope = rt::scoped(HandleScope::new(isolate));
            let key = TablesProxy::GetName(isolate, provider, index);
            if HashTable_NameDictionary_bcd9::FindEntry_Isolate(
                &raw mut (*table.op_arrow().op_arrow()).base.base.base,
                isolate,
                DirectHandle_Name::new_String__DirectHandle_String_(key),
            )
            .is_found()
            {
                continue;
            }
            let value = DirectHandle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(index as i32), isolate);
            table = BaseNameDictionary_NameDictionary_b017::Add_Handle(
                isolate,
                table,
                DirectHandle_Name::new_String__DirectHandle_String_(key),
                DirectHandle_Object::new_Smi_DirectHandle_Smi(value),
                PropertyDetails::Empty(property_cell_type::kNoCell),
                std::ptr::null_mut::<InternalIndex>(),
            )
            .ToHandleChecked();
        }
        Object::SetProperty_Isolate_ptr(
            isolate,
            DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(holder),
            DirectHandle_Name::new_Symbol_DirectHandle_Symbol(symbol),
            DirectHandle_Object::new_NameDictionary(table),
            store_origin::kMaybeKeyed,
            Nothing_ShouldThrow(),
        )
        .Check();
        DirectHandle_NameDictionary::new_NameDictionary(table)
    }
}

impl NamedDebugProxy_CustomMapProxy_8_WasmCustomMap {
    #[inline]
    pub unsafe fn GetNameTable(holder: DirectHandle_JSObject, isolate: *mut Isolate) -> DirectHandle_NameDictionary {
        let symbol = DirectHandle_Symbol::new_Symbol(FactoryBase_Factory::wasm_debug_proxy_names_symbol(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
        let table_or_undefined = DirectHandle_Object::new_Object(
            JSReceiver::GetProperty_DirectHandle_Name(
                isolate,
                DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(holder),
                DirectHandle_Name::new_Symbol_DirectHandle_Symbol(symbol),
            )
            .ToHandleChecked(),
        );
        if !IsUndefined(table_or_undefined.op_deref()) {
            return Cast_NameDictionary_2fca(table_or_undefined, SourceLocation::CurrentIfDebug());
        }
        let provider = IndexedDebugProxy_CustomMapProxy_8_WasmCustomMap::GetProvider(holder, isolate);
        let count = StructProxyImpl_CustomMapProxy_8_WasmCustomMap::Count(isolate, provider);
        let mut table =
            NameDictionary::New_Isolate(isolate, count as i32, allocation_type::kYoung, USE_DEFAULT_MINIMUM_CAPACITY);
        for index in 0..count {
            let _scope = rt::scoped(HandleScope::new(isolate));
            let key = StructProxyImpl_CustomMapProxy_8_WasmCustomMap::GetName(isolate, provider, index);
            if HashTable_NameDictionary_bcd9::FindEntry_Isolate(
                &raw mut (*table.op_arrow().op_arrow()).base.base.base,
                isolate,
                DirectHandle_Name::new_String__DirectHandle_String_(key),
            )
            .is_found()
            {
                continue;
            }
            let value = DirectHandle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(index as i32), isolate);
            table = BaseNameDictionary_NameDictionary_b017::Add_Handle(
                isolate,
                table,
                DirectHandle_Name::new_String__DirectHandle_String_(key),
                DirectHandle_Object::new_Smi_DirectHandle_Smi(value),
                PropertyDetails::Empty(property_cell_type::kNoCell),
                std::ptr::null_mut::<InternalIndex>(),
            )
            .ToHandleChecked();
        }
        Object::SetProperty_Isolate_ptr(
            isolate,
            DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(holder),
            DirectHandle_Name::new_Symbol_DirectHandle_Symbol(symbol),
            DirectHandle_Object::new_NameDictionary(table),
            store_origin::kMaybeKeyed,
            Nothing_ShouldThrow(),
        )
        .Check();
        DirectHandle_NameDictionary::new_NameDictionary(table)
    }
}

impl NamedDebugProxy_StructProxy_7_WasmStruct {
    #[inline]
    pub unsafe fn GetNameTable(holder: DirectHandle_JSObject, isolate: *mut Isolate) -> DirectHandle_NameDictionary {
        let symbol = DirectHandle_Symbol::new_Symbol(FactoryBase_Factory::wasm_debug_proxy_names_symbol(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
        let table_or_undefined = DirectHandle_Object::new_Object(
            JSReceiver::GetProperty_DirectHandle_Name(
                isolate,
                DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(holder),
                DirectHandle_Name::new_Symbol_DirectHandle_Symbol(symbol),
            )
            .ToHandleChecked(),
        );
        if !IsUndefined(table_or_undefined.op_deref()) {
            return Cast_NameDictionary_2fca(table_or_undefined, SourceLocation::CurrentIfDebug());
        }
        let provider = IndexedDebugProxy_StructProxy_7_WasmStruct::GetProvider(holder, isolate);
        let count = StructProxyImpl_StructProxy_7_WasmStruct::Count(isolate, provider);
        let mut table =
            NameDictionary::New_Isolate(isolate, count as i32, allocation_type::kYoung, USE_DEFAULT_MINIMUM_CAPACITY);
        for index in 0..count {
            let _scope = rt::scoped(HandleScope::new(isolate));
            let key = StructProxyImpl_StructProxy_7_WasmStruct::GetName(isolate, provider, index);
            if HashTable_NameDictionary_bcd9::FindEntry_Isolate(
                &raw mut (*table.op_arrow().op_arrow()).base.base.base,
                isolate,
                DirectHandle_Name::new_String__DirectHandle_String_(key),
            )
            .is_found()
            {
                continue;
            }
            let value = DirectHandle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(index as i32), isolate);
            table = BaseNameDictionary_NameDictionary_b017::Add_Handle(
                isolate,
                table,
                DirectHandle_Name::new_String__DirectHandle_String_(key),
                DirectHandle_Object::new_Smi_DirectHandle_Smi(value),
                PropertyDetails::Empty(property_cell_type::kNoCell),
                std::ptr::null_mut::<InternalIndex>(),
            )
            .ToHandleChecked();
        }
        Object::SetProperty_Isolate_ptr(
            isolate,
            DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(holder),
            DirectHandle_Name::new_Symbol_DirectHandle_Symbol(symbol),
            DirectHandle_Object::new_NameDictionary(table),
            store_origin::kMaybeKeyed,
            Nothing_ShouldThrow(),
        )
        .Check();
        DirectHandle_NameDictionary::new_NameDictionary(table)
    }
}

impl NamedDebugProxy_FunctionsProxy_0 {
    #[inline]
    pub unsafe fn FindName_Integer(name: Local_Name, info: *const PropertyCallbackInfo_Integer) -> optional_u32 {
        if !Value::IsString(Local_Name::op_arrow(&raw const name) as *const Value) {
            return optional_u32::new();
        }
        let name_str = Utils::OpenHandle_String__ptr(Local_String_::op_deref(&name.As_String_()), false);
        if crate::src::objects::string::String_::length(name_str.op_arrow().op_arrow()) == 0
            || crate::src::objects::string::String_::Get(name_str.op_arrow().op_arrow(), 0) != b'$' as u16
        {
            return optional_u32::new();
        }
        let isolate = IndexedDebugProxy_FunctionsProxy_0_e7f0::GetIsolate_Integer(info);
        let table = Self::GetNameTable(IndexedDebugProxy_FunctionsProxy_0_e7f0::GetHolder_Integer(info), isolate);
        let entry = HashTable_NameDictionary_bcd9::FindEntry_Isolate(
            &raw mut (*table.op_arrow().op_arrow().op_arrow()).base.base.base,
            isolate,
            DirectHandle_Name::new_String_(name_str),
        );
        if entry.is_found() {
            return optional_u32::new_i32_0(Smi::ToInt(Dictionary_NameDictionary_67b6::ValueAt(
                &raw mut (*table.op_arrow().op_arrow().op_arrow()).base.base,
                entry,
            )));
        }
        optional_u32::new()
    }

    #[inline]
    pub unsafe fn FindName_Value(name: Local_Name, info: *const PropertyCallbackInfo_Value) -> optional_u32 {
        if !Value::IsString(Local_Name::op_arrow(&raw const name) as *const Value) {
            return optional_u32::new();
        }
        let name_str = Utils::OpenHandle_String__ptr(Local_String_::op_deref(&name.As_String_()), false);
        if crate::src::objects::string::String_::length(name_str.op_arrow().op_arrow()) == 0
            || crate::src::objects::string::String_::Get(name_str.op_arrow().op_arrow(), 0) != b'$' as u16
        {
            return optional_u32::new();
        }
        let isolate = IndexedDebugProxy_FunctionsProxy_0_e7f0::GetIsolate_Value(info);
        let table = Self::GetNameTable(IndexedDebugProxy_FunctionsProxy_0_e7f0::GetHolder_Value(info), isolate);
        let entry = HashTable_NameDictionary_bcd9::FindEntry_Isolate(
            &raw mut (*table.op_arrow().op_arrow().op_arrow()).base.base.base,
            isolate,
            DirectHandle_Name::new_String_(name_str),
        );
        if entry.is_found() {
            return optional_u32::new_i32_0(Smi::ToInt(Dictionary_NameDictionary_67b6::ValueAt(
                &raw mut (*table.op_arrow().op_arrow().op_arrow()).base.base,
                entry,
            )));
        }
        optional_u32::new()
    }
}

impl NamedDebugProxy_GlobalsProxy_1 {
    #[inline]
    pub unsafe fn FindName_Integer(name: Local_Name, info: *const PropertyCallbackInfo_Integer) -> optional_u32 {
        if !Value::IsString(Local_Name::op_arrow(&raw const name) as *const Value) {
            return optional_u32::new();
        }
        let name_str = Utils::OpenHandle_String__ptr(Local_String_::op_deref(&name.As_String_()), false);
        if crate::src::objects::string::String_::length(name_str.op_arrow().op_arrow()) == 0
            || crate::src::objects::string::String_::Get(name_str.op_arrow().op_arrow(), 0) != b'$' as u16
        {
            return optional_u32::new();
        }
        let isolate = IndexedDebugProxy_GlobalsProxy_1_a672::GetIsolate_Integer(info);
        let table = Self::GetNameTable(IndexedDebugProxy_GlobalsProxy_1_a672::GetHolder_Integer(info), isolate);
        let entry = HashTable_NameDictionary_bcd9::FindEntry_Isolate(
            &raw mut (*table.op_arrow().op_arrow().op_arrow()).base.base.base,
            isolate,
            DirectHandle_Name::new_String_(name_str),
        );
        if entry.is_found() {
            return optional_u32::new_i32_0(Smi::ToInt(Dictionary_NameDictionary_67b6::ValueAt(
                &raw mut (*table.op_arrow().op_arrow().op_arrow()).base.base,
                entry,
            )));
        }
        optional_u32::new()
    }

    #[inline]
    pub unsafe fn FindName_Value(name: Local_Name, info: *const PropertyCallbackInfo_Value) -> optional_u32 {
        if !Value::IsString(Local_Name::op_arrow(&raw const name) as *const Value) {
            return optional_u32::new();
        }
        let name_str = Utils::OpenHandle_String__ptr(Local_String_::op_deref(&name.As_String_()), false);
        if crate::src::objects::string::String_::length(name_str.op_arrow().op_arrow()) == 0
            || crate::src::objects::string::String_::Get(name_str.op_arrow().op_arrow(), 0) != b'$' as u16
        {
            return optional_u32::new();
        }
        let isolate = IndexedDebugProxy_GlobalsProxy_1_a672::GetIsolate_Value(info);
        let table = Self::GetNameTable(IndexedDebugProxy_GlobalsProxy_1_a672::GetHolder_Value(info), isolate);
        let entry = HashTable_NameDictionary_bcd9::FindEntry_Isolate(
            &raw mut (*table.op_arrow().op_arrow().op_arrow()).base.base.base,
            isolate,
            DirectHandle_Name::new_String_(name_str),
        );
        if entry.is_found() {
            return optional_u32::new_i32_0(Smi::ToInt(Dictionary_NameDictionary_67b6::ValueAt(
                &raw mut (*table.op_arrow().op_arrow().op_arrow()).base.base,
                entry,
            )));
        }
        optional_u32::new()
    }
}

impl NamedDebugProxy_LocalsProxy_5_FixedArray {
    #[inline]
    pub unsafe fn FindName_Integer(name: Local_Name, info: *const PropertyCallbackInfo_Integer) -> optional_u32 {
        if !Value::IsString(Local_Name::op_arrow(&raw const name) as *const Value) {
            return optional_u32::new();
        }
        let name_str = Utils::OpenHandle_String__ptr(Local_String_::op_deref(&name.As_String_()), false);
        if crate::src::objects::string::String_::length(name_str.op_arrow().op_arrow()) == 0
            || crate::src::objects::string::String_::Get(name_str.op_arrow().op_arrow(), 0) != b'$' as u16
        {
            return optional_u32::new();
        }
        let isolate = IndexedDebugProxy_LocalsProxy_5_FixedArray::GetIsolate_Integer(info);
        let table = Self::GetNameTable(IndexedDebugProxy_LocalsProxy_5_FixedArray::GetHolder_Integer(info), isolate);
        let entry = HashTable_NameDictionary_bcd9::FindEntry_Isolate(
            &raw mut (*table.op_arrow().op_arrow().op_arrow()).base.base.base,
            isolate,
            DirectHandle_Name::new_String_(name_str),
        );
        if entry.is_found() {
            return optional_u32::new_i32_0(Smi::ToInt(Dictionary_NameDictionary_67b6::ValueAt(
                &raw mut (*table.op_arrow().op_arrow().op_arrow()).base.base,
                entry,
            )));
        }
        optional_u32::new()
    }

    #[inline]
    pub unsafe fn FindName_Value(name: Local_Name, info: *const PropertyCallbackInfo_Value) -> optional_u32 {
        if !Value::IsString(Local_Name::op_arrow(&raw const name) as *const Value) {
            return optional_u32::new();
        }
        let name_str = Utils::OpenHandle_String__ptr(Local_String_::op_deref(&name.As_String_()), false);
        if crate::src::objects::string::String_::length(name_str.op_arrow().op_arrow()) == 0
            || crate::src::objects::string::String_::Get(name_str.op_arrow().op_arrow(), 0) != b'$' as u16
        {
            return optional_u32::new();
        }
        let isolate = IndexedDebugProxy_LocalsProxy_5_FixedArray::GetIsolate_Value(info);
        let table = Self::GetNameTable(IndexedDebugProxy_LocalsProxy_5_FixedArray::GetHolder_Value(info), isolate);
        let entry = HashTable_NameDictionary_bcd9::FindEntry_Isolate(
            &raw mut (*table.op_arrow().op_arrow().op_arrow()).base.base.base,
            isolate,
            DirectHandle_Name::new_String_(name_str),
        );
        if entry.is_found() {
            return optional_u32::new_i32_0(Smi::ToInt(Dictionary_NameDictionary_67b6::ValueAt(
                &raw mut (*table.op_arrow().op_arrow().op_arrow()).base.base,
                entry,
            )));
        }
        optional_u32::new()
    }
}

impl NamedDebugProxy_MemoriesProxy_2 {
    #[inline]
    pub unsafe fn FindName_Integer(name: Local_Name, info: *const PropertyCallbackInfo_Integer) -> optional_u32 {
        if !Value::IsString(Local_Name::op_arrow(&raw const name) as *const Value) {
            return optional_u32::new();
        }
        let name_str = Utils::OpenHandle_String__ptr(Local_String_::op_deref(&name.As_String_()), false);
        if crate::src::objects::string::String_::length(name_str.op_arrow().op_arrow()) == 0
            || crate::src::objects::string::String_::Get(name_str.op_arrow().op_arrow(), 0) != b'$' as u16
        {
            return optional_u32::new();
        }
        let isolate = IndexedDebugProxy_MemoriesProxy_2_acf6::GetIsolate_Integer(info);
        let table = Self::GetNameTable(IndexedDebugProxy_MemoriesProxy_2_acf6::GetHolder_Integer(info), isolate);
        let entry = HashTable_NameDictionary_bcd9::FindEntry_Isolate(
            &raw mut (*table.op_arrow().op_arrow().op_arrow()).base.base.base,
            isolate,
            DirectHandle_Name::new_String_(name_str),
        );
        if entry.is_found() {
            return optional_u32::new_i32_0(Smi::ToInt(Dictionary_NameDictionary_67b6::ValueAt(
                &raw mut (*table.op_arrow().op_arrow().op_arrow()).base.base,
                entry,
            )));
        }
        optional_u32::new()
    }

    #[inline]
    pub unsafe fn FindName_Value(name: Local_Name, info: *const PropertyCallbackInfo_Value) -> optional_u32 {
        if !Value::IsString(Local_Name::op_arrow(&raw const name) as *const Value) {
            return optional_u32::new();
        }
        let name_str = Utils::OpenHandle_String__ptr(Local_String_::op_deref(&name.As_String_()), false);
        if crate::src::objects::string::String_::length(name_str.op_arrow().op_arrow()) == 0
            || crate::src::objects::string::String_::Get(name_str.op_arrow().op_arrow(), 0) != b'$' as u16
        {
            return optional_u32::new();
        }
        let isolate = IndexedDebugProxy_MemoriesProxy_2_acf6::GetIsolate_Value(info);
        let table = Self::GetNameTable(IndexedDebugProxy_MemoriesProxy_2_acf6::GetHolder_Value(info), isolate);
        let entry = HashTable_NameDictionary_bcd9::FindEntry_Isolate(
            &raw mut (*table.op_arrow().op_arrow().op_arrow()).base.base.base,
            isolate,
            DirectHandle_Name::new_String_(name_str),
        );
        if entry.is_found() {
            return optional_u32::new_i32_0(Smi::ToInt(Dictionary_NameDictionary_67b6::ValueAt(
                &raw mut (*table.op_arrow().op_arrow().op_arrow()).base.base,
                entry,
            )));
        }
        optional_u32::new()
    }
}

impl NamedDebugProxy_TablesProxy_3 {
    #[inline]
    pub unsafe fn FindName_Integer(name: Local_Name, info: *const PropertyCallbackInfo_Integer) -> optional_u32 {
        if !Value::IsString(Local_Name::op_arrow(&raw const name) as *const Value) {
            return optional_u32::new();
        }
        let name_str = Utils::OpenHandle_String__ptr(Local_String_::op_deref(&name.As_String_()), false);
        if crate::src::objects::string::String_::length(name_str.op_arrow().op_arrow()) == 0
            || crate::src::objects::string::String_::Get(name_str.op_arrow().op_arrow(), 0) != b'$' as u16
        {
            return optional_u32::new();
        }
        let isolate = IndexedDebugProxy_TablesProxy_3_WasmInstanceObject::GetIsolate_Integer(info);
        let table =
            Self::GetNameTable(IndexedDebugProxy_TablesProxy_3_WasmInstanceObject::GetHolder_Integer(info), isolate);
        let entry = HashTable_NameDictionary_bcd9::FindEntry_Isolate(
            &raw mut (*table.op_arrow().op_arrow().op_arrow()).base.base.base,
            isolate,
            DirectHandle_Name::new_String_(name_str),
        );
        if entry.is_found() {
            return optional_u32::new_i32_0(Smi::ToInt(Dictionary_NameDictionary_67b6::ValueAt(
                &raw mut (*table.op_arrow().op_arrow().op_arrow()).base.base,
                entry,
            )));
        }
        optional_u32::new()
    }

    #[inline]
    pub unsafe fn FindName_Value(name: Local_Name, info: *const PropertyCallbackInfo_Value) -> optional_u32 {
        if !Value::IsString(Local_Name::op_arrow(&raw const name) as *const Value) {
            return optional_u32::new();
        }
        let name_str = Utils::OpenHandle_String__ptr(Local_String_::op_deref(&name.As_String_()), false);
        if crate::src::objects::string::String_::length(name_str.op_arrow().op_arrow()) == 0
            || crate::src::objects::string::String_::Get(name_str.op_arrow().op_arrow(), 0) != b'$' as u16
        {
            return optional_u32::new();
        }
        let isolate = IndexedDebugProxy_TablesProxy_3_WasmInstanceObject::GetIsolate_Value(info);
        let table =
            Self::GetNameTable(IndexedDebugProxy_TablesProxy_3_WasmInstanceObject::GetHolder_Value(info), isolate);
        let entry = HashTable_NameDictionary_bcd9::FindEntry_Isolate(
            &raw mut (*table.op_arrow().op_arrow().op_arrow()).base.base.base,
            isolate,
            DirectHandle_Name::new_String_(name_str),
        );
        if entry.is_found() {
            return optional_u32::new_i32_0(Smi::ToInt(Dictionary_NameDictionary_67b6::ValueAt(
                &raw mut (*table.op_arrow().op_arrow().op_arrow()).base.base,
                entry,
            )));
        }
        optional_u32::new()
    }
}

impl NamedDebugProxy_CustomMapProxy_8_WasmCustomMap {
    #[inline]
    pub unsafe fn FindName_Integer(name: Local_Name, info: *const PropertyCallbackInfo_Integer) -> optional_u32 {
        if !Value::IsString(Local_Name::op_arrow(&raw const name) as *const Value) {
            return optional_u32::new();
        }
        let name_str = Utils::OpenHandle_String__ptr(Local_String_::op_deref(&name.As_String_()), false);
        if crate::src::objects::string::String_::length(name_str.op_arrow().op_arrow()) == 0
            || crate::src::objects::string::String_::Get(name_str.op_arrow().op_arrow(), 0) != b'$' as u16
        {
            return optional_u32::new();
        }
        let isolate = IndexedDebugProxy_CustomMapProxy_8_WasmCustomMap::GetIsolate_Integer(info);
        let table =
            Self::GetNameTable(IndexedDebugProxy_CustomMapProxy_8_WasmCustomMap::GetHolder_Integer(info), isolate);
        let entry = HashTable_NameDictionary_bcd9::FindEntry_Isolate(
            &raw mut (*table.op_arrow().op_arrow().op_arrow()).base.base.base,
            isolate,
            DirectHandle_Name::new_String_(name_str),
        );
        if entry.is_found() {
            return optional_u32::new_i32_0(Smi::ToInt(Dictionary_NameDictionary_67b6::ValueAt(
                &raw mut (*table.op_arrow().op_arrow().op_arrow()).base.base,
                entry,
            )));
        }
        optional_u32::new()
    }

    #[inline]
    pub unsafe fn FindName_Value(name: Local_Name, info: *const PropertyCallbackInfo_Value) -> optional_u32 {
        if !Value::IsString(Local_Name::op_arrow(&raw const name) as *const Value) {
            return optional_u32::new();
        }
        let name_str = Utils::OpenHandle_String__ptr(Local_String_::op_deref(&name.As_String_()), false);
        if crate::src::objects::string::String_::length(name_str.op_arrow().op_arrow()) == 0
            || crate::src::objects::string::String_::Get(name_str.op_arrow().op_arrow(), 0) != b'$' as u16
        {
            return optional_u32::new();
        }
        let isolate = IndexedDebugProxy_CustomMapProxy_8_WasmCustomMap::GetIsolate_Value(info);
        let table =
            Self::GetNameTable(IndexedDebugProxy_CustomMapProxy_8_WasmCustomMap::GetHolder_Value(info), isolate);
        let entry = HashTable_NameDictionary_bcd9::FindEntry_Isolate(
            &raw mut (*table.op_arrow().op_arrow().op_arrow()).base.base.base,
            isolate,
            DirectHandle_Name::new_String_(name_str),
        );
        if entry.is_found() {
            return optional_u32::new_i32_0(Smi::ToInt(Dictionary_NameDictionary_67b6::ValueAt(
                &raw mut (*table.op_arrow().op_arrow().op_arrow()).base.base,
                entry,
            )));
        }
        optional_u32::new()
    }
}

impl NamedDebugProxy_StructProxy_7_WasmStruct {
    #[inline]
    pub unsafe fn FindName_Integer(name: Local_Name, info: *const PropertyCallbackInfo_Integer) -> optional_u32 {
        if !Value::IsString(Local_Name::op_arrow(&raw const name) as *const Value) {
            return optional_u32::new();
        }
        let name_str = Utils::OpenHandle_String__ptr(Local_String_::op_deref(&name.As_String_()), false);
        if crate::src::objects::string::String_::length(name_str.op_arrow().op_arrow()) == 0
            || crate::src::objects::string::String_::Get(name_str.op_arrow().op_arrow(), 0) != b'$' as u16
        {
            return optional_u32::new();
        }
        let isolate = IndexedDebugProxy_StructProxy_7_WasmStruct::GetIsolate_Integer(info);
        let table = Self::GetNameTable(IndexedDebugProxy_StructProxy_7_WasmStruct::GetHolder_Integer(info), isolate);
        let entry = HashTable_NameDictionary_bcd9::FindEntry_Isolate(
            &raw mut (*table.op_arrow().op_arrow().op_arrow()).base.base.base,
            isolate,
            DirectHandle_Name::new_String_(name_str),
        );
        if entry.is_found() {
            return optional_u32::new_i32_0(Smi::ToInt(Dictionary_NameDictionary_67b6::ValueAt(
                &raw mut (*table.op_arrow().op_arrow().op_arrow()).base.base,
                entry,
            )));
        }
        optional_u32::new()
    }

    #[inline]
    pub unsafe fn FindName_Value(name: Local_Name, info: *const PropertyCallbackInfo_Value) -> optional_u32 {
        if !Value::IsString(Local_Name::op_arrow(&raw const name) as *const Value) {
            return optional_u32::new();
        }
        let name_str = Utils::OpenHandle_String__ptr(Local_String_::op_deref(&name.As_String_()), false);
        if crate::src::objects::string::String_::length(name_str.op_arrow().op_arrow()) == 0
            || crate::src::objects::string::String_::Get(name_str.op_arrow().op_arrow(), 0) != b'$' as u16
        {
            return optional_u32::new();
        }
        let isolate = IndexedDebugProxy_StructProxy_7_WasmStruct::GetIsolate_Value(info);
        let table = Self::GetNameTable(IndexedDebugProxy_StructProxy_7_WasmStruct::GetHolder_Value(info), isolate);
        let entry = HashTable_NameDictionary_bcd9::FindEntry_Isolate(
            &raw mut (*table.op_arrow().op_arrow().op_arrow()).base.base.base,
            isolate,
            DirectHandle_Name::new_String_(name_str),
        );
        if entry.is_found() {
            return optional_u32::new_i32_0(Smi::ToInt(Dictionary_NameDictionary_67b6::ValueAt(
                &raw mut (*table.op_arrow().op_arrow().op_arrow()).base.base,
                entry,
            )));
        }
        optional_u32::new()
    }
}

impl NamedDebugProxy_FunctionsProxy_0 {
    #[inline]
    pub unsafe fn NamedGetter(name: Local_Name, info: *const PropertyCallbackInfo_Value) -> Intercepted {
        let mut index = Self::FindName_Value(name, info);
        if index.to_bool() {
            return IndexedDebugProxy_FunctionsProxy_0_e7f0::IndexedGetter(
                *optional_u32::__Cr_op_deref_7b1ba(&raw mut index),
                info,
            );
        }
        intercepted::kNo
    }

    pub unsafe fn NamedGetter_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) -> Intercepted {
        Self::NamedGetter(rt::same_bytes(p0), p1)
    }
}

impl NamedDebugProxy_GlobalsProxy_1 {
    #[inline]
    pub unsafe fn NamedGetter(name: Local_Name, info: *const PropertyCallbackInfo_Value) -> Intercepted {
        let mut index = Self::FindName_Value(name, info);
        if index.to_bool() {
            return IndexedDebugProxy_GlobalsProxy_1_a672::IndexedGetter(
                *optional_u32::__Cr_op_deref_7b1ba(&raw mut index),
                info,
            );
        }
        intercepted::kNo
    }

    pub unsafe fn NamedGetter_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) -> Intercepted {
        Self::NamedGetter(rt::same_bytes(p0), p1)
    }
}

impl NamedDebugProxy_LocalsProxy_5_FixedArray {
    #[inline]
    pub unsafe fn NamedGetter(name: Local_Name, info: *const PropertyCallbackInfo_Value) -> Intercepted {
        let mut index = Self::FindName_Value(name, info);
        if index.to_bool() {
            return IndexedDebugProxy_LocalsProxy_5_FixedArray::IndexedGetter(
                *optional_u32::__Cr_op_deref_7b1ba(&raw mut index),
                info,
            );
        }
        intercepted::kNo
    }

    pub unsafe fn NamedGetter_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) -> Intercepted {
        Self::NamedGetter(rt::same_bytes(p0), p1)
    }
}

impl NamedDebugProxy_MemoriesProxy_2 {
    #[inline]
    pub unsafe fn NamedGetter(name: Local_Name, info: *const PropertyCallbackInfo_Value) -> Intercepted {
        let mut index = Self::FindName_Value(name, info);
        if index.to_bool() {
            return IndexedDebugProxy_MemoriesProxy_2_acf6::IndexedGetter(
                *optional_u32::__Cr_op_deref_7b1ba(&raw mut index),
                info,
            );
        }
        intercepted::kNo
    }

    pub unsafe fn NamedGetter_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) -> Intercepted {
        Self::NamedGetter(rt::same_bytes(p0), p1)
    }
}

impl NamedDebugProxy_TablesProxy_3 {
    #[inline]
    pub unsafe fn NamedGetter(name: Local_Name, info: *const PropertyCallbackInfo_Value) -> Intercepted {
        let mut index = Self::FindName_Value(name, info);
        if index.to_bool() {
            return IndexedDebugProxy_TablesProxy_3_WasmInstanceObject::IndexedGetter(
                *optional_u32::__Cr_op_deref_7b1ba(&raw mut index),
                info,
            );
        }
        intercepted::kNo
    }

    pub unsafe fn NamedGetter_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) -> Intercepted {
        Self::NamedGetter(rt::same_bytes(p0), p1)
    }
}

impl NamedDebugProxy_CustomMapProxy_8_WasmCustomMap {
    #[inline]
    pub unsafe fn NamedGetter(name: Local_Name, info: *const PropertyCallbackInfo_Value) -> Intercepted {
        let mut index = Self::FindName_Value(name, info);
        if index.to_bool() {
            return IndexedDebugProxy_CustomMapProxy_8_WasmCustomMap::IndexedGetter(
                *optional_u32::__Cr_op_deref_7b1ba(&raw mut index),
                info,
            );
        }
        intercepted::kNo
    }

    pub unsafe fn NamedGetter_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) -> Intercepted {
        Self::NamedGetter(rt::same_bytes(p0), p1)
    }
}

impl NamedDebugProxy_StructProxy_7_WasmStruct {
    #[inline]
    pub unsafe fn NamedGetter(name: Local_Name, info: *const PropertyCallbackInfo_Value) -> Intercepted {
        let mut index = Self::FindName_Value(name, info);
        if index.to_bool() {
            return IndexedDebugProxy_StructProxy_7_WasmStruct::IndexedGetter(
                *optional_u32::__Cr_op_deref_7b1ba(&raw mut index),
                info,
            );
        }
        intercepted::kNo
    }

    pub unsafe fn NamedGetter_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) -> Intercepted {
        Self::NamedGetter(rt::same_bytes(p0), p1)
    }
}

impl NamedDebugProxy_FunctionsProxy_0 {
    #[inline]
    pub unsafe fn NamedQuery(name: Local_Name, info: *const PropertyCallbackInfo_Integer) -> Intercepted {
        let mut index = Self::FindName_Integer(name, info);
        if index.to_bool() {
            return IndexedDebugProxy_FunctionsProxy_0_e7f0::IndexedQuery(
                *optional_u32::__Cr_op_deref_7b1ba(&raw mut index),
                info,
            );
        }
        intercepted::kNo
    }

    pub unsafe fn NamedQuery_plain(p0: usize, p1: *const PropertyCallbackInfo_Integer) -> Intercepted {
        Self::NamedQuery(rt::same_bytes(p0), p1)
    }
}

impl NamedDebugProxy_GlobalsProxy_1 {
    #[inline]
    pub unsafe fn NamedQuery(name: Local_Name, info: *const PropertyCallbackInfo_Integer) -> Intercepted {
        let mut index = Self::FindName_Integer(name, info);
        if index.to_bool() {
            return IndexedDebugProxy_GlobalsProxy_1_a672::IndexedQuery(
                *optional_u32::__Cr_op_deref_7b1ba(&raw mut index),
                info,
            );
        }
        intercepted::kNo
    }

    pub unsafe fn NamedQuery_plain(p0: usize, p1: *const PropertyCallbackInfo_Integer) -> Intercepted {
        Self::NamedQuery(rt::same_bytes(p0), p1)
    }
}

impl NamedDebugProxy_LocalsProxy_5_FixedArray {
    #[inline]
    pub unsafe fn NamedQuery(name: Local_Name, info: *const PropertyCallbackInfo_Integer) -> Intercepted {
        let mut index = Self::FindName_Integer(name, info);
        if index.to_bool() {
            return IndexedDebugProxy_LocalsProxy_5_FixedArray::IndexedQuery(
                *optional_u32::__Cr_op_deref_7b1ba(&raw mut index),
                info,
            );
        }
        intercepted::kNo
    }

    pub unsafe fn NamedQuery_plain(p0: usize, p1: *const PropertyCallbackInfo_Integer) -> Intercepted {
        Self::NamedQuery(rt::same_bytes(p0), p1)
    }
}

impl NamedDebugProxy_MemoriesProxy_2 {
    #[inline]
    pub unsafe fn NamedQuery(name: Local_Name, info: *const PropertyCallbackInfo_Integer) -> Intercepted {
        let mut index = Self::FindName_Integer(name, info);
        if index.to_bool() {
            return IndexedDebugProxy_MemoriesProxy_2_acf6::IndexedQuery(
                *optional_u32::__Cr_op_deref_7b1ba(&raw mut index),
                info,
            );
        }
        intercepted::kNo
    }

    pub unsafe fn NamedQuery_plain(p0: usize, p1: *const PropertyCallbackInfo_Integer) -> Intercepted {
        Self::NamedQuery(rt::same_bytes(p0), p1)
    }
}

impl NamedDebugProxy_TablesProxy_3 {
    #[inline]
    pub unsafe fn NamedQuery(name: Local_Name, info: *const PropertyCallbackInfo_Integer) -> Intercepted {
        let mut index = Self::FindName_Integer(name, info);
        if index.to_bool() {
            return IndexedDebugProxy_TablesProxy_3_WasmInstanceObject::IndexedQuery(
                *optional_u32::__Cr_op_deref_7b1ba(&raw mut index),
                info,
            );
        }
        intercepted::kNo
    }

    pub unsafe fn NamedQuery_plain(p0: usize, p1: *const PropertyCallbackInfo_Integer) -> Intercepted {
        Self::NamedQuery(rt::same_bytes(p0), p1)
    }
}

impl NamedDebugProxy_CustomMapProxy_8_WasmCustomMap {
    #[inline]
    pub unsafe fn NamedQuery(name: Local_Name, info: *const PropertyCallbackInfo_Integer) -> Intercepted {
        let mut index = Self::FindName_Integer(name, info);
        if index.to_bool() {
            return IndexedDebugProxy_CustomMapProxy_8_WasmCustomMap::IndexedQuery(
                *optional_u32::__Cr_op_deref_7b1ba(&raw mut index),
                info,
            );
        }
        intercepted::kNo
    }

    pub unsafe fn NamedQuery_plain(p0: usize, p1: *const PropertyCallbackInfo_Integer) -> Intercepted {
        Self::NamedQuery(rt::same_bytes(p0), p1)
    }
}

impl NamedDebugProxy_StructProxy_7_WasmStruct {
    #[inline]
    pub unsafe fn NamedQuery(name: Local_Name, info: *const PropertyCallbackInfo_Integer) -> Intercepted {
        let mut index = Self::FindName_Integer(name, info);
        if index.to_bool() {
            return IndexedDebugProxy_StructProxy_7_WasmStruct::IndexedQuery(
                *optional_u32::__Cr_op_deref_7b1ba(&raw mut index),
                info,
            );
        }
        intercepted::kNo
    }

    pub unsafe fn NamedQuery_plain(p0: usize, p1: *const PropertyCallbackInfo_Integer) -> Intercepted {
        Self::NamedQuery(rt::same_bytes(p0), p1)
    }
}

impl NamedDebugProxy_FunctionsProxy_0 {
    #[inline]
    pub unsafe fn NamedDescriptor(name: Local_Name, info: *const PropertyCallbackInfo_Value) -> Intercepted {
        let mut index = Self::FindName_Value(name, info);
        if index.to_bool() {
            return IndexedDebugProxy_FunctionsProxy_0_e7f0::IndexedDescriptor(
                *optional_u32::__Cr_op_deref_7b1ba(&raw mut index),
                info,
            );
        }
        intercepted::kNo
    }

    pub unsafe fn NamedDescriptor_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) -> Intercepted {
        Self::NamedDescriptor(rt::same_bytes(p0), p1)
    }
}

impl NamedDebugProxy_GlobalsProxy_1 {
    #[inline]
    pub unsafe fn NamedDescriptor(name: Local_Name, info: *const PropertyCallbackInfo_Value) -> Intercepted {
        let mut index = Self::FindName_Value(name, info);
        if index.to_bool() {
            return IndexedDebugProxy_GlobalsProxy_1_a672::IndexedDescriptor(
                *optional_u32::__Cr_op_deref_7b1ba(&raw mut index),
                info,
            );
        }
        intercepted::kNo
    }

    pub unsafe fn NamedDescriptor_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) -> Intercepted {
        Self::NamedDescriptor(rt::same_bytes(p0), p1)
    }
}

impl NamedDebugProxy_LocalsProxy_5_FixedArray {
    #[inline]
    pub unsafe fn NamedDescriptor(name: Local_Name, info: *const PropertyCallbackInfo_Value) -> Intercepted {
        let mut index = Self::FindName_Value(name, info);
        if index.to_bool() {
            return IndexedDebugProxy_LocalsProxy_5_FixedArray::IndexedDescriptor(
                *optional_u32::__Cr_op_deref_7b1ba(&raw mut index),
                info,
            );
        }
        intercepted::kNo
    }

    pub unsafe fn NamedDescriptor_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) -> Intercepted {
        Self::NamedDescriptor(rt::same_bytes(p0), p1)
    }
}

impl NamedDebugProxy_MemoriesProxy_2 {
    #[inline]
    pub unsafe fn NamedDescriptor(name: Local_Name, info: *const PropertyCallbackInfo_Value) -> Intercepted {
        let mut index = Self::FindName_Value(name, info);
        if index.to_bool() {
            return IndexedDebugProxy_MemoriesProxy_2_acf6::IndexedDescriptor(
                *optional_u32::__Cr_op_deref_7b1ba(&raw mut index),
                info,
            );
        }
        intercepted::kNo
    }

    pub unsafe fn NamedDescriptor_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) -> Intercepted {
        Self::NamedDescriptor(rt::same_bytes(p0), p1)
    }
}

impl NamedDebugProxy_TablesProxy_3 {
    #[inline]
    pub unsafe fn NamedDescriptor(name: Local_Name, info: *const PropertyCallbackInfo_Value) -> Intercepted {
        let mut index = Self::FindName_Value(name, info);
        if index.to_bool() {
            return IndexedDebugProxy_TablesProxy_3_WasmInstanceObject::IndexedDescriptor(
                *optional_u32::__Cr_op_deref_7b1ba(&raw mut index),
                info,
            );
        }
        intercepted::kNo
    }

    pub unsafe fn NamedDescriptor_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) -> Intercepted {
        Self::NamedDescriptor(rt::same_bytes(p0), p1)
    }
}

impl NamedDebugProxy_CustomMapProxy_8_WasmCustomMap {
    #[inline]
    pub unsafe fn NamedDescriptor(name: Local_Name, info: *const PropertyCallbackInfo_Value) -> Intercepted {
        let mut index = Self::FindName_Value(name, info);
        if index.to_bool() {
            return IndexedDebugProxy_CustomMapProxy_8_WasmCustomMap::IndexedDescriptor(
                *optional_u32::__Cr_op_deref_7b1ba(&raw mut index),
                info,
            );
        }
        intercepted::kNo
    }

    pub unsafe fn NamedDescriptor_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) -> Intercepted {
        Self::NamedDescriptor(rt::same_bytes(p0), p1)
    }
}

impl NamedDebugProxy_StructProxy_7_WasmStruct {
    #[inline]
    pub unsafe fn NamedDescriptor(name: Local_Name, info: *const PropertyCallbackInfo_Value) -> Intercepted {
        let mut index = Self::FindName_Value(name, info);
        if index.to_bool() {
            return IndexedDebugProxy_StructProxy_7_WasmStruct::IndexedDescriptor(
                *optional_u32::__Cr_op_deref_7b1ba(&raw mut index),
                info,
            );
        }
        intercepted::kNo
    }

    pub unsafe fn NamedDescriptor_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) -> Intercepted {
        Self::NamedDescriptor(rt::same_bytes(p0), p1)
    }
}

impl NamedDebugProxy_FunctionsProxy_0 {
    #[inline]
    pub unsafe fn NamedEnumerator(info: *const PropertyCallbackInfo_Array) {
        let isolate = IndexedDebugProxy_FunctionsProxy_0_e7f0::GetIsolate_Array(info);
        let table = Self::GetNameTable(IndexedDebugProxy_FunctionsProxy_0_e7f0::GetHolder_Array(info), isolate);
        let names = BaseNameDictionary_NameDictionary_b017::IterationIndices(isolate, table);
        let names_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*names.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        for i in 0..names_len {
            let entry = InternalIndex::new(Smi::ToInt(TaggedArrayBase_FixedArray_Object::get(
                names.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                i,
            )) as usize);
            TaggedArrayBase_FixedArray_Object::set(
                names.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                i,
                Tagged_Object::new_TaggedImpl_1_usize(
                    NameDictionary::NameAt(table.op_arrow().op_arrow().op_arrow(), entry).base.base,
                ),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
        }
        ReturnValue_Array::Set_Array(
            &mut PropertyCallbackInfo_Array::GetReturnValue(info),
            Utils::ToLocal_Handle_JSArray(Factory::NewJSArrayWithElements(
                Isolate::factory(isolate),
                DirectHandle_FixedArrayBase::new_FixedArray_DirectHandle_FixedArray(names),
                PACKED_ELEMENTS,
                allocation_type::kYoung,
            )),
        );
    }
}

impl NamedDebugProxy_GlobalsProxy_1 {
    #[inline]
    pub unsafe fn NamedEnumerator(info: *const PropertyCallbackInfo_Array) {
        let isolate = IndexedDebugProxy_GlobalsProxy_1_a672::GetIsolate_Array(info);
        let table = Self::GetNameTable(IndexedDebugProxy_GlobalsProxy_1_a672::GetHolder_Array(info), isolate);
        let names = BaseNameDictionary_NameDictionary_b017::IterationIndices(isolate, table);
        let names_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*names.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        for i in 0..names_len {
            let entry = InternalIndex::new(Smi::ToInt(TaggedArrayBase_FixedArray_Object::get(
                names.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                i,
            )) as usize);
            TaggedArrayBase_FixedArray_Object::set(
                names.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                i,
                Tagged_Object::new_TaggedImpl_1_usize(
                    NameDictionary::NameAt(table.op_arrow().op_arrow().op_arrow(), entry).base.base,
                ),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
        }
        ReturnValue_Array::Set_Array(
            &mut PropertyCallbackInfo_Array::GetReturnValue(info),
            Utils::ToLocal_Handle_JSArray(Factory::NewJSArrayWithElements(
                Isolate::factory(isolate),
                DirectHandle_FixedArrayBase::new_FixedArray_DirectHandle_FixedArray(names),
                PACKED_ELEMENTS,
                allocation_type::kYoung,
            )),
        );
    }
}

impl NamedDebugProxy_LocalsProxy_5_FixedArray {
    #[inline]
    pub unsafe fn NamedEnumerator(info: *const PropertyCallbackInfo_Array) {
        let isolate = IndexedDebugProxy_LocalsProxy_5_FixedArray::GetIsolate_Array(info);
        let table = Self::GetNameTable(IndexedDebugProxy_LocalsProxy_5_FixedArray::GetHolder_Array(info), isolate);
        let names = BaseNameDictionary_NameDictionary_b017::IterationIndices(isolate, table);
        let names_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*names.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        for i in 0..names_len {
            let entry = InternalIndex::new(Smi::ToInt(TaggedArrayBase_FixedArray_Object::get(
                names.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                i,
            )) as usize);
            TaggedArrayBase_FixedArray_Object::set(
                names.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                i,
                Tagged_Object::new_TaggedImpl_1_usize(
                    NameDictionary::NameAt(table.op_arrow().op_arrow().op_arrow(), entry).base.base,
                ),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
        }
        ReturnValue_Array::Set_Array(
            &mut PropertyCallbackInfo_Array::GetReturnValue(info),
            Utils::ToLocal_Handle_JSArray(Factory::NewJSArrayWithElements(
                Isolate::factory(isolate),
                DirectHandle_FixedArrayBase::new_FixedArray_DirectHandle_FixedArray(names),
                PACKED_ELEMENTS,
                allocation_type::kYoung,
            )),
        );
    }
}

impl NamedDebugProxy_MemoriesProxy_2 {
    #[inline]
    pub unsafe fn NamedEnumerator(info: *const PropertyCallbackInfo_Array) {
        let isolate = IndexedDebugProxy_MemoriesProxy_2_acf6::GetIsolate_Array(info);
        let table = Self::GetNameTable(IndexedDebugProxy_MemoriesProxy_2_acf6::GetHolder_Array(info), isolate);
        let names = BaseNameDictionary_NameDictionary_b017::IterationIndices(isolate, table);
        let names_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*names.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        for i in 0..names_len {
            let entry = InternalIndex::new(Smi::ToInt(TaggedArrayBase_FixedArray_Object::get(
                names.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                i,
            )) as usize);
            TaggedArrayBase_FixedArray_Object::set(
                names.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                i,
                Tagged_Object::new_TaggedImpl_1_usize(
                    NameDictionary::NameAt(table.op_arrow().op_arrow().op_arrow(), entry).base.base,
                ),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
        }
        ReturnValue_Array::Set_Array(
            &mut PropertyCallbackInfo_Array::GetReturnValue(info),
            Utils::ToLocal_Handle_JSArray(Factory::NewJSArrayWithElements(
                Isolate::factory(isolate),
                DirectHandle_FixedArrayBase::new_FixedArray_DirectHandle_FixedArray(names),
                PACKED_ELEMENTS,
                allocation_type::kYoung,
            )),
        );
    }
}

impl NamedDebugProxy_TablesProxy_3 {
    #[inline]
    pub unsafe fn NamedEnumerator(info: *const PropertyCallbackInfo_Array) {
        let isolate = IndexedDebugProxy_TablesProxy_3_WasmInstanceObject::GetIsolate_Array(info);
        let table =
            Self::GetNameTable(IndexedDebugProxy_TablesProxy_3_WasmInstanceObject::GetHolder_Array(info), isolate);
        let names = BaseNameDictionary_NameDictionary_b017::IterationIndices(isolate, table);
        let names_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*names.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        for i in 0..names_len {
            let entry = InternalIndex::new(Smi::ToInt(TaggedArrayBase_FixedArray_Object::get(
                names.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                i,
            )) as usize);
            TaggedArrayBase_FixedArray_Object::set(
                names.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                i,
                Tagged_Object::new_TaggedImpl_1_usize(
                    NameDictionary::NameAt(table.op_arrow().op_arrow().op_arrow(), entry).base.base,
                ),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
        }
        ReturnValue_Array::Set_Array(
            &mut PropertyCallbackInfo_Array::GetReturnValue(info),
            Utils::ToLocal_Handle_JSArray(Factory::NewJSArrayWithElements(
                Isolate::factory(isolate),
                DirectHandle_FixedArrayBase::new_FixedArray_DirectHandle_FixedArray(names),
                PACKED_ELEMENTS,
                allocation_type::kYoung,
            )),
        );
    }
}

impl NamedDebugProxy_CustomMapProxy_8_WasmCustomMap {
    #[inline]
    pub unsafe fn NamedEnumerator(info: *const PropertyCallbackInfo_Array) {
        let isolate = IndexedDebugProxy_CustomMapProxy_8_WasmCustomMap::GetIsolate_Array(info);
        let table =
            Self::GetNameTable(IndexedDebugProxy_CustomMapProxy_8_WasmCustomMap::GetHolder_Array(info), isolate);
        let names = BaseNameDictionary_NameDictionary_b017::IterationIndices(isolate, table);
        let names_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*names.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        for i in 0..names_len {
            let entry = InternalIndex::new(Smi::ToInt(TaggedArrayBase_FixedArray_Object::get(
                names.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                i,
            )) as usize);
            TaggedArrayBase_FixedArray_Object::set(
                names.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                i,
                Tagged_Object::new_TaggedImpl_1_usize(
                    NameDictionary::NameAt(table.op_arrow().op_arrow().op_arrow(), entry).base.base,
                ),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
        }
        ReturnValue_Array::Set_Array(
            &mut PropertyCallbackInfo_Array::GetReturnValue(info),
            Utils::ToLocal_Handle_JSArray(Factory::NewJSArrayWithElements(
                Isolate::factory(isolate),
                DirectHandle_FixedArrayBase::new_FixedArray_DirectHandle_FixedArray(names),
                PACKED_ELEMENTS,
                allocation_type::kYoung,
            )),
        );
    }
}

impl NamedDebugProxy_StructProxy_7_WasmStruct {
    #[inline]
    pub unsafe fn NamedEnumerator(info: *const PropertyCallbackInfo_Array) {
        let isolate = IndexedDebugProxy_StructProxy_7_WasmStruct::GetIsolate_Array(info);
        let table = Self::GetNameTable(IndexedDebugProxy_StructProxy_7_WasmStruct::GetHolder_Array(info), isolate);
        let names = BaseNameDictionary_NameDictionary_b017::IterationIndices(isolate, table);
        let names_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*names.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        for i in 0..names_len {
            let entry = InternalIndex::new(Smi::ToInt(TaggedArrayBase_FixedArray_Object::get(
                names.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                i,
            )) as usize);
            TaggedArrayBase_FixedArray_Object::set(
                names.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                i,
                Tagged_Object::new_TaggedImpl_1_usize(
                    NameDictionary::NameAt(table.op_arrow().op_arrow().op_arrow(), entry).base.base,
                ),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
        }
        ReturnValue_Array::Set_Array(
            &mut PropertyCallbackInfo_Array::GetReturnValue(info),
            Utils::ToLocal_Handle_JSArray(Factory::NewJSArrayWithElements(
                Isolate::factory(isolate),
                DirectHandle_FixedArrayBase::new_FixedArray_DirectHandle_FixedArray(names),
                PACKED_ELEMENTS,
                allocation_type::kYoung,
            )),
        );
    }
}

// This class implements the "functions" proxy.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionsProxy {
    pub _empty: u8,
}

pub static FunctionsProxy_kClassName: rt::Const<*const i8> = rt::Const::new(c"Functions".as_ptr());

impl FunctionsProxy {
    #[inline]
    pub unsafe fn Count(isolate: *mut Isolate, instance: DirectHandle_WasmInstanceObject) -> u32 {
        vector_WasmFunction::size(
            &raw const (*WasmTrustedInstanceData::module(
                WasmInstanceObject::trusted_data(
                    instance.op_arrow().op_arrow().op_arrow(),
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
        instance: DirectHandle_WasmInstanceObject,
        index: u32,
    ) -> DirectHandle_Object {
        let trusted_data = DirectHandle_WasmTrustedInstanceData::new_Tagged_WasmTrustedInstanceData(
            WasmInstanceObject::trusted_data(
                instance.op_arrow().op_arrow().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            ),
            isolate,
        );
        let func_ref =
            WasmTrustedInstanceData::GetOrCreateFuncRef(isolate, trusted_data, index as i32, kPrecreateExternal);
        let internal_function = DirectHandle_WasmInternalFunction::new(
            WasmFuncRef::internal(func_ref.op_arrow().op_arrow().op_arrow(), IsolateForSandbox::new_Isolate(isolate)),
            isolate,
        );
        DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(WasmInternalFunction::GetOrCreateExternal(
            internal_function,
        ))
    }

    #[inline]
    pub unsafe fn GetName(
        isolate: *mut Isolate,
        instance: DirectHandle_WasmInstanceObject,
        index: u32,
    ) -> DirectHandle_String_ {
        let instance_data = DirectHandle_WasmTrustedInstanceData::new_Tagged_WasmTrustedInstanceData(
            WasmInstanceObject::trusted_data(
                instance.op_arrow().op_arrow().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            ),
            isolate,
        );
        GetWasmFunctionDebugName(isolate, instance_data, index)
    }
}

// This class implements the "globals" proxy.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalsProxy {
    pub _empty: u8,
}

pub static GlobalsProxy_kClassName: rt::Const<*const i8> = rt::Const::new(c"Globals".as_ptr());

impl GlobalsProxy {
    #[inline]
    pub unsafe fn Count(isolate: *mut Isolate, instance: DirectHandle_WasmInstanceObject) -> u32 {
        vector_WasmGlobal::size(
            &raw const (*WasmTrustedInstanceData::module(
                WasmInstanceObject::trusted_data(
                    instance.op_arrow().op_arrow().op_arrow(),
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
        instance: DirectHandle_WasmInstanceObject,
        index: u32,
    ) -> DirectHandle_Object {
        let trusted_instance_data = WasmInstanceObject::trusted_data(
            instance.op_arrow().op_arrow().op_arrow(),
            IsolateForSandbox::new_Isolate(isolate),
        );
        DirectHandle_Object::new_WasmValueObject(WasmValueObject::New(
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
        instance: DirectHandle_WasmInstanceObject,
        index: u32,
    ) -> DirectHandle_String_ {
        let mut native_module = WasmModuleObject::native_module(
            WasmInstanceObject::module_object(instance.op_arrow().op_arrow().op_arrow()).op_arrow(),
        );
        let _native_module = rt::guard(&raw mut native_module);
        let names = NativeModule::GetNamesProvider(CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut native_module));
        rt::local!(sb, StringBuilder);
        StringBuilder::ctor(sb);
        let _sb = rt::guard(sb);
        NamesProvider::PrintGlobalName(names, sb, index, NamesProvider::kDontPrintIndex);
        ToInternalString(sb, isolate)
    }
}

// This class implements the "memories" proxy.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoriesProxy {
    pub _empty: u8,
}

pub static MemoriesProxy_kClassName: rt::Const<*const i8> = rt::Const::new(c"Memories".as_ptr());

impl MemoriesProxy {
    #[inline]
    pub unsafe fn Count(isolate: *mut Isolate, instance: DirectHandle_WasmInstanceObject) -> u32 {
        *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*WasmTrustedInstanceData::memory_objects(
                WasmInstanceObject::trusted_data(
                    instance.op_arrow().op_arrow().op_arrow(),
                    IsolateForSandbox::new_Isolate(isolate),
                )
                .op_arrow(),
            )
            .op_arrow())
            .base
            .base,
        ))
    }

    #[inline]
    pub unsafe fn Get(
        isolate: *mut Isolate,
        instance: DirectHandle_WasmInstanceObject,
        index: u32,
    ) -> DirectHandle_Object {
        DirectHandle_Object::new_WasmMemoryObject(direct_handle_WasmMemoryObject(
            WasmTrustedInstanceData::memory_object(
                WasmInstanceObject::trusted_data(
                    instance.op_arrow().op_arrow().op_arrow(),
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
        instance: DirectHandle_WasmInstanceObject,
        index: u32,
    ) -> DirectHandle_String_ {
        let mut native_module = WasmModuleObject::native_module(
            WasmInstanceObject::module_object(instance.op_arrow().op_arrow().op_arrow()).op_arrow(),
        );
        let _native_module = rt::guard(&raw mut native_module);
        let names = NativeModule::GetNamesProvider(CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut native_module));
        rt::local!(sb, StringBuilder);
        StringBuilder::ctor(sb);
        let _sb = rt::guard(sb);
        NamesProvider::PrintMemoryName(names, sb, index, NamesProvider::kDontPrintIndex);
        ToInternalString(sb, isolate)
    }
}

// This class implements the "tables" proxy.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TablesProxy {
    pub _empty: u8,
}

pub static TablesProxy_kClassName: rt::Const<*const i8> = rt::Const::new(c"Tables".as_ptr());

impl TablesProxy {
    #[inline]
    pub unsafe fn Count(isolate: *mut Isolate, instance: DirectHandle_WasmInstanceObject) -> u32 {
        *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*WasmTrustedInstanceData::tables(
                WasmInstanceObject::trusted_data(
                    instance.op_arrow().op_arrow().op_arrow(),
                    IsolateForSandbox::new_Isolate(isolate),
                )
                .op_arrow(),
            )
            .op_arrow())
            .base
            .base,
        ))
    }

    #[inline]
    pub unsafe fn Get(
        isolate: *mut Isolate,
        instance: DirectHandle_WasmInstanceObject,
        index: u32,
    ) -> DirectHandle_Object {
        direct_handle_Object(
            TaggedArrayBase_FixedArray_Object::get(
                WasmTrustedInstanceData::tables(
                    WasmInstanceObject::trusted_data(
                        instance.op_arrow().op_arrow().op_arrow(),
                        IsolateForSandbox::new_Isolate(isolate),
                    )
                    .op_arrow(),
                )
                .op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                index,
            ),
            isolate,
        )
    }

    #[inline]
    pub unsafe fn GetName(
        isolate: *mut Isolate,
        instance: DirectHandle_WasmInstanceObject,
        index: u32,
    ) -> DirectHandle_String_ {
        let mut native_module = WasmModuleObject::native_module(
            WasmInstanceObject::module_object(instance.op_arrow().op_arrow().op_arrow()).op_arrow(),
        );
        let _native_module = rt::guard(&raw mut native_module);
        let names = NativeModule::GetNamesProvider(CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut native_module));
        rt::local!(sb, StringBuilder);
        StringBuilder::ctor(sb);
        let _sb = rt::guard(sb);
        NamesProvider::PrintTableName(names, sb, index, NamesProvider::kDontPrintIndex);
        ToInternalString(sb, isolate)
    }
}

// This class implements the "locals" proxy.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalsProxy {
    pub _empty: u8,
}

pub static LocalsProxy_kClassName: rt::Const<*const i8> = rt::Const::new(c"Locals".as_ptr());

impl LocalsProxy {
    #[inline]
    pub unsafe fn Create(frame: *mut WasmFrame) -> DirectHandle_JSObject {
        let isolate = StackFrame::isolate(frame as *const StackFrame);
        let debug_info = NativeModule::GetDebugInfo(WasmFrame::native_module(frame));
        // TODO(bmeurer): Check if pc is inspectable.
        let count = DebugInfo::GetNumLocals(debug_info, StackFrame::pc(frame as *const StackFrame), isolate);
        let function =
            *DebugInfo::GetFunctionAtAddress(debug_info, StackFrame::pc(frame as *const StackFrame), isolate);
        let values = FactoryBase_Factory::NewFixedArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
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
            TaggedArrayBase_FixedArray_Object::set(
                values.op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                i as u32,
                Tagged_Object::new_TaggedImpl_1_usize(value.op_deref().base.base),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
        }
        TaggedArrayBase_FixedArray_Object::set(
            values.op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            count as u32,
            Tagged_Object::new_TaggedImpl_1_usize(
                WasmInstanceObject::module_object(
                    ((**(frame as *const *const WasmFrame_vtable)).wasm_instance)(frame).op_arrow(),
                )
                .base
                .base,
            ),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            values.op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            count.wrapping_add(1) as u32,
            Smi::FromInt(function.func_index as i32),
        );
        IndexedDebugProxy_LocalsProxy_5_FixedArray::Create(
            isolate,
            DirectHandle_FixedArray::new_FixedArray(values),
            true,
        )
    }

    #[inline]
    pub unsafe fn Count(isolate: *mut Isolate, values: DirectHandle_FixedArray) -> u32 {
        let len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*values.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        len.wrapping_sub(2)
    }

    #[inline]
    pub unsafe fn Get(isolate: *mut Isolate, values: DirectHandle_FixedArray, index: u32) -> DirectHandle_Object {
        direct_handle_Object(
            TaggedArrayBase_FixedArray_Object::get(
                values.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                index,
            ),
            isolate,
        )
    }

    #[inline]
    pub unsafe fn GetName(isolate: *mut Isolate, values: DirectHandle_FixedArray, index: u32) -> DirectHandle_String_ {
        let count = Self::Count(isolate, values);
        let mut native_module = WasmModuleObject::native_module(
            Cast_WasmModuleObject_Object_Tagged(
                TaggedArrayBase_FixedArray_Object::get(
                    values.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    count,
                ),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
        );
        let _native_module = rt::guard(&raw mut native_module);
        let function_index = Smi::ToInt(Tagged_Object::new_TaggedImpl_1_usize(
            Cast_Smi_Object_Tagged(
                TaggedArrayBase_FixedArray_Object::get(
                    values.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    count.wrapping_add(1),
                ),
                SourceLocation::CurrentIfDebug(),
            )
            .base,
        ));
        let names = NativeModule::GetNamesProvider(CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut native_module));
        rt::local!(sb, StringBuilder);
        StringBuilder::ctor(sb);
        let _sb = rt::guard(sb);
        NamesProvider::PrintLocalName(names, sb, function_index as u32, index, NamesProvider::kDontPrintIndex);
        ToInternalString(sb, isolate)
    }
}

// This class implements the "stack" proxy (which offers only indexed access).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackProxy {
    pub _empty: u8,
}

pub static StackProxy_kClassName: rt::Const<*const i8> = rt::Const::new(c"Stack".as_ptr());

impl StackProxy {
    #[inline]
    pub unsafe fn Create(frame: *mut WasmFrame) -> DirectHandle_JSObject {
        let isolate = StackFrame::isolate(frame as *const StackFrame);
        let debug_info = NativeModule::GetDebugInfo(WasmTrustedInstanceData::native_module(
            ((**(frame as *const *const WasmFrame_vtable)).trusted_instance_data)(frame).op_arrow(),
        ));
        let count = DebugInfo::GetStackDepth(debug_info, StackFrame::pc(frame as *const StackFrame), isolate);
        let values = FactoryBase_Factory::NewFixedArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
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
            TaggedArrayBase_FixedArray_Object::set(
                values.op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                i as u32,
                Tagged_Object::new_TaggedImpl_1_usize(value.op_deref().base.base),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
        }
        IndexedDebugProxy_StackProxy_6_FixedArray::Create(
            isolate,
            DirectHandle_FixedArray::new_FixedArray(values),
            true,
        )
    }

    #[inline]
    pub unsafe fn Count(isolate: *mut Isolate, values: DirectHandle_FixedArray) -> u32 {
        *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*values.op_arrow().op_arrow().op_arrow()).base.base,
        ))
    }

    #[inline]
    pub unsafe fn Get(isolate: *mut Isolate, values: DirectHandle_FixedArray, index: u32) -> DirectHandle_Object {
        direct_handle_Object(
            TaggedArrayBase_FixedArray_Object::get(
                values.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                index,
            ),
            isolate,
        )
    }
}

// Creates FixedArray with size |kNumInstanceProxies| as cache on-demand
// on the |instance|, stored under the |wasm_debug_proxy_cache_symbol|.
// This is used to cache the various instance debug proxies (functions,
// globals, tables, and memories) on the WasmInstanceObject.
pub unsafe fn GetOrCreateInstanceProxyCache(
    isolate: *mut Isolate,
    instance: DirectHandle_WasmInstanceObject,
) -> DirectHandle_FixedArray {
    let mut cache = DirectHandle_Object::new();
    let symbol = DirectHandle_Symbol::new_Symbol(FactoryBase_Factory::wasm_debug_proxy_cache_symbol(Isolate::factory(
        isolate,
    )
        as *mut FactoryBase_Factory));
    if !Object::GetProperty_Isolate_ptr(
        isolate,
        DirectHandle_JSAny::new_WasmInstanceObject(instance),
        DirectHandle_Name::new_Symbol_DirectHandle_Symbol(symbol),
    )
    .ToHandle_Object_DirectHandle_Object_ptr(&raw mut cache)
        || IsUndefined(cache.op_deref())
    {
        cache = DirectHandle_Object::new_FixedArray(FactoryBase_Factory::NewFixedArrayWithHoles(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            kNumInstanceProxies,
            allocation_type::kYoung,
        ));
        Object::SetProperty_Isolate_ptr(
            isolate,
            DirectHandle_JSAny::new_WasmInstanceObject(instance),
            DirectHandle_Name::new_Symbol_DirectHandle_Symbol(symbol),
            cache,
            store_origin::kMaybeKeyed,
            Nothing_ShouldThrow(),
        )
        .Check();
    }
    Cast_FixedArray_Object_DirectHandle(cache, SourceLocation::CurrentIfDebug())
}

// Creates an instance of the |Proxy| on-demand and caches that on the
// |instance|.
pub unsafe fn GetOrCreateInstanceProxy_FunctionsProxy(
    isolate: *mut Isolate,
    instance: DirectHandle_WasmInstanceObject,
) -> DirectHandle_JSObject {
    let proxies = GetOrCreateInstanceProxyCache(isolate, instance);
    if !FixedArray::is_the_hole(
        proxies.op_arrow().op_arrow().op_arrow(),
        isolate,
        IndexedDebugProxy_FunctionsProxy_0_e7f0::kId,
    ) {
        return direct_handle_JSObject(
            Cast_JSObject_Object_Tagged(
                TaggedArrayBase_FixedArray_Object::get(
                    proxies.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    IndexedDebugProxy_FunctionsProxy_0_e7f0::kId,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
    }
    let proxy = IndexedDebugProxy_FunctionsProxy_0_e7f0::Create(isolate, instance, true);
    TaggedArrayBase_FixedArray_Object::set(
        proxies.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
        IndexedDebugProxy_FunctionsProxy_0_e7f0::kId,
        Tagged_Object::new_TaggedImpl_1_usize(proxy.op_deref().base.base),
        TaggedArrayBase_FixedArray_Object::kDefaultMode,
    );
    proxy
}

pub unsafe fn GetOrCreateInstanceProxy_GlobalsProxy(
    isolate: *mut Isolate,
    instance: DirectHandle_WasmInstanceObject,
) -> DirectHandle_JSObject {
    let proxies = GetOrCreateInstanceProxyCache(isolate, instance);
    if !FixedArray::is_the_hole(
        proxies.op_arrow().op_arrow().op_arrow(),
        isolate,
        IndexedDebugProxy_GlobalsProxy_1_a672::kId,
    ) {
        return direct_handle_JSObject(
            Cast_JSObject_Object_Tagged(
                TaggedArrayBase_FixedArray_Object::get(
                    proxies.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    IndexedDebugProxy_GlobalsProxy_1_a672::kId,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
    }
    let proxy = IndexedDebugProxy_GlobalsProxy_1_a672::Create(isolate, instance, true);
    TaggedArrayBase_FixedArray_Object::set(
        proxies.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
        IndexedDebugProxy_GlobalsProxy_1_a672::kId,
        Tagged_Object::new_TaggedImpl_1_usize(proxy.op_deref().base.base),
        TaggedArrayBase_FixedArray_Object::kDefaultMode,
    );
    proxy
}

pub unsafe fn GetOrCreateInstanceProxy_MemoriesProxy(
    isolate: *mut Isolate,
    instance: DirectHandle_WasmInstanceObject,
) -> DirectHandle_JSObject {
    let proxies = GetOrCreateInstanceProxyCache(isolate, instance);
    if !FixedArray::is_the_hole(
        proxies.op_arrow().op_arrow().op_arrow(),
        isolate,
        IndexedDebugProxy_MemoriesProxy_2_acf6::kId,
    ) {
        return direct_handle_JSObject(
            Cast_JSObject_Object_Tagged(
                TaggedArrayBase_FixedArray_Object::get(
                    proxies.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    IndexedDebugProxy_MemoriesProxy_2_acf6::kId,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
    }
    let proxy = IndexedDebugProxy_MemoriesProxy_2_acf6::Create(isolate, instance, true);
    TaggedArrayBase_FixedArray_Object::set(
        proxies.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
        IndexedDebugProxy_MemoriesProxy_2_acf6::kId,
        Tagged_Object::new_TaggedImpl_1_usize(proxy.op_deref().base.base),
        TaggedArrayBase_FixedArray_Object::kDefaultMode,
    );
    proxy
}

pub unsafe fn GetOrCreateInstanceProxy_TablesProxy(
    isolate: *mut Isolate,
    instance: DirectHandle_WasmInstanceObject,
) -> DirectHandle_JSObject {
    let proxies = GetOrCreateInstanceProxyCache(isolate, instance);
    if !FixedArray::is_the_hole(
        proxies.op_arrow().op_arrow().op_arrow(),
        isolate,
        IndexedDebugProxy_TablesProxy_3_WasmInstanceObject::kId,
    ) {
        return direct_handle_JSObject(
            Cast_JSObject_Object_Tagged(
                TaggedArrayBase_FixedArray_Object::get(
                    proxies.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    IndexedDebugProxy_TablesProxy_3_WasmInstanceObject::kId,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
    }
    let proxy = IndexedDebugProxy_TablesProxy_3_WasmInstanceObject::Create(isolate, instance, true);
    TaggedArrayBase_FixedArray_Object::set(
        proxies.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
        IndexedDebugProxy_TablesProxy_3_WasmInstanceObject::kId,
        Tagged_Object::new_TaggedImpl_1_usize(proxy.op_deref().base.base),
        TaggedArrayBase_FixedArray_Object::kDefaultMode,
    );
    proxy
}

// This class implements the debug proxy for a given Wasm frame. The debug
// proxy is used when evaluating JavaScript expressions on a wasm frame via
// the inspector |Runtime.evaluateOnCallFrame()| API and enables developers
// and extensions to inspect the WebAssembly engine state from JavaScript.
// The proxy provides the following interface:
//
// type WasmValue = {
//   type: string;
//   value: number | bigint | object | string;
// };
// type WasmFunction = (... args : WasmValue[]) = > WasmValue;
// interface WasmInterface {
//   $globalX: WasmValue;
//   $varX: WasmValue;
//   $funcX(a : WasmValue /*, ...*/) : WasmValue;
//   readonly $memoryX : WebAssembly.Memory;
//   readonly $tableX : WebAssembly.Table;
//
//   readonly instance : WebAssembly.Instance;
//   readonly module : WebAssembly.Module;
//
//   readonly memories : {[nameOrIndex:string | number] : WebAssembly.Memory};
//   readonly tables : {[nameOrIndex:string | number] : WebAssembly.Table};
//   readonly stack : WasmValue[];
//   readonly globals : {[nameOrIndex:string | number] : WasmValue};
//   readonly locals : {[nameOrIndex:string | number] : WasmValue};
//   readonly functions : {[nameOrIndex:string | number] : WasmFunction};
// }
//
// The wasm index spaces memories, tables, stack, globals, locals, and
// functions are JSObjects with interceptors that lazily produce values
// either by index or by name (except for stack).
// Only the names are reported by APIs such as Object.keys() and
// Object.getOwnPropertyNames(), since the indices are not meant to be
// used interactively by developers (in Chrome DevTools), but are provided
// for WebAssembly language extensions. Also note that these JSObjects
// all have null prototypes, to not confuse context lookup and to make
// their purpose as dictionaries clear.
//
// See http://doc/1VZOJrU2VsqOZe3IUzbwQWQQSZwgGySsm5119Ust1gUA and
// http://bit.ly/devtools-wasm-entities for more details.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextProxy {
    pub _empty: u8,
}

impl ContextProxy {
    #[inline]
    pub unsafe fn Create(frame: *mut WasmFrame) -> DirectHandle_JSObject {
        let isolate = StackFrame::isolate(frame as *const StackFrame);
        let object_map = GetOrCreateDebugProxyMap(isolate, kContextProxy, Some(Self::CreateTemplate), false);
        let object = Factory::NewJSObjectFromMap(
            Isolate::factory(isolate),
            object_map,
            allocation_type::kYoung,
            MaybeDirectHandle_AllocationSite::new_AllocationSite(DirectHandle_AllocationSite::null()),
            new_js_object_type::kMaybeEmbedderFieldsAndApiWrapper,
        );
        let instance = DirectHandle_WasmInstanceObject::new_Tagged_WasmInstanceObject(
            ((**(frame as *const *const WasmFrame_vtable)).wasm_instance)(frame),
            isolate,
        );
        JSObject::AddProperty(
            isolate,
            DirectHandle_JSObject::new_JSObject(object),
            c"instance".as_ptr(),
            DirectHandle_Object::new_WasmInstanceObject(instance),
            FROZEN,
        );
        let module_object = DirectHandle_WasmModuleObject::new_Tagged_WasmModuleObject(
            WasmInstanceObject::module_object(instance.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        JSObject::AddProperty(
            isolate,
            DirectHandle_JSObject::new_JSObject(object),
            c"module".as_ptr(),
            DirectHandle_Object::new_WasmModuleObject(module_object),
            FROZEN,
        );
        let locals = LocalsProxy::Create(frame);
        JSObject::AddProperty(
            isolate,
            DirectHandle_JSObject::new_JSObject(object),
            c"locals".as_ptr(),
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(locals),
            FROZEN,
        );
        let stack = StackProxy::Create(frame);
        JSObject::AddProperty(
            isolate,
            DirectHandle_JSObject::new_JSObject(object),
            c"stack".as_ptr(),
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(stack),
            FROZEN,
        );
        let memories = GetOrCreateInstanceProxy_MemoriesProxy(isolate, instance);
        JSObject::AddProperty(
            isolate,
            DirectHandle_JSObject::new_JSObject(object),
            c"memories".as_ptr(),
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(memories),
            FROZEN,
        );
        let tables = GetOrCreateInstanceProxy_TablesProxy(isolate, instance);
        JSObject::AddProperty(
            isolate,
            DirectHandle_JSObject::new_JSObject(object),
            c"tables".as_ptr(),
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(tables),
            FROZEN,
        );
        let globals = GetOrCreateInstanceProxy_GlobalsProxy(isolate, instance);
        JSObject::AddProperty(
            isolate,
            DirectHandle_JSObject::new_JSObject(object),
            c"globals".as_ptr(),
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(globals),
            FROZEN,
        );
        let functions = GetOrCreateInstanceProxy_FunctionsProxy(isolate, instance);
        JSObject::AddProperty(
            isolate,
            DirectHandle_JSObject::new_JSObject(object),
            c"functions".as_ptr(),
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(functions),
            FROZEN,
        );
        DirectHandle_JSObject::new_JSObject(object)
    }

    #[inline]
    pub unsafe fn CreateTemplate(isolate: *mut crate::include::v8_isolate::Isolate) -> Local_FunctionTemplate {
        let templ = FunctionTemplate::New(
            isolate,
            None,
            Local_Data::new(),
            Local_Signature::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        ObjectTemplate::SetHandler(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(
                &raw const templ,
            ))),
            &NamedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandler(
                Some(Self::NamedGetter_plain),
                None,
                None,
                None,
                None,
                None,
                None,
                Local_Data::new(),
                (property_handler_flags::kOnlyInterceptStrings as u32 | property_handler_flags::kHasNoSideEffect as u32)
                    as PropertyHandlerFlags,
            ),
        );
        templ
    }

    #[inline]
    pub unsafe fn GetNamedProperty(
        isolate: *mut Isolate,
        receiver: DirectHandle_JSObject,
        name: DirectHandle_String_,
    ) -> MaybeDirectHandle_Object {
        if crate::src::objects::string::String_::length(name.op_arrow().op_arrow().op_arrow()) != 0
            && crate::src::objects::string::String_::Get(name.op_arrow().op_arrow().op_arrow(), 0) == b'$' as u16
        {
            let kDelegateNames: [*const i8; 5] = [
                c"memories".as_ptr(),
                c"locals".as_ptr(),
                c"tables".as_ptr(),
                c"functions".as_ptr(),
                c"globals".as_ptr(),
            ];
            for delegate_name in rt::values_in(&raw const kDelegateNames) {
                let mut delegate = DirectHandle_JSAny::new();
                if !Cast_JSAny_Object_MaybeHandle(
                    JSReceiver::GetProperty(
                        isolate,
                        DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(receiver),
                        delegate_name,
                    ),
                    SourceLocation::CurrentIfDebug(),
                )
                .To_JSAny_DirectHandle_JSAny_ptr(&raw mut delegate)
                {
                    return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
                }
                if !IsUndefined(delegate.op_deref().base) {
                    let mut value = DirectHandle_Object::new();
                    if !Object::GetProperty_Isolate_ptr(
                        isolate,
                        delegate,
                        DirectHandle_Name::new_String__DirectHandle_String_(name),
                    )
                    .To_Object_DirectHandle_Object_ptr(&raw mut value)
                    {
                        return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
                    }
                    if !IsUndefined(value.op_deref()) {
                        return MaybeDirectHandle_Object::new_Object_DirectHandle_Object(value);
                    }
                }
            }
        }
        MaybeDirectHandle_Object::new()
    }

    #[inline]
    pub unsafe fn NamedGetter(name: Local_Name, info: *const PropertyCallbackInfo_Value) -> Intercepted {
        let name_string = Cast_String__Name_Handle(
            Utils::OpenHandle_Name_ptr(Local_Name::op_deref(&raw const name), false),
            SourceLocation::CurrentIfDebug(),
        );
        let isolate = PropertyCallbackInfo_Value::GetIsolate(info) as *mut Isolate;
        let holder = Cast_JSObject_JSReceiver_Handle(
            Utils::OpenHandle_Object_ptr(Local_Object::op_deref(&PropertyCallbackInfo_Value::Holder(info)), false),
            SourceLocation::CurrentIfDebug(),
        );
        let mut value = DirectHandle_Object::new();
        if Self::GetNamedProperty(
            isolate,
            DirectHandle_JSObject::new_JSObject(holder),
            DirectHandle_String_::new_String_(name_string),
        )
        .ToHandle_Object(&raw mut value)
        {
            ReturnValue_Value::Set_Value(
                &mut PropertyCallbackInfo_Value::GetReturnValue(info),
                Utils::ToLocal_DirectHandle_Object(value),
            );
            return intercepted::kYes;
        }
        intercepted::kNo
    }

    pub unsafe fn NamedGetter_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) -> Intercepted {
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
    pub GetObject: unsafe fn(*mut DebugWasmScopeIterator) -> Local_Object,
    pub GetFunctionDebugName: unsafe fn(*mut DebugWasmScopeIterator) -> Local_Value,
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
    pub unsafe fn GetObject(this: *mut Self) -> Local_Object {
        let isolate = StackFrame::isolate((*this).frame_ as *const StackFrame);
        match (*this).type_ {
            ScopeIterator::ScopeTypeModule => {
                let instance = DirectHandle_WasmInstanceObject::new_Tagged_WasmInstanceObject(
                    ((**((*this).frame_ as *const *const WasmFrame_vtable)).wasm_instance)((*this).frame_),
                    isolate,
                );
                let object = DirectHandle_JSObject::new_JSObject(Factory::NewSlowJSObjectWithNullProto(
                    Isolate::factory(isolate),
                ));
                JSObject::AddProperty(
                    isolate,
                    object,
                    c"instance".as_ptr(),
                    DirectHandle_Object::new_WasmInstanceObject(instance),
                    FROZEN,
                );
                let module_object = DirectHandle_JSObject::new_Tagged_JSObject(
                    Tagged_JSObject::new_WasmModuleObject(WasmInstanceObject::module_object(
                        instance.op_arrow().op_arrow().op_arrow(),
                    )),
                    isolate,
                );
                JSObject::AddProperty(
                    isolate,
                    object,
                    c"module".as_ptr(),
                    DirectHandle_Object::new_JSObject_DirectHandle_JSObject(module_object),
                    FROZEN,
                );
                if FunctionsProxy::Count(isolate, instance) != 0 {
                    JSObject::AddProperty(
                        isolate,
                        object,
                        c"functions".as_ptr(),
                        DirectHandle_Object::new_JSObject_DirectHandle_JSObject(
                            GetOrCreateInstanceProxy_FunctionsProxy(isolate, instance),
                        ),
                        FROZEN,
                    );
                }
                if GlobalsProxy::Count(isolate, instance) != 0 {
                    JSObject::AddProperty(
                        isolate,
                        object,
                        c"globals".as_ptr(),
                        DirectHandle_Object::new_JSObject_DirectHandle_JSObject(GetOrCreateInstanceProxy_GlobalsProxy(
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
                        DirectHandle_Object::new_JSObject_DirectHandle_JSObject(
                            GetOrCreateInstanceProxy_MemoriesProxy(isolate, instance),
                        ),
                        FROZEN,
                    );
                }
                if TablesProxy::Count(isolate, instance) != 0 {
                    JSObject::AddProperty(
                        isolate,
                        object,
                        c"tables".as_ptr(),
                        DirectHandle_Object::new_JSObject_DirectHandle_JSObject(GetOrCreateInstanceProxy_TablesProxy(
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
                    DirectHandle_JSObject::new_JSObject(object),
                    c"stack".as_ptr(),
                    DirectHandle_Object::new_JSObject_DirectHandle_JSObject(stack),
                    FROZEN,
                );
                Utils::ToLocal_Handle_JSObject(object)
            }
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    #[inline]
    pub unsafe fn GetFunctionDebugName(this: *mut Self) -> Local_Value {
        Local_Value::new_String_(Utils::ToLocal_Handle_InternalizedString(FactoryBase_Factory::empty_string(
            Isolate::factory(StackFrame::isolate((*this).frame_ as *const StackFrame)) as *mut FactoryBase_Factory,
        )))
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
    pub unsafe fn SetVariableValue(this: *mut Self, name: Local_String_, value: Local_Value) -> bool { false }
}

pub unsafe fn WasmSimd128ToString(isolate: *mut Isolate, s128: Simd128) -> DirectHandle_String_ {
    // We use the canonical format as described in:
    // https://github.com/WebAssembly/simd/blob/master/proposals/simd/TextSIMD.md
    rt::local!(buffer, array_i8_50);
    let mut i32x4 = Simd128::to_i32x4(&raw const s128);
    SNPrintF(
        span_i8::new_i8_50(buffer),
        c"i32x4 0x%08X 0x%08X 0x%08X 0x%08X".as_ptr(),
        rt::va!(
            *array_i32_4::op_index(&raw mut i32x4, 0),
            *array_i32_4::op_index(&raw mut i32x4, 1),
            *array_i32_4::op_index(&raw mut i32x4, 2),
            *array_i32_4::op_index(&raw mut i32x4, 3)
        ),
    );
    DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        array_i8_50::data(buffer),
        allocation_type::kYoung,
    ))
}

pub unsafe fn GetRefTypeName(isolate: *mut Isolate, type_: CanonicalValueType) -> DirectHandle_String_ {
    rt::local!(name, StringBuilder);
    StringBuilder::ctor(name);
    let _name = rt::guard(name);
    CanonicalTypeNamesProvider::PrintValueType(GetCanonicalTypeNamesProvider(), name, type_);
    ToInternalString(name, isolate)
}

impl WasmValueObject {
    // static
    pub unsafe fn New_DirectHandle_String_(
        isolate: *mut Isolate,
        type_: DirectHandle_String_,
        value: DirectHandle_Object,
    ) -> DirectHandle_WasmValueObject {
        let maps = GetOrCreateDebugMaps(isolate);
        if FixedArray::is_the_hole(maps.op_arrow().op_arrow().op_arrow(), isolate, kWasmValueMapIndex as u32) {
            let map = DirectHandle_Map::new_Map(Factory::NewContextfulMapForCurrentContext(
                Isolate::factory(isolate),
                instance_types::WASM_VALUE_OBJECT_TYPE,
                Self::kSize as i32,
                TERMINAL_FAST_ELEMENTS_KIND,
                2,
                allocation_type::kMap,
            ));
            Map::EnsureDescriptorSlack(isolate, map, 2);
            Map::SetConstructor(
                map.op_arrow().op_arrow().op_arrow(),
                Tagged_Object::new_TaggedImpl_1_usize(Isolate::object_function(isolate).op_deref().base.base),
                UPDATE_WRITE_BARRIER,
            );
            let mut d = Descriptor::DataField(
                isolate,
                DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::InternalizeString(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    string_view { __data_: c"type".as_ptr(), __size_: 4 },
                )),
                Self::kTypeOffset as i32,
                FROZEN,
                Representation::Tagged(),
                true,
            );
            Map::AppendDescriptor(map.op_arrow().op_arrow().op_arrow(), isolate, &raw mut d);
            let mut d = Descriptor::DataField(
                isolate,
                DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::InternalizeString(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    string_view { __data_: c"value".as_ptr(), __size_: 5 },
                )),
                Self::kValueOffset as i32,
                FROZEN,
                Representation::Tagged(),
                true,
            );
            Map::AppendDescriptor(map.op_arrow().op_arrow().op_arrow(), isolate, &raw mut d);
            Map::set_is_extensible(map.op_arrow().op_arrow().op_arrow(), false);
            TaggedArrayBase_FixedArray_Object::set(
                maps.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                kWasmValueMapIndex as u32,
                Tagged_Object::new_TaggedImpl_1_usize(map.op_deref().base.base),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
        }
        let value_map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
            Cast_Map_Object_Tagged(
                TaggedArrayBase_FixedArray_Object::get(
                    maps.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    kWasmValueMapIndex as u32,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let object = Cast_WasmValueObject_JSObject_Handle(
            Factory::NewJSObjectFromMap(
                Isolate::factory(isolate),
                value_map,
                allocation_type::kYoung,
                MaybeDirectHandle_AllocationSite::new_NullMaybeHandleType(kNullMaybeHandle),
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        Self::set_type(object.op_arrow().op_arrow(), type_.op_deref(), UPDATE_WRITE_BARRIER);
        Self::set_value(object.op_arrow().op_arrow(), value.op_deref(), UPDATE_WRITE_BARRIER);
        DirectHandle_WasmValueObject::new_WasmValueObject(object)
    }
}

// This class implements a proxy for a single inspectable Wasm struct.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructProxyImpl_CustomMapProxy_8_WasmCustomMap {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructProxyImpl_StructProxy_7_WasmStruct {
    pub _empty: u8,
}

pub static StructProxyImpl_CustomMapProxy_8_WasmCustomMap_kClassName: rt::Const<*const i8> =
    rt::Const::new(c"Struct".as_ptr());

pub static StructProxyImpl_StructProxy_7_WasmStruct_kClassName: rt::Const<*const i8> =
    rt::Const::new(c"Struct".as_ptr());

impl StructProxyImpl_CustomMapProxy_8_WasmCustomMap {
    #[inline]
    pub unsafe fn Create(isolate: *mut Isolate, value: DirectHandle_WasmCustomMap) -> DirectHandle_JSObject {
        IndexedDebugProxy_CustomMapProxy_8_WasmCustomMap::Create(isolate, value, true)
    }
}

impl StructProxyImpl_StructProxy_7_WasmStruct {
    #[inline]
    pub unsafe fn Create(isolate: *mut Isolate, value: DirectHandle_WasmStruct) -> DirectHandle_JSObject {
        IndexedDebugProxy_StructProxy_7_WasmStruct::Create(isolate, value, true)
    }
}

impl StructProxyImpl_CustomMapProxy_8_WasmCustomMap {
    #[inline]
    pub unsafe fn Count(isolate: *mut Isolate, obj: DirectHandle_WasmCustomMap) -> u32 {
        let type_index: CanonicalTypeIndex = WasmTypeInfo::type_(
            Map::wasm_type_info(
                HeapObject::map(&raw const (*obj.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
            )
            .op_arrow(),
        )
        .ref_index();
        StructTypeBase::field_count(
            TypeCanonicalizer::LookupStruct(GetTypeCanonicalizer(), type_index) as *const StructTypeBase
        )
    }
}

impl StructProxyImpl_StructProxy_7_WasmStruct {
    #[inline]
    pub unsafe fn Count(isolate: *mut Isolate, obj: DirectHandle_WasmStruct) -> u32 {
        let type_index: CanonicalTypeIndex = WasmTypeInfo::type_(
            Map::wasm_type_info(
                HeapObject::map(&raw const (*obj.op_arrow().op_arrow().op_arrow()).base.base.base).op_arrow(),
            )
            .op_arrow(),
        )
        .ref_index();
        StructTypeBase::field_count(
            TypeCanonicalizer::LookupStruct(GetTypeCanonicalizer(), type_index) as *const StructTypeBase
        )
    }
}

impl StructProxyImpl_CustomMapProxy_8_WasmCustomMap {
    #[inline]
    pub unsafe fn Get(isolate: *mut Isolate, obj: DirectHandle_WasmCustomMap, index: u32) -> DirectHandle_Object {
        DirectHandle_Object::new_WasmValueObject(WasmValueObject::New(
            isolate,
            &WasmCustomMap::GetFieldValue(obj.op_arrow().op_arrow().op_arrow(), index),
        ))
    }
}

impl StructProxyImpl_StructProxy_7_WasmStruct {
    #[inline]
    pub unsafe fn Get(isolate: *mut Isolate, obj: DirectHandle_WasmStruct, index: u32) -> DirectHandle_Object {
        DirectHandle_Object::new_WasmValueObject(WasmValueObject::New(
            isolate,
            &WasmStruct::GetFieldValue(obj.op_arrow().op_arrow().op_arrow(), index),
        ))
    }
}

impl StructProxyImpl_CustomMapProxy_8_WasmCustomMap {
    #[inline]
    pub unsafe fn GetName(isolate: *mut Isolate, obj: DirectHandle_WasmCustomMap, index: u32) -> DirectHandle_String_ {
        let struct_index: CanonicalTypeIndex = WasmTypeInfo::type_(
            Map::wasm_type_info(
                HeapObject::map(&raw const (*obj.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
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

impl StructProxyImpl_StructProxy_7_WasmStruct {
    #[inline]
    pub unsafe fn GetName(isolate: *mut Isolate, obj: DirectHandle_WasmStruct, index: u32) -> DirectHandle_String_ {
        let struct_index: CanonicalTypeIndex = WasmTypeInfo::type_(
            Map::wasm_type_info(
                HeapObject::map(&raw const (*obj.op_arrow().op_arrow().op_arrow()).base.base.base).op_arrow(),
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

// This class implements a proxy for a single inspectable Wasm array.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayProxy {
    pub _empty: u8,
}

pub static ArrayProxy_kClassName: rt::Const<*const i8> = rt::Const::new(c"Array".as_ptr());

impl ArrayProxy {
    #[inline]
    pub unsafe fn Create(isolate: *mut Isolate, value: DirectHandle_WasmArray) -> DirectHandle_JSObject {
        let proxy = IndexedDebugProxy_ArrayProxy_9_WasmArray::Create(isolate, value, false);
        let length = WasmArray::length(value.op_arrow().op_arrow().op_arrow());
        let length_obj = DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromUint_0(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            length,
        ));
        Object::SetProperty_Isolate_ptr(
            isolate,
            DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(proxy),
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::length_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
            length_obj,
            store_origin::kNamed,
            Just_ShouldThrow_148(kThrowOnError),
        )
        .Check();
        proxy
    }

    #[inline]
    pub unsafe fn CreateTemplate(isolate: *mut crate::include::v8_isolate::Isolate) -> Local_FunctionTemplate {
        let templ = IndexedDebugProxy_ArrayProxy_9_WasmArray::CreateTemplate(isolate);
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(
                &raw const templ,
            ))) as *mut Template,
            isolate,
            c"length".as_ptr(),
            Local_Data::new_Number(Number::New_i32(isolate, 0)),
            None_,
        );
        templ
    }

    #[inline]
    pub unsafe fn Count(isolate: *mut Isolate, array: DirectHandle_WasmArray) -> u32 {
        WasmArray::length(array.op_arrow().op_arrow().op_arrow())
    }

    #[inline]
    pub unsafe fn Get(isolate: *mut Isolate, array: DirectHandle_WasmArray, index: u32) -> DirectHandle_Object {
        DirectHandle_Object::new_WasmValueObject(WasmValueObject::New(
            isolate,
            &WasmArray::GetElement(array.op_arrow().op_arrow().op_arrow(), index),
        ))
    }
}

impl WasmValueObject {
    // static
    pub unsafe fn New(isolate: *mut Isolate, value: *const WasmValue) -> DirectHandle_WasmValueObject {
        let mut t = DirectHandle_String_::new();
        let mut v = DirectHandle_Object::new();
        match WasmValue::type_(value).base.kind() {
            kI8 => {
                // This can't be reached for most "top-level" things, only via nested
                // calls for struct/array fields.
                t = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::InternalizeString(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    string_view { __data_: c"i8".as_ptr(), __size_: 2 },
                ));
                v = DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    WasmValue::to_i8_unchecked(value) as f64,
                ));
            }
            kI16 => {
                // This can't be reached for most "top-level" things, only via nested
                // calls for struct/array fields.
                t = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::InternalizeString(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    string_view { __data_: c"i16".as_ptr(), __size_: 3 },
                ));
                v = DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    WasmValue::to_i16_unchecked(value) as f64,
                ));
            }
            kI32 => {
                t = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::InternalizeString(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    string_view { __data_: c"i32".as_ptr(), __size_: 3 },
                ));
                v = DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromInt_0(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    WasmValue::to_i32_unchecked(value),
                ));
            }
            kI64 => {
                t = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::InternalizeString(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    string_view { __data_: c"i64".as_ptr(), __size_: 3 },
                ));
                v = DirectHandle_Object::new_BigInt(BigInt::FromInt64_Isolate(
                    isolate,
                    WasmValue::to_i64_unchecked(value),
                    allocation_type::kYoung,
                ));
            }
            kF16 => {
                // This can't be reached for most "top-level" things, only via nested
                // calls for struct/array fields.
                t = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::InternalizeString(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    string_view { __data_: c"f16".as_ptr(), __size_: 3 },
                ));
                v = DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    WasmValue::to_f16_unchecked(value) as f64,
                ));
            }
            kF32 => {
                t = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::InternalizeString(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    string_view { __data_: c"f32".as_ptr(), __size_: 3 },
                ));
                v = DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    WasmValue::to_f32_unchecked(value) as f64,
                ));
            }
            kF64 => {
                t = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::InternalizeString(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    string_view { __data_: c"f64".as_ptr(), __size_: 3 },
                ));
                v = DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    WasmValue::to_f64_unchecked(value),
                ));
            }
            kS128 => {
                t = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::InternalizeString(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    string_view { __data_: c"v128".as_ptr(), __size_: 4 },
                ));
                v = DirectHandle_Object::new_String__DirectHandle_String_(WasmSimd128ToString(
                    isolate,
                    WasmValue::to_s128_unchecked(value),
                ));
            }
            kRefNull | kRef => 'switch: {
                let ref_ = WasmValue::to_ref(value);
                if IsWasmNull(ref_.op_deref()) {
                    v = DirectHandle_Object::new_Null(FactoryBase_Factory::null_value(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory
                    ));
                    t = GetRefTypeName(isolate, WasmValue::type_(value));
                    break 'switch;
                }
                if IsWasmStruct(ref_.op_deref()) {
                    let type_info = Map::wasm_type_info(
                        HeapObject::map(
                            Cast_HeapObject_Object_Tagged(ref_.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                        )
                        .op_arrow(),
                    );
                    t = GetRefTypeName(isolate, WasmTypeInfo::type_(type_info.op_arrow()));
                    v = DirectHandle_Object::new_JSObject_DirectHandle_JSObject(
                        StructProxyImpl_StructProxy_7_WasmStruct::Create(
                            isolate,
                            Cast_WasmStruct_Object_DirectHandle(ref_, SourceLocation::CurrentIfDebug()),
                        ),
                    );
                } else if IsWasmCustomMap(ref_.op_deref()) {
                    let type_info = Map::wasm_type_info(
                        HeapObject::map(
                            Cast_HeapObject_Object_Tagged(ref_.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                        )
                        .op_arrow(),
                    );
                    t = GetRefTypeName(isolate, WasmTypeInfo::type_(type_info.op_arrow()));
                    v = DirectHandle_Object::new_JSObject_DirectHandle_JSObject(
                        StructProxyImpl_CustomMapProxy_8_WasmCustomMap::Create(
                            isolate,
                            Cast_WasmCustomMap_7917(ref_, SourceLocation::CurrentIfDebug()),
                        ),
                    );
                } else if IsWasmArray(ref_.op_deref()) {
                    let type_info = Map::wasm_type_info(
                        HeapObject::map(
                            Cast_HeapObject_Object_Tagged(ref_.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                        )
                        .op_arrow(),
                    );
                    t = GetRefTypeName(isolate, WasmTypeInfo::type_(type_info.op_arrow()));
                    v = DirectHandle_Object::new_JSObject_DirectHandle_JSObject(ArrayProxy::Create(
                        isolate,
                        Cast_WasmArray_Object_DirectHandle(ref_, SourceLocation::CurrentIfDebug()),
                    ));
                } else if IsWasmFuncRef(ref_.op_deref()) {
                    let internal_fct = DirectHandle_WasmInternalFunction::new(
                        WasmFuncRef::internal(
                            Cast_WasmFuncRef_Object_Tagged(ref_.op_deref(), SourceLocation::CurrentIfDebug())
                                .op_arrow(),
                            IsolateForSandbox::new_Isolate(isolate),
                        ),
                        isolate,
                    );
                    v = DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(
                        WasmInternalFunction::GetOrCreateExternal(internal_fct),
                    );
                    t = GetRefTypeName(isolate, WasmValue::type_(value));
                } else if IsJSFunction(ref_.op_deref())
                    || HeapObject::IsSmi_Object(ref_.op_deref())
                    || IsNull(ref_.op_deref())
                    || IsString(ref_.op_deref())
                    || WasmValue::type_(value).base.is_reference_to(generic_kind::kExtern)
                    || WasmValue::type_(value).base.is_reference_to(generic_kind::kAny)
                    || WasmValue::type_(value).base.is_reference_to(generic_kind::kExn)
                {
                    t = GetRefTypeName(isolate, WasmValue::type_(value));
                    v = ref_;
                } else {
                    // Fail gracefully.
                    rt::local!(error, array_i8_64);
                    let len = SNPrintF(
                        span_i8::new_i8_64(error),
                        c"unimplemented object type: %d".as_ptr(),
                        rt::va!(Map::instance_type(
                            HeapObject::map(
                                Cast_HeapObject_Object_Tagged(ref_.op_deref(), SourceLocation::CurrentIfDebug())
                                    .op_arrow()
                            )
                            .op_arrow()
                        ) as i32),
                    );
                    t = GetRefTypeName(isolate, WasmValue::type_(value));
                    v = DirectHandle_Object::new_InternalizedString(FactoryBase_Factory::InternalizeString(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        string_view::new_i8_ptr_usize(array_i8_64::data(error), len as usize),
                    ));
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

pub unsafe fn GetWasmDebugProxy(frame: *mut WasmFrame) -> DirectHandle_JSObject { ContextProxy::Create(frame) }

pub unsafe fn GetWasmScopeIterator(frame: *mut WasmFrame) -> unique_ptr_ScopeIterator {
    unique_ptr_ScopeIterator::new_a1e5(&mut rt::scoped(make_unique_192a(frame)).0)
}

pub unsafe fn GetWasmFunctionDebugName(
    isolate: *mut Isolate,
    instance_data: DirectHandle_WasmTrustedInstanceData,
    func_index: u32,
) -> DirectHandle_String_ {
    let native_module = WasmTrustedInstanceData::native_module(instance_data.op_arrow().op_arrow().op_arrow());
    let names = NativeModule::GetNamesProvider(native_module);
    rt::local!(sb, StringBuilder);
    StringBuilder::ctor(sb);
    let _sb = rt::guard(sb);
    let behavior: NamesProvider_FunctionNamesBehavior = NamesProvider::kDevTools;
    NamesProvider::PrintFunctionName(names, sb, func_index, behavior, NamesProvider::kDontPrintIndex);
    ToInternalString(sb, isolate)
}

pub unsafe fn AddWasmInstanceObjectInternalProperties(
    isolate: *mut Isolate,
    mut result: DirectHandle_ArrayList,
    instance: DirectHandle_WasmInstanceObject,
) -> DirectHandle_ArrayList {
    result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
        isolate,
        result,
        DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            c"[[Module]]".as_ptr(),
            allocation_type::kYoung,
        )),
        DirectHandle_Object::new_WasmModuleObject(direct_handle_WasmModuleObject(
            WasmInstanceObject::module_object(instance.op_arrow().op_arrow().op_arrow()),
            isolate,
        )),
        allocation_type::kYoung,
    );
    if FunctionsProxy::Count(isolate, instance) != 0 {
        result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
            isolate,
            result,
            DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                c"[[Functions]]".as_ptr(),
                allocation_type::kYoung,
            )),
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(GetOrCreateInstanceProxy_FunctionsProxy(
                isolate, instance,
            )),
            allocation_type::kYoung,
        );
    }
    if GlobalsProxy::Count(isolate, instance) != 0 {
        result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
            isolate,
            result,
            DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                c"[[Globals]]".as_ptr(),
                allocation_type::kYoung,
            )),
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(GetOrCreateInstanceProxy_GlobalsProxy(
                isolate, instance,
            )),
            allocation_type::kYoung,
        );
    }
    if MemoriesProxy::Count(isolate, instance) != 0 {
        result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
            isolate,
            result,
            DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                c"[[Memories]]".as_ptr(),
                allocation_type::kYoung,
            )),
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(GetOrCreateInstanceProxy_MemoriesProxy(
                isolate, instance,
            )),
            allocation_type::kYoung,
        );
    }
    if TablesProxy::Count(isolate, instance) != 0 {
        result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
            isolate,
            result,
            DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                c"[[Tables]]".as_ptr(),
                allocation_type::kYoung,
            )),
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(GetOrCreateInstanceProxy_TablesProxy(
                isolate, instance,
            )),
            allocation_type::kYoung,
        );
    }
    result
}

pub unsafe fn AddWasmModuleObjectInternalProperties(
    isolate: *mut Isolate,
    mut result: DirectHandle_ArrayList,
    module_object: DirectHandle_WasmModuleObject,
) -> DirectHandle_ArrayList {
    result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
        isolate,
        result,
        DirectHandle_Object::new_String_(Factory::NewStringFromStaticChars_12(
            Isolate::factory(isolate),
            c"[[Exports]]".as_ptr() as *const [i8; 12],
            allocation_type::kYoung,
        )),
        DirectHandle_Object::new_JSArray_DirectHandle_JSArray(GetExports(isolate, module_object)),
        allocation_type::kYoung,
    );
    result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
        isolate,
        result,
        DirectHandle_Object::new_String_(Factory::NewStringFromStaticChars_12(
            Isolate::factory(isolate),
            c"[[Imports]]".as_ptr() as *const [i8; 12],
            allocation_type::kYoung,
        )),
        DirectHandle_Object::new_JSArray_DirectHandle_JSArray(GetImports(isolate, module_object)),
        allocation_type::kYoung,
    );
    result
}

pub unsafe fn AddWasmTableObjectInternalProperties(
    isolate: *mut Isolate,
    mut result: DirectHandle_ArrayList,
    table: DirectHandle_WasmTableObject,
) -> DirectHandle_ArrayList {
    let int_length = WasmTableObject::current_length(table.op_arrow().op_arrow().op_arrow());
    let length = int_length as u32;
    let entries = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        length,
        allocation_type::kYoung,
        AllocationHint::new(),
    ));
    for i in 0..length {
        let entry = WasmTableObject::Get(isolate, table, i);
        let mut mod_: *const WasmModule = std::ptr::null::<WasmModule>();
        if WasmTableObject::has_trusted_data(table.op_arrow().op_arrow().op_arrow()) {
            mod_ = WasmTrustedInstanceData::module(
                WasmTableObject::trusted_data(
                    table.op_arrow().op_arrow().op_arrow(),
                    IsolateForSandbox::new_Isolate(isolate),
                )
                .op_arrow(),
            );
        }
        rt::local!(wasm_value, WasmValue);
        WasmValue::ctor_DirectHandle_Object(
            wasm_value,
            entry,
            WasmTableObject::canonical_type(table.op_arrow().op_arrow().op_arrow(), mod_),
        );
        let debug_value = DirectHandle_Object::new_WasmValueObject(WasmValueObject::New(isolate, wasm_value));
        TaggedArrayBase_FixedArray_Object::set(
            entries.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            i,
            debug_value.op_deref(),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
    }
    let final_entries = DirectHandle_JSArray::new_JSArray(Factory::NewJSArrayWithElements_u32(
        Isolate::factory(isolate),
        DirectHandle_FixedArrayBase::new_FixedArray_DirectHandle_FixedArray(entries),
        PACKED_ELEMENTS,
        length,
        allocation_type::kYoung,
    ));
    JSObject::SetPrototype(
        isolate,
        DirectHandle_JSObject::new_JSArray_DirectHandle_JSArray(final_entries),
        DirectHandle_Object::new_Null(FactoryBase_Factory::null_value(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        false,
        kDontThrow,
    )
    .Check();
    let entries_string = DirectHandle_String_::new_String_(Factory::NewStringFromStaticChars_12(
        Isolate::factory(isolate),
        c"[[Entries]]".as_ptr() as *const [i8; 12],
        allocation_type::kYoung,
    ));
    result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
        isolate,
        result,
        DirectHandle_Object::new_String__DirectHandle_String_(entries_string),
        DirectHandle_Object::new_JSArray_DirectHandle_JSArray(final_entries),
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
    pub const kTypeOffset: WasmValueObject_Enum = 12;
    pub const kTypeOffsetEnd: WasmValueObject_Enum = (WasmValueObject::kTypeOffset as i32 + kTaggedSize - 1) as u32;
    pub const kValueOffset: WasmValueObject_Enum = 16;
    pub const kValueOffsetEnd: WasmValueObject_Enum = (WasmValueObject::kValueOffset as i32 + kTaggedSize - 1) as u32;
    pub const kSize: WasmValueObject_Enum = 20;
    pub const kSizeEnd: WasmValueObject_Enum = (WasmValueObject::kSize as i32 + 0 - 1) as u32;
}
