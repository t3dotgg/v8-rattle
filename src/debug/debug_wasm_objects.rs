// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/debug/debug-wasm-objects-inl.h, src/debug/debug-wasm-objects.cc, src/debug/debug-wasm-objects.h

use crate::instance_types;
use crate::include::{v8_isolate, v8_object, v8_primitive};
use crate::include::v8_container::Array;
use crate::include::v8_data::Data;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function_callback::{GetIsolate, Holder, PropertyCallbackInfo, ReturnValue};
use crate::include::v8_internal::NULL_ADDRESS;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::{just_move, nothing_should_throw};
use crate::include::v8_object::{DONT_DELETE, NONE, READ_ONLY, SideEffectType};
use crate::include::v8_primitive::{Integer, NewStringType, Number};
use crate::include::v8_template::{
    ConstructorBehavior, FunctionTemplate, IndexedPropertyHandlerConfiguration, Intercepted,
    NamedPropertyHandlerConfiguration, ObjectTemplate, Signature, Template, property_handler_flags,
};
use crate::include::v8_value::Value;
use crate::lib::array::array;
use crate::lib::memory::{UniquePtrDebugWasmScopeIterator, UniquePtrScopeIterator, make_unique};
use crate::lib::optional::optional;
use crate::lib::span::span;
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::{VectorWasmFunction, VectorWasmGlobal};
use crate::opaque::HeapObjectSizeTag;
use crate::src::api::api::Utils;
use crate::src::api::api_natives::ApiNatives;
use crate::src::base::logging::{check_le_3, unreachable};
use crate::src::base::memory::memory;
use crate::src::base::strings::sn_print_f;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{
    AllocationHint, AllocationType, MinimumCapacity, NewJSObjectType, ShouldThrow, StoreOrigin, TAGGED_SIZE,
};
use crate::src::common::simd128::Simd128;
use crate::src::debug::debug_interface::{ScopeIterator, ScopeIteratorScopeType, ScopeIteratorVariableInfo};
use crate::src::debug::interface_types::Location;
use crate::src::execution::frame_constants::TypedFrameConstants;
use crate::src::execution::frames::{StackFrame, WasmFrame, WasmFrameVtable};
use crate::src::execution::isolate::{Isolate, assign_return_on_exception};
use crate::src::handles::handles::{DirectHandle, DirectHandleNullJSPrototype, Handle, HandleScope, direct_handle_tagged};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle, NULL_MAYBE_HANDLE};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::Context;
use crate::src::objects::dictionary::{
    BaseDictionaryShape, BaseNameDictionary, BaseNameDictionaryShape, Dictionary, NameDictionary, NameDictionaryShape,
};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::fixed_array::{ArrayList, DEFAULT_MODE, FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::hash_table::{BaseShape, HashTable};
use crate::src::objects::heap_object::{
    HeapObject, is_js_function, is_string, is_wasm_array, is_wasm_custom_map, is_wasm_func_ref, is_wasm_struct,
};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::managed::CppGCManagedPtr;
use crate::src::objects::map::Map;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball_predicates::{is_null_object, is_undefined_object, is_wasm_null};
use crate::src::objects::property::Descriptor;
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::property_details::{FROZEN, PropertyCellType, PropertyDetails, Representation};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedSmi};
use crate::src::objects::tagged_field::TaggedField;
use crate::src::objects::union::UnionHeapNumberBigInt;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::wasm::canonical_types::{TypeCanonicalizer, get_type_canonicalizer};
use crate::src::wasm::module_instantiate::PrecreateExternal;
use crate::src::wasm::names_provider::{CanonicalTypeNamesProvider, FunctionNamesBehavior, IndexAsComment, NamesProvider};
use crate::src::wasm::string_builder::StringBuilder;
use crate::src::wasm::struct_types::StructTypeBase;
use crate::src::wasm::value_type::{CanonicalValueType, ValueKind, generic_kind};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_debug::DebugInfo;
use crate::src::wasm::wasm_engine::get_canonical_type_names_provider;
use crate::src::wasm::wasm_module::{WasmModule, get_exports, get_imports};
use crate::src::wasm::wasm_objects::{
    GetFieldValue, WasmArray, WasmCustomMap, WasmFuncRef, WasmInstanceObject, WasmInternalFunction, WasmMemoryObject,
    WasmModuleObject, WasmStruct, WasmTableObject, WasmTrustedInstanceData, WasmTypeInfo,
};
use crate::src::wasm::wasm_value::WasmValue;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmValueObject {
    pub base: JSObject,
}

pub type WasmValueObjectEnum = u32;
impl WasmValueObject {
    pub const WASM_VALUE_FIELDS_START_OFFSET: WasmValueObjectEnum = (JSObject::HEADER_SIZE - 1) as u32;
    pub const TYPE_OFFSET: WasmValueObjectEnum = Self::WASM_VALUE_FIELDS_START_OFFSET + 1;
    pub const TYPE_OFFSET_END: WasmValueObjectEnum = Self::TYPE_OFFSET.wrapping_add(TAGGED_SIZE as u32).wrapping_sub(1);
    pub const VALUE_OFFSET: WasmValueObjectEnum = Self::TYPE_OFFSET_END + 1;
    pub const VALUE_OFFSET_END: WasmValueObjectEnum =
        Self::VALUE_OFFSET.wrapping_add(TAGGED_SIZE as u32).wrapping_sub(1);
    pub const SIZE: WasmValueObjectEnum = Self::VALUE_OFFSET_END + 1;
    pub const SIZE_END: WasmValueObjectEnum = Self::SIZE.wrapping_add(0).wrapping_sub(1);

    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn set_type(this: *mut Self, value: Tagged<String>, mode: WriteBarrierMode) {
        <TaggedField<String, 12>>::store::<12>(
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::for_value_ptr_compressed_maybe_object_slot::<String>(
            &raw mut (*this).base.base.base,
            HeapObject::raw_maybe_weak_field(&raw const (*this).base.base.base, Self::TYPE_OFFSET as i32),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn type_(this: *const Self) -> Tagged<String> {
        let value = <TaggedField<String, 12>>::load::<Tagged<String>, 12>(
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base),
            0,
        );
        value
    }

    #[inline]
    pub unsafe fn set_value(this: *mut Self, value: TaggedObject, mode: WriteBarrierMode) {
        <TaggedField<Object, 16>>::store_object::<16>(
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::for_value_ptr_compressed_maybe_object_slot_object(
            &raw mut (*this).base.base.base,
            HeapObject::raw_maybe_weak_field(&raw const (*this).base.base.base, Self::VALUE_OFFSET as i32),
            value,
            mode,
        );
    }
}

pub unsafe fn to_internal_string(sb: *mut StringBuilder, isolate: *mut Isolate) -> DirectHandle<String> {
    DirectHandle::from_handle(Factory::internalize_utf8_string(
        Isolate::factory(isolate),
        basic_string_view::<i8, CharTraitsI8>::with_s(StringBuilder::start(sb), StringBuilder::length(sb)),
    ))
}

pub unsafe fn get_debug_break_fp(frame: *mut WasmFrame) -> usize {
    let callee_fp = StackFrame::callee_fp(frame as *const StackFrame);
    if callee_fp == NULL_ADDRESS {
        return NULL_ADDRESS;
    }
    let marker = *memory::<isize>(callee_fp.wrapping_add(TypedFrameConstants::FRAME_TYPE_OFFSET as usize));
    if marker != StackFrame::type_to_marker(StackFrame::WASM_DEBUG_BREAK) as isize {
        return NULL_ADDRESS;
    }
    callee_fp
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DebugProxyId {
    FunctionsProxy,
    GlobalsProxy,
    MemoriesProxy,
    TablesProxy,
    ContextProxy,
    LocalsProxy,
    StackProxy,
    StructProxy,
    CustomMapProxy,
    ArrayProxy,
    NumProxies,
}

impl DebugProxyId {
    pub const LastInstanceProxyId: Self = Self::TablesProxy;

    pub const LastProxyId: Self = Self::ArrayProxy;

    pub const NumInstanceProxies: Self = Self::ContextProxy;
}

pub const WASM_VALUE_MAP_INDEX: i32 = DebugProxyId::NumProxies as i32;

pub const NUM_DEBUG_MAPS: i32 = WASM_VALUE_MAP_INDEX + 1;

pub unsafe fn get_or_create_debug_maps(isolate: *mut Isolate) -> DirectHandle<FixedArray> {
    let mut maps = DirectHandle::<FixedArray>::from_handle(Isolate::wasm_debug_maps(isolate));
    if *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
        maps.arrow().arrow().arrow() as *const FixedArrayBase
    )) == 0
    {
        maps = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array_with_holes::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            NUM_DEBUG_MAPS as u32,
            AllocationType::Young,
        ));
        Context::set_wasm_debug_maps(Isolate::native_context(isolate).arrow().arrow() as *mut Context, maps.deref());
    }
    maps
}

/// Creates a Map for the given debug proxy |id| using the |create_template_fn|
/// on-demand and caches this map in the global object. The map is derived from
/// the FunctionTemplate returned by |create_template_fn| and has its prototype
/// set to |null| and is marked non-extensible (by default).
/// TODO(bmeurer): remove the extensibility opt-out and replace it with a proper
/// way to add non-intercepted named properties.
pub unsafe fn get_or_create_debug_proxy_map(
    isolate: *mut Isolate,
    id: DebugProxyId,
    create_template_fn: Option<unsafe fn(*mut v8_isolate::Isolate) -> Local<FunctionTemplate>>,
    make_non_extensible: bool,
) -> DirectHandle<Map> {
    let maps = get_or_create_debug_maps(isolate);
    check_le_3!(
        DebugProxyId::NumProxies as u32,
        *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            maps.arrow().arrow().arrow() as *const FixedArrayBase
        )),
        c"static_cast<uint32_t>(kNumProxies) <= maps->ulength().value()"
    );
    if !FixedArray::is_the_hole(maps.arrow().arrow().arrow(), isolate, id as u32) {
        return direct_handle_tagged::<Tagged<Map>, Map>(
            cast::<TaggedObject, Tagged<Map>, Map, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                maps.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                id as u32,
            )),
            isolate,
        );
    }
    let tmp: Local<FunctionTemplate> = rt::known(create_template_fn)(isolate as *mut v8_isolate::Isolate);
    let fun = ApiNatives::instantiate_function(
        isolate,
        Utils::open_direct_handle_function_template(Local::<FunctionTemplate>::deref(&raw const tmp)),
        MaybeDirectHandle::<Name>::new(),
    )
    .to_handle_checked();
    let map = JSFunction::get_derived_map(
        isolate,
        DirectHandle::<JSFunction>::from_handle(fun),
        DirectHandle::<JSReceiver>::from_handle_js_function(fun),
    )
    .to_handle_checked();
    Map::set_prototype_isolate(
        isolate,
        DirectHandle::<Map>::from_handle(map),
        DirectHandleNullJSPrototype::from_handle_null(FactoryBase::<Factory>::null_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        )),
        true,
    );
    if make_non_extensible {
        Map::set_is_extensible(map.arrow().arrow(), false);
    }
    <TaggedArrayBase<FixedArray, Object>>::set_value(
        maps.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        id as u32,
        TaggedObject::from_tagged_impl(map.deref().base.base),
        DEFAULT_MODE,
    );
    DirectHandle::from_handle(map)
}

/// Base class for debug proxies, offers indexed access. The subclasses
/// need to implement |Count| and |Get| methods appropriately.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexedDebugProxy<T, const ID: u32, Provider> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(T, Provider)>,
}

pub type IndexedDebugProxyFunctionsProxy =
    IndexedDebugProxy<FunctionsProxy, { DebugProxyId::FunctionsProxy as u32 }, WasmInstanceObject>;

pub type IndexedDebugProxyGlobalsProxy =
    IndexedDebugProxy<GlobalsProxy, { DebugProxyId::GlobalsProxy as u32 }, WasmInstanceObject>;

pub type IndexedDebugProxyLocalsProxy =
    IndexedDebugProxy<LocalsProxy, { DebugProxyId::LocalsProxy as u32 }, FixedArray>;

pub type IndexedDebugProxyMemoriesProxy =
    IndexedDebugProxy<MemoriesProxy, { DebugProxyId::MemoriesProxy as u32 }, WasmInstanceObject>;

pub type IndexedDebugProxyStackProxy = IndexedDebugProxy<StackProxy, { DebugProxyId::StackProxy as u32 }, FixedArray>;

pub type IndexedDebugProxyTablesProxy =
    IndexedDebugProxy<TablesProxy, { DebugProxyId::TablesProxy as u32 }, WasmInstanceObject>;

pub type IndexedDebugProxyArrayProxy = IndexedDebugProxy<ArrayProxy, { DebugProxyId::ArrayProxy as u32 }, WasmArray>;

pub type IndexedDebugProxyCustomMapProxy =
    IndexedDebugProxy<CustomMapProxy, { DebugProxyId::CustomMapProxy as u32 }, WasmCustomMap>;

pub type IndexedDebugProxyStructProxy =
    IndexedDebugProxy<StructProxy, { DebugProxyId::StructProxy as u32 }, WasmStruct>;

pub type IndexedDebugProxyEnum = u32;
pub const PROVIDER_FIELD: IndexedDebugProxyEnum = 0;
pub const FIELD_COUNT: IndexedDebugProxyEnum = 1;

impl IndexedDebugProxyFunctionsProxy {
    pub const ID: DebugProxyId = DebugProxyId::FunctionsProxy;

    #[inline]
    pub unsafe fn create(
        isolate: *mut Isolate,
        provider: DirectHandle<WasmInstanceObject>,
        make_map_non_extensible: bool,
    ) -> DirectHandle<JSObject> {
        let object_map = get_or_create_debug_proxy_map(
            isolate,
            Self::ID,
            Some(<NamedDebugProxy<FunctionsProxy, { DebugProxyId::FunctionsProxy as u32 }>>::create_template),
            make_map_non_extensible,
        );
        let object = Factory::new_fast_or_slow_js_object_from_map_with_number_of_slow_properties(
            Isolate::factory(isolate),
            object_map,
            0,
            AllocationType::Young,
            MaybeDirectHandle::<AllocationSite>::from_direct_handle(DirectHandle::<AllocationSite>::null()),
            NewJSObjectType::MaybeEmbedderFieldsAndApiWrapper,
        );
        JSObject::set_embedder_field(
            object.arrow().arrow(),
            PROVIDER_FIELD as i32,
            TaggedObject::from_tagged_impl(provider.deref().base.base),
        );
        DirectHandle::from_handle(object)
    }

    #[inline]
    pub unsafe fn create_template(isolate: *mut v8_isolate::Isolate) -> Local<FunctionTemplate> {
        let templ = FunctionTemplate::make(
            isolate,
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        FunctionTemplate::set_class_name(
            Local::<FunctionTemplate>::arrow(&raw const templ),
            MaybeLocal::<v8_primitive::String>::to_local_checked(&mut v8_primitive::String::new_from_utf8(
                isolate,
                *CLASS_NAME.p(),
                NewStringType::Normal,
                -1,
            )),
        );
        ObjectTemplate::set_internal_field_count(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const templ,
            ))),
            FIELD_COUNT as i32,
        );
        ObjectTemplate::set_handler_indexed_property_handler_configuration(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const templ,
            ))),
            &IndexedPropertyHandlerConfiguration::with_definer_and_descriptor(
                Some(Self::indexed_getter_plain),
                None,
                Some(Self::indexed_query_plain),
                None,
                Some(<NamedDebugProxy<FunctionsProxy, { DebugProxyId::FunctionsProxy as u32 }>>::indexed_enumerator),
                None,
                Some(Self::indexed_descriptor_plain),
                Local::<Data>::new(),
                property_handler_flags::HAS_NO_SIDE_EFFECT,
            ),
        );
        templ
    }

    pub unsafe fn indexed_getter_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_getter::<FunctionsProxy>(p0, p1) as u32
    }

    pub unsafe fn indexed_descriptor_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_descriptor::<FunctionsProxy>(p0, p1) as u32
    }

    pub unsafe fn indexed_query_plain(p0: u32, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::indexed_query::<FunctionsProxy>(p0, p1) as u32
    }
}

impl IndexedDebugProxyGlobalsProxy {
    pub const ID: DebugProxyId = DebugProxyId::GlobalsProxy;

    #[inline]
    pub unsafe fn create(
        isolate: *mut Isolate,
        provider: DirectHandle<WasmInstanceObject>,
        make_map_non_extensible: bool,
    ) -> DirectHandle<JSObject> {
        let object_map = get_or_create_debug_proxy_map(
            isolate,
            Self::ID,
            Some(<NamedDebugProxy<GlobalsProxy, { DebugProxyId::GlobalsProxy as u32 }>>::create_template),
            make_map_non_extensible,
        );
        let object = Factory::new_fast_or_slow_js_object_from_map_with_number_of_slow_properties(
            Isolate::factory(isolate),
            object_map,
            0,
            AllocationType::Young,
            MaybeDirectHandle::<AllocationSite>::from_direct_handle(DirectHandle::<AllocationSite>::null()),
            NewJSObjectType::MaybeEmbedderFieldsAndApiWrapper,
        );
        JSObject::set_embedder_field(
            object.arrow().arrow(),
            PROVIDER_FIELD as i32,
            TaggedObject::from_tagged_impl(provider.deref().base.base),
        );
        DirectHandle::from_handle(object)
    }

