// Copyright 2016 the V8 project authors. All rights reserved.
// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ic/handler-configuration-inl.h, src/ic/handler-configuration.cc, src/ic/handler-configuration.h

use crate::builtin_definitions::builtin;
use crate::include::v8_source_location::SourceLocation;
use crate::src::base::bit_field::{
    BitField, BitField_ElementsKind_9_8, BitField_KeyedAccessStoreMode_6_2, BitField_Kind_0_4, BitField_Kind_17_3,
    BitField_bool_16_1, BitField_bool_17_1, BitField_bool_18_1, BitField_bool_4_1, BitField_bool_5_1,
    BitField_bool_6_1, BitField_bool_7_1, BitField_bool_8_1, BitField_u32_19_11, BitField_u32_20_11, BitField_u32_6_10,
    BitField_u32_6_11, BitField_u32_6_25, BitField_u32_7_23, base_kShift_0b8df, base_kShift_148a0, base_kShift_185f4,
    base_kShift_195f7, base_kShift_1b599, base_kShift_20d63, base_kShift_21828, base_kShift_28f21, base_kShift_2d3a5,
    base_kShift_45334, base_kShift_55e82, base_kShift_aba77,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::builtins::builtins::Builtins;
use crate::src::common::globals::{
    CreateKeyedAccessLoadMode, KeyedAccessLoadMode, KeyedAccessStoreMode, LoadModeHandlesHoles, LoadModeHandlesOOB,
    allocation_type, kRelaxedStore, keyed_access_load_mode, keyed_access_store_mode,
};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandle, DirectHandle_Union_Smi_Cell, Handle, direct_handle, direct_handle_Smi, handle_Smi,
    internal_handle_T_Isolate_ptr_72_3c72b,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle_Union_Smi_Cell, MaybeObjectDirectHandle, MaybeObjectHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::api_callbacks::InterceptorInfo;
use crate::src::objects::casting::{
    Cast_HeapObject_Object_Tagged, TryCast_DataHandler_HeapObject_Tagged, internal_Cast_T_SourceLocation_520_00f89,
    internal_Cast_T_SourceLocation_520_7b03b, internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15,
};
use crate::src::objects::code::Code;
use crate::src::objects::data_handler::DataHandler;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::heap_object::{HeapObject, IsLoadHandler};
use crate::src::objects::instance_type::IsJSGlobalObjectMap;
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::map::{IsPrimitiveMap, Map};
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball::Null;
use crate::src::objects::property_details::{PropertyConstness, Representation, property_constness};
use crate::src::objects::prototype_info::PrototypeInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{
    MakeWeak, MakeWeak_HeapObject, MakeWeak_ReadOnly_Null, Tagged_HeapObject, Tagged_MaybeObject, Tagged_Object,
    Tagged_Smi, Tagged_Union_Smi_Cell, Tagged_Union_Smi_LoadHandler, internal_Tagged_c3d49,
};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::internal_Union_e13b5;
use crate::src::roots::roots::ReadOnlyRoots;

impl LoadHandler {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    /// Decodes kind from Smi-handler.
    #[inline]
    pub unsafe fn GetHandlerKind(smi_handler: Tagged_Smi) -> LoadHandler_Kind {
        BitField_Kind_0_4::base_decode_u32_94e85::<{ BitField_Kind_0_4::base_kMask_cbb72 }, { base_kShift_185f4 }>(
            smi_handler.value() as u32,
        )
    }

    /// Creates a Smi-handler for loading a property from a dictionary.
    #[inline]
    pub unsafe fn LoadNormal(isolate: *mut Isolate, entry: InternalIndex, is_data_property: bool) -> Handle<Smi> {
        let mut encoding = BitField_Kind_0_4::base_encode_T_645d9::<{ base_kShift_185f4 }>(load_handler_kind::kNormal);
        encoding = BitField_bool_6_1::update_u32_bool::<{ BitField_bool_6_1::base_kMask_f0941 }, { base_kShift_1b599 }>(
            encoding,
            is_data_property,
        );
        encoding = if entry.is_found() && entry.as_uint32() < BitField_u32_7_23::base_kMax_377b5 {
            BitField_u32_7_23::update_u32_u32::<
                { BitField_u32_7_23::base_kMask_b6bd9 },
                { BitField_u32_7_23::base_kMax_377b5 },
                { base_kShift_0b8df },
            >(encoding, entry.as_uint32())
        } else {
            BitField_u32_7_23::update_u32_u32::<
                { BitField_u32_7_23::base_kMask_b6bd9 },
                { BitField_u32_7_23::base_kMax_377b5 },
                { base_kShift_0b8df },
            >(encoding, BitField_u32_7_23::base_kMax_377b5)
        };
        handle_Smi(Smi::FromInt(encoding as i32), isolate)
    }

    /// Creates a Smi-handler for loading a property from a global object.
    #[inline]
    pub unsafe fn LoadGlobal(isolate: *mut Isolate) -> Handle<Smi> {
        let config = BitField_Kind_0_4::base_encode_T_645d9::<{ base_kShift_185f4 }>(load_handler_kind::kGlobal) as i32;
        handle_Smi(Smi::FromInt(config), isolate)
    }

    /// Creates a Smi-handler for loading a property from an object with an
    /// interceptor. Works only as a part of full handler (LoadFromPrototype(..)
    /// or LoadInterceptorHolderIsLookupStartupObject(..)).
    #[inline]
    pub unsafe fn LoadInterceptor(non_masking: bool) -> Tagged_Smi {
        let config = (BitField_Kind_0_4::base_encode_T_645d9::<{ base_kShift_185f4 }>(load_handler_kind::kInterceptor)
            | BitField_bool_6_1::base_encode_bool_2f93b::<{ base_kShift_1b599 }>(non_masking))
            as i32;
        Smi::FromInt(config)
    }

    /// Creates a Smi-handler for loading a property from an object.
    /// Runtime call.
    #[inline]
    pub unsafe fn LoadSlow(isolate: *mut Isolate) -> Handle<Smi> {
        let config = BitField_Kind_0_4::base_encode_T_645d9::<{ base_kShift_185f4 }>(load_handler_kind::kSlow) as i32;
        handle_Smi(Smi::FromInt(config), isolate)
    }

    /// Generic stub.
    #[inline]
    pub unsafe fn LoadGeneric_Isolate_ptr(isolate: *mut Isolate) -> Handle<Smi> {
        handle_Smi(Self::LoadGeneric(), isolate)
    }

    #[inline]
    pub unsafe fn LoadGeneric() -> Tagged_Smi {
        Smi::FromInt(BitField_Kind_0_4::base_encode_T_645d9::<{ base_kShift_185f4 }>(load_handler_kind::kGeneric) as i32)
    }

    /// Creates a Smi-handler for loading a field from fast object.
    #[inline]
    pub unsafe fn LoadField(
        isolate: *mut Isolate,
        field_index: FieldIndex,
        descriptor_index: InternalIndex,
    ) -> Handle<Smi> {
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
    ) -> Handle<Smi> {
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
        let mut config = (BitField_Kind_0_4::base_encode_T_645d9::<{ base_kShift_185f4 }>(load_handler_kind::kField)
            | BitField_bool_17_1::base_encode_bool_2f93b::<{ base_kShift_45334 }>(is_in_object)
            | BitField_bool_18_1::base_encode_bool_2f93b::<{ base_kShift_28f21 }>(is_double)
            | BitField_u32_6_11::base_encode_u32_83011::<{ BitField_u32_6_11::base_kMax_8d940 }, { base_kShift_1b599 }>(
                offset_in_words as u32,
            )) as i32;
        if descriptor_index.is_found() {
            config |= BitField_u32_19_11::base_encode_u32_83011::<
                { BitField_u32_19_11::base_kMax_65802 },
                { base_kShift_55e82 },
            >(descriptor_index.as_int() as u32) as i32;
        }
        Smi::From31BitPattern(config)
    }

    /// Creates a Smi-handler for loading a cached constant from fast
    /// prototype object.
    #[inline]
    pub unsafe fn LoadConstantFromPrototype(isolate: *mut Isolate) -> Handle<Smi> {
        let config =
            BitField_Kind_0_4::base_encode_T_645d9::<{ base_kShift_185f4 }>(load_handler_kind::kConstantFromPrototype)
                as i32;
        handle_Smi(Smi::FromInt(config), isolate)
    }

    /// Creates a Smi-handler for calling a getter on a fast object.
    #[inline]
    pub unsafe fn LoadAccessorFromPrototype(isolate: *mut Isolate) -> DirectHandle<Smi> {
        let config =
            BitField_Kind_0_4::base_encode_T_645d9::<{ base_kShift_185f4 }>(load_handler_kind::kAccessorFromPrototype)
                as i32;
        direct_handle_Smi(Smi::FromInt(config), isolate)
    }

    /// Creates a Smi-handler for calling a getter on a proxy.
    #[inline]
    pub unsafe fn LoadProxy(isolate: *mut Isolate) -> Handle<Smi> {
        let config = BitField_Kind_0_4::base_encode_T_645d9::<{ base_kShift_185f4 }>(load_handler_kind::kProxy) as i32;
        handle_Smi(Smi::FromInt(config), isolate)
    }

    #[inline]
    pub unsafe fn IsFastProxyHandler(handler: Tagged_MaybeObject) -> bool {
        let mut heap_object = Tagged_HeapObject::new();
        if !handler
            .base
            .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                &raw mut heap_object,
            )
        {
            return false;
        }
        let mut data_handler = <internal_Tagged_c3d49<DataHandler>>::new();
        if TryCast_DataHandler_HeapObject_Tagged(heap_object, &raw mut data_handler) {
            if DataHandler::data_field_count(data_handler.op_arrow()) != Self::kProxyDataFieldCount {
                return false;
            }
            return true;
        }
        false
    }

    /// Creates a Smi-handler for loading a native data property from fast object.
    #[inline]
    pub unsafe fn LoadNativeDataProperty(isolate: *mut Isolate, descriptor: InternalIndex) -> Handle<Smi> {
        let config =
            (BitField_Kind_0_4::base_encode_T_645d9::<{ base_kShift_185f4 }>(load_handler_kind::kNativeDataProperty)
                | BitField_u32_6_10::base_encode_u32_83011::<
                    { BitField_u32_6_10::base_kMax_c6104 },
                    { base_kShift_1b599 },
                >(descriptor.as_int() as u32)) as i32;
        handle_Smi(Smi::FromInt(config), isolate)
    }

    /// Creates a Smi-handler for calling a native getter on a fast object.
    #[inline]
    pub unsafe fn LoadApiGetter(isolate: *mut Isolate) -> Handle<Smi> {
        let config =
            BitField_Kind_0_4::base_encode_T_645d9::<{ base_kShift_185f4 }>(load_handler_kind::kApiGetter) as i32;
        handle_Smi(Smi::FromInt(config), isolate)
    }

    /// Creates a Smi-handler for loading a Module export.
    /// |index| is the index to the "value" slot in the Module's "exports"
    /// dictionary.
    #[inline]
    pub unsafe fn LoadModuleExport(isolate: *mut Isolate, index: i32) -> Handle<Smi> {
        let config = (BitField_Kind_0_4::base_encode_T_645d9::<{ base_kShift_185f4 }>(load_handler_kind::kModuleExport)
            | BitField_u32_6_25::base_encode_u32_83011::<{ BitField_u32_6_25::base_kMax_37b64 }, { base_kShift_1b599 }>(
                index as u32,
            )) as i32;
        handle_Smi(Smi::FromInt(config), isolate)
    }

    /// Creates a Smi-handler for loading a non-existent property. Works only as
    /// a part of prototype chain check.
    #[inline]
    pub unsafe fn LoadNonExistent(isolate: *mut Isolate) -> Handle<Smi> {
        let config =
            BitField_Kind_0_4::base_encode_T_645d9::<{ base_kShift_185f4 }>(load_handler_kind::kNonExistent) as i32;
        handle_Smi(Smi::FromInt(config), isolate)
    }

    /// Creates a Smi-handler for loading an element.
    #[inline]
    pub unsafe fn LoadElement(
        isolate: *mut Isolate,
        elements_kind: ElementsKind,
        is_js_array: bool,
        load_mode: KeyedAccessLoadMode,
    ) -> Handle<Smi> {
        let config = (BitField_Kind_0_4::base_encode_T_645d9::<{ base_kShift_185f4 }>(load_handler_kind::kElement)
            | BitField_bool_6_1::base_encode_bool_2f93b::<{ base_kShift_1b599 }>(LoadModeHandlesOOB(load_mode))
            | BitField_ElementsKind_9_8::base_encode_T_32665::<{ base_kShift_2d3a5 }>(elements_kind)
            | BitField_bool_8_1::base_encode_bool_2f93b::<{ base_kShift_20d63 }>(LoadModeHandlesHoles(load_mode))
            | BitField_bool_7_1::base_encode_bool_2f93b::<{ base_kShift_0b8df }>(is_js_array))
            as i32;
        handle_Smi(Smi::FromInt(config), isolate)
    }

    #[inline]
    pub unsafe fn TransitionAndLoadElement(
        isolate: *mut Isolate,
        kind_after_transition: ElementsKind,
        load_mode: KeyedAccessLoadMode,
    ) -> Handle<Smi> {
        let config =
            (BitField_Kind_0_4::base_encode_T_645d9::<{ base_kShift_185f4 }>(load_handler_kind::kElementWithTransition)
                | BitField_bool_6_1::base_encode_bool_2f93b::<{ base_kShift_1b599 }>(LoadModeHandlesOOB(load_mode))
                | BitField_ElementsKind_9_8::base_encode_T_32665::<{ base_kShift_2d3a5 }>(kind_after_transition)
                | BitField_bool_8_1::base_encode_bool_2f93b::<{ base_kShift_20d63 }>(LoadModeHandlesHoles(load_mode))
                | BitField_bool_7_1::base_encode_bool_2f93b::<{ base_kShift_0b8df }>(true)) as i32;
        handle_Smi(Smi::FromInt(config), isolate)
    }

    /// Creates a Smi-handler for loading from a String.
    #[inline]
    pub unsafe fn LoadIndexedString(isolate: *mut Isolate, load_mode: KeyedAccessLoadMode) -> Handle<Smi> {
        let config =
            (BitField_Kind_0_4::base_encode_T_645d9::<{ base_kShift_185f4 }>(load_handler_kind::kIndexedString)
                | BitField_bool_6_1::base_encode_bool_2f93b::<{ base_kShift_1b599 }>(LoadModeHandlesOOB(load_mode)))
                as i32;
        handle_Smi(Smi::FromInt(config), isolate)
    }
}

