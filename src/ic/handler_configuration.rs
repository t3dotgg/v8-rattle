// Copyright 2016 the V8 project authors. All rights reserved.
// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ic/handler-configuration-inl.h, src/ic/handler-configuration.cc, src/ic/handler-configuration.h

use crate::builtin_definitions::builtin;
use crate::include::v8_source_location::SourceLocation;
use crate::src::base::bit_field::{
    BitField_ElementsKind_9_8, BitField_KeyedAccessStoreMode_6_2, BitField_Kind_17_3, BitField_bool_16_1,
    BitField_bool_17_1, BitField_bool_18_1, BitField_bool_4_1, BitField_bool_5_1, BitField_bool_6_1, BitField_bool_7_1,
    BitField_bool_8_1, BitField_u32_19_11, BitField_u32_20_11, BitField_u32_6_10, BitField_u32_6_11, BitField_u32_6_25,
    BitField_u32_7_23, base_BitField_Kind_0_4_09084, base_BitField_Kind_0_4_7db43,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::builtins::builtins::Builtins;
use crate::src::common::globals::{
    CreateKeyedAccessLoadMode, KeyedAccessLoadMode, KeyedAccessStoreMode, LoadModeHandlesHoles, LoadModeHandlesOOB,
    allocation_type, kRelaxedStore, keyed_access_load_mode, keyed_access_store_mode,
};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandle_Code, DirectHandle_InterceptorInfo, DirectHandle_JSReceiver, DirectHandle_LoadHandler,
    DirectHandle_Map, DirectHandle_Object, DirectHandle_PrototypeInfo, DirectHandle_Smi, DirectHandle_StoreHandler,
    DirectHandle_Union_Smi_Cell, Handle_Code, Handle_JSProxy, Handle_LoadHandler, Handle_Map, Handle_Object,
    Handle_Smi, Handle_StoreHandler, direct_handle_LoadHandler_Handle, direct_handle_Smi,
    direct_handle_StoreHandler_Handle, handle_LoadHandler, handle_Smi,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle_Union_Smi_Cell, MaybeObjectDirectHandle, MaybeObjectHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::api_callbacks::InterceptorInfo;
use crate::src::objects::casting::{
    Cast_DataHandler_HeapObject_Tagged, Cast_HeapObject_Map_Tagged, Cast_HeapObject_Object_Tagged,
    Cast_LoadHandler_fe9d, TryCast_DataHandler_HeapObject_Tagged,
};
use crate::src::objects::data_handler::DataHandler;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::heap_object::{HeapObject, IsLoadHandler};
use crate::src::objects::instance_type::IsJSGlobalObjectMap;
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::map::{IsPrimitiveMap, Map};
use crate::src::objects::objects::UPDATE_WRITE_BARRIER;
use crate::src::objects::property_details::{PropertyConstness, Representation, property_constness};
use crate::src::objects::prototype_info::PrototypeInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{
    MakeWeak_HeapObject, MakeWeak_Map, MakeWeak_ReadOnly_Null, Tagged_DataHandler, Tagged_HeapObject,
    Tagged_MaybeObject, Tagged_Object, Tagged_Smi, Tagged_Union_Smi_Cell, Tagged_Union_Smi_LoadHandler,
};
use crate::src::roots::roots::ReadOnlyRoots;

impl LoadHandler {
    // Decodes kind from Smi-handler.
    #[inline]
    pub unsafe fn GetHandlerKind(smi_handler: Tagged_Smi) -> LoadHandler_Kind {
        base_BitField_Kind_0_4_7db43::decode(smi_handler.value() as u32)
    }

    #[inline]
    pub unsafe fn LoadNormal(isolate: *mut Isolate, entry: InternalIndex, is_data_property: bool) -> Handle_Smi {
        let mut encoding = base_BitField_Kind_0_4_7db43::encode(load_handler_kind::kNormal);
        encoding = BitField_bool_6_1::update(encoding, is_data_property);
        encoding = if entry.is_found() && entry.as_uint32() < BitField_u32_7_23::kMax {
            BitField_u32_7_23::update(encoding, entry.as_uint32())
        } else {
            BitField_u32_7_23::update(encoding, BitField_u32_7_23::kMax)
        };
        handle_Smi(Smi::FromInt(encoding as i32), isolate)
    }

    #[inline]
    pub unsafe fn LoadGlobal(isolate: *mut Isolate) -> Handle_Smi {
        let config = base_BitField_Kind_0_4_7db43::encode(load_handler_kind::kGlobal) as i32;
        handle_Smi(Smi::FromInt(config), isolate)
    }

    #[inline]
    pub unsafe fn LoadInterceptor(non_masking: bool) -> Tagged_Smi {
        let config = (base_BitField_Kind_0_4_7db43::encode(load_handler_kind::kInterceptor)
            | BitField_bool_6_1::encode(non_masking)) as i32;
        Smi::FromInt(config)
    }

    #[inline]
    pub unsafe fn LoadSlow(isolate: *mut Isolate) -> Handle_Smi {
        let config = base_BitField_Kind_0_4_7db43::encode(load_handler_kind::kSlow) as i32;
        handle_Smi(Smi::FromInt(config), isolate)
    }

    #[inline]
    pub unsafe fn LoadGeneric_Isolate_ptr(isolate: *mut Isolate) -> Handle_Smi {
        handle_Smi(Self::LoadGeneric(), isolate)
    }

    #[inline]
    pub unsafe fn LoadGeneric() -> Tagged_Smi {
        Smi::FromInt(base_BitField_Kind_0_4_7db43::encode(load_handler_kind::kGeneric) as i32)
    }

    #[inline]
    pub unsafe fn LoadField(
        isolate: *mut Isolate,
        field_index: FieldIndex,
        descriptor_index: InternalIndex,
    ) -> Handle_Smi {
        Self::LoadField_Isolate_ptr_i32_bool_bool_InternalIndex(
            isolate,
            field_index.offset_in_words(),
            field_index.is_inobject(),
            field_index.is_double(),
            descriptor_index,
        )
    }

    #[inline]
    pub unsafe fn LoadField_Isolate_ptr_i32_bool_bool_InternalIndex(
        isolate: *mut Isolate,
        offset_in_words: i32,
        is_in_object: bool,
        is_double: bool,
        descriptor_index: InternalIndex,
    ) -> Handle_Smi {
        handle_Smi(
            Self::LoadField_i32_bool_bool_InternalIndex(offset_in_words, is_in_object, is_double, descriptor_index),
            isolate,
        )
    }

    #[inline]
    pub unsafe fn LoadField_i32_bool_bool_InternalIndex(
        offset_in_words: i32,
        is_in_object: bool,
        is_double: bool,
        descriptor_index: InternalIndex,
    ) -> Tagged_Smi {
        let mut config = (base_BitField_Kind_0_4_7db43::encode(load_handler_kind::kField)
            | BitField_bool_17_1::encode(is_in_object)
            | BitField_bool_18_1::encode(is_double)
            | BitField_u32_6_11::encode(offset_in_words as u32)) as i32;
        if descriptor_index.is_found() {
            config |= BitField_u32_19_11::encode(descriptor_index.as_int() as u32) as i32;
        }
        Smi::From31BitPattern(config)
    }

    #[inline]
    pub unsafe fn LoadConstantFromPrototype(isolate: *mut Isolate) -> Handle_Smi {
        let config = base_BitField_Kind_0_4_7db43::encode(load_handler_kind::kConstantFromPrototype) as i32;
        handle_Smi(Smi::FromInt(config), isolate)
    }

    #[inline]
    pub unsafe fn LoadAccessorFromPrototype(isolate: *mut Isolate) -> DirectHandle_Smi {
        let config = base_BitField_Kind_0_4_7db43::encode(load_handler_kind::kAccessorFromPrototype) as i32;
        direct_handle_Smi(Smi::FromInt(config), isolate)
    }

    #[inline]
    pub unsafe fn LoadProxy(isolate: *mut Isolate) -> Handle_Smi {
        let config = base_BitField_Kind_0_4_7db43::encode(load_handler_kind::kProxy) as i32;
        handle_Smi(Smi::FromInt(config), isolate)
    }

    #[inline]
    pub unsafe fn IsFastProxyHandler(handler: Tagged_MaybeObject) -> bool {
        let mut heap_object = Tagged_HeapObject::new();
        if !handler.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut heap_object) {
            return false;
        }
        let mut data_handler = Tagged_DataHandler::new();
        if TryCast_DataHandler_HeapObject_Tagged(heap_object, &raw mut data_handler) {
            if DataHandler::data_field_count(data_handler.op_arrow()) != Self::kProxyDataFieldCount {
                return false;
            }
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn LoadNativeDataProperty(isolate: *mut Isolate, descriptor: InternalIndex) -> Handle_Smi {
        let config = (base_BitField_Kind_0_4_7db43::encode(load_handler_kind::kNativeDataProperty)
            | BitField_u32_6_10::encode(descriptor.as_int() as u32)) as i32;
        handle_Smi(Smi::FromInt(config), isolate)
    }

    #[inline]
    pub unsafe fn LoadApiGetter(isolate: *mut Isolate) -> Handle_Smi {
        let config = base_BitField_Kind_0_4_7db43::encode(load_handler_kind::kApiGetter) as i32;
        handle_Smi(Smi::FromInt(config), isolate)
    }

    #[inline]
    pub unsafe fn LoadModuleExport(isolate: *mut Isolate, index: i32) -> Handle_Smi {
        let config = (base_BitField_Kind_0_4_7db43::encode(load_handler_kind::kModuleExport)
            | BitField_u32_6_25::encode(index as u32)) as i32;
        handle_Smi(Smi::FromInt(config), isolate)
    }

    #[inline]
    pub unsafe fn LoadNonExistent(isolate: *mut Isolate) -> Handle_Smi {
        let config = base_BitField_Kind_0_4_7db43::encode(load_handler_kind::kNonExistent) as i32;
        handle_Smi(Smi::FromInt(config), isolate)
    }

    #[inline]
    pub unsafe fn LoadElement(
        isolate: *mut Isolate,
        elements_kind: ElementsKind,
        is_js_array: bool,
        load_mode: KeyedAccessLoadMode,
    ) -> Handle_Smi {
        let config = (base_BitField_Kind_0_4_7db43::encode(load_handler_kind::kElement)
            | BitField_bool_6_1::encode(LoadModeHandlesOOB(load_mode))
            | BitField_ElementsKind_9_8::encode(elements_kind)
            | BitField_bool_8_1::encode(LoadModeHandlesHoles(load_mode))
            | BitField_bool_7_1::encode(is_js_array)) as i32;
        handle_Smi(Smi::FromInt(config), isolate)
    }

    #[inline]
    pub unsafe fn TransitionAndLoadElement(
        isolate: *mut Isolate,
        kind_after_transition: ElementsKind,
        load_mode: KeyedAccessLoadMode,
    ) -> Handle_Smi {
        let config = (base_BitField_Kind_0_4_7db43::encode(load_handler_kind::kElementWithTransition)
            | BitField_bool_6_1::encode(LoadModeHandlesOOB(load_mode))
            | BitField_ElementsKind_9_8::encode(kind_after_transition)
            | BitField_bool_8_1::encode(LoadModeHandlesHoles(load_mode))
            | BitField_bool_7_1::encode(true)) as i32;
        handle_Smi(Smi::FromInt(config), isolate)
    }

    #[inline]
    pub unsafe fn LoadIndexedString(isolate: *mut Isolate, load_mode: KeyedAccessLoadMode) -> Handle_Smi {
        let config = (base_BitField_Kind_0_4_7db43::encode(load_handler_kind::kIndexedString)
            | BitField_bool_6_1::encode(LoadModeHandlesOOB(load_mode))) as i32;
        handle_Smi(Smi::FromInt(config), isolate)
    }
}

impl StoreHandler {
    #[inline]
    pub unsafe fn StoreGlobalProxy(isolate: *mut Isolate) -> DirectHandle_Smi {
        let config = base_BitField_Kind_0_4_09084::encode(store_handler_kind::kGlobalProxy) as i32;
        direct_handle_Smi(Smi::FromInt(config), isolate)
    }

    #[inline]
    pub unsafe fn StoreNormal(isolate: *mut Isolate) -> Handle_Smi {
        let config = base_BitField_Kind_0_4_09084::encode(store_handler_kind::kNormal) as i32;
        handle_Smi(Smi::FromInt(config), isolate)
    }

    #[inline]
    pub unsafe fn StoreInterceptor(non_masking: bool) -> Tagged_Smi {
        let config = (base_BitField_Kind_0_4_09084::encode(store_handler_kind::kInterceptor)
            | BitField_bool_6_1::encode(non_masking)) as i32;
        Smi::FromInt(config)
    }

    #[inline]
    pub unsafe fn StoreSloppyArgumentsBuiltin(isolate: *mut Isolate, mode: KeyedAccessStoreMode) -> Handle_Code {
        match mode {
            keyed_access_store_mode::kInBounds => {
                Builtins::code_handle(Isolate::builtins(isolate), builtin::KeyedStoreIC_SloppyArguments_InBounds)
            }
            keyed_access_store_mode::kGrowAndHandleCOW => Builtins::code_handle(
                Isolate::builtins(isolate),
                builtin::KeyedStoreIC_SloppyArguments_NoTransitionGrowAndHandleCOW,
            ),
            keyed_access_store_mode::kIgnoreTypedArrayOOB => Builtins::code_handle(
                Isolate::builtins(isolate),
                builtin::KeyedStoreIC_SloppyArguments_NoTransitionIgnoreTypedArrayOOB,
            ),
            keyed_access_store_mode::kHandleCOW => Builtins::code_handle(
                Isolate::builtins(isolate),
                builtin::KeyedStoreIC_SloppyArguments_NoTransitionHandleCOW,
            ),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    #[inline]
    pub unsafe fn StoreFastElementBuiltin(isolate: *mut Isolate, mode: KeyedAccessStoreMode) -> Handle_Code {
        match mode {
            keyed_access_store_mode::kInBounds => {
                Builtins::code_handle(Isolate::builtins(isolate), builtin::StoreFastElementIC_InBounds)
            }
            keyed_access_store_mode::kGrowAndHandleCOW => Builtins::code_handle(
                Isolate::builtins(isolate),
                builtin::StoreFastElementIC_NoTransitionGrowAndHandleCOW,
            ),
            keyed_access_store_mode::kIgnoreTypedArrayOOB => Builtins::code_handle(
                Isolate::builtins(isolate),
                builtin::StoreFastElementIC_NoTransitionIgnoreTypedArrayOOB,
            ),
            keyed_access_store_mode::kHandleCOW => {
                Builtins::code_handle(Isolate::builtins(isolate), builtin::StoreFastElementIC_NoTransitionHandleCOW)
            }
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    #[inline]
    pub unsafe fn ElementsTransitionAndStoreBuiltin(
        isolate: *mut Isolate,
        mode: KeyedAccessStoreMode,
    ) -> DirectHandle_Code {
        match mode {
            keyed_access_store_mode::kInBounds => DirectHandle_Code::new_Code(Builtins::code_handle(
                Isolate::builtins(isolate),
                builtin::ElementsTransitionAndStore_InBounds,
            )),
            keyed_access_store_mode::kGrowAndHandleCOW => DirectHandle_Code::new_Code(Builtins::code_handle(
                Isolate::builtins(isolate),
                builtin::ElementsTransitionAndStore_NoTransitionGrowAndHandleCOW,
            )),
            keyed_access_store_mode::kIgnoreTypedArrayOOB => DirectHandle_Code::new_Code(Builtins::code_handle(
                Isolate::builtins(isolate),
                builtin::ElementsTransitionAndStore_NoTransitionIgnoreTypedArrayOOB,
            )),
            keyed_access_store_mode::kHandleCOW => DirectHandle_Code::new_Code(Builtins::code_handle(
                Isolate::builtins(isolate),
                builtin::ElementsTransitionAndStore_NoTransitionHandleCOW,
            )),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    #[inline]
    pub unsafe fn StoreSlow(store_mode: KeyedAccessStoreMode) -> Tagged_Smi {
        let config = (base_BitField_Kind_0_4_09084::encode(store_handler_kind::kSlow)
            | BitField_KeyedAccessStoreMode_6_2::encode(store_mode)) as i32;
        Smi::FromInt(config)
    }

    #[inline]
    pub unsafe fn StoreSlow_Isolate_ptr(isolate: *mut Isolate, store_mode: KeyedAccessStoreMode) -> Handle_Smi {
        handle_Smi(Self::StoreSlow(store_mode), isolate)
    }

    #[inline]
    pub unsafe fn StoreGeneric_Isolate_ptr(isolate: *mut Isolate) -> Handle_Smi {
        handle_Smi(Self::StoreGeneric(), isolate)
    }

    #[inline]
    pub unsafe fn StoreGeneric() -> Tagged_Smi {
        Smi::FromInt(base_BitField_Kind_0_4_09084::encode(store_handler_kind::kGeneric) as i32)
    }

    #[inline]
    pub unsafe fn StoreProxy_Isolate_ptr(isolate: *mut Isolate) -> Handle_Smi {
        handle_Smi(Self::StoreProxy(), isolate)
    }

    #[inline]
    pub unsafe fn StoreProxy() -> Tagged_Smi {
        let config = base_BitField_Kind_0_4_09084::encode(store_handler_kind::kProxy) as i32;
        Smi::FromInt(config)
    }

    #[inline]
    pub unsafe fn StoreField(
        isolate: *mut Isolate,
        kind: StoreHandler_Kind,
        descriptor: InternalIndex,
        field_index: FieldIndex,
        representation: Representation,
    ) -> Handle_Smi {
        let config = (base_BitField_Kind_0_4_09084::encode(kind)
            | BitField_bool_16_1::encode(field_index.is_inobject())
            | BitField_Kind_17_3::encode(representation.kind())
            | BitField_u32_6_10::encode(descriptor.as_int() as u32)
            | BitField_u32_20_11::encode(field_index.offset_in_words() as u32)) as i32;
        handle_Smi(Smi::FromInt(config), isolate)
    }

    #[inline]
    pub unsafe fn StoreField_InternalIndex(
        isolate: *mut Isolate,
        descriptor: InternalIndex,
        field_index: FieldIndex,
        constness: PropertyConstness,
        representation: Representation,
    ) -> Handle_Smi {
        let kind: StoreHandler_Kind = if constness == property_constness::kMutable {
            store_handler_kind::kField
        } else {
            store_handler_kind::kConstField
        };
        Self::StoreField(isolate, kind, descriptor, field_index, representation)
    }

    #[inline]
    pub unsafe fn StoreNativeDataProperty(isolate: *mut Isolate, descriptor: InternalIndex) -> Handle_Smi {
        let config = (base_BitField_Kind_0_4_09084::encode(store_handler_kind::kNativeDataProperty)
            | BitField_u32_6_10::encode(descriptor.as_int() as u32)) as i32;
        handle_Smi(Smi::FromInt(config), isolate)
    }

    #[inline]
    pub unsafe fn StoreAccessorFromPrototype(isolate: *mut Isolate) -> DirectHandle_Smi {
        let config = base_BitField_Kind_0_4_09084::encode(store_handler_kind::kAccessorFromPrototype) as i32;
        direct_handle_Smi(Smi::FromInt(config), isolate)
    }

    #[inline]
    pub unsafe fn StoreApiSetter(isolate: *mut Isolate) -> DirectHandle_Smi {
        let config = base_BitField_Kind_0_4_09084::encode(store_handler_kind::kApiSetter) as i32;
        direct_handle_Smi(Smi::FromInt(config), isolate)
    }
}

#[inline]
pub unsafe fn SetBitFieldValue_BitField_bool_4_1(smi_handler: Tagged_Smi, value: bool) -> Tagged_Smi {
    let mut config: i32 = smi_handler.value();
    config = BitField_bool_4_1::update(config as u32, value) as i32;
    Smi::FromInt(config)
}

#[inline]
pub unsafe fn SetBitFieldValue_BitField_bool_5_1(smi_handler: Tagged_Smi, value: bool) -> Tagged_Smi {
    let mut config: i32 = smi_handler.value();
    config = BitField_bool_5_1::update(config as u32, value) as i32;
    Smi::FromInt(config)
}

// TODO(ishell): Remove templatezation once we move common bits from
// Load/StoreHandler to the base class.
pub unsafe fn InitPrototypeChecksImpl_LoadHandler_0(
    isolate: *mut Isolate,
    handler: DirectHandle_LoadHandler,
    smi_handler: *mut Tagged_Smi,
    lookup_start_object_map: DirectHandle_Map,
    data1: MaybeObjectDirectHandle,
    maybe_data2: MaybeObjectDirectHandle,
) -> i32 {
    let mut data_size: i32 = 1;
    if IsPrimitiveMap(lookup_start_object_map.op_deref())
        || Map::is_access_check_needed(lookup_start_object_map.op_arrow().op_arrow().op_arrow())
    {
        // The validity cell check for primitive and global proxy receivers does
        // not guarantee that certain native context ever had access to other
        // native context. However, a handler created for one native context could
        // be used in another native context through the megamorphic stub cache.
        // So we record the original native context to which this handler
        // corresponds in the validity cell.
        // Enable access checks on the lookup start object.
        *smi_handler = SetBitFieldValue_BitField_bool_4_1(*smi_handler, true);
    } else if Map::is_dictionary_map(lookup_start_object_map.op_arrow().op_arrow().op_arrow())
        && !IsJSGlobalObjectMap(lookup_start_object_map.op_deref())
    {
        // Enable lookup on lookup start object.
        *smi_handler = SetBitFieldValue_BitField_bool_5_1(*smi_handler, true);
    }
    if !maybe_data2.is_null() {
        data_size = data_size.wrapping_add(1);
    }
    data_size
}

pub unsafe fn InitPrototypeChecksImpl_LoadHandler_1(
    isolate: *mut Isolate,
    handler: DirectHandle_LoadHandler,
    smi_handler: *mut Tagged_Smi,
    lookup_start_object_map: DirectHandle_Map,
    data1: MaybeObjectDirectHandle,
    maybe_data2: MaybeObjectDirectHandle,
) -> i32 {
    let mut data_size: i32 = 1;
    if IsPrimitiveMap(lookup_start_object_map.op_deref())
        || Map::is_access_check_needed(lookup_start_object_map.op_arrow().op_arrow().op_arrow())
    {
        // The validity cell check for primitive and global proxy receivers does
        // not guarantee that certain native context ever had access to other
        // native context. However, a handler created for one native context could
        // be used in another native context through the megamorphic stub cache.
        // So we record the original native context to which this handler
        // corresponds in the validity cell.
    } else if Map::is_dictionary_map(lookup_start_object_map.op_arrow().op_arrow().op_arrow())
        && !IsJSGlobalObjectMap(lookup_start_object_map.op_deref())
    {
    }
    DataHandler::set_data1(
        handler.op_arrow().op_arrow().op_arrow() as *mut DataHandler,
        data1.op_deref(),
        UPDATE_WRITE_BARRIER,
    );
    if !maybe_data2.is_null() {
        // This value will go either to data2 or data3 slot depending on whether
        // data2 slot is already occupied by native context.
        if data_size == 1 {
            DataHandler::set_data2(
                handler.op_arrow().op_arrow().op_arrow() as *mut DataHandler,
                maybe_data2.op_deref(),
                UPDATE_WRITE_BARRIER,
            );
        } else {
            DataHandler::set_data3(
                handler.op_arrow().op_arrow().op_arrow() as *mut DataHandler,
                maybe_data2.op_deref(),
                UPDATE_WRITE_BARRIER,
            );
        }
        data_size = data_size.wrapping_add(1);
    }
    data_size
}

pub unsafe fn InitPrototypeChecksImpl_StoreHandler_0(
    isolate: *mut Isolate,
    handler: DirectHandle_StoreHandler,
    smi_handler: *mut Tagged_Smi,
    lookup_start_object_map: DirectHandle_Map,
    data1: MaybeObjectDirectHandle,
    maybe_data2: MaybeObjectDirectHandle,
) -> i32 {
    let mut data_size: i32 = 1;
    if IsPrimitiveMap(lookup_start_object_map.op_deref())
        || Map::is_access_check_needed(lookup_start_object_map.op_arrow().op_arrow().op_arrow())
    {
        // The validity cell check for primitive and global proxy receivers does
        // not guarantee that certain native context ever had access to other
        // native context. However, a handler created for one native context could
        // be used in another native context through the megamorphic stub cache.
        // So we record the original native context to which this handler
        // corresponds in the validity cell.
        // Enable access checks on the lookup start object.
        *smi_handler = SetBitFieldValue_BitField_bool_4_1(*smi_handler, true);
    } else if Map::is_dictionary_map(lookup_start_object_map.op_arrow().op_arrow().op_arrow())
        && !IsJSGlobalObjectMap(lookup_start_object_map.op_deref())
    {
        // Enable lookup on lookup start object.
        *smi_handler = SetBitFieldValue_BitField_bool_5_1(*smi_handler, true);
    }
    if !maybe_data2.is_null() {
        data_size = data_size.wrapping_add(1);
    }
    data_size
}

pub unsafe fn InitPrototypeChecksImpl_StoreHandler_1(
    isolate: *mut Isolate,
    handler: DirectHandle_StoreHandler,
    smi_handler: *mut Tagged_Smi,
    lookup_start_object_map: DirectHandle_Map,
    data1: MaybeObjectDirectHandle,
    maybe_data2: MaybeObjectDirectHandle,
) -> i32 {
    let mut data_size: i32 = 1;
    if IsPrimitiveMap(lookup_start_object_map.op_deref())
        || Map::is_access_check_needed(lookup_start_object_map.op_arrow().op_arrow().op_arrow())
    {
        // The validity cell check for primitive and global proxy receivers does
        // not guarantee that certain native context ever had access to other
        // native context. However, a handler created for one native context could
        // be used in another native context through the megamorphic stub cache.
        // So we record the original native context to which this handler
        // corresponds in the validity cell.
    } else if Map::is_dictionary_map(lookup_start_object_map.op_arrow().op_arrow().op_arrow())
        && !IsJSGlobalObjectMap(lookup_start_object_map.op_deref())
    {
    }
    DataHandler::set_data1(
        handler.op_arrow().op_arrow().op_arrow() as *mut DataHandler,
        data1.op_deref(),
        UPDATE_WRITE_BARRIER,
    );
    if !maybe_data2.is_null() {
        // This value will go either to data2 or data3 slot depending on whether
        // data2 slot is already occupied by native context.
        if data_size == 1 {
            DataHandler::set_data2(
                handler.op_arrow().op_arrow().op_arrow() as *mut DataHandler,
                maybe_data2.op_deref(),
                UPDATE_WRITE_BARRIER,
            );
        } else {
            DataHandler::set_data3(
                handler.op_arrow().op_arrow().op_arrow() as *mut DataHandler,
                maybe_data2.op_deref(),
                UPDATE_WRITE_BARRIER,
            );
        }
        data_size = data_size.wrapping_add(1);
    }
    data_size
}

// Returns 0 if the validity cell check is enough to ensure that the
// prototype chain from |lookup_start_object_map| till |holder| did not change.
// If the |holder| is an empty handle then the full prototype chain is
// checked.
pub unsafe fn GetHandlerDataSize_LoadHandler(
    isolate: *mut Isolate,
    smi_handler: *mut Tagged_Smi,
    lookup_start_object_map: DirectHandle_Map,
    data1: MaybeObjectDirectHandle,
    maybe_data2: MaybeObjectDirectHandle,
) -> i32 {
    InitPrototypeChecksImpl_LoadHandler_0(
        isolate,
        DirectHandle_LoadHandler::new(),
        smi_handler,
        lookup_start_object_map,
        data1,
        maybe_data2,
    )
}

pub unsafe fn GetHandlerDataSize_StoreHandler(
    isolate: *mut Isolate,
    smi_handler: *mut Tagged_Smi,
    lookup_start_object_map: DirectHandle_Map,
    data1: MaybeObjectDirectHandle,
    maybe_data2: MaybeObjectDirectHandle,
) -> i32 {
    InitPrototypeChecksImpl_StoreHandler_0(
        isolate,
        DirectHandle_StoreHandler::new(),
        smi_handler,
        lookup_start_object_map,
        data1,
        maybe_data2,
    )
}

pub unsafe fn InitPrototypeChecks_LoadHandler(
    isolate: *mut Isolate,
    handler: DirectHandle_LoadHandler,
    lookup_start_object_map: DirectHandle_Map,
    data1: MaybeObjectDirectHandle,
    maybe_data2: MaybeObjectDirectHandle,
) {
    InitPrototypeChecksImpl_LoadHandler_1(
        isolate,
        handler,
        std::ptr::null_mut::<Tagged_Smi>(),
        lookup_start_object_map,
        data1,
        maybe_data2,
    );
}

pub unsafe fn InitPrototypeChecks_StoreHandler(
    isolate: *mut Isolate,
    handler: DirectHandle_StoreHandler,
    lookup_start_object_map: DirectHandle_Map,
    data1: MaybeObjectDirectHandle,
    maybe_data2: MaybeObjectDirectHandle,
) {
    InitPrototypeChecksImpl_StoreHandler_1(
        isolate,
        handler,
        std::ptr::null_mut::<Tagged_Smi>(),
        lookup_start_object_map,
        data1,
        maybe_data2,
    );
}

impl LoadHandler {
    // static
    pub unsafe fn LoadFromPrototype(
        isolate: *mut Isolate,
        lookup_start_object_map: DirectHandle_Map,
        holder: DirectHandle_JSReceiver,
        mut smi_handler: Tagged_Smi,
        maybe_data1: MaybeObjectDirectHandle,
        maybe_data2: MaybeObjectDirectHandle,
    ) -> Handle_LoadHandler {
        let mut data1 = MaybeObjectDirectHandle::new();
        if maybe_data1.is_null() {
            data1 = MaybeObjectDirectHandle::Weak(DirectHandle_Object::new_JSReceiver_DirectHandle_JSReceiver(holder));
        } else {
            data1 = maybe_data1;
        }
        let data_size =
            GetHandlerDataSize_LoadHandler(isolate, &raw mut smi_handler, lookup_start_object_map, data1, maybe_data2);
        let validity_cell =
            DirectHandle_Union_Smi_Cell::new_Union_Smi_Cell(Map::GetOrCreatePrototypeChainValidityCell(
                lookup_start_object_map,
                isolate,
                std::ptr::null_mut::<DirectHandle_PrototypeInfo>(),
            ));
        let handler = Factory::NewLoadHandler(Isolate::factory(isolate), data_size, allocation_type::kOld);
        DataHandler::set_smi_handler(handler.op_arrow().op_arrow() as *mut DataHandler, smi_handler);
        DataHandler::set_validity_cell(
            handler.op_arrow().op_arrow() as *mut DataHandler,
            validity_cell.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        InitPrototypeChecks_LoadHandler(
            isolate,
            direct_handle_LoadHandler_Handle(handler),
            lookup_start_object_map,
            data1,
            maybe_data2,
        );
        handler
    }

    pub unsafe fn LoadNonExistent_DirectHandle_Map(
        isolate: *mut Isolate,
        lookup_start_object_map: DirectHandle_Map,
    ) -> Handle_Object {
        let mut smi_handler =
            Smi::FromInt(base_BitField_Kind_0_4_7db43::encode(load_handler_kind::kNonExistent) as i32);
        let data1 = MaybeObjectDirectHandle::new_DirectHandle_Object(DirectHandle_Object::new_Null(
            FactoryBase_Factory::null_value(Isolate::factory(isolate) as *mut FactoryBase_Factory),
        ));
        let data_size = GetHandlerDataSize_LoadHandler(
            isolate,
            &raw mut smi_handler,
            lookup_start_object_map,
            data1,
            MaybeObjectDirectHandle::new(),
        );
        let mut prototype_info = DirectHandle_PrototypeInfo::new();
        let validity_cell = DirectHandle_Union_Smi_Cell::new_Union_Smi_Cell(
            Map::GetOrCreatePrototypeChainValidityCell(lookup_start_object_map, isolate, &raw mut prototype_info),
        );
        // Try to fetch cached handler if it was already created.
        let mut handler_index: i32 = 0;
        if validity_cell.op_deref().base.base.op_eq_1_usize(Map::kNoValidityCellSentinel.base) {
            // Lookup on lookup start object isn't supported in case of a simple smi
            // handler.
            if !BitField_bool_5_1::decode(smi_handler.value() as u32) {
                return Handle_Object::new_Smi(handle_Smi(smi_handler, isolate));
            }
            // Handlers with Smi validity cells are not cacheable.
            handler_index = -1;
        } else {
            // |smi_handler| already has do-access-check-on-lookup or lookup-on-receiver
            // bits set if necessary, so just use them in order to figure out the index
            // of the cached non-existent handler.
            let config: i32 = smi_handler.value();
            let non_default_mask: u32 = BitField_bool_4_1::kMask | BitField_bool_5_1::kMask;
            if (config as u32 & non_default_mask) != 0 {
                if (config as u32 & BitField_bool_5_1::kMask) != 0 {
                    handler_index = PrototypeInfo::kLoadNonExistentHandlerWithLookupOnReceiver as i32;
                } else {
                    // This is a less often used version, we don't cache it.
                    handler_index = -1;
                }
            } else {
                handler_index = PrototypeInfo::kLoadNonExistentHandlerDefault as i32;
            }
            if handler_index >= 0 {
                let maybe_handler =
                    PrototypeInfo::cached_handler(prototype_info.op_arrow().op_arrow().op_arrow(), handler_index);
                if !HeapObject::IsSmi_Union_Smi_LoadHandler(maybe_handler) {
                    let handler = Cast_LoadHandler_fe9d(maybe_handler, SourceLocation::CurrentIfDebug());
                    return Handle_Object::new_LoadHandler(handle_LoadHandler(handler, isolate));
                }
            }
        }
        let handler = Factory::NewLoadHandler(Isolate::factory(isolate), data_size, allocation_type::kOld);
        DataHandler::set_smi_handler(handler.op_arrow().op_arrow() as *mut DataHandler, smi_handler);
        DataHandler::set_validity_cell(
            handler.op_arrow().op_arrow() as *mut DataHandler,
            validity_cell.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        InitPrototypeChecks_LoadHandler(
            isolate,
            direct_handle_LoadHandler_Handle(handler),
            lookup_start_object_map,
            data1,
            MaybeObjectDirectHandle::new(),
        );
        if handler_index >= 0 {
            PrototypeInfo::set_cached_handler(
                prototype_info.op_arrow().op_arrow().op_arrow(),
                handler_index,
                Tagged_Union_Smi_LoadHandler::new_LoadHandler(handler.op_deref()),
                UPDATE_WRITE_BARRIER,
            );
        }
        Handle_Object::new_LoadHandler(handler)
    }

    // static
    pub unsafe fn LoadProxyFast(
        isolate: *mut Isolate,
        target_map: DirectHandle_Map,
        handler_map: DirectHandle_Map,
        get_smi_handler: DirectHandle_Smi,
        trap_method: DirectHandle_Object,
    ) -> Handle_LoadHandler {
        let smi_handler = Self::LoadProxy(isolate);
        let handler =
            Factory::NewLoadHandler(Isolate::factory(isolate), Self::kProxyDataFieldCount, allocation_type::kOld);
        DataHandler::set_smi_handler(handler.op_arrow().op_arrow() as *mut DataHandler, smi_handler.op_deref());
        DataHandler::set_validity_cell(
            handler.op_arrow().op_arrow() as *mut DataHandler,
            Tagged_Union_Smi_Cell::new_Smi(Map::kNoValidityCellSentinel),
            UPDATE_WRITE_BARRIER,
        );
        // data1: target map
        DataHandler::set_data1(
            handler.op_arrow().op_arrow() as *mut DataHandler,
            Tagged_MaybeObject::new_Weak_HeapObject(MakeWeak_HeapObject(Cast_HeapObject_Map_Tagged(
                target_map.op_deref(),
                SourceLocation::CurrentIfDebug(),
            ))),
            UPDATE_WRITE_BARRIER,
        );
        // LoadIC
        // data2: handler map
        DataHandler::set_data2(
            handler.op_arrow().op_arrow() as *mut DataHandler,
            Tagged_MaybeObject::new_Weak_HeapObject(MakeWeak_HeapObject(Cast_HeapObject_Map_Tagged(
                handler_map.op_deref(),
                SourceLocation::CurrentIfDebug(),
            ))),
            UPDATE_WRITE_BARRIER,
        );
        // data3: smi handler
        DataHandler::set_data3(
            handler.op_arrow().op_arrow() as *mut DataHandler,
            Tagged_MaybeObject::new_Smi(get_smi_handler.op_deref()),
            UPDATE_WRITE_BARRIER,
        );
        // CallIC
        // data4: trap method
        DataHandler::set_data4(
            handler.op_arrow().op_arrow() as *mut DataHandler,
            Tagged_MaybeObject::new_Weak_HeapObject(MakeWeak_HeapObject(Cast_HeapObject_Object_Tagged(
                trap_method.op_deref(),
                SourceLocation::CurrentIfDebug(),
            ))),
            UPDATE_WRITE_BARRIER,
        );
        // data5: counter
        DataHandler::set_data5(
            handler.op_arrow().op_arrow() as *mut DataHandler,
            Tagged_MaybeObject::new_Smi(Smi::zero()),
            UPDATE_WRITE_BARRIER,
        );
        handler
    }
}

impl DataHandler {
    // static
    pub unsafe fn AreEquivalent(a: *const MaybeObjectDirectHandle, b: *const MaybeObjectDirectHandle) -> bool {
        if (*a).is_identical_to(b) {
            return true;
        }
        if (*a).is_null() || (*b).is_null() {
            return false;
        }
        if LoadHandler::IsFastProxyHandler((*a).op_deref()) && LoadHandler::IsFastProxyHandler((*b).op_deref()) {
            let handler_a = Cast_DataHandler_HeapObject_Tagged(
                (*a).op_deref().base.GetHeapObjectAssumeStrong(),
                SourceLocation::CurrentIfDebug(),
            );
            let handler_b = Cast_DataHandler_HeapObject_Tagged(
                (*b).op_deref().base.GetHeapObjectAssumeStrong(),
                SourceLocation::CurrentIfDebug(),
            );
            // Compare all data fields except for the counter, which does not affect
            // the behavior of the handler. Update this when changing the layout of
            // fast proxy handlers (see LoadProxyFast above).
            return Self::data1(handler_a.op_arrow()).base.op_eq_0_usize(Self::data1(handler_b.op_arrow()).base)
                && Self::data2(handler_a.op_arrow()).base.op_eq_0_usize(Self::data2(handler_b.op_arrow()).base)
                && Self::data3(handler_a.op_arrow()).base.op_eq_0_usize(Self::data3(handler_b.op_arrow()).base)
                && Self::data4(handler_a.op_arrow()).base.op_eq_0_usize(Self::data4(handler_b.op_arrow()).base);
        }
        false
    }
}

impl LoadHandler {
    // static
    pub unsafe fn LoadInterceptorHolderIsLookupStartupObject(
        isolate: *mut Isolate,
        lookup_start_object_map: DirectHandle_Map,
        interceptor_info: DirectHandle_InterceptorInfo,
    ) -> Handle_LoadHandler {
        let mut smi_handler =
            Self::LoadInterceptor(InterceptorInfo::non_masking(interceptor_info.op_arrow().op_arrow().op_arrow()));
        let access_check_needed = Map::is_access_check_needed(lookup_start_object_map.op_arrow().op_arrow().op_arrow());
        // Enable access checks on the lookup start object if needed.
        smi_handler = SetBitFieldValue_BitField_bool_4_1(smi_handler, access_check_needed);
        let mut validity_cell = DirectHandle_Union_Smi_Cell::new();
        if access_check_needed || InterceptorInfo::non_masking(interceptor_info.op_arrow().op_arrow().op_arrow()) {
            // Validity cell in required for access check (it caches the respective
            // NativeContext) and it's required for the non-masking case to guard
            // against modifications of the whole prototype chain.
            validity_cell =
                DirectHandle_Union_Smi_Cell::new_Union_Smi_Cell(Map::GetOrCreatePrototypeChainValidityCell(
                    lookup_start_object_map,
                    isolate,
                    std::ptr::null_mut::<DirectHandle_PrototypeInfo>(),
                ));
        }
        let data_size: i32 = 2;
        let handler = Factory::NewLoadHandler(Isolate::factory(isolate), data_size, allocation_type::kOld);
        DataHandler::set_smi_handler(handler.op_arrow().op_arrow() as *mut DataHandler, smi_handler);
        DataHandler::set_validity_cell(
            handler.op_arrow().op_arrow() as *mut DataHandler,
            if validity_cell.is_null() {
                Tagged_Union_Smi_Cell::new_Smi(Map::kNoValidityCellSentinel)
            } else {
                validity_cell.op_deref()
            },
            UPDATE_WRITE_BARRIER,
        );
        DataHandler::set_data1(
            handler.op_arrow().op_arrow() as *mut DataHandler,
            Tagged_MaybeObject::new_Weak_Null(MakeWeak_ReadOnly_Null(
                ReadOnlyRoots::new_Isolate_ptr(isolate).null_value(),
            )),
            UPDATE_WRITE_BARRIER,
        );
        DataHandler::set_data2(
            handler.op_arrow().op_arrow() as *mut DataHandler,
            Tagged_MaybeObject::new_InterceptorInfo(interceptor_info.op_deref()),
            UPDATE_WRITE_BARRIER,
        );
        handler
    }

    // static
    pub unsafe fn GetKeyedAccessLoadMode(handler: Tagged_MaybeObject) -> KeyedAccessLoadMode {
        if HeapObject::IsSmi_MaybeObject(handler) {
            let raw_handler: i32 = handler.base.ToSmi().value();
            let kind = base_BitField_Kind_0_4_7db43::decode(raw_handler as u32);
            if kind == load_handler_kind::kElement || kind == load_handler_kind::kIndexedString {
                let handle_oob = BitField_bool_6_1::decode(raw_handler as u32);
                let handle_holes = BitField_bool_8_1::decode(raw_handler as u32);
                return CreateKeyedAccessLoadMode(handle_oob, handle_holes);
            }
        }
        keyed_access_load_mode::kInBounds
    }
}

impl StoreHandler {
    // static
    pub unsafe fn GetKeyedAccessStoreMode(handler: Tagged_MaybeObject) -> KeyedAccessStoreMode {
        if HeapObject::IsSmi_MaybeObject(handler) {
            let raw_handler: i32 = handler.base.ToSmi().value();
            let kind = base_BitField_Kind_0_4_09084::decode(raw_handler as u32);
            // All the handlers except the Slow Handler that use tshe
            // KeyedAccessStoreMode, compute it using KeyedAccessStoreModeForBuiltin
            // method. Hence if any other Handler get to this path, just return
            // KeyedAccessStoreMode::kInBounds.
            if kind != store_handler_kind::kSlow {
                return keyed_access_store_mode::kInBounds;
            }
            let store_mode = BitField_KeyedAccessStoreMode_6_2::decode(raw_handler as u32);
            return store_mode;
        }
        keyed_access_store_mode::kInBounds
    }

    // static
    pub unsafe fn StoreElementTransition(
        isolate: *mut Isolate,
        receiver_map: DirectHandle_Map,
        transition: DirectHandle_Map,
        store_mode: KeyedAccessStoreMode,
        prev_validity_cell: MaybeDirectHandle_Union_Smi_Cell,
    ) -> Handle_Object {
        let code = Self::ElementsTransitionAndStoreBuiltin(isolate, store_mode);
        let mut validity_cell = DirectHandle_Union_Smi_Cell::new();
        if !prev_validity_cell.ToHandle_Union_Smi_Cell(&raw mut validity_cell) {
            validity_cell =
                DirectHandle_Union_Smi_Cell::new_Union_Smi_Cell(Map::GetOrCreatePrototypeChainValidityCell(
                    receiver_map,
                    isolate,
                    std::ptr::null_mut::<DirectHandle_PrototypeInfo>(),
                ));
        }
        let handler = Factory::NewStoreHandler(Isolate::factory(isolate), 1);
        DataHandler::set_smi_handler_Tagged_Code(
            handler.op_arrow().op_arrow() as *mut DataHandler,
            code.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        DataHandler::set_validity_cell(
            handler.op_arrow().op_arrow() as *mut DataHandler,
            validity_cell.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        DataHandler::set_data1(
            handler.op_arrow().op_arrow() as *mut DataHandler,
            Tagged_MaybeObject::new_Weak_Map(MakeWeak_Map(transition.op_deref())),
            UPDATE_WRITE_BARRIER,
        );
        Handle_Object::new_StoreHandler(handler)
    }

    // static
    pub unsafe fn StoreOwnTransition(isolate: *mut Isolate, transition_map: Handle_Map) -> MaybeObjectHandle {
        let is_dictionary_map = Map::is_dictionary_map(transition_map.op_arrow().op_arrow());
        // StoreOwnTransition does not involve any prototype checks.
        if is_dictionary_map {
            let config = base_BitField_Kind_0_4_09084::encode(store_handler_kind::kNormal) as i32;
            MaybeObjectHandle::new_Tagged_Object_Isolate_ptr(
                Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(config).base),
                isolate,
            )
        } else {
            MaybeObjectHandle::Weak(Handle_Object::new_Map(transition_map))
        }
    }

    // static
    pub unsafe fn StoreTransition(isolate: *mut Isolate, transition_map: Handle_Map) -> MaybeObjectHandle {
        let is_dictionary_map = Map::is_dictionary_map(transition_map.op_arrow().op_arrow());
        // Get validity cell value if it is necessary for the handler.
        let mut validity_cell = DirectHandle_Union_Smi_Cell::new();
        if is_dictionary_map || !Map::IsPrototypeValidityCellValid(transition_map.op_arrow().op_arrow()) {
            validity_cell =
                DirectHandle_Union_Smi_Cell::new_Union_Smi_Cell(Map::GetOrCreatePrototypeChainValidityCell(
                    DirectHandle_Map::new_Map(transition_map),
                    isolate,
                    std::ptr::null_mut::<DirectHandle_PrototypeInfo>(),
                ));
        }
        if is_dictionary_map {
            let handler = Factory::NewStoreHandler(Isolate::factory(isolate), 0);
            // Store normal with enabled lookup on receiver.
            let config = (base_BitField_Kind_0_4_09084::encode(store_handler_kind::kNormal)
                | BitField_bool_5_1::encode(true)) as i32;
            DataHandler::set_smi_handler(handler.op_arrow().op_arrow() as *mut DataHandler, Smi::FromInt(config));
            DataHandler::set_validity_cell(
                handler.op_arrow().op_arrow() as *mut DataHandler,
                validity_cell.op_deref(),
                UPDATE_WRITE_BARRIER,
            );
            MaybeObjectHandle::new_Handle_Object(Handle_Object::new_StoreHandler(handler))
        } else {
            // Ensure the transition map contains a valid prototype validity cell.
            if !validity_cell.is_null() {
                Map::set_prototype_validity_cell(
                    transition_map.op_arrow().op_arrow(),
                    validity_cell.op_deref(),
                    kRelaxedStore,
                    UPDATE_WRITE_BARRIER,
                );
            }
            MaybeObjectHandle::Weak(Handle_Object::new_Map(transition_map))
        }
    }

    // static
    pub unsafe fn StoreThroughPrototype(
        isolate: *mut Isolate,
        receiver_map: DirectHandle_Map,
        holder: DirectHandle_JSReceiver,
        mut smi_handler: Tagged_Smi,
        maybe_data1: MaybeObjectDirectHandle,
        maybe_data2: MaybeObjectDirectHandle,
    ) -> Handle_Object {
        let mut data1 = MaybeObjectDirectHandle::new();
        if maybe_data1.is_null() {
            data1 = MaybeObjectDirectHandle::Weak(DirectHandle_Object::new_JSReceiver_DirectHandle_JSReceiver(holder));
        } else {
            data1 = maybe_data1;
        }
        let data_size =
            GetHandlerDataSize_StoreHandler(isolate, &raw mut smi_handler, receiver_map, data1, maybe_data2);
        let validity_cell =
            DirectHandle_Union_Smi_Cell::new_Union_Smi_Cell(Map::GetOrCreatePrototypeChainValidityCell(
                receiver_map,
                isolate,
                std::ptr::null_mut::<DirectHandle_PrototypeInfo>(),
            ));
        let handler = Factory::NewStoreHandler(Isolate::factory(isolate), data_size);
        DataHandler::set_smi_handler(handler.op_arrow().op_arrow() as *mut DataHandler, smi_handler);
        DataHandler::set_validity_cell(
            handler.op_arrow().op_arrow() as *mut DataHandler,
            validity_cell.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        InitPrototypeChecks_StoreHandler(
            isolate,
            direct_handle_StoreHandler_Handle(handler),
            receiver_map,
            data1,
            maybe_data2,
        );
        Handle_Object::new_StoreHandler(handler)
    }

    // static
    pub unsafe fn StoreInterceptorHolderIsReceiver(
        isolate: *mut Isolate,
        lookup_start_object_map: DirectHandle_Map,
        interceptor_info: DirectHandle_InterceptorInfo,
    ) -> Handle_StoreHandler {
        let mut smi_handler =
            Self::StoreInterceptor(InterceptorInfo::non_masking(interceptor_info.op_arrow().op_arrow().op_arrow()));
        let access_check_needed = Map::is_access_check_needed(lookup_start_object_map.op_arrow().op_arrow().op_arrow());
        // Enable access checks on the lookup start object if needed.
        smi_handler = SetBitFieldValue_BitField_bool_4_1(smi_handler, access_check_needed);
        let mut validity_cell = DirectHandle_Union_Smi_Cell::new();
        if access_check_needed || InterceptorInfo::non_masking(interceptor_info.op_arrow().op_arrow().op_arrow()) {
            // Validity cell in required for access check (it caches the respective
            // NativeContext) and it's required for the non-masking case to guard
            // against modifications of the whole prototype chain.
            validity_cell =
                DirectHandle_Union_Smi_Cell::new_Union_Smi_Cell(Map::GetOrCreatePrototypeChainValidityCell(
                    lookup_start_object_map,
                    isolate,
                    std::ptr::null_mut::<DirectHandle_PrototypeInfo>(),
                ));
        }
        let data_size: i32 = 2;
        let handler = Factory::NewStoreHandler(Isolate::factory(isolate), data_size);
        DataHandler::set_smi_handler(handler.op_arrow().op_arrow() as *mut DataHandler, smi_handler);
        DataHandler::set_validity_cell(
            handler.op_arrow().op_arrow() as *mut DataHandler,
            if validity_cell.is_null() {
                Tagged_Union_Smi_Cell::new_Smi(Map::kNoValidityCellSentinel)
            } else {
                validity_cell.op_deref()
            },
            UPDATE_WRITE_BARRIER,
        );
        DataHandler::set_data1(
            handler.op_arrow().op_arrow() as *mut DataHandler,
            Tagged_MaybeObject::new_Weak_Null(MakeWeak_ReadOnly_Null(
                ReadOnlyRoots::new_Isolate_ptr(isolate).null_value(),
            )),
            UPDATE_WRITE_BARRIER,
        );
        DataHandler::set_data2(
            handler.op_arrow().op_arrow() as *mut DataHandler,
            Tagged_MaybeObject::new_InterceptorInfo(interceptor_info.op_deref()),
            UPDATE_WRITE_BARRIER,
        );
        handler
    }

    // static
    pub unsafe fn StoreProxy_Isolate_ptr_DirectHandle_Map_Handle_JSProxy_Dir(
        isolate: *mut Isolate,
        receiver_map: DirectHandle_Map,
        proxy: Handle_JSProxy,
        receiver: DirectHandle_JSReceiver,
    ) -> Handle_Object {
        let smi_handler = Self::StoreProxy_Isolate_ptr(isolate);
        if receiver.is_identical_to_JSProxy(proxy) {
            return Handle_Object::new_Smi(smi_handler);
        }
        Self::StoreThroughPrototype(
            isolate,
            receiver_map,
            DirectHandle_JSReceiver::new_JSProxy(proxy),
            smi_handler.op_deref(),
            MaybeObjectDirectHandle::Weak(DirectHandle_Object::new_JSProxy(proxy)),
            MaybeObjectDirectHandle::new(),
        )
    }
}

impl LoadHandler {
    pub unsafe fn CanHandleHolderNotLookupStart(handler: Tagged_Object) -> bool {
        if HeapObject::IsSmi_Object(handler) {
            let kind = base_BitField_Kind_0_4_7db43::decode(handler.base.ToSmi().value() as u32);
            return kind == load_handler_kind::kSlow || kind == load_handler_kind::kNonExistent;
        }
        IsLoadHandler(handler)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadHandler {
    pub base: DataHandler,
}

pub type LoadHandler_Kind = i32;
pub mod load_handler_kind {
    pub const kElement: i32 = 0;
    pub const kElementWithTransition: i32 = 1;
    pub const kIndexedString: i32 = 2;
    pub const kNormal: i32 = 3;
    pub const kGlobal: i32 = 4;
    pub const kField: i32 = 5;
    pub const kConstantFromPrototype: i32 = 6;
    pub const kAccessorFromPrototype: i32 = 7;
    pub const kNativeDataProperty: i32 = 8;
    pub const kApiGetter: i32 = 9;
    pub const kInterceptor: i32 = 10;
    pub const kSlow: i32 = 11;
    pub const kProxy: i32 = 12;
    pub const kNonExistent: i32 = 13;
    pub const kModuleExport: i32 = 14;
    pub const kGeneric: i32 = 15;
}

impl LoadHandler {
    // Fake descriptor indices for kField access to the magic length field on
    // arrays.
    // TODO(leszeks): This is a bit hacky, maybe we should just have a different
    // handler for these.
    pub const kArrayLengthFieldDescriptorIndex: u32 = BitField_u32_19_11::kMax - 1;

    // ProxyIC
    pub const kProxyTargetMapDataIndex: i32 = 1;

    // Inner LoadIC
    pub const kProxyHandlerMapDataIndex: i32 = 2;

    pub const kProxyGetSmiHandlerDataIndex: i32 = 3;

    // Inner CallIC
    pub const kProxyTrapMethodDataIndex: i32 = 4;

    pub const kProxyCounterDataIndex: i32 = 5;

    // Size
    pub const kProxyDataFieldCount: i32 = 5;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreHandler {
    pub base: DataHandler,
}

pub type StoreHandler_Kind = i32;
pub mod store_handler_kind {
    pub const kField: i32 = 0;
    pub const kConstField: i32 = 1;
    pub const kAccessorFromPrototype: i32 = 2;
    pub const kNativeDataProperty: i32 = 3;
    pub const kApiSetter: i32 = 4;
    pub const kGlobalProxy: i32 = 5;
    pub const kNormal: i32 = 6;
    pub const kInterceptor: i32 = 7;
    pub const kSlow: i32 = 8;
    pub const kProxy: i32 = 9;
    pub const kGeneric: i32 = 10;
    pub const kKindsNumber: i32 = 11;
}