    #[inline]
    pub unsafe fn create_template(isolate: *mut v8_isolate::Isolate) -> Local<FunctionTemplate> {
        let templ = FunctionTemplate::make(
            isolate,
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        FunctionTemplate::set_class_name(
            Local::<FunctionTemplate>::arrow(&raw const templ),
            MaybeLocal::<v8_primitive::String>::to_local_checked(&mut v8_primitive::String::new_from_utf8(
                isolate,
                *GLOBALS_PROXY_CLASS_NAME.p(),
                NewStringType::Normal,
                -1,
            )),
        );
        ObjectTemplate::set_internal_field_count(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const templ,
            ))),
            FIELD_COUNT as i32,
        );
        ObjectTemplate::set_handler_indexed_property_handler_configuration(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const templ,
            ))),
            &IndexedPropertyHandlerConfiguration::with_definer_and_descriptor(
                Some(Self::indexed_getter_plain),
                None,
                Some(Self::indexed_query_plain),
                None,
                Some(<NamedDebugProxy<GlobalsProxy, { DebugProxyId::GlobalsProxy as u32 }>>::indexed_enumerator),
                None,
                Some(Self::indexed_descriptor_plain),
                Local::<Data>::new(),
                property_handler_flags::HAS_NO_SIDE_EFFECT,
            ),
        );
        templ
    }

    pub unsafe fn indexed_getter_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_getter::<GlobalsProxy>(p0, p1) as u32
    }

    pub unsafe fn indexed_descriptor_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_descriptor::<GlobalsProxy>(p0, p1) as u32
    }

    pub unsafe fn indexed_query_plain(p0: u32, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::indexed_query::<GlobalsProxy>(p0, p1) as u32
    }
}

impl IndexedDebugProxyLocalsProxy {
    pub const ID: DebugProxyId = DebugProxyId::LocalsProxy;

    #[inline]
    pub unsafe fn create(
        isolate: *mut Isolate,
        provider: DirectHandle<FixedArray>,
        make_map_non_extensible: bool,
    ) -> DirectHandle<JSObject> {
        let object_map = get_or_create_debug_proxy_map(
            isolate,
            Self::ID,
            Some(NamedDebugProxyLocalsProxy::create_template),
            make_map_non_extensible,
        );
        let object = Factory::new_fast_or_slow_js_object_from_map_with_number_of_slow_properties(
            Isolate::factory(isolate),
            object_map,
            0,
            AllocationType::Young,
            MaybeDirectHandle::<AllocationSite>::from_direct_handle(DirectHandle::<AllocationSite>::null()),
            NewJSObjectType::MaybeEmbedderFieldsAndApiWrapper,
        );
        JSObject::set_embedder_field(
            object.arrow().arrow(),
            PROVIDER_FIELD as i32,
            TaggedObject::from_tagged_impl(provider.deref().base.base),
        );
        DirectHandle::from_handle(object)
    }

    #[inline]
    pub unsafe fn create_template(isolate: *mut v8_isolate::Isolate) -> Local<FunctionTemplate> {
        let templ = FunctionTemplate::make(
            isolate,
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        FunctionTemplate::set_class_name(
            Local::<FunctionTemplate>::arrow(&raw const templ),
            MaybeLocal::<v8_primitive::String>::to_local_checked(&mut v8_primitive::String::new_from_utf8(
                isolate,
                *LOCALS_PROXY_CLASS_NAME.p(),
                NewStringType::Normal,
                -1,
            )),
        );
        ObjectTemplate::set_internal_field_count(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const templ,
            ))),
            FIELD_COUNT as i32,
        );
        ObjectTemplate::set_handler_indexed_property_handler_configuration(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const templ,
            ))),
            &IndexedPropertyHandlerConfiguration::with_definer_and_descriptor(
                Some(Self::indexed_getter_plain),
                None,
                Some(Self::indexed_query_plain),
                None,
                Some(NamedDebugProxyLocalsProxy::indexed_enumerator),
                None,
                Some(Self::indexed_descriptor_plain),
                Local::<Data>::new(),
                property_handler_flags::HAS_NO_SIDE_EFFECT,
            ),
        );
        templ
    }

    pub unsafe fn indexed_getter_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_getter::<LocalsProxy>(p0, p1) as u32
    }

    pub unsafe fn indexed_descriptor_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_descriptor::<LocalsProxy>(p0, p1) as u32
    }

    pub unsafe fn indexed_query_plain(p0: u32, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::indexed_query::<LocalsProxy>(p0, p1) as u32
    }
}

impl IndexedDebugProxyMemoriesProxy {
    pub const ID: DebugProxyId = DebugProxyId::MemoriesProxy;

    #[inline]
    pub unsafe fn create(
        isolate: *mut Isolate,
        provider: DirectHandle<WasmInstanceObject>,
        make_map_non_extensible: bool,
    ) -> DirectHandle<JSObject> {
        let object_map = get_or_create_debug_proxy_map(
            isolate,
            Self::ID,
            Some(<NamedDebugProxy<MemoriesProxy, { DebugProxyId::MemoriesProxy as u32 }>>::create_template),
            make_map_non_extensible,
        );
        let object = Factory::new_fast_or_slow_js_object_from_map_with_number_of_slow_properties(
            Isolate::factory(isolate),
            object_map,
            0,
            AllocationType::Young,
            MaybeDirectHandle::<AllocationSite>::from_direct_handle(DirectHandle::<AllocationSite>::null()),
            NewJSObjectType::MaybeEmbedderFieldsAndApiWrapper,
        );
        JSObject::set_embedder_field(
            object.arrow().arrow(),
            PROVIDER_FIELD as i32,
            TaggedObject::from_tagged_impl(provider.deref().base.base),
        );
        DirectHandle::from_handle(object)
    }

    #[inline]
    pub unsafe fn create_template(isolate: *mut v8_isolate::Isolate) -> Local<FunctionTemplate> {
        let templ = FunctionTemplate::make(
            isolate,
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        FunctionTemplate::set_class_name(
            Local::<FunctionTemplate>::arrow(&raw const templ),
            MaybeLocal::<v8_primitive::String>::to_local_checked(&mut v8_primitive::String::new_from_utf8(
                isolate,
                *MEMORIES_PROXY_CLASS_NAME.p(),
                NewStringType::Normal,
                -1,
            )),
        );
        ObjectTemplate::set_internal_field_count(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const templ,
            ))),
            FIELD_COUNT as i32,
        );
        ObjectTemplate::set_handler_indexed_property_handler_configuration(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const templ,
            ))),
            &IndexedPropertyHandlerConfiguration::with_definer_and_descriptor(
                Some(Self::indexed_getter_plain),
                None,
                Some(Self::indexed_query_plain),
                None,
                Some(<NamedDebugProxy<MemoriesProxy, { DebugProxyId::MemoriesProxy as u32 }>>::indexed_enumerator),
                None,
                Some(Self::indexed_descriptor_plain),
                Local::<Data>::new(),
                property_handler_flags::HAS_NO_SIDE_EFFECT,
            ),
        );
        templ
    }

    pub unsafe fn indexed_getter_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_getter::<MemoriesProxy>(p0, p1) as u32
    }

    pub unsafe fn indexed_descriptor_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_descriptor::<MemoriesProxy>(p0, p1) as u32
    }

    pub unsafe fn indexed_query_plain(p0: u32, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::indexed_query::<MemoriesProxy>(p0, p1) as u32
    }
}

impl IndexedDebugProxyStackProxy {
    pub const ID: DebugProxyId = DebugProxyId::StackProxy;

    #[inline]
    pub unsafe fn create(
        isolate: *mut Isolate,
        provider: DirectHandle<FixedArray>,
        make_map_non_extensible: bool,
    ) -> DirectHandle<JSObject> {
        let object_map =
            get_or_create_debug_proxy_map(isolate, Self::ID, Some(Self::create_template), make_map_non_extensible);
        let object = Factory::new_fast_or_slow_js_object_from_map_with_number_of_slow_properties(
            Isolate::factory(isolate),
            object_map,
            0,
            AllocationType::Young,
            MaybeDirectHandle::<AllocationSite>::from_direct_handle(DirectHandle::<AllocationSite>::null()),
            NewJSObjectType::MaybeEmbedderFieldsAndApiWrapper,
        );
        JSObject::set_embedder_field(
            object.arrow().arrow(),
            PROVIDER_FIELD as i32,
            TaggedObject::from_tagged_impl(provider.deref().base.base),
        );
        DirectHandle::from_handle(object)
    }

    #[inline]
    pub unsafe fn create_template(isolate: *mut v8_isolate::Isolate) -> Local<FunctionTemplate> {
        let templ = FunctionTemplate::make(
            isolate,
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        FunctionTemplate::set_class_name(
            Local::<FunctionTemplate>::arrow(&raw const templ),
            MaybeLocal::<v8_primitive::String>::to_local_checked(&mut v8_primitive::String::new_from_utf8(
                isolate,
                *STACK_PROXY_CLASS_NAME.p(),
                NewStringType::Normal,
                -1,
            )),
        );
        ObjectTemplate::set_internal_field_count(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const templ,
            ))),
            FIELD_COUNT as i32,
        );
        ObjectTemplate::set_handler_indexed_property_handler_configuration(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const templ,
            ))),
            &IndexedPropertyHandlerConfiguration::with_definer_and_descriptor(
                Some(Self::indexed_getter_plain),
                None,
                Some(Self::indexed_query_plain),
                None,
                Some(Self::indexed_enumerator),
                None,
                Some(Self::indexed_descriptor_plain),
                Local::<Data>::new(),
                property_handler_flags::HAS_NO_SIDE_EFFECT,
            ),
        );
        templ
    }

    pub unsafe fn indexed_getter_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_getter::<StackProxy>(p0, p1) as u32
    }

    pub unsafe fn indexed_descriptor_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_descriptor::<StackProxy>(p0, p1) as u32
    }

    pub unsafe fn indexed_query_plain(p0: u32, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::indexed_query::<StackProxy>(p0, p1) as u32
    }

    #[inline]
    pub unsafe fn indexed_enumerator(info: *const PropertyCallbackInfo<Array>) {
        let isolate = Self::get_isolate::<Array>(info);
        let count = StackProxy::count(isolate, Self::get_provider::<Array>(info));
        let indices = FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            count,
            AllocationType::Young,
            AllocationHint::new(),
        );
        for index in 0..count {
            <TaggedArrayBase<FixedArray, Object>>::set(
                indices.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                index,
                Smi::from_int(index as i32),
            );
        }
        ReturnValue::<Array>::set_local::<Array>(
            &mut PropertyCallbackInfo::<Array>::get_return_value(info),
            Utils::to_local::<JSArray, Array>(Factory::new_js_array_with_elements(
                Isolate::factory(isolate),
                DirectHandle::<FixedArrayBase>::from_handle_fixed_array(indices),
                ElementsKind::PACKED_SMI_ELEMENTS,
                AllocationType::Young,
            )),
        );
    }
}

impl IndexedDebugProxyTablesProxy {
    pub const ID: DebugProxyId = DebugProxyId::TablesProxy;

    #[inline]
    pub unsafe fn create(
        isolate: *mut Isolate,
        provider: DirectHandle<WasmInstanceObject>,
        make_map_non_extensible: bool,
    ) -> DirectHandle<JSObject> {
        let object_map = get_or_create_debug_proxy_map(
            isolate,
            Self::ID,
            Some(<NamedDebugProxy<TablesProxy, { DebugProxyId::TablesProxy as u32 }>>::create_template),
            make_map_non_extensible,
        );
        let object = Factory::new_fast_or_slow_js_object_from_map_with_number_of_slow_properties(
            Isolate::factory(isolate),
            object_map,
            0,
            AllocationType::Young,
            MaybeDirectHandle::<AllocationSite>::from_direct_handle(DirectHandle::<AllocationSite>::null()),
            NewJSObjectType::MaybeEmbedderFieldsAndApiWrapper,
        );
        JSObject::set_embedder_field(
            object.arrow().arrow(),
            PROVIDER_FIELD as i32,
            TaggedObject::from_tagged_impl(provider.deref().base.base),
        );
        DirectHandle::from_handle(object)
    }

    #[inline]
    pub unsafe fn create_template(isolate: *mut v8_isolate::Isolate) -> Local<FunctionTemplate> {
        let templ = FunctionTemplate::make(
            isolate,
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        FunctionTemplate::set_class_name(
            Local::<FunctionTemplate>::arrow(&raw const templ),
            MaybeLocal::<v8_primitive::String>::to_local_checked(&mut v8_primitive::String::new_from_utf8(
                isolate,
                *TABLES_PROXY_CLASS_NAME.p(),
                NewStringType::Normal,
                -1,
            )),
        );
        ObjectTemplate::set_internal_field_count(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const templ,
            ))),
            FIELD_COUNT as i32,
        );
        ObjectTemplate::set_handler_indexed_property_handler_configuration(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const templ,
            ))),
            &IndexedPropertyHandlerConfiguration::with_definer_and_descriptor(
                Some(Self::indexed_getter_plain),
                None,
                Some(Self::indexed_query_plain),
                None,
                Some(<NamedDebugProxy<TablesProxy, { DebugProxyId::TablesProxy as u32 }>>::indexed_enumerator),
                None,
                Some(Self::indexed_descriptor_plain),
                Local::<Data>::new(),
                property_handler_flags::HAS_NO_SIDE_EFFECT,
            ),
        );
        templ
    }

    pub unsafe fn indexed_getter_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_getter::<TablesProxy>(p0, p1) as u32
    }

    pub unsafe fn indexed_descriptor_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_descriptor::<TablesProxy>(p0, p1) as u32
    }

    pub unsafe fn indexed_query_plain(p0: u32, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::indexed_query::<TablesProxy>(p0, p1) as u32
    }
}

impl IndexedDebugProxyArrayProxy {
    pub const ID: DebugProxyId = DebugProxyId::ArrayProxy;

    #[inline]
    pub unsafe fn create(
        isolate: *mut Isolate,
        provider: DirectHandle<WasmArray>,
        make_map_non_extensible: bool,
    ) -> DirectHandle<JSObject> {
        let object_map = get_or_create_debug_proxy_map(
            isolate,
            Self::ID,
            Some(ArrayProxy::create_template),
            make_map_non_extensible,
        );
        let object = Factory::new_fast_or_slow_js_object_from_map_with_number_of_slow_properties(
            Isolate::factory(isolate),
            object_map,
            0,
            AllocationType::Young,
            MaybeDirectHandle::<AllocationSite>::from_direct_handle(DirectHandle::<AllocationSite>::null()),
            NewJSObjectType::MaybeEmbedderFieldsAndApiWrapper,
        );
        JSObject::set_embedder_field(
            object.arrow().arrow(),
            PROVIDER_FIELD as i32,
            TaggedObject::from_tagged_impl(provider.deref().base.base),
        );
        DirectHandle::from_handle(object)
    }

    #[inline]
    pub unsafe fn create_template(isolate: *mut v8_isolate::Isolate) -> Local<FunctionTemplate> {
        let templ = FunctionTemplate::make(
            isolate,
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        FunctionTemplate::set_class_name(
            Local::<FunctionTemplate>::arrow(&raw const templ),
            MaybeLocal::<v8_primitive::String>::to_local_checked(&mut v8_primitive::String::new_from_utf8(
                isolate,
                *ARRAY_PROXY_CLASS_NAME.p(),
                NewStringType::Normal,
                -1,
            )),
        );
        ObjectTemplate::set_internal_field_count(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const templ,
            ))),
            FIELD_COUNT as i32,
        );
        ObjectTemplate::set_handler_indexed_property_handler_configuration(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const templ,
            ))),
            &IndexedPropertyHandlerConfiguration::with_definer_and_descriptor(
                Some(Self::indexed_getter_plain),
                None,
                Some(Self::indexed_query_plain),
                None,
                Some(Self::indexed_enumerator),
                None,
                Some(Self::indexed_descriptor_plain),
                Local::<Data>::new(),
                property_handler_flags::HAS_NO_SIDE_EFFECT,
            ),
        );
        templ
    }

    pub unsafe fn indexed_getter_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_getter::<ArrayProxy>(p0, p1) as u32
    }

    pub unsafe fn indexed_descriptor_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_descriptor::<ArrayProxy>(p0, p1) as u32
    }

    pub unsafe fn indexed_query_plain(p0: u32, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::indexed_query::<ArrayProxy>(p0, p1) as u32
    }

    #[inline]
    pub unsafe fn indexed_enumerator(info: *const PropertyCallbackInfo<Array>) {
        let isolate = Self::get_isolate::<Array>(info);
        let count = ArrayProxy::count(isolate, Self::get_provider::<Array>(info));
        let indices = FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            count,
            AllocationType::Young,
            AllocationHint::new(),
        );
        for index in 0..count {
            <TaggedArrayBase<FixedArray, Object>>::set(
                indices.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                index,
                Smi::from_int(index as i32),
            );
        }
        ReturnValue::<Array>::set_local::<Array>(
            &mut PropertyCallbackInfo::<Array>::get_return_value(info),
            Utils::to_local::<JSArray, Array>(Factory::new_js_array_with_elements(
                Isolate::factory(isolate),
                DirectHandle::<FixedArrayBase>::from_handle_fixed_array(indices),
                ElementsKind::PACKED_SMI_ELEMENTS,
                AllocationType::Young,
            )),
        );
    }
}

impl IndexedDebugProxyCustomMapProxy {
    pub const ID: DebugProxyId = DebugProxyId::CustomMapProxy;