impl StoreHandler {
    /// Creates a Smi-handler for storing a property to a global proxy object.
    #[inline]
    pub unsafe fn StoreGlobalProxy(isolate: *mut Isolate) -> DirectHandle<Smi> {
        let config =
            BitField_Kind_0_4::base_encode_T_645d9::<{ base_kShift_185f4 }>(store_handler_kind::kGlobalProxy) as i32;
        direct_handle_Smi(Smi::FromInt(config), isolate)
    }

    /// Creates a Smi-handler for storing a property to a slow object.
    #[inline]
    pub unsafe fn StoreNormal(isolate: *mut Isolate) -> Handle<Smi> {
        let config =
            BitField_Kind_0_4::base_encode_T_645d9::<{ base_kShift_185f4 }>(store_handler_kind::kNormal) as i32;
        handle_Smi(Smi::FromInt(config), isolate)
    }

    /// Creates a Smi-handler for storing a property to an object with an
    /// interceptor. Works only as a part of full handler
    /// (StoreThroughPrototype(..) or StoreInterceptorHolderIsReceiver(..)).
    #[inline]
    pub unsafe fn StoreInterceptor(non_masking: bool) -> Tagged_Smi {
        let config = (BitField_Kind_0_4::base_encode_T_645d9::<{ base_kShift_185f4 }>(store_handler_kind::kInterceptor)
            | BitField_bool_6_1::base_encode_bool_2f93b::<{ base_kShift_1b599 }>(non_masking))
            as i32;
        Smi::FromInt(config)
    }

