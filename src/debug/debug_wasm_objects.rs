// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/debug/debug-wasm-objects-inl.h, src/debug/debug-wasm-objects.cc, src/debug/debug-wasm-objects.h

use std::marker::PhantomData;
use std::ptr;
use crate::instance_types;
use crate::include::{v8_isolate, v8_object, v8_primitive};
use crate::include::v8_container::Array;
use crate::include::v8_function_callback::{GetIsolate, PropertyCallbackInfo};
use crate::include::v8_internal::NULL_ADDRESS;
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::{just, nothing};
use crate::include::v8_object::{DONT_DELETE, NONE, READ_ONLY, SideEffectType};
use crate::include::v8_primitive::{Integer, NewStringType, Number};
use crate::include::v8_template::{
    ConstructorBehavior, FunctionTemplate, IndexedPropertyHandlerConfiguration, Intercepted,
    NamedPropertyHandlerConfiguration, property_handler_flags,
};
use crate::include::v8_value::Value;
use crate::lib::array::array;
use crate::lib::memory::{default_delete, make_unique, unique_ptr};
use crate::lib::optional::optional_2;
use crate::lib::span::span;
use crate::lib::string_view::string_view;
use crate::src::api::api::{Holder, Utils};
use crate::src::api::api_natives::ApiNatives;
use crate::src::base::logging::{check_le, unreachable};
use crate::src::base::memory::memory;
use crate::src::base::strings::snprintf;
use crate::src::common::globals::{
    AllocationHint, AllocationType, MinimumCapacity, NewJSObjectType, ShouldThrow, StoreOrigin, TAGGED_SIZE,
};
use crate::src::common::simd128::Simd128;
use crate::src::debug::debug_interface::{ScopeIterator, ScopeIteratorScopeType, ScopeIteratorVariableInfo};
use crate::src::debug::interface_types::Location;
use crate::src::execution::frame_constants::TypedFrameConstants;
use crate::src::execution::frames::{StackFrame, WasmFrame};
use crate::src::execution::isolate::{Isolate, assign_return_on_exception_2};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2, direct_handle_tagged};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle, NULL_MAYBE_HANDLE};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::cast;
use crate::src::objects::dictionary::{
    BaseDictionaryShape, BaseNameDictionary, BaseNameDictionaryShape, NameDictionary, NameDictionaryShape,
};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::fixed_array::{ArrayList, DEFAULT_MODE, FixedArray};
use crate::src::objects::hash_table::{BaseShape, HashTable, MAX_CAPACITY};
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
use crate::src::objects::union::JSAny;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::wasm::canonical_types::get_type_canonicalizer;
use crate::src::wasm::module_instantiate::PrecreateExternal;
use crate::src::wasm::names_provider::{FunctionNamesBehavior, IndexAsComment};
use crate::src::wasm::string_builder::StringBuilder;
use crate::src::wasm::value_type::{CanonicalValueType, ValueKind, generic_kind};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_engine::get_canonical_type_names_provider;
use crate::src::wasm::wasm_module::{WasmModule, get_exports, get_imports};
use crate::src::wasm::wasm_objects::{
    WasmArray, WasmCustomMap, WasmFuncRef, WasmInstanceObject, WasmInternalFunction, WasmModuleObject, WasmStruct,
    WasmTableObject, WasmTrustedInstanceData,
};
use crate::src::wasm::wasm_value::WasmValue;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmValueObject {
    pub base: JSObject,
}