    #[inline]
    pub unsafe fn create(
        isolate: *mut Isolate,
        provider: DirectHandle<WasmCustomMap>,
        make_map_non_extensible: bool,
    ) -> DirectHandle<JSObject> {
        let object_map = get_or_create_debug_proxy_map(
            isolate,
            Self::ID,
            Some(NamedDebugProxyCustomMapProxy::create_template),
            make_map_non_extensible,
        );
        let object = Factory::new_fast_or_slow_js_object_from_map_with_number_of_slow_properties(
            Isolate::factory(isolate),
            object_map,
            0,
            AllocationType::Young,
            MaybeDirectHandle::<AllocationSite>::from_direct_handle(DirectHandle::<AllocationSite>::null()),
            NewJSObjectType::MaybeEmbedderFieldsAndApiWrapper,
        );
        JSObject::set_embedder_field(
            object.arrow().arrow(),
            PROVIDER_FIELD as i32,
            TaggedObject::from_tagged_impl(provider.deref().base.base),
        );
        DirectHandle::from_handle(object)
    }

    #[inline]
    pub unsafe fn create_template(isolate: *mut v8_isolate::Isolate) -> Local<FunctionTemplate> {
        let templ = FunctionTemplate::make(
            isolate,
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        FunctionTemplate::set_class_name(
            Local::<FunctionTemplate>::arrow(&raw const templ),
            MaybeLocal::<v8_primitive::String>::to_local_checked(&mut v8_primitive::String::new_from_utf8(
                isolate,
                *STRUCT_PROXY_IMPL_CLASS_NAME.p(),
                NewStringType::Normal,
                -1,
            )),
        );
        ObjectTemplate::set_internal_field_count(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const templ,
            ))),
            FIELD_COUNT as i32,
        );
        ObjectTemplate::set_handler_indexed_property_handler_configuration(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const templ,
            ))),
            &IndexedPropertyHandlerConfiguration::with_definer_and_descriptor(
                Some(Self::indexed_getter_plain),
                None,
                Some(Self::indexed_query_plain),
                None,
                Some(NamedDebugProxyCustomMapProxy::indexed_enumerator),
                None,
                Some(Self::indexed_descriptor_plain),
                Local::<Data>::new(),
                property_handler_flags::HAS_NO_SIDE_EFFECT,
            ),
        );
        templ
    }

    pub unsafe fn indexed_getter_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_getter::<StructProxyImplCustomMapProxy>(p0, p1) as u32
    }

    pub unsafe fn indexed_descriptor_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_descriptor::<StructProxyImplCustomMapProxy>(p0, p1) as u32
    }

    pub unsafe fn indexed_query_plain(p0: u32, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::indexed_query::<StructProxyImplCustomMapProxy>(p0, p1) as u32
    }
}

impl IndexedDebugProxyStructProxy {
    pub const ID: DebugProxyId = DebugProxyId::StructProxy;

    #[inline]
    pub unsafe fn create(
        isolate: *mut Isolate,
        provider: DirectHandle<WasmStruct>,
        make_map_non_extensible: bool,
    ) -> DirectHandle<JSObject> {
        let object_map = get_or_create_debug_proxy_map(
            isolate,
            Self::ID,
            Some(NamedDebugProxyStructProxy::create_template),
            make_map_non_extensible,
        );
        let object = Factory::new_fast_or_slow_js_object_from_map_with_number_of_slow_properties(
            Isolate::factory(isolate),
            object_map,
            0,
            AllocationType::Young,
            MaybeDirectHandle::<AllocationSite>::from_direct_handle(DirectHandle::<AllocationSite>::null()),
            NewJSObjectType::MaybeEmbedderFieldsAndApiWrapper,
        );
        JSObject::set_embedder_field(
            object.arrow().arrow(),
            PROVIDER_FIELD as i32,
            TaggedObject::from_tagged_impl(provider.deref().base.base),
        );
        DirectHandle::from_handle(object)
    }

    #[inline]
    pub unsafe fn create_template(isolate: *mut v8_isolate::Isolate) -> Local<FunctionTemplate> {
        let templ = FunctionTemplate::make(
            isolate,
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        FunctionTemplate::set_class_name(
            Local::<FunctionTemplate>::arrow(&raw const templ),
            MaybeLocal::<v8_primitive::String>::to_local_checked(&mut v8_primitive::String::new_from_utf8(
                isolate,
                *STRUCT_PROXY_IMPL_CLASS_NAME.p(),
                NewStringType::Normal,
                -1,
            )),
        );
        ObjectTemplate::set_internal_field_count(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const templ,
            ))),
            FIELD_COUNT as i32,
        );
        ObjectTemplate::set_handler_indexed_property_handler_configuration(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const templ,
            ))),
            &IndexedPropertyHandlerConfiguration::with_definer_and_descriptor(
                Some(Self::indexed_getter_plain),
                None,
                Some(Self::indexed_query_plain),
                None,
                Some(NamedDebugProxyStructProxy::indexed_enumerator),
                None,
                Some(Self::indexed_descriptor_plain),
                Local::<Data>::new(),
                property_handler_flags::HAS_NO_SIDE_EFFECT,
            ),
        );
        templ
    }

    pub unsafe fn indexed_getter_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_getter::<StructProxyImplStructProxy>(p0, p1) as u32
    }

    pub unsafe fn indexed_descriptor_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_descriptor::<StructProxyImplStructProxy>(p0, p1) as u32
    }

    pub unsafe fn indexed_query_plain(p0: u32, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::indexed_query::<StructProxyImplStructProxy>(p0, p1) as u32
    }
}

impl<T: Copy, const ID: u32, Provider: Copy> IndexedDebugProxy<T, ID, Provider> {
    #[inline]
    pub unsafe fn get_isolate<V: Copy>(info: *const PropertyCallbackInfo<V>) -> *mut Isolate
    where
        PropertyCallbackInfo<V>: GetIsolate,
    {
        <PropertyCallbackInfo<V> as GetIsolate>::get_isolate(info) as *mut Isolate
    }

    #[inline]
    pub unsafe fn get_holder<V: Copy>(info: *const PropertyCallbackInfo<V>) -> DirectHandle<JSObject>
    where
        PropertyCallbackInfo<V>: Holder,
    {
        DirectHandle::<JSObject>::from_handle(cast::<Handle<JSReceiver>, Handle<JSObject>, JSObject, JSReceiver>(
            Utils::open_handle_object(Local::<v8_object::Object>::deref(&<PropertyCallbackInfo<V> as Holder>::holder(
                info,
            ))),
        ))
    }

    #[inline]
    pub unsafe fn get_provider_js_object(
        holder: DirectHandle<JSObject>,
        isolate: *mut Isolate,
    ) -> DirectHandle<Provider> {
        direct_handle_tagged::<Tagged<Provider>, Provider>(
            cast::<TaggedObject, Tagged<Provider>, Provider, Object>(JSObject::get_embedder_field(
                holder.arrow().arrow().arrow(),
                PROVIDER_FIELD as i32,
            )),
            isolate,
        )
    }

    #[inline]
    pub unsafe fn get_provider<V: Copy>(info: *const PropertyCallbackInfo<V>) -> DirectHandle<Provider>
    where
        PropertyCallbackInfo<V>: Holder + GetIsolate,
    {
        Self::get_provider_js_object(Self::get_holder::<V>(info), Self::get_isolate::<V>(info))
    }

    #[inline]
    pub unsafe fn indexed_getter<U: Copy>(index: u32, info: *const PropertyCallbackInfo<Value>) -> Intercepted
    where
        U: Count<Provider> + Get<Provider>,
    {
        let isolate = Self::get_isolate::<Value>(info);
        let provider = Self::get_provider::<Value>(info);
        if index < <U as Count<Provider>>::count(isolate, provider) {
            let value = <U as Get<Provider>>::get(isolate, provider, index);
            ReturnValue::<Value>::set_local::<Value>(
                &mut PropertyCallbackInfo::<Value>::get_return_value(info),
                Utils::to_local_object(value),
            );
            return Intercepted::Yes;
        }
        Intercepted::No
    }

    #[inline]
    pub unsafe fn indexed_descriptor<U: Copy>(index: u32, info: *const PropertyCallbackInfo<Value>) -> Intercepted
    where
        U: Count<Provider> + Get<Provider>,
    {
        let isolate = Self::get_isolate::<Value>(info);
        let provider = Self::get_provider::<Value>(info);
        if index < <U as Count<Provider>>::count(isolate, provider) {
            let mut descriptor = PropertyDescriptor::new();
            PropertyDescriptor::set_configurable(&raw mut descriptor, false);
            PropertyDescriptor::set_enumerable(&raw mut descriptor, true);
            PropertyDescriptor::set_writable(&raw mut descriptor, false);
            PropertyDescriptor::set_value(
                &raw mut descriptor,
                cast::<DirectHandle<Object>, DirectHandle<UnionHeapNumberBigInt>, UnionHeapNumberBigInt, Object>(
                    <U as Get<Provider>>::get(isolate, provider, index),
                ),
            );
            ReturnValue::<Value>::set_local::<v8_object::Object>(
                &mut PropertyCallbackInfo::<Value>::get_return_value(info),
                Utils::to_local_js_object(PropertyDescriptor::to_object(&raw mut descriptor, isolate)),
            );
            return Intercepted::Yes;
        }
        Intercepted::No
    }

    #[inline]
    pub unsafe fn indexed_query<U: Copy>(index: u32, info: *const PropertyCallbackInfo<Integer>) -> Intercepted
    where
        U: Count<Provider>,
    {
        if index
            < <U as Count<Provider>>::count(Self::get_isolate::<Integer>(info), Self::get_provider::<Integer>(info))
        {
            ReturnValue::<Integer>::set_local::<Integer>(
                &mut PropertyCallbackInfo::<Integer>::get_return_value(info),
                Integer::make(
                    PropertyCallbackInfo::<Integer>::get_isolate(info),
                    DONT_DELETE as i32 | READ_ONLY as i32,
                ),
            );
            return Intercepted::Yes;
        }
        Intercepted::No
    }
}

pub trait Create: Sized {
    unsafe fn create(
        isolate: *mut Isolate,
        provider: DirectHandle<WasmInstanceObject>,
        make_map_non_extensible: bool,
    ) -> DirectHandle<JSObject>;
}

pub trait Create_2<Provider>: Sized {
    unsafe fn create(
        isolate: *mut Isolate,
        provider: DirectHandle<Provider>,
        make_map_non_extensible: bool,
    ) -> DirectHandle<JSObject>;
}

impl Create for IndexedDebugProxyFunctionsProxy {
    #[inline(always)]
    unsafe fn create(
        isolate: *mut Isolate,
        provider: DirectHandle<WasmInstanceObject>,
        make_map_non_extensible: bool,
    ) -> DirectHandle<JSObject> {
        IndexedDebugProxyFunctionsProxy::create(isolate, provider, make_map_non_extensible)
    }
}

impl Create for IndexedDebugProxyGlobalsProxy {
    #[inline(always)]
    unsafe fn create(
        isolate: *mut Isolate,
        provider: DirectHandle<WasmInstanceObject>,
        make_map_non_extensible: bool,
    ) -> DirectHandle<JSObject> {
        IndexedDebugProxyGlobalsProxy::create(isolate, provider, make_map_non_extensible)
    }
}

impl Create for IndexedDebugProxyMemoriesProxy {
    #[inline(always)]
    unsafe fn create(
        isolate: *mut Isolate,
        provider: DirectHandle<WasmInstanceObject>,
        make_map_non_extensible: bool,
    ) -> DirectHandle<JSObject> {
        IndexedDebugProxyMemoriesProxy::create(isolate, provider, make_map_non_extensible)
    }
}

impl Create for IndexedDebugProxyTablesProxy {
    #[inline(always)]
    unsafe fn create(
        isolate: *mut Isolate,
        provider: DirectHandle<WasmInstanceObject>,
        make_map_non_extensible: bool,
    ) -> DirectHandle<JSObject> {
        IndexedDebugProxyTablesProxy::create(isolate, provider, make_map_non_extensible)
    }
}

impl Create_2<WasmCustomMap> for IndexedDebugProxyCustomMapProxy {
    #[inline(always)]
    unsafe fn create(
        isolate: *mut Isolate,
        provider: DirectHandle<WasmCustomMap>,
        make_map_non_extensible: bool,
    ) -> DirectHandle<JSObject> {
        IndexedDebugProxyCustomMapProxy::create(isolate, provider, make_map_non_extensible)
    }
}

impl Create_2<WasmStruct> for IndexedDebugProxyStructProxy {
    #[inline(always)]
    unsafe fn create(
        isolate: *mut Isolate,
        provider: DirectHandle<WasmStruct>,
        make_map_non_extensible: bool,
    ) -> DirectHandle<JSObject> {
        IndexedDebugProxyStructProxy::create(isolate, provider, make_map_non_extensible)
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

pub type NamedDebugProxyLocalsProxy = NamedDebugProxy<LocalsProxy, { DebugProxyId::LocalsProxy as u32 }, FixedArray>;

pub type NamedDebugProxyCustomMapProxy =
    NamedDebugProxy<CustomMapProxy, { DebugProxyId::CustomMapProxy as u32 }, WasmCustomMap>;

pub type NamedDebugProxyStructProxy = NamedDebugProxy<StructProxy, { DebugProxyId::StructProxy as u32 }, WasmStruct>;

impl NamedDebugProxy<FunctionsProxy, { DebugProxyId::FunctionsProxy as u32 }> {
    #[inline]
    pub unsafe fn create_template(isolate: *mut v8_isolate::Isolate) -> Local<FunctionTemplate> {
        let templ = IndexedDebugProxyFunctionsProxy::create_template(isolate);
        ObjectTemplate::set_handler(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const templ,
            ))),
            &NamedPropertyHandlerConfiguration::with_definer_and_descriptor(
                Some(Self::named_getter_plain),
                None,
                Some(Self::named_query_plain),
                None,
                Some(Self::named_enumerator),
                None,
                Some(Self::named_descriptor_plain),
                Local::<Data>::new(),
                property_handler_flags::HAS_NO_SIDE_EFFECT,
            ),
        );
        templ
    }

    #[inline]
    pub unsafe fn indexed_enumerator(info: *const PropertyCallbackInfo<Array>) {
        ReturnValue::<Array>::set_local::<Array>(
            &mut PropertyCallbackInfo::<Array>::get_return_value(info),
            Array::make(PropertyCallbackInfo::<Array>::get_isolate(info), 0),
        );
    }

    pub unsafe fn named_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::named_getter::<FunctionsProxy>(rt::same_bytes(p0), p1) as u32
    }

    pub unsafe fn named_query_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::named_query::<FunctionsProxy>(rt::same_bytes(p0), p1) as u32
    }

    pub unsafe fn named_descriptor_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::named_descriptor::<FunctionsProxy>(rt::same_bytes(p0), p1) as u32
    }

    #[inline]
    pub unsafe fn named_enumerator(info: *const PropertyCallbackInfo<Array>) {
        let isolate = IndexedDebugProxyFunctionsProxy::get_isolate::<Array>(info);
        let table =
            Self::get_name_table::<FunctionsProxy>(IndexedDebugProxyFunctionsProxy::get_holder::<Array>(info), isolate);
        let names = BaseNameDictionary::<NameDictionary, NameDictionaryShape>::iteration_indices::<
            BaseShape<DirectHandle<Name>>,
        >(isolate, table);
        let names_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            names.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        for i in 0..names_len {
            let entry = InternalIndex::new(Smi::to_int(<TaggedArrayBase<FixedArray, Object>>::get(
                names.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i,
            )) as usize);
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                names.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i,
                TaggedObject::from_tagged_impl(NameDictionary::name_at(table.arrow().arrow().arrow(), entry).base.base),
                DEFAULT_MODE,
            );
        }
        ReturnValue::<Array>::set_local::<Array>(
            &mut PropertyCallbackInfo::<Array>::get_return_value(info),
            Utils::to_local::<JSArray, Array>(Factory::new_js_array_with_elements(
                Isolate::factory(isolate),
                DirectHandle::<FixedArrayBase>::from_direct_handle_fixed_array(names),
                ElementsKind::PACKED_ELEMENTS,
                AllocationType::Young,
            )),
        );
    }
}

impl NamedDebugProxy<GlobalsProxy, { DebugProxyId::GlobalsProxy as u32 }> {
    #[inline]
    pub unsafe fn create_template(isolate: *mut v8_isolate::Isolate) -> Local<FunctionTemplate> {
        let templ = IndexedDebugProxyGlobalsProxy::create_template(isolate);
        ObjectTemplate::set_handler(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const templ,
            ))),
            &NamedPropertyHandlerConfiguration::with_definer_and_descriptor(
                Some(Self::named_getter_plain),
                None,
                Some(Self::named_query_plain),
                None,
                Some(Self::named_enumerator),
                None,
                Some(Self::named_descriptor_plain),
                Local::<Data>::new(),
                property_handler_flags::HAS_NO_SIDE_EFFECT,
            ),
        );
        templ
    }

    #[inline]
    pub unsafe fn indexed_enumerator(info: *const PropertyCallbackInfo<Array>) {
        ReturnValue::<Array>::set_local::<Array>(
            &mut PropertyCallbackInfo::<Array>::get_return_value(info),
            Array::make(PropertyCallbackInfo::<Array>::get_isolate(info), 0),
        );
    }

    pub unsafe fn named_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::named_getter::<GlobalsProxy>(rt::same_bytes(p0), p1) as u32
    }

    pub unsafe fn named_query_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::named_query::<GlobalsProxy>(rt::same_bytes(p0), p1) as u32
    }

    pub unsafe fn named_descriptor_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::named_descriptor::<GlobalsProxy>(rt::same_bytes(p0), p1) as u32
    }

    #[inline]
    pub unsafe fn named_enumerator(info: *const PropertyCallbackInfo<Array>) {
        let isolate = IndexedDebugProxyGlobalsProxy::get_isolate::<Array>(info);
        let table =
            Self::get_name_table::<GlobalsProxy>(IndexedDebugProxyGlobalsProxy::get_holder::<Array>(info), isolate);
        let names = BaseNameDictionary::<NameDictionary, NameDictionaryShape>::iteration_indices::<
            BaseShape<DirectHandle<Name>>,
        >(isolate, table);
        let names_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            names.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        for i in 0..names_len {
            let entry = InternalIndex::new(Smi::to_int(<TaggedArrayBase<FixedArray, Object>>::get(
                names.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i,
            )) as usize);
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                names.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i,
                TaggedObject::from_tagged_impl(NameDictionary::name_at(table.arrow().arrow().arrow(), entry).base.base),
                DEFAULT_MODE,
            );
        }
        ReturnValue::<Array>::set_local::<Array>(
            &mut PropertyCallbackInfo::<Array>::get_return_value(info),
            Utils::to_local::<JSArray, Array>(Factory::new_js_array_with_elements(
                Isolate::factory(isolate),
                DirectHandle::<FixedArrayBase>::from_direct_handle_fixed_array(names),
                ElementsKind::PACKED_ELEMENTS,
                AllocationType::Young,
            )),
        );
    }
}

