// Copyright 2016 the V8 project authors. All rights reserved.
// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ic/handler-configuration-inl.h, src/ic/handler-configuration.cc, src/ic/handler-configuration.h

use crate::builtin_definitions::builtin;
use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_16, BIT_FIELD_SHIFT_17, BIT_FIELD_SHIFT_18, BIT_FIELD_SHIFT_19, BIT_FIELD_SHIFT_20,
    BIT_FIELD_SHIFT_4, BIT_FIELD_SHIFT_5, BIT_FIELD_SHIFT_6, BIT_FIELD_SHIFT_7, BIT_FIELD_SHIFT_8, BIT_FIELD_SHIFT_9,
    BitField,
};
use crate::src::builtins::builtins::Builtins;
use crate::src::common::globals::{
    AllocationType, HeapObjectReferenceType, KeyedAccessLoadMode, KeyedAccessStoreMode, RELAXED_STORE,
    create_keyed_access_load_mode, load_mode_handles_holes, load_mode_handles_oob,
};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, direct_handle, direct_handle_tagged, handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeObjectDirectHandle, MaybeObjectHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::api_callbacks::InterceptorInfo;
use crate::src::objects::casting::{cast, try_cast};
use crate::src::objects::cell::Cell;
use crate::src::objects::code::Code;
use crate::src::objects::data_handler::DataHandler;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::heap_object::{HeapObject, is_load_handler};
use crate::src::objects::instance_type::is_js_global_object_map;
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::map::{Map, is_primitive_map};
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::Null;
use crate::src::objects::property_details::{PropertyConstness, Representation, RepresentationKind};
use crate::src::objects::prototype_info::{CachedHandlerIndex, PrototypeInfo};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{
    Tagged, TaggedHeapObject, TaggedObject, TaggedSmi, TaggedUnion, make_weak, make_weak_heap_object, make_weak_null,
};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::{MaybeObject, Union};
use crate::src::roots::roots::ReadOnlyRoots;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadHandler {
    pub base: DataHandler,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LoadHandlerKind {
    Element,
    ElementWithTransition,
    IndexedString,
    Normal,
    Global,
    Field,
    ConstantFromPrototype,
    AccessorFromPrototype,
    NativeDataProperty,
    ApiGetter,
    Interceptor,
    Slow,
    Proxy,
    NonExistent,
    ModuleExport,
    /// Used for keyed loads with "1 map, many property names".
    Generic,
}

impl LoadHandlerKind {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Element as i32 || number > Self::Generic as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl LoadHandler {
    /// Fake descriptor indices for kField access to the magic length field on
    /// arrays.
    /// TODO(leszeks): This is a bit hacky, maybe we should just have a different
    /// handler for these.
    pub const ARRAY_LENGTH_FIELD_DESCRIPTOR_INDEX: u32 = BitField::<u32, 19, 11, u32>::MAX - 1;

    /// ProxyIC
    pub const PROXY_TARGET_MAP_DATA_INDEX: i32 = 1;

    /// Inner LoadIC
    pub const PROXY_HANDLER_MAP_DATA_INDEX: i32 = 2;

    pub const PROXY_GET_SMI_HANDLER_DATA_INDEX: i32 = 3;

    /// Inner CallIC
    pub const PROXY_TRAP_METHOD_DATA_INDEX: i32 = 4;

    pub const PROXY_COUNTER_DATA_INDEX: i32 = 5;

    /// Size
    pub const PROXY_DATA_FIELD_COUNT: i32 = 5;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreHandler {
    pub base: DataHandler,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StoreHandlerKind {
    Field,
    ConstField,
    AccessorFromPrototype,
    NativeDataProperty,
    ApiSetter,
    GlobalProxy,
    Normal,
    Interceptor,
    Slow,
    Proxy,
    /// Used for keyed stores with "1 map, many property names".
    Generic,
    /// Keep last
    KindsNumber,
}

impl StoreHandlerKind {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Field as i32 || number > Self::KindsNumber as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl LoadHandler {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    /// Decodes kind from Smi-handler.
    #[inline]
    pub unsafe fn get_handler_kind(smi_handler: TaggedSmi) -> LoadHandlerKind {
        <BitField<LoadHandlerKind, 0, 4>>::decode(smi_handler.value() as u32)
    }

    /// Creates a Smi-handler for loading a property from a dictionary.
    #[inline]
    pub unsafe fn load_normal(isolate: *mut Isolate, entry: InternalIndex, is_data_property: bool) -> Handle<Smi> {
        let mut encoding = <BitField<LoadHandlerKind, 0, 4>>::encode(LoadHandlerKind::Normal);
        encoding = <BitField<bool, 6, 1>>::update::<{ <BitField<bool, 6, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_6 }, 0>(
            encoding,
            is_data_property,
        );
        encoding = if entry.is_found() && entry.as_uint32() < BitField::<u32, 7, 23, u32>::MAX {
            BitField::<u32, 7, 23, u32>::update_u32::<
                { BitField::<u32, 7, 23, u32>::MASK_U32 },
                { BitField::<u32, 7, 23, u32>::MAX },
                { BIT_FIELD_SHIFT_7 },
            >(encoding, entry.as_uint32())
        } else {
            BitField::<u32, 7, 23, u32>::update_u32::<
                { BitField::<u32, 7, 23, u32>::MASK_U32 },
                { BitField::<u32, 7, 23, u32>::MAX },
                { BIT_FIELD_SHIFT_7 },
            >(encoding, BitField::<u32, 7, 23, u32>::MAX)
        };
        handle::<TaggedSmi, Smi>(Smi::from_int(encoding as i32), isolate)
    }

    /// Creates a Smi-handler for loading a property from a global object.
    #[inline]
    pub unsafe fn load_global(isolate: *mut Isolate) -> Handle<Smi> {
        let config = <BitField<LoadHandlerKind, 0, 4>>::encode(LoadHandlerKind::Global) as i32;
        handle::<TaggedSmi, Smi>(Smi::from_int(config), isolate)
    }

    /// Creates a Smi-handler for loading a property from an object with an
    /// interceptor. Works only as a part of full handler (load_from_prototype(..)
    /// or load_interceptor_holder_is_lookup_startup_object(..)).
    #[inline]
    pub unsafe fn load_interceptor(non_masking: bool) -> TaggedSmi {
        let config = (<BitField<LoadHandlerKind, 0, 4>>::encode(LoadHandlerKind::Interceptor)
            | <BitField<bool, 6, 1>>::encode::<{ BIT_FIELD_SHIFT_6 }>(non_masking)) as i32;
        Smi::from_int(config)
    }

    /// Creates a Smi-handler for loading a property from an object.
    /// Runtime call.
    #[inline]
    pub unsafe fn load_slow(isolate: *mut Isolate) -> Handle<Smi> {
        let config = <BitField<LoadHandlerKind, 0, 4>>::encode(LoadHandlerKind::Slow) as i32;
        handle::<TaggedSmi, Smi>(Smi::from_int(config), isolate)
    }

    /// Generic stub.
    #[inline]
    pub unsafe fn load_generic_with_isolate(isolate: *mut Isolate) -> Handle<Smi> {
        handle::<TaggedSmi, Smi>(Self::load_generic(), isolate)
    }

    #[inline]
    pub unsafe fn load_generic() -> TaggedSmi {
        Smi::from_int(<BitField<LoadHandlerKind, 0, 4>>::encode(LoadHandlerKind::Generic) as i32)
    }

    /// Creates a Smi-handler for loading a field from fast object.
    #[inline]
    pub unsafe fn load_field(
        isolate: *mut Isolate,
        field_index: FieldIndex,
        descriptor_index: InternalIndex,
    ) -> Handle<Smi> {
        Self::load_field_i32_isolate(
            isolate,
            field_index.offset_in_words(),
            field_index.is_inobject(),
            field_index.is_double(),
            descriptor_index,
        )
    }

    #[inline]
    pub unsafe fn load_field_i32_isolate(
        isolate: *mut Isolate,
        offset_in_words: i32,
        is_in_object: bool,
        is_double: bool,
        descriptor_index: InternalIndex,
    ) -> Handle<Smi> {
        handle::<TaggedSmi, Smi>(
            Self::load_field_i32(offset_in_words, is_in_object, is_double, descriptor_index),
            isolate,
        )
    }

    #[inline]
    pub unsafe fn load_field_i32(
        offset_in_words: i32,
        is_in_object: bool,
        is_double: bool,
        descriptor_index: InternalIndex,
    ) -> TaggedSmi {
        let mut config = (<BitField<LoadHandlerKind, 0, 4>>::encode(LoadHandlerKind::Field)
            | <BitField<bool, 17, 1>>::encode::<{ BIT_FIELD_SHIFT_17 }>(is_in_object)
            | <BitField<bool, 18, 1>>::encode::<{ BIT_FIELD_SHIFT_18 }>(is_double)
            | BitField::<u32, 6, 11, u32>::encode::<{ BitField::<u32, 6, 11, u32>::MAX }, { BIT_FIELD_SHIFT_6 }>(
                offset_in_words as u32,
            )) as i32;
        if descriptor_index.is_found() {
            config |= BitField::<u32, 19, 11, u32>::encode::<
                { BitField::<u32, 19, 11, u32>::MAX },
                { BIT_FIELD_SHIFT_19 },
            >(descriptor_index.as_int() as u32) as i32;
        }
        Smi::from31_bit_pattern(config)
    }

    /// Creates a Smi-handler for loading a cached constant from fast
    /// prototype object.
    #[inline]
    pub unsafe fn load_constant_from_prototype(isolate: *mut Isolate) -> Handle<Smi> {
        let config = <BitField<LoadHandlerKind, 0, 4>>::encode(LoadHandlerKind::ConstantFromPrototype) as i32;
        handle::<TaggedSmi, Smi>(Smi::from_int(config), isolate)
    }

    /// Creates a Smi-handler for calling a getter on a fast object.
    #[inline]
    pub unsafe fn load_accessor_from_prototype(isolate: *mut Isolate) -> DirectHandle<Smi> {
        let config = <BitField<LoadHandlerKind, 0, 4>>::encode(LoadHandlerKind::AccessorFromPrototype) as i32;
        direct_handle_tagged::<TaggedSmi, Smi>(Smi::from_int(config), isolate)
    }

    /// Creates a Smi-handler for calling a getter on a proxy.
    #[inline]
    pub unsafe fn load_proxy(isolate: *mut Isolate) -> Handle<Smi> {
        let config = <BitField<LoadHandlerKind, 0, 4>>::encode(LoadHandlerKind::Proxy) as i32;
        handle::<TaggedSmi, Smi>(Smi::from_int(config), isolate)
    }

    #[inline]
    pub unsafe fn is_fast_proxy_handler(
        handler: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool {
        let mut heap_object = TaggedHeapObject::new();
        if !handler.base.get_heap_object_with_result_weak(&raw mut heap_object) {
            return false;
        }
        let mut data_handler = <Tagged<DataHandler>>::new();
        if try_cast::<TaggedHeapObject, Tagged<DataHandler>, DataHandler, HeapObject, (), (), (), (), (), (), false>(
            heap_object,
            &raw mut data_handler,
        ) {
            if DataHandler::data_field_count(data_handler.arrow()) != Self::PROXY_DATA_FIELD_COUNT {
                return false;
            }
            return true;
        }
        false
    }

    /// Creates a Smi-handler for loading a native data property from fast object.
    #[inline]
    pub unsafe fn load_native_data_property(isolate: *mut Isolate, descriptor: InternalIndex) -> Handle<Smi> {
        let config = (<BitField<LoadHandlerKind, 0, 4>>::encode(LoadHandlerKind::NativeDataProperty)
            | BitField::<u32, 6, 10, u32>::encode::<{ BitField::<u32, 6, 10, u32>::MAX }, { BIT_FIELD_SHIFT_6 }>(
                descriptor.as_int() as u32,
            )) as i32;
        handle::<TaggedSmi, Smi>(Smi::from_int(config), isolate)
    }

    /// Creates a Smi-handler for calling a native getter on a fast object.
    #[inline]
    pub unsafe fn load_api_getter(isolate: *mut Isolate) -> Handle<Smi> {
        let config = <BitField<LoadHandlerKind, 0, 4>>::encode(LoadHandlerKind::ApiGetter) as i32;
        handle::<TaggedSmi, Smi>(Smi::from_int(config), isolate)
    }

    /// Creates a Smi-handler for loading a Module export.
    /// |index| is the index to the "value" slot in the Module's "exports"
    /// dictionary.
    #[inline]
    pub unsafe fn load_module_export(isolate: *mut Isolate, index: i32) -> Handle<Smi> {
        let config = (<BitField<LoadHandlerKind, 0, 4>>::encode(LoadHandlerKind::ModuleExport)
            | BitField::<u32, 6, 25, u32>::encode::<{ BitField::<u32, 6, 25, u32>::MAX }, { BIT_FIELD_SHIFT_6 }>(
                index as u32,
            )) as i32;
        handle::<TaggedSmi, Smi>(Smi::from_int(config), isolate)
    }

    /// Creates a Smi-handler for loading a non-existent property. Works only as
    /// a part of prototype chain check.
    #[inline]
    pub unsafe fn load_non_existent(isolate: *mut Isolate) -> Handle<Smi> {
        let config = <BitField<LoadHandlerKind, 0, 4>>::encode(LoadHandlerKind::NonExistent) as i32;
        handle::<TaggedSmi, Smi>(Smi::from_int(config), isolate)
    }

    /// Creates a Smi-handler for loading an element.
    #[inline]
    pub unsafe fn load_element(
        isolate: *mut Isolate,
        elements_kind: ElementsKind,
        is_js_array: bool,
        load_mode: KeyedAccessLoadMode,
    ) -> Handle<Smi> {
        let config = (<BitField<LoadHandlerKind, 0, 4>>::encode(LoadHandlerKind::Element)
            | <BitField<bool, 6, 1>>::encode::<{ BIT_FIELD_SHIFT_6 }>(load_mode_handles_oob(load_mode))
            | <BitField<ElementsKind, 9, 8>>::encode::<{ BIT_FIELD_SHIFT_9 }>(elements_kind)
            | <BitField<bool, 8, 1>>::encode::<{ BIT_FIELD_SHIFT_8 }>(load_mode_handles_holes(load_mode))
            | <BitField<bool, 7, 1>>::encode::<{ BIT_FIELD_SHIFT_7 }>(is_js_array)) as i32;
        handle::<TaggedSmi, Smi>(Smi::from_int(config), isolate)
    }

    #[inline]
    pub unsafe fn transition_and_load_element(
        isolate: *mut Isolate,
        kind_after_transition: ElementsKind,
        load_mode: KeyedAccessLoadMode,
    ) -> Handle<Smi> {
        let config = (<BitField<LoadHandlerKind, 0, 4>>::encode(LoadHandlerKind::ElementWithTransition)
            | <BitField<bool, 6, 1>>::encode::<{ BIT_FIELD_SHIFT_6 }>(load_mode_handles_oob(load_mode))
            | <BitField<ElementsKind, 9, 8>>::encode::<{ BIT_FIELD_SHIFT_9 }>(kind_after_transition)
            | <BitField<bool, 8, 1>>::encode::<{ BIT_FIELD_SHIFT_8 }>(load_mode_handles_holes(load_mode))
            | <BitField<bool, 7, 1>>::encode::<{ BIT_FIELD_SHIFT_7 }>(true)) as i32;
        handle::<TaggedSmi, Smi>(Smi::from_int(config), isolate)
    }

    /// Creates a Smi-handler for loading from a String.
    #[inline]
    pub unsafe fn load_indexed_string(isolate: *mut Isolate, load_mode: KeyedAccessLoadMode) -> Handle<Smi> {
        let config = (<BitField<LoadHandlerKind, 0, 4>>::encode(LoadHandlerKind::IndexedString)
            | <BitField<bool, 6, 1>>::encode::<{ BIT_FIELD_SHIFT_6 }>(load_mode_handles_oob(load_mode)))
            as i32;
        handle::<TaggedSmi, Smi>(Smi::from_int(config), isolate)
    }
}

impl StoreHandler {
    /// Creates a Smi-handler for storing a property to a global proxy object.
    #[inline]
    pub unsafe fn store_global_proxy(isolate: *mut Isolate) -> DirectHandle<Smi> {
        let config = <BitField<StoreHandlerKind, 0, 4>>::encode(StoreHandlerKind::GlobalProxy) as i32;
        direct_handle_tagged::<TaggedSmi, Smi>(Smi::from_int(config), isolate)
    }

    /// Creates a Smi-handler for storing a property to a slow object.
    #[inline]
    pub unsafe fn store_normal(isolate: *mut Isolate) -> Handle<Smi> {
        let config = <BitField<StoreHandlerKind, 0, 4>>::encode(StoreHandlerKind::Normal) as i32;
        handle::<TaggedSmi, Smi>(Smi::from_int(config), isolate)
    }

    /// Creates a Smi-handler for storing a property to an object with an
    /// interceptor. Works only as a part of full handler
    /// (store_through_prototype(..) or store_interceptor_holder_is_receiver(..)).
    #[inline]
    pub unsafe fn store_interceptor(non_masking: bool) -> TaggedSmi {
        let config = (<BitField<StoreHandlerKind, 0, 4>>::encode(StoreHandlerKind::Interceptor)
            | <BitField<bool, 6, 1>>::encode::<{ BIT_FIELD_SHIFT_6 }>(non_masking)) as i32;
        Smi::from_int(config)
    }

    #[inline]
    pub unsafe fn store_sloppy_arguments_builtin(isolate: *mut Isolate, mode: KeyedAccessStoreMode) -> Handle<Code> {
        match mode {
            KeyedAccessStoreMode::InBounds => {
                Builtins::code_handle(Isolate::builtins(isolate), builtin::KeyedStoreIC_SloppyArguments_InBounds)
            }
            KeyedAccessStoreMode::GrowAndHandleCOW => Builtins::code_handle(
                Isolate::builtins(isolate),
                builtin::KeyedStoreIC_SloppyArguments_NoTransitionGrowAndHandleCOW,
            ),
            KeyedAccessStoreMode::IgnoreTypedArrayOOB => Builtins::code_handle(
                Isolate::builtins(isolate),
                builtin::KeyedStoreIC_SloppyArguments_NoTransitionIgnoreTypedArrayOOB,
            ),
            KeyedAccessStoreMode::HandleCOW => Builtins::code_handle(
                Isolate::builtins(isolate),
                builtin::KeyedStoreIC_SloppyArguments_NoTransitionHandleCOW,
            ),
        }
    }

    #[inline]
    pub unsafe fn store_fast_element_builtin(isolate: *mut Isolate, mode: KeyedAccessStoreMode) -> Handle<Code> {
        match mode {
            KeyedAccessStoreMode::InBounds => {
                Builtins::code_handle(Isolate::builtins(isolate), builtin::StoreFastElementIC_InBounds)
            }
            KeyedAccessStoreMode::GrowAndHandleCOW => Builtins::code_handle(
                Isolate::builtins(isolate),
                builtin::StoreFastElementIC_NoTransitionGrowAndHandleCOW,
            ),
            KeyedAccessStoreMode::IgnoreTypedArrayOOB => Builtins::code_handle(
                Isolate::builtins(isolate),
                builtin::StoreFastElementIC_NoTransitionIgnoreTypedArrayOOB,
            ),
            KeyedAccessStoreMode::HandleCOW => {
                Builtins::code_handle(Isolate::builtins(isolate), builtin::StoreFastElementIC_NoTransitionHandleCOW)
            }
        }
    }

    #[inline]
    pub unsafe fn elements_transition_and_store_builtin(
        isolate: *mut Isolate,
        mode: KeyedAccessStoreMode,
    ) -> DirectHandle<Code> {
        match mode {
            KeyedAccessStoreMode::InBounds => DirectHandle::<Code>::from_handle(Builtins::code_handle(
                Isolate::builtins(isolate),
                builtin::ElementsTransitionAndStore_InBounds,
            )),
            KeyedAccessStoreMode::GrowAndHandleCOW => DirectHandle::<Code>::from_handle(Builtins::code_handle(
                Isolate::builtins(isolate),
                builtin::ElementsTransitionAndStore_NoTransitionGrowAndHandleCOW,
            )),
            KeyedAccessStoreMode::IgnoreTypedArrayOOB => DirectHandle::<Code>::from_handle(Builtins::code_handle(
                Isolate::builtins(isolate),
                builtin::ElementsTransitionAndStore_NoTransitionIgnoreTypedArrayOOB,
            )),
            KeyedAccessStoreMode::HandleCOW => DirectHandle::<Code>::from_handle(Builtins::code_handle(
                Isolate::builtins(isolate),
                builtin::ElementsTransitionAndStore_NoTransitionHandleCOW,
            )),
        }
    }

    /// Creates a Smi-handler for storing a property.
    /// "Slow" calls the runtime, "Generic" uses the generic KeyedStore builtin.
    #[inline]
    pub unsafe fn store_slow(store_mode: KeyedAccessStoreMode) -> TaggedSmi {
        let config = (<BitField<StoreHandlerKind, 0, 4>>::encode(StoreHandlerKind::Slow)
            | <BitField<KeyedAccessStoreMode, 6, 2>>::encode(store_mode)) as i32;
        Smi::from_int(config)
    }

    #[inline]
    pub unsafe fn store_slow_isolate(isolate: *mut Isolate, store_mode: KeyedAccessStoreMode) -> Handle<Smi> {
        handle::<TaggedSmi, Smi>(Self::store_slow(store_mode), isolate)
    }

    #[inline]
    pub unsafe fn store_generic_with_isolate(isolate: *mut Isolate) -> Handle<Smi> {
        handle::<TaggedSmi, Smi>(Self::store_generic(), isolate)
    }

    #[inline]
    pub unsafe fn store_generic() -> TaggedSmi {
        Smi::from_int(<BitField<StoreHandlerKind, 0, 4>>::encode(StoreHandlerKind::Generic) as i32)
    }

    /// Creates a Smi-handler for storing a property on a proxy.
    #[inline]
    pub unsafe fn store_proxy_with_isolate(isolate: *mut Isolate) -> Handle<Smi> {
        handle::<TaggedSmi, Smi>(Self::store_proxy(), isolate)
    }

    #[inline]
    pub unsafe fn store_proxy() -> TaggedSmi {
        let config = <BitField<StoreHandlerKind, 0, 4>>::encode(StoreHandlerKind::Proxy) as i32;
        Smi::from_int(config)
    }

    #[inline]
    pub unsafe fn store_field(
        isolate: *mut Isolate,
        kind: StoreHandlerKind,
        descriptor: InternalIndex,
        field_index: FieldIndex,
        representation: Representation,
    ) -> Handle<Smi> {
        let config = (<BitField<StoreHandlerKind, 0, 4>>::encode(kind)
            | <BitField<bool, 16, 1>>::encode::<{ BIT_FIELD_SHIFT_16 }>(field_index.is_inobject())
            | <BitField<RepresentationKind, 17, 3>>::encode(representation.kind())
            | BitField::<u32, 6, 10, u32>::encode::<{ BitField::<u32, 6, 10, u32>::MAX }, { BIT_FIELD_SHIFT_6 }>(
                descriptor.as_int() as u32,
            )
            | BitField::<u32, 20, 11, u32>::encode::<{ BitField::<u32, 20, 11, u32>::MAX }, { BIT_FIELD_SHIFT_20 }>(
                field_index.offset_in_words() as u32,
            )) as i32;
        handle::<TaggedSmi, Smi>(Smi::from_int(config), isolate)
    }

    /// Creates a Smi-handler for storing a field to fast object.
    #[inline]
    pub unsafe fn store_field_internal_index(
        isolate: *mut Isolate,
        descriptor: InternalIndex,
        field_index: FieldIndex,
        constness: PropertyConstness,
        representation: Representation,
    ) -> Handle<Smi> {
        let kind: StoreHandlerKind = if matches!(constness, PropertyConstness::Mutable) {
            StoreHandlerKind::Field
        } else {
            StoreHandlerKind::ConstField
        };
        Self::store_field(isolate, kind, descriptor, field_index, representation)
    }

    /// Creates a Smi-handler for storing a native data property on a fast object.
    #[inline]
    pub unsafe fn store_native_data_property(isolate: *mut Isolate, descriptor: InternalIndex) -> Handle<Smi> {
        let config = (<BitField<StoreHandlerKind, 0, 4>>::encode(StoreHandlerKind::NativeDataProperty)
            | BitField::<u32, 6, 10, u32>::encode::<{ BitField::<u32, 6, 10, u32>::MAX }, { BIT_FIELD_SHIFT_6 }>(
                descriptor.as_int() as u32,
            )) as i32;
        handle::<TaggedSmi, Smi>(Smi::from_int(config), isolate)
    }

    /// Creates a Smi-handler for calling a setter on a fast object.
    #[inline]
    pub unsafe fn store_accessor_from_prototype(isolate: *mut Isolate) -> DirectHandle<Smi> {
        let config = <BitField<StoreHandlerKind, 0, 4>>::encode(StoreHandlerKind::AccessorFromPrototype) as i32;
        direct_handle_tagged::<TaggedSmi, Smi>(Smi::from_int(config), isolate)
    }

    /// Creates a Smi-handler for calling a native setter on a fast object.
    #[inline]
    pub unsafe fn store_api_setter(isolate: *mut Isolate) -> DirectHandle<Smi> {
        let config = <BitField<StoreHandlerKind, 0, 4>>::encode(StoreHandlerKind::ApiSetter) as i32;
        direct_handle_tagged::<TaggedSmi, Smi>(Smi::from_int(config), isolate)
    }
}

#[inline]
pub unsafe fn set_bit_field_value<const N: i32, const M: u32, const K: i32>(
    smi_handler: TaggedSmi,
    value: bool,
) -> TaggedSmi {
    let mut config = smi_handler.value();
    config = <BitField<bool, N, 1>>::update::<M, K, 0>(config as u32, value) as i32;
    Smi::from_int(config)
}

/// TODO(ishell): Remove templatezation once we move common bits from
/// Load/StoreHandler to the base class.
pub unsafe fn init_prototype_checks_impl<ICHandler: Copy>(
    isolate: *mut Isolate,
    handler: DirectHandle<ICHandler>,
    smi_handler: *mut TaggedSmi,
    lookup_start_object_map: DirectHandle<Map>,
    data1: MaybeObjectDirectHandle,
    maybe_data2: MaybeObjectDirectHandle,
) -> i32 {
    let mut data_size: i32 = 1;
    // Holder-is-lookup-start-object case itself does not add entries unless
    // there is an optional data2 value provided.

    if is_primitive_map(lookup_start_object_map.deref())
        || Map::is_access_check_needed(lookup_start_object_map.arrow().arrow().arrow())
    {
        // The validity cell check for primitive and global proxy receivers does
        // not guarantee that certain native context ever had access to other
        // native context. However, a handler created for one native context could
        // be used in another native context through the megamorphic stub cache.
        // So we record the original native context to which this handler
        // corresponds in the validity cell.
        // Enable access checks on the lookup start object.
        *smi_handler =
            set_bit_field_value::<4, { <BitField<bool, 4, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_4 }>(*smi_handler, true);
    } else if Map::is_dictionary_map(lookup_start_object_map.arrow().arrow().arrow())
        && !is_js_global_object_map(lookup_start_object_map.deref())
    {
        // Enable lookup on lookup start object.
        *smi_handler =
            set_bit_field_value::<5, { <BitField<bool, 5, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_5 }>(*smi_handler, true);
    }
    if !maybe_data2.is_null() {
        data_size = data_size.wrapping_add(1);
    }
    data_size
}

pub unsafe fn init_prototype_checks_impl_fill_handler<ICHandler: Copy>(
    isolate: *mut Isolate,
    handler: DirectHandle<ICHandler>,
    smi_handler: *mut TaggedSmi,
    lookup_start_object_map: DirectHandle<Map>,
    data1: MaybeObjectDirectHandle,
    maybe_data2: MaybeObjectDirectHandle,
) -> i32 {
    let mut data_size: i32 = 1;
    // Holder-is-lookup-start-object case itself does not add entries unless
    // there is an optional data2 value provided.

    if is_primitive_map(lookup_start_object_map.deref())
        || Map::is_access_check_needed(lookup_start_object_map.arrow().arrow().arrow())
    {
        // The validity cell check for primitive and global proxy receivers does
        // not guarantee that certain native context ever had access to other
        // native context. However, a handler created for one native context could
        // be used in another native context through the megamorphic stub cache.
        // So we record the original native context to which this handler
        // corresponds in the validity cell.
    } else if Map::is_dictionary_map(lookup_start_object_map.arrow().arrow().arrow())
        && !is_js_global_object_map(lookup_start_object_map.deref())
    {
    }
    DataHandler::set_data1(
        handler.arrow().arrow().arrow() as *mut DataHandler,
        data1.deref(),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    if !maybe_data2.is_null() {
        // This value will go either to data2 or data3 slot depending on whether
        // data2 slot is already occupied by native context.
        if data_size == 1 {
            DataHandler::set_data2(
                handler.arrow().arrow().arrow() as *mut DataHandler,
                maybe_data2.deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else {
            DataHandler::set_data3(
                handler.arrow().arrow().arrow() as *mut DataHandler,
                maybe_data2.deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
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
pub unsafe fn get_handler_data_size<ICHandler: Copy>(
    isolate: *mut Isolate,
    smi_handler: *mut TaggedSmi,
    lookup_start_object_map: DirectHandle<Map>,
    data1: MaybeObjectDirectHandle,
    maybe_data2: MaybeObjectDirectHandle,
) -> i32 {
    init_prototype_checks_impl::<ICHandler>(
        isolate,
        DirectHandle::<ICHandler>::new(),
        smi_handler,
        lookup_start_object_map,
        data1,
        maybe_data2,
    )
}

pub unsafe fn init_prototype_checks<ICHandler: Copy>(
    isolate: *mut Isolate,
    handler: DirectHandle<ICHandler>,
    lookup_start_object_map: DirectHandle<Map>,
    data1: MaybeObjectDirectHandle,
    maybe_data2: MaybeObjectDirectHandle,
) {
    init_prototype_checks_impl_fill_handler::<ICHandler>(
        isolate,
        handler,
        std::ptr::null_mut::<TaggedSmi>(),
        lookup_start_object_map,
        data1,
        maybe_data2,
    );
}

impl LoadHandler {
    /// Creates a data handler that represents a prototype chain check followed
    /// by given Smi-handler that encoded a load from the holder.
    pub unsafe fn load_from_prototype(
        isolate: *mut Isolate,
        lookup_start_object_map: DirectHandle<Map>,
        holder: DirectHandle<JSReceiver>,
        mut smi_handler: TaggedSmi,
        maybe_data1: MaybeObjectDirectHandle,
        maybe_data2: MaybeObjectDirectHandle,
    ) -> Handle<Self> {
        let data1: MaybeObjectDirectHandle = if maybe_data1.is_null() {
            MaybeObjectDirectHandle::weak(DirectHandle::<Object>::from_direct_handle_js_receiver(holder))
        } else {
            maybe_data1
        };
        let data_size =
            get_handler_data_size::<Self>(isolate, &raw mut smi_handler, lookup_start_object_map, data1, maybe_data2);
        let validity_cell =
            DirectHandle::<Union<Smi, Cell>>::from_handle(Map::get_or_create_prototype_chain_validity_cell(
                lookup_start_object_map,
                isolate,
                std::ptr::null_mut::<DirectHandle<PrototypeInfo>>(),
            ));
        // There must be a validity cell in case access check is needed.
        // ICs support access checks only for JSGlobalProxy objects and they are
        // guaranteed to have validity cell.
        let handler = Factory::new_load_handler(Isolate::factory(isolate), data_size, AllocationType::Old);
        DataHandler::set_smi_handler(handler.arrow().arrow() as *mut DataHandler, smi_handler);
        DataHandler::set_validity_cell(
            handler.arrow().arrow() as *mut DataHandler,
            validity_cell.deref_2(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        init_prototype_checks::<Self>(
            isolate,
            direct_handle::<Self>(handler),
            lookup_start_object_map,
            data1,
            maybe_data2,
        );
        handler
    }

    pub unsafe fn load_non_existent_with_lookup_start_object_map(
        isolate: *mut Isolate,
        lookup_start_object_map: DirectHandle<Map>,
    ) -> Handle<Object> {
        let mut smi_handler =
            Smi::from_int(<BitField<LoadHandlerKind, 0, 4>>::encode(LoadHandlerKind::NonExistent) as i32);
        let data1 =
            MaybeObjectDirectHandle::with_object(DirectHandle::<Object>::from_handle_null(
                FactoryBase::<Factory>::null_value(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
            ));
        let data_size = get_handler_data_size::<Self>(
            isolate,
            &raw mut smi_handler,
            lookup_start_object_map,
            data1,
            MaybeObjectDirectHandle::new(),
        );
        let mut prototype_info = DirectHandle::<PrototypeInfo>::new();
        let validity_cell = DirectHandle::<Union<Smi, Cell>>::from_handle(
            Map::get_or_create_prototype_chain_validity_cell(lookup_start_object_map, isolate, &raw mut prototype_info),
        );
        // There must be a validity cell in case access check is needed.
        // ICs support access checks only for JSGlobalProxy objects and they are
        // guaranteed to have validity cell.
        // Try to fetch cached handler if it was already created.
        let handler_index: i32;
        if validity_cell.deref_2().base.base.eq(Map::NO_VALIDITY_CELL_SENTINEL.base) {
            // Lookup on lookup start object isn't supported in case of a simple smi
            // handler.
            if !<BitField<bool, 5, 1>>::decode::<{ <BitField<bool, 5, 1>>::MASK_BOOL }>(smi_handler.value() as u32) {
                return Handle::from_handle::<Smi>(handle::<TaggedSmi, Smi>(smi_handler, isolate));
            }
            // Handlers with Smi validity cells are not cacheable.
            handler_index = -1;
        } else {
            // |smi_handler| already has do-access-check-on-lookup or lookup-on-receiver
            // bits set if necessary, so just use them in order to figure out the index
            // of the cached non-existent handler.
            let config = smi_handler.value();
            let non_default_mask = <BitField<bool, 4, 1>>::MASK_BOOL | <BitField<bool, 5, 1>>::MASK_BOOL;
            if (config as u32 & non_default_mask) != 0 {
                if (config as u32 & <BitField<bool, 5, 1>>::MASK_BOOL) != 0 {
                    handler_index = CachedHandlerIndex::LoadNonExistentHandlerWithLookupOnReceiver as i32;
                } else {
                    // This is a less often used version, we don't cache it.
                    handler_index = -1;
                }
            } else {
                handler_index = CachedHandlerIndex::LoadNonExistentHandlerDefault as i32;
            }
            if handler_index >= 0 {
                let maybe_handler =
                    PrototypeInfo::cached_handler(prototype_info.arrow().arrow().arrow(), handler_index);
                if !HeapObject::is_smi::<Union<Smi, Self>>(maybe_handler) {
                    let handler =
                        cast::<TaggedUnion<Union<Smi, Self>, TaggedObject>, Tagged<Self>, Self, Union<Smi, Self>>(
                            maybe_handler,
                        );
                    // Handler's validity cell must be the up-to-date one.
                    return Handle::from_handle::<Self>(handle::<Tagged<Self>, Self>(handler, isolate));
                }
                // Proceed with allocating a handler and caching it in prototype info.
            }
        }
        let handler = Factory::new_load_handler(Isolate::factory(isolate), data_size, AllocationType::Old);
        DataHandler::set_smi_handler(handler.arrow().arrow() as *mut DataHandler, smi_handler);
        DataHandler::set_validity_cell(
            handler.arrow().arrow() as *mut DataHandler,
            validity_cell.deref_2(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        init_prototype_checks::<Self>(
            isolate,
            direct_handle::<Self>(handler),
            lookup_start_object_map,
            data1,
            MaybeObjectDirectHandle::new(),
        );
        if handler_index >= 0 {
            PrototypeInfo::set_cached_handler(
                prototype_info.arrow().arrow().arrow(),
                handler_index,
                TaggedUnion::<Union<Smi, Self>, TaggedObject>::from_tagged::<Self>(handler.deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        Handle::from_handle::<Self>(handler)
    }

    pub unsafe fn load_proxy_fast(
        isolate: *mut Isolate,
        target_map: DirectHandle<Map>,
        handler_map: DirectHandle<Map>,
        get_smi_handler: DirectHandle<Smi>,
        trap_method: DirectHandle<Object>,
    ) -> Handle<Self> {
        let smi_handler = Self::load_proxy(isolate);
        let handler =
            Factory::new_load_handler(Isolate::factory(isolate), Self::PROXY_DATA_FIELD_COUNT, AllocationType::Old);
        DataHandler::set_smi_handler(handler.arrow().arrow() as *mut DataHandler, smi_handler.deref_smi());
        DataHandler::set_validity_cell(
            handler.arrow().arrow() as *mut DataHandler,
            TaggedUnion::<Union<Smi, Cell>, TaggedObject>::from_tagged_smi(Map::NO_VALIDITY_CELL_SENTINEL),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // data1: target map
        DataHandler::set_data1(handler.arrow().arrow() as *mut DataHandler, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_heap_object_weak(make_weak_heap_object(cast::<Tagged<Map>, TaggedHeapObject, HeapObject, Map>(target_map.deref()))), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        // LoadIC
        // data2: handler map
        DataHandler::set_data2(handler.arrow().arrow() as *mut DataHandler, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_heap_object_weak(make_weak_heap_object(cast::<Tagged<Map>, TaggedHeapObject, HeapObject, Map>(handler_map.deref()))), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        // data3: smi handler
        DataHandler::set_data3(
            handler.arrow().arrow() as *mut DataHandler,
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_smi(
                get_smi_handler.deref_smi(),
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // CallIC
        // data4: trap method
        DataHandler::set_data4(handler.arrow().arrow() as *mut DataHandler, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_heap_object_weak(make_weak_heap_object(cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(trap_method.deref_object()))), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        // data5: counter
        DataHandler::set_data5(
            handler.arrow().arrow() as *mut DataHandler,
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_smi(
                Smi::zero(),
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        handler
    }
}

impl DataHandler {
    /// Returns true if the IC handlers {a} and {b} are identical or known to
    /// behave the same way. Fast proxy handlers are freshly allocated on every IC
    /// miss and are therefore compared by content.
    pub unsafe fn are_equivalent(a: *const MaybeObjectDirectHandle, b: *const MaybeObjectDirectHandle) -> bool {
        if (*a).is_identical_to(b) {
            return true;
        }
        if (*a).is_null() || (*b).is_null() {
            return false;
        }
        if LoadHandler::is_fast_proxy_handler((*a).deref()) && LoadHandler::is_fast_proxy_handler((*b).deref()) {
            let handler_a = cast::<TaggedHeapObject, Tagged<Self>, Self, HeapObject>(
                (*a).deref().base.get_heap_object_assume_strong(),
            );
            let handler_b = cast::<TaggedHeapObject, Tagged<Self>, Self, HeapObject>(
                (*b).deref().base.get_heap_object_assume_strong(),
            );
            // Compare all data fields except for the counter, which does not affect
            // the behavior of the handler. Update this when changing the layout of
            // fast proxy handlers (see load_proxy_fast above).
            const { assert!(LoadHandler::PROXY_DATA_FIELD_COUNT == 5) };
            const { assert!(LoadHandler::PROXY_COUNTER_DATA_INDEX == 5) };
            return Self::data1(handler_a.arrow()).base.eq(Self::data1(handler_b.arrow()).base)
                && Self::data2(handler_a.arrow()).base.eq(Self::data2(handler_b.arrow()).base)
                && Self::data3(handler_a.arrow()).base.eq(Self::data3(handler_b.arrow()).base)
                && Self::data4(handler_a.arrow()).base.eq(Self::data4(handler_b.arrow()).base);
        }
        false
    }
}

impl LoadHandler {
    /// Creates handler for loading a property from a lookup start object with an
    /// interceptor.
    pub unsafe fn load_interceptor_holder_is_lookup_startup_object(
        isolate: *mut Isolate,
        lookup_start_object_map: DirectHandle<Map>,
        interceptor_info: DirectHandle<InterceptorInfo>,
    ) -> Handle<Self> {
        let mut smi_handler =
            Self::load_interceptor(InterceptorInfo::non_masking(interceptor_info.arrow().arrow().arrow()));
        let access_check_needed = Map::is_access_check_needed(lookup_start_object_map.arrow().arrow().arrow());
        // Enable access checks on the lookup start object if needed.
        smi_handler = set_bit_field_value::<4, { <BitField<bool, 4, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_4 }>(
            smi_handler,
            access_check_needed,
        );
        // This handler doesn't set LookupOnLookupStartObjectBits because
        // interceptor callbacks should be called before the own property lookup,
        // while if this bit was set the IC dispatcher would perform the own lookup
        // even before interpreting the IC kind value.

        let mut validity_cell = DirectHandle::<Union<Smi, Cell>>::new();
        if access_check_needed || InterceptorInfo::non_masking(interceptor_info.arrow().arrow().arrow()) {
            // Validity cell in required for access check (it caches the respective
            // NativeContext) and it's required for the non-masking case to guard
            // against modifications of the whole prototype chain.
            validity_cell =
                DirectHandle::<Union<Smi, Cell>>::from_handle(Map::get_or_create_prototype_chain_validity_cell(
                    lookup_start_object_map,
                    isolate,
                    std::ptr::null_mut::<DirectHandle<PrototypeInfo>>(),
                ));
        }
        let data_size: i32 = 2; // null (holder) + interceptor_info.
        let handler = Factory::new_load_handler(Isolate::factory(isolate), data_size, AllocationType::Old);
        DataHandler::set_smi_handler(handler.arrow().arrow() as *mut DataHandler, smi_handler);
        DataHandler::set_validity_cell(
            handler.arrow().arrow() as *mut DataHandler,
            if validity_cell.is_null() {
                TaggedUnion::<Union<Smi, Cell>, TaggedObject>::from_tagged_smi(Map::NO_VALIDITY_CELL_SENTINEL)
            } else {
                validity_cell.deref_2()
            },
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        DataHandler::set_data1(
            handler.arrow().arrow() as *mut DataHandler,
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_weak::<
                Null,
            >(make_weak_null(ReadOnlyRoots::from_isolate(isolate).null_value())),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        DataHandler::set_data2(
            handler.arrow().arrow() as *mut DataHandler,
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged::<
                InterceptorInfo,
            >(interceptor_info.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        handler
    }

    /// Decodes the KeyedAccessLoadMode from a {handler}.
    pub unsafe fn get_keyed_access_load_mode(
        handler: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> KeyedAccessLoadMode {
        if HeapObject::is_smi_maybe_object(handler) {
            let raw_handler = handler.base.to_smi().value();
            let kind = <BitField<LoadHandlerKind, 0, 4>>::decode(raw_handler as u32);
            if matches!(kind, LoadHandlerKind::Element | LoadHandlerKind::IndexedString) {
                let handle_oob =
                    <BitField<bool, 6, 1>>::decode::<{ <BitField<bool, 6, 1>>::MASK_BOOL }>(raw_handler as u32);
                let handle_holes =
                    <BitField<bool, 8, 1>>::decode::<{ <BitField<bool, 8, 1>>::MASK_BOOL }>(raw_handler as u32);
                return create_keyed_access_load_mode(handle_oob, handle_holes);
            }
        }
        KeyedAccessLoadMode::InBounds
    }
}

impl StoreHandler {
    /// Decodes the KeyedAccessStoreMode from a {handler}.
    pub unsafe fn get_keyed_access_store_mode(
        handler: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> KeyedAccessStoreMode {
        if HeapObject::is_smi_maybe_object(handler) {
            let raw_handler = handler.base.to_smi().value();
            let kind = <BitField<StoreHandlerKind, 0, 4>>::decode(raw_handler as u32);
            // All the handlers except the Slow Handler that use tshe
            // KeyedAccessStoreMode, compute it using keyed_access_store_mode_for_builtin
            // method. Hence if any other Handler get to this path, just return
            // KeyedAccessStoreMode::InBounds.
            if !matches!(kind, StoreHandlerKind::Slow) {
                return KeyedAccessStoreMode::InBounds;
            }
            let store_mode = <BitField<KeyedAccessStoreMode, 6, 2>>::decode(raw_handler as u32);
            return store_mode;
        }
        KeyedAccessStoreMode::InBounds
    }

    pub unsafe fn store_element_transition(
        isolate: *mut Isolate,
        receiver_map: DirectHandle<Map>,
        transition: DirectHandle<Map>,
        store_mode: KeyedAccessStoreMode,
        prev_validity_cell: MaybeDirectHandle<Union<Smi, Cell>>,
    ) -> Handle<Object> {
        let code = Self::elements_transition_and_store_builtin(isolate, store_mode);
        let mut validity_cell = DirectHandle::<Union<Smi, Cell>>::new();
        if !prev_validity_cell.to_handle(&raw mut validity_cell) {
            validity_cell =
                DirectHandle::<Union<Smi, Cell>>::from_handle(Map::get_or_create_prototype_chain_validity_cell(
                    receiver_map,
                    isolate,
                    std::ptr::null_mut::<DirectHandle<PrototypeInfo>>(),
                ));
        }
        let handler = Factory::new_store_handler(Isolate::factory(isolate), 1);
        DataHandler::set_smi_handler_code(handler.arrow().arrow() as *mut DataHandler, code.deref());
        DataHandler::set_validity_cell(
            handler.arrow().arrow() as *mut DataHandler,
            validity_cell.deref_2(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        DataHandler::set_data1(
            handler.arrow().arrow() as *mut DataHandler,
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_weak::<
                Map,
            >(make_weak::<Map>(transition.deref())),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Handle::from_handle::<Self>(handler)
    }

    /// Create a store transition handler which doesn't check prototype chain.
    pub unsafe fn store_own_transition(isolate: *mut Isolate, transition_map: Handle<Map>) -> MaybeObjectHandle {
        let is_dictionary_map = Map::is_dictionary_map(transition_map.arrow().arrow());
        // Declarative handlers don't support access checks.
        // store_own_transition does not involve any prototype checks.
        if is_dictionary_map {
            let config = <BitField<StoreHandlerKind, 0, 4>>::encode(StoreHandlerKind::Normal) as i32;
            MaybeObjectHandle::with_object_tagged(TaggedObject::from_tagged_impl(Smi::from_int(config).base), isolate)
        } else {
            MaybeObjectHandle::weak(Handle::<Object>::from_handle::<Map>(transition_map))
        }
    }

    /// Create a store transition handler with prototype chain validity cell check.
    pub unsafe fn store_transition(isolate: *mut Isolate, transition_map: Handle<Map>) -> MaybeObjectHandle {
        let is_dictionary_map = Map::is_dictionary_map(transition_map.arrow().arrow());
        // We should not create transition handlers for fast prototype maps
        // because they are not reusable anyway.
        // Declarative handlers don't support access checks.
        // Get validity cell value if it is necessary for the handler.
        let mut validity_cell = DirectHandle::<Union<Smi, Cell>>::new();
        if is_dictionary_map || !Map::is_prototype_validity_cell_valid(transition_map.arrow().arrow()) {
            validity_cell =
                DirectHandle::<Union<Smi, Cell>>::from_handle(Map::get_or_create_prototype_chain_validity_cell(
                    DirectHandle::<Map>::from_handle(transition_map),
                    isolate,
                    std::ptr::null_mut::<DirectHandle<PrototypeInfo>>(),
                ));
        }
        if is_dictionary_map {
            let handler = Factory::new_store_handler(Isolate::factory(isolate), 0);
            // Store normal with enabled lookup on receiver.
            let config = (<BitField<StoreHandlerKind, 0, 4>>::encode(StoreHandlerKind::Normal)
                | <BitField<bool, 5, 1>>::encode::<{ BIT_FIELD_SHIFT_5 }>(true)) as i32;
            DataHandler::set_smi_handler(handler.arrow().arrow() as *mut DataHandler, Smi::from_int(config));
            DataHandler::set_validity_cell(
                handler.arrow().arrow() as *mut DataHandler,
                validity_cell.deref_2(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<Self>(handler))
        } else {
            // Ensure the transition map contains a valid prototype validity cell.
            if !validity_cell.is_null() {
                Map::set_prototype_validity_cell(
                    transition_map.arrow().arrow(),
                    validity_cell.deref_2(),
                    RELAXED_STORE,
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
            MaybeObjectHandle::weak(Handle::<Object>::from_handle::<Map>(transition_map))
        }
    }

    pub unsafe fn store_through_prototype(
        isolate: *mut Isolate,
        receiver_map: DirectHandle<Map>,
        holder: DirectHandle<JSReceiver>,
        mut smi_handler: TaggedSmi,
        maybe_data1: MaybeObjectDirectHandle,
        maybe_data2: MaybeObjectDirectHandle,
    ) -> Handle<Object> {
        let data1: MaybeObjectDirectHandle = if maybe_data1.is_null() {
            MaybeObjectDirectHandle::weak(DirectHandle::<Object>::from_direct_handle_js_receiver(holder))
        } else {
            maybe_data1
        };
        let data_size = get_handler_data_size::<Self>(isolate, &raw mut smi_handler, receiver_map, data1, maybe_data2);
        let validity_cell =
            DirectHandle::<Union<Smi, Cell>>::from_handle(Map::get_or_create_prototype_chain_validity_cell(
                receiver_map,
                isolate,
                std::ptr::null_mut::<DirectHandle<PrototypeInfo>>(),
            ));
        // There must be a validity cell in case access check is needed.
        // ICs support access checks only for JSGlobalProxy objects and they are
        // guaranteed to have validity cell.
        let handler = Factory::new_store_handler(Isolate::factory(isolate), data_size);
        DataHandler::set_smi_handler(handler.arrow().arrow() as *mut DataHandler, smi_handler);
        DataHandler::set_validity_cell(
            handler.arrow().arrow() as *mut DataHandler,
            validity_cell.deref_2(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        init_prototype_checks::<Self>(isolate, direct_handle::<Self>(handler), receiver_map, data1, maybe_data2);
        Handle::from_handle::<Self>(handler)
    }

    /// Creates handler for storing a property to receiver object with an
    /// interceptor.
    pub unsafe fn store_interceptor_holder_is_receiver(
        isolate: *mut Isolate,
        lookup_start_object_map: DirectHandle<Map>,
        interceptor_info: DirectHandle<InterceptorInfo>,
    ) -> Handle<Self> {
        let mut smi_handler =
            Self::store_interceptor(InterceptorInfo::non_masking(interceptor_info.arrow().arrow().arrow()));
        let access_check_needed = Map::is_access_check_needed(lookup_start_object_map.arrow().arrow().arrow());
        // Enable access checks on the lookup start object if needed.
        smi_handler = set_bit_field_value::<4, { <BitField<bool, 4, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_4 }>(
            smi_handler,
            access_check_needed,
        );
        // This handler doesn't set LookupOnLookupStartObjectBits because
        // interceptor callbacks should be called before the own property lookup,
        // while if this bit was set the IC dispatcher would perform the own lookup
        // even before interpreting the IC kind value.

        let mut validity_cell = DirectHandle::<Union<Smi, Cell>>::new();
        if access_check_needed || InterceptorInfo::non_masking(interceptor_info.arrow().arrow().arrow()) {
            // Validity cell in required for access check (it caches the respective
            // NativeContext) and it's required for the non-masking case to guard
            // against modifications of the whole prototype chain.
            validity_cell =
                DirectHandle::<Union<Smi, Cell>>::from_handle(Map::get_or_create_prototype_chain_validity_cell(
                    lookup_start_object_map,
                    isolate,
                    std::ptr::null_mut::<DirectHandle<PrototypeInfo>>(),
                ));
        }
        let data_size: i32 = 2; // null (holder) + interceptor_info.
        let handler = Factory::new_store_handler(Isolate::factory(isolate), data_size);
        DataHandler::set_smi_handler(handler.arrow().arrow() as *mut DataHandler, smi_handler);
        DataHandler::set_validity_cell(
            handler.arrow().arrow() as *mut DataHandler,
            if validity_cell.is_null() {
                TaggedUnion::<Union<Smi, Cell>, TaggedObject>::from_tagged_smi(Map::NO_VALIDITY_CELL_SENTINEL)
            } else {
                validity_cell.deref_2()
            },
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        DataHandler::set_data1(
            handler.arrow().arrow() as *mut DataHandler,
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_weak::<
                Null,
            >(make_weak_null(ReadOnlyRoots::from_isolate(isolate).null_value())),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        DataHandler::set_data2(
            handler.arrow().arrow() as *mut DataHandler,
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged::<
                InterceptorInfo,
            >(interceptor_info.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        handler
    }

    pub unsafe fn store_proxy_with_isolate_and_receiver_map(
        isolate: *mut Isolate,
        receiver_map: DirectHandle<Map>,
        proxy: Handle<JSProxy>,
        receiver: DirectHandle<JSReceiver>,
    ) -> Handle<Object> {
        let smi_handler = Self::store_proxy_with_isolate(isolate);
        if receiver.is_identical_to::<JSProxy>(proxy) {
            return Handle::from_handle::<Smi>(smi_handler);
        }
        Self::store_through_prototype(
            isolate,
            receiver_map,
            DirectHandle::<JSReceiver>::from_handle_js_proxy(proxy),
            smi_handler.deref_smi(),
            MaybeObjectDirectHandle::weak(DirectHandle::<Object>::from_handle_js_proxy(proxy)),
            MaybeObjectDirectHandle::new(),
        )
    }
}

impl LoadHandler {
    /// Returns true iff the handler can be used in the "holder != lookup start
    /// object" case.
    pub unsafe fn can_handle_holder_not_lookup_start(handler: TaggedObject) -> bool {
        if HeapObject::is_smi_object(handler) {
            let kind = <BitField<LoadHandlerKind, 0, 4>>::decode(handler.base.to_smi().value() as u32);
            return matches!(kind, LoadHandlerKind::Slow | LoadHandlerKind::NonExistent);
        }
        is_load_handler(handler)
    }
}