rt::derives!(WasmValueObject, base: JSObject);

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
    pub unsafe fn set_type(&self, value: Tagged<String>, mode: WriteBarrierMode) {
        // DCHECK(set_condition);
        <TaggedField<String, 12>>::store::<12>(TaggedHeapObject::from_heap_object(self.base.base.base.p()), value);
        // DCHECK(TrustedHeapLayout::IsOwnedByAnyHeap(object));
        WriteBarrier::for_value_ptr_compressed_maybe_object_slot(
            self.base.base.base.p(),
            self.raw_maybe_weak_field(Self::TYPE_OFFSET as i32),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn type_(&self) -> Tagged<String> {
        let value = <TaggedField<String, 12>>::load::<Tagged<String>, 12>(
            TaggedHeapObject::from_heap_object(self.base.base.base.p()),
            0,
        );
        // DCHECK(get_condition);
        value
    }

    #[inline]
    pub unsafe fn set_value(&self, value: TaggedObject, mode: WriteBarrierMode) {
        // DCHECK(set_condition);
        <TaggedField<Object, 16>>::store_object::<16>(
            TaggedHeapObject::from_heap_object(self.base.base.base.p()),
            value,
        );
        // DCHECK(TrustedHeapLayout::IsOwnedByAnyHeap(object));
        WriteBarrier::for_value_ptr_compressed_maybe_object_slot_object(
            self.base.base.base.p(),
            self.raw_maybe_weak_field(Self::VALUE_OFFSET as i32),
            value,
            mode,
        );
    }
}

pub unsafe fn to_internal_string(sb: Ptr<StringBuilder>, isolate: Ptr<Isolate>) -> DirectHandle<String> {
    DirectHandle::from_handle(
        isolate.factory().internalize_utf8_string(string_view::with_value(sb.start(), sb.length())),
    )
}

pub unsafe fn get_debug_break_fp(frame: Ptr<WasmFrame>) -> usize {
    let callee_fp = frame.callee_fp();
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
    pub const LAST_INSTANCE_PROXY_ID: Self = Self::TablesProxy;

    pub const LAST_PROXY_ID: Self = Self::ArrayProxy;

    pub const NUM_INSTANCE_PROXIES: Self = Self::ContextProxy;
}

pub const WASM_VALUE_MAP_INDEX: i32 = DebugProxyId::NumProxies as i32;

pub const NUM_DEBUG_MAPS: i32 = WASM_VALUE_MAP_INDEX + 1;

pub unsafe fn get_or_create_debug_maps(isolate: Ptr<Isolate>) -> DirectHandle<FixedArray> {
    let mut maps = <DirectHandle<FixedArray>>::from_handle(isolate.wasm_debug_maps());
    if *Ptr::to(&mut maps.ulength()).value_move() == 0 {
        maps = <DirectHandle<FixedArray>>::from_handle(
            isolate.factory().new_fixed_array_with_holes(NUM_DEBUG_MAPS as u32, AllocationType::Young),
        );
        isolate.native_context().set_wasm_debug_maps(maps.deref());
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
    isolate: Ptr<Isolate>,
    id: DebugProxyId,
    create_template_fn: Option<unsafe fn(*mut v8_isolate::Isolate) -> Local<FunctionTemplate>>,
    make_non_extensible: bool,
) -> DirectHandle<Map> {
    let maps = get_or_create_debug_maps(isolate);
    check_le!(
        DebugProxyId::NumProxies as u32,
        *Ptr::to(&mut maps.ulength()).value_move(),
        c"static_cast<uint32_t>(kNumProxies) <= maps->ulength().value()"
    );
    if !maps.is_the_hole(isolate, id as u32) {
        return direct_handle_tagged(cast::<Map, Object, _, Tagged<Map>>(maps.get(id as u32)), isolate);
    }
    let tmp: Local<FunctionTemplate> = rt::known(create_template_fn)(isolate.raw() as *mut v8_isolate::Isolate);
    let fun = ApiNatives::instantiate_function(
        isolate,
        Utils::open_direct_handle_function_template(tmp.deref()),
        MaybeDirectHandle::new(),
    )
    .to_handle_checked();
    let map = JSFunction::get_derived_map(
        isolate,
        DirectHandle::from_handle(fun),
        DirectHandle::from_handle_js_function(fun),
    )
    .to_handle_checked();
    Map::set_prototype_isolate(
        isolate,
        DirectHandle::from_handle(map),
        DirectHandle::from_handle_null(isolate.factory().null_value()),
        true,
    );
    if make_non_extensible {
        map.set_is_extensible(false);
    }
    maps.set_value(id as u32, TaggedObject::from_tagged_impl(map.deref().base.base), DEFAULT_MODE);
    DirectHandle::from_handle(map)
}

/// Base class for debug proxies, offers indexed access. The subclasses
/// need to implement |Count| and |Get| methods appropriately.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexedDebugProxy<T, const ID: u32, Provider> {
    pub _empty: u8,
    pub _of: PhantomData<(T, Provider)>,
}

pub type IndexedDebugProxyEnum = u32;
pub const PROVIDER_FIELD: IndexedDebugProxyEnum = 0;
pub const FIELD_COUNT: IndexedDebugProxyEnum = 1;

impl IndexedDebugProxy<FunctionsProxy, { DebugProxyId::FunctionsProxy as u32 }, WasmInstanceObject> {
    pub const ID: DebugProxyId = DebugProxyId::FunctionsProxy;

    #[inline]
    pub unsafe fn create(
        isolate: Ptr<Isolate>,
        provider: DirectHandle<WasmInstanceObject>,
        make_map_non_extensible: bool,
    ) -> DirectHandle<JSObject> {
        let object_map = get_or_create_debug_proxy_map(
            isolate,
            Self::ID,
            Some(<NamedDebugProxy<FunctionsProxy, { DebugProxyId::FunctionsProxy as u32 }>>::create_template_plain),
            make_map_non_extensible,
        );
        let object = isolate.factory().new_fast_or_slow_js_object_from_map_with_number_of_slow_properties(
            object_map,
            0,
            AllocationType::Young,
            MaybeDirectHandle::from_direct_handle(<DirectHandle<AllocationSite>>::null()),
            NewJSObjectType::MaybeEmbedderFieldsAndApiWrapper,
        );
        object.set_embedder_field(PROVIDER_FIELD as i32, TaggedObject::from_tagged_impl(provider.deref().base.base));
        DirectHandle::from_handle(object)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn create_template(isolate: Ptr<v8_isolate::Isolate>) -> Local<FunctionTemplate> {
        let templ = FunctionTemplate::make(
            isolate,
            None,
            Local::new(),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        );
        templ.set_class_name(
            Ptr::to(&mut v8_primitive::String::new_from_utf8(isolate, *CLASS_NAME.p(), NewStringType::Normal, -1))
                .to_local_checked(),
        );
        templ.instance_template().set_internal_field_count(FIELD_COUNT as i32);
        templ.instance_template().set_handler_indexed_property_handler_configuration(Ptr::to(&mut IndexedPropertyHandlerConfiguration::with_definer_and_descriptor(Some(Self::indexed_getter_plain), None, Some(Self::indexed_query_plain), None, Some(<NamedDebugProxy<FunctionsProxy, { DebugProxyId::FunctionsProxy as u32 }>>::indexed_enumerator_plain), None, Some(Self::indexed_descriptor_plain), Local::new(), property_handler_flags::HAS_NO_SIDE_EFFECT)));
        templ
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn indexed_getter_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_getter::<FunctionsProxy>(p0, Ptr::new(p1)) as u32
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn indexed_descriptor_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_descriptor::<FunctionsProxy>(p0, Ptr::new(p1)) as u32
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn indexed_query_plain(p0: u32, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::indexed_query::<FunctionsProxy>(p0, Ptr::new(p1)) as u32
    }
}

impl IndexedDebugProxy<GlobalsProxy, { DebugProxyId::GlobalsProxy as u32 }, WasmInstanceObject> {
    pub const ID: DebugProxyId = DebugProxyId::GlobalsProxy;

    #[inline]
    pub unsafe fn create(
        isolate: Ptr<Isolate>,
        provider: DirectHandle<WasmInstanceObject>,
        make_map_non_extensible: bool,
    ) -> DirectHandle<JSObject> {
        let object_map = get_or_create_debug_proxy_map(
            isolate,
            Self::ID,
            Some(<NamedDebugProxy<GlobalsProxy, { DebugProxyId::GlobalsProxy as u32 }>>::create_template_plain),
            make_map_non_extensible,
        );
        let object = isolate.factory().new_fast_or_slow_js_object_from_map_with_number_of_slow_properties(
            object_map,
            0,
            AllocationType::Young,
            MaybeDirectHandle::from_direct_handle(<DirectHandle<AllocationSite>>::null()),
            NewJSObjectType::MaybeEmbedderFieldsAndApiWrapper,
        );
        object.set_embedder_field(PROVIDER_FIELD as i32, TaggedObject::from_tagged_impl(provider.deref().base.base));
        DirectHandle::from_handle(object)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn create_template(isolate: Ptr<v8_isolate::Isolate>) -> Local<FunctionTemplate> {
        let templ = FunctionTemplate::make(
            isolate,
            None,
            Local::new(),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        );
        templ.set_class_name(
            Ptr::to(&mut v8_primitive::String::new_from_utf8(
                isolate,
                *GLOBALS_PROXY_CLASS_NAME.p(),
                NewStringType::Normal,
                -1,
            ))
            .to_local_checked(),
        );
        templ.instance_template().set_internal_field_count(FIELD_COUNT as i32);
        templ.instance_template().set_handler_indexed_property_handler_configuration(Ptr::to(
            &mut IndexedPropertyHandlerConfiguration::with_definer_and_descriptor(
                Some(Self::indexed_getter_plain),
                None,
                Some(Self::indexed_query_plain),
                None,
                Some(<NamedDebugProxy<GlobalsProxy, { DebugProxyId::GlobalsProxy as u32 }>>::indexed_enumerator_plain),
                None,
                Some(Self::indexed_descriptor_plain),
                Local::new(),
                property_handler_flags::HAS_NO_SIDE_EFFECT,
            ),
        ));
        templ
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn indexed_getter_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_getter::<GlobalsProxy>(p0, Ptr::new(p1)) as u32
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn indexed_descriptor_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_descriptor::<GlobalsProxy>(p0, Ptr::new(p1)) as u32
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn indexed_query_plain(p0: u32, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::indexed_query::<GlobalsProxy>(p0, Ptr::new(p1)) as u32
    }
}

impl IndexedDebugProxy<LocalsProxy, { DebugProxyId::LocalsProxy as u32 }, FixedArray> {
    pub const ID: DebugProxyId = DebugProxyId::LocalsProxy;

    #[inline]
    pub unsafe fn create(
        isolate: Ptr<Isolate>,
        provider: DirectHandle<FixedArray>,
        make_map_non_extensible: bool,
    ) -> DirectHandle<JSObject> {
        let object_map = get_or_create_debug_proxy_map(
            isolate,
            Self::ID,
            Some(
                NamedDebugProxy::<LocalsProxy, { DebugProxyId::LocalsProxy as u32 }, FixedArray>::create_template_plain,
            ),
            make_map_non_extensible,
        );
        let object = isolate.factory().new_fast_or_slow_js_object_from_map_with_number_of_slow_properties(
            object_map,
            0,
            AllocationType::Young,
            MaybeDirectHandle::from_direct_handle(<DirectHandle<AllocationSite>>::null()),
            NewJSObjectType::MaybeEmbedderFieldsAndApiWrapper,
        );
        object.set_embedder_field(PROVIDER_FIELD as i32, TaggedObject::from_tagged_impl(provider.deref().base.base));
        DirectHandle::from_handle(object)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn create_template(isolate: Ptr<v8_isolate::Isolate>) -> Local<FunctionTemplate> {
        let templ = FunctionTemplate::make(
            isolate,
            None,
            Local::new(),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        );
        templ.set_class_name(
            Ptr::to(&mut v8_primitive::String::new_from_utf8(
                isolate,
                *LOCALS_PROXY_CLASS_NAME.p(),
                NewStringType::Normal,
                -1,
            ))
            .to_local_checked(),
        );
        templ.instance_template().set_internal_field_count(FIELD_COUNT as i32);
        templ.instance_template().set_handler_indexed_property_handler_configuration(Ptr::to(&mut IndexedPropertyHandlerConfiguration::with_definer_and_descriptor(Some(Self::indexed_getter_plain), None, Some(Self::indexed_query_plain), None, Some(NamedDebugProxy::<LocalsProxy, { DebugProxyId::LocalsProxy as u32 }, FixedArray>::indexed_enumerator_plain), None, Some(Self::indexed_descriptor_plain), Local::new(), property_handler_flags::HAS_NO_SIDE_EFFECT)));
        templ
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn indexed_getter_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_getter::<LocalsProxy>(p0, Ptr::new(p1)) as u32
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn indexed_descriptor_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_descriptor::<LocalsProxy>(p0, Ptr::new(p1)) as u32
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn indexed_query_plain(p0: u32, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::indexed_query::<LocalsProxy>(p0, Ptr::new(p1)) as u32
    }
}

impl IndexedDebugProxy<MemoriesProxy, { DebugProxyId::MemoriesProxy as u32 }, WasmInstanceObject> {
    pub const ID: DebugProxyId = DebugProxyId::MemoriesProxy;

    #[inline]
    pub unsafe fn create(
        isolate: Ptr<Isolate>,
        provider: DirectHandle<WasmInstanceObject>,
        make_map_non_extensible: bool,
    ) -> DirectHandle<JSObject> {
        let object_map = get_or_create_debug_proxy_map(
            isolate,
            Self::ID,
            Some(<NamedDebugProxy<MemoriesProxy, { DebugProxyId::MemoriesProxy as u32 }>>::create_template_plain),
            make_map_non_extensible,
        );
        let object = isolate.factory().new_fast_or_slow_js_object_from_map_with_number_of_slow_properties(
            object_map,
            0,
            AllocationType::Young,
            MaybeDirectHandle::from_direct_handle(<DirectHandle<AllocationSite>>::null()),
            NewJSObjectType::MaybeEmbedderFieldsAndApiWrapper,
        );
        object.set_embedder_field(PROVIDER_FIELD as i32, TaggedObject::from_tagged_impl(provider.deref().base.base));
        DirectHandle::from_handle(object)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn create_template(isolate: Ptr<v8_isolate::Isolate>) -> Local<FunctionTemplate> {
        let templ = FunctionTemplate::make(
            isolate,
            None,
            Local::new(),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        );
        templ.set_class_name(
            Ptr::to(&mut v8_primitive::String::new_from_utf8(
                isolate,
                *MEMORIES_PROXY_CLASS_NAME.p(),
                NewStringType::Normal,
                -1,
            ))
            .to_local_checked(),
        );
        templ.instance_template().set_internal_field_count(FIELD_COUNT as i32);
        templ.instance_template().set_handler_indexed_property_handler_configuration(Ptr::to(
            &mut IndexedPropertyHandlerConfiguration::with_definer_and_descriptor(
                Some(Self::indexed_getter_plain),
                None,
                Some(Self::indexed_query_plain),
                None,
                Some(
                    <NamedDebugProxy<MemoriesProxy, { DebugProxyId::MemoriesProxy as u32 }>>::indexed_enumerator_plain,
                ),
                None,
                Some(Self::indexed_descriptor_plain),
                Local::new(),
                property_handler_flags::HAS_NO_SIDE_EFFECT,
            ),
        ));
        templ
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn indexed_getter_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_getter::<MemoriesProxy>(p0, Ptr::new(p1)) as u32
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn indexed_descriptor_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_descriptor::<MemoriesProxy>(p0, Ptr::new(p1)) as u32
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn indexed_query_plain(p0: u32, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::indexed_query::<MemoriesProxy>(p0, Ptr::new(p1)) as u32
    }
}

impl IndexedDebugProxy<StackProxy, { DebugProxyId::StackProxy as u32 }, FixedArray> {
    pub const ID: DebugProxyId = DebugProxyId::StackProxy;

    #[inline]
    pub unsafe fn create(
        isolate: Ptr<Isolate>,
        provider: DirectHandle<FixedArray>,
        make_map_non_extensible: bool,
    ) -> DirectHandle<JSObject> {
        let object_map = get_or_create_debug_proxy_map(
            isolate,
            Self::ID,
            Some(Self::create_template_plain),
            make_map_non_extensible,
        );
        let object = isolate.factory().new_fast_or_slow_js_object_from_map_with_number_of_slow_properties(
            object_map,
            0,
            AllocationType::Young,
            MaybeDirectHandle::from_direct_handle(<DirectHandle<AllocationSite>>::null()),
            NewJSObjectType::MaybeEmbedderFieldsAndApiWrapper,
        );
        object.set_embedder_field(PROVIDER_FIELD as i32, TaggedObject::from_tagged_impl(provider.deref().base.base));
        DirectHandle::from_handle(object)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn create_template(isolate: Ptr<v8_isolate::Isolate>) -> Local<FunctionTemplate> {
        let templ = FunctionTemplate::make(
            isolate,
            None,
            Local::new(),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        );
        templ.set_class_name(
            Ptr::to(&mut v8_primitive::String::new_from_utf8(
                isolate,
                *STACK_PROXY_CLASS_NAME.p(),
                NewStringType::Normal,
                -1,
            ))
            .to_local_checked(),
        );
        templ.instance_template().set_internal_field_count(FIELD_COUNT as i32);
        templ.instance_template().set_handler_indexed_property_handler_configuration(Ptr::to(
            &mut IndexedPropertyHandlerConfiguration::with_definer_and_descriptor(
                Some(Self::indexed_getter_plain),
                None,
                Some(Self::indexed_query_plain),
                None,
                Some(Self::indexed_enumerator_plain),
                None,
                Some(Self::indexed_descriptor_plain),
                Local::new(),
                property_handler_flags::HAS_NO_SIDE_EFFECT,
            ),
        ));
        templ
    }

    pub unsafe fn create_template_plain(p0: *mut v8_isolate::Isolate) -> Local<FunctionTemplate> {
        Self::create_template(Ptr::new(p0))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn indexed_getter_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_getter::<StackProxy>(p0, Ptr::new(p1)) as u32
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn indexed_descriptor_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_descriptor::<StackProxy>(p0, Ptr::new(p1)) as u32
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn indexed_query_plain(p0: u32, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::indexed_query::<StackProxy>(p0, Ptr::new(p1)) as u32
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn indexed_enumerator_plain(p0: *const PropertyCallbackInfo<Array>) {
        Self::indexed_enumerator(Ptr::new(p0))
    }
}

impl IndexedDebugProxy<TablesProxy, { DebugProxyId::TablesProxy as u32 }, WasmInstanceObject> {
    pub const ID: DebugProxyId = DebugProxyId::TablesProxy;

    #[inline]
    pub unsafe fn create(
        isolate: Ptr<Isolate>,
        provider: DirectHandle<WasmInstanceObject>,
        make_map_non_extensible: bool,
    ) -> DirectHandle<JSObject> {
        let object_map = get_or_create_debug_proxy_map(
            isolate,
            Self::ID,
            Some(<NamedDebugProxy<TablesProxy, { DebugProxyId::TablesProxy as u32 }>>::create_template_plain),
            make_map_non_extensible,
        );
        let object = isolate.factory().new_fast_or_slow_js_object_from_map_with_number_of_slow_properties(
            object_map,
            0,
            AllocationType::Young,
            MaybeDirectHandle::from_direct_handle(<DirectHandle<AllocationSite>>::null()),
            NewJSObjectType::MaybeEmbedderFieldsAndApiWrapper,
        );
        object.set_embedder_field(PROVIDER_FIELD as i32, TaggedObject::from_tagged_impl(provider.deref().base.base));
        DirectHandle::from_handle(object)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn create_template(isolate: Ptr<v8_isolate::Isolate>) -> Local<FunctionTemplate> {
        let templ = FunctionTemplate::make(
            isolate,
            None,
            Local::new(),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        );
        templ.set_class_name(
            Ptr::to(&mut v8_primitive::String::new_from_utf8(
                isolate,
                *TABLES_PROXY_CLASS_NAME.p(),
                NewStringType::Normal,
                -1,
            ))
            .to_local_checked(),
        );
        templ.instance_template().set_internal_field_count(FIELD_COUNT as i32);
        templ.instance_template().set_handler_indexed_property_handler_configuration(Ptr::to(
            &mut IndexedPropertyHandlerConfiguration::with_definer_and_descriptor(
                Some(Self::indexed_getter_plain),
                None,
                Some(Self::indexed_query_plain),
                None,
                Some(<NamedDebugProxy<TablesProxy, { DebugProxyId::TablesProxy as u32 }>>::indexed_enumerator_plain),
                None,
                Some(Self::indexed_descriptor_plain),
                Local::new(),
                property_handler_flags::HAS_NO_SIDE_EFFECT,
            ),
        ));
        templ
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn indexed_getter_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_getter::<TablesProxy>(p0, Ptr::new(p1)) as u32
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn indexed_descriptor_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_descriptor::<TablesProxy>(p0, Ptr::new(p1)) as u32
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn indexed_query_plain(p0: u32, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::indexed_query::<TablesProxy>(p0, Ptr::new(p1)) as u32
    }
}

impl IndexedDebugProxy<ArrayProxy, { DebugProxyId::ArrayProxy as u32 }, WasmArray> {
    pub const ID: DebugProxyId = DebugProxyId::ArrayProxy;

    #[inline]
    pub unsafe fn create(
        isolate: Ptr<Isolate>,
        provider: DirectHandle<WasmArray>,
        make_map_non_extensible: bool,
    ) -> DirectHandle<JSObject> {
        let object_map = get_or_create_debug_proxy_map(
            isolate,
            Self::ID,
            Some(ArrayProxy::create_template_plain),
            make_map_non_extensible,
        );
        let object = isolate.factory().new_fast_or_slow_js_object_from_map_with_number_of_slow_properties(
            object_map,
            0,
            AllocationType::Young,
            MaybeDirectHandle::from_direct_handle(<DirectHandle<AllocationSite>>::null()),
            NewJSObjectType::MaybeEmbedderFieldsAndApiWrapper,
        );
        object.set_embedder_field(PROVIDER_FIELD as i32, TaggedObject::from_tagged_impl(provider.deref().base.base));
        DirectHandle::from_handle(object)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn create_template(isolate: Ptr<v8_isolate::Isolate>) -> Local<FunctionTemplate> {
        let templ = FunctionTemplate::make(
            isolate,
            None,
            Local::new(),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        );
        templ.set_class_name(
            Ptr::to(&mut v8_primitive::String::new_from_utf8(
                isolate,
                *ARRAY_PROXY_CLASS_NAME.p(),
                NewStringType::Normal,
                -1,
            ))
            .to_local_checked(),
        );
        templ.instance_template().set_internal_field_count(FIELD_COUNT as i32);
        templ.instance_template().set_handler_indexed_property_handler_configuration(Ptr::to(
            &mut IndexedPropertyHandlerConfiguration::with_definer_and_descriptor(
                Some(Self::indexed_getter_plain),
                None,
                Some(Self::indexed_query_plain),
                None,
                Some(Self::indexed_enumerator_plain),
                None,
                Some(Self::indexed_descriptor_plain),
                Local::new(),
                property_handler_flags::HAS_NO_SIDE_EFFECT,
            ),
        ));
        templ
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn indexed_getter_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_getter::<ArrayProxy>(p0, Ptr::new(p1)) as u32
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn indexed_descriptor_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_descriptor::<ArrayProxy>(p0, Ptr::new(p1)) as u32
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn indexed_query_plain(p0: u32, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::indexed_query::<ArrayProxy>(p0, Ptr::new(p1)) as u32
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn indexed_enumerator_plain(p0: *const PropertyCallbackInfo<Array>) {
        Self::indexed_enumerator(Ptr::new(p0))
    }
}

impl IndexedDebugProxy<CustomMapProxy, { DebugProxyId::CustomMapProxy as u32 }, WasmCustomMap> {
    pub const ID: DebugProxyId = DebugProxyId::CustomMapProxy;

    #[inline]
    pub unsafe fn create(
        isolate: Ptr<Isolate>,
        provider: DirectHandle<WasmCustomMap>,
        make_map_non_extensible: bool,
    ) -> DirectHandle<JSObject> {
        let object_map = get_or_create_debug_proxy_map(isolate, Self::ID, Some(NamedDebugProxy::<CustomMapProxy, { DebugProxyId::CustomMapProxy as u32 }, WasmCustomMap>::create_template_plain), make_map_non_extensible);
        let object = isolate.factory().new_fast_or_slow_js_object_from_map_with_number_of_slow_properties(
            object_map,
            0,
            AllocationType::Young,
            MaybeDirectHandle::from_direct_handle(<DirectHandle<AllocationSite>>::null()),
            NewJSObjectType::MaybeEmbedderFieldsAndApiWrapper,
        );
        object.set_embedder_field(PROVIDER_FIELD as i32, TaggedObject::from_tagged_impl(provider.deref().base.base));
        DirectHandle::from_handle(object)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn create_template(isolate: Ptr<v8_isolate::Isolate>) -> Local<FunctionTemplate> {
        let templ = FunctionTemplate::make(
            isolate,
            None,
            Local::new(),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        );
        templ.set_class_name(
            Ptr::to(&mut v8_primitive::String::new_from_utf8(
                isolate,
                *STRUCT_PROXY_IMPL_CLASS_NAME.p(),
                NewStringType::Normal,
                -1,
            ))
            .to_local_checked(),
        );
        templ.instance_template().set_internal_field_count(FIELD_COUNT as i32);
        templ.instance_template().set_handler_indexed_property_handler_configuration(Ptr::to(&mut IndexedPropertyHandlerConfiguration::with_definer_and_descriptor(Some(Self::indexed_getter_plain), None, Some(Self::indexed_query_plain), None, Some(NamedDebugProxy::<CustomMapProxy, { DebugProxyId::CustomMapProxy as u32 }, WasmCustomMap>::indexed_enumerator_plain), None, Some(Self::indexed_descriptor_plain), Local::new(), property_handler_flags::HAS_NO_SIDE_EFFECT)));
        templ
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn indexed_getter_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_getter::<StructProxyImpl<CustomMapProxy, { DebugProxyId::CustomMapProxy as u32 }, WasmCustomMap>>(
            p0,
            Ptr::new(p1),
        ) as u32
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn indexed_descriptor_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_descriptor::<
            StructProxyImpl<CustomMapProxy, { DebugProxyId::CustomMapProxy as u32 }, WasmCustomMap>,
        >(p0, Ptr::new(p1)) as u32
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn indexed_query_plain(p0: u32, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::indexed_query::<StructProxyImpl<CustomMapProxy, { DebugProxyId::CustomMapProxy as u32 }, WasmCustomMap>>(
            p0,
            Ptr::new(p1),
        ) as u32
    }
}

impl IndexedDebugProxy<StructProxy, { DebugProxyId::StructProxy as u32 }, WasmStruct> {
    pub const ID: DebugProxyId = DebugProxyId::StructProxy;

    #[inline]
    pub unsafe fn create(
        isolate: Ptr<Isolate>,
        provider: DirectHandle<WasmStruct>,
        make_map_non_extensible: bool,
    ) -> DirectHandle<JSObject> {
        let object_map = get_or_create_debug_proxy_map(
            isolate,
            Self::ID,
            Some(
                NamedDebugProxy::<StructProxy, { DebugProxyId::StructProxy as u32 }, WasmStruct>::create_template_plain,
            ),
            make_map_non_extensible,
        );
        let object = isolate.factory().new_fast_or_slow_js_object_from_map_with_number_of_slow_properties(
            object_map,
            0,
            AllocationType::Young,
            MaybeDirectHandle::from_direct_handle(<DirectHandle<AllocationSite>>::null()),
            NewJSObjectType::MaybeEmbedderFieldsAndApiWrapper,
        );
        object.set_embedder_field(PROVIDER_FIELD as i32, TaggedObject::from_tagged_impl(provider.deref().base.base));
        DirectHandle::from_handle(object)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn create_template(isolate: Ptr<v8_isolate::Isolate>) -> Local<FunctionTemplate> {
        let templ = FunctionTemplate::make(
            isolate,
            None,
            Local::new(),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        );
        templ.set_class_name(
            Ptr::to(&mut v8_primitive::String::new_from_utf8(
                isolate,
                *STRUCT_PROXY_IMPL_CLASS_NAME.p(),
                NewStringType::Normal,
                -1,
            ))
            .to_local_checked(),
        );
        templ.instance_template().set_internal_field_count(FIELD_COUNT as i32);
        templ.instance_template().set_handler_indexed_property_handler_configuration(Ptr::to(&mut IndexedPropertyHandlerConfiguration::with_definer_and_descriptor(Some(Self::indexed_getter_plain), None, Some(Self::indexed_query_plain), None, Some(NamedDebugProxy::<StructProxy, { DebugProxyId::StructProxy as u32 }, WasmStruct>::indexed_enumerator_plain), None, Some(Self::indexed_descriptor_plain), Local::new(), property_handler_flags::HAS_NO_SIDE_EFFECT)));
        templ
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn indexed_getter_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_getter::<StructProxyImpl<StructProxy, { DebugProxyId::StructProxy as u32 }, WasmStruct>>(
            p0,
            Ptr::new(p1),
        ) as u32
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn indexed_descriptor_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_descriptor::<StructProxyImpl<StructProxy, { DebugProxyId::StructProxy as u32 }, WasmStruct>>(
            p0,
            Ptr::new(p1),
        ) as u32
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn indexed_query_plain(p0: u32, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::indexed_query::<StructProxyImpl<StructProxy, { DebugProxyId::StructProxy as u32 }, WasmStruct>>(
            p0,
            Ptr::new(p1),
        ) as u32
    }
}

impl<T: Copy, const ID: u32, Provider: Copy> IndexedDebugProxy<T, ID, Provider> {
    #[inline]
    pub unsafe fn get_isolate<V: Copy>(info: Ptr<PropertyCallbackInfo<V>>) -> Ptr<Isolate>
    where
        PropertyCallbackInfo<V>: GetIsolate,
    {
        <PropertyCallbackInfo<V> as GetIsolate>::get_isolate(&info).cast()
    }

    #[inline]
    pub unsafe fn get_holder<V: Copy>(info: Ptr<PropertyCallbackInfo<V>>) -> DirectHandle<JSObject>
    where
        PropertyCallbackInfo<V>: Holder,
    {
        DirectHandle::from_handle(cast::<JSObject, JSReceiver, _, Handle_2<JSObject>>(Utils::open_handle_object(
            <PropertyCallbackInfo<V> as Holder>::holder(&info).deref(),
        )))
    }

    #[inline]
    pub unsafe fn get_provider_js_object(
        holder: DirectHandle<JSObject>,
        isolate: Ptr<Isolate>,
    ) -> DirectHandle<Provider> {
        direct_handle_tagged(
            cast::<Provider, Object, _, Tagged<Provider>>(holder.get_embedder_field(PROVIDER_FIELD as i32)),
            isolate,
        )
    }

    #[inline]
    pub unsafe fn get_provider<V: Copy>(info: Ptr<PropertyCallbackInfo<V>>) -> DirectHandle<Provider>
    where
        PropertyCallbackInfo<V>: Holder + GetIsolate,
    {
        Self::get_provider_js_object(Self::get_holder(info), Self::get_isolate(info))
    }

    #[inline]
    pub unsafe fn indexed_getter<U: Copy>(index: u32, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted
    where
        U: Count<Provider> + Get<Provider>,
    {
        let isolate = Self::get_isolate(info);
        let provider = Self::get_provider(info);
        if index < <U as Count<Provider>>::count(isolate, provider) {
            let value = <U as Get<Provider>>::get(isolate, provider, index);
            Ptr::to(&mut info.get_return_value()).set_local(Utils::to_local_object(value));
            return Intercepted::Yes;
        }
        Intercepted::No
    }

    #[inline]
    pub unsafe fn indexed_descriptor<U: Copy>(index: u32, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted
    where
        U: Count<Provider> + Get<Provider>,
    {
        let isolate = Self::get_isolate(info);
        let provider = Self::get_provider(info);
        if index < <U as Count<Provider>>::count(isolate, provider) {
            let descriptor = PropertyDescriptor::new();
            descriptor.set_configurable(false);
            descriptor.set_enumerable(true);
            descriptor.set_writable(false);
            descriptor.set_value(cast::<JSAny, Object, _, _>(<U as Get<Provider>>::get(isolate, provider, index)));
            Ptr::to(&mut info.get_return_value()).set_local(Utils::to_local_js_object(descriptor.to_object(isolate)));
            return Intercepted::Yes;
        }
        Intercepted::No
    }

    #[inline]
    pub unsafe fn indexed_query<U: Copy>(index: u32, info: Ptr<PropertyCallbackInfo<Integer>>) -> Intercepted
    where
        U: Count<Provider>,
    {
        if index < <U as Count<Provider>>::count(Self::get_isolate(info), Self::get_provider(info)) {
            Ptr::to(&mut info.get_return_value())
                .set_local(Integer::make(info.get_isolate(), DONT_DELETE as i32 | READ_ONLY as i32));
            return Intercepted::Yes;
        }
        Intercepted::No
    }

    #[inline]
    pub unsafe fn indexed_enumerator(info: Ptr<PropertyCallbackInfo<Array>>)
    where
        T: Count<Provider>,
    {
        let isolate = Self::get_isolate(info);
        let count = <T as Count<Provider>>::count(isolate, Self::get_provider(info));
        let indices = isolate.factory().new_fixed_array(count, AllocationType::Young, AllocationHint::new());
        for index in 0..count {
            indices.set(index, Smi::from_int(index as i32));
        }
        Ptr::to(&mut info.get_return_value()).set_local(Utils::to_local::<JSArray, _, Array>(
            isolate.factory().new_js_array_with_elements(
                DirectHandle::from_handle_fixed_array(indices),
                ElementsKind::PACKED_SMI_ELEMENTS,
                AllocationType::Young,
            ),
        ));
    }
}

rt::forward!(IndexedDebugProxy<FunctionsProxy, { DebugProxyId::FunctionsProxy as u32 }, WasmInstanceObject> as Create: create(isolate: Ptr<Isolate>, provider: DirectHandle<WasmInstanceObject>, make_map_non_extensible: bool) -> DirectHandle<JSObject> = Self::create);
rt::forward!(IndexedDebugProxy<GlobalsProxy, { DebugProxyId::GlobalsProxy as u32 }, WasmInstanceObject> as Create: create(isolate: Ptr<Isolate>, provider: DirectHandle<WasmInstanceObject>, make_map_non_extensible: bool) -> DirectHandle<JSObject> = Self::create);
rt::forward!(IndexedDebugProxy<MemoriesProxy, { DebugProxyId::MemoriesProxy as u32 }, WasmInstanceObject> as Create: create(isolate: Ptr<Isolate>, provider: DirectHandle<WasmInstanceObject>, make_map_non_extensible: bool) -> DirectHandle<JSObject> = Self::create);
rt::forward!(IndexedDebugProxy<TablesProxy, { DebugProxyId::TablesProxy as u32 }, WasmInstanceObject> as Create: create(isolate: Ptr<Isolate>, provider: DirectHandle<WasmInstanceObject>, make_map_non_extensible: bool) -> DirectHandle<JSObject> = Self::create);
rt::forward!(IndexedDebugProxy<CustomMapProxy, { DebugProxyId::CustomMapProxy as u32 }, WasmCustomMap> as CreateWasmCustomMap<WasmCustomMap>: create(isolate: Ptr<Isolate>, provider: DirectHandle<WasmCustomMap>, make_map_non_extensible: bool) -> DirectHandle<JSObject> = Self::create);
rt::forward!(IndexedDebugProxy<StructProxy, { DebugProxyId::StructProxy as u32 }, WasmStruct> as CreateWasmCustomMap<WasmStruct>: create(isolate: Ptr<Isolate>, provider: DirectHandle<WasmStruct>, make_map_non_extensible: bool) -> DirectHandle<JSObject> = Self::create);

pub trait Count<T>: Sized {
    unsafe fn count(isolate: Ptr<Isolate>, obj: DirectHandle<T>) -> u32;
}

pub trait Get<T>: Sized {
    unsafe fn get(isolate: Ptr<Isolate>, obj: DirectHandle<T>, index: u32) -> DirectHandle<Object, Handle<Object>>;
}

/// Extends |IndexedDebugProxy| with named access, where the names are computed
/// on-demand, and all names are assumed to start with a dollar char ($). This
/// is important in order to scale to Wasm modules with hundreds of thousands
/// of functions in them.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamedDebugProxy<T, const ID: u32, Provider = WasmInstanceObject> {
    pub _empty: u8,
    pub _of: PhantomData<(T, Provider)>,
}

impl NamedDebugProxy<FunctionsProxy, { DebugProxyId::FunctionsProxy as u32 }> {
    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn create_template(isolate: Ptr<v8_isolate::Isolate>) -> Local<FunctionTemplate> {
        let templ = IndexedDebugProxy::<FunctionsProxy, { DebugProxyId::FunctionsProxy as u32 }, WasmInstanceObject>::create_template(isolate);
        templ.instance_template().set_handler(Ptr::to(
            &mut NamedPropertyHandlerConfiguration::with_definer_and_descriptor(
                Some(Self::named_getter_plain),
                None,
                Some(Self::named_query_plain),
                None,
                Some(Self::named_enumerator_plain),
                None,
                Some(Self::named_descriptor_plain),
                Local::new(),
                property_handler_flags::HAS_NO_SIDE_EFFECT,
            ),
        ));
        templ
    }

    pub unsafe fn create_template_plain(p0: *mut v8_isolate::Isolate) -> Local<FunctionTemplate> {
        Self::create_template(Ptr::new(p0))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn indexed_enumerator_plain(p0: *const PropertyCallbackInfo<Array>) {
        Self::indexed_enumerator(Ptr::new(p0))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn named_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::named_getter::<FunctionsProxy>(rt::same_bytes(p0), Ptr::new(p1)) as u32
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn named_query_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::named_query::<FunctionsProxy>(rt::same_bytes(p0), Ptr::new(p1)) as u32
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn named_descriptor_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::named_descriptor::<FunctionsProxy>(rt::same_bytes(p0), Ptr::new(p1)) as u32
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn named_enumerator_plain(p0: *const PropertyCallbackInfo<Array>) {
        Self::named_enumerator::<FunctionsProxy>(Ptr::new(p0))
    }
}

impl NamedDebugProxy<GlobalsProxy, { DebugProxyId::GlobalsProxy as u32 }> {
    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn create_template(isolate: Ptr<v8_isolate::Isolate>) -> Local<FunctionTemplate> {
        let templ = IndexedDebugProxy::<GlobalsProxy, { DebugProxyId::GlobalsProxy as u32 }, WasmInstanceObject>::create_template(isolate);
        templ.instance_template().set_handler(Ptr::to(
            &mut NamedPropertyHandlerConfiguration::with_definer_and_descriptor(
                Some(Self::named_getter_plain),
                None,
                Some(Self::named_query_plain),
                None,
                Some(Self::named_enumerator_plain),
                None,
                Some(Self::named_descriptor_plain),
                Local::new(),
                property_handler_flags::HAS_NO_SIDE_EFFECT,
            ),
        ));
        templ
    }

    pub unsafe fn create_template_plain(p0: *mut v8_isolate::Isolate) -> Local<FunctionTemplate> {
        Self::create_template(Ptr::new(p0))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn indexed_enumerator_plain(p0: *const PropertyCallbackInfo<Array>) {
        Self::indexed_enumerator(Ptr::new(p0))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn named_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::named_getter::<GlobalsProxy>(rt::same_bytes(p0), Ptr::new(p1)) as u32
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn named_query_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::named_query::<GlobalsProxy>(rt::same_bytes(p0), Ptr::new(p1)) as u32
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn named_descriptor_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::named_descriptor::<GlobalsProxy>(rt::same_bytes(p0), Ptr::new(p1)) as u32
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn named_enumerator_plain(p0: *const PropertyCallbackInfo<Array>) {
        Self::named_enumerator::<GlobalsProxy>(Ptr::new(p0))
    }
}

impl NamedDebugProxy<LocalsProxy, { DebugProxyId::LocalsProxy as u32 }, FixedArray> {
    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn create_template(isolate: Ptr<v8_isolate::Isolate>) -> Local<FunctionTemplate> {
        let templ = IndexedDebugProxy::<LocalsProxy, { DebugProxyId::LocalsProxy as u32 }, FixedArray>::create_template(
            isolate,
        );
        templ.instance_template().set_handler(Ptr::to(
            &mut NamedPropertyHandlerConfiguration::with_definer_and_descriptor(
                Some(Self::named_getter_plain),
                None,
                Some(Self::named_query_plain),
                None,
                Some(Self::named_enumerator_plain),
                None,
                Some(Self::named_descriptor_plain),
                Local::new(),
                property_handler_flags::HAS_NO_SIDE_EFFECT,
            ),
        ));
        templ
    }

    pub unsafe fn create_template_plain(p0: *mut v8_isolate::Isolate) -> Local<FunctionTemplate> {
        Self::create_template(Ptr::new(p0))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn indexed_enumerator_plain(p0: *const PropertyCallbackInfo<Array>) {
        Self::indexed_enumerator(Ptr::new(p0))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn named_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::named_getter::<LocalsProxy>(rt::same_bytes(p0), Ptr::new(p1)) as u32
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn named_query_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::named_query::<LocalsProxy>(rt::same_bytes(p0), Ptr::new(p1)) as u32
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn named_descriptor_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::named_descriptor::<LocalsProxy>(rt::same_bytes(p0), Ptr::new(p1)) as u32
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn named_enumerator_plain(p0: *const PropertyCallbackInfo<Array>) {
        Self::named_enumerator::<LocalsProxy>(Ptr::new(p0))
    }
}

impl NamedDebugProxy<MemoriesProxy, { DebugProxyId::MemoriesProxy as u32 }> {
    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn create_template(isolate: Ptr<v8_isolate::Isolate>) -> Local<FunctionTemplate> {
        let templ = IndexedDebugProxy::<MemoriesProxy, { DebugProxyId::MemoriesProxy as u32 }, WasmInstanceObject>::create_template(isolate);
        templ.instance_template().set_handler(Ptr::to(
            &mut NamedPropertyHandlerConfiguration::with_definer_and_descriptor(
                Some(Self::named_getter_plain),
                None,
                Some(Self::named_query_plain),
                None,
                Some(Self::named_enumerator_plain),
                None,
                Some(Self::named_descriptor_plain),
                Local::new(),
                property_handler_flags::HAS_NO_SIDE_EFFECT,
            ),
        ));
        templ
    }

    pub unsafe fn create_template_plain(p0: *mut v8_isolate::Isolate) -> Local<FunctionTemplate> {
        Self::create_template(Ptr::new(p0))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn indexed_enumerator_plain(p0: *const PropertyCallbackInfo<Array>) {
        Self::indexed_enumerator(Ptr::new(p0))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn named_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::named_getter::<MemoriesProxy>(rt::same_bytes(p0), Ptr::new(p1)) as u32
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn named_query_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::named_query::<MemoriesProxy>(rt::same_bytes(p0), Ptr::new(p1)) as u32
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn named_descriptor_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::named_descriptor::<MemoriesProxy>(rt::same_bytes(p0), Ptr::new(p1)) as u32
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn named_enumerator_plain(p0: *const PropertyCallbackInfo<Array>) {
        Self::named_enumerator::<MemoriesProxy>(Ptr::new(p0))
    }
}

impl NamedDebugProxy<TablesProxy, { DebugProxyId::TablesProxy as u32 }> {
    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn create_template(isolate: Ptr<v8_isolate::Isolate>) -> Local<FunctionTemplate> {
        let templ =
            IndexedDebugProxy::<TablesProxy, { DebugProxyId::TablesProxy as u32 }, WasmInstanceObject>::create_template(
                isolate,
            );
        templ.instance_template().set_handler(Ptr::to(
            &mut NamedPropertyHandlerConfiguration::with_definer_and_descriptor(
                Some(Self::named_getter_plain),
                None,
                Some(Self::named_query_plain),
                None,
                Some(Self::named_enumerator_plain),
                None,
                Some(Self::named_descriptor_plain),
                Local::new(),
                property_handler_flags::HAS_NO_SIDE_EFFECT,
            ),
        ));
        templ
    }

    pub unsafe fn create_template_plain(p0: *mut v8_isolate::Isolate) -> Local<FunctionTemplate> {
        Self::create_template(Ptr::new(p0))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn indexed_enumerator_plain(p0: *const PropertyCallbackInfo<Array>) {
        Self::indexed_enumerator(Ptr::new(p0))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn named_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::named_getter::<TablesProxy>(rt::same_bytes(p0), Ptr::new(p1)) as u32
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn named_query_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::named_query::<TablesProxy>(rt::same_bytes(p0), Ptr::new(p1)) as u32
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn named_descriptor_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::named_descriptor::<TablesProxy>(rt::same_bytes(p0), Ptr::new(p1)) as u32
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn named_enumerator_plain(p0: *const PropertyCallbackInfo<Array>) {
        Self::named_enumerator::<TablesProxy>(Ptr::new(p0))
    }
}

impl NamedDebugProxy<CustomMapProxy, { DebugProxyId::CustomMapProxy as u32 }, WasmCustomMap> {
    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn create_template(isolate: Ptr<v8_isolate::Isolate>) -> Local<FunctionTemplate> {
        let templ = IndexedDebugProxy::<CustomMapProxy, { DebugProxyId::CustomMapProxy as u32 }, WasmCustomMap>::create_template(isolate);
        templ.instance_template().set_handler(Ptr::to(
            &mut NamedPropertyHandlerConfiguration::with_definer_and_descriptor(
                Some(Self::named_getter_plain),
                None,
                Some(Self::named_query_plain),
                None,
                Some(Self::named_enumerator_plain),
                None,
                Some(Self::named_descriptor_plain),
                Local::new(),
                property_handler_flags::HAS_NO_SIDE_EFFECT,
            ),
        ));
        templ
    }

    pub unsafe fn create_template_plain(p0: *mut v8_isolate::Isolate) -> Local<FunctionTemplate> {
        Self::create_template(Ptr::new(p0))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn indexed_enumerator_plain(p0: *const PropertyCallbackInfo<Array>) {
        Self::indexed_enumerator(Ptr::new(p0))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn named_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::named_getter::<StructProxyImpl<CustomMapProxy, { DebugProxyId::CustomMapProxy as u32 }, WasmCustomMap>>(
            rt::same_bytes(p0),
            Ptr::new(p1),
        ) as u32
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn named_query_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::named_query::<StructProxyImpl<CustomMapProxy, { DebugProxyId::CustomMapProxy as u32 }, WasmCustomMap>>(
            rt::same_bytes(p0),
            Ptr::new(p1),
        ) as u32
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn named_descriptor_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::named_descriptor::<StructProxyImpl<CustomMapProxy, { DebugProxyId::CustomMapProxy as u32 }, WasmCustomMap>>(
            rt::same_bytes(p0),
            Ptr::new(p1),
        ) as u32
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn named_enumerator_plain(p0: *const PropertyCallbackInfo<Array>) {
        Self::named_enumerator::<StructProxyImpl<CustomMapProxy, { DebugProxyId::CustomMapProxy as u32 }, WasmCustomMap>>(
            Ptr::new(p0),
        )
    }
}

impl NamedDebugProxy<StructProxy, { DebugProxyId::StructProxy as u32 }, WasmStruct> {
    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn create_template(isolate: Ptr<v8_isolate::Isolate>) -> Local<FunctionTemplate> {
        let templ = IndexedDebugProxy::<StructProxy, { DebugProxyId::StructProxy as u32 }, WasmStruct>::create_template(
            isolate,
        );
        templ.instance_template().set_handler(Ptr::to(
            &mut NamedPropertyHandlerConfiguration::with_definer_and_descriptor(
                Some(Self::named_getter_plain),
                None,
                Some(Self::named_query_plain),
                None,
                Some(Self::named_enumerator_plain),
                None,
                Some(Self::named_descriptor_plain),
                Local::new(),
                property_handler_flags::HAS_NO_SIDE_EFFECT,
            ),
        ));
        templ
    }

    pub unsafe fn create_template_plain(p0: *mut v8_isolate::Isolate) -> Local<FunctionTemplate> {
        Self::create_template(Ptr::new(p0))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn indexed_enumerator_plain(p0: *const PropertyCallbackInfo<Array>) {
        Self::indexed_enumerator(Ptr::new(p0))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn named_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::named_getter::<StructProxyImpl<StructProxy, { DebugProxyId::StructProxy as u32 }, WasmStruct>>(
            rt::same_bytes(p0),
            Ptr::new(p1),
        ) as u32
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn named_query_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::named_query::<StructProxyImpl<StructProxy, { DebugProxyId::StructProxy as u32 }, WasmStruct>>(
            rt::same_bytes(p0),
            Ptr::new(p1),
        ) as u32
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn named_descriptor_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::named_descriptor::<StructProxyImpl<StructProxy, { DebugProxyId::StructProxy as u32 }, WasmStruct>>(
            rt::same_bytes(p0),
            Ptr::new(p1),
        ) as u32
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn named_enumerator_plain(p0: *const PropertyCallbackInfo<Array>) {
        Self::named_enumerator::<StructProxyImpl<StructProxy, { DebugProxyId::StructProxy as u32 }, WasmStruct>>(
            Ptr::new(p0),
        )
    }
}

impl<T: Copy, const ID: u32, Provider: Copy> NamedDebugProxy<T, ID, Provider> {
    #[inline]
    pub unsafe fn indexed_enumerator(info: Ptr<PropertyCallbackInfo<Array>>) {
        Ptr::to(&mut info.get_return_value()).set_local(Array::make(info.get_isolate(), 0));
    }

    #[inline]
    pub unsafe fn get_name_table<U: Copy>(
        holder: DirectHandle<JSObject>,
        isolate: Ptr<Isolate>,
    ) -> DirectHandle<NameDictionary>
    where
        U: Count<Provider> + GetName<Provider>,
    {
        let symbol = <DirectHandle<Symbol>>::from_handle(isolate.factory().wasm_debug_proxy_names_symbol());
        let table_or_undefined = DirectHandle::<Object, Handle<Object>>::from_handle(
            JSReceiver::get_property(
                isolate,
                DirectHandle::from_direct_handle_js_object(holder),
                DirectHandle::from_direct_handle_symbol(symbol),
            )
            .to_handle_checked_2(),
        );
        if !is_undefined_object(table_or_undefined.deref_object()) {
            return cast::<NameDictionary, Object, _, _>(table_or_undefined);
        }
        let provider = IndexedDebugProxy::<T, ID, Provider>::get_provider_js_object(holder, isolate);
        let count = <U as Count<Provider>>::count(isolate, provider);
        let mut table = NameDictionary::make::<_, 0>(
            isolate,
            count as i32,
            AllocationType::Young,
            MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
        );
        for index in 0..count {
            let _scope = rt::scoped(HandleScope::new(isolate));
            let key = <U as GetName<Provider>>::get_name(isolate, provider, index);
            if table.find_entry::<Isolate, DirectHandle<Name>, { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionaryShape::MATCH_NEEDS_HOLE_CHECK }, BaseNameDictionaryShape, BaseNameDictionaryShape>(isolate, <DirectHandle<Name>>::from_direct_handle(key)).is_found() {
                continue;
            }
            let value = DirectHandle::<Smi, Handle<Smi>>::with_object_smi(Smi::from_int(index as i32), isolate);
            table = BaseNameDictionary::<NameDictionary, NameDictionaryShape>::add_handle::<
                { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                BaseShape<DirectHandle<Name>>,
                BaseDictionaryShape<DirectHandle<Name>>,
                NameDictionaryShape,
                { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                { NameDictionary::ENTRY_DETAILS_INDEX },
                { MAX_CAPACITY },
            >(
                isolate,
                table,
                DirectHandle::from_direct_handle(key),
                DirectHandle::from_direct_handle_smi(value),
                PropertyDetails::empty(PropertyCellType::NO_CELL),
                Ptr::null(),
            )
            .to_handle_checked();
        }
        Object::set_property_isolate(
            isolate,
            DirectHandle::from_direct_handle_js_object(holder),
            DirectHandle::from_direct_handle_symbol(symbol),
            DirectHandle::from_handle_name_dictionary(table),
            StoreOrigin::MaybeKeyed,
            nothing::<ShouldThrow>(),
        )
        .check();
        DirectHandle::from_handle(table)
    }

    #[inline]
    pub unsafe fn find_name<V: Copy, U: Copy>(
        name: Local<v8_primitive::Name>,
        info: Ptr<PropertyCallbackInfo<V>>,
    ) -> optional_2<u32>
    where
        PropertyCallbackInfo<V>: GetIsolate + Holder,
        U: Count<Provider> + GetName<Provider>,
    {
        if !name.is_string() {
            return optional_2::new();
        }
        let name_str = Utils::open_handle_ptr(name.as_string().deref());
        if name_str.length() == 0 || name_str.get(0) != b'$' as u16 {
            return optional_2::new();
        }
        let isolate = IndexedDebugProxy::<T, ID, Provider>::get_isolate(info);
        let table = Self::get_name_table::<U>(IndexedDebugProxy::<T, ID, Provider>::get_holder(info), isolate);
        let entry = table.find_entry::<Isolate, DirectHandle<Name>, { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionaryShape::MATCH_NEEDS_HOLE_CHECK }, BaseNameDictionaryShape, BaseNameDictionaryShape>(isolate, <DirectHandle<Name>>::from_handle_string(name_str));
        if entry.is_found() {
            return optional_2::<u32>::from_value_i32(Smi::to_int(table.value_at(entry)));
        }
        optional_2::new()
    }

    #[inline]
    pub unsafe fn named_getter<U: Copy>(
        name: Local<v8_primitive::Name>,
        info: Ptr<PropertyCallbackInfo<Value>>,
    ) -> Intercepted
    where
        U: Count<Provider> + GetName<Provider> + Get<Provider>,
    {
        let index = Self::find_name::<Value, U>(name, info);
        if index.to_bool() {
            return IndexedDebugProxy::<T, ID, Provider>::indexed_getter::<U>(*index.deref_mut(), info);
        }
        Intercepted::No
    }

    #[inline]
    pub unsafe fn named_query<U: Copy>(
        name: Local<v8_primitive::Name>,
        info: Ptr<PropertyCallbackInfo<Integer>>,
    ) -> Intercepted
    where
        U: Count<Provider> + GetName<Provider>,
    {
        let index = Self::find_name::<Integer, U>(name, info);
        if index.to_bool() {
            return IndexedDebugProxy::<T, ID, Provider>::indexed_query::<U>(*index.deref_mut(), info);
        }
        Intercepted::No
    }

    #[inline]
    pub unsafe fn named_descriptor<U: Copy>(
        name: Local<v8_primitive::Name>,
        info: Ptr<PropertyCallbackInfo<Value>>,
    ) -> Intercepted
    where
        U: Count<Provider> + GetName<Provider> + Get<Provider>,
    {
        let index = Self::find_name::<Value, U>(name, info);
        if index.to_bool() {
            return IndexedDebugProxy::<T, ID, Provider>::indexed_descriptor::<U>(*index.deref_mut(), info);
        }
        Intercepted::No
    }

    #[inline]
    pub unsafe fn named_enumerator<U: Copy>(info: Ptr<PropertyCallbackInfo<Array>>)
    where
        U: Count<Provider> + GetName<Provider>,
    {
        let isolate = IndexedDebugProxy::<T, ID, Provider>::get_isolate(info);
        let table = Self::get_name_table::<U>(IndexedDebugProxy::<T, ID, Provider>::get_holder(info), isolate);
        let names = BaseNameDictionary::<NameDictionary, NameDictionaryShape>::iteration_indices::<
            { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
            BaseShape<DirectHandle<Name>>,
        >(isolate, table);
        let names_len = *Ptr::to(&mut names.ulength()).value_move();
        for i in 0..names_len {
            let entry = InternalIndex::new(Smi::to_int(names.get(i)) as usize);
            names.set_value(i, TaggedObject::from_tagged_impl(table.name_at(entry).base.base), DEFAULT_MODE);
        }
        Ptr::to(&mut info.get_return_value()).set_local(Utils::to_local::<JSArray, _, Array>(
            isolate.factory().new_js_array_with_elements(
                DirectHandle::from_direct_handle_fixed_array(names),
                ElementsKind::PACKED_ELEMENTS,
                AllocationType::Young,
            ),
        ));
    }
}

pub trait GetName<T>: Sized {
    unsafe fn get_name(isolate: Ptr<Isolate>, obj: DirectHandle<T>, index: u32) -> DirectHandle<String>;
}

/// This class implements the "functions" proxy.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionsProxy {
    pub _empty: u8,
}

pub static CLASS_NAME: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"Functions".as_ptr()));

impl FunctionsProxy {
    #[inline]
    pub unsafe fn count(isolate: Ptr<Isolate>, instance: DirectHandle<WasmInstanceObject>) -> u32 {
        instance.trusted_data(IsolateForSandbox::from_isolate(isolate)).module().functions.size() as u32
    }

    #[inline]
    pub unsafe fn get(
        isolate: Ptr<Isolate>,
        instance: DirectHandle<WasmInstanceObject>,
        index: u32,
    ) -> DirectHandle<Object, Handle<Object>> {
        let trusted_data = <DirectHandle<WasmTrustedInstanceData>>::with_object(
            instance.trusted_data(IsolateForSandbox::from_isolate(isolate)),
            isolate,
        );
        let func_ref = WasmTrustedInstanceData::get_or_create_func_ref(
            isolate,
            trusted_data,
            index as i32,
            PrecreateExternal::PrecreateExternal,
        );
        let internal_function = <DirectHandle<WasmInternalFunction>>::with_object(
            func_ref.internal(IsolateForSandbox::from_isolate(isolate)),
            isolate,
        );
        DirectHandle::from_direct_handle_js_function(WasmInternalFunction::get_or_create_external(internal_function))
    }

    #[inline]
    pub unsafe fn get_name(
        isolate: Ptr<Isolate>,
        instance: DirectHandle<WasmInstanceObject>,
        index: u32,
    ) -> DirectHandle<String> {
        let instance_data = <DirectHandle<WasmTrustedInstanceData>>::with_object(
            instance.trusted_data(IsolateForSandbox::from_isolate(isolate)),
            isolate,
        );
        get_wasm_function_debug_name(isolate, instance_data, index)
    }
}

rt::forward!(FunctionsProxy as Count<WasmInstanceObject>: count(isolate: Ptr<Isolate>, instance: DirectHandle<WasmInstanceObject>) -> u32 = Self::count);
rt::forward!(FunctionsProxy as Get<WasmInstanceObject>: get(isolate: Ptr<Isolate>, instance: DirectHandle<WasmInstanceObject>, index: u32) -> DirectHandle<Object, Handle<Object>> = Self::get);
rt::forward!(FunctionsProxy as GetName<WasmInstanceObject>: get_name(isolate: Ptr<Isolate>, instance: DirectHandle<WasmInstanceObject>, index: u32) -> DirectHandle<String> = Self::get_name);

/// This class implements the "globals" proxy.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalsProxy {
    pub _empty: u8,
}

pub static GLOBALS_PROXY_CLASS_NAME: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"Globals".as_ptr()));

impl GlobalsProxy {
    #[inline]
    pub unsafe fn count(isolate: Ptr<Isolate>, instance: DirectHandle<WasmInstanceObject>) -> u32 {
        instance.trusted_data(IsolateForSandbox::from_isolate(isolate)).module().globals.size() as u32
    }

    #[inline]
    pub unsafe fn get(
        isolate: Ptr<Isolate>,
        instance: DirectHandle<WasmInstanceObject>,
        index: u32,
    ) -> DirectHandle<Object, Handle<Object>> {
        let trusted_instance_data = instance.trusted_data(IsolateForSandbox::from_isolate(isolate));
        DirectHandle::<Object, Handle<Object>>::from_direct_handle_wasm_value_object(WasmValueObject::make(
            isolate,
            Ptr::to(
                &mut trusted_instance_data
                    .get_global_value(isolate, trusted_instance_data.module().globals.index(index as usize)),
            ),
        ))
    }

    #[inline]
    pub unsafe fn get_name(
        isolate: Ptr<Isolate>,
        instance: DirectHandle<WasmInstanceObject>,
        index: u32,
    ) -> DirectHandle<String> {
        rt::scoped!(CppGCManagedPtr<NativeModule>, native_module = instance.module_object().native_module());
        let names = native_module.arrow_mut().get_names_provider();
        rt::object!(sb = StringBuilder::construct());
        names.print_global_name(sb, index, IndexAsComment::DontPrintIndex);
        to_internal_string(sb, isolate)
    }
}

rt::forward!(GlobalsProxy as Count<WasmInstanceObject>: count(isolate: Ptr<Isolate>, instance: DirectHandle<WasmInstanceObject>) -> u32 = Self::count);
rt::forward!(GlobalsProxy as Get<WasmInstanceObject>: get(isolate: Ptr<Isolate>, instance: DirectHandle<WasmInstanceObject>, index: u32) -> DirectHandle<Object, Handle<Object>> = Self::get);
rt::forward!(GlobalsProxy as GetName<WasmInstanceObject>: get_name(isolate: Ptr<Isolate>, instance: DirectHandle<WasmInstanceObject>, index: u32) -> DirectHandle<String> = Self::get_name);

/// This class implements the "memories" proxy.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoriesProxy {
    pub _empty: u8,
}

pub static MEMORIES_PROXY_CLASS_NAME: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"Memories".as_ptr()));

impl MemoriesProxy {
    #[inline]
    pub unsafe fn count(isolate: Ptr<Isolate>, instance: DirectHandle<WasmInstanceObject>) -> u32 {
        *Ptr::to(&mut instance.trusted_data(IsolateForSandbox::from_isolate(isolate)).memory_objects().ulength())
            .value_move()
    }

    #[inline]
    pub unsafe fn get(
        isolate: Ptr<Isolate>,
        instance: DirectHandle<WasmInstanceObject>,
        index: u32,
    ) -> DirectHandle<Object, Handle<Object>> {
        DirectHandle::from_direct_handle_wasm_memory_object(direct_handle_tagged(
            instance.trusted_data(IsolateForSandbox::from_isolate(isolate)).memory_object(index as i32),
            isolate,
        ))
    }

    #[inline]
    pub unsafe fn get_name(
        isolate: Ptr<Isolate>,
        instance: DirectHandle<WasmInstanceObject>,
        index: u32,
    ) -> DirectHandle<String> {
        rt::scoped!(CppGCManagedPtr<NativeModule>, native_module = instance.module_object().native_module());
        let names = native_module.arrow_mut().get_names_provider();
        rt::object!(sb = StringBuilder::construct());
        names.print_memory_name(sb, index, IndexAsComment::DontPrintIndex);
        to_internal_string(sb, isolate)
    }
}

rt::forward!(MemoriesProxy as Count<WasmInstanceObject>: count(isolate: Ptr<Isolate>, instance: DirectHandle<WasmInstanceObject>) -> u32 = Self::count);
rt::forward!(MemoriesProxy as Get<WasmInstanceObject>: get(isolate: Ptr<Isolate>, instance: DirectHandle<WasmInstanceObject>, index: u32) -> DirectHandle<Object, Handle<Object>> = Self::get);
rt::forward!(MemoriesProxy as GetName<WasmInstanceObject>: get_name(isolate: Ptr<Isolate>, instance: DirectHandle<WasmInstanceObject>, index: u32) -> DirectHandle<String> = Self::get_name);

/// This class implements the "tables" proxy.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TablesProxy {
    pub _empty: u8,
}

pub static TABLES_PROXY_CLASS_NAME: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"Tables".as_ptr()));

impl TablesProxy {
    #[inline]
    pub unsafe fn count(isolate: Ptr<Isolate>, instance: DirectHandle<WasmInstanceObject>) -> u32 {
        *Ptr::to(&mut instance.trusted_data(IsolateForSandbox::from_isolate(isolate)).tables().ulength()).value_move()
    }

    #[inline]
    pub unsafe fn get(
        isolate: Ptr<Isolate>,
        instance: DirectHandle<WasmInstanceObject>,
        index: u32,
    ) -> DirectHandle<Object, Handle<Object>> {
        direct_handle_tagged(
            instance.trusted_data(IsolateForSandbox::from_isolate(isolate)).tables().get(index),
            isolate,
        )
    }

    #[inline]
    pub unsafe fn get_name(
        isolate: Ptr<Isolate>,
        instance: DirectHandle<WasmInstanceObject>,
        index: u32,
    ) -> DirectHandle<String> {
        rt::scoped!(CppGCManagedPtr<NativeModule>, native_module = instance.module_object().native_module());
        let names = native_module.arrow_mut().get_names_provider();
        rt::object!(sb = StringBuilder::construct());
        names.print_table_name(sb, index, IndexAsComment::DontPrintIndex);
        to_internal_string(sb, isolate)
    }
}

rt::forward!(TablesProxy as Count<WasmInstanceObject>: count(isolate: Ptr<Isolate>, instance: DirectHandle<WasmInstanceObject>) -> u32 = Self::count);
rt::forward!(TablesProxy as Get<WasmInstanceObject>: get(isolate: Ptr<Isolate>, instance: DirectHandle<WasmInstanceObject>, index: u32) -> DirectHandle<Object, Handle<Object>> = Self::get);
rt::forward!(TablesProxy as GetName<WasmInstanceObject>: get_name(isolate: Ptr<Isolate>, instance: DirectHandle<WasmInstanceObject>, index: u32) -> DirectHandle<String> = Self::get_name);

/// This class implements the "locals" proxy.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalsProxy {
    pub _empty: u8,
}

pub static LOCALS_PROXY_CLASS_NAME: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"Locals".as_ptr()));

impl LocalsProxy {
    #[inline]
    pub unsafe fn create(frame: Ptr<WasmFrame>) -> DirectHandle<JSObject> {
        let isolate = frame.isolate();
        let debug_info = frame.native_module().get_debug_info();
        // TODO(bmeurer): Check if pc is inspectable.
        let count = debug_info.get_num_locals(frame.pc(), isolate);
        let function = *debug_info.get_function_at_address(frame.pc(), isolate);
        let values = isolate.factory().new_fixed_array(
            count.wrapping_add(2) as u32,
            AllocationType::Young,
            AllocationHint::new(),
        );
        for i in 0..count {
            let value = WasmValueObject::make(
                isolate,
                Ptr::to(&mut debug_info.get_local_value(i, frame.pc(), frame.fp(), get_debug_break_fp(frame), isolate)),
            );
            values.set_value(i as u32, TaggedObject::from_tagged_impl(value.deref().base.base), DEFAULT_MODE);
        }
        values.set_value(
            count as u32,
            TaggedObject::from_tagged_impl(frame.dyn_wasm_instance().module_object().base.base),
            DEFAULT_MODE,
        );
        values.set(count.wrapping_add(1) as u32, Smi::from_int(function.func_index as i32));
        IndexedDebugProxy::<Self, { DebugProxyId::LocalsProxy as u32 }, FixedArray>::create(
            isolate,
            DirectHandle::from_handle(values),
            true,
        )
    }

    #[inline]
    pub unsafe fn count(isolate: Ptr<Isolate>, values: DirectHandle<FixedArray>) -> u32 {
        let len = *Ptr::to(&mut values.ulength()).value_move();
        rt::dcheck!(len >= 2);
        len.wrapping_sub(2)
    }

    #[inline]
    pub unsafe fn get(
        isolate: Ptr<Isolate>,
        values: DirectHandle<FixedArray>,
        index: u32,
    ) -> DirectHandle<Object, Handle<Object>> {
        direct_handle_tagged(values.get(index), isolate)
    }

    #[inline]
    pub unsafe fn get_name(
        isolate: Ptr<Isolate>,
        values: DirectHandle<FixedArray>,
        index: u32,
    ) -> DirectHandle<String> {
        let count = Self::count(isolate, values);
        rt::scoped!(
            CppGCManagedPtr<NativeModule>,
            native_module =
                cast::<WasmModuleObject, Object, _, Tagged<WasmModuleObject>>(values.get(count)).native_module()
        );
        let function_index = Smi::to_int(TaggedObject::from_tagged_impl(
            cast::<Smi, Object, _, TaggedSmi>(values.get(count.wrapping_add(1))).base,
        ));
        let names = native_module.arrow_mut().get_names_provider();
        rt::object!(sb = StringBuilder::construct());
        names.print_local_name(sb, function_index as u32, index, IndexAsComment::DontPrintIndex);
        to_internal_string(sb, isolate)
    }
}

rt::forward!(LocalsProxy as Count<FixedArray>: count(isolate: Ptr<Isolate>, values: DirectHandle<FixedArray>) -> u32 = Self::count);
rt::forward!(LocalsProxy as Get<FixedArray>: get(isolate: Ptr<Isolate>, values: DirectHandle<FixedArray>, index: u32) -> DirectHandle<Object, Handle<Object>> = Self::get);
rt::forward!(LocalsProxy as GetName<FixedArray>: get_name(isolate: Ptr<Isolate>, values: DirectHandle<FixedArray>, index: u32) -> DirectHandle<String> = Self::get_name);

/// This class implements the "stack" proxy (which offers only indexed access).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackProxy {
    pub _empty: u8,
}

pub static STACK_PROXY_CLASS_NAME: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"Stack".as_ptr()));

impl StackProxy {
    #[inline]
    pub unsafe fn create(frame: Ptr<WasmFrame>) -> DirectHandle<JSObject> {
        let isolate = frame.isolate();
        let debug_info = frame.dyn_trusted_instance_data().native_module().get_debug_info();
        let count = debug_info.get_stack_depth(frame.pc(), isolate);
        let values = isolate.factory().new_fixed_array(count as u32, AllocationType::Young, AllocationHint::new());
        for i in 0..count {
            let value = WasmValueObject::make(
                isolate,
                Ptr::to(&mut debug_info.get_stack_value(i, frame.pc(), frame.fp(), get_debug_break_fp(frame), isolate)),
            );
            values.set_value(i as u32, TaggedObject::from_tagged_impl(value.deref().base.base), DEFAULT_MODE);
        }
        IndexedDebugProxy::<Self, { DebugProxyId::StackProxy as u32 }, FixedArray>::create(
            isolate,
            DirectHandle::from_handle(values),
            true,
        )
    }

    #[inline]
    pub unsafe fn count(isolate: Ptr<Isolate>, values: DirectHandle<FixedArray>) -> u32 {
        *Ptr::to(&mut values.ulength()).value_move()
    }

    #[inline]
    pub unsafe fn get(
        isolate: Ptr<Isolate>,
        values: DirectHandle<FixedArray>,
        index: u32,
    ) -> DirectHandle<Object, Handle<Object>> {
        direct_handle_tagged(values.get(index), isolate)
    }
}

rt::forward!(StackProxy as Count<FixedArray>: count(isolate: Ptr<Isolate>, values: DirectHandle<FixedArray>) -> u32 = Self::count);
rt::forward!(StackProxy as Get<FixedArray>: get(isolate: Ptr<Isolate>, values: DirectHandle<FixedArray>, index: u32) -> DirectHandle<Object, Handle<Object>> = Self::get);

/// Creates FixedArray with size |NUM_INSTANCE_PROXIES| as cache on-demand
/// on the |instance|, stored under the |wasm_debug_proxy_cache_symbol|.
/// This is used to cache the various instance debug proxies (functions,
/// globals, tables, and memories) on the WasmInstanceObject.
pub unsafe fn get_or_create_instance_proxy_cache(
    isolate: Ptr<Isolate>,
    instance: DirectHandle<WasmInstanceObject>,
) -> DirectHandle<FixedArray> {
    let mut cache = DirectHandle::<Object, Handle<Object>>::new();
    let symbol = <DirectHandle<Symbol>>::from_handle(isolate.factory().wasm_debug_proxy_cache_symbol());
    if !Object::get_property_isolate(
        isolate,
        DirectHandle::from_direct_handle_wasm_instance_object(instance),
        DirectHandle::from_direct_handle_symbol(symbol),
    )
    .to_handle_direct_handle_direct_handle_ptr(cache.p())
        || is_undefined_object(cache.deref_object())
    {
        cache = DirectHandle::<Object, Handle<Object>>::from_handle_fixed_array(
            isolate
                .factory()
                .new_fixed_array_with_holes(DebugProxyId::NUM_INSTANCE_PROXIES as u32, AllocationType::Young),
        );
        Object::set_property_isolate(
            isolate,
            DirectHandle::from_direct_handle_wasm_instance_object(instance),
            DirectHandle::from_direct_handle_symbol(symbol),
            cache,
            StoreOrigin::MaybeKeyed,
            nothing::<ShouldThrow>(),
        )
        .check();
    }
    cast::<FixedArray, Object, _, _>(cache)
}

pub trait Create: Sized {
    unsafe fn create(
        isolate: Ptr<Isolate>,
        provider: DirectHandle<WasmInstanceObject>,
        make_map_non_extensible: bool,
    ) -> DirectHandle<JSObject>;
}

/// Creates an instance of the |Proxy| on-demand and caches that on the
/// |instance|.
pub unsafe fn get_or_create_instance_proxy<Proxy: Copy, const N: u32, const M: u32>(
    isolate: Ptr<Isolate>,
    instance: DirectHandle<WasmInstanceObject>,
) -> DirectHandle<JSObject>
where
    IndexedDebugProxy<Proxy, M, WasmInstanceObject>: Create,
{
    let proxies = get_or_create_instance_proxy_cache(isolate, instance);
    if !proxies.is_the_hole(isolate, N as u32) {
        return direct_handle_tagged(cast::<JSObject, Object, _, Tagged<JSObject>>(proxies.get(N as u32)), isolate);
    }
    let proxy = <IndexedDebugProxy<Proxy, M, WasmInstanceObject> as Create>::create(isolate, instance, true);
    proxies.set_value(N as u32, TaggedObject::from_tagged_impl(proxy.deref().base.base), DEFAULT_MODE);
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
    pub unsafe fn create(frame: Ptr<WasmFrame>) -> DirectHandle<JSObject> {
        let isolate = frame.isolate();
        // leave map extensible
        let object_map = get_or_create_debug_proxy_map(
            isolate,
            DebugProxyId::ContextProxy,
            Some(Self::create_template_plain),
            false,
        );
        let object = isolate.factory().new_js_object_from_map(
            object_map,
            AllocationType::Young,
            MaybeDirectHandle::from_direct_handle(<DirectHandle<AllocationSite>>::null()),
            NewJSObjectType::MaybeEmbedderFieldsAndApiWrapper,
        );
        let instance = <DirectHandle<WasmInstanceObject>>::with_object(frame.dyn_wasm_instance(), isolate);
        JSObject::add_property_str(
            isolate,
            DirectHandle::from_handle(object),
            c"instance".p(),
            DirectHandle::from_direct_handle_wasm_instance_object(instance),
            FROZEN,
        );
        let module_object = <DirectHandle<WasmModuleObject>>::with_object(instance.module_object(), isolate);
        JSObject::add_property_str(
            isolate,
            DirectHandle::from_handle(object),
            c"module".p(),
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_wasm_module_object(module_object),
            FROZEN,
        );
        let locals = LocalsProxy::create(frame);
        JSObject::add_property_str(
            isolate,
            DirectHandle::from_handle(object),
            c"locals".p(),
            DirectHandle::from_direct_handle_js_object(locals),
            FROZEN,
        );
        let stack = StackProxy::create(frame);
        JSObject::add_property_str(
            isolate,
            DirectHandle::from_handle(object),
            c"stack".p(),
            DirectHandle::from_direct_handle_js_object(stack),
            FROZEN,
        );
        let memories = get_or_create_instance_proxy::<
            MemoriesProxy,
            {
                IndexedDebugProxy::<MemoriesProxy, { DebugProxyId::MemoriesProxy as u32 }, WasmInstanceObject>::ID
                    as u32
            },
            { DebugProxyId::MemoriesProxy as u32 },
        >(isolate, instance);
        JSObject::add_property_str(
            isolate,
            DirectHandle::from_handle(object),
            c"memories".p(),
            DirectHandle::from_direct_handle_js_object(memories),
            FROZEN,
        );
        let tables = get_or_create_instance_proxy::<
            TablesProxy,
            { IndexedDebugProxy::<TablesProxy, { DebugProxyId::TablesProxy as u32 }, WasmInstanceObject>::ID as u32 },
            { DebugProxyId::TablesProxy as u32 },
        >(isolate, instance);
        JSObject::add_property_str(
            isolate,
            DirectHandle::from_handle(object),
            c"tables".p(),
            DirectHandle::from_direct_handle_js_object(tables),
            FROZEN,
        );
        let globals = get_or_create_instance_proxy::<
            GlobalsProxy,
            { IndexedDebugProxy::<GlobalsProxy, { DebugProxyId::GlobalsProxy as u32 }, WasmInstanceObject>::ID as u32 },
            { DebugProxyId::GlobalsProxy as u32 },
        >(isolate, instance);
        JSObject::add_property_str(
            isolate,
            DirectHandle::from_handle(object),
            c"globals".p(),
            DirectHandle::from_direct_handle_js_object(globals),
            FROZEN,
        );
        let functions = get_or_create_instance_proxy::<
            FunctionsProxy,
            {
                IndexedDebugProxy::<FunctionsProxy, { DebugProxyId::FunctionsProxy as u32 }, WasmInstanceObject>::ID
                    as u32
            },
            { DebugProxyId::FunctionsProxy as u32 },
        >(isolate, instance);
        JSObject::add_property_str(
            isolate,
            DirectHandle::from_handle(object),
            c"functions".p(),
            DirectHandle::from_direct_handle_js_object(functions),
            FROZEN,
        );
        DirectHandle::from_handle(object)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn create_template(isolate: Ptr<v8_isolate::Isolate>) -> Local<FunctionTemplate> {
        let templ = FunctionTemplate::make(
            isolate,
            None,
            Local::new(),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        );
        templ.instance_template().set_handler(Ptr::to(
            &mut NamedPropertyHandlerConfiguration::with_definer_and_descriptor(
                Some(Self::named_getter_plain),
                None,
                None,
                None,
                None,
                None,
                None,
                Local::new(),
                property_handler_flags::ONLY_INTERCEPT_STRINGS | property_handler_flags::HAS_NO_SIDE_EFFECT,
            ),
        ));
        templ
    }

    pub unsafe fn create_template_plain(p0: *mut v8_isolate::Isolate) -> Local<FunctionTemplate> {
        Self::create_template(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn get_named_property(
        isolate: Ptr<Isolate>,
        receiver: DirectHandle<JSObject>,
        name: DirectHandle<String>,
    ) -> MaybeDirectHandle<Object> {
        if name.length() != 0 && name.get(0) == b'$' as u16 {
            let mut delegate_names: [Ptr<i8>; 5] =
                [c"memories".p(), c"locals".p(), c"tables".p(), c"functions".p(), c"globals".p()];
            for delegate_name in rt::values_in(delegate_names.p()) {
                let mut delegate = DirectHandle::<JSAny, Handle<JSAny>>::new();
                assign_return_on_exception_2!(
                    delegate.p(),
                    cast::<JSAny, Object, _, MaybeHandle<JSAny>>(JSReceiver::get_property_str(
                        isolate,
                        DirectHandle::from_direct_handle_js_object(receiver),
                        delegate_name
                    ))
                );
                if !is_undefined_object(delegate.deref().base) {
                    let mut value = DirectHandle::<Object, Handle<Object>>::new();
                    assign_return_on_exception_2!(
                        value.p(),
                        Object::get_property_isolate(isolate, delegate, DirectHandle::from_direct_handle(name))
                    );
                    if !is_undefined_object(value.deref_object()) {
                        return MaybeDirectHandle::from_direct_handle_2(value);
                    }
                }
            }
        }
        MaybeDirectHandle::new()
    }

    #[inline]
    pub unsafe fn named_getter(name: Local<v8_primitive::Name>, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
        let name_string = cast::<String, Name, _, Handle_2<String>>(Utils::open_handle_name(name.deref()));
        let isolate = info.get_isolate().cast::<Isolate>();
        let holder =
            cast::<JSObject, JSReceiver, _, Handle_2<JSObject>>(Utils::open_handle_object(info.holder().deref()));
        let mut value = DirectHandle::<Object, Handle<Object>>::new();
        if Self::get_named_property(isolate, DirectHandle::from_handle(holder), DirectHandle::from_handle(name_string))
            .to_handle_direct_handle_ptr(value.p())
        {
            Ptr::to(&mut info.get_return_value()).set_local(Utils::to_local_object(value));
            return Intercepted::Yes;
        }
        Intercepted::No
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn named_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::named_getter(rt::same_bytes(p0), Ptr::new(p1)) as u32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugWasmScopeIterator {
    pub base: ScopeIterator,
    pub frame: Ptr<WasmFrame>,
    pub type_: ScopeIteratorScopeType,
}

rt::derives!(DebugWasmScopeIterator, base: ScopeIterator);

impl DebugWasmScopeIterator {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<DebugWasmScopeIteratorVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { ScopeIterator::destroy(self); }

    #[inline]
    pub unsafe fn new(frame: Ptr<WasmFrame>) -> Self {
        let mut this =
            Self { base: ScopeIterator::new(), frame, type_: ScopeIteratorScopeType::ScopeTypeWasmExpressionStack };
        this.vptr = Ptr::new(rt::table!(DEBUG_WASM_SCOPE_ITERATOR_VTABLE));
        // Skip local scope and expression stack scope if the frame is not
        // inspectable.
        if !frame.is_inspectable() {
            this.type_ = ScopeIteratorScopeType::ScopeTypeModule;
        }
        this
    }

    #[inline]
    pub unsafe fn done(&self) -> bool { matches!(self.type_, ScopeIteratorScopeType::ScopeTypeWith) }

    #[inline]
    pub unsafe fn advance(&self) {
        rt::dcheck!(!self.done());
        match self.type_ {
            ScopeIteratorScopeType::ScopeTypeWasmExpressionStack => {
                self.m().type_ = ScopeIteratorScopeType::ScopeTypeLocal;
            }
            ScopeIteratorScopeType::ScopeTypeLocal => {
                self.m().type_ = ScopeIteratorScopeType::ScopeTypeModule;
            }
            ScopeIteratorScopeType::ScopeTypeModule => {
                // We use ScopeTypeWith type as marker for done.
                self.m().type_ = ScopeIteratorScopeType::ScopeTypeWith;
            }
            _ => {
                unreachable!();
            }
        }
    }

    #[inline]
    pub unsafe fn get_type(&self) -> ScopeIteratorScopeType { self.type_ }

    #[inline]
    pub unsafe fn get_variable_info(&self) -> ScopeIteratorVariableInfo { ScopeIteratorVariableInfo::Available }

    #[inline]
    pub unsafe fn get_object(&self) -> Local<v8_object::Object> {
        let isolate = self.frame.isolate();
        match self.type_ {
            ScopeIteratorScopeType::ScopeTypeModule => {
                let instance = <DirectHandle<WasmInstanceObject>>::with_object(self.frame.dyn_wasm_instance(), isolate);
                let object =
                    <DirectHandle<JSObject>>::from_handle(isolate.factory().new_slow_js_object_with_null_proto());
                JSObject::add_property_str(
                    isolate,
                    object,
                    c"instance".p(),
                    DirectHandle::from_direct_handle_wasm_instance_object(instance),
                    FROZEN,
                );
                let module_object = <DirectHandle<JSObject>>::with_object(
                    <Tagged<JSObject>>::from_tagged(instance.module_object()),
                    isolate,
                );
                JSObject::add_property_str(
                    isolate,
                    object,
                    c"module".p(),
                    DirectHandle::from_direct_handle_js_object(module_object),
                    FROZEN,
                );
                if FunctionsProxy::count(isolate, instance) != 0 {
                    JSObject::add_property_str(
                        isolate,
                        object,
                        c"functions".p(),
                        DirectHandle::from_direct_handle_js_object(get_or_create_instance_proxy::<
                            FunctionsProxy,
                            {
                                IndexedDebugProxy::<
                                    FunctionsProxy,
                                    { DebugProxyId::FunctionsProxy as u32 },
                                    WasmInstanceObject,
                                >::ID as u32
                            },
                            { DebugProxyId::FunctionsProxy as u32 },
                        >(isolate, instance)),
                        FROZEN,
                    );
                }
                if GlobalsProxy::count(isolate, instance) != 0 {
                    JSObject::add_property_str(
                        isolate,
                        object,
                        c"globals".p(),
                        DirectHandle::from_direct_handle_js_object(get_or_create_instance_proxy::<
                            GlobalsProxy,
                            {
                                IndexedDebugProxy::<
                                    GlobalsProxy,
                                    { DebugProxyId::GlobalsProxy as u32 },
                                    WasmInstanceObject,
                                >::ID as u32
                            },
                            { DebugProxyId::GlobalsProxy as u32 },
                        >(isolate, instance)),
                        FROZEN,
                    );
                }
                if MemoriesProxy::count(isolate, instance) != 0 {
                    JSObject::add_property_str(
                        isolate,
                        object,
                        c"memories".p(),
                        DirectHandle::from_direct_handle_js_object(get_or_create_instance_proxy::<
                            MemoriesProxy,
                            {
                                IndexedDebugProxy::<
                                    MemoriesProxy,
                                    { DebugProxyId::MemoriesProxy as u32 },
                                    WasmInstanceObject,
                                >::ID as u32
                            },
                            { DebugProxyId::MemoriesProxy as u32 },
                        >(isolate, instance)),
                        FROZEN,
                    );
                }
                if TablesProxy::count(isolate, instance) != 0 {
                    JSObject::add_property_str(
                        isolate,
                        object,
                        c"tables".p(),
                        DirectHandle::from_direct_handle_js_object(get_or_create_instance_proxy::<
                            TablesProxy,
                            {
                                IndexedDebugProxy::<TablesProxy, { DebugProxyId::TablesProxy as u32 }, WasmInstanceObject>::ID as u32
                            },
                            { DebugProxyId::TablesProxy as u32 },
                        >(isolate, instance)),
                        FROZEN,
                    );
                }
                Utils::to_local_js_object(object)
            }
            ScopeIteratorScopeType::ScopeTypeLocal => Utils::to_local_js_object(LocalsProxy::create(self.frame)),
            ScopeIteratorScopeType::ScopeTypeWasmExpressionStack => {
                let object = isolate.factory().new_slow_js_object_with_null_proto();
                let stack = StackProxy::create(self.frame);
                JSObject::add_property_str(
                    isolate,
                    DirectHandle::from_handle(object),
                    c"stack".p(),
                    DirectHandle::from_direct_handle_js_object(stack),
                    FROZEN,
                );
                Utils::to_local::<JSObject, _, v8_object::Object>(object)
            }
            _ => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn get_function_debug_name(&self) -> Local<Value> {
        Local::from_local(Utils::to_local::<InternalizedString, _, v8_primitive::String>(
            self.frame.isolate().factory().empty_string(),
        ))
    }

    #[inline]
    pub unsafe fn get_script_id(&self) -> i32 { -1 }

    #[inline]
    pub unsafe fn has_location_info(&self) -> bool { false }

    #[inline]
    pub unsafe fn get_start_location(&self) -> Location {
        rt::local!(v = Location::construct());
        *v
    }

    #[inline]
    pub unsafe fn get_end_location(&self) -> Location {
        rt::local!(v = Location::construct());
        *v
    }

    #[inline]
    pub unsafe fn set_variable_value(&self, name: Local<v8_primitive::String>, value: Local<Value>) -> bool { false }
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
        type_info: ptr::null(),
        slots: DebugWasmScopeIteratorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            done: |p0| unsafe { (*p0).done() },
            advance: |p0| unsafe { (*p0).advance() },
            get_type: |p0| unsafe { (*p0).get_type() as u32 },
            get_object: |p0| unsafe { (*p0).get_object() },
            get_function_debug_name: |p0| unsafe { (*p0).get_function_debug_name() },
            get_script_id: |p0| unsafe { (*p0).get_script_id() },
            has_location_info: |p0| unsafe { (*p0).has_location_info() },
            get_start_location: |p0| unsafe { (*p0).get_start_location() },
            get_end_location: |p0| unsafe { (*p0).get_end_location() },
            get_variable_info: |p0| unsafe { (*p0).get_variable_info() as i32 },
            set_variable_value: |p0, p1, p2| unsafe {
                (*p0).set_variable_value(rt::same_bytes(p1), rt::same_bytes(p2))
            },
        },
    },));

pub unsafe fn wasm_simd128_to_string(isolate: Ptr<Isolate>, s128: Simd128) -> DirectHandle<String> {
    // We use the canonical format as described in:
    // https://github.com/WebAssembly/simd/blob/master/proposals/simd/TextSIMD.md
    rt::local!(buffer, array<i8, 50>);
    let i32x4 = s128.to_i32x4();
    snprintf(
        span::from_array_mut(buffer),
        c"i32x4 0x%08X 0x%08X 0x%08X 0x%08X".p(),
        rt::va!(*i32x4.index_mut(0), *i32x4.index_mut(1), *i32x4.index_mut(2), *i32x4.index_mut(3)),
    );
    DirectHandle::from_handle(isolate.factory().new_string_from_ascii_checked(buffer.data_mut(), AllocationType::Young))
}

pub unsafe fn get_ref_type_name(isolate: Ptr<Isolate>, type_: CanonicalValueType) -> DirectHandle<String> {
    rt::object!(name = StringBuilder::construct());
    get_canonical_type_names_provider().print_value_type(name, type_);
    to_internal_string(name, isolate)
}

impl WasmValueObject {
    pub unsafe fn make_string(
        isolate: Ptr<Isolate>,
        type_: DirectHandle<String>,
        value: DirectHandle<Object, Handle<Object>>,
    ) -> DirectHandle<Self> {
        let maps = get_or_create_debug_maps(isolate);
        if maps.is_the_hole(isolate, WASM_VALUE_MAP_INDEX as u32) {
            let map = <DirectHandle<Map>>::from_handle(isolate.factory().new_contextful_map_for_current_context(
                instance_types::WASM_VALUE_OBJECT_TYPE,
                Self::SIZE as i32,
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                2,
                AllocationType::Map,
            ));
            Map::ensure_descriptor_slack(isolate, map, 2);
            map.set_constructor(
                TaggedObject::from_tagged_impl(isolate.object_function().deref().base.base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            // type
            let mut d = Descriptor::data_field_isolate(
                isolate,
                DirectHandle::from_handle_internalized_string(FactoryBase::<Factory>::internalize_string(
                    &*isolate.factory(),
                    string_view::of(c"type"),
                )),
                Self::TYPE_OFFSET as i32,
                FROZEN,
                Representation::tagged(),
                true,
            );
            map.append_descriptor(isolate, d.p());
            // value
            let mut d = Descriptor::data_field_isolate(
                isolate,
                DirectHandle::from_handle_internalized_string(FactoryBase::<Factory>::internalize_string(
                    &*isolate.factory(),
                    string_view::of(c"value"),
                )),
                Self::VALUE_OFFSET as i32,
                FROZEN,
                Representation::tagged(),
                true,
            );
            map.append_descriptor(isolate, d.p());
            map.set_is_extensible(false);
            maps.set_value(
                WASM_VALUE_MAP_INDEX as u32,
                TaggedObject::from_tagged_impl(map.deref().base.base),
                DEFAULT_MODE,
            );
        }
        let value_map = <DirectHandle<Map>>::with_object(
            cast::<Map, Object, _, Tagged<Map>>(maps.get(WASM_VALUE_MAP_INDEX as u32)),
            isolate,
        );
        // DCHECK(Is<JSAny>(*value));
        let object = cast::<Self, JSObject, _, Handle_2<Self>>(isolate.factory().new_js_object_from_map(
            value_map,
            AllocationType::Young,
            MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        object.set_type(type_.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        object.set_value(value.deref_object(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        DirectHandle::from_handle(object)
    }
}

/// This class implements a proxy for a single inspectable Wasm struct.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructProxyImpl<Subclass, const ID: u32, Struct> {
    pub _empty: u8,
    pub _of: PhantomData<(Subclass, Struct)>,
}

pub static STRUCT_PROXY_IMPL_CLASS_NAME: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"Struct".as_ptr()));

impl<Subclass: Copy, const ID: u32, Struct: Copy> StructProxyImpl<Subclass, ID, Struct> {
    #[inline]
    pub unsafe fn create(isolate: Ptr<Isolate>, value: DirectHandle<Struct>) -> DirectHandle<JSObject>
    where
        IndexedDebugProxy<Subclass, ID, Struct>: CreateWasmCustomMap<Struct>,
    {
        <IndexedDebugProxy<Subclass, ID, Struct> as CreateWasmCustomMap<Struct>>::create(isolate, value, true)
    }

    #[inline]
    pub unsafe fn count(isolate: Ptr<Isolate>, obj: DirectHandle<Struct>) -> u32 {
        let type_index = obj.arrow().arrow().arrow().cast::<HeapObject>().map().wasm_type_info().type_().ref_index();
        get_type_canonicalizer().lookup_struct(type_index).field_count()
    }

    #[inline]
    pub unsafe fn get_name(isolate: Ptr<Isolate>, obj: DirectHandle<Struct>, index: u32) -> DirectHandle<String> {
        let struct_index = obj.arrow().arrow().arrow().cast::<HeapObject>().map().wasm_type_info().type_().ref_index();
        rt::object!(sb = StringBuilder::construct());
        get_canonical_type_names_provider().print_field_name(sb, struct_index, index);
        to_internal_string(sb, isolate)
    }
}

impl StructProxyImpl<CustomMapProxy, { DebugProxyId::CustomMapProxy as u32 }, WasmCustomMap> {
    #[inline]
    pub unsafe fn get(
        isolate: Ptr<Isolate>,
        obj: DirectHandle<WasmCustomMap>,
        index: u32,
    ) -> DirectHandle<Object, Handle<Object>> {
        DirectHandle::<Object, Handle<Object>>::from_direct_handle_wasm_value_object(WasmValueObject::make(
            isolate,
            Ptr::to(&mut obj.get_field_value(index)),
        ))
    }
}

impl StructProxyImpl<StructProxy, { DebugProxyId::StructProxy as u32 }, WasmStruct> {
    #[inline]
    pub unsafe fn get(
        isolate: Ptr<Isolate>,
        obj: DirectHandle<WasmStruct>,
        index: u32,
    ) -> DirectHandle<Object, Handle<Object>> {
        DirectHandle::<Object, Handle<Object>>::from_direct_handle_wasm_value_object(WasmValueObject::make(
            isolate,
            Ptr::to(&mut obj.get_field_value(index)),
        ))
    }
}

pub trait CreateWasmCustomMap<Provider>: Sized {
    unsafe fn create(
        isolate: Ptr<Isolate>,
        provider: DirectHandle<Provider>,
        make_map_non_extensible: bool,
    ) -> DirectHandle<JSObject>;
}

impl<Struct: Copy, Subclass: Copy, const ID: u32> Count<Struct> for StructProxyImpl<Subclass, ID, Struct> {
    #[inline(always)]
    unsafe fn count(isolate: Ptr<Isolate>, obj: DirectHandle<Struct>) -> u32 {
        StructProxyImpl::<Subclass, ID, Struct>::count(isolate, obj)
    }
}

rt::forward!(StructProxyImpl<CustomMapProxy, { DebugProxyId::CustomMapProxy as u32 }, WasmCustomMap> as Get<WasmCustomMap>: get(isolate: Ptr<Isolate>, obj: DirectHandle<WasmCustomMap>, index: u32) -> DirectHandle<Object, Handle<Object>> = Self::get);
rt::forward!(StructProxyImpl<StructProxy, { DebugProxyId::StructProxy as u32 }, WasmStruct> as Get<WasmStruct>: get(isolate: Ptr<Isolate>, obj: DirectHandle<WasmStruct>, index: u32) -> DirectHandle<Object, Handle<Object>> = Self::get);

impl<Struct: Copy, Subclass: Copy, const ID: u32> GetName<Struct> for StructProxyImpl<Subclass, ID, Struct> {
    #[inline(always)]
    unsafe fn get_name(isolate: Ptr<Isolate>, obj: DirectHandle<Struct>, index: u32) -> DirectHandle<String> {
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

pub static ARRAY_PROXY_CLASS_NAME: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"Array".as_ptr()));

impl ArrayProxy {
    #[inline]
    pub unsafe fn create(isolate: Ptr<Isolate>, value: DirectHandle<WasmArray>) -> DirectHandle<JSObject> {
        // leave map extensible
        let proxy =
            IndexedDebugProxy::<Self, { DebugProxyId::ArrayProxy as u32 }, WasmArray>::create(isolate, value, false);
        let length = value.length();
        let length_obj = DirectHandle::<Object, Handle<Object>>::from_handle_number(
            isolate.factory().new_number_from_uint_young(length),
        );
        Object::set_property_isolate(
            isolate,
            DirectHandle::from_direct_handle_js_object(proxy),
            DirectHandle::from_handle_internalized_string(isolate.factory().length_string()),
            length_obj,
            StoreOrigin::Named,
            just(ShouldThrow::ThrowOnError),
        )
        .check();
        proxy
    }

    #[inline]
    pub unsafe fn create_template(isolate: Ptr<v8_isolate::Isolate>) -> Local<FunctionTemplate> {
        let templ = IndexedDebugProxy::<Self, { DebugProxyId::ArrayProxy as u32 }, WasmArray>::create_template(isolate);
        templ.instance_template().set_isolate(
            isolate,
            c"length".p(),
            Local::from_local_number(Number::make_i32(isolate, 0)),
            NONE,
        );
        templ
    }

    pub unsafe fn create_template_plain(p0: *mut v8_isolate::Isolate) -> Local<FunctionTemplate> {
        Self::create_template(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn count(isolate: Ptr<Isolate>, array: DirectHandle<WasmArray>) -> u32 { array.length() }

    #[inline]
    pub unsafe fn get(
        isolate: Ptr<Isolate>,
        array: DirectHandle<WasmArray>,
        index: u32,
    ) -> DirectHandle<Object, Handle<Object>> {
        DirectHandle::<Object, Handle<Object>>::from_direct_handle_wasm_value_object(WasmValueObject::make(
            isolate,
            Ptr::to(&mut array.get_element(index)),
        ))
    }
}

rt::forward!(ArrayProxy as Count<WasmArray>: count(isolate: Ptr<Isolate>, array: DirectHandle<WasmArray>) -> u32 = Self::count);
rt::forward!(ArrayProxy as Get<WasmArray>: get(isolate: Ptr<Isolate>, array: DirectHandle<WasmArray>, index: u32) -> DirectHandle<Object, Handle<Object>> = Self::get);

impl WasmValueObject {
    pub unsafe fn make(isolate: Ptr<Isolate>, value: Ptr<WasmValue>) -> DirectHandle<Self> {
        let mut t = <DirectHandle<String>>::new();
        let mut v = DirectHandle::<Object, Handle<Object>>::new();
        match value.type_().kind() {
            ValueKind::I8 => {
                // This can't be reached for most "top-level" things, only via nested
                // calls for struct/array fields.
                t = <DirectHandle<String>>::from_handle_internalized_string(
                    FactoryBase::<Factory>::internalize_string(&*isolate.factory(), string_view::of(c"i8")),
                );
                v = DirectHandle::<Object, Handle<Object>>::from_handle_number(
                    isolate.factory().new_number_young(value.to_i8_unchecked() as f64),
                );
            }
            ValueKind::I16 => {
                // This can't be reached for most "top-level" things, only via nested
                // calls for struct/array fields.
                t = <DirectHandle<String>>::from_handle_internalized_string(
                    FactoryBase::<Factory>::internalize_string(&*isolate.factory(), string_view::of(c"i16")),
                );
                v = DirectHandle::<Object, Handle<Object>>::from_handle_number(
                    isolate.factory().new_number_young(value.to_i16_unchecked() as f64),
                );
            }
            ValueKind::I32 => {
                t = <DirectHandle<String>>::from_handle_internalized_string(
                    FactoryBase::<Factory>::internalize_string(&*isolate.factory(), string_view::of(c"i32")),
                );
                v = DirectHandle::<Object, Handle<Object>>::from_handle_number(
                    isolate.factory().new_number_from_int(value.to_i32_unchecked()),
                );
            }
            ValueKind::I64 => {
                t = <DirectHandle<String>>::from_handle_internalized_string(
                    FactoryBase::<Factory>::internalize_string(&*isolate.factory(), string_view::of(c"i64")),
                );
                v = DirectHandle::<Object, Handle<Object>>::from_handle_bigint(BigInt::from_int64_isolate(
                    isolate,
                    value.to_i64_unchecked(),
                    AllocationType::Young,
                ));
            }
            ValueKind::F16 => {
                // This can't be reached for most "top-level" things, only via nested
                // calls for struct/array fields.
                t = <DirectHandle<String>>::from_handle_internalized_string(
                    FactoryBase::<Factory>::internalize_string(&*isolate.factory(), string_view::of(c"f16")),
                );
                v = DirectHandle::<Object, Handle<Object>>::from_handle_number(
                    isolate.factory().new_number_young(value.to_f16_unchecked() as f64),
                );
            }
            ValueKind::F32 => {
                t = <DirectHandle<String>>::from_handle_internalized_string(
                    FactoryBase::<Factory>::internalize_string(&*isolate.factory(), string_view::of(c"f32")),
                );
                v = DirectHandle::<Object, Handle<Object>>::from_handle_number(
                    isolate.factory().new_number_young(value.to_f32_unchecked() as f64),
                );
            }
            ValueKind::F64 => {
                t = <DirectHandle<String>>::from_handle_internalized_string(
                    FactoryBase::<Factory>::internalize_string(&*isolate.factory(), string_view::of(c"f64")),
                );
                v = DirectHandle::<Object, Handle<Object>>::from_handle_number(
                    isolate.factory().new_number_young(value.to_f64_unchecked()),
                );
            }
            ValueKind::S128 => {
                t = <DirectHandle<String>>::from_handle_internalized_string(
                    FactoryBase::<Factory>::internalize_string(&*isolate.factory(), string_view::of(c"v128")),
                );
                v = DirectHandle::<Object, Handle<Object>>::from_direct_handle(wasm_simd128_to_string(
                    isolate,
                    value.to_s128_unchecked(),
                ));
            }
            ValueKind::RefNull | ValueKind::Ref => 'switch: {
                let ref_ = value.to_ref();
                if is_wasm_null(ref_.deref_object()) {
                    v = DirectHandle::<Object, Handle<Object>>::from_handle_null(isolate.factory().null_value());
                    t = get_ref_type_name(isolate, value.type_());
                    break 'switch;
                }
                if is_wasm_struct(ref_.deref_object()) {
                    let type_info =
                        cast::<HeapObject, Object, _, TaggedHeapObject>(ref_.deref_object()).map().wasm_type_info();
                    t = get_ref_type_name(isolate, type_info.type_());
                    v = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_object(StructProxyImpl::<
                        StructProxy,
                        { DebugProxyId::StructProxy as u32 },
                        WasmStruct,
                    >::create(
                        isolate,
                        cast::<WasmStruct, Object, _, DirectHandle<WasmStruct>>(ref_),
                    ));
                } else if is_wasm_custom_map(ref_.deref_object()) {
                    let type_info =
                        cast::<HeapObject, Object, _, TaggedHeapObject>(ref_.deref_object()).map().wasm_type_info();
                    t = get_ref_type_name(isolate, type_info.type_());
                    v = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_object(StructProxyImpl::<
                        CustomMapProxy,
                        { DebugProxyId::CustomMapProxy as u32 },
                        WasmCustomMap,
                    >::create(
                        isolate,
                        cast::<WasmCustomMap, Object, _, DirectHandle<WasmCustomMap>>(ref_),
                    ));
                } else if is_wasm_array(ref_.deref_object()) {
                    let type_info =
                        cast::<HeapObject, Object, _, TaggedHeapObject>(ref_.deref_object()).map().wasm_type_info();
                    t = get_ref_type_name(isolate, type_info.type_());
                    v = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_object(ArrayProxy::create(
                        isolate,
                        cast::<WasmArray, Object, _, _>(ref_),
                    ));
                } else if is_wasm_func_ref(ref_.deref_object()) {
                    let internal_fct = <DirectHandle<WasmInternalFunction>>::with_object(
                        cast::<WasmFuncRef, Object, _, Tagged<WasmFuncRef>>(ref_.deref_object())
                            .internal(IsolateForSandbox::from_isolate(isolate)),
                        isolate,
                    );
                    v = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_function(
                        WasmInternalFunction::get_or_create_external(internal_fct),
                    );
                    t = get_ref_type_name(isolate, value.type_());
                } else if is_js_function(ref_.deref_object())
                    || HeapObject::is_smi_object(ref_.deref_object())
                    || is_null_object(ref_.deref_object())
                    || is_string(ref_.deref_object())
                    || value.type_().is_reference_to(generic_kind::EXTERN)
                    || value.type_().is_reference_to(generic_kind::ANY)
                    || value.type_().is_reference_to(generic_kind::EXN)
                {
                    t = get_ref_type_name(isolate, value.type_());
                    v = ref_;
                } else {
                    // Fail gracefully.
                    rt::local!(error, array<i8, 64>);
                    let len = snprintf(
                        span::from_array_mut(error),
                        c"unimplemented object type: %d".p(),
                        rt::va!(
                            cast::<HeapObject, Object, _, TaggedHeapObject>(ref_.deref_object()).map().instance_type()
                                as i32
                        ),
                    );
                    t = get_ref_type_name(isolate, value.type_());
                    v = DirectHandle::<Object, Handle<Object>>::from_handle_internalized_string(
                        FactoryBase::<Factory>::internalize_string(
                            &*isolate.factory(),
                            string_view::with_value(error.data_mut(), len as usize),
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

pub unsafe fn get_wasm_debug_proxy(frame: Ptr<WasmFrame>) -> DirectHandle<JSObject> { ContextProxy::create(frame) }

pub unsafe fn get_wasm_scope_iterator(
    frame: Ptr<WasmFrame>,
) -> unique_ptr<ScopeIterator, default_delete<ScopeIterator>> {
    unique_ptr::<ScopeIterator, default_delete<ScopeIterator>>::from_unique_ptr(Ptr::to(
        &mut rt::scoped(make_unique::<_, unique_ptr<DebugWasmScopeIterator, default_delete<DebugWasmScopeIterator>>>(
            DebugWasmScopeIterator::new(frame),
        ))
        .0,
    ))
}

pub unsafe fn get_wasm_function_debug_name(
    isolate: Ptr<Isolate>,
    instance_data: DirectHandle<WasmTrustedInstanceData>,
    func_index: u32,
) -> DirectHandle<String> {
    let native_module = instance_data.native_module();
    let names = native_module.get_names_provider();
    rt::object!(sb = StringBuilder::construct());
    let behavior = FunctionNamesBehavior::DevTools;
    names.print_function_name(sb, func_index, behavior, IndexAsComment::DontPrintIndex);
    to_internal_string(sb, isolate)
}

pub unsafe fn add_wasm_instance_object_internal_properties(
    isolate: Ptr<Isolate>,
    mut result: DirectHandle<ArrayList>,
    instance: DirectHandle<WasmInstanceObject>,
) -> DirectHandle<ArrayList> {
    result = ArrayList::add_object_object(
        isolate,
        result,
        DirectHandle::from_handle_string(
            isolate.factory().new_string_from_ascii_checked(c"[[Module]]".p(), AllocationType::Young),
        ),
        DirectHandle::<Object, Handle<Object>>::from_direct_handle_wasm_module_object(direct_handle_tagged(
            instance.module_object(),
            isolate,
        )),
        AllocationType::Young,
    );
    if FunctionsProxy::count(isolate, instance) != 0 {
        result = ArrayList::add_object_object(
            isolate,
            result,
            DirectHandle::from_handle_string(
                isolate.factory().new_string_from_ascii_checked(c"[[Functions]]".p(), AllocationType::Young),
            ),
            DirectHandle::from_direct_handle_js_object(get_or_create_instance_proxy::<
                FunctionsProxy,
                {
                    IndexedDebugProxy::<FunctionsProxy, { DebugProxyId::FunctionsProxy as u32 }, WasmInstanceObject>::ID
                        as u32
                },
                { DebugProxyId::FunctionsProxy as u32 },
            >(isolate, instance)),
            AllocationType::Young,
        );
    }
    if GlobalsProxy::count(isolate, instance) != 0 {
        result = ArrayList::add_object_object(
            isolate,
            result,
            DirectHandle::from_handle_string(
                isolate.factory().new_string_from_ascii_checked(c"[[Globals]]".p(), AllocationType::Young),
            ),
            DirectHandle::from_direct_handle_js_object(get_or_create_instance_proxy::<
                GlobalsProxy,
                {
                    IndexedDebugProxy::<GlobalsProxy, { DebugProxyId::GlobalsProxy as u32 }, WasmInstanceObject>::ID
                        as u32
                },
                { DebugProxyId::GlobalsProxy as u32 },
            >(isolate, instance)),
            AllocationType::Young,
        );
    }
    if MemoriesProxy::count(isolate, instance) != 0 {
        result = ArrayList::add_object_object(
            isolate,
            result,
            DirectHandle::from_handle_string(
                isolate.factory().new_string_from_ascii_checked(c"[[Memories]]".p(), AllocationType::Young),
            ),
            DirectHandle::from_direct_handle_js_object(get_or_create_instance_proxy::<
                MemoriesProxy,
                {
                    IndexedDebugProxy::<MemoriesProxy, { DebugProxyId::MemoriesProxy as u32 }, WasmInstanceObject>::ID
                        as u32
                },
                { DebugProxyId::MemoriesProxy as u32 },
            >(isolate, instance)),
            AllocationType::Young,
        );
    }
    if TablesProxy::count(isolate, instance) != 0 {
        result = ArrayList::add_object_object(
            isolate,
            result,
            DirectHandle::from_handle_string(
                isolate.factory().new_string_from_ascii_checked(c"[[Tables]]".p(), AllocationType::Young),
            ),
            DirectHandle::from_direct_handle_js_object(get_or_create_instance_proxy::<
                TablesProxy,
                {
                    IndexedDebugProxy::<TablesProxy, { DebugProxyId::TablesProxy as u32 }, WasmInstanceObject>::ID
                        as u32
                },
                { DebugProxyId::TablesProxy as u32 },
            >(isolate, instance)),
            AllocationType::Young,
        );
    }
    result
}

pub unsafe fn add_wasm_module_object_internal_properties(
    isolate: Ptr<Isolate>,
    mut result: DirectHandle<ArrayList>,
    module_object: DirectHandle<WasmModuleObject>,
) -> DirectHandle<ArrayList> {
    result = ArrayList::add_object_object(
        isolate,
        result,
        DirectHandle::from_handle_string(
            isolate
                .factory()
                .new_string_from_static_chars::<12>(Ptr::new(rt::literal(b"[[Exports]]\0")), AllocationType::Young),
        ),
        DirectHandle::from_direct_handle_js_array(get_exports(isolate, module_object)),
        AllocationType::Young,
    );
    result = ArrayList::add_object_object(
        isolate,
        result,
        DirectHandle::from_handle_string(
            isolate
                .factory()
                .new_string_from_static_chars::<12>(Ptr::new(rt::literal(b"[[Imports]]\0")), AllocationType::Young),
        ),
        DirectHandle::from_direct_handle_js_array(get_imports(isolate, module_object)),
        AllocationType::Young,
    );
    result
}

pub unsafe fn add_wasm_table_object_internal_properties(
    isolate: Ptr<Isolate>,
    mut result: DirectHandle<ArrayList>,
    table: DirectHandle<WasmTableObject>,
) -> DirectHandle<ArrayList> {
    let int_length = table.current_length();
    rt::dcheck!(int_length >= 0);
    let length = int_length as u32;
    let entries = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
        length,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    for i in 0..length {
        let entry = WasmTableObject::get(isolate, table, i);
        let mut mod_: Ptr<WasmModule> = Ptr::null();
        if table.has_trusted_data() {
            mod_ = table.trusted_data(IsolateForSandbox::from_isolate(isolate)).module();
        }
        rt::local!(wasm_value = WasmValue::construct_with_ref(entry, table.canonical_type(mod_)));
        let debug_value = DirectHandle::<Object, Handle<Object>>::from_direct_handle_wasm_value_object(
            WasmValueObject::make(isolate, wasm_value),
        );
        entries.set_value(i, debug_value.deref_object(), DEFAULT_MODE);
    }
    let final_entries = <DirectHandle<JSArray>>::from_handle(isolate.factory().new_js_array_with_elements_u32(
        DirectHandle::from_direct_handle_fixed_array(entries),
        ElementsKind::PACKED_ELEMENTS,
        length,
        AllocationType::Young,
    ));
    JSObject::set_prototype(
        isolate,
        DirectHandle::from_direct_handle_js_array(final_entries),
        DirectHandle::from_handle_null(isolate.factory().null_value()),
        false,
        ShouldThrow::DontThrow,
    )
    .check();
    let entries_string = <DirectHandle<String>>::from_handle(
        isolate
            .factory()
            .new_string_from_static_chars::<12>(Ptr::new(rt::literal(b"[[Entries]]\0")), AllocationType::Young),
    );
    result = ArrayList::add_object_object(
        isolate,
        result,
        DirectHandle::from_direct_handle(entries_string),
        DirectHandle::from_direct_handle_js_array(final_entries),
        AllocationType::Young,
    );
    result
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/debug/debug_wasm_objects.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