impl NamedDebugProxyLocalsProxy {
    #[inline]
    pub unsafe fn create_template(isolate: *mut v8_isolate::Isolate) -> Local<FunctionTemplate> {
        let templ = IndexedDebugProxyLocalsProxy::create_template(isolate);
        ObjectTemplate::set_handler(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const templ,
            ))),
            &NamedPropertyHandlerConfiguration::with_definer_and_descriptor(
                Some(Self::named_getter_plain),
                None,
                Some(Self::named_query_plain),
                None,
                Some(Self::named_enumerator),
                None,
                Some(Self::named_descriptor_plain),
                Local::<Data>::new(),
                property_handler_flags::HAS_NO_SIDE_EFFECT,
            ),
        );
        templ
    }

    #[inline]
    pub unsafe fn indexed_enumerator(info: *const PropertyCallbackInfo<Array>) {
        ReturnValue::<Array>::set_local::<Array>(
            &mut PropertyCallbackInfo::<Array>::get_return_value(info),
            Array::make(PropertyCallbackInfo::<Array>::get_isolate(info), 0),
        );
    }

    pub unsafe fn named_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::named_getter::<LocalsProxy>(rt::same_bytes(p0), p1) as u32
    }

    pub unsafe fn named_query_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::named_query::<LocalsProxy>(rt::same_bytes(p0), p1) as u32
    }

    pub unsafe fn named_descriptor_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::named_descriptor::<LocalsProxy>(rt::same_bytes(p0), p1) as u32
    }

    #[inline]
    pub unsafe fn named_enumerator(info: *const PropertyCallbackInfo<Array>) {
        let isolate = IndexedDebugProxyLocalsProxy::get_isolate::<Array>(info);
        let table =
            Self::get_name_table::<LocalsProxy>(IndexedDebugProxyLocalsProxy::get_holder::<Array>(info), isolate);
        let names = BaseNameDictionary::<NameDictionary, NameDictionaryShape>::iteration_indices::<
            BaseShape<DirectHandle<Name>>,
        >(isolate, table);
        let names_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            names.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        for i in 0..names_len {
            let entry = InternalIndex::new(Smi::to_int(<TaggedArrayBase<FixedArray, Object>>::get(
                names.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i,
            )) as usize);
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                names.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i,
                TaggedObject::from_tagged_impl(NameDictionary::name_at(table.arrow().arrow().arrow(), entry).base.base),
                DEFAULT_MODE,
            );
        }
        ReturnValue::<Array>::set_local::<Array>(
            &mut PropertyCallbackInfo::<Array>::get_return_value(info),
            Utils::to_local::<JSArray, Array>(Factory::new_js_array_with_elements(
                Isolate::factory(isolate),
                DirectHandle::<FixedArrayBase>::from_direct_handle_fixed_array(names),
                ElementsKind::PACKED_ELEMENTS,
                AllocationType::Young,
            )),
        );
    }
}

impl NamedDebugProxy<MemoriesProxy, { DebugProxyId::MemoriesProxy as u32 }> {
    #[inline]
    pub unsafe fn create_template(isolate: *mut v8_isolate::Isolate) -> Local<FunctionTemplate> {
        let templ = IndexedDebugProxyMemoriesProxy::create_template(isolate);
        ObjectTemplate::set_handler(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const templ,
            ))),
            &NamedPropertyHandlerConfiguration::with_definer_and_descriptor(
                Some(Self::named_getter_plain),
                None,
                Some(Self::named_query_plain),
                None,
                Some(Self::named_enumerator),
                None,
                Some(Self::named_descriptor_plain),
                Local::<Data>::new(),
                property_handler_flags::HAS_NO_SIDE_EFFECT,
            ),
        );
        templ
    }

    #[inline]
    pub unsafe fn indexed_enumerator(info: *const PropertyCallbackInfo<Array>) {
        ReturnValue::<Array>::set_local::<Array>(
            &mut PropertyCallbackInfo::<Array>::get_return_value(info),
            Array::make(PropertyCallbackInfo::<Array>::get_isolate(info), 0),
        );
    }

    pub unsafe fn named_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::named_getter::<MemoriesProxy>(rt::same_bytes(p0), p1) as u32
    }

    pub unsafe fn named_query_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::named_query::<MemoriesProxy>(rt::same_bytes(p0), p1) as u32
    }

    pub unsafe fn named_descriptor_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::named_descriptor::<MemoriesProxy>(rt::same_bytes(p0), p1) as u32
    }

    #[inline]
    pub unsafe fn named_enumerator(info: *const PropertyCallbackInfo<Array>) {
        let isolate = IndexedDebugProxyMemoriesProxy::get_isolate::<Array>(info);
        let table =
            Self::get_name_table::<MemoriesProxy>(IndexedDebugProxyMemoriesProxy::get_holder::<Array>(info), isolate);
        let names = BaseNameDictionary::<NameDictionary, NameDictionaryShape>::iteration_indices::<
            BaseShape<DirectHandle<Name>>,
        >(isolate, table);
        let names_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            names.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        for i in 0..names_len {
            let entry = InternalIndex::new(Smi::to_int(<TaggedArrayBase<FixedArray, Object>>::get(
                names.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i,
            )) as usize);
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                names.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i,
                TaggedObject::from_tagged_impl(NameDictionary::name_at(table.arrow().arrow().arrow(), entry).base.base),
                DEFAULT_MODE,
            );
        }
        ReturnValue::<Array>::set_local::<Array>(
            &mut PropertyCallbackInfo::<Array>::get_return_value(info),
            Utils::to_local::<JSArray, Array>(Factory::new_js_array_with_elements(
                Isolate::factory(isolate),
                DirectHandle::<FixedArrayBase>::from_direct_handle_fixed_array(names),
                ElementsKind::PACKED_ELEMENTS,
                AllocationType::Young,
            )),
        );
    }
}

impl NamedDebugProxy<TablesProxy, { DebugProxyId::TablesProxy as u32 }> {
    #[inline]
    pub unsafe fn create_template(isolate: *mut v8_isolate::Isolate) -> Local<FunctionTemplate> {
        let templ = IndexedDebugProxyTablesProxy::create_template(isolate);
        ObjectTemplate::set_handler(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const templ,
            ))),
            &NamedPropertyHandlerConfiguration::with_definer_and_descriptor(
                Some(Self::named_getter_plain),
                None,
                Some(Self::named_query_plain),
                None,
                Some(Self::named_enumerator),
                None,
                Some(Self::named_descriptor_plain),
                Local::<Data>::new(),
                property_handler_flags::HAS_NO_SIDE_EFFECT,
            ),
        );
        templ
    }

    #[inline]
    pub unsafe fn indexed_enumerator(info: *const PropertyCallbackInfo<Array>) {
        ReturnValue::<Array>::set_local::<Array>(
            &mut PropertyCallbackInfo::<Array>::get_return_value(info),
            Array::make(PropertyCallbackInfo::<Array>::get_isolate(info), 0),
        );
    }

    pub unsafe fn named_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::named_getter::<TablesProxy>(rt::same_bytes(p0), p1) as u32
    }

    pub unsafe fn named_query_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::named_query::<TablesProxy>(rt::same_bytes(p0), p1) as u32
    }

    pub unsafe fn named_descriptor_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::named_descriptor::<TablesProxy>(rt::same_bytes(p0), p1) as u32
    }

    #[inline]
    pub unsafe fn named_enumerator(info: *const PropertyCallbackInfo<Array>) {
        let isolate = IndexedDebugProxyTablesProxy::get_isolate::<Array>(info);
        let table =
            Self::get_name_table::<TablesProxy>(IndexedDebugProxyTablesProxy::get_holder::<Array>(info), isolate);
        let names = BaseNameDictionary::<NameDictionary, NameDictionaryShape>::iteration_indices::<
            BaseShape<DirectHandle<Name>>,
        >(isolate, table);
        let names_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            names.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        for i in 0..names_len {
            let entry = InternalIndex::new(Smi::to_int(<TaggedArrayBase<FixedArray, Object>>::get(
                names.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i,
            )) as usize);
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                names.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i,
                TaggedObject::from_tagged_impl(NameDictionary::name_at(table.arrow().arrow().arrow(), entry).base.base),
                DEFAULT_MODE,
            );
        }
        ReturnValue::<Array>::set_local::<Array>(
            &mut PropertyCallbackInfo::<Array>::get_return_value(info),
            Utils::to_local::<JSArray, Array>(Factory::new_js_array_with_elements(
                Isolate::factory(isolate),
                DirectHandle::<FixedArrayBase>::from_direct_handle_fixed_array(names),
                ElementsKind::PACKED_ELEMENTS,
                AllocationType::Young,
            )),
        );
    }
}

impl NamedDebugProxyCustomMapProxy {
    #[inline]
    pub unsafe fn create_template(isolate: *mut v8_isolate::Isolate) -> Local<FunctionTemplate> {
        let templ = IndexedDebugProxyCustomMapProxy::create_template(isolate);
        ObjectTemplate::set_handler(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const templ,
            ))),
            &NamedPropertyHandlerConfiguration::with_definer_and_descriptor(
                Some(Self::named_getter_plain),
                None,
                Some(Self::named_query_plain),
                None,
                Some(Self::named_enumerator),
                None,
                Some(Self::named_descriptor_plain),
                Local::<Data>::new(),
                property_handler_flags::HAS_NO_SIDE_EFFECT,
            ),
        );
        templ
    }

    #[inline]
    pub unsafe fn indexed_enumerator(info: *const PropertyCallbackInfo<Array>) {
        ReturnValue::<Array>::set_local::<Array>(
            &mut PropertyCallbackInfo::<Array>::get_return_value(info),
            Array::make(PropertyCallbackInfo::<Array>::get_isolate(info), 0),
        );
    }

    pub unsafe fn named_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::named_getter::<StructProxyImplCustomMapProxy>(rt::same_bytes(p0), p1) as u32
    }

    pub unsafe fn named_query_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::named_query::<StructProxyImplCustomMapProxy>(rt::same_bytes(p0), p1) as u32
    }

    pub unsafe fn named_descriptor_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::named_descriptor::<StructProxyImplCustomMapProxy>(rt::same_bytes(p0), p1) as u32
    }

    #[inline]
    pub unsafe fn named_enumerator(info: *const PropertyCallbackInfo<Array>) {
        let isolate = IndexedDebugProxyCustomMapProxy::get_isolate::<Array>(info);
        let table = Self::get_name_table::<StructProxyImplCustomMapProxy>(
            IndexedDebugProxyCustomMapProxy::get_holder::<Array>(info),
            isolate,
        );
        let names = BaseNameDictionary::<NameDictionary, NameDictionaryShape>::iteration_indices::<
            BaseShape<DirectHandle<Name>>,
        >(isolate, table);
        let names_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            names.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        for i in 0..names_len {
            let entry = InternalIndex::new(Smi::to_int(<TaggedArrayBase<FixedArray, Object>>::get(
                names.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i,
            )) as usize);
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                names.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i,
                TaggedObject::from_tagged_impl(NameDictionary::name_at(table.arrow().arrow().arrow(), entry).base.base),
                DEFAULT_MODE,
            );
        }
        ReturnValue::<Array>::set_local::<Array>(
            &mut PropertyCallbackInfo::<Array>::get_return_value(info),
            Utils::to_local::<JSArray, Array>(Factory::new_js_array_with_elements(
                Isolate::factory(isolate),
                DirectHandle::<FixedArrayBase>::from_direct_handle_fixed_array(names),
                ElementsKind::PACKED_ELEMENTS,
                AllocationType::Young,
            )),
        );
    }
}

impl NamedDebugProxyStructProxy {
    #[inline]
    pub unsafe fn create_template(isolate: *mut v8_isolate::Isolate) -> Local<FunctionTemplate> {
        let templ = IndexedDebugProxyStructProxy::create_template(isolate);
        ObjectTemplate::set_handler(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const templ,
            ))),
            &NamedPropertyHandlerConfiguration::with_definer_and_descriptor(
                Some(Self::named_getter_plain),
                None,
                Some(Self::named_query_plain),
                None,
                Some(Self::named_enumerator),
                None,
                Some(Self::named_descriptor_plain),
                Local::<Data>::new(),
                property_handler_flags::HAS_NO_SIDE_EFFECT,
            ),
        );
        templ
    }

    #[inline]
    pub unsafe fn indexed_enumerator(info: *const PropertyCallbackInfo<Array>) {
        ReturnValue::<Array>::set_local::<Array>(
            &mut PropertyCallbackInfo::<Array>::get_return_value(info),
            Array::make(PropertyCallbackInfo::<Array>::get_isolate(info), 0),
        );
    }

    pub unsafe fn named_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::named_getter::<StructProxyImplStructProxy>(rt::same_bytes(p0), p1) as u32
    }

    pub unsafe fn named_query_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::named_query::<StructProxyImplStructProxy>(rt::same_bytes(p0), p1) as u32
    }

    pub unsafe fn named_descriptor_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::named_descriptor::<StructProxyImplStructProxy>(rt::same_bytes(p0), p1) as u32
    }

    #[inline]
    pub unsafe fn named_enumerator(info: *const PropertyCallbackInfo<Array>) {
        let isolate = IndexedDebugProxyStructProxy::get_isolate::<Array>(info);
        let table = Self::get_name_table::<StructProxyImplStructProxy>(
            IndexedDebugProxyStructProxy::get_holder::<Array>(info),
            isolate,
        );
        let names = BaseNameDictionary::<NameDictionary, NameDictionaryShape>::iteration_indices::<
            BaseShape<DirectHandle<Name>>,
        >(isolate, table);
        let names_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            names.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        for i in 0..names_len {
            let entry = InternalIndex::new(Smi::to_int(<TaggedArrayBase<FixedArray, Object>>::get(
                names.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i,
            )) as usize);
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                names.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i,
                TaggedObject::from_tagged_impl(NameDictionary::name_at(table.arrow().arrow().arrow(), entry).base.base),
                DEFAULT_MODE,
            );
        }
        ReturnValue::<Array>::set_local::<Array>(
            &mut PropertyCallbackInfo::<Array>::get_return_value(info),
            Utils::to_local::<JSArray, Array>(Factory::new_js_array_with_elements(
                Isolate::factory(isolate),
                DirectHandle::<FixedArrayBase>::from_direct_handle_fixed_array(names),
                ElementsKind::PACKED_ELEMENTS,
                AllocationType::Young,
            )),
        );
    }
}

impl<T: Copy, const ID: u32, Provider: Copy> NamedDebugProxy<T, ID, Provider> {
    #[inline]
    pub unsafe fn get_name_table<U: Copy>(
        holder: DirectHandle<JSObject>,
        isolate: *mut Isolate,
    ) -> DirectHandle<NameDictionary>
    where
        U: Count<Provider> + GetName<Provider>,
    {
        let symbol =
            DirectHandle::<Symbol>::from_handle(FactoryBase::<Factory>::wasm_debug_proxy_names_symbol::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ));
        let table_or_undefined = DirectHandle::<Object>::from_handle(
            JSReceiver::get_property(
                isolate,
                DirectHandle::<JSReceiver>::from_direct_handle_js_object(holder),
                DirectHandle::<Name>::from_direct_handle_symbol(symbol),
            )
            .to_handle_checked(),
        );
        if !is_undefined_object(table_or_undefined.deref_object()) {
            return cast::<DirectHandle<Object>, DirectHandle<NameDictionary>, NameDictionary, Object>(
                table_or_undefined,
            );
        }
        let provider = IndexedDebugProxy::<T, ID, Provider>::get_provider_js_object(holder, isolate);
        let count = <U as Count<Provider>>::count(isolate, provider);
        let mut table = NameDictionary::make::<Isolate>(
            isolate,
            count as i32,
            AllocationType::Young,
            MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
        );
        for index in 0..count {
            let _scope = rt::scoped(HandleScope::new(isolate));
            let key = <U as GetName<Provider>>::get_name(isolate, provider, index);
            if HashTable::<NameDictionary, NameDictionaryShape>::find_entry::<
                DirectHandle<Name>,
                { NameDictionaryShape::MATCH_NEEDS_HOLE_CHECK },
                BaseNameDictionaryShape,
                BaseNameDictionaryShape,
            >(
                table.arrow().arrow() as *mut HashTable<NameDictionary, NameDictionaryShape>,
                isolate,
                DirectHandle::<Name>::from_direct_handle(key),
            )
            .is_found()
            {
                continue;
            }
            let value = DirectHandle::<Smi>::with_object_smi(Smi::from_int(index as i32), isolate);
            table = BaseNameDictionary::<NameDictionary, NameDictionaryShape>::add_handle::<
                BaseShape<DirectHandle<Name>>,
                BaseDictionaryShape<DirectHandle<Name>>,
                NameDictionaryShape,
                { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                { NameDictionary::ENTRY_DETAILS_INDEX },
            >(
                isolate,
                table,
                DirectHandle::<Name>::from_direct_handle(key),
                DirectHandle::<Object>::from_direct_handle_smi(value),
                PropertyDetails::empty(PropertyCellType::NoCell),
                std::ptr::null_mut::<InternalIndex>(),
            )
            .to_handle_checked();
        }
        Object::set_property_isolate(
            isolate,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(holder),
            DirectHandle::<Name>::from_direct_handle_symbol(symbol),
            DirectHandle::<Object>::from_handle_name_dictionary(table),
            StoreOrigin::MaybeKeyed,
            nothing_should_throw(),
        )
        .check();
        DirectHandle::from_handle(table)
    }