    #[inline]
    pub unsafe fn StoreSloppyArgumentsBuiltin(isolate: *mut Isolate, mode: KeyedAccessStoreMode) -> Handle<Code> {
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
    pub unsafe fn StoreFastElementBuiltin(isolate: *mut Isolate, mode: KeyedAccessStoreMode) -> Handle<Code> {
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
    ) -> DirectHandle<Code> {
        match mode {
            keyed_access_store_mode::kInBounds => DirectHandle::<Code>::internal_new_T_674_f08ef(
                Builtins::code_handle(Isolate::builtins(isolate), builtin::ElementsTransitionAndStore_InBounds),
            ),
            keyed_access_store_mode::kGrowAndHandleCOW => {
                DirectHandle::<Code>::internal_new_T_674_f08ef(Builtins::code_handle(
                    Isolate::builtins(isolate),
                    builtin::ElementsTransitionAndStore_NoTransitionGrowAndHandleCOW,
                ))
            }
            keyed_access_store_mode::kIgnoreTypedArrayOOB => {
                DirectHandle::<Code>::internal_new_T_674_f08ef(Builtins::code_handle(
                    Isolate::builtins(isolate),
                    builtin::ElementsTransitionAndStore_NoTransitionIgnoreTypedArrayOOB,
                ))
            }
            keyed_access_store_mode::kHandleCOW => {
                DirectHandle::<Code>::internal_new_T_674_f08ef(Builtins::code_handle(
                    Isolate::builtins(isolate),
                    builtin::ElementsTransitionAndStore_NoTransitionHandleCOW,
                ))
            }
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    /// Creates a Smi-handler for storing a property.
    /// "Slow" calls the runtime, "Generic" uses the generic KeyedStore builtin.
    #[inline]
    pub unsafe fn StoreSlow(store_mode: KeyedAccessStoreMode) -> Tagged_Smi {
        let config = (BitField_Kind_0_4::base_encode_T_645d9::<{ base_kShift_185f4 }>(store_handler_kind::kSlow)
            | BitField_KeyedAccessStoreMode_6_2::base_encode_T_32665::<{ base_kShift_1b599 }>(store_mode))
            as i32;
        Smi::FromInt(config)
    }

    #[inline]
    pub unsafe fn StoreSlow_Isolate_ptr(isolate: *mut Isolate, store_mode: KeyedAccessStoreMode) -> Handle<Smi> {
        handle_Smi(Self::StoreSlow(store_mode), isolate)
    }

    #[inline]
    pub unsafe fn StoreGeneric_Isolate_ptr(isolate: *mut Isolate) -> Handle<Smi> {
        handle_Smi(Self::StoreGeneric(), isolate)
    }

    #[inline]
    pub unsafe fn StoreGeneric() -> Tagged_Smi {
        Smi::FromInt(
            BitField_Kind_0_4::base_encode_T_645d9::<{ base_kShift_185f4 }>(store_handler_kind::kGeneric) as i32
        )
    }

    /// Creates a Smi-handler for storing a property on a proxy.
    #[inline]
    pub unsafe fn StoreProxy_Isolate_ptr(isolate: *mut Isolate) -> Handle<Smi> {
        handle_Smi(Self::StoreProxy(), isolate)
    }

    #[inline]
    pub unsafe fn StoreProxy() -> Tagged_Smi {
        let config = BitField_Kind_0_4::base_encode_T_645d9::<{ base_kShift_185f4 }>(store_handler_kind::kProxy) as i32;
        Smi::FromInt(config)
    }

    #[inline]
    pub unsafe fn StoreField(
        isolate: *mut Isolate,
        kind: StoreHandler_Kind,
        descriptor: InternalIndex,
        field_index: FieldIndex,
        representation: Representation,
    ) -> Handle<Smi> {
        let config = (BitField_Kind_0_4::base_encode_T_645d9::<{ base_kShift_185f4 }>(kind)
            | BitField_bool_16_1::base_encode_bool_2f93b::<{ base_kShift_21828 }>(field_index.is_inobject())
            | BitField_Kind_17_3::base_encode_T_ab1f7::<{ base_kShift_45334 }>(representation.kind())
            | BitField_u32_6_10::base_encode_u32_83011::<{ BitField_u32_6_10::base_kMax_c6104 }, { base_kShift_1b599 }>(
                descriptor.as_int() as u32,
            )
            | BitField_u32_20_11::base_encode_u32_83011::<{ BitField_u32_20_11::base_kMax_694ef }, { base_kShift_195f7 }>(
                field_index.offset_in_words() as u32,
            )) as i32;
        handle_Smi(Smi::FromInt(config), isolate)
    }

    /// Creates a Smi-handler for storing a field to fast object.
    #[inline]
    pub unsafe fn StoreField_InternalIndex(
        isolate: *mut Isolate,
        descriptor: InternalIndex,
        field_index: FieldIndex,
        constness: PropertyConstness,
        representation: Representation,
    ) -> Handle<Smi> {
        let kind: StoreHandler_Kind = if constness == property_constness::kMutable {
            store_handler_kind::kField
        } else {
            store_handler_kind::kConstField
        };
        Self::StoreField(isolate, kind, descriptor, field_index, representation)
    }

    /// Creates a Smi-handler for storing a native data property on a fast object.
    #[inline]
    pub unsafe fn StoreNativeDataProperty(isolate: *mut Isolate, descriptor: InternalIndex) -> Handle<Smi> {
        let config =
            (BitField_Kind_0_4::base_encode_T_645d9::<{ base_kShift_185f4 }>(store_handler_kind::kNativeDataProperty)
                | BitField_u32_6_10::base_encode_u32_83011::<
                    { BitField_u32_6_10::base_kMax_c6104 },
                    { base_kShift_1b599 },
                >(descriptor.as_int() as u32)) as i32;
        handle_Smi(Smi::FromInt(config), isolate)
    }

    /// Creates a Smi-handler for calling a setter on a fast object.
    #[inline]
    pub unsafe fn StoreAccessorFromPrototype(isolate: *mut Isolate) -> DirectHandle<Smi> {
        let config =
            BitField_Kind_0_4::base_encode_T_645d9::<{ base_kShift_185f4 }>(store_handler_kind::kAccessorFromPrototype)
                as i32;
        direct_handle_Smi(Smi::FromInt(config), isolate)
    }

    /// Creates a Smi-handler for calling a native setter on a fast object.
    #[inline]
    pub unsafe fn StoreApiSetter(isolate: *mut Isolate) -> DirectHandle<Smi> {
        let config =
            BitField_Kind_0_4::base_encode_T_645d9::<{ base_kShift_185f4 }>(store_handler_kind::kApiSetter) as i32;
        direct_handle_Smi(Smi::FromInt(config), isolate)
    }
}

#[inline]
pub unsafe fn SetBitFieldValue<const N: i32, const M: u32, const K: i32>(
    smi_handler: Tagged_Smi,
    value: bool,
) -> Tagged_Smi {
    let mut config = smi_handler.value();
    config = <BitField<bool, N, 1>>::update_u32_bool::<M, K>(config as u32, value) as i32;
    Smi::FromInt(config)
}

/// TODO(ishell): Remove templatezation once we move common bits from
/// Load/StoreHandler to the base class.
pub unsafe fn local_InitPrototypeChecksImpl_Isolate_ptr_T_Tagged_Smi_ptr_DirectHandle_Map_M_a1577<ICHandler: Copy>(
    isolate: *mut Isolate,
    handler: DirectHandle<ICHandler>,
    smi_handler: *mut Tagged_Smi,
    lookup_start_object_map: DirectHandle<Map>,
    data1: MaybeObjectDirectHandle,
    maybe_data2: MaybeObjectDirectHandle,
) -> i32 {
    let mut data_size: i32 = 1;
    // Holder-is-lookup-start-object case itself does not add entries unless
    // there is an optional data2 value provided.

    if IsPrimitiveMap(lookup_start_object_map.internal_op_deref_const_6bcd5())
        || Map::is_access_check_needed(lookup_start_object_map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
    {
        // The validity cell check for primitive and global proxy receivers does
        // not guarantee that certain native context ever had access to other
        // native context. However, a handler created for one native context could
        // be used in another native context through the megamorphic stub cache.
        // So we record the original native context to which this handler
        // corresponds in the validity cell.
        // Enable access checks on the lookup start object.
        *smi_handler =
            SetBitFieldValue::<4, { BitField_bool_4_1::base_kMask_3af7d }, { base_kShift_148a0 }>(*smi_handler, true);
    } else if Map::is_dictionary_map(lookup_start_object_map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        && !IsJSGlobalObjectMap(lookup_start_object_map.internal_op_deref_const_6bcd5())
    {
        // Enable lookup on lookup start object.
        *smi_handler =
            SetBitFieldValue::<5, { BitField_bool_5_1::base_kMask_1b288 }, { base_kShift_aba77 }>(*smi_handler, true);
    }
    if !maybe_data2.is_null() {
        data_size = data_size.wrapping_add(1);
    }
    data_size
}

pub unsafe fn local_InitPrototypeChecksImpl_Isolate_ptr_T_Tagged_Smi_ptr_DirectHandle_Map_M_64047<ICHandler: Copy>(
    isolate: *mut Isolate,
    handler: DirectHandle<ICHandler>,
    smi_handler: *mut Tagged_Smi,
    lookup_start_object_map: DirectHandle<Map>,
    data1: MaybeObjectDirectHandle,
    maybe_data2: MaybeObjectDirectHandle,
) -> i32 {
    let mut data_size: i32 = 1;
    // Holder-is-lookup-start-object case itself does not add entries unless
    // there is an optional data2 value provided.

    if IsPrimitiveMap(lookup_start_object_map.internal_op_deref_const_6bcd5())
        || Map::is_access_check_needed(lookup_start_object_map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
    {
        // The validity cell check for primitive and global proxy receivers does
        // not guarantee that certain native context ever had access to other
        // native context. However, a handler created for one native context could
        // be used in another native context through the megamorphic stub cache.
        // So we record the original native context to which this handler
        // corresponds in the validity cell.
    } else if Map::is_dictionary_map(lookup_start_object_map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        && !IsJSGlobalObjectMap(lookup_start_object_map.internal_op_deref_const_6bcd5())
    {
    }
    DataHandler::set_data1(
        handler.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut DataHandler,
        data1.op_deref(),
        UPDATE_WRITE_BARRIER,
    );
    if !maybe_data2.is_null() {
        // This value will go either to data2 or data3 slot depending on whether
        // data2 slot is already occupied by native context.
        if data_size == 1 {
            DataHandler::set_data2(
                handler.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut DataHandler,
                maybe_data2.op_deref(),
                UPDATE_WRITE_BARRIER,
            );
        } else {
            DataHandler::set_data3(
                handler.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut DataHandler,
                maybe_data2.op_deref(),
                UPDATE_WRITE_BARRIER,
            );
        }
        data_size = data_size.wrapping_add(1);
    }
    data_size
}

/// Returns 0 if the validity cell check is enough to ensure that the
/// prototype chain from |lookup_start_object_map| till |holder| did not change.
/// If the |holder| is an empty handle then the full prototype chain is
/// checked.
pub unsafe fn GetHandlerDataSize<ICHandler: Copy>(
    isolate: *mut Isolate,
    smi_handler: *mut Tagged_Smi,
    lookup_start_object_map: DirectHandle<Map>,
    data1: MaybeObjectDirectHandle,
    maybe_data2: MaybeObjectDirectHandle,
) -> i32 {
    local_InitPrototypeChecksImpl_Isolate_ptr_T_Tagged_Smi_ptr_DirectHandle_Map_M_a1577::<ICHandler>(
        isolate,
        DirectHandle::<ICHandler>::new(),
        smi_handler,
        lookup_start_object_map,
        data1,
        maybe_data2,
    )
}

pub unsafe fn InitPrototypeChecks<ICHandler: Copy>(
    isolate: *mut Isolate,
    handler: DirectHandle<ICHandler>,
    lookup_start_object_map: DirectHandle<Map>,
    data1: MaybeObjectDirectHandle,
    maybe_data2: MaybeObjectDirectHandle,
) {
    local_InitPrototypeChecksImpl_Isolate_ptr_T_Tagged_Smi_ptr_DirectHandle_Map_M_64047::<ICHandler>(
        isolate,
        handler,
        std::ptr::null_mut::<Tagged_Smi>(),
        lookup_start_object_map,
        data1,
        maybe_data2,
    );
}

impl LoadHandler {
    /// Creates a data handler that represents a prototype chain check followed
    /// by given Smi-handler that encoded a load from the holder.
    pub unsafe fn LoadFromPrototype(
        isolate: *mut Isolate,
        lookup_start_object_map: DirectHandle<Map>,
        holder: DirectHandle<JSReceiver>,
        mut smi_handler: Tagged_Smi,
        maybe_data1: MaybeObjectDirectHandle,
        maybe_data2: MaybeObjectDirectHandle,
    ) -> Handle<Self> {
        let data1: MaybeObjectDirectHandle = if maybe_data1.is_null() {
            MaybeObjectDirectHandle::Weak(DirectHandle::<Object>::new_T_669::<JSReceiver>(holder))
        } else {
            maybe_data1
        };
        let data_size =
            GetHandlerDataSize::<Self>(isolate, &raw mut smi_handler, lookup_start_object_map, data1, maybe_data2);
        let validity_cell =
            DirectHandle_Union_Smi_Cell::internal_new_T_674_f08ef(Map::GetOrCreatePrototypeChainValidityCell(
                lookup_start_object_map,
                isolate,
                std::ptr::null_mut::<DirectHandle<PrototypeInfo>>(),
            ));
        // There must be a validity cell in case access check is needed.
        // ICs support access checks only for JSGlobalProxy objects and they are
        // guaranteed to have validity cell.
        let handler = Factory::NewLoadHandler(Isolate::factory(isolate), data_size, allocation_type::kOld);
        DataHandler::set_smi_handler(
            handler.internal_op_arrow_const_e867b().op_arrow() as *mut DataHandler,
            smi_handler,
        );
        DataHandler::set_validity_cell(
            handler.internal_op_arrow_const_e867b().op_arrow() as *mut DataHandler,
            validity_cell.internal_op_deref_const_8c205(),
            UPDATE_WRITE_BARRIER,
        );
        InitPrototypeChecks::<Self>(
            isolate,
            direct_handle::<Self>(handler),
            lookup_start_object_map,
            data1,
            maybe_data2,
        );
        handler
    }

    pub unsafe fn LoadNonExistent_DirectHandle_Map(
        isolate: *mut Isolate,
        lookup_start_object_map: DirectHandle<Map>,
    ) -> Handle<Object> {
        let mut smi_handler = Smi::FromInt(BitField_Kind_0_4::base_encode_T_645d9::<{ base_kShift_185f4 }>(
            load_handler_kind::kNonExistent,
        ) as i32);
        let data1 =
            MaybeObjectDirectHandle::new_DirectHandle_Object(DirectHandle::<Object>::internal_new_T_674_84c5b::<Null>(
                FactoryBase::<Factory>::internal_null_value_df4cf(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ));
        let data_size = GetHandlerDataSize::<Self>(
            isolate,
            &raw mut smi_handler,
            lookup_start_object_map,
            data1,
            MaybeObjectDirectHandle::new(),
        );
        let mut prototype_info = DirectHandle::<PrototypeInfo>::new();
        let validity_cell = DirectHandle_Union_Smi_Cell::internal_new_T_674_f08ef(
            Map::GetOrCreatePrototypeChainValidityCell(lookup_start_object_map, isolate, &raw mut prototype_info),
        );
        // There must be a validity cell in case access check is needed.
        // ICs support access checks only for JSGlobalProxy objects and they are
        // guaranteed to have validity cell.
        // Try to fetch cached handler if it was already created.
        let handler_index: i32;
        if validity_cell.internal_op_deref_const_8c205().base.base.op_eq::<1>(Map::kNoValidityCellSentinel.base) {
            // Lookup on lookup start object isn't supported in case of a simple smi
            // handler.
            if !BitField_bool_5_1::base_decode_u32_37bc9::<{ BitField_bool_5_1::base_kMask_1b288 }>(
                smi_handler.value() as u32
            ) {
                return Handle::<Object>::new_T_172::<Smi>(handle_Smi(smi_handler, isolate));
            }
            // Handlers with Smi validity cells are not cacheable.
            handler_index = -1;
        } else {
            // |smi_handler| already has do-access-check-on-lookup or lookup-on-receiver
            // bits set if necessary, so just use them in order to figure out the index
            // of the cached non-existent handler.
            let config = smi_handler.value();
            let non_default_mask = BitField_bool_4_1::base_kMask_3af7d | BitField_bool_5_1::base_kMask_1b288;
            if (config as u32 & non_default_mask) != 0 {
                if (config as u32 & BitField_bool_5_1::base_kMask_1b288) != 0 {
                    handler_index = PrototypeInfo::kLoadNonExistentHandlerWithLookupOnReceiver as i32;
                } else {
                    // This is a less often used version, we don't cache it.
                    handler_index = -1;
                }
            } else {
                handler_index = PrototypeInfo::kLoadNonExistentHandlerDefault as i32;
            }
            if handler_index >= 0 {
                let maybe_handler = PrototypeInfo::cached_handler(
                    prototype_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    handler_index,
                );
                if !HeapObject::IsSmi::<internal_Union_e13b5<Smi, Self>>(maybe_handler) {
                    let handler = internal_Cast_T_SourceLocation_520_7b03b::<internal_Union_e13b5<Smi, Self>, Self>(
                        maybe_handler,
                        SourceLocation::CurrentIfDebug(),
                    );
                    // Handler's validity cell must be the up-to-date one.
                    return Handle::<Object>::new_T_172::<Self>(internal_handle_T_Isolate_ptr_72_3c72b::<Self>(
                        handler, isolate,
                    ));
                }
                // Proceed with allocating a handler and caching it in prototype info.
            }
        }
        let handler = Factory::NewLoadHandler(Isolate::factory(isolate), data_size, allocation_type::kOld);
        DataHandler::set_smi_handler(
            handler.internal_op_arrow_const_e867b().op_arrow() as *mut DataHandler,
            smi_handler,
        );
        DataHandler::set_validity_cell(
            handler.internal_op_arrow_const_e867b().op_arrow() as *mut DataHandler,
            validity_cell.internal_op_deref_const_8c205(),
            UPDATE_WRITE_BARRIER,
        );
        InitPrototypeChecks::<Self>(
            isolate,
            direct_handle::<Self>(handler),
            lookup_start_object_map,
            data1,
            MaybeObjectDirectHandle::new(),
        );
        if handler_index >= 0 {
            PrototypeInfo::set_cached_handler(
                prototype_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                handler_index,
                Tagged_Union_Smi_LoadHandler::internal_new_T_674_97d97::<Self>(handler.internal_op_deref_const_a21ff()),
                UPDATE_WRITE_BARRIER,
            );
        }
        Handle::<Object>::new_T_172::<Self>(handler)
    }

    pub unsafe fn LoadProxyFast(
        isolate: *mut Isolate,
        target_map: DirectHandle<Map>,
        handler_map: DirectHandle<Map>,
        get_smi_handler: DirectHandle<Smi>,
        trap_method: DirectHandle<Object>,
    ) -> Handle<Self> {
        let smi_handler = Self::LoadProxy(isolate);
        let handler =
            Factory::NewLoadHandler(Isolate::factory(isolate), Self::kProxyDataFieldCount, allocation_type::kOld);
        DataHandler::set_smi_handler(
            handler.internal_op_arrow_const_e867b().op_arrow() as *mut DataHandler,
            smi_handler.internal_op_deref_const_dc0a4(),
        );
        DataHandler::set_validity_cell(
            handler.internal_op_arrow_const_e867b().op_arrow() as *mut DataHandler,
            Tagged_Union_Smi_Cell::internal_new_Tagged_Smi_674_36c61(Map::kNoValidityCellSentinel),
            UPDATE_WRITE_BARRIER,
        );
        // data1: target map
        DataHandler::set_data1(
            handler.internal_op_arrow_const_e867b().op_arrow() as *mut DataHandler,
            Tagged_MaybeObject::new_Weak_HeapObject(MakeWeak_HeapObject(
                internal_Cast_T_SourceLocation_520_00f89::<Map>(
                    target_map.internal_op_deref_const_6bcd5(),
                    SourceLocation::CurrentIfDebug(),
                ),
            )),
            UPDATE_WRITE_BARRIER,
        );
        // LoadIC
        // data2: handler map
        DataHandler::set_data2(
            handler.internal_op_arrow_const_e867b().op_arrow() as *mut DataHandler,
            Tagged_MaybeObject::new_Weak_HeapObject(MakeWeak_HeapObject(
                internal_Cast_T_SourceLocation_520_00f89::<Map>(
                    handler_map.internal_op_deref_const_6bcd5(),
                    SourceLocation::CurrentIfDebug(),
                ),
            )),
            UPDATE_WRITE_BARRIER,
        );
        // data3: smi handler
        DataHandler::set_data3(
            handler.internal_op_arrow_const_e867b().op_arrow() as *mut DataHandler,
            Tagged_MaybeObject::internal_new_Tagged_Smi_674_269b3(get_smi_handler.internal_op_deref_const_d0b72()),
            UPDATE_WRITE_BARRIER,
        );
        // CallIC
        // data4: trap method
        DataHandler::set_data4(
            handler.internal_op_arrow_const_e867b().op_arrow() as *mut DataHandler,
            Tagged_MaybeObject::new_Weak_HeapObject(MakeWeak_HeapObject(Cast_HeapObject_Object_Tagged(
                trap_method.internal_op_deref_const_1a7e3(),
                SourceLocation::CurrentIfDebug(),
            ))),
            UPDATE_WRITE_BARRIER,
        );
        // data5: counter
        DataHandler::set_data5(
            handler.internal_op_arrow_const_e867b().op_arrow() as *mut DataHandler,
            Tagged_MaybeObject::internal_new_Tagged_Smi_674_269b3(Smi::zero()),
            UPDATE_WRITE_BARRIER,
        );
        handler
    }
}

impl DataHandler {
    /// Returns true if the IC handlers {a} and {b} are identical or known to
    /// behave the same way. Fast proxy handlers are freshly allocated on every IC
    /// miss and are therefore compared by content.
    pub unsafe fn AreEquivalent(a: *const MaybeObjectDirectHandle, b: *const MaybeObjectDirectHandle) -> bool {
        if (*a).is_identical_to(b) {
            return true;
        }
        if (*a).is_null() || (*b).is_null() {
            return false;
        }
        if LoadHandler::IsFastProxyHandler((*a).op_deref()) && LoadHandler::IsFastProxyHandler((*b).op_deref()) {
            let handler_a = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Self>(
                (*a).op_deref().base.GetHeapObjectAssumeStrong(),
                SourceLocation::CurrentIfDebug(),
            );
            let handler_b = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Self>(
                (*b).op_deref().base.GetHeapObjectAssumeStrong(),
                SourceLocation::CurrentIfDebug(),
            );
            // Compare all data fields except for the counter, which does not affect
            // the behavior of the handler. Update this when changing the layout of
            // fast proxy handlers (see LoadProxyFast above).
            const { assert!(LoadHandler::kProxyDataFieldCount == 5) };
            const { assert!(LoadHandler::kProxyCounterDataIndex == 5) };
            return Self::data1(handler_a.op_arrow()).base.op_eq::<0>(Self::data1(handler_b.op_arrow()).base)
                && Self::data2(handler_a.op_arrow()).base.op_eq::<0>(Self::data2(handler_b.op_arrow()).base)
                && Self::data3(handler_a.op_arrow()).base.op_eq::<0>(Self::data3(handler_b.op_arrow()).base)
                && Self::data4(handler_a.op_arrow()).base.op_eq::<0>(Self::data4(handler_b.op_arrow()).base);
        }
        false
    }
}

impl LoadHandler {
    /// Creates handler for loading a property from a lookup start object with an
    /// interceptor.
    pub unsafe fn LoadInterceptorHolderIsLookupStartupObject(
        isolate: *mut Isolate,
        lookup_start_object_map: DirectHandle<Map>,
        interceptor_info: DirectHandle<InterceptorInfo>,
    ) -> Handle<Self> {
        let mut smi_handler = Self::LoadInterceptor(InterceptorInfo::non_masking(
            interceptor_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ));
        let access_check_needed =
            Map::is_access_check_needed(lookup_start_object_map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        // Enable access checks on the lookup start object if needed.
        smi_handler = SetBitFieldValue::<4, { BitField_bool_4_1::base_kMask_3af7d }, { base_kShift_148a0 }>(
            smi_handler,
            access_check_needed,
        );
        // This handler doesn't set LookupOnLookupStartObjectBits because
        // interceptor callbacks should be called before the own property lookup,
        // while if this bit was set the IC dispatcher would perform the own lookup
        // even before interpreting the IC kind value.

        let mut validity_cell = DirectHandle_Union_Smi_Cell::new();
        if access_check_needed
            || InterceptorInfo::non_masking(interceptor_info.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        {
            // Validity cell in required for access check (it caches the respective
            // NativeContext) and it's required for the non-masking case to guard
            // against modifications of the whole prototype chain.
            validity_cell =
                DirectHandle_Union_Smi_Cell::internal_new_T_674_f08ef(Map::GetOrCreatePrototypeChainValidityCell(
                    lookup_start_object_map,
                    isolate,
                    std::ptr::null_mut::<DirectHandle<PrototypeInfo>>(),
                ));
        }
        let data_size: i32 = 2; // null (holder) + interceptor_info.
        let handler = Factory::NewLoadHandler(Isolate::factory(isolate), data_size, allocation_type::kOld);
        DataHandler::set_smi_handler(
            handler.internal_op_arrow_const_e867b().op_arrow() as *mut DataHandler,
            smi_handler,
        );
        DataHandler::set_validity_cell(
            handler.internal_op_arrow_const_e867b().op_arrow() as *mut DataHandler,
            if validity_cell.is_null() {
                Tagged_Union_Smi_Cell::internal_new_Tagged_Smi_674_36c61(Map::kNoValidityCellSentinel)
            } else {
                validity_cell.internal_op_deref_const_8c205()
            },
            UPDATE_WRITE_BARRIER,
        );
        DataHandler::set_data1(
            handler.internal_op_arrow_const_e867b().op_arrow() as *mut DataHandler,
            Tagged_MaybeObject::internal_new_T_674_249b7::<Null>(MakeWeak_ReadOnly_Null(
                ReadOnlyRoots::new_Isolate_ptr(isolate).null_value(),
            )),
            UPDATE_WRITE_BARRIER,
        );
        DataHandler::set_data2(
            handler.internal_op_arrow_const_e867b().op_arrow() as *mut DataHandler,
            Tagged_MaybeObject::internal_new_T_674_e6ea9::<InterceptorInfo>(
                interceptor_info.internal_op_deref_const_6bcd5(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        handler
    }

    /// Decodes the KeyedAccessLoadMode from a {handler}.
    pub unsafe fn GetKeyedAccessLoadMode(handler: Tagged_MaybeObject) -> KeyedAccessLoadMode {
        if HeapObject::IsSmi_MaybeObject(handler) {
            let raw_handler = handler.base.ToSmi().value();
            let kind = BitField_Kind_0_4::base_decode_u32_94e85::<
                { BitField_Kind_0_4::base_kMask_cbb72 },
                { base_kShift_185f4 },
            >(raw_handler as u32);
            if kind == load_handler_kind::kElement || kind == load_handler_kind::kIndexedString {
                let handle_oob = BitField_bool_6_1::base_decode_u32_37bc9::<{ BitField_bool_6_1::base_kMask_f0941 }>(
                    raw_handler as u32,
                );
                let handle_holes = BitField_bool_8_1::base_decode_u32_37bc9::<{ BitField_bool_8_1::base_kMask_60a10 }>(
                    raw_handler as u32,
                );
                return CreateKeyedAccessLoadMode(handle_oob, handle_holes);
            }
        }
        keyed_access_load_mode::kInBounds
    }
}

impl StoreHandler {
    /// Decodes the KeyedAccessStoreMode from a {handler}.
    pub unsafe fn GetKeyedAccessStoreMode(handler: Tagged_MaybeObject) -> KeyedAccessStoreMode {
        if HeapObject::IsSmi_MaybeObject(handler) {
            let raw_handler = handler.base.ToSmi().value();
            let kind = BitField_Kind_0_4::base_decode_u32_94e85::<
                { BitField_Kind_0_4::base_kMask_4043b },
                { base_kShift_185f4 },
            >(raw_handler as u32);
            // All the handlers except the Slow Handler that use tshe
            // KeyedAccessStoreMode, compute it using KeyedAccessStoreModeForBuiltin
            // method. Hence if any other Handler get to this path, just return
            // KeyedAccessStoreMode::kInBounds.
            if kind != store_handler_kind::kSlow {
                return keyed_access_store_mode::kInBounds;
            }
            let store_mode = BitField_KeyedAccessStoreMode_6_2::base_decode_u32_b9b77::<
                { BitField_KeyedAccessStoreMode_6_2::base_kMask_dc619 },
                { base_kShift_1b599 },
            >(raw_handler as u32);
            return store_mode;
        }
        keyed_access_store_mode::kInBounds
    }

    pub unsafe fn StoreElementTransition(
        isolate: *mut Isolate,
        receiver_map: DirectHandle<Map>,
        transition: DirectHandle<Map>,
        store_mode: KeyedAccessStoreMode,
        prev_validity_cell: MaybeDirectHandle_Union_Smi_Cell,
    ) -> Handle<Object> {
        let code = Self::ElementsTransitionAndStoreBuiltin(isolate, store_mode);
        let mut validity_cell = DirectHandle_Union_Smi_Cell::new();
        if !prev_validity_cell.internal_ToHandle_T_const_282_87837(&raw mut validity_cell) {
            validity_cell =
                DirectHandle_Union_Smi_Cell::internal_new_T_674_f08ef(Map::GetOrCreatePrototypeChainValidityCell(
                    receiver_map,
                    isolate,
                    std::ptr::null_mut::<DirectHandle<PrototypeInfo>>(),
                ));
        }
        let handler = Factory::NewStoreHandler(Isolate::factory(isolate), 1);
        DataHandler::set_smi_handler_Tagged_Code(
            handler.internal_op_arrow_const_e867b().op_arrow() as *mut DataHandler,
            code.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        DataHandler::set_validity_cell(
            handler.internal_op_arrow_const_e867b().op_arrow() as *mut DataHandler,
            validity_cell.internal_op_deref_const_8c205(),
            UPDATE_WRITE_BARRIER,
        );
        DataHandler::set_data1(
            handler.internal_op_arrow_const_e867b().op_arrow() as *mut DataHandler,
            Tagged_MaybeObject::internal_new_T_674_249b7::<Map>(MakeWeak::<Map>(
                transition.internal_op_deref_const_6bcd5(),
            )),
            UPDATE_WRITE_BARRIER,
        );
        Handle::<Object>::new_T_172::<Self>(handler)
    }

    /// Create a store transition handler which doesn't check prototype chain.
    pub unsafe fn StoreOwnTransition(isolate: *mut Isolate, transition_map: Handle<Map>) -> MaybeObjectHandle {
        let is_dictionary_map = Map::is_dictionary_map(transition_map.internal_op_arrow_const_e867b().op_arrow());
        // Declarative handlers don't support access checks.
        // StoreOwnTransition does not involve any prototype checks.
        if is_dictionary_map {
            let config =
                BitField_Kind_0_4::base_encode_T_645d9::<{ base_kShift_185f4 }>(store_handler_kind::kNormal) as i32;
            MaybeObjectHandle::new_Tagged_Object_Isolate_ptr(
                Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(config).base),
                isolate,
            )
        } else {
            MaybeObjectHandle::Weak(Handle::<Object>::new_T_172::<Map>(transition_map))
        }
    }

    /// Create a store transition handler with prototype chain validity cell check.
    pub unsafe fn StoreTransition(isolate: *mut Isolate, transition_map: Handle<Map>) -> MaybeObjectHandle {
        let is_dictionary_map = Map::is_dictionary_map(transition_map.internal_op_arrow_const_e867b().op_arrow());
        // We should not create transition handlers for fast prototype maps
        // because they are not reusable anyway.
        // Declarative handlers don't support access checks.
        // Get validity cell value if it is necessary for the handler.
        let mut validity_cell = DirectHandle_Union_Smi_Cell::new();
        if is_dictionary_map
            || !Map::IsPrototypeValidityCellValid(transition_map.internal_op_arrow_const_e867b().op_arrow())
        {
            validity_cell =
                DirectHandle_Union_Smi_Cell::internal_new_T_674_f08ef(Map::GetOrCreatePrototypeChainValidityCell(
                    DirectHandle::<Map>::internal_new_T_674_f08ef(transition_map),
                    isolate,
                    std::ptr::null_mut::<DirectHandle<PrototypeInfo>>(),
                ));
        }
        if is_dictionary_map {
            let handler = Factory::NewStoreHandler(Isolate::factory(isolate), 0);
            // Store normal with enabled lookup on receiver.
            let config = (BitField_Kind_0_4::base_encode_T_645d9::<{ base_kShift_185f4 }>(store_handler_kind::kNormal)
                | BitField_bool_5_1::base_encode_bool_2f93b::<{ base_kShift_aba77 }>(true))
                as i32;
            DataHandler::set_smi_handler(
                handler.internal_op_arrow_const_e867b().op_arrow() as *mut DataHandler,
                Smi::FromInt(config),
            );
            DataHandler::set_validity_cell(
                handler.internal_op_arrow_const_e867b().op_arrow() as *mut DataHandler,
                validity_cell.internal_op_deref_const_8c205(),
                UPDATE_WRITE_BARRIER,
            );
            MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<Self>(handler))
        } else {
            // Ensure the transition map contains a valid prototype validity cell.
            if !validity_cell.is_null() {
                Map::set_prototype_validity_cell(
                    transition_map.internal_op_arrow_const_e867b().op_arrow(),
                    validity_cell.internal_op_deref_const_8c205(),
                    kRelaxedStore,
                    UPDATE_WRITE_BARRIER,
                );
            }
            MaybeObjectHandle::Weak(Handle::<Object>::new_T_172::<Map>(transition_map))
        }
    }

    pub unsafe fn StoreThroughPrototype(
        isolate: *mut Isolate,
        receiver_map: DirectHandle<Map>,
        holder: DirectHandle<JSReceiver>,
        mut smi_handler: Tagged_Smi,
        maybe_data1: MaybeObjectDirectHandle,
        maybe_data2: MaybeObjectDirectHandle,
    ) -> Handle<Object> {
        let data1: MaybeObjectDirectHandle = if maybe_data1.is_null() {
            MaybeObjectDirectHandle::Weak(DirectHandle::<Object>::new_T_669::<JSReceiver>(holder))
        } else {
            maybe_data1
        };
        let data_size = GetHandlerDataSize::<Self>(isolate, &raw mut smi_handler, receiver_map, data1, maybe_data2);
        let validity_cell =
            DirectHandle_Union_Smi_Cell::internal_new_T_674_f08ef(Map::GetOrCreatePrototypeChainValidityCell(
                receiver_map,
                isolate,
                std::ptr::null_mut::<DirectHandle<PrototypeInfo>>(),
            ));
        // There must be a validity cell in case access check is needed.
        // ICs support access checks only for JSGlobalProxy objects and they are
        // guaranteed to have validity cell.
        let handler = Factory::NewStoreHandler(Isolate::factory(isolate), data_size);
        DataHandler::set_smi_handler(
            handler.internal_op_arrow_const_e867b().op_arrow() as *mut DataHandler,
            smi_handler,
        );
        DataHandler::set_validity_cell(
            handler.internal_op_arrow_const_e867b().op_arrow() as *mut DataHandler,
            validity_cell.internal_op_deref_const_8c205(),
            UPDATE_WRITE_BARRIER,
        );
        InitPrototypeChecks::<Self>(isolate, direct_handle::<Self>(handler), receiver_map, data1, maybe_data2);
        Handle::<Object>::new_T_172::<Self>(handler)
    }

    /// Creates handler for storing a property to receiver object with an
    /// interceptor.
    pub unsafe fn StoreInterceptorHolderIsReceiver(
        isolate: *mut Isolate,
        lookup_start_object_map: DirectHandle<Map>,
        interceptor_info: DirectHandle<InterceptorInfo>,
    ) -> Handle<Self> {
        let mut smi_handler = Self::StoreInterceptor(InterceptorInfo::non_masking(
            interceptor_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ));
        let access_check_needed =
            Map::is_access_check_needed(lookup_start_object_map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        // Enable access checks on the lookup start object if needed.
        smi_handler = SetBitFieldValue::<4, { BitField_bool_4_1::base_kMask_3af7d }, { base_kShift_148a0 }>(
            smi_handler,
            access_check_needed,
        );
        // This handler doesn't set LookupOnLookupStartObjectBits because
        // interceptor callbacks should be called before the own property lookup,
        // while if this bit was set the IC dispatcher would perform the own lookup
        // even before interpreting the IC kind value.

        let mut validity_cell = DirectHandle_Union_Smi_Cell::new();
        if access_check_needed
            || InterceptorInfo::non_masking(interceptor_info.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        {
            // Validity cell in required for access check (it caches the respective
            // NativeContext) and it's required for the non-masking case to guard
            // against modifications of the whole prototype chain.
            validity_cell =
                DirectHandle_Union_Smi_Cell::internal_new_T_674_f08ef(Map::GetOrCreatePrototypeChainValidityCell(
                    lookup_start_object_map,
                    isolate,
                    std::ptr::null_mut::<DirectHandle<PrototypeInfo>>(),
                ));
        }
        let data_size: i32 = 2; // null (holder) + interceptor_info.
        let handler = Factory::NewStoreHandler(Isolate::factory(isolate), data_size);
        DataHandler::set_smi_handler(
            handler.internal_op_arrow_const_e867b().op_arrow() as *mut DataHandler,
            smi_handler,
        );
        DataHandler::set_validity_cell(
            handler.internal_op_arrow_const_e867b().op_arrow() as *mut DataHandler,
            if validity_cell.is_null() {
                Tagged_Union_Smi_Cell::internal_new_Tagged_Smi_674_36c61(Map::kNoValidityCellSentinel)
            } else {
                validity_cell.internal_op_deref_const_8c205()
            },
            UPDATE_WRITE_BARRIER,
        );
        DataHandler::set_data1(
            handler.internal_op_arrow_const_e867b().op_arrow() as *mut DataHandler,
            Tagged_MaybeObject::internal_new_T_674_249b7::<Null>(MakeWeak_ReadOnly_Null(
                ReadOnlyRoots::new_Isolate_ptr(isolate).null_value(),
            )),
            UPDATE_WRITE_BARRIER,
        );
        DataHandler::set_data2(
            handler.internal_op_arrow_const_e867b().op_arrow() as *mut DataHandler,
            Tagged_MaybeObject::internal_new_T_674_e6ea9::<InterceptorInfo>(
                interceptor_info.internal_op_deref_const_6bcd5(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        handler
    }

    pub unsafe fn StoreProxy_Isolate_ptr_DirectHandle_Map_Handle_JSProxy_Dir(
        isolate: *mut Isolate,
        receiver_map: DirectHandle<Map>,
        proxy: Handle<JSProxy>,
        receiver: DirectHandle<JSReceiver>,
    ) -> Handle<Object> {
        let smi_handler = Self::StoreProxy_Isolate_ptr(isolate);
        if receiver.is_identical_to::<JSProxy>(proxy) {
            return Handle::<Object>::new_T_172::<Smi>(smi_handler);
        }
        Self::StoreThroughPrototype(
            isolate,
            receiver_map,
            DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSProxy>(proxy),
            smi_handler.internal_op_deref_const_dc0a4(),
            MaybeObjectDirectHandle::Weak(DirectHandle::<Object>::internal_new_T_674_84c5b::<JSProxy>(proxy)),
            MaybeObjectDirectHandle::new(),
        )
    }
}

impl LoadHandler {
    /// Returns true iff the handler can be used in the "holder != lookup start
    /// object" case.
    pub unsafe fn CanHandleHolderNotLookupStart(handler: Tagged_Object) -> bool {
        if HeapObject::IsSmi_Object(handler) {
            let kind = BitField_Kind_0_4::base_decode_u32_94e85::<
                { BitField_Kind_0_4::base_kMask_cbb72 },
                { base_kShift_185f4 },
            >(handler.base.ToSmi().value() as u32);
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
    /// Used for keyed loads with "1 map, many property names".
    pub const kGeneric: i32 = 15;
}

impl LoadHandler {
    /// Fake descriptor indices for kField access to the magic length field on
    /// arrays.
    /// TODO(leszeks): This is a bit hacky, maybe we should just have a different
    /// handler for these.
    pub const kArrayLengthFieldDescriptorIndex: u32 = BitField_u32_19_11::base_kMax_65802 - 1;

    /// ProxyIC
    pub const kProxyTargetMapDataIndex: i32 = 1;

    /// Inner LoadIC
    pub const kProxyHandlerMapDataIndex: i32 = 2;

    pub const kProxyGetSmiHandlerDataIndex: i32 = 3;

    /// Inner CallIC
    pub const kProxyTrapMethodDataIndex: i32 = 4;

    pub const kProxyCounterDataIndex: i32 = 5;

    /// Size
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
    /// Used for keyed stores with "1 map, many property names".
    pub const kGeneric: i32 = 10;
    /// Keep last
    pub const kKindsNumber: i32 = 11;
}