    #[inline]
    pub unsafe fn find_name<V: Copy, U: Copy>(
        name: Local<v8_primitive::Name>,
        info: *const PropertyCallbackInfo<V>,
    ) -> optional<u32>
    where
        PropertyCallbackInfo<V>: GetIsolate + Holder,
        U: Count<Provider> + GetName<Provider>,
    {
        if !Value::is_string(Local::<v8_primitive::Name>::arrow(&raw const name) as *const Value) {
            return optional::<u32>::new_2();
        }
        let name_str = Utils::open_handle_ptr(Local::<v8_primitive::String>::deref(&name.as_string()));
        if String::length(name_str.arrow().arrow()) == 0 || String::get(name_str.arrow().arrow(), 0) != b'$' as u16 {
            return optional::<u32>::new_2();
        }
        let isolate = IndexedDebugProxy::<T, ID, Provider>::get_isolate::<V>(info);
        let table = Self::get_name_table::<U>(IndexedDebugProxy::<T, ID, Provider>::get_holder::<V>(info), isolate);
        let entry = HashTable::<NameDictionary, NameDictionaryShape>::find_entry::<
            DirectHandle<Name>,
            { NameDictionaryShape::MATCH_NEEDS_HOLE_CHECK },
            BaseNameDictionaryShape,
            BaseNameDictionaryShape,
        >(
            table.arrow().arrow().arrow() as *mut HashTable<NameDictionary, NameDictionaryShape>,
            isolate,
            DirectHandle::<Name>::from_handle_string(name_str),
        );
        if entry.is_found() {
            return optional::<u32>::from_v_i32(Smi::to_int(
                Dictionary::<NameDictionary, NameDictionaryShape>::value_at::<{ NameDictionary::ENTRY_VALUE_INDEX }>(
                    table.arrow().arrow().arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                    entry,
                ),
            ));
        }
        optional::<u32>::new_2()
    }

    #[inline]
    pub unsafe fn named_getter<U: Copy>(
        name: Local<v8_primitive::Name>,
        info: *const PropertyCallbackInfo<Value>,
    ) -> Intercepted
    where
        U: Count<Provider> + GetName<Provider> + Get<Provider>,
    {
        let mut index = Self::find_name::<Value, U>(name, info);
        if index.to_bool() {
            return IndexedDebugProxy::<T, ID, Provider>::indexed_getter::<U>(
                *optional::<u32>::deref_mut(&raw mut index),
                info,
            );
        }
        Intercepted::No
    }

    #[inline]
    pub unsafe fn named_query<U: Copy>(
        name: Local<v8_primitive::Name>,
        info: *const PropertyCallbackInfo<Integer>,
    ) -> Intercepted
    where
        U: Count<Provider> + GetName<Provider>,
    {
        let mut index = Self::find_name::<Integer, U>(name, info);
        if index.to_bool() {
            return IndexedDebugProxy::<T, ID, Provider>::indexed_query::<U>(
                *optional::<u32>::deref_mut(&raw mut index),
                info,
            );
        }
        Intercepted::No
    }

    #[inline]
    pub unsafe fn named_descriptor<U: Copy>(
        name: Local<v8_primitive::Name>,
        info: *const PropertyCallbackInfo<Value>,
    ) -> Intercepted
    where
        U: Count<Provider> + GetName<Provider> + Get<Provider>,
    {
        let mut index = Self::find_name::<Value, U>(name, info);
        if index.to_bool() {
            return IndexedDebugProxy::<T, ID, Provider>::indexed_descriptor::<U>(
                *optional::<u32>::deref_mut(&raw mut index),
                info,
            );
        }
        Intercepted::No
    }
}

/// This class implements the "functions" proxy.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionsProxy {
    pub _empty: u8,
}

pub static CLASS_NAME: rt::Const<*const i8> = rt::Const::new(c"Functions".as_ptr());

impl FunctionsProxy {
    #[inline]
    pub unsafe fn count(isolate: *mut Isolate, instance: DirectHandle<WasmInstanceObject>) -> u32 {
        VectorWasmFunction::size(
            &raw const (*WasmTrustedInstanceData::module(
                WasmInstanceObject::trusted_data(
                    instance.arrow().arrow().arrow(),
                    IsolateForSandbox::new::<Isolate>(isolate),
                )
                .arrow(),
            ))
            .functions,
        ) as u32
    }

    #[inline]
    pub unsafe fn get(
        isolate: *mut Isolate,
        instance: DirectHandle<WasmInstanceObject>,
        index: u32,
    ) -> DirectHandle<Object> {
        let trusted_data = DirectHandle::<WasmTrustedInstanceData>::with_object(
            WasmInstanceObject::trusted_data(
                instance.arrow().arrow().arrow(),
                IsolateForSandbox::new::<Isolate>(isolate),
            ),
            isolate,
        );
        let func_ref = WasmTrustedInstanceData::get_or_create_func_ref(
            isolate,
            trusted_data,
            index as i32,
            PrecreateExternal::PrecreateExternal,
        );
        let internal_function = DirectHandle::<WasmInternalFunction>::with_object(
            WasmFuncRef::internal(func_ref.arrow().arrow().arrow(), IsolateForSandbox::new::<Isolate>(isolate)),
            isolate,
        );
        DirectHandle::from_direct_handle_js_function(WasmInternalFunction::get_or_create_external(internal_function))
    }

    #[inline]
    pub unsafe fn get_name(
        isolate: *mut Isolate,
        instance: DirectHandle<WasmInstanceObject>,
        index: u32,
    ) -> DirectHandle<String> {
        let instance_data = DirectHandle::<WasmTrustedInstanceData>::with_object(
            WasmInstanceObject::trusted_data(
                instance.arrow().arrow().arrow(),
                IsolateForSandbox::new::<Isolate>(isolate),
            ),
            isolate,
        );
        get_wasm_function_debug_name(isolate, instance_data, index)
    }
}

pub trait Count<T>: Sized {
    unsafe fn count(isolate: *mut Isolate, obj: DirectHandle<T>) -> u32;
}

impl Count<WasmInstanceObject> for FunctionsProxy {
    #[inline(always)]
    unsafe fn count(isolate: *mut Isolate, instance: DirectHandle<WasmInstanceObject>) -> u32 {
        FunctionsProxy::count(isolate, instance)
    }
}

pub trait Get<T>: Sized {
    unsafe fn get(isolate: *mut Isolate, obj: DirectHandle<T>, index: u32) -> DirectHandle<Object>;
}

impl Get<WasmInstanceObject> for FunctionsProxy {
    #[inline(always)]
    unsafe fn get(
        isolate: *mut Isolate,
        instance: DirectHandle<WasmInstanceObject>,
        index: u32,
    ) -> DirectHandle<Object> {
        FunctionsProxy::get(isolate, instance, index)
    }
}

pub trait GetName<T>: Sized {
    unsafe fn get_name(isolate: *mut Isolate, obj: DirectHandle<T>, index: u32) -> DirectHandle<String>;
}

impl GetName<WasmInstanceObject> for FunctionsProxy {
    #[inline(always)]
    unsafe fn get_name(
        isolate: *mut Isolate,
        instance: DirectHandle<WasmInstanceObject>,
        index: u32,
    ) -> DirectHandle<String> {
        FunctionsProxy::get_name(isolate, instance, index)
    }
}

/// This class implements the "globals" proxy.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalsProxy {
    pub _empty: u8,
}

pub static GLOBALS_PROXY_CLASS_NAME: rt::Const<*const i8> = rt::Const::new(c"Globals".as_ptr());

impl GlobalsProxy {
    #[inline]
    pub unsafe fn count(isolate: *mut Isolate, instance: DirectHandle<WasmInstanceObject>) -> u32 {
        VectorWasmGlobal::size(
            &raw const (*WasmTrustedInstanceData::module(
                WasmInstanceObject::trusted_data(
                    instance.arrow().arrow().arrow(),
                    IsolateForSandbox::new::<Isolate>(isolate),
                )
                .arrow(),
            ))
            .globals,
        ) as u32
    }

    #[inline]
    pub unsafe fn get(
        isolate: *mut Isolate,
        instance: DirectHandle<WasmInstanceObject>,
        index: u32,
    ) -> DirectHandle<Object> {
        let trusted_instance_data = WasmInstanceObject::trusted_data(
            instance.arrow().arrow().arrow(),
            IsolateForSandbox::new::<Isolate>(isolate),
        );
        DirectHandle::<Object>::from_direct_handle_wasm_value_object(WasmValueObject::make(
            isolate,
            &WasmTrustedInstanceData::get_global_value(
                trusted_instance_data.arrow(),
                isolate,
                VectorWasmGlobal::index_const(
                    &raw const (*WasmTrustedInstanceData::module(trusted_instance_data.arrow())).globals,
                    index as usize,
                ),
            ),
        ))
    }

    #[inline]
    pub unsafe fn get_name(
        isolate: *mut Isolate,
        instance: DirectHandle<WasmInstanceObject>,
        index: u32,
    ) -> DirectHandle<String> {
        rt::scoped!(
            CppGCManagedPtr<NativeModule>,
            native_module = WasmModuleObject::native_module(
                WasmInstanceObject::module_object(instance.arrow().arrow().arrow()).arrow()
            )
        );
        let names = NativeModule::get_names_provider(CppGCManagedPtr::<NativeModule>::arrow(&raw mut native_module));
        rt::object!(sb = StringBuilder::construct());
        NamesProvider::print_global_name(names, sb, index, IndexAsComment::DontPrintIndex);
        to_internal_string(sb, isolate)
    }
}

impl Count<WasmInstanceObject> for GlobalsProxy {
    #[inline(always)]
    unsafe fn count(isolate: *mut Isolate, instance: DirectHandle<WasmInstanceObject>) -> u32 {
        GlobalsProxy::count(isolate, instance)
    }
}

impl Get<WasmInstanceObject> for GlobalsProxy {
    #[inline(always)]
    unsafe fn get(
        isolate: *mut Isolate,
        instance: DirectHandle<WasmInstanceObject>,
        index: u32,
    ) -> DirectHandle<Object> {
        GlobalsProxy::get(isolate, instance, index)
    }
}

impl GetName<WasmInstanceObject> for GlobalsProxy {
    #[inline(always)]
    unsafe fn get_name(
        isolate: *mut Isolate,
        instance: DirectHandle<WasmInstanceObject>,
        index: u32,
    ) -> DirectHandle<String> {
        GlobalsProxy::get_name(isolate, instance, index)
    }
}

/// This class implements the "memories" proxy.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoriesProxy {
    pub _empty: u8,
}

pub static MEMORIES_PROXY_CLASS_NAME: rt::Const<*const i8> = rt::Const::new(c"Memories".as_ptr());

impl MemoriesProxy {
    #[inline]
    pub unsafe fn count(isolate: *mut Isolate, instance: DirectHandle<WasmInstanceObject>) -> u32 {
        *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            WasmTrustedInstanceData::memory_objects(
                WasmInstanceObject::trusted_data(
                    instance.arrow().arrow().arrow(),
                    IsolateForSandbox::new::<Isolate>(isolate),
                )
                .arrow(),
            )
            .arrow() as *const FixedArrayBase,
        ))
    }

    #[inline]
    pub unsafe fn get(
        isolate: *mut Isolate,
        instance: DirectHandle<WasmInstanceObject>,
        index: u32,
    ) -> DirectHandle<Object> {
        DirectHandle::<Object>::from_direct_handle_wasm_memory_object(direct_handle_tagged::<
            Tagged<WasmMemoryObject>,
            WasmMemoryObject,
        >(
            WasmTrustedInstanceData::memory_object(
                WasmInstanceObject::trusted_data(
                    instance.arrow().arrow().arrow(),
                    IsolateForSandbox::new::<Isolate>(isolate),
                )
                .arrow(),
                index as i32,
            ),
            isolate,
        ))
    }

    #[inline]
    pub unsafe fn get_name(
        isolate: *mut Isolate,
        instance: DirectHandle<WasmInstanceObject>,
        index: u32,
    ) -> DirectHandle<String> {
        rt::scoped!(
            CppGCManagedPtr<NativeModule>,
            native_module = WasmModuleObject::native_module(
                WasmInstanceObject::module_object(instance.arrow().arrow().arrow()).arrow()
            )
        );
        let names = NativeModule::get_names_provider(CppGCManagedPtr::<NativeModule>::arrow(&raw mut native_module));
        rt::object!(sb = StringBuilder::construct());
        NamesProvider::print_memory_name(names, sb, index, IndexAsComment::DontPrintIndex);
        to_internal_string(sb, isolate)
    }
}

impl Count<WasmInstanceObject> for MemoriesProxy {
    #[inline(always)]
    unsafe fn count(isolate: *mut Isolate, instance: DirectHandle<WasmInstanceObject>) -> u32 {
        MemoriesProxy::count(isolate, instance)
    }
}

impl Get<WasmInstanceObject> for MemoriesProxy {
    #[inline(always)]
    unsafe fn get(
        isolate: *mut Isolate,
        instance: DirectHandle<WasmInstanceObject>,
        index: u32,
    ) -> DirectHandle<Object> {
        MemoriesProxy::get(isolate, instance, index)
    }
}

impl GetName<WasmInstanceObject> for MemoriesProxy {
    #[inline(always)]
    unsafe fn get_name(
        isolate: *mut Isolate,
        instance: DirectHandle<WasmInstanceObject>,
        index: u32,
    ) -> DirectHandle<String> {
        MemoriesProxy::get_name(isolate, instance, index)
    }
}

/// This class implements the "tables" proxy.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TablesProxy {
    pub _empty: u8,
}

pub static TABLES_PROXY_CLASS_NAME: rt::Const<*const i8> = rt::Const::new(c"Tables".as_ptr());

impl TablesProxy {
    #[inline]
    pub unsafe fn count(isolate: *mut Isolate, instance: DirectHandle<WasmInstanceObject>) -> u32 {
        *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            WasmTrustedInstanceData::tables(
                WasmInstanceObject::trusted_data(
                    instance.arrow().arrow().arrow(),
                    IsolateForSandbox::new::<Isolate>(isolate),
                )
                .arrow(),
            )
            .arrow() as *const FixedArrayBase,
        ))
    }

    #[inline]
    pub unsafe fn get(
        isolate: *mut Isolate,
        instance: DirectHandle<WasmInstanceObject>,
        index: u32,
    ) -> DirectHandle<Object> {
        direct_handle_tagged::<TaggedObject, Object>(
            <TaggedArrayBase<FixedArray, Object>>::get(
                WasmTrustedInstanceData::tables(
                    WasmInstanceObject::trusted_data(
                        instance.arrow().arrow().arrow(),
                        IsolateForSandbox::new::<Isolate>(isolate),
                    )
                    .arrow(),
                )
                .arrow() as *const TaggedArrayBase<FixedArray, Object>,
                index,
            ),
            isolate,
        )
    }

    #[inline]
    pub unsafe fn get_name(
        isolate: *mut Isolate,
        instance: DirectHandle<WasmInstanceObject>,
        index: u32,
    ) -> DirectHandle<String> {
        rt::scoped!(
            CppGCManagedPtr<NativeModule>,
            native_module = WasmModuleObject::native_module(
                WasmInstanceObject::module_object(instance.arrow().arrow().arrow()).arrow()
            )
        );
        let names = NativeModule::get_names_provider(CppGCManagedPtr::<NativeModule>::arrow(&raw mut native_module));
        rt::object!(sb = StringBuilder::construct());
        NamesProvider::print_table_name(names, sb, index, IndexAsComment::DontPrintIndex);
        to_internal_string(sb, isolate)
    }
}

impl Count<WasmInstanceObject> for TablesProxy {
    #[inline(always)]
    unsafe fn count(isolate: *mut Isolate, instance: DirectHandle<WasmInstanceObject>) -> u32 {
        TablesProxy::count(isolate, instance)
    }
}

impl Get<WasmInstanceObject> for TablesProxy {
    #[inline(always)]
    unsafe fn get(
        isolate: *mut Isolate,
        instance: DirectHandle<WasmInstanceObject>,
        index: u32,
    ) -> DirectHandle<Object> {
        TablesProxy::get(isolate, instance, index)
    }
}

impl GetName<WasmInstanceObject> for TablesProxy {
    #[inline(always)]
    unsafe fn get_name(
        isolate: *mut Isolate,
        instance: DirectHandle<WasmInstanceObject>,
        index: u32,
    ) -> DirectHandle<String> {
        TablesProxy::get_name(isolate, instance, index)
    }
}

/// This class implements the "locals" proxy.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalsProxy {
    pub _empty: u8,
}

pub static LOCALS_PROXY_CLASS_NAME: rt::Const<*const i8> = rt::Const::new(c"Locals".as_ptr());

impl LocalsProxy {
    #[inline]
    pub unsafe fn create(frame: *mut WasmFrame) -> DirectHandle<JSObject> {
        let isolate = StackFrame::isolate(frame as *const StackFrame);
        let debug_info = NativeModule::get_debug_info(WasmFrame::native_module(frame));
        // TODO(bmeurer): Check if pc is inspectable.
        let count = DebugInfo::get_num_locals(debug_info, StackFrame::pc(frame as *const StackFrame), isolate);
        let function =
            *DebugInfo::get_function_at_address(debug_info, StackFrame::pc(frame as *const StackFrame), isolate);
        let values = FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            count.wrapping_add(2) as u32,
            AllocationType::Young,
            AllocationHint::new(),
        );
        for i in 0..count {
            let value = WasmValueObject::make(
                isolate,
                &DebugInfo::get_local_value(
                    debug_info,
                    i,
                    StackFrame::pc(frame as *const StackFrame),
                    StackFrame::fp(frame as *const StackFrame),
                    get_debug_break_fp(frame),
                    isolate,
                ),
            );
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                values.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i as u32,
                TaggedObject::from_tagged_impl(value.deref().base.base),
                DEFAULT_MODE,
            );
        }
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            values.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            count as u32,
            TaggedObject::from_tagged_impl(
                WasmInstanceObject::module_object(
                    ((**(frame as *const *const WasmFrameVtable)).wasm_instance)(frame).arrow(),
                )
                .base
                .base,
            ),
            DEFAULT_MODE,
        );
        <TaggedArrayBase<FixedArray, Object>>::set(
            values.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            count.wrapping_add(1) as u32,
            Smi::from_int(function.func_index as i32),
        );
        IndexedDebugProxyLocalsProxy::create(isolate, DirectHandle::<FixedArray>::from_handle(values), true)
    }

    #[inline]
    pub unsafe fn count(isolate: *mut Isolate, values: DirectHandle<FixedArray>) -> u32 {
        let len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            values.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        len.wrapping_sub(2)
    }

    #[inline]
    pub unsafe fn get(isolate: *mut Isolate, values: DirectHandle<FixedArray>, index: u32) -> DirectHandle<Object> {
        direct_handle_tagged::<TaggedObject, Object>(
            <TaggedArrayBase<FixedArray, Object>>::get(
                values.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                index,
            ),
            isolate,
        )
    }

    #[inline]
    pub unsafe fn get_name(
        isolate: *mut Isolate,
        values: DirectHandle<FixedArray>,
        index: u32,
    ) -> DirectHandle<String> {
        let count = Self::count(isolate, values);
        rt::scoped!(
            CppGCManagedPtr<NativeModule>,
            native_module = WasmModuleObject::native_module(
                cast::<TaggedObject, Tagged<WasmModuleObject>, WasmModuleObject, Object>(<TaggedArrayBase<
                    FixedArray,
                    Object,
                >>::get(
                    values.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    count
                ))
                .arrow()
            )
        );
        let function_index = Smi::to_int(TaggedObject::from_tagged_impl(
            cast::<TaggedObject, TaggedSmi, Smi, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                values.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                count.wrapping_add(1),
            ))
            .base,
        ));
        let names = NativeModule::get_names_provider(CppGCManagedPtr::<NativeModule>::arrow(&raw mut native_module));
        rt::object!(sb = StringBuilder::construct());
        NamesProvider::print_local_name(names, sb, function_index as u32, index, IndexAsComment::DontPrintIndex);
        to_internal_string(sb, isolate)
    }
}

impl Count<FixedArray> for LocalsProxy {
    #[inline(always)]
    unsafe fn count(isolate: *mut Isolate, values: DirectHandle<FixedArray>) -> u32 {
        LocalsProxy::count(isolate, values)
    }
}

impl Get<FixedArray> for LocalsProxy {
    #[inline(always)]
    unsafe fn get(isolate: *mut Isolate, values: DirectHandle<FixedArray>, index: u32) -> DirectHandle<Object> {
        LocalsProxy::get(isolate, values, index)
    }
}

impl GetName<FixedArray> for LocalsProxy {
    #[inline(always)]
    unsafe fn get_name(isolate: *mut Isolate, values: DirectHandle<FixedArray>, index: u32) -> DirectHandle<String> {
        LocalsProxy::get_name(isolate, values, index)
    }
}

/// This class implements the "stack" proxy (which offers only indexed access).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackProxy {
    pub _empty: u8,
}

pub static STACK_PROXY_CLASS_NAME: rt::Const<*const i8> = rt::Const::new(c"Stack".as_ptr());

impl StackProxy {
    #[inline]
    pub unsafe fn create(frame: *mut WasmFrame) -> DirectHandle<JSObject> {
        let isolate = StackFrame::isolate(frame as *const StackFrame);
        let debug_info = NativeModule::get_debug_info(WasmTrustedInstanceData::native_module(
            ((**(frame as *const *const WasmFrameVtable)).trusted_instance_data)(frame).arrow(),
        ));
        let count = DebugInfo::get_stack_depth(debug_info, StackFrame::pc(frame as *const StackFrame), isolate);
        let values = FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            count as u32,
            AllocationType::Young,
            AllocationHint::new(),
        );
        for i in 0..count {
            let value = WasmValueObject::make(
                isolate,
                &DebugInfo::get_stack_value(
                    debug_info,
                    i,
                    StackFrame::pc(frame as *const StackFrame),
                    StackFrame::fp(frame as *const StackFrame),
                    get_debug_break_fp(frame),
                    isolate,
                ),
            );
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                values.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i as u32,
                TaggedObject::from_tagged_impl(value.deref().base.base),
                DEFAULT_MODE,
            );
        }
        IndexedDebugProxyStackProxy::create(isolate, DirectHandle::<FixedArray>::from_handle(values), true)
    }

    #[inline]
    pub unsafe fn count(isolate: *mut Isolate, values: DirectHandle<FixedArray>) -> u32 {
        *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            values.arrow().arrow().arrow() as *const FixedArrayBase
        ))
    }

    #[inline]
    pub unsafe fn get(isolate: *mut Isolate, values: DirectHandle<FixedArray>, index: u32) -> DirectHandle<Object> {
        direct_handle_tagged::<TaggedObject, Object>(
            <TaggedArrayBase<FixedArray, Object>>::get(
                values.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                index,
            ),
            isolate,
        )
    }
}

impl Count<FixedArray> for StackProxy {
    #[inline(always)]
    unsafe fn count(isolate: *mut Isolate, values: DirectHandle<FixedArray>) -> u32 {
        StackProxy::count(isolate, values)
    }
}

impl Get<FixedArray> for StackProxy {
    #[inline(always)]
    unsafe fn get(isolate: *mut Isolate, values: DirectHandle<FixedArray>, index: u32) -> DirectHandle<Object> {
        StackProxy::get(isolate, values, index)
    }
}

/// Creates FixedArray with size |NumInstanceProxies| as cache on-demand
/// on the |instance|, stored under the |wasm_debug_proxy_cache_symbol|.
/// This is used to cache the various instance debug proxies (functions,
/// globals, tables, and memories) on the WasmInstanceObject.
pub unsafe fn get_or_create_instance_proxy_cache(
    isolate: *mut Isolate,
    instance: DirectHandle<WasmInstanceObject>,
) -> DirectHandle<FixedArray> {
    let mut cache = DirectHandle::<Object>::new();
    let symbol = DirectHandle::<Symbol>::from_handle(FactoryBase::<Factory>::wasm_debug_proxy_cache_symbol::<Isolate>(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
    ));
    if !Object::get_property_isolate(
        isolate,
        DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_wasm_instance_object(instance),
        DirectHandle::<Name>::from_direct_handle_symbol(symbol),
    )
    .to_handle_direct_handle(&raw mut cache)
        || is_undefined_object(cache.deref_object())
    {
        cache = DirectHandle::<Object>::from_handle_fixed_array(FactoryBase::<Factory>::new_fixed_array_with_holes::<
            Isolate,
        >(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            DebugProxyId::NumInstanceProxies as u32,
            AllocationType::Young,
        ));
        Object::set_property_isolate(
            isolate,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_wasm_instance_object(instance),
            DirectHandle::<Name>::from_direct_handle_symbol(symbol),
            cache,
            StoreOrigin::MaybeKeyed,
            nothing_should_throw(),
        )
        .check();
    }
    cast::<DirectHandle<Object>, DirectHandle<FixedArray>, FixedArray, Object>(cache)
}

/// Creates an instance of the |Proxy| on-demand and caches that on the
/// |instance|.
pub unsafe fn get_or_create_instance_proxy<const N: u32, Proxy: Copy, const M: u32>(
    isolate: *mut Isolate,
    instance: DirectHandle<WasmInstanceObject>,
) -> DirectHandle<JSObject>
where
    IndexedDebugProxy<Proxy, M, WasmInstanceObject>: Create,
{
    let proxies = get_or_create_instance_proxy_cache(isolate, instance);
    if !FixedArray::is_the_hole(proxies.arrow().arrow().arrow(), isolate, N as u32) {
        return direct_handle_tagged::<Tagged<JSObject>, JSObject>(
            cast::<TaggedObject, Tagged<JSObject>, JSObject, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                proxies.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                N as u32,
            )),
            isolate,
        );
    }
    let proxy = <IndexedDebugProxy<Proxy, M, WasmInstanceObject> as Create>::create(isolate, instance, true);
    <TaggedArrayBase<FixedArray, Object>>::set_value(
        proxies.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        N as u32,
        TaggedObject::from_tagged_impl(proxy.deref().base.base),
        DEFAULT_MODE,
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
    pub unsafe fn create(frame: *mut WasmFrame) -> DirectHandle<JSObject> {
        let isolate = StackFrame::isolate(frame as *const StackFrame);
        // leave map extensible
        let object_map =
            get_or_create_debug_proxy_map(isolate, DebugProxyId::ContextProxy, Some(Self::create_template), false);
        let object = Factory::new_js_object_from_map(
            Isolate::factory(isolate),
            object_map,
            AllocationType::Young,
            MaybeDirectHandle::<AllocationSite>::from_direct_handle(DirectHandle::<AllocationSite>::null()),
            NewJSObjectType::MaybeEmbedderFieldsAndApiWrapper,
        );
        let instance = DirectHandle::<WasmInstanceObject>::with_object(
            ((**(frame as *const *const WasmFrameVtable)).wasm_instance)(frame),
            isolate,
        );
        JSObject::add_property_str(
            isolate,
            DirectHandle::<JSObject>::from_handle(object),
            c"instance".as_ptr(),
            DirectHandle::<Object>::from_direct_handle_wasm_instance_object(instance),
            FROZEN,
        );
        let module_object = DirectHandle::<WasmModuleObject>::with_object(
            WasmInstanceObject::module_object(instance.arrow().arrow().arrow()),
            isolate,
        );
        JSObject::add_property_str(
            isolate,
            DirectHandle::<JSObject>::from_handle(object),
            c"module".as_ptr(),
            DirectHandle::<Object>::from_direct_handle_wasm_module_object(module_object),
            FROZEN,
        );
        let locals = LocalsProxy::create(frame);
        JSObject::add_property_str(
            isolate,
            DirectHandle::<JSObject>::from_handle(object),
            c"locals".as_ptr(),
            DirectHandle::<Object>::from_direct_handle_js_object(locals),
            FROZEN,
        );
        let stack = StackProxy::create(frame);
        JSObject::add_property_str(
            isolate,
            DirectHandle::<JSObject>::from_handle(object),
            c"stack".as_ptr(),
            DirectHandle::<Object>::from_direct_handle_js_object(stack),
            FROZEN,
        );
        let memories = get_or_create_instance_proxy::<
            { IndexedDebugProxyMemoriesProxy::ID as u32 },
            MemoriesProxy,
            { DebugProxyId::MemoriesProxy as u32 },
        >(isolate, instance);
        JSObject::add_property_str(
            isolate,
            DirectHandle::<JSObject>::from_handle(object),
            c"memories".as_ptr(),
            DirectHandle::<Object>::from_direct_handle_js_object(memories),
            FROZEN,
        );
        let tables = get_or_create_instance_proxy::<
            { IndexedDebugProxyTablesProxy::ID as u32 },
            TablesProxy,
            { DebugProxyId::TablesProxy as u32 },
        >(isolate, instance);
        JSObject::add_property_str(
            isolate,
            DirectHandle::<JSObject>::from_handle(object),
            c"tables".as_ptr(),
            DirectHandle::<Object>::from_direct_handle_js_object(tables),
            FROZEN,
        );
        let globals = get_or_create_instance_proxy::<
            { IndexedDebugProxyGlobalsProxy::ID as u32 },
            GlobalsProxy,
            { DebugProxyId::GlobalsProxy as u32 },
        >(isolate, instance);
        JSObject::add_property_str(
            isolate,
            DirectHandle::<JSObject>::from_handle(object),
            c"globals".as_ptr(),
            DirectHandle::<Object>::from_direct_handle_js_object(globals),
            FROZEN,
        );
        let functions = get_or_create_instance_proxy::<
            { IndexedDebugProxyFunctionsProxy::ID as u32 },
            FunctionsProxy,
            { DebugProxyId::FunctionsProxy as u32 },
        >(isolate, instance);
        JSObject::add_property_str(
            isolate,
            DirectHandle::<JSObject>::from_handle(object),
            c"functions".as_ptr(),
            DirectHandle::<Object>::from_direct_handle_js_object(functions),
            FROZEN,
        );
        DirectHandle::from_handle(object)
    }

    #[inline]
    pub unsafe fn create_template(isolate: *mut v8_isolate::Isolate) -> Local<FunctionTemplate> {
        let templ = FunctionTemplate::make(
            isolate,
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        ObjectTemplate::set_handler(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const templ,
            ))),
            &NamedPropertyHandlerConfiguration::with_definer_and_descriptor(
                Some(Self::named_getter_plain),
                None,
                None,
                None,
                None,
                None,
                None,
                Local::<Data>::new(),
                property_handler_flags::ONLY_INTERCEPT_STRINGS | property_handler_flags::HAS_NO_SIDE_EFFECT,
            ),
        );
        templ
    }

    #[inline]
    pub unsafe fn get_named_property(
        isolate: *mut Isolate,
        receiver: DirectHandle<JSObject>,
        name: DirectHandle<String>,
    ) -> MaybeDirectHandle<Object> {
        if String::length(name.arrow().arrow().arrow()) != 0
            && String::get(name.arrow().arrow().arrow(), 0) == b'$' as u16
        {
            let delegate_names: [*const i8; 5] = [
                c"memories".as_ptr(),
                c"locals".as_ptr(),
                c"tables".as_ptr(),
                c"functions".as_ptr(),
                c"globals".as_ptr(),
            ];
            for delegate_name in rt::values_in(&raw const delegate_names) {
                let mut delegate = DirectHandle::<UnionHeapNumberBigInt>::new();
                assign_return_on_exception!(
                    &raw mut delegate,
                    cast::<MaybeHandle<Object>, MaybeHandle<UnionHeapNumberBigInt>, UnionHeapNumberBigInt, Object>(
                        JSReceiver::get_property_str(
                            isolate,
                            DirectHandle::<JSReceiver>::from_direct_handle_js_object(receiver),
                            delegate_name
                        )
                    )
                );
                if !is_undefined_object(delegate.deref_3().base) {
                    let mut value = DirectHandle::<Object>::new();
                    assign_return_on_exception!(
                        &raw mut value,
                        Object::get_property_isolate(isolate, delegate, DirectHandle::<Name>::from_direct_handle(name))
                    );
                    if !is_undefined_object(value.deref_object()) {
                        return MaybeDirectHandle::from_direct_handle(value);
                    }
                }
            }
        }
        MaybeDirectHandle::new()
    }

    #[inline]
    pub unsafe fn named_getter(
        name: Local<v8_primitive::Name>,
        info: *const PropertyCallbackInfo<Value>,
    ) -> Intercepted {
        let name_string =
            cast::<Handle<Name>, Handle<String>, String, Name>(Utils::open_handle_name(
                Local::<v8_primitive::Name>::deref(&raw const name),
            ));
        let isolate = PropertyCallbackInfo::<Value>::get_isolate(info) as *mut Isolate;
        let holder =
            cast::<Handle<JSReceiver>, Handle<JSObject>, JSObject, JSReceiver>(Utils::open_handle_object(Local::<
                v8_object::Object,
            >::deref(
                &PropertyCallbackInfo::<Value>::holder(info),
            )));
        let mut value = DirectHandle::<Object>::new();
        if Self::get_named_property(
            isolate,
            DirectHandle::<JSObject>::from_handle(holder),
            DirectHandle::<String>::from_handle(name_string),
        )
        .to_handle(&raw mut value)
        {
            ReturnValue::<Value>::set_local::<Value>(
                &mut PropertyCallbackInfo::<Value>::get_return_value(info),
                Utils::to_local_object(value),
            );
            return Intercepted::Yes;
        }
        Intercepted::No
    }

    pub unsafe fn named_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::named_getter(rt::same_bytes(p0), p1) as u32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugWasmScopeIterator {
    pub base: ScopeIterator,
    pub frame: *mut WasmFrame,
    pub type_: ScopeIteratorScopeType,
}

impl DebugWasmScopeIterator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ScopeIterator::destroy(this as *mut ScopeIterator); }

    #[inline]
    pub unsafe fn new(frame: *mut WasmFrame) -> Self {
        let mut this =
            Self { base: ScopeIterator::new(), frame, type_: ScopeIteratorScopeType::ScopeTypeWasmExpressionStack };
        this.base.vptr = &raw const DEBUG_WASM_SCOPE_ITERATOR_VTABLE.0.0.slots as *const rt::Table;
        // Skip local scope and expression stack scope if the frame is not
        // inspectable.
        if !WasmFrame::is_inspectable(frame) {
            this.type_ = ScopeIteratorScopeType::ScopeTypeModule;
        }
        this
    }

    #[inline]
    pub unsafe fn done(this: *mut Self) -> bool { matches!((*this).type_, ScopeIteratorScopeType::ScopeTypeWith) }

    #[inline]
    pub unsafe fn advance(this: *mut Self) {
        match (*this).type_ {
            ScopeIteratorScopeType::ScopeTypeWasmExpressionStack => {
                (*this).type_ = ScopeIteratorScopeType::ScopeTypeLocal;
            }
            ScopeIteratorScopeType::ScopeTypeLocal => {
                (*this).type_ = ScopeIteratorScopeType::ScopeTypeModule;
            }
            ScopeIteratorScopeType::ScopeTypeModule => {
                // We use ScopeTypeWith type as marker for done.
                (*this).type_ = ScopeIteratorScopeType::ScopeTypeWith;
            }
            _ => {
                unreachable!();
            }
        }
    }

    #[inline]
    pub unsafe fn get_type(this: *mut Self) -> ScopeIteratorScopeType { (*this).type_ }

    #[inline]
    pub unsafe fn get_variable_info(this: *mut Self) -> ScopeIteratorVariableInfo {
        ScopeIteratorVariableInfo::Available
    }

    #[inline]
    pub unsafe fn get_object(this: *mut Self) -> Local<v8_object::Object> {
        let isolate = StackFrame::isolate((*this).frame as *const StackFrame);
        match (*this).type_ {
            ScopeIteratorScopeType::ScopeTypeModule => {
                let instance = DirectHandle::<WasmInstanceObject>::with_object(
                    ((**((*this).frame as *const *const WasmFrameVtable)).wasm_instance)((*this).frame),
                    isolate,
                );
                let object = DirectHandle::<JSObject>::from_handle(Factory::new_slow_js_object_with_null_proto(
                    Isolate::factory(isolate),
                ));
                JSObject::add_property_str(
                    isolate,
                    object,
                    c"instance".as_ptr(),
                    DirectHandle::<Object>::from_direct_handle_wasm_instance_object(instance),
                    FROZEN,
                );
                let module_object = DirectHandle::<JSObject>::with_object(
                    <Tagged<JSObject>>::from_tagged::<WasmModuleObject>(WasmInstanceObject::module_object(
                        instance.arrow().arrow().arrow(),
                    )),
                    isolate,
                );
                JSObject::add_property_str(
                    isolate,
                    object,
                    c"module".as_ptr(),
                    DirectHandle::<Object>::from_direct_handle_js_object(module_object),
                    FROZEN,
                );
                if FunctionsProxy::count(isolate, instance) != 0 {
                    JSObject::add_property_str(
                        isolate,
                        object,
                        c"functions".as_ptr(),
                        DirectHandle::<Object>::from_direct_handle_js_object(get_or_create_instance_proxy::<
                            { IndexedDebugProxyFunctionsProxy::ID as u32 },
                            FunctionsProxy,
                            { DebugProxyId::FunctionsProxy as u32 },
                        >(
                            isolate, instance
                        )),
                        FROZEN,
                    );
                }
                if GlobalsProxy::count(isolate, instance) != 0 {
                    JSObject::add_property_str(
                        isolate,
                        object,
                        c"globals".as_ptr(),
                        DirectHandle::<Object>::from_direct_handle_js_object(get_or_create_instance_proxy::<
                            { IndexedDebugProxyGlobalsProxy::ID as u32 },
                            GlobalsProxy,
                            { DebugProxyId::GlobalsProxy as u32 },
                        >(
                            isolate, instance
                        )),
                        FROZEN,
                    );
                }
                if MemoriesProxy::count(isolate, instance) != 0 {
                    JSObject::add_property_str(
                        isolate,
                        object,
                        c"memories".as_ptr(),
                        DirectHandle::<Object>::from_direct_handle_js_object(get_or_create_instance_proxy::<
                            { IndexedDebugProxyMemoriesProxy::ID as u32 },
                            MemoriesProxy,
                            { DebugProxyId::MemoriesProxy as u32 },
                        >(
                            isolate, instance
                        )),
                        FROZEN,
                    );
                }
                if TablesProxy::count(isolate, instance) != 0 {
                    JSObject::add_property_str(
                        isolate,
                        object,
                        c"tables".as_ptr(),
                        DirectHandle::<Object>::from_direct_handle_js_object(get_or_create_instance_proxy::<
                            { IndexedDebugProxyTablesProxy::ID as u32 },
                            TablesProxy,
                            { DebugProxyId::TablesProxy as u32 },
                        >(
                            isolate, instance
                        )),
                        FROZEN,
                    );
                }
                Utils::to_local_js_object(object)
            }
            ScopeIteratorScopeType::ScopeTypeLocal => Utils::to_local_js_object(LocalsProxy::create((*this).frame)),
            ScopeIteratorScopeType::ScopeTypeWasmExpressionStack => {
                let object = Factory::new_slow_js_object_with_null_proto(Isolate::factory(isolate));
                let stack = StackProxy::create((*this).frame);
                JSObject::add_property_str(
                    isolate,
                    DirectHandle::<JSObject>::from_handle(object),
                    c"stack".as_ptr(),
                    DirectHandle::<Object>::from_direct_handle_js_object(stack),
                    FROZEN,
                );
                Utils::to_local::<JSObject, v8_object::Object>(object)
            }
            _ => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn get_function_debug_name(this: *mut Self) -> Local<Value> {
        Local::<Value>::from_local(Utils::to_local::<InternalizedString, v8_primitive::String>(
            FactoryBase::<Factory>::empty_string(Isolate::factory(StackFrame::isolate(
                (*this).frame as *const StackFrame,
            )) as *mut FactoryBase<Factory>),
        ))
    }

    #[inline]
    pub unsafe fn get_script_id(this: *mut Self) -> i32 { -1 }

    #[inline]
    pub unsafe fn has_location_info(this: *mut Self) -> bool { false }

    #[inline]
    pub unsafe fn get_start_location(this: *mut Self) -> Location {
        rt::local!(v = Location::construct());
        *v
    }

    #[inline]
    pub unsafe fn get_end_location(this: *mut Self) -> Location {
        rt::local!(v = Location::construct());
        *v
    }

    #[inline]
    pub unsafe fn set_variable_value(this: *mut Self, name: Local<v8_primitive::String>, value: Local<Value>) -> bool {
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugWasmScopeIteratorVtable {
    pub destroy: unsafe fn(*mut DebugWasmScopeIterator),
    pub delete: unsafe fn(*mut DebugWasmScopeIterator),
    pub done: unsafe fn(*mut DebugWasmScopeIterator) -> bool,
    pub advance: unsafe fn(*mut DebugWasmScopeIterator),
    pub get_type: unsafe fn(*mut DebugWasmScopeIterator) -> u32,
    pub get_object: unsafe fn(*mut DebugWasmScopeIterator) -> Local<v8_object::Object>,
    pub get_function_debug_name: unsafe fn(*mut DebugWasmScopeIterator) -> Local<Value>,
    pub get_script_id: unsafe fn(*mut DebugWasmScopeIterator) -> i32,
    pub has_location_info: unsafe fn(*mut DebugWasmScopeIterator) -> bool,
    pub get_start_location: unsafe fn(*mut DebugWasmScopeIterator) -> Location,
    pub get_end_location: unsafe fn(*mut DebugWasmScopeIterator) -> Location,
    pub get_variable_info: unsafe fn(*mut DebugWasmScopeIterator) -> i32,
    pub set_variable_value: unsafe fn(*mut DebugWasmScopeIterator, usize, usize) -> bool,
}

pub static DEBUG_WASM_SCOPE_ITERATOR_VTABLE: rt::Const<(rt::VTable<DebugWasmScopeIteratorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DebugWasmScopeIteratorVtable {
            destroy: DebugWasmScopeIterator::destroy,
            delete: |p0| unsafe {
                DebugWasmScopeIterator::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            done: DebugWasmScopeIterator::done,
            advance: DebugWasmScopeIterator::advance,
            get_type: |p0| unsafe { DebugWasmScopeIterator::get_type(p0) as u32 },
            get_object: DebugWasmScopeIterator::get_object,
            get_function_debug_name: DebugWasmScopeIterator::get_function_debug_name,
            get_script_id: DebugWasmScopeIterator::get_script_id,
            has_location_info: DebugWasmScopeIterator::has_location_info,
            get_start_location: DebugWasmScopeIterator::get_start_location,
            get_end_location: DebugWasmScopeIterator::get_end_location,
            get_variable_info: |p0| unsafe { DebugWasmScopeIterator::get_variable_info(p0) as i32 },
            set_variable_value: |p0, p1, p2| unsafe {
                DebugWasmScopeIterator::set_variable_value(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
        },
    },));

pub unsafe fn wasm_simd128_to_string(isolate: *mut Isolate, s128: Simd128) -> DirectHandle<String> {
    // We use the canonical format as described in:
    // https://github.com/WebAssembly/simd/blob/master/proposals/simd/TextSIMD.md
    rt::local!(buffer, array<i8, 50>);
    let mut i32x4 = Simd128::to_i32x4(&raw const s128);
    sn_print_f(
        <span<i8>>::from_array::<array<i8, 50>, 50>(buffer),
        c"i32x4 0x%08X 0x%08X 0x%08X 0x%08X".as_ptr(),
        rt::va!(
            *array::<i32, 4>::index(&raw mut i32x4, 0),
            *array::<i32, 4>::index(&raw mut i32x4, 1),
            *array::<i32, 4>::index(&raw mut i32x4, 2),
            *array::<i32, 4>::index(&raw mut i32x4, 3)
        ),
    );
    DirectHandle::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        array::<i8, 50>::data(buffer),
        AllocationType::Young,
    ))
}

pub unsafe fn get_ref_type_name(isolate: *mut Isolate, type_: CanonicalValueType) -> DirectHandle<String> {
    rt::object!(name = StringBuilder::construct());
    CanonicalTypeNamesProvider::print_value_type(get_canonical_type_names_provider(), name, type_);
    to_internal_string(name, isolate)
}

impl WasmValueObject {
    pub unsafe fn make_string(
        isolate: *mut Isolate,
        type_: DirectHandle<String>,
        value: DirectHandle<Object>,
    ) -> DirectHandle<Self> {
        let maps = get_or_create_debug_maps(isolate);
        if FixedArray::is_the_hole(maps.arrow().arrow().arrow(), isolate, WASM_VALUE_MAP_INDEX as u32) {
            let map = DirectHandle::<Map>::from_handle(Factory::new_contextful_map_for_current_context(
                Isolate::factory(isolate),
                instance_types::WASM_VALUE_OBJECT_TYPE,
                Self::SIZE as i32,
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                2,
                AllocationType::Map,
            ));
            Map::ensure_descriptor_slack(isolate, map, 2);
            Map::set_constructor(
                map.arrow().arrow().arrow(),
                TaggedObject::from_tagged_impl(Isolate::object_function(isolate).deref().base.base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            // type
            let mut d = Descriptor::data_field_isolate(
                isolate,
                DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::internalize_string(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"type".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                )),
                Self::TYPE_OFFSET as i32,
                FROZEN,
                Representation::tagged(),
                true,
            );
            Map::append_descriptor(map.arrow().arrow().arrow(), isolate, &raw mut d);
            // value
            let mut d = Descriptor::data_field_isolate(
                isolate,
                DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::internalize_string(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"value".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                )),
                Self::VALUE_OFFSET as i32,
                FROZEN,
                Representation::tagged(),
                true,
            );
            Map::append_descriptor(map.arrow().arrow().arrow(), isolate, &raw mut d);
            Map::set_is_extensible(map.arrow().arrow().arrow(), false);
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                maps.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                WASM_VALUE_MAP_INDEX as u32,
                TaggedObject::from_tagged_impl(map.deref().base.base),
                DEFAULT_MODE,
            );
        }
        let value_map = DirectHandle::<Map>::with_object(
            cast::<TaggedObject, Tagged<Map>, Map, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                maps.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                WASM_VALUE_MAP_INDEX as u32,
            )),
            isolate,
        );
        let object = cast::<Handle<JSObject>, Handle<Self>, Self, JSObject>(Factory::new_js_object_from_map(
            Isolate::factory(isolate),
            value_map,
            AllocationType::Young,
            MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        Self::set_type(object.arrow().arrow(), type_.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        Self::set_value(object.arrow().arrow(), value.deref_object(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        DirectHandle::from_handle(object)
    }
}

/// This class implements a proxy for a single inspectable Wasm struct.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructProxyImpl<Subclass, const ID: u32, Struct> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Subclass, Struct)>,
}

pub type StructProxyImplCustomMapProxy =
    StructProxyImpl<CustomMapProxy, { DebugProxyId::CustomMapProxy as u32 }, WasmCustomMap>;

pub type StructProxyImplStructProxy = StructProxyImpl<StructProxy, { DebugProxyId::StructProxy as u32 }, WasmStruct>;

pub static STRUCT_PROXY_IMPL_CLASS_NAME: rt::Const<*const i8> = rt::Const::new(c"Struct".as_ptr());

impl<Subclass: Copy, const ID: u32, Struct: Copy> StructProxyImpl<Subclass, ID, Struct> {
    #[inline]
    pub unsafe fn create(isolate: *mut Isolate, value: DirectHandle<Struct>) -> DirectHandle<JSObject>
    where
        IndexedDebugProxy<Subclass, ID, Struct>: Create_2<Struct>,
    {
        <IndexedDebugProxy<Subclass, ID, Struct> as Create_2<Struct>>::create(isolate, value, true)
    }

    #[inline]
    pub unsafe fn count(isolate: *mut Isolate, obj: DirectHandle<Struct>) -> u32 {
        let type_index = WasmTypeInfo::type_(
            Map::wasm_type_info(HeapObject::map(obj.arrow().arrow().arrow() as *const HeapObject).arrow()).arrow(),
        )
        .ref_index();
        StructTypeBase::field_count(
            TypeCanonicalizer::lookup_struct(get_type_canonicalizer(), type_index) as *const StructTypeBase
        )
    }

    #[inline]
    pub unsafe fn get(isolate: *mut Isolate, obj: DirectHandle<Struct>, index: u32) -> DirectHandle<Object>
    where
        Struct: GetFieldValue,
    {
        DirectHandle::<Object>::from_direct_handle_wasm_value_object(WasmValueObject::make(
            isolate,
            &<Struct as GetFieldValue>::get_field_value(obj.arrow().arrow().arrow(), index),
        ))
    }

    #[inline]
    pub unsafe fn get_name(isolate: *mut Isolate, obj: DirectHandle<Struct>, index: u32) -> DirectHandle<String> {
        let struct_index = WasmTypeInfo::type_(
            Map::wasm_type_info(HeapObject::map(obj.arrow().arrow().arrow() as *const HeapObject).arrow()).arrow(),
        )
        .ref_index();
        rt::object!(sb = StringBuilder::construct());
        CanonicalTypeNamesProvider::print_field_name(get_canonical_type_names_provider(), sb, struct_index, index);
        to_internal_string(sb, isolate)
    }
}

impl<Struct: Copy, Subclass: Copy, const ID: u32> Count<Struct> for StructProxyImpl<Subclass, ID, Struct> {
    #[inline(always)]
    unsafe fn count(isolate: *mut Isolate, obj: DirectHandle<Struct>) -> u32 {
        StructProxyImpl::<Subclass, ID, Struct>::count(isolate, obj)
    }
}

impl<Struct: Copy, Subclass: Copy, const ID: u32> Get<Struct> for StructProxyImpl<Subclass, ID, Struct>
where
    Struct: GetFieldValue,
{
    #[inline(always)]
    unsafe fn get(isolate: *mut Isolate, obj: DirectHandle<Struct>, index: u32) -> DirectHandle<Object> {
        StructProxyImpl::<Subclass, ID, Struct>::get(isolate, obj, index)
    }
}

impl<Struct: Copy, Subclass: Copy, const ID: u32> GetName<Struct> for StructProxyImpl<Subclass, ID, Struct> {
    #[inline(always)]
    unsafe fn get_name(isolate: *mut Isolate, obj: DirectHandle<Struct>, index: u32) -> DirectHandle<String> {
        StructProxyImpl::<Subclass, ID, Struct>::get_name(isolate, obj, index)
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

pub static ARRAY_PROXY_CLASS_NAME: rt::Const<*const i8> = rt::Const::new(c"Array".as_ptr());

impl ArrayProxy {
    #[inline]
    pub unsafe fn create(isolate: *mut Isolate, value: DirectHandle<WasmArray>) -> DirectHandle<JSObject> {
        // leave map extensible
        let proxy = IndexedDebugProxyArrayProxy::create(isolate, value, false);
        let length = WasmArray::length(value.arrow().arrow().arrow());
        let length_obj = DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_from_uint::<
            Isolate,
            { AllocationType::Young as u8 },
        >(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            length,
        ));
        Object::set_property_isolate(
            isolate,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(proxy),
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::length_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            length_obj,
            StoreOrigin::Named,
            just_move::<ShouldThrow>(ShouldThrow::ThrowOnError),
        )
        .check();
        proxy
    }

    #[inline]
    pub unsafe fn create_template(isolate: *mut v8_isolate::Isolate) -> Local<FunctionTemplate> {
        let templ = IndexedDebugProxyArrayProxy::create_template(isolate);
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const templ,
            ))) as *mut Template,
            isolate,
            c"length".as_ptr(),
            Local::<Data>::from_local_number(Number::make_i32(isolate, 0)),
            NONE,
        );
        templ
    }

    #[inline]
    pub unsafe fn count(isolate: *mut Isolate, array: DirectHandle<WasmArray>) -> u32 {
        WasmArray::length(array.arrow().arrow().arrow())
    }

    #[inline]
    pub unsafe fn get(isolate: *mut Isolate, array: DirectHandle<WasmArray>, index: u32) -> DirectHandle<Object> {
        DirectHandle::<Object>::from_direct_handle_wasm_value_object(WasmValueObject::make(
            isolate,
            &WasmArray::get_element(array.arrow().arrow().arrow(), index),
        ))
    }
}

impl Count<WasmArray> for ArrayProxy {
    #[inline(always)]
    unsafe fn count(isolate: *mut Isolate, array: DirectHandle<WasmArray>) -> u32 { ArrayProxy::count(isolate, array) }
}

impl Get<WasmArray> for ArrayProxy {
    #[inline(always)]
    unsafe fn get(isolate: *mut Isolate, array: DirectHandle<WasmArray>, index: u32) -> DirectHandle<Object> {
        ArrayProxy::get(isolate, array, index)
    }
}

impl WasmValueObject {
    pub unsafe fn make(isolate: *mut Isolate, value: *const WasmValue) -> DirectHandle<Self> {
        let mut t = DirectHandle::<String>::new();
        let mut v = DirectHandle::<Object>::new();
        match WasmValue::type_(value).base.kind() {
            ValueKind::I8 => {
                // This can't be reached for most "top-level" things, only via nested
                // calls for struct/array fields.
                t = DirectHandle::<String>::from_handle_internalized_string(
                    FactoryBase::<Factory>::internalize_string(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"i8".as_ptr(),
                            __size: 2,
                            _of: std::marker::PhantomData,
                        },
                    ),
                );
                v = DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    WasmValue::to_i8_unchecked(value) as f64,
                ));
            }
            ValueKind::I16 => {
                // This can't be reached for most "top-level" things, only via nested
                // calls for struct/array fields.
                t = DirectHandle::<String>::from_handle_internalized_string(
                    FactoryBase::<Factory>::internalize_string(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"i16".as_ptr(),
                            __size: 3,
                            _of: std::marker::PhantomData,
                        },
                    ),
                );
                v = DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    WasmValue::to_i16_unchecked(value) as f64,
                ));
            }
            ValueKind::I32 => {
                t = DirectHandle::<String>::from_handle_internalized_string(
                    FactoryBase::<Factory>::internalize_string(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"i32".as_ptr(),
                            __size: 3,
                            _of: std::marker::PhantomData,
                        },
                    ),
                );
                v = DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_from_int(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    WasmValue::to_i32_unchecked(value),
                ));
            }
            ValueKind::I64 => {
                t = DirectHandle::<String>::from_handle_internalized_string(
                    FactoryBase::<Factory>::internalize_string(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"i64".as_ptr(),
                            __size: 3,
                            _of: std::marker::PhantomData,
                        },
                    ),
                );
                v = DirectHandle::<Object>::from_handle_bigint(BigInt::from_int64::<Isolate, Factory>(
                    isolate,
                    WasmValue::to_i64_unchecked(value),
                    AllocationType::Young,
                ));
            }
            ValueKind::F16 => {
                // This can't be reached for most "top-level" things, only via nested
                // calls for struct/array fields.
                t = DirectHandle::<String>::from_handle_internalized_string(
                    FactoryBase::<Factory>::internalize_string(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"f16".as_ptr(),
                            __size: 3,
                            _of: std::marker::PhantomData,
                        },
                    ),
                );
                v = DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    WasmValue::to_f16_unchecked(value) as f64,
                ));
            }
            ValueKind::F32 => {
                t = DirectHandle::<String>::from_handle_internalized_string(
                    FactoryBase::<Factory>::internalize_string(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"f32".as_ptr(),
                            __size: 3,
                            _of: std::marker::PhantomData,
                        },
                    ),
                );
                v = DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    WasmValue::to_f32_unchecked(value) as f64,
                ));
            }
            ValueKind::F64 => {
                t = DirectHandle::<String>::from_handle_internalized_string(
                    FactoryBase::<Factory>::internalize_string(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"f64".as_ptr(),
                            __size: 3,
                            _of: std::marker::PhantomData,
                        },
                    ),
                );
                v = DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    WasmValue::to_f64_unchecked(value),
                ));
            }
            ValueKind::S128 => {
                t = DirectHandle::<String>::from_handle_internalized_string(
                    FactoryBase::<Factory>::internalize_string(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"v128".as_ptr(),
                            __size: 4,
                            _of: std::marker::PhantomData,
                        },
                    ),
                );
                v = DirectHandle::<Object>::from_direct_handle(wasm_simd128_to_string(
                    isolate,
                    WasmValue::to_s128_unchecked(value),
                ));
            }
            ValueKind::RefNull | ValueKind::Ref => 'switch: {
                let ref_ = WasmValue::to_ref(value);
                if is_wasm_null(ref_.deref_object()) {
                    v = DirectHandle::<Object>::from_handle_null(FactoryBase::<Factory>::null_value(Isolate::factory(
                        isolate,
                    )
                        as *mut FactoryBase<Factory>));
                    t = get_ref_type_name(isolate, WasmValue::type_(value));
                    break 'switch;
                }
                if is_wasm_struct(ref_.deref_object()) {
                    let type_info = Map::wasm_type_info(
                        HeapObject::map(
                            cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(ref_.deref_object()).arrow(),
                        )
                        .arrow(),
                    );
                    t = get_ref_type_name(isolate, WasmTypeInfo::type_(type_info.arrow()));
                    v = DirectHandle::<Object>::from_direct_handle_js_object(StructProxyImplStructProxy::create(
                        isolate,
                        cast::<DirectHandle<Object>, DirectHandle<WasmStruct>, WasmStruct, Object>(ref_),
                    ));
                } else if is_wasm_custom_map(ref_.deref_object()) {
                    let type_info = Map::wasm_type_info(
                        HeapObject::map(
                            cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(ref_.deref_object()).arrow(),
                        )
                        .arrow(),
                    );
                    t = get_ref_type_name(isolate, WasmTypeInfo::type_(type_info.arrow()));
                    v = DirectHandle::<Object>::from_direct_handle_js_object(StructProxyImplCustomMapProxy::create(
                        isolate,
                        cast::<DirectHandle<Object>, DirectHandle<WasmCustomMap>, WasmCustomMap, Object>(ref_),
                    ));
                } else if is_wasm_array(ref_.deref_object()) {
                    let type_info = Map::wasm_type_info(
                        HeapObject::map(
                            cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(ref_.deref_object()).arrow(),
                        )
                        .arrow(),
                    );
                    t = get_ref_type_name(isolate, WasmTypeInfo::type_(type_info.arrow()));
                    v = DirectHandle::<Object>::from_direct_handle_js_object(ArrayProxy::create(
                        isolate,
                        cast::<DirectHandle<Object>, DirectHandle<WasmArray>, WasmArray, Object>(ref_),
                    ));
                } else if is_wasm_func_ref(ref_.deref_object()) {
                    let internal_fct = DirectHandle::<WasmInternalFunction>::with_object(
                        WasmFuncRef::internal(
                            cast::<TaggedObject, Tagged<WasmFuncRef>, WasmFuncRef, Object>(ref_.deref_object()).arrow(),
                            IsolateForSandbox::new::<Isolate>(isolate),
                        ),
                        isolate,
                    );
                    v = DirectHandle::<Object>::from_direct_handle_js_function(
                        WasmInternalFunction::get_or_create_external(internal_fct),
                    );
                    t = get_ref_type_name(isolate, WasmValue::type_(value));
                } else if is_js_function(ref_.deref_object())
                    || HeapObject::is_smi_object(ref_.deref_object())
                    || is_null_object(ref_.deref_object())
                    || is_string(ref_.deref_object())
                    || WasmValue::type_(value).base.is_reference_to(generic_kind::EXTERN)
                    || WasmValue::type_(value).base.is_reference_to(generic_kind::ANY)
                    || WasmValue::type_(value).base.is_reference_to(generic_kind::EXN)
                {
                    t = get_ref_type_name(isolate, WasmValue::type_(value));
                    v = ref_;
                } else {
                    // Fail gracefully.
                    rt::local!(error, array<i8, 64>);
                    let len = sn_print_f(
                        <span<i8>>::from_array::<array<i8, 64>, 64>(error),
                        c"unimplemented object type: %d".as_ptr(),
                        rt::va!(Map::instance_type(
                            HeapObject::map(
                                cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(ref_.deref_object()).arrow()
                            )
                            .arrow()
                        ) as i32),
                    );
                    t = get_ref_type_name(isolate, WasmValue::type_(value));
                    v = DirectHandle::<Object>::from_handle_internalized_string(
                        FactoryBase::<Factory>::internalize_string(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            basic_string_view::<i8, CharTraitsI8>::with_s(array::<i8, 64>::data(error), len as usize),
                        ),
                    );
                }
            }
            ValueKind::Void | ValueKind::Top | ValueKind::Bottom => {
                unreachable!();
            }
        }
        Self::make_string(isolate, t, v)
    }
}

pub unsafe fn get_wasm_debug_proxy(frame: *mut WasmFrame) -> DirectHandle<JSObject> { ContextProxy::create(frame) }

pub unsafe fn get_wasm_scope_iterator(frame: *mut WasmFrame) -> UniquePtrScopeIterator {
    UniquePtrScopeIterator::from_unique_ptr::<UniquePtrDebugWasmScopeIterator, DebugWasmScopeIterator>(
        &mut rt::scoped(make_unique::<DebugWasmScopeIterator>(DebugWasmScopeIterator::new(frame))).0,
    )
}

pub unsafe fn get_wasm_function_debug_name(
    isolate: *mut Isolate,
    instance_data: DirectHandle<WasmTrustedInstanceData>,
    func_index: u32,
) -> DirectHandle<String> {
    let native_module = WasmTrustedInstanceData::native_module(instance_data.arrow().arrow().arrow());
    let names = NativeModule::get_names_provider(native_module);
    rt::object!(sb = StringBuilder::construct());
    let behavior = FunctionNamesBehavior::DevTools;
    NamesProvider::print_function_name(names, sb, func_index, behavior, IndexAsComment::DontPrintIndex);
    to_internal_string(sb, isolate)
}

pub unsafe fn add_wasm_instance_object_internal_properties(
    isolate: *mut Isolate,
    mut result: DirectHandle<ArrayList>,
    instance: DirectHandle<WasmInstanceObject>,
) -> DirectHandle<ArrayList> {
    result = ArrayList::add_object_object(
        isolate,
        result,
        DirectHandle::<Object>::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            c"[[Module]]".as_ptr(),
            AllocationType::Young,
        )),
        DirectHandle::<Object>::from_direct_handle_wasm_module_object(direct_handle_tagged::<
            Tagged<WasmModuleObject>,
            WasmModuleObject,
        >(
            WasmInstanceObject::module_object(instance.arrow().arrow().arrow()),
            isolate,
        )),
        AllocationType::Young,
    );
    if FunctionsProxy::count(isolate, instance) != 0 {
        result = ArrayList::add_object_object(
            isolate,
            result,
            DirectHandle::<Object>::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                c"[[Functions]]".as_ptr(),
                AllocationType::Young,
            )),
            DirectHandle::<Object>::from_direct_handle_js_object(get_or_create_instance_proxy::<
                { IndexedDebugProxyFunctionsProxy::ID as u32 },
                FunctionsProxy,
                { DebugProxyId::FunctionsProxy as u32 },
            >(isolate, instance)),
            AllocationType::Young,
        );
    }
    if GlobalsProxy::count(isolate, instance) != 0 {
        result = ArrayList::add_object_object(
            isolate,
            result,
            DirectHandle::<Object>::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                c"[[Globals]]".as_ptr(),
                AllocationType::Young,
            )),
            DirectHandle::<Object>::from_direct_handle_js_object(get_or_create_instance_proxy::<
                { IndexedDebugProxyGlobalsProxy::ID as u32 },
                GlobalsProxy,
                { DebugProxyId::GlobalsProxy as u32 },
            >(isolate, instance)),
            AllocationType::Young,
        );
    }
    if MemoriesProxy::count(isolate, instance) != 0 {
        result = ArrayList::add_object_object(
            isolate,
            result,
            DirectHandle::<Object>::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                c"[[Memories]]".as_ptr(),
                AllocationType::Young,
            )),
            DirectHandle::<Object>::from_direct_handle_js_object(get_or_create_instance_proxy::<
                { IndexedDebugProxyMemoriesProxy::ID as u32 },
                MemoriesProxy,
                { DebugProxyId::MemoriesProxy as u32 },
            >(isolate, instance)),
            AllocationType::Young,
        );
    }
    if TablesProxy::count(isolate, instance) != 0 {
        result = ArrayList::add_object_object(
            isolate,
            result,
            DirectHandle::<Object>::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                c"[[Tables]]".as_ptr(),
                AllocationType::Young,
            )),
            DirectHandle::<Object>::from_direct_handle_js_object(get_or_create_instance_proxy::<
                { IndexedDebugProxyTablesProxy::ID as u32 },
                TablesProxy,
                { DebugProxyId::TablesProxy as u32 },
            >(isolate, instance)),
            AllocationType::Young,
        );
    }
    result
}

pub unsafe fn add_wasm_module_object_internal_properties(
    isolate: *mut Isolate,
    mut result: DirectHandle<ArrayList>,
    module_object: DirectHandle<WasmModuleObject>,
) -> DirectHandle<ArrayList> {
    result = ArrayList::add_object_object(
        isolate,
        result,
        DirectHandle::<Object>::from_handle_string(Factory::new_string_from_static_chars::<12>(
            Isolate::factory(isolate),
            rt::literal(b"[[Exports]]\0"),
            AllocationType::Young,
        )),
        DirectHandle::<Object>::from_direct_handle_js_array(get_exports(isolate, module_object)),
        AllocationType::Young,
    );
    result = ArrayList::add_object_object(
        isolate,
        result,
        DirectHandle::<Object>::from_handle_string(Factory::new_string_from_static_chars::<12>(
            Isolate::factory(isolate),
            rt::literal(b"[[Imports]]\0"),
            AllocationType::Young,
        )),
        DirectHandle::<Object>::from_direct_handle_js_array(get_imports(isolate, module_object)),
        AllocationType::Young,
    );
    result
}

pub unsafe fn add_wasm_table_object_internal_properties(
    isolate: *mut Isolate,
    mut result: DirectHandle<ArrayList>,
    table: DirectHandle<WasmTableObject>,
) -> DirectHandle<ArrayList> {
    let int_length = WasmTableObject::current_length(table.arrow().arrow().arrow());
    let length = int_length as u32;
    let entries = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        length,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    for i in 0..length {
        let entry = WasmTableObject::get(isolate, table, i);
        let mut mod_: *const WasmModule = std::ptr::null::<WasmModule>();
        if WasmTableObject::has_trusted_data(table.arrow().arrow().arrow()) {
            mod_ = WasmTrustedInstanceData::module(
                WasmTableObject::trusted_data(
                    table.arrow().arrow().arrow(),
                    IsolateForSandbox::new::<Isolate>(isolate),
                )
                .arrow(),
            );
        }
        rt::local!(
            wasm_value = WasmValue::construct_with_ref(
                entry,
                WasmTableObject::canonical_type(table.arrow().arrow().arrow(), mod_)
            )
        );
        let debug_value =
            DirectHandle::<Object>::from_direct_handle_wasm_value_object(WasmValueObject::make(isolate, wasm_value));
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            entries.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            i,
            debug_value.deref_object(),
            DEFAULT_MODE,
        );
    }
    let final_entries = DirectHandle::<JSArray>::from_handle(Factory::new_js_array_with_elements_u32(
        Isolate::factory(isolate),
        DirectHandle::<FixedArrayBase>::from_direct_handle_fixed_array(entries),
        ElementsKind::PACKED_ELEMENTS,
        length,
        AllocationType::Young,
    ));
    JSObject::set_prototype(
        isolate,
        DirectHandle::<JSObject>::from_direct_handle_js_array(final_entries),
        DirectHandle::<Object>::from_handle_null(FactoryBase::<Factory>::null_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        )),
        false,
        ShouldThrow::DontThrow,
    )
    .check();
    let entries_string = DirectHandle::<String>::from_handle(Factory::new_string_from_static_chars::<12>(
        Isolate::factory(isolate),
        rt::literal(b"[[Entries]]\0"),
        AllocationType::Young,
    ));
    result = ArrayList::add_object_object(
        isolate,
        result,
        DirectHandle::<Object>::from_direct_handle(entries_string),
        DirectHandle::<Object>::from_direct_handle_js_array(final_entries),
        AllocationType::Young,
    );
    result
}
