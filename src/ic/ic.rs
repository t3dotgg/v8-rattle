// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ic/ic-inl.h, src/ic/ic.cc, src/ic/ic.h

use std::ptr;
use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_internal::NULL_ADDRESS;
use crate::include::v8_maybe::{Maybe, NULL_MAYBE, nothing};
use crate::lib::atomic::MEMORY_ORDER_RELAXED;
use crate::lib::functional::function_2;
use crate::lib::memory::allocator;
use crate::lib::optional::{OptionalFeedbackNexus, optional_3};
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::api::api_arguments::PropertyCallbackArguments;
use crate::src::ast::ast::ObjectLiteral;
use crate::src::base::bit_field::BitField;
use crate::src::base::logging::{check, check_3, unreachable, v8_fatal};
use crate::src::base::strong_alias::AllowAllocation;
use crate::src::base::vector::Vector;
use crate::src::builtins::accessors::Accessors;
use crate::src::builtins::builtins::{Builtin, Builtins, lt};
use crate::src::codegen::reloc_info::ICacheFlushMode;
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::common::code_memory_access::WritableJitAllocation;
use crate::src::common::globals::{
    AllocationType, ConcurrencyMode, IcCheckType, InlineCacheState, KeyedAccessLoadMode, KeyedAccessStoreMode,
    MAX_SAFE_INTEGER, NewJSObjectType, PropertiesEnumerationMode, ShouldThrow, StoreOrigin, TAGGED_SIZE_LOG2,
    TypeofMode, WhereToStart, create_keyed_access_load_mode, generalize_keyed_access_load_mode,
    is_immutable_lexical_variable_mode, load_mode_handles_holes, load_mode_handles_oob, store_mode_can_grow,
    store_mode_is_in_bounds,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::frame_constants::CommonFrameConstants;
use crate::src::execution::frames::{JavaScriptFrame, JavaScriptStackFrameIterator, StackFrame};
use crate::src::execution::isolate::{
    Isolate, assign_return_failure_on_exception_4, assign_return_failure_on_exception_5, assign_return_on_exception_2,
    assign_return_on_exception_6, maybe_return, maybe_return_null, return_failure, return_failure_if_exception,
    return_failure_if_exception_detector, return_on_exception, return_result_or_failure, return_result_or_failure_3,
    throw_new_error_5, throw_new_error_return_failure,
};
use crate::src::execution::messages::ErrorUtils;
use crate::src::execution::protectors::Protectors;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{
    DirectHandle, DirectHandleJSObject, DirectHandleSmiCell, DirectHandleVector, Handle, HandleScope, Handle_2,
    MapHandles, direct_handle_tagged, handle, indirect_handle_with_isolate, is_direct_handle,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle, MaybeHandle, MaybeObjectDirectHandle, MaybeObjectHandle, NULL_MAYBE_HANDLE,
};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::ic::call_optimization::{CallOptimization, HolderLookup};
use crate::src::ic::handler_configuration::{LoadHandler, LoadHandlerKind, StoreHandler};
use crate::src::ic::ic_stats::ICStats;
use crate::src::ic::stub_cache::StubCache;
use crate::src::logging::tracing_flags::{IC_STATS, TracingFlags};
use crate::src::objects::heap_object;
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::casting::{CastTraitsImpl, cast, try_cast_direct_handle, try_cast_tagged_smi};
use crate::src::objects::cell::Cell;
use crate::src::objects::code::Code;
use crate::src::objects::contexts::{Context, NativeContext, ScriptContextTable};
use crate::src::objects::data_handler::DataHandler;
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::elements_kind::{
    ElementsKind, is_any_nonextensible_elements_kind, is_holey_elements_kind, is_more_general_elements_kind_transition,
    is_simple_map_change_transition, is_sloppy_arguments_elements_kind, is_smi_or_object_elements_kind,
};
use crate::src::objects::feedback_vector::{
    FeedbackIterator, FeedbackNexus, FeedbackSlotKind, FeedbackVector, MapsAndHandlers, is_define_keyed_own_ic_kind,
    is_define_named_own_ic_kind, is_keyed_has_ic_kind, is_keyed_load_ic_kind, is_keyed_store_ic_kind,
    is_load_global_ic_kind, is_load_ic_kind, is_store_global_ic_kind, is_store_in_array_literal_ic_kind,
};
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::field_type::{FieldType, is_any};
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, WeakHomomorphicFixedArray};
use crate::src::objects::hash_table::{
    ELEMENTS_START_INDEX, ENTRY_SIZE, ObjectHashTable, ObjectHashTableBase, ObjectHashTableShape,
    ObjectHashTableShapeBase,
};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{
    HeapObject, is_accessor_info, is_accessor_pair, is_callable_js_function, is_data_handler_heap_object,
    is_feedback_vector_heap_object, is_function_template_info, is_heap_number, is_internalized_string,
    is_js_arguments_object_heap_object, is_js_array, is_js_array_heap_object, is_js_function,
    is_js_global_object_heap_object, is_js_global_proxy, is_js_global_proxy_heap_object,
    is_js_module_namespace_heap_object, is_js_object, is_js_object_heap_object, is_js_primitive_wrapper, is_js_proxy,
    is_js_proxy_heap_object, is_js_receiver, is_js_typed_array, is_js_typed_array_heap_object, is_name, is_string,
    is_string_heap_object, is_symbol, is_thin_string, is_wasm_object_heap_object,
};
use crate::src::objects::instance_type::{
    is_any_wasm_object_map, is_heap_number_map, is_js_api_object, is_js_arguments_object_map, is_js_array_map,
    is_js_object_map, is_js_proxy_map, is_js_typed_array_map, is_string_map, is_wasm_object,
};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::JSTypedArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{AccessorInfoHandling, JSGlobalObject, JSObject, JSReceiver};
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::keys::{GetKeysConversion, KeyAccumulator, KeyCollectionMode};
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration, LookupIteratorState, PropertyKey};
use crate::src::objects::map::{Map, is_boolean_map, is_null_or_undefined_map};
use crate::src::objects::module::{JSDeferredModuleNamespace, JSModuleNamespace};
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::{
    CastTraitsJSFunction, EnforceDefineSemantics, Object, WriteBarrierMode, get_should_throw, is_access_check_needed,
    is_access_check_needed_heap_object, is_special_receiver_map, is_string_wrapper,
};
use crate::src::objects::oddball::{Boolean, CastTraitsUndefined, Undefined};
use crate::src::objects::oddball_predicates::{is_null, is_null_or_undefined, is_undefined};
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::property_details::{
    ABSENT, NONE, ONLY_ENUMERABLE, PropertyConstness, PropertyKind, PropertyLocation, READ_ONLY,
};
use crate::src::objects::prototype::{PrototypeIterator, WhereToEnd};
use crate::src::objects::scope_info::VariableLookupResult;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{String, ThinString};
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedSmi, TaggedUnion, make_weak};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::transitions::{SideStepTransition, SideStepTransitionKind, TransitionsAccessor};
use crate::src::objects::union::{JSAny, JSPrototype, MaybeObject, Union};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::runtime::runtime::Runtime;
use crate::src::sandbox::check::sbxcheck;
use crate::src::snapshot::embedded::embedded_data::OffHeapInstructionStream;
use crate::src::tracing::tracing_category_observer::TracingCategoryObserver;
use crate::src::utils::utils::FeedbackSlot;
use crate::third_party::libc__::src::src::string::to_string;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::copies::base::bits::is_power_of_two_u32, src::objects::elements_kind::is_fast_elements_kind,
    src::objects::elements_kind::is_typed_array_or_rab_gsab_typed_array_elements_kind,
    src::objects::field_type::is_none, src::objects::heap_object::is_context_heap_object,
    src::objects::object_predicates::is_number,
};

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NamedPropertyType {
    NotOwn,
    Own,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CallerFrameType {
    Any,
    Baseline,
}

///
/// IC is the base class for LoadIC, StoreIC, KeyedLoadIC, and KeyedStoreIC.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IC {
    pub vptr: Ptr<rt::Table>,
    pub isolate: Ptr<Isolate>,
    pub vector_set: bool,
    /// For saving if we marked as prototype failure.
    pub old_state: InlineCacheState,
    pub state: InlineCacheState,
    pub kind: FeedbackSlotKind,
    pub lookup_start_object_map: Handle_2<Map>,
    pub accessor: MaybeHandle<Object>,
    pub target_maps: MapHandles,
    pub target_maps_set: bool,
    pub caller_frame_type: CallerFrameType,
    pub slow_stub_reason: Ptr<i8>,
    pub nexus: FeedbackNexus,
}

impl IC {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(IC_VTABLE));
        self.target_maps.destroy();
    }

    #[inline]
    pub unsafe fn state(&self) -> InlineCacheState { self.state }

    #[inline]
    pub unsafe fn mark_recompute_handler(&self, name: DirectHandle<Object, Handle<Object>>) {
        rt::dcheck!(self.recompute_handler_for_name(name));
        self.m().old_state = self.state;
        self.m().state = InlineCacheState::RECOMPUTE_HANDLER;
    }

    #[inline]
    pub unsafe fn is_any_has(&self) -> bool { self.is_keyed_has_ic() }

    #[inline]
    pub unsafe fn is_any_load(&self) -> bool {
        self.is_load_ic() || self.is_load_global_ic() || self.is_keyed_load_ic()
    }

    #[inline]
    pub unsafe fn is_any_define_own(&self) -> bool { self.is_define_named_own_ic() || self.is_define_keyed_own_ic() }

    #[inline]
    pub unsafe fn set_slow_stub_reason(&self, reason: Ptr<i8>) { self.m().slow_stub_reason = reason; }

    #[inline]
    pub unsafe fn set_accessor(&self, accessor: Handle<Object>) {
        self.m().accessor = MaybeHandle::from_handle_2(accessor);
    }

    #[inline]
    pub unsafe fn accessor(&self) -> MaybeHandle<Object> { self.accessor }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.isolate }

    #[inline]
    pub unsafe fn is_vector_set(&self) -> bool { self.vector_set }

    #[inline]
    pub unsafe fn kind(&self) -> FeedbackSlotKind { self.kind }

    #[inline]
    pub unsafe fn is_global_ic(&self) -> bool { self.is_load_global_ic() || self.is_store_global_ic() }

    #[inline]
    pub unsafe fn is_load_ic(&self) -> bool { is_load_ic_kind(self.kind) }

    #[inline]
    pub unsafe fn is_load_global_ic(&self) -> bool { is_load_global_ic_kind(self.kind) }

    #[inline]
    pub unsafe fn is_keyed_load_ic(&self) -> bool { is_keyed_load_ic_kind(self.kind) }

    #[inline]
    pub unsafe fn is_store_global_ic(&self) -> bool { is_store_global_ic_kind(self.kind) }

    #[inline]
    pub unsafe fn is_define_named_own_ic(&self) -> bool { is_define_named_own_ic_kind(self.kind) }

    #[inline]
    pub unsafe fn is_store_in_array_literal_ic(&self) -> bool { is_store_in_array_literal_ic_kind(self.kind) }

    #[inline]
    pub unsafe fn is_keyed_store_ic(&self) -> bool { is_keyed_store_ic_kind(self.kind) }

    #[inline]
    pub unsafe fn is_keyed_has_ic(&self) -> bool { is_keyed_has_ic_kind(self.kind) }

    #[inline]
    pub unsafe fn is_define_keyed_own_ic(&self) -> bool { is_define_keyed_own_ic_kind(self.kind) }

    #[inline]
    pub unsafe fn is_keyed(&self) -> bool {
        self.is_keyed_load_ic()
            || self.is_keyed_store_ic()
            || self.is_store_in_array_literal_ic()
            || self.is_keyed_has_ic()
            || self.is_define_keyed_own_ic()
    }

    #[inline]
    pub unsafe fn lookup_start_object_map(&self) -> Handle_2<Map> { self.lookup_start_object_map }

    #[inline]
    pub unsafe fn first_target_map(&self) -> Tagged<Map> {
        self.find_target_maps();
        if !self.target_maps.empty() { (*self.target_maps.index_mut(0)).deref() } else { <Tagged<Map>>::new() }
    }

    #[inline]
    pub unsafe fn nexus(&self) -> Ptr<FeedbackNexus> { self.nexus.p() }

    #[inline]
    pub unsafe fn nexus_mut(&self) -> Ptr<FeedbackNexus> { self.nexus.p() }

    #[inline]
    pub unsafe fn caller_frame_type(&self) -> CallerFrameType { self.caller_frame_type }

    #[inline]
    pub unsafe fn find_target_maps(&self) {
        if self.target_maps_set {
            return;
        }
        self.m().target_maps_set = true;
        self.nexus_mut().extract_maps(self.target_maps.p());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ICVtable {
    pub destroy: unsafe fn(*mut IC),
    pub delete: unsafe fn(*mut IC),
}

pub static IC_VTABLE: rt::Const<(rt::VTable<ICVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ICVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadIC {
    pub base: IC,
}

rt::derives!(LoadIC, base: IC);

impl LoadIC {
    #[inline]
    pub unsafe fn destroy(&self) { IC::destroy(self); }

    #[inline]
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        vector: Handle_2<FeedbackVector>,
        slot: FeedbackSlot,
        kind: FeedbackSlotKind,
        caller_frame_type: CallerFrameType,
    ) {
        IC::construct(self, isolate, vector, slot, kind, caller_frame_type);
        self.m().vptr = Ptr::new(rt::table!(LOAD_IC_VTABLE));
        rt::dcheck!(IC::is_any_load(self) || IC::is_any_has(self));
    }

    #[inline]
    pub unsafe fn should_throw_reference_error_with_kind(kind: FeedbackSlotKind) -> bool {
        matches!(kind, FeedbackSlotKind::LoadGlobalNotInsideTypeof)
    }

    #[inline]
    pub unsafe fn should_throw_reference_error(&self) -> bool {
        Self::should_throw_reference_error_with_kind(self.kind())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadICVtable {
    pub destroy: unsafe fn(*mut LoadIC),
    pub delete: unsafe fn(*mut LoadIC),
}

impl rt::Destroy for LoadIC {
    #[inline(always)]
    unsafe fn destroy(this: *mut LoadIC) { LoadIC::destroy(&*this) }
}

pub static LOAD_IC_VTABLE: rt::Const<(rt::VTable<LoadICVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoadICVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadGlobalIC {
    pub base: LoadIC,
}

rt::derives!(LoadGlobalIC, base: LoadIC);

impl LoadGlobalIC {
    #[inline]
    pub unsafe fn destroy(&self) { LoadIC::destroy(self); }

    #[inline]
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        vector: Handle_2<FeedbackVector>,
        slot: FeedbackSlot,
        kind: FeedbackSlotKind,
    ) {
        LoadIC::construct(self, isolate, vector, slot, kind, CallerFrameType::Any);
        self.m().vptr = Ptr::new(rt::table!(LOAD_GLOBAL_IC_VTABLE));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadGlobalICVtable {
    pub destroy: unsafe fn(*mut LoadGlobalIC),
    pub delete: unsafe fn(*mut LoadGlobalIC),
}

impl rt::Destroy for LoadGlobalIC {
    #[inline(always)]
    unsafe fn destroy(this: *mut LoadGlobalIC) { LoadGlobalIC::destroy(&*this) }
}

pub static LOAD_GLOBAL_IC_VTABLE: rt::Const<(rt::VTable<LoadGlobalICVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoadGlobalICVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyedLoadIC {
    pub base: LoadIC,
}

rt::derives!(KeyedLoadIC, base: LoadIC);

impl KeyedLoadIC {
    #[inline]
    pub unsafe fn destroy(&self) { LoadIC::destroy(self); }

    #[inline]
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        vector: Handle_2<FeedbackVector>,
        slot: FeedbackSlot,
        kind: FeedbackSlotKind,
    ) {
        LoadIC::construct(self, isolate, vector, slot, kind, CallerFrameType::Any);
        self.m().vptr = Ptr::new(rt::table!(KEYED_LOAD_IC_VTABLE));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyedLoadICVtable {
    pub destroy: unsafe fn(*mut KeyedLoadIC),
    pub delete: unsafe fn(*mut KeyedLoadIC),
}

impl rt::Destroy for KeyedLoadIC {
    #[inline(always)]
    unsafe fn destroy(this: *mut KeyedLoadIC) { KeyedLoadIC::destroy(&*this) }
}

pub static KEYED_LOAD_IC_VTABLE: rt::Const<(rt::VTable<KeyedLoadICVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: KeyedLoadICVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreIC {
    pub base: IC,
}

rt::derives!(StoreIC, base: IC);

impl StoreIC {
    #[inline]
    pub unsafe fn destroy(&self) { IC::destroy(self); }

    #[inline]
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        vector: Handle_2<FeedbackVector>,
        slot: FeedbackSlot,
        kind: FeedbackSlotKind,
    ) {
        IC::construct(self, isolate, vector, slot, kind, CallerFrameType::Any);
        self.m().vptr = Ptr::new(rt::table!(STORE_IC_VTABLE));
        // DCHECK(is_any_store());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreICVtable {
    pub destroy: unsafe fn(*mut StoreIC),
    pub delete: unsafe fn(*mut StoreIC),
}

impl rt::Destroy for StoreIC {
    #[inline(always)]
    unsafe fn destroy(this: *mut StoreIC) { StoreIC::destroy(&*this) }
}

pub static STORE_IC_VTABLE: rt::Const<(rt::VTable<StoreICVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StoreICVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreGlobalIC {
    pub base: StoreIC,
}

rt::derives!(StoreGlobalIC, base: StoreIC);

impl StoreGlobalIC {
    #[inline]
    pub unsafe fn destroy(&self) { StoreIC::destroy(self); }

    #[inline]
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        vector: Handle_2<FeedbackVector>,
        slot: FeedbackSlot,
        kind: FeedbackSlotKind,
    ) {
        StoreIC::construct(self, isolate, vector, slot, kind);
        self.m().vptr = Ptr::new(rt::table!(STORE_GLOBAL_IC_VTABLE));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreGlobalICVtable {
    pub destroy: unsafe fn(*mut StoreGlobalIC),
    pub delete: unsafe fn(*mut StoreGlobalIC),
}

impl rt::Destroy for StoreGlobalIC {
    #[inline(always)]
    unsafe fn destroy(this: *mut StoreGlobalIC) { StoreGlobalIC::destroy(&*this) }
}

pub static STORE_GLOBAL_IC_VTABLE: rt::Const<(rt::VTable<StoreGlobalICVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StoreGlobalICVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyedStoreIC {
    pub base: StoreIC,
}

rt::derives!(KeyedStoreIC, base: StoreIC);

impl KeyedStoreIC {
    #[inline]
    pub unsafe fn destroy(&self) { StoreIC::destroy(self); }

    #[inline]
    pub unsafe fn get_keyed_access_store_mode(&self) -> KeyedAccessStoreMode {
        self.nexus_mut().get_keyed_access_store_mode()
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        vector: Handle_2<FeedbackVector>,
        slot: FeedbackSlot,
        kind: FeedbackSlotKind,
    ) {
        StoreIC::construct(self, isolate, vector, slot, kind);
        self.m().vptr = Ptr::new(rt::table!(KEYED_STORE_IC_VTABLE));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyedStoreICVtable {
    pub destroy: unsafe fn(*mut KeyedStoreIC),
    pub delete: unsafe fn(*mut KeyedStoreIC),
}

impl rt::Destroy for KeyedStoreIC {
    #[inline(always)]
    unsafe fn destroy(this: *mut KeyedStoreIC) { KeyedStoreIC::destroy(&*this) }
}

pub static KEYED_STORE_IC_VTABLE: rt::Const<(rt::VTable<KeyedStoreICVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: KeyedStoreICVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreInArrayLiteralIC {
    pub base: KeyedStoreIC,
}

rt::derives!(StoreInArrayLiteralIC, base: KeyedStoreIC);

impl StoreInArrayLiteralIC {
    #[inline]
    pub unsafe fn destroy(&self) { KeyedStoreIC::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, vector: Handle_2<FeedbackVector>, slot: FeedbackSlot) {
        KeyedStoreIC::construct(self, isolate, vector, slot, FeedbackSlotKind::StoreInArrayLiteral);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(STORE_IN_ARRAY_LITERAL_IC_VTABLE));
        rt::dcheck!(is_store_in_array_literal_ic_kind(IC::kind(self)));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreInArrayLiteralICVtable {
    pub destroy: unsafe fn(*mut StoreInArrayLiteralIC),
    pub delete: unsafe fn(*mut StoreInArrayLiteralIC),
}

impl rt::Destroy for StoreInArrayLiteralIC {
    #[inline(always)]
    unsafe fn destroy(this: *mut StoreInArrayLiteralIC) { StoreInArrayLiteralIC::destroy(&*this) }
}

pub static STORE_IN_ARRAY_LITERAL_IC_VTABLE: rt::Const<(rt::VTable<StoreInArrayLiteralICVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StoreInArrayLiteralICVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

impl IC {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn update_lookup_start_object_map(&self, object: DirectHandle<Object, Handle<Object>>) {
        if is_smi_object(object.deref_object()) {
            self.m().lookup_start_object_map = self.isolate.factory().heap_number_map();
        } else {
            self.m().lookup_start_object_map = handle::<_, Handle_2<Map>>(
                cast::<HeapObject, Object, _, TaggedHeapObject>(object.deref_object()).map(),
                self.isolate,
            );
        }
    }

    #[inline]
    pub unsafe fn vector_needs_update(&self) -> bool {
        if matches!(self.state(), InlineCacheState::NO_FEEDBACK) {
            return false;
        }
        !self.vector_set
            && (!matches!(self.state(), InlineCacheState::MEGAMORPHIC)
                || !matches!(self.nexus_mut().get_key_type(), IcCheckType::Element))
    }

    pub unsafe fn transition_mark_from_state(&self, state: InlineCacheState) -> i8 {
        match state {
            InlineCacheState::NO_FEEDBACK => b'X' as i8,
            InlineCacheState::UNINITIALIZED => b'0' as i8,
            InlineCacheState::MONOMORPHIC => b'1' as i8,
            InlineCacheState::RECOMPUTE_HANDLER => b'^' as i8,
            InlineCacheState::POLYMORPHIC => b'P' as i8,
            InlineCacheState::HOMOMORPHIC => b'H' as i8,
            InlineCacheState::MEGAMORPHIC => b'N' as i8,
            InlineCacheState::MEGADOM => b'D' as i8,
            InlineCacheState::GENERIC => b'G' as i8,
        }
    }
}

pub unsafe fn may_have_typed_array_in_prototype_chain(isolate: Ptr<Isolate>, object: DirectHandle<JSObject>) -> bool {
    {
        rt::local!(
            iter = PrototypeIterator::construct_tagged(
                isolate,
                Tagged::from_tagged(object.deref()),
                WhereToStart::StartAtPrototype,
                WhereToEnd::END_AT_NULL
            )
        );
        while !iter.is_at_end() {
            // Be conservative, don't walk into proxies.
            if is_js_proxy_heap_object(iter.get_current::<JSPrototype, TaggedUnion<JSPrototype>>().base) {
                return true;
            }
            if is_js_typed_array_heap_object(iter.get_current::<JSPrototype, TaggedUnion<JSPrototype>>().base) {
                return true;
            }
            iter.advance();
        }
    }
    false
}

pub unsafe fn get_modifier(mode: KeyedAccessLoadMode) -> Ptr<i8> {
    match mode {
        KeyedAccessLoadMode::HandleOOB => c".OOB".p(),
        KeyedAccessLoadMode::HandleHoles => c".HOLES".p(),
        KeyedAccessLoadMode::HandleOOBAndHoles => c".OOB+HOLES".p(),
        KeyedAccessLoadMode::InBounds => Ptr::new(rt::EMPTY.as_ptr()),
    }
}

pub unsafe fn get_modifier_keyed_access_store_mode(mode: KeyedAccessStoreMode) -> Ptr<i8> {
    match mode {
        KeyedAccessStoreMode::HandleCOW => c".COW".p(),
        KeyedAccessStoreMode::GrowAndHandleCOW => c".STORE+COW".p(),
        KeyedAccessStoreMode::IgnoreTypedArrayOOB => c".IGNORE_OOB".p(),
        KeyedAccessStoreMode::InBounds => Ptr::new(rt::EMPTY.as_ptr()),
    }
}

impl IC {
    pub unsafe fn trace_ic(&self, type_: Ptr<i8>, name: DirectHandle<Object, Handle<Object>>) {
        if !TracingFlags::is_ic_stats_enabled() {
            return;
        }
        let new_state: InlineCacheState = if matches!(self.state(), InlineCacheState::NO_FEEDBACK) {
            InlineCacheState::NO_FEEDBACK
        } else {
            self.nexus_mut().ic_state()
        };
        self.trace_ic_with_old_state(type_, name, self.state(), new_state);
    }

    pub unsafe fn trace_ic_with_old_state(
        &self,
        type_: Ptr<i8>,
        name: DirectHandle<Object, Handle<Object>>,
        old_state: InlineCacheState,
        new_state: InlineCacheState,
    ) {
        if !TracingFlags::is_ic_stats_enabled() {
            return;
        }
        let map = <DirectHandle<Map>>::from_handle(self.lookup_start_object_map()); // Might be empty.
        let mut modifier = Ptr::new(rt::EMPTY.as_ptr());
        if matches!(self.state(), InlineCacheState::NO_FEEDBACK) {
            modifier = Ptr::new(rt::EMPTY.as_ptr());
        } else if self.is_keyed_load_ic() {
            let mode = self.nexus_mut().get_keyed_access_load_mode();
            modifier = get_modifier(mode);
        } else if self.is_keyed_store_ic() || self.is_store_in_array_literal_ic() || self.is_define_keyed_own_ic() {
            let mode = self.nexus_mut().get_keyed_access_store_mode();
            modifier = get_modifier_keyed_access_store_mode(mode);
        }
        let keyed_prefix = self.is_keyed() && !self.is_store_in_array_literal_ic();
        if (IC_STATS.p().load(MEMORY_ORDER_RELAXED) & TracingCategoryObserver::ENABLED_BY_TRACING) == 0 {
            if V8_FLAGS.log.to_value() {
                self.isolate().v8_file_logger().ic_event(
                    type_,
                    keyed_prefix,
                    map,
                    name,
                    self.transition_mark_from_state(old_state),
                    self.transition_mark_from_state(new_state),
                    modifier,
                    self.slow_stub_reason,
                );
            }
            return;
        }
        rt::local!(it = JavaScriptStackFrameIterator::construct(self.isolate()));
        let frame = it.frame();
        let ic_stats = ICStats::instance();
        if !ic_stats.begin() {
            return;
        }
        let function = frame.function();
        let ic_info = ic_stats.current();
        ic_info.type_.assign_str_2(if keyed_prefix { c"Keyed".p() } else { Ptr::new(rt::EMPTY.as_ptr()) });
        ic_info.type_.add_assign_2(type_);
        let (code, code_offset) = frame.get_active_code_and_offset().parts();
        JavaScriptFrame::collect_function_and_offset_for_ic_stats(self.isolate(), function, code, code_offset);
        // Reserve enough space for IC transition state, the longest length is 17.
        ic_info.state.reserve(17);
        ic_info.state.assign_str_2(c"(".p());
        ic_info.state.add_assign_i8(self.transition_mark_from_state(old_state));
        ic_info.state.add_assign_2(c"->".p());
        ic_info.state.add_assign_i8(self.transition_mark_from_state(new_state));
        ic_info.state.add_assign_2(modifier);
        ic_info.state.add_assign_i8(b')' as i8);
        if !map.is_null() {
            ic_info.m().map = Ptr::new(map.ptr() as *mut rt::c_void);
            ic_info.m().is_dictionary_map = map.is_dictionary_map();
            ic_info.m().number_of_own_descriptors = map.number_of_own_descriptors() as u32;
            rt::temp!(t_2, string);
            ic_info.instance_type.assign_move({
                to_string(t_2.p().raw(), map.instance_type() as i32);
                t_2.live()
            });
        } else {
            ic_info.m().map = Ptr::null();
        }
        // TODO(lpy) Add name as key field in ICStats.
        ic_stats.end();
    }

    /// Construct the IC structure with the given number of extra
    /// JavaScript frames on the stack.
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        vector: Handle_2<FeedbackVector>,
        slot: FeedbackSlot,
        kind: FeedbackSlotKind,
        caller_frame_type: CallerFrameType,
    ) {
        self.m().vptr = Ptr::new(rt::table!(IC_VTABLE));
        self.m().isolate = isolate;
        self.m().vector_set = false;
        self.m().kind = kind;
        self.m().lookup_start_object_map = Handle_2::<Map>::new();
        self.m().accessor = MaybeHandle::<Object>::new();
        self.target_maps.construct(isolate);
        self.m().target_maps_set = false;
        self.m().slow_stub_reason = Ptr::null();
        self.nexus.construct(isolate, vector, slot);
        rt::dcheck!(!!vector.base.is_null() || self.kind == self.nexus.kind());
        self.m().state = if vector.base.is_null() { InlineCacheState::NO_FEEDBACK } else { self.nexus.ic_state() };
        self.m().old_state = self.state;
        self.m().caller_frame_type = caller_frame_type;
    }
}

pub unsafe fn lookup_for_read(it: Ptr<LookupIterator>, is_has_property: bool) {
    loop {
        'next: {
            match it.state() {
                LookupIteratorState::TRANSITION => {
                    unreachable!();
                }
                LookupIteratorState::JSPROXY => return,
                LookupIteratorState::WASM_OBJECT => {
                    // Continue to the prototype, if present.
                }
                LookupIteratorState::INTERCEPTOR => {
                    // If there is a getter, return; otherwise loop to perform the lookup.
                    let holder = it.get_holder::<JSObject, Handle_2<JSObject>>();
                    let interceptor = holder.get_named_interceptor();
                    if interceptor.has_getter() {
                        return;
                    }
                    if is_has_property && interceptor.has_query() {
                        return;
                    }
                }
                LookupIteratorState::ACCESS_CHECK => {
                    // ICs only support access checks on the lookup start object (when it
                    // is a global proxy), not on objects in the prototype chain.
                    if it
                        .get_holder::<JSObject, Handle_2<JSObject>>()
                        .is_identical_to_direct_handle_2(it.lookup_start_object())
                        && !is_access_check_needed_heap_object(
                            it.get_holder::<JSObject, Handle_2<JSObject>>().deref().base,
                        )
                    {
                        break 'next;
                    }
                    return;
                }
                LookupIteratorState::MODULE_NAMESPACE => {
                    if JSDeferredModuleNamespace::triggers_evaluation(it) {
                        return;
                    }
                    JSModuleNamespace::maybe_count_missing_default_with_star_export(it);
                    // Once a deferred module is evaluated, we will fallback to perform IC
                    // as an ordinary module namespace. This way it can be either ACCESSOR
                    // or NOT_FOUND state.
                }
                LookupIteratorState::ACCESSOR
                | LookupIteratorState::TYPED_ARRAY_INDEX_NOT_FOUND
                | LookupIteratorState::DATA
                | LookupIteratorState::STRING_LOOKUP_START_OBJECT
                | LookupIteratorState::NOT_FOUND => return,
            }
        }
        it.next();
    }
}

impl IC {
    pub unsafe fn should_recompute_handler(&self, name: DirectHandle<Name>) -> bool {
        if !self.recompute_handler_for_name(DirectHandle::from_direct_handle_name(name)) {
            return false;
        }
        // This is a contextual access, always just update the handler and stay
        // monomorphic.
        if self.is_global_ic() {
            return true;
        }
        let maybe_handler =
            self.nexus_mut().find_handler_for_map(DirectHandle::from_handle(self.lookup_start_object_map()));
        // The current map wasn't handled yet. There's no reason to stay monomorphic,
        // *unless* we're moving from a deprecated map to its replacement, or
        // to a more general elements kind.
        // TODO(verwaest): Check if the current map is actually what the old map
        // would transition to.
        if maybe_handler.is_null() {
            if !is_js_object_map(self.lookup_start_object_map().deref()) {
                return false;
            }
            let first_map = self.first_target_map();
            if first_map.base.is_null() {
                return false;
            }
            let old_map = <DirectHandle<Map>>::with_object(first_map, self.isolate());
            if old_map.is_deprecated() {
                return true;
            }
            return is_more_general_elements_kind_transition(
                old_map.elements_kind(),
                self.lookup_start_object_map().elements_kind(),
            );
        }
        true
    }

    pub unsafe fn recompute_handler_for_name(&self, name: DirectHandle<Object, Handle<Object>>) -> bool {
        if self.is_keyed() {
            // Determine whether the failure is due to a name failure.
            if !is_name(name.deref_object()) {
                return false;
            }
            let stub_name = self.nexus_mut().get_name();
            if name.deref_object().ne(stub_name.base.base) {
                return false;
            }
        }
        true
    }

    /// Compute the current IC state based on the target stub, lookup_start_object
    /// and name.
    pub unsafe fn update_state(
        &self,
        lookup_start_object: DirectHandle<Object, Handle<Object>>,
        name: DirectHandle<Object, Handle<Object>>,
    ) {
        if matches!(self.state(), InlineCacheState::NO_FEEDBACK) {
            return;
        }
        self.update_lookup_start_object_map(lookup_start_object);
        if !is_name(name.deref_object()) {
            return;
        }
        if !matches!(self.state(), InlineCacheState::MONOMORPHIC)
            && !matches!(self.state(), InlineCacheState::POLYMORPHIC)
        {
            return;
        }
        if is_null_or_undefined(lookup_start_object.deref_object()) {
            return;
        }
        // Remove the target from the code cache if it became invalid
        // because of changes in the prototype chain to avoid hitting it
        // again.
        if self.should_recompute_handler(cast::<Name, Object, _, _>(name)) {
            self.mark_recompute_handler(name);
        }
    }

    pub unsafe fn can_update_element_ic(&self) -> bool {
        matches!(self.state(), InlineCacheState::UNINITIALIZED)
            || ((matches!(self.state(), InlineCacheState::MONOMORPHIC)
                || matches!(self.state(), InlineCacheState::POLYMORPHIC))
                && matches!(self.nexus().get_key_type(), IcCheckType::Element))
    }

    pub unsafe fn type_error(
        &self,
        index: MessageTemplate,
        object: Handle<Object>,
        key: Handle<Object>,
    ) -> MaybeDirectHandle<Object> {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let isolate = self.isolate();
        isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate.factory().new_type_error_with_2_args_object_handle_object(index, key, object).deref().base.base,
            ),
            Ptr::null(),
            false,
        );
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }

    pub unsafe fn reference_error(&self, name: Handle_2<Name>) -> MaybeDirectHandle<Object> {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let isolate = self.isolate();
        isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_reference_error_with_args_name_handle(MessageTemplate::NotDefined, name)
                    .deref()
                    .base
                    .base,
            ),
            Ptr::null(),
            false,
        );
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }

    pub unsafe fn on_feedback_changed(&self, reason: Ptr<i8>) {
        self.m().vector_set = true;
        let vector = self.nexus_mut().vector();
        let slot = self.nexus_mut().slot();
        Self::on_feedback_changed_isolate(self.isolate(), vector, slot, reason);
    }

    /// Notify the IC system that a feedback has changed.
    pub unsafe fn on_feedback_changed_isolate(
        isolate: Ptr<Isolate>,
        vector: Tagged<FeedbackVector>,
        slot: FeedbackSlot,
        reason: Ptr<i8>,
    ) {
        isolate.tiering_manager().notify_ic_changed(vector);
    }
}

pub unsafe fn migrate_deprecated(isolate: Ptr<Isolate>, object: DirectHandle<Object, Handle<Object>>) -> bool {
    if !is_js_object(object.deref_object()) {
        return false;
    }
    let receiver = cast::<JSObject, Object, _, DirectHandle<JSObject>>(object);
    if !receiver.map().is_deprecated() {
        return false;
    }
    JSObject::migrate_instance(isolate, receiver);
    true
}

impl IC {
    /// Configure for most states.
    pub unsafe fn configure_vector_state(
        &self,
        new_state: InlineCacheState,
        key: DirectHandle<Object, Handle<Object>>,
    ) -> bool {
        rt::dcheck!(matches!(new_state, InlineCacheState::MEGAMORPHIC));
        rt::dcheck!(!!self.is_keyed() || is_name(key.deref_object()));
        let check_type: IcCheckType = if is_name(key.deref_object())
            && (!self.is_keyed()
                || matches!(self.state(), InlineCacheState::UNINITIALIZED)
                || matches!(self.nexus_mut().get_key_type(), IcCheckType::Property))
        {
            IcCheckType::Property
        } else {
            IcCheckType::Element
        };
        let changed = self.nexus_mut().configure_megamorphic_with_property_type(check_type);
        if changed {
            self.on_feedback_changed(c"Megamorphic".p());
        }
        changed
    }

    /// Configure the vector for MONOMORPHIC.
    pub unsafe fn configure_vector_state_name_map(
        &self,
        name: DirectHandle<Name>,
        map: DirectHandle<Map>,
        handler: DirectHandle<Object, Handle<Object>>,
    ) {
        self.configure_vector_state_name_map_maybe_object_direct_handle(
            name,
            map,
            Ptr::to(&mut MaybeObjectDirectHandle::with_object(handler)),
        );
    }

    pub unsafe fn configure_vector_state_name_map_maybe_object_direct_handle(
        &self,
        mut name: DirectHandle<Name>,
        map: DirectHandle<Map>,
        handler: Ptr<MaybeObjectDirectHandle>,
    ) {
        if self.is_global_ic() {
            self.nexus_mut().configure_handler_mode(handler);
        } else {
            // Non-keyed ICs don't track the name explicitly.
            if !self.is_keyed() {
                name = <DirectHandle<Name>>::from_handle(Handle_2::<Name>::null());
            }
            self.nexus_mut().configure_monomorphic(name, map, handler);
        }
        self.on_feedback_changed(if self.is_load_global_ic() { c"LoadGlobal".p() } else { c"Monomorphic".p() });
    }

    /// Configure the vector for POLYMORPHIC.
    pub unsafe fn configure_vector_state_name_map_span(
        &self,
        name: DirectHandle<Name>,
        maps: span<DirectHandle<Map>>,
        handlers: Ptr<vector<MaybeObjectHandle, allocator<MaybeObjectHandle>>>,
    ) {
        rt::dcheck!(!self.is_global_ic());
        rt::object!(maps_and_handlers = MapsAndHandlers::construct(self.isolate()));
        maps_and_handlers.reserve(maps.size());
        // DCHECK_EQ(maps.size(), handlers->size());
        for i in 0..maps.size() {
            maps_and_handlers
                .emplace_back(*maps.index(i), MaybeObjectDirectHandle::from_maybe_object_handle(*handlers.at_mut(i)));
        }
        self.configure_vector_state_name(name, maps_and_handlers);
    }

    pub unsafe fn configure_vector_state_name(
        &self,
        mut name: DirectHandle<Name>,
        maps_and_handlers: Ptr<MapsAndHandlers>,
    ) {
        rt::dcheck!(!self.is_global_ic());
        // Non-keyed ICs don't track the name explicitly.
        if !self.is_keyed() {
            name = <DirectHandle<Name>>::from_handle(Handle_2::<Name>::null());
        }
        self.nexus_mut().configure_polymorphic(name, maps_and_handlers);
        self.on_feedback_changed(c"Polymorphic".p());
    }
}

impl LoadIC {
    /// If receiver is empty, use object as the receiver.
    pub unsafe fn load(
        &self,
        object: Handle<JSAny>,
        name: Handle_2<Name>,
        update_feedback: bool,
        mut receiver: DirectHandle<JSAny, Handle<JSAny>>,
    ) -> MaybeDirectHandle<Object> {
        let use_ic =
            !matches!(self.state(), InlineCacheState::NO_FEEDBACK) && V8_FLAGS.use_ic.to_value() && update_feedback;
        if receiver.is_null() {
            receiver = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(object);
        }
        // If the object is undefined or null it's illegal to try to get any
        // of its properties; throw a type_error in that case.
        if if self.is_any_has() {
            !is_js_receiver(object.deref().base)
        } else {
            is_null_or_undefined(object.deref().base)
        } {
            if use_ic {
                self.update_lookup_start_object_map(DirectHandle::from_handle_js_any(object));
                self.set_cache(
                    DirectHandle::from_handle(name),
                    Handle::from_handle_smi(LoadHandler::load_slow(self.isolate())),
                );
                self.trace_ic(c"LoadIC".p(), DirectHandle::<Object, Handle<Object>>::from_handle_name(name));
            }
            if self.is_any_has() {
                return self.type_error(
                    MessageTemplate::InvalidInOperatorUse,
                    Handle::from_handle_js_any(object),
                    Handle::from_handle(name),
                );
            } else {
                // DCHECK(IsNullOrUndefined(*object));
                ErrorUtils::throw_load_from_null_or_undefined(
                    self.isolate(),
                    DirectHandle::from_handle_js_any(object),
                    MaybeDirectHandle::from_handle::<Name, _>(name),
                );
                return MaybeDirectHandle::new();
            }
        }
        // If we encounter an object with a deprecated map, we want to update the
        // feedback vector with the migrated map.
        // Mark ourselves as RECOMPUTE_HANDLER so that we don't turn megamorphic due
        // to seeing the same map and handler.
        if migrate_deprecated(self.isolate(), DirectHandle::from_handle_js_any(object)) {
            self.update_state(
                DirectHandle::from_handle_js_any(object),
                DirectHandle::<Object, Handle<Object>>::from_handle_name(name),
            );
        }
        JSObject::make_prototypes_fast(
            DirectHandle::from_handle_js_any(object),
            WhereToStart::StartAtReceiver,
            self.isolate(),
        );
        self.update_lookup_start_object_map(DirectHandle::from_handle_js_any(object));
        rt::local!(key = PropertyKey::construct_handle(self.isolate(), name));
        rt::local!(
            it = LookupIterator::construct_with_key_and_lookup_start_object(
                self.isolate(),
                receiver,
                *key,
                DirectHandle::from_handle(object),
                LookupIteratorConfiguration::DEFAULT
            )
        );
        // Named lookup in the object.
        lookup_for_read(it, self.is_any_has());
        if it.is_found() || !self.should_throw_reference_error() {
            // Update inline cache and stub cache.
            if use_ic {
                self.update_caches(it);
            } else if matches!(self.state(), InlineCacheState::NO_FEEDBACK) {
                // Tracing IC stats
                if self.is_load_global_ic() {
                    self.trace_ic(c"LoadGlobalIC".p(), DirectHandle::<Object, Handle<Object>>::from_handle_name(name));
                } else {
                    self.trace_ic(c"LoadIC".p(), DirectHandle::<Object, Handle<Object>>::from_handle_name(name));
                }
            }
            if self.is_any_has() {
                // Named lookup in the object.
                let maybe = JSReceiver::has_property(it);
                if maybe.is_nothing() {
                    return MaybeDirectHandle::new();
                }
                return MaybeDirectHandle::from_handle::<Boolean, _>(
                    self.isolate().factory().to_boolean(maybe.from_just()),
                );
            }
            // Get the property.
            let mut result = DirectHandle::<Object, Handle<Object>>::new();
            // DCHECK((isolate)->has_exception());
            assign_return_on_exception_2!(result.p(), Object::get_property(it, self.is_load_global_ic()));
            if it.is_found() {
                return MaybeDirectHandle::from_direct_handle_2(result);
            } else if !self.should_throw_reference_error() {
                return MaybeDirectHandle::from_direct_handle_2(result);
            }
        }
        self.reference_error(name)
    }
}

impl LoadGlobalIC {
    pub unsafe fn load(&self, name: Handle_2<Name>, update_feedback: bool) -> MaybeDirectHandle<Object> {
        let global = self.isolate().global_object();
        if is_string_heap_object(name.deref().base) {
            // Look up in script context table.
            let str_name = <DirectHandle<String>>::from_handle(cast::<String, Name, _, Handle_2<String>>(name));
            let script_contexts = <DirectHandle<ScriptContextTable>>::with_object(
                global.native_context().script_context_table(),
                self.isolate(),
            );
            let mut lookup_result = rt::room!(VariableLookupResult);
            if script_contexts.lookup(str_name, lookup_result.p()) {
                let script_context = <DirectHandle<Context>>::with_object(
                    script_contexts.get(lookup_result.context_index),
                    self.isolate(),
                );
                if script_context.is_element_tdz_hole(lookup_result.slot_index) {
                    // Do not install stubs and stay pre-monomorphic for
                    // uninitialized accesses.
                    let isolate = self.isolate();
                    isolate.throw(
                        TaggedObject::from_tagged_impl(
                            isolate
                                .factory()
                                .new_reference_error_with_args_name_handle(
                                    MessageTemplate::AccessedUninitializedVariable,
                                    name,
                                )
                                .deref()
                                .base
                                .base,
                        ),
                        Ptr::null(),
                        false,
                    );
                    return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
                }
                let use_ic = !matches!(self.state(), InlineCacheState::NO_FEEDBACK)
                    && V8_FLAGS.use_ic.to_value()
                    && update_feedback;
                if use_ic {
                    // 'const' Variables are mutable if REPL mode is enabled. This disables
                    // compiler inlining for all 'const' variables declared in REPL mode.
                    if !self.nexus_mut().configure_lexical_var_mode(
                        lookup_result.context_index,
                        lookup_result.slot_index,
                        is_immutable_lexical_variable_mode(lookup_result.mode) && !lookup_result.is_repl_mode,
                    ) {
                        self.set_cache(
                            DirectHandle::from_handle(name),
                            Handle::from_handle_smi(LoadHandler::load_slow(self.isolate())),
                        );
                    }
                    self.trace_ic(c"LoadGlobalIC".p(), DirectHandle::<Object, Handle<Object>>::from_handle_name(name));
                } else if matches!(self.state(), InlineCacheState::NO_FEEDBACK) {
                    self.trace_ic(c"LoadGlobalIC".p(), DirectHandle::<Object, Handle<Object>>::from_handle_name(name));
                }
                return MaybeDirectHandle::from_direct_handle_2(Context::get_context(
                    script_context,
                    lookup_result.slot_index,
                    self.isolate(),
                ));
            }
        }
        LoadIC::load(self, Handle::from_handle(global), name, update_feedback, DirectHandle::new())
    }
}

pub unsafe fn add_one_receiver_map_if_missing(
    receiver_maps_and_handlers: Ptr<MapsAndHandlers>,
    new_receiver_map: Handle_2<Map>,
) -> bool {
    rt::dcheck!(!new_receiver_map.base.is_null());
    if new_receiver_map.is_deprecated() {
        return false;
    }
    let range = receiver_maps_and_handlers.maps();
    for map in rt::values(range.begin(), range.end()) {
        if !map.is_null() && map.is_identical_to(new_receiver_map) {
            return false;
        }
    }
    receiver_maps_and_handlers
        .emplace_back(DirectHandle::from_handle(new_receiver_map), MaybeObjectDirectHandle::new());
    true
}

pub unsafe fn get_accessor_context(
    call_optimization: Ptr<CallOptimization>,
    holder_map: Tagged<Map>,
    isolate: Ptr<Isolate>,
) -> DirectHandle<NativeContext> {
    let maybe_context = call_optimization.get_accessor_context(holder_map);
    // Holders which are remote objects are not expected in the IC system.
    check!(maybe_context.base.base.base.base.base.has_value(), c"maybe_context.has_value()");
    direct_handle_tagged(*maybe_context.value_mut(), isolate)
}

impl IC {
    pub unsafe fn update_homomorphic_ic(
        &self,
        new_handler: Ptr<MaybeObjectDirectHandle>,
        name: DirectHandle<Name>,
    ) -> bool {
        if !V8_FLAGS.homomorphic_ic.to_value() {
            return false;
        }
        // TODO(leszeks): Support KeyedLoadIC, StoreIC and KeyedStoreIC.
        if !self.is_load_ic() {
            return false;
        }
        // TODO(leszeks): Support non-Smi handlers (particularly for prototype
        // access in subclasses).
        let mut new_smi_handler = TaggedSmi::new();
        if !try_cast_tagged_smi::<MaybeObject>((*new_handler).deref(), new_smi_handler.p()) {
            return false;
        }
        // TODO(leszeks): Support non-field cases
        if !matches!(<BitField<LoadHandlerKind, 0, 4>>::decode(new_smi_handler.value() as u32), LoadHandlerKind::Field)
        {
            return false;
        }
        rt::object!(maps_and_handlers = MapsAndHandlers::construct(self.isolate()));
        if matches!(self.state(), InlineCacheState::MONOMORPHIC)
            || matches!(self.state(), InlineCacheState::POLYMORPHIC)
        {
            self.nexus_mut().extract_maps_and_handlers(
                maps_and_handlers,
                Ptr::to(&mut rt::scoped(function_2::<*mut Handle_2<Map>, MaybeHandle<Map>>::new()).0),
            );
            let begin = maps_and_handlers.begin();
            let end = maps_and_handlers.end();
            while begin.ne(end) {
                let old_handler = begin.deref().second;
                if old_handler.deref().ne_strong(new_smi_handler.base) {
                    return false;
                }
                begin.inc();
            }
        } else if matches!(self.state(), InlineCacheState::HOMOMORPHIC) {
            // TODO(leszeks): We should expect to never hit this path when the handlers
            // match, since they should be handled in the IC, but we currently do for
            // LoadIC_Megamorphic called from optimized code that saw homomorphic
            // feedback. Once we have handling of homomorphic feedback in optimized
            // code, we should harden this path, e.g. with:
            //
            // DCHECK_NE(nexus()->get_feedback_extra(), new_smi_handler);
            if V8_FLAGS.sparkplug_plus.to_value() && matches!(self.caller_frame_type(), CallerFrameType::Baseline) {
                return true;
            }
            return false;
        } else {
            let _cmp = matches!(self.state(), InlineCacheState::RECOMPUTE_HANDLER);
            rt::check!(_cmp, v8_fatal, c"state() == RECOMPUTE_HANDLER");
        }
        let capacity = V8_FLAGS.homomorphic_ic_count.to_value();
        rt::dcheck!(is_power_of_two_u32(capacity));
        let array = <DirectHandle<WeakHomomorphicFixedArray>>::from_handle(WeakHomomorphicFixedArray::make(
            self.isolate(),
            capacity,
            AllocationType::Old,
            MaybeDirectHandle::new(),
        ));
        let get_hash = move |map: Tagged<Map>| {
            ((map.base.base.ptr() >> TAGGED_SIZE_LOG2) & capacity.wrapping_sub(1) as usize) as i32
        };
        let begin = maps_and_handlers.begin();
        let end = maps_and_handlers.end();
        while begin.ne(end) {
            let map = begin.deref().first;
            array.set_value(
                get_hash(map.deref()) as u32,
                TaggedUnion::from_tagged_weak(make_weak(map.deref())),
                DEFAULT_MODE,
            );
            begin.inc();
        }
        array.set_value(
            get_hash(self.lookup_start_object_map().deref()) as u32,
            TaggedUnion::from_tagged_weak(make_weak(self.lookup_start_object_map().deref())),
            DEFAULT_MODE,
        );
        self.nexus_mut().configure_homomorphic(array, new_handler);
        self.on_feedback_changed(c"Homomorphic".p());
        true
    }

    pub unsafe fn update_mega_domic(&self, handler: Ptr<MaybeObjectDirectHandle>, name: DirectHandle<Name>) -> bool {
        if !V8_FLAGS.mega_dom_ic.to_value() {
            return false;
        }
        // TODO(gsathya): Enable fuzzing once this feature is more stable.
        if V8_FLAGS.fuzzing.to_value() {
            return false;
        }
        // TODO(gsathya): Support KeyedLoadIC, StoreIC and KeyedStoreIC.
        if !self.is_load_ic() {
            return false;
        }
        // Check if DOM protector cell is valid.
        if !Protectors::is_mega_dom_intact(self.isolate()) {
            return false;
        }
        // Check if current lookup object is an API object
        let map = <DirectHandle<Map>>::from_handle(self.lookup_start_object_map());
        if !is_js_api_object(map.instance_type()) {
            return false;
        }
        let mut accessor_obj = Handle::<Object>::new();
        // TODO(gsathya): Check if there are overloads possible for this accessor and
        // transition only if it isn't possible.
        if !self.accessor().to_handle_2(accessor_obj.p()) {
            return false;
        }
        // TODO(gsathya): This is also created in IC::compute_handler, find a way to
        // reuse it here.
        rt::local!(
            CallOptimization,
            call_optimization = CallOptimization::construct::<Isolate>(self.isolate(), accessor_obj)
        );
        // Check if accessor is an API function
        if !call_optimization.is_simple_api_call() {
            return false;
        }
        // Check if accessor requires access checks
        if call_optimization.accept_any_receiver() {
            return false;
        }
        // Check if accessor requires signature checks
        if !call_optimization.requires_signature_check() {
            return false;
        }
        // Check if the receiver is the holder
        let mut holder_lookup = HolderLookup::HolderNotFound;
        call_optimization.lookup_holder_of_expected_type(self.isolate(), map, holder_lookup.p());
        if !matches!(holder_lookup, HolderLookup::HolderIsReceiver) {
            return false;
        }
        let accessor_context = get_accessor_context(call_optimization, map.deref(), self.isolate());
        let fti: DirectHandle<FunctionTemplateInfo> = if is_js_function(accessor_obj.deref_object()) {
            direct_handle_tagged::<FunctionTemplateInfo, _, Handle_2<FunctionTemplateInfo>>(
                cast::<JSFunction, Object, _, Tagged<JSFunction>>(accessor_obj.deref_object()).shared().api_func_data(),
                self.isolate(),
            )
        } else {
            <DirectHandle<FunctionTemplateInfo>>::from_handle(cast::<
                FunctionTemplateInfo,
                Object,
                _,
                Handle_2<FunctionTemplateInfo>,
            >(accessor_obj))
        };
        let new_handler = self.isolate().factory().new_mega_dom_handler(
            MaybeObjectDirectHandle::weak(DirectHandle::from_direct_handle_function_template_info(fti)),
            MaybeObjectDirectHandle::weak(DirectHandle::from_direct_handle_native_context(accessor_context)),
        );
        self.nexus_mut().configure_mega_dom(Ptr::to(&mut MaybeObjectDirectHandle::with_object(
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_mega_dom_handler(new_handler),
        )));
        true
    }

    pub unsafe fn update_one_map_many_names_ic(&self, new_name: DirectHandle<Name>) -> bool {
        if !matches!(self.state(), InlineCacheState::MONOMORPHIC) {
            return false;
        }
        if !self.is_keyed_load_ic() && !self.is_keyed_store_ic() {
            return false;
        }
        // For JS objects, using the generic stub is faster. Wasm objects benefit
        // from collecting a map that the optimizing compiler can use.
        let old_map = self.nexus_mut().get_first_map();
        if old_map.base.is_null() || !is_any_wasm_object_map(old_map) {
            return false;
        }
        if old_map.base.base.ne(self.lookup_start_object_map().deref().base.base) {
            return false;
        }
        let old_name = self.nexus_mut().get_name();
        if old_name.base.is_null() {
            // Saw indexed access before.
            return false;
        }
        if old_name.base.base.eq(new_name.deref().base.base) {
            // Something else is wrong.
            return false;
        }
        let generic = DirectHandle::<Smi, Handle<Smi>>::from_handle(if self.is_keyed_load_ic() {
            LoadHandler::load_generic_with_isolate(self.isolate())
        } else {
            StoreHandler::store_generic_with_isolate(self.isolate())
        });
        self.configure_vector_state_name_map(
            DirectHandle::new(),
            DirectHandle::from_handle(self.lookup_start_object_map()),
            DirectHandle::from_direct_handle_smi(generic),
        );
        true
    }

    pub unsafe fn update_polymorphic_ic(
        &self,
        name: DirectHandle<Name>,
        handler: Ptr<MaybeObjectDirectHandle>,
    ) -> bool {
        // DCHECK(is_handler(*handler));
        if self.is_keyed() && !matches!(self.state(), InlineCacheState::RECOMPUTE_HANDLER) {
            if self.nexus_mut().get_name().base.base.ne(name.deref().base.base) {
                return false;
            }
        }
        let map = <DirectHandle<Map>>::from_handle(self.lookup_start_object_map());
        rt::object!(maps_and_handlers = MapsAndHandlers::construct(self.isolate()));
        maps_and_handlers.reserve(V8_FLAGS.max_valid_polymorphic_map_count.to_value() as usize);
        let mut deprecated_maps: i32 = 0;
        let mut handler_to_overwrite: i32 = -1;
        let mut override_handler = *handler;
        {
            let mut i: i32 = 0;
            rt::local!(it = FeedbackIterator::construct(self.nexus_mut()));
            while !it.done() {
                'next: {
                    if it.handler().is_cleared_weak() {
                        break 'next;
                    }
                    let existing_handler =
                        MaybeObjectDirectHandle::with_object_tagged_maybe_object(it.handler(), self.isolate());
                    let existing_map = <DirectHandle<Map>>::with_object(it.map(), self.isolate());
                    maps_and_handlers.emplace_back(existing_map, existing_handler);
                    if existing_map.is_deprecated() {
                        // Filter out deprecated maps to ensure their instances get migrated.
                        deprecated_maps = deprecated_maps.wrapping_add(1);
                    } else if map.is_identical_to_direct_handle(existing_map) {
                        if LoadHandler::is_fast_proxy_handler((*handler).deref())
                            && !DataHandler::are_equivalent(handler, existing_handler.p())
                        {
                            // Special case for FastProxy: if we are seeing the same map again,
                            // this means the inner loadIC or the inner callIC missed. We
                            // downgrade to a normal slow proxy handler and not directly to
                            // MEGAMORPHIC.
                            override_handler = MaybeObjectDirectHandle::with_object(DirectHandle::from_handle_smi(
                                LoadHandler::load_proxy(self.isolate()),
                            ));
                        }
                        // If both map and handler stayed the same (and the name is also the
                        // same as checked above, for keyed accesses), we're not progressing
                        // in the lattice and need to go MEGAMORPHIC instead. There's one
                        // exception to this rule, which is when we're in RECOMPUTE_HANDLER
                        // state, there we allow to migrate to a new handler.
                        if DataHandler::are_equivalent(override_handler.p(), existing_handler.p())
                            && !matches!(self.state(), InlineCacheState::RECOMPUTE_HANDLER)
                        {
                            if V8_FLAGS.sparkplug_plus.to_value()
                                && matches!(self.caller_frame_type(), CallerFrameType::Baseline)
                            {
                                return true;
                            }
                            return false;
                        }
                        if map.is_dictionary_map() && !is_js_proxy_map(map.deref()) {
                            // If the receiver type is a dictionary map and the handler is
                            // different, it means the dictionary rehashed. Go MEGAMORPHIC to
                            // prevent deopt loops.
                            return false;
                        }
                        // If the receiver type is already in the polymorphic IC, this indicates
                        // there was a prototoype chain failure. In that case, just overwrite
                        // the handler.
                        handler_to_overwrite = i;
                    } else if handler_to_overwrite == -1
                        && self.is_transition_of_monomorphic_target(existing_map.deref(), map.deref())
                    {
                        handler_to_overwrite = i;
                    }
                    i = i.wrapping_add(1);
                }
                it.advance();
            }
            rt::dcheck!(i as i128 <= maps_and_handlers.size() as i128);
        }
        let number_of_maps = maps_and_handlers.size() as i32;
        let mut number_of_valid_maps =
            number_of_maps.wrapping_sub(deprecated_maps).wrapping_sub((handler_to_overwrite != -1) as i32);
        if number_of_valid_maps >= V8_FLAGS.max_valid_polymorphic_map_count.to_value() {
            return false;
        }
        if deprecated_maps >= V8_FLAGS.max_valid_polymorphic_map_count.to_value() {
            return false;
        }
        if number_of_maps == 0
            && !matches!(self.state(), InlineCacheState::MONOMORPHIC)
            && !matches!(self.state(), InlineCacheState::POLYMORPHIC)
        {
            return false;
        }
        number_of_valid_maps += 1;
        if number_of_valid_maps == 1 {
            self.configure_vector_state_name_map_maybe_object_direct_handle(
                name,
                DirectHandle::from_handle(self.lookup_start_object_map()),
                override_handler.p(),
            );
        } else {
            if self.is_keyed() && self.nexus_mut().get_name().base.base.ne(name.deref().base.base) {
                return false;
            }
            if handler_to_overwrite >= 0 {
                maps_and_handlers.set_handler(handler_to_overwrite as usize, override_handler);
                if !map.is_identical_to_direct_handle(*maps_and_handlers.maps().index(handler_to_overwrite as usize)) {
                    maps_and_handlers.set_map(handler_to_overwrite as usize, map);
                }
            } else {
                maps_and_handlers.emplace_back(map, override_handler);
            }
            self.configure_vector_state_name(name, maps_and_handlers);
        }
        true
    }
}

pub unsafe fn calculate_patching_target(current_builtin: Builtin, handler: Builtin) -> Builtin {
    const { assert!(builtin::FirstLoadICHandler == builtin::LoadICUninitializedBaseline) };
    const { assert!(builtin::LastLoadICHandler == builtin::LoadICGenericBaseline) };
    // Currently we only have LoadIC handlers. {current_builtin} should not be the
    // generic handler because we should be able to return early in that case.
    sbxcheck!(
        current_builtin >= builtin::FirstLoadICHandler && lt(current_builtin, builtin::LastLoadICHandler),
        c"current_builtin >= Builtin::kFirstLoadICHandler && current_builtin < Builtin::kLastLoadICHandler"
    );
    sbxcheck!(
        handler > builtin::FirstLoadICHandler && handler <= builtin::LastLoadICHandler,
        c"handler > Builtin::kFirstLoadICHandler && handler <= Builtin::kLastLoadICHandler"
    );
    // No need to patch when the current and target handlers are the same.
    if current_builtin == handler {
        return builtin::NoBuiltinId;
    }
    // Uninitialized handler can be patch to any other handlers.
    if current_builtin == builtin::LoadICUninitializedBaseline {
        return handler;
    }
    // Other handlers are only allowed to be patched to a more generic handler.
    builtin::LoadICGenericBaseline
}

impl IC {
    pub unsafe fn get_current_baseline_builtin(&self, out_pc: Ptr<usize>) -> Builtin {
        if !matches!(self.caller_frame_type(), CallerFrameType::Baseline) {
            return builtin::NoBuiltinId;
        }
        if !self.isolate().is_short_builtin_calls_enabled() {
            return builtin::NoBuiltinId;
        }
        let entry = Isolate::c_entry_fp(self.isolate.thread_local_top_mut());
        let pc_address = Ptr::new(entry.wrapping_add(CommonFrameConstants::CALLER_PC_OFFSET as usize) as *mut usize);
        let pc = StackFrame::read_pc(pc_address).wrapping_sub(Assembler::CALL_TARGET_ADDRESS_OFFSET as usize);
        if !out_pc.is_null() {
            *out_pc.m() = pc;
        }
        let current = Assembler::target_address_at(pc, NULL_ADDRESS);
        let current_builtin = OffHeapInstructionStream::try_lookup_code(self.isolate, current);
        rt::dcheck!(current == Builtins::EntryOf(current_builtin, self.isolate));
        current_builtin
    }

    pub unsafe fn maybe_patch_code(&self, handler: Builtin) {
        check_3!(V8_FLAGS.sparkplug_plus, c"v8_flags.sparkplug_plus");
        if handler == builtin::Illegal {
            return;
        }
        let mut pc: usize = 0;
        let current_builtin = self.get_current_baseline_builtin(pc.p());
        if current_builtin == builtin::NoBuiltinId {
            return;
        }
        if current_builtin == builtin::LoadICGenericBaseline {
            return;
        }
        let target_builtin = calculate_patching_target(current_builtin, handler);
        if target_builtin == builtin::NoBuiltinId {
            return;
        }
        let target = Builtins::EntryOf(target_builtin, self.isolate);
        rt::object!(mut jit_allocation = WritableJitAllocation::for_patchable_baseline_jit(pc, Assembler::CALL_TARGET_ADDRESS_OFFSET as usize));
        Assembler::set_target_address_at(
            pc,
            NULL_ADDRESS,
            target,
            jit_allocation.p(),
            ICacheFlushMode::FLUSH_ICACHE_IF_NEEDED,
        );
    }

    pub unsafe fn update_monomorphic_ic(&self, handler: Ptr<MaybeObjectDirectHandle>, name: DirectHandle<Name>) {
        // DCHECK(is_handler(*handler));
        self.configure_vector_state_name_map_maybe_object_direct_handle(
            name,
            DirectHandle::from_handle(self.lookup_start_object_map()),
            handler,
        );
    }

    pub unsafe fn copy_ic_to_megamorphic_cache(&self, name: DirectHandle<Name>) {
        rt::object!(maps_and_handlers = MapsAndHandlers::construct(self.isolate()));
        self.nexus_mut().extract_maps_and_handlers(
            maps_and_handlers,
            Ptr::to(&mut rt::scoped(function_2::<*mut Handle_2<Map>, MaybeHandle<Map>>::new()).0),
        );
        let begin = maps_and_handlers.begin();
        let end = maps_and_handlers.end();
        while begin.ne(end) {
            let pair { first: map, second: handler } = begin.deref();
            self.update_megamorphic_cache(map, name, handler.p());
            begin.inc();
        }
    }

    pub unsafe fn is_transition_of_monomorphic_target(&self, source_map: Tagged<Map>, target_map: Tagged<Map>) -> bool {
        if source_map.base.is_null() {
            return true;
        }
        if target_map.base.is_null() {
            return false;
        }
        if source_map.is_abandoned_prototype_map() {
            return false;
        }
        let target_elements_kind = target_map.elements_kind();
        let more_general_transition =
            is_more_general_elements_kind_transition(source_map.elements_kind(), target_elements_kind);
        let mut transitioned_map = <Tagged<Map>>::new();
        if more_general_transition {
            let mut single_map: [DirectHandle<Map>; 1] =
                [direct_handle_tagged::<Map, _, Handle_2<Map>>(target_map, self.isolate)];
            transitioned_map = source_map.find_elements_kind_transitioned_map(
                self.isolate(),
                span::from_arr(single_map.p()),
                ConcurrencyMode::Synchronous,
            );
        }
        transitioned_map.base.base.eq(target_map.base.base)
    }

    pub unsafe fn get_handler_polymorphic(&self) -> Builtin {
        if self.is_load_ic() {
            return builtin::LoadICGenericBaseline;
        }
        builtin::Illegal
    }

    pub unsafe fn get_handler_homomorphic(&self) -> Builtin {
        if self.is_load_ic() {
            return builtin::LoadICGenericBaseline;
        }
        builtin::Illegal
    }

    pub unsafe fn get_handler_megamorphic(&self) -> Builtin {
        if self.is_load_ic() {
            return builtin::LoadICGenericBaseline;
        }
        builtin::Illegal
    }

    pub unsafe fn try_heal_monomorphic_ic(&self, handler: Ptr<MaybeObjectHandle>) -> bool {
        if !V8_FLAGS.sparkplug_plus.to_value() {
            return false;
        }
        if !matches!(self.caller_frame_type(), CallerFrameType::Baseline) {
            return false;
        }
        let feedback_map = self.nexus_mut().get_first_map();
        if feedback_map.base.is_null() {
            return false;
        }
        if feedback_map.base.base.ne(self.lookup_start_object_map().deref().base.base) {
            return false;
        }
        let feedback_handler =
            self.nexus_mut().find_handler_for_map(DirectHandle::from_handle(self.lookup_start_object_map()));
        if feedback_handler.is_null() {
            return false;
        }
        if !DataHandler::are_equivalent(
            feedback_handler.p(),
            Ptr::to(&mut MaybeObjectDirectHandle::from_maybe_object_handle(*handler)),
        ) {
            return false;
        }
        let current_builtin = self.get_current_baseline_builtin(Ptr::null());
        // DCHECK(current_builtin == Builtin::kLoadICUninitializedBaseline ||
        //     IsMonomorphicLoadICHandler(current_builtin));
        if current_builtin != builtin::LoadICUninitializedBaseline {
            return false;
        }
        // The map/handler is already in the feedback, but we missed in baseline.
        // This means the baseline code was out of sync (still uninitialized).
        // We patch it to the monomorphic handler.
        self.maybe_patch_code(FeedbackNexus::ic_handler_with_feedback_extra(feedback_handler.deref(), self.kind()));
        true
    }

    pub unsafe fn set_cache(&self, name: DirectHandle<Name>, handler: Handle<Object>) {
        self.set_cache_maybe_object_handle(name, Ptr::to(&mut MaybeObjectHandle::with_object(handler)));
    }

    pub unsafe fn set_cache_maybe_object_handle(&self, name: DirectHandle<Name>, handler: Ptr<MaybeObjectHandle>) {
        // DCHECK(is_handler(*handler));
        // Currently only load and store ICs support non-code handlers.
        // DCHECK(is_any_load() || is_any_store() || is_any_has());
        let on = self.state();
        match on {
            InlineCacheState::NO_FEEDBACK => {
                unreachable!();
            }
            InlineCacheState::UNINITIALIZED => {
                self.update_monomorphic_ic(
                    Ptr::to(&mut MaybeObjectDirectHandle::from_maybe_object_handle(*handler)),
                    name,
                );
                if V8_FLAGS.sparkplug_plus.to_value() {
                    let ic_handler = FeedbackNexus::ic_handler_with_feedback_extra((*handler).deref(), self.kind());
                    self.maybe_patch_code(ic_handler);
                }
            }
            InlineCacheState::RECOMPUTE_HANDLER
            | InlineCacheState::MONOMORPHIC
            | InlineCacheState::POLYMORPHIC
            | InlineCacheState::HOMOMORPHIC
            | InlineCacheState::MEGADOM
            | InlineCacheState::MEGAMORPHIC => 'switch: {
                'case: {
                    'case2: {
                        'case3: {
                            'case4: {
                                match on {
                                    InlineCacheState::RECOMPUTE_HANDLER | InlineCacheState::MONOMORPHIC => {}
                                    InlineCacheState::POLYMORPHIC => break 'case4,
                                    InlineCacheState::HOMOMORPHIC => break 'case3,
                                    InlineCacheState::MEGADOM => break 'case2,
                                    _ => break 'case,
                                }
                                if self.is_global_ic() {
                                    self.update_monomorphic_ic(
                                        Ptr::to(&mut MaybeObjectDirectHandle::from_maybe_object_handle(*handler)),
                                        name,
                                    );
                                    break 'switch;
                                }
                                if self.try_heal_monomorphic_ic(handler) {
                                    break 'switch;
                                }
                                if self.update_one_map_many_names_ic(name) {
                                    break 'switch;
                                }
                            }
                            if self.update_polymorphic_ic(
                                name,
                                Ptr::to(&mut MaybeObjectDirectHandle::from_maybe_object_handle(*handler)),
                            ) {
                                if V8_FLAGS.sparkplug_plus.to_value() {
                                    self.maybe_patch_code(self.get_handler_polymorphic());
                                }
                                break 'switch;
                            }
                            if self.update_mega_domic(
                                Ptr::to(&mut MaybeObjectDirectHandle::from_maybe_object_handle(*handler)),
                                name,
                            ) {
                                break 'switch;
                            }
                        }
                        if self.update_homomorphic_ic(
                            Ptr::to(&mut MaybeObjectDirectHandle::from_maybe_object_handle(*handler)),
                            name,
                        ) {
                            if V8_FLAGS.sparkplug_plus.to_value() {
                                self.maybe_patch_code(self.get_handler_homomorphic());
                            }
                            break 'switch;
                        }
                        if !self.is_keyed() || matches!(self.state(), InlineCacheState::RECOMPUTE_HANDLER) {
                            self.copy_ic_to_megamorphic_cache(name);
                        }
                    }
                    self.configure_vector_state(
                        InlineCacheState::MEGAMORPHIC,
                        DirectHandle::from_direct_handle_name(name),
                    );
                }
                self.update_megamorphic_cache(
                    DirectHandle::from_handle(self.lookup_start_object_map()),
                    name,
                    Ptr::to(&mut MaybeObjectDirectHandle::from_maybe_object_handle(*handler)),
                );
                if V8_FLAGS.sparkplug_plus.to_value() {
                    self.maybe_patch_code(self.get_handler_megamorphic());
                }
                // Indicate that we've handled this case.
                self.m().vector_set = true;
            }
            InlineCacheState::GENERIC => {
                unreachable!();
            }
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl LoadIC {
    /// Update the inline cache and the global stub cache based on the
    /// lookup result.
    pub unsafe fn update_caches(&self, lookup: Ptr<LookupIterator>) {
        let handler: MaybeObjectHandle;
        if matches!(lookup.state(), LookupIteratorState::ACCESS_CHECK) {
            handler = MaybeObjectHandle::with_object(Handle::from_handle_smi(LoadHandler::load_slow(self.isolate())));
        } else if !lookup.is_found() {
            if lookup.is_any_private_name() {
                handler =
                    MaybeObjectHandle::with_object(Handle::from_handle_smi(LoadHandler::load_slow(self.isolate())));
            } else {
                handler = MaybeObjectHandle::with_object(LoadHandler::load_non_existent_with_lookup_start_object_map(
                    self.isolate(),
                    DirectHandle::from_handle(self.lookup_start_object_map()),
                ));
            }
        } else if self.is_load_global_ic() && matches!(lookup.state(), LookupIteratorState::JSPROXY) {
            // If there is proxy just install the slow stub since we need to call the
            // has_property trap for global loads. The ProxyGetProperty builtin doesn't
            // handle this case.
            handler = MaybeObjectHandle::with_object(Handle::from_handle_smi(LoadHandler::load_slow(self.isolate())));
        } else if matches!(lookup.state(), LookupIteratorState::MODULE_NAMESPACE) {
            return;
        } else {
            if self.is_load_global_ic() {
                // DCHECK_EQ(LookupIterator::DATA, lookup->state());
                lookup.try_lookup_cached_property();
                if matches!(lookup.state(), LookupIteratorState::DATA)
                    && lookup
                        .get_receiver()
                        .is_identical_to_direct_handle(lookup.get_holder::<Object, Handle<Object>>())
                {
                    // DCHECK(is_js_global_object(*lookup->get_receiver()));
                    // Now update the cell in the feedback vector.
                    self.nexus_mut().configure_property_cell_mode(lookup.get_property_cell());
                    self.trace_ic(c"LoadGlobalIC".p(), DirectHandle::from_direct_handle_name(lookup.name()));
                    return;
                }
                // Own DATA properties above are accessed directly via PropertyCell on the
                // JSGlobalObject and don't involve the JSGlobalProxy. For anything else
                // (e.g. prototype accessors), the handler would substitute global_proxy
                // as the receiver without performing an access check on it, and
                // LookupIterator didn't fail an access check because JSGlobalObject
                // belongs to the current (detached) native context while its global_proxy
                // may have been rebound to a new cross-origin context.
                if cast::<JSGlobalObject, JSAny, _, Tagged<JSGlobalObject>>(lookup.get_receiver().deref()).is_detached()
                {
                    self.set_cache(lookup.get_name(), Handle::from_handle_smi(LoadHandler::load_slow(self.isolate())));
                    self.trace_ic(c"LoadGlobalIC".p(), DirectHandle::from_direct_handle_name(lookup.get_name()));
                    return;
                }
            }
            handler = self.compute_handler(lookup);
            check!(matches!(lookup.state(), LookupIteratorState::STRING_LOOKUP_START_OBJECT) || lookup.get_holder::<Object, Handle<Object>>().deref_object().eq(lookup.lookup_start_object().deref().base.base) || LoadHandler::can_handle_holder_not_lookup_start(handler.object().deref_object()), c"lookup->state() == LookupIterator::STRING_LOOKUP_START_OBJECT || *lookup->GetHolder<Object>() == *(lookup->lookup_start_object()) || LoadHandler::CanHandleHolderNotLookupStart(*handler.object())");
        }
        // Can't use {lookup->name()} because the LookupIterator might be in
        // "elements" mode for keys that are strings representing integers above
        // JSArray::kMaxIndex.
        self.set_cache_maybe_object_handle(lookup.get_name(), handler.p());
        self.trace_ic(c"LoadIC".p(), DirectHandle::from_direct_handle_name(lookup.get_name()));
    }
}

impl IC {
    pub unsafe fn stub_cache(&self) -> Ptr<StubCache> {
        // Each IC kind needs its own stub cache: a has-handler and a load-handler
        // for the same (map, name) pair are not interchangeable.
        if self.is_any_has() {
            self.isolate().has_stub_cache()
        } else if self.is_any_load() {
            self.isolate().load_stub_cache()
        } else if self.is_any_define_own() {
            self.isolate().define_own_stub_cache()
        } else {
            self.isolate().store_stub_cache()
        }
    }

    pub unsafe fn update_megamorphic_cache(
        &self,
        map: DirectHandle<Map>,
        name: DirectHandle<Name>,
        handler: Ptr<MaybeObjectDirectHandle>,
    ) {
        if !self.is_any_has() && LoadHandler::is_fast_proxy_handler((*handler).deref()) {
            // Special case for FastProxy: if we are seeing the same map again,
            // this means the inner loadIC or the inner callIC missed. We downgrade
            // to a normal slow proxy handler and not directly to MEGAMORPHIC.
            self.stub_cache().set(
                name.deref(),
                map.deref(),
                MaybeObjectDirectHandle::with_object(DirectHandle::from_handle_smi(LoadHandler::load_proxy(
                    self.isolate(),
                )))
                .deref(),
            );
        } else {
            self.stub_cache().set(name.deref(), map.deref(), (*handler).deref());
        }
    }
}

impl LoadIC {
    pub unsafe fn compute_handler(&self, lookup: Ptr<LookupIterator>) -> MaybeObjectHandle {
        let receiver = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_any(lookup.get_receiver());
        let roots = ReadOnlyRoots::from_isolate(self.isolate());
        let lookup_start_object =
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_any(lookup.lookup_start_object());
        // `in` cannot be called on strings, and will always return true for string
        // wrapper length and function prototypes. The latter two cases are given
        // LoadHandler::load_native_data_property below.
        if !self.is_any_has() && !lookup.is_element() {
            if is_string(lookup_start_object.deref_object())
                && lookup.name().deref().base.base.eq(roots.length_string().base.base.base)
            {
                return MaybeObjectHandle::with_object(Handle::<Object>::from_handle(
                    self.isolate().builtins().code_handle(builtin::LoadIC_StringLength),
                ));
            }
            if is_string_wrapper(lookup_start_object.deref_object())
                && lookup.name().deref().base.base.eq(roots.length_string().base.base.base)
            {
                return MaybeObjectHandle::with_object(Handle::<Object>::from_handle(
                    self.isolate().builtins().code_handle(builtin::LoadIC_StringWrapperLength),
                ));
            }
            // Use specialized code for getting prototype of functions.
            if is_js_function(lookup_start_object.deref_object())
                && lookup.name().deref().base.base.eq(roots.prototype_string().base.base.base)
                && !cast::<JSFunction, Object, _, Tagged<JSFunction>>(lookup_start_object.deref_object())
                    .prototype_requires_runtime_lookup()
            {
                return MaybeObjectHandle::with_object(Handle::<Object>::from_handle(
                    self.isolate().builtins().code_handle(builtin::LoadIC_FunctionPrototype),
                ));
            }
        }
        let map = <DirectHandle<Map>>::from_handle(self.lookup_start_object_map());
        let holder_is_lookup_start_object = lookup_start_object
            .is_identical_to_direct_handle_2(lookup.get_holder::<JSReceiver, Handle_2<JSReceiver>>());
        match lookup.state() {
            LookupIteratorState::INTERCEPTOR => {
                let holder = lookup.get_holder::<JSObject, Handle_2<JSObject>>();
                let interceptor_info =
                    <DirectHandle<InterceptorInfo>>::with_object(holder.get_named_interceptor(), self.isolate());
                if holder_is_lookup_start_object {
                    interceptor_info.non_masking();
                    let handler = LoadHandler::load_interceptor_holder_is_lookup_startup_object(
                        self.isolate(),
                        map,
                        interceptor_info,
                    );
                    return MaybeObjectHandle::with_object(Handle::from_handle(handler));
                }
                let holder_for_api = <DirectHandle<JSObject>>::with_object(lookup.get_holder_for_api(), self.isolate());
                let mut smi_handler = LoadHandler::load_interceptor(interceptor_info.non_masking());
                let handler = LoadHandler::load_from_prototype(
                    self.isolate(),
                    map,
                    DirectHandle::from_direct_handle_js_object(holder_for_api),
                    smi_handler,
                    /* no data1 (make it use holder instead). */ MaybeObjectDirectHandle::new(),
                    MaybeObjectDirectHandle::with_object(DirectHandle::from_direct_handle_interceptor_info(
                        interceptor_info,
                    )),
                );
                MaybeObjectHandle::with_object(Handle::from_handle(handler))
            }
            LookupIteratorState::ACCESSOR => {
                let holder =
                    indirect_handle_with_isolate(lookup.get_holder::<JSObject, Handle_2<JSObject>>(), self.isolate());
                // Use simple field loads for some well-known callback properties.
                // The method will only return true for absolute truths based on the
                // lookup start object maps.
                let mut field_index = FieldIndex::new();
                let mut fake_descriptor_index = InternalIndex::not_found();
                if Accessors::is_js_object_field_accessor(
                    self.isolate(),
                    map,
                    lookup.name(),
                    field_index.p(),
                    fake_descriptor_index.p(),
                ) {
                    // TODO(leszeks): Add magic value to handle accessor fields.
                    return MaybeObjectHandle::with_object(Handle::from_handle_smi(LoadHandler::load_field(
                        self.isolate(),
                        field_index,
                        fake_descriptor_index,
                    )));
                }
                if is_js_module_namespace_heap_object(holder.deref().base) {
                    let exports = <DirectHandle<ObjectHashTable>>::with_object(
                        cast::<JSModuleNamespace, JSObject, _, Handle_2<JSModuleNamespace>>(holder).module().exports(),
                        self.isolate(),
                    );
                    let entry = exports.find_entry_read_only_roots::<DirectHandle<Object, Handle<Object>>, { ENTRY_SIZE }, { ELEMENTS_START_INDEX }, { ObjectHashTableShapeBase::MATCH_NEEDS_HOLE_CHECK }, ObjectHashTableShapeBase>(roots, DirectHandle::<Object, Handle<Object>>::from_direct_handle_name(lookup.name()), Smi::to_int(Object::get_hash(TaggedObject::from_tagged_impl(lookup.name().deref().base.base))));
                    // We found the accessor, so the entry must exist.
                    check!(entry.is_found(), c"entry.is_found()");
                    let value_index =
                        ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::entry_to_value_index(entry);
                    let mut smi_handler = LoadHandler::load_module_export(self.isolate(), value_index);
                    if holder_is_lookup_start_object {
                        return MaybeObjectHandle::with_object(Handle::from_handle_smi(smi_handler));
                    }
                    return MaybeObjectHandle::with_object(Handle::from_handle(LoadHandler::load_from_prototype(
                        self.isolate(),
                        map,
                        DirectHandle::from_handle_js_object(holder),
                        smi_handler.deref_smi(),
                        MaybeObjectDirectHandle::new(),
                        MaybeObjectDirectHandle::new(),
                    )));
                }
                let accessors = LookupIterator::get_accessors(lookup.raw());
                if is_accessor_pair(accessors.deref_object()) {
                    let accessor_pair = cast::<AccessorPair, Object, _, DirectHandle<AccessorPair>>(accessors);
                    if lookup.try_lookup_cached_property_with_accessor(accessor_pair) {
                        rt::dcheck!(matches!(lookup.state(), LookupIteratorState::DATA));
                        return self.compute_handler(lookup);
                    }
                    let getter = Handle::<Object>::with_object_object(accessor_pair.getter(), self.isolate());
                    if !is_callable_js_function(getter.deref_object())
                        && !is_function_template_info(getter.deref_object())
                    {
                        return MaybeObjectHandle::with_object(Handle::from_handle_smi(LoadHandler::load_slow(
                            self.isolate(),
                        )));
                    }
                    self.set_accessor(getter);
                    if (is_function_template_info(getter.deref_object())
                        && cast::<FunctionTemplateInfo, Object, _, Tagged<FunctionTemplateInfo>>(getter.deref_object())
                            .break_at_entry(self.isolate()))
                        || (is_js_function(getter.deref_object())
                            && cast::<JSFunction, Object, _, Tagged<JSFunction>>(getter.deref_object())
                                .shared()
                                .break_at_entry(self.isolate()))
                    {
                        return MaybeObjectHandle::with_object(Handle::from_handle_smi(LoadHandler::load_slow(
                            self.isolate(),
                        )));
                    }
                    let mut smi_handler = Handle::<Smi>::new();
                    rt::local!(
                        CallOptimization,
                        call_optimization = CallOptimization::construct::<Isolate>(self.isolate(), getter)
                    );
                    if call_optimization.is_simple_api_call() {
                        let mut holder_lookup = HolderLookup::HolderNotFound;
                        let api_holder = <DirectHandle<JSObject>>::from_handle(
                            call_optimization.lookup_holder_of_expected_type(self.isolate(), map, holder_lookup.p()),
                        );
                        if !call_optimization.is_compatible_receiver_map(api_holder, holder, holder_lookup)
                            || !holder.has_fast_properties()
                        {
                            return MaybeObjectHandle::with_object(Handle::from_handle_smi(LoadHandler::load_slow(
                                self.isolate(),
                            )));
                        }
                        smi_handler = LoadHandler::load_api_getter(self.isolate());
                        let accessor_context = get_accessor_context(call_optimization, holder.map(), self.isolate());
                        return MaybeObjectHandle::with_object(Handle::from_handle(LoadHandler::load_from_prototype(
                            self.isolate(),
                            map,
                            DirectHandle::from_handle_js_object(holder),
                            smi_handler.deref_smi(),
                            MaybeObjectDirectHandle::weak(DirectHandle::from_direct_handle_function_template_info(
                                call_optimization.api_call_info(),
                            )),
                            MaybeObjectDirectHandle::weak(DirectHandle::from_direct_handle_native_context(
                                accessor_context,
                            )),
                        )));
                    }
                    if holder.has_fast_properties() {
                        rt::dcheck!(is_callable_js_function(getter.deref_object()));
                        if holder_is_lookup_start_object {
                            return MaybeObjectHandle::weak(Handle::from_handle(indirect_handle_with_isolate(
                                accessor_pair,
                                self.isolate(),
                            )));
                        }
                        return MaybeObjectHandle::with_object(Handle::from_handle(LoadHandler::load_from_prototype(
                            self.isolate(),
                            map,
                            DirectHandle::from_handle_js_object(holder),
                            LoadHandler::load_accessor_from_prototype(self.isolate()).deref_smi(),
                            MaybeObjectDirectHandle::weak(DirectHandle::from_handle(getter)),
                            MaybeObjectDirectHandle::new(),
                        )));
                    }
                    if is_js_global_object_heap_object(holder.deref().base) {
                        smi_handler = LoadHandler::load_global(self.isolate());
                        return MaybeObjectHandle::with_object(Handle::from_handle(LoadHandler::load_from_prototype(
                            self.isolate(),
                            map,
                            DirectHandle::from_handle_js_object(holder),
                            smi_handler.deref_smi(),
                            MaybeObjectDirectHandle::weak(
                                DirectHandle::<Object, Handle<Object>>::from_direct_handle_property_cell(
                                    lookup.get_property_cell(),
                                ),
                            ),
                            MaybeObjectDirectHandle::new(),
                        )));
                    }
                    smi_handler = LoadHandler::load_normal(
                        self.isolate(),
                        lookup.dictionary_entry(),
                        matches!(lookup.state(), LookupIteratorState::DATA),
                    );
                    if holder_is_lookup_start_object {
                        return MaybeObjectHandle::with_object(Handle::from_handle_smi(smi_handler));
                    }
                    return MaybeObjectHandle::with_object(Handle::from_handle(LoadHandler::load_from_prototype(
                        self.isolate(),
                        map,
                        DirectHandle::from_handle_js_object(holder),
                        smi_handler.deref_smi(),
                        MaybeObjectDirectHandle::new(),
                        MaybeObjectDirectHandle::new(),
                    )));
                }
                let info = cast::<AccessorInfo, Object, _, DirectHandle<AccessorInfo>>(accessors);
                if info.replace_on_access() {
                    self.set_slow_stub_reason(c"getter needs to be reconfigured to data property".p());
                    return MaybeObjectHandle::with_object(Handle::from_handle_smi(LoadHandler::load_slow(
                        self.isolate(),
                    )));
                }
                if !info.has_getter(self.isolate())
                    || !holder.has_fast_properties()
                    || (info.is_sloppy() && !is_js_receiver(receiver.deref_object()))
                {
                    return MaybeObjectHandle::with_object(Handle::from_handle_smi(LoadHandler::load_slow(
                        self.isolate(),
                    )));
                }
                let mut smi_handler =
                    LoadHandler::load_native_data_property(self.isolate(), lookup.get_accessor_index());
                if holder_is_lookup_start_object {
                    return MaybeObjectHandle::with_object(Handle::from_handle_smi(smi_handler));
                }
                MaybeObjectHandle::with_object(Handle::from_handle(LoadHandler::load_from_prototype(
                    self.isolate(),
                    map,
                    DirectHandle::from_handle_js_object(holder),
                    smi_handler.deref_smi(),
                    MaybeObjectDirectHandle::new(),
                    MaybeObjectDirectHandle::new(),
                )))
            }
            LookupIteratorState::DATA => {
                let holder = lookup.get_holder::<JSReceiver, Handle_2<JSReceiver>>();
                rt::dcheck!(matches!(lookup.property_details().kind(), PropertyKind::Data));
                let mut smi_handler = Handle::<Smi>::new();
                if lookup.is_element_with_object(holder.deref()) {
                    return MaybeObjectHandle::with_object(Handle::from_handle_smi(LoadHandler::load_slow(
                        self.isolate(),
                    )));
                }
                if lookup.is_dictionary_holder() {
                    if is_js_global_object_heap_object(holder.deref().base) {
                        smi_handler = LoadHandler::load_global(self.isolate());
                        return MaybeObjectHandle::with_object(Handle::from_handle(LoadHandler::load_from_prototype(
                            self.isolate(),
                            map,
                            holder,
                            smi_handler.deref_smi(),
                            MaybeObjectDirectHandle::weak(
                                DirectHandle::<Object, Handle<Object>>::from_direct_handle_property_cell(
                                    lookup.get_property_cell(),
                                ),
                            ),
                            MaybeObjectDirectHandle::new(),
                        )));
                    }
                    smi_handler = LoadHandler::load_normal(
                        self.isolate(),
                        lookup.dictionary_entry(),
                        matches!(lookup.state(), LookupIteratorState::DATA),
                    );
                    if holder_is_lookup_start_object {
                        return MaybeObjectHandle::with_object(Handle::from_handle_smi(smi_handler));
                    }
                } else {
                    rt::dcheck!(matches!(lookup.property_details().location(), PropertyLocation::Field));
                    // DCHECK(is_js_object(*holder));
                    let field = lookup.get_field_index();
                    let descriptor = lookup.get_field_descriptor_index();
                    smi_handler = LoadHandler::load_field(self.isolate(), field, descriptor);
                    if holder_is_lookup_start_object {
                        return MaybeObjectHandle::with_object(Handle::from_handle_smi(smi_handler));
                    }
                }
                if matches!(lookup.constness(), PropertyConstness::Const) && !holder_is_lookup_start_object {
                    rt::dcheck!(!!false || !lookup.is_dictionary_holder());
                    let mut value = DirectHandle::<Object, Handle<Object>>::from_handle(
                        LookupIterator::get_data_value(lookup.raw(), AllowAllocation::new(true)),
                    );
                    if is_thin_string(value.deref_object()) {
                        value = DirectHandle::<Object, Handle<Object>>::from_direct_handle_internalized_string(
                            direct_handle_tagged(
                                cast::<ThinString, Object, _, Tagged<ThinString>>(value.deref_object()).actual(),
                                self.isolate(),
                            ),
                        );
                    }
                    // Non internalized strings could turn into thin/cons strings
                    // when internalized. Weak references to thin/cons strings are
                    // not supported in the GC. If concurrent marking is running
                    // and the thin/cons string is marked but the actual string is
                    // not, then the weak reference could be missed.
                    if !is_string(value.deref_object())
                        || (is_string(value.deref_object()) && is_internalized_string(value.deref_object()))
                    {
                        let weak_value =
                            MaybeObjectDirectHandle::from_maybe_object_handle(if is_smi_object(value.deref_object()) {
                                MaybeObjectHandle::with_object_tagged(value.deref_object(), self.isolate())
                            } else {
                                MaybeObjectHandle::weak_tagged(value.deref_object(), self.isolate())
                            });
                        smi_handler = LoadHandler::load_constant_from_prototype(self.isolate());
                        return MaybeObjectHandle::with_object(Handle::from_handle(LoadHandler::load_from_prototype(
                            self.isolate(),
                            map,
                            holder,
                            smi_handler.deref_smi(),
                            weak_value,
                            MaybeObjectDirectHandle::new(),
                        )));
                    }
                }
                MaybeObjectHandle::with_object(Handle::from_handle(LoadHandler::load_from_prototype(
                    self.isolate(),
                    map,
                    holder,
                    smi_handler.deref_smi(),
                    MaybeObjectDirectHandle::new(),
                    MaybeObjectDirectHandle::new(),
                )))
            }
            LookupIteratorState::TYPED_ARRAY_INDEX_NOT_FOUND => {
                MaybeObjectHandle::with_object(Handle::from_handle_smi(LoadHandler::load_non_existent(self.isolate())))
            }
            LookupIteratorState::JSPROXY => {
                // Private names on JSProxy is currently not supported.
                if lookup.name().is_any_private() {
                    return MaybeObjectHandle::with_object(Handle::from_handle_smi(LoadHandler::load_slow(
                        self.isolate(),
                    )));
                }
                let slow_proxy_handler =
                    MaybeObjectHandle::with_object(Handle::from_handle_smi(LoadHandler::load_proxy(self.isolate())));
                if holder_is_lookup_start_object {
                    if !V8_FLAGS.fast_proxy_ic.to_value() || self.is_any_has() || lookup.is_element() {
                        return slow_proxy_handler;
                    }
                    // Try to install a fast proxy IC
                    let proxy = lookup.get_holder::<JSProxy, Handle_2<JSProxy>>();
                    let proxy_handler = DirectHandle::<Object, Handle<Object>>::with_object_object(
                        TaggedObject::from_tagged_impl(proxy.handler().base.base),
                        self.isolate(),
                    );
                    let proxy_target = DirectHandle::<Object, Handle<Object>>::with_object_object(
                        TaggedObject::from_tagged_impl(proxy.target().base.base),
                        self.isolate(),
                    );
                    if is_js_receiver(proxy_handler.deref_object()) && is_js_receiver(proxy_target.deref_object()) {
                        let js_proxy_handler = cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(proxy_handler);
                        let handler_map = <DirectHandle<Map>>::with_object(js_proxy_handler.map(), self.isolate());
                        let target = cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(proxy_target);
                        let target_map = <DirectHandle<Map>>::with_object(target.map(), self.isolate());
                        // We require the target object to be extensible (to avoid proxy
                        // consistency checks) and neither handler nor target to have special
                        // properties (such as interceptors or access checks).
                        if !target_map.is_extensible()
                            || target_map.is_dictionary_map()
                            || handler_map.is_dictionary_map()
                            || is_special_receiver_map(target_map.deref())
                            || is_special_receiver_map(handler_map.deref())
                        {
                            return slow_proxy_handler;
                        }
                        let name = lookup.get_name();
                        // Non configurable property on the target object requires more checks
                        // (e.g., the proxy must return a value compatible with the target
                        // object value). The fast case only supports cases where the check is
                        // not needed.
                        let mut has_non_configurable = false;
                        let descriptors = <DirectHandle<DescriptorArray>>::with_object(
                            target_map.instance_descriptors(),
                            self.isolate(),
                        );
                        let descriptor = descriptors.search_map(name.deref(), target_map.deref(), false);
                        if descriptor.is_found() {
                            let details = target_map.instance_descriptors().get_details(descriptor);
                            if !details.is_configurable() {
                                has_non_configurable = true;
                            }
                        }
                        if has_non_configurable {
                            return slow_proxy_handler;
                        }
                        // Finally, check if the get trap can be loaded as a fast property and
                        // if it is a JSFunction.
                        let get_string = <DirectHandle<String>>::from_handle_internalized_string(
                            self.isolate().factory().get_string(),
                        );
                        rt::local!(
                            it = LookupIterator::construct_with_lookup_start_object(
                                self.isolate(),
                                DirectHandle::from_direct_handle_js_receiver(js_proxy_handler),
                                DirectHandle::from_direct_handle(get_string),
                                DirectHandle::from_direct_handle_js_receiver(js_proxy_handler),
                                LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
                            )
                        );
                        if matches!(it.state(), LookupIteratorState::DATA)
                            && it.holder_is_receiver()
                            && js_proxy_handler.has_fast_properties()
                            && matches!(it.property_details().location(), PropertyLocation::Field)
                        {
                            let trap_method = DirectHandle::<Object, Handle<Object>>::from_handle(
                                LookupIterator::get_data_value(it.raw(), AllowAllocation::new(true)),
                            );
                            let get_smi_handler =
                                DirectHandle::<Smi, Handle<Smi>>::from_handle(LoadHandler::load_field(
                                    self.isolate(),
                                    it.get_field_index(),
                                    it.get_field_descriptor_index(),
                                ));
                            let mut trap = <DirectHandle<JSFunction>>::new();
                            if try_cast_direct_handle::<
                                _,
                                _,
                                _,
                                _,
                                TaggedObject,
                                CastTraitsImpl<JSFunction>,
                                CastTraitsJSFunction,
                                CastTraitsJSFunction,
                                (),
                                _,
                                _,
                            >(trap_method, trap.p())
                            {
                                if !trap.shared().is_class_constructor() {
                                    return MaybeObjectHandle::with_object(Handle::from_handle(
                                        LoadHandler::load_proxy_fast(
                                            self.isolate(),
                                            target_map,
                                            handler_map,
                                            get_smi_handler,
                                            DirectHandle::from_direct_handle_js_function(trap),
                                        ),
                                    ));
                                }
                            }
                        }
                    }
                    return slow_proxy_handler;
                }
                let holder_proxy = lookup.get_holder::<JSProxy, Handle_2<JSProxy>>();
                MaybeObjectHandle::with_object(Handle::from_handle(LoadHandler::load_from_prototype(
                    self.isolate(),
                    map,
                    DirectHandle::from_direct_handle_js_proxy(holder_proxy),
                    LoadHandler::load_proxy(self.isolate()).deref_smi(),
                    MaybeObjectDirectHandle::new(),
                    MaybeObjectDirectHandle::new(),
                )))
            }
            LookupIteratorState::MODULE_NAMESPACE
            | LookupIteratorState::WASM_OBJECT
            | LookupIteratorState::ACCESS_CHECK
            | LookupIteratorState::NOT_FOUND
            | LookupIteratorState::TRANSITION
            | LookupIteratorState::STRING_LOOKUP_START_OBJECT => unreachable!(),
        }
    }
}

impl KeyedLoadIC {
    pub unsafe fn get_keyed_access_load_mode_for(&self, receiver_map: DirectHandle<Map>) -> KeyedAccessLoadMode {
        let handler = self.nexus().find_handler_for_map(receiver_map);
        if handler.is_null() {
            return KeyedAccessLoadMode::InBounds;
        }
        LoadHandler::get_keyed_access_load_mode(handler.deref())
    }
}

/// Returns whether the load mode transition is allowed.
pub unsafe fn allowed_handler_change(old_mode: KeyedAccessLoadMode, new_mode: KeyedAccessLoadMode) -> bool {
    // Only allow transitions to allow OOB or allow converting a hole to
    // undefined.
    ((old_mode as i32 ^ generalize_keyed_access_load_mode(old_mode, new_mode) as i32) & 3) != 0
}

impl KeyedLoadIC {
    /// receiver is HeapObject because it could be a String or a JSObject
    pub unsafe fn update_load_element(&self, receiver: DirectHandle<HeapObject>, new_load_mode: KeyedAccessLoadMode) {
        if !self.can_update_element_ic() {
            return;
        }
        let receiver_map = Handle_2::with_object(receiver.map(), self.isolate());
        // DCHECK(receiver_map->instance_type() != JS_PRIMITIVE_WRAPPER_TYPE);  // Checked by caller.
        rt::object!(target_maps_and_handlers = MapsAndHandlers::construct(self.isolate()));
        self.nexus_mut().extract_maps_and_handlers(
            target_maps_and_handlers,
            Ptr::to(&mut rt::scoped(function_2::<*mut Handle_2<Map>, MaybeHandle<Map>>::new()).0),
        );
        if target_maps_and_handlers.empty() {
            let handler = DirectHandle::<Object, Handle<Object>>::from_handle(self.load_element_handler(
                DirectHandle::from_handle(receiver_map),
                new_load_mode,
                MaybeDirectHandle::new(),
            ));
            self.configure_vector_state_name_map(DirectHandle::new(), DirectHandle::from_handle(receiver_map), handler);
            return;
        }
        let range = target_maps_and_handlers.maps();
        for map in rt::values(range.begin(), range.end()) {
            if map.is_null() {
                continue;
            }
            if map.instance_type() == instance_types::JS_PRIMITIVE_WRAPPER_TYPE {
                self.set_slow_stub_reason(c"JSPrimitiveWrapper".p());
                return;
            }
            if map.instance_type() == instance_types::JS_PROXY_TYPE {
                self.set_slow_stub_reason(c"JSProxy".p());
                return;
            }
        }
        // The first time a receiver is seen that is a transitioned version of the
        // previous monomorphic receiver type, assume the new ElementsKind is the
        // monomorphic type. This benefits global arrays that only transition
        // once, and all call sites accessing them are faster if they remain
        // monomorphic. If this optimistic assumption is not true, the IC will
        // miss again and it will become polymorphic and support both the
        // untransitioned and transitioned maps.
        if matches!(self.state(), InlineCacheState::MONOMORPHIC) {
            if (is_js_object_heap_object(receiver.deref_heap_object())
                && is_more_general_elements_kind_transition(
                    target_maps_and_handlers.index(0).first.elements_kind(),
                    cast::<JSObject, HeapObject, _, DirectHandle<JSObject>>(receiver).get_elements_kind(),
                ))
                || is_wasm_object_heap_object(receiver.deref_heap_object())
            {
                let handler = DirectHandle::<Object, Handle<Object>>::from_handle(self.load_element_handler(
                    DirectHandle::from_handle(receiver_map),
                    new_load_mode,
                    MaybeDirectHandle::new(),
                ));
                self.configure_vector_state_name_map(
                    DirectHandle::new(),
                    DirectHandle::from_handle(receiver_map),
                    handler,
                );
                return;
            }
        }
        rt::dcheck!(!matches!(IC::state(self), InlineCacheState::GENERIC));
        // Determine the list of receiver maps that this call site has seen,
        // adding the map that was just encountered.
        let mut old_load_mode = KeyedAccessLoadMode::InBounds;
        if !add_one_receiver_map_if_missing(target_maps_and_handlers, receiver_map) {
            old_load_mode = self.get_keyed_access_load_mode_for(DirectHandle::from_handle(receiver_map));
            if !allowed_handler_change(old_load_mode, new_load_mode) {
                self.set_slow_stub_reason(c"same map added twice".p());
                return;
            }
        }
        // If the maximum number of receiver maps has been exceeded, use the generic
        // version of the IC.
        if target_maps_and_handlers.size() as i32 > V8_FLAGS.max_valid_polymorphic_map_count.to_value() {
            self.set_slow_stub_reason(c"max polymorph exceeded".p());
            return;
        }
        rt::object!(new_maps_and_handlers = MapsAndHandlers::construct(self.isolate()));
        new_maps_and_handlers.reserve(target_maps_and_handlers.size());
        let load_mode = generalize_keyed_access_load_mode(old_load_mode, new_load_mode);
        // Update the polymorphic handlers with load_mode.
        self.load_element_polymorphic_handlers(target_maps_and_handlers, new_maps_and_handlers, load_mode);
        if new_maps_and_handlers.empty() {
            let handler = DirectHandle::<Object, Handle<Object>>::from_handle(self.load_element_handler(
                DirectHandle::from_handle(receiver_map),
                new_load_mode,
                MaybeDirectHandle::new(),
            ));
            self.configure_vector_state_name_map(DirectHandle::new(), DirectHandle::from_handle(receiver_map), handler);
        } else if new_maps_and_handlers.size() == 1 {
            self.configure_vector_state_name_map_maybe_object_direct_handle(
                DirectHandle::new(),
                new_maps_and_handlers.index(0).first,
                Ptr::to(&mut new_maps_and_handlers.index(0).second),
            );
        } else {
            self.configure_vector_state_name(DirectHandle::new(), new_maps_and_handlers);
        }
    }
}

pub unsafe fn allow_convert_hole_element_to_undefined(isolate: Ptr<Isolate>, receiver_map: DirectHandle<Map>) -> bool {
    if is_js_typed_array_map(receiver_map.deref()) {
        // For JSTypedArray we never lookup elements in the prototype chain.
        return true;
    }
    // For other {receiver}s we need to check the "no elements" protector.
    if Protectors::is_no_elements_intact(isolate) {
        if is_string_map(receiver_map.deref()) {
            return true;
        }
        if is_js_object_map(receiver_map.deref()) {
            // For other JSObjects (including JSArrays) we can only continue if
            // the {receiver}s prototype is either the initial Object.prototype
            // or the initial Array.prototype, which are both guarded by the
            // "no elements" protector checked above.
            let receiver_prototype = receiver_map.prototype().base;
            if receiver_prototype.map().is_map_in_array_prototype_chain(isolate) {
                return true;
            }
        }
    }
    false
}

pub unsafe fn is_out_of_bounds_access(receiver: DirectHandle<Object, Handle<Object>>, index: usize) -> bool {
    let length: usize = if is_js_array(receiver.deref_object()) {
        rt::f64_to_usize(Object::number_value(
            cast::<JSArray, Object, _, Tagged<JSArray>>(receiver.deref_object()).length(),
        ))
    } else if is_js_typed_array(receiver.deref_object()) {
        cast::<JSTypedArray, Object, _, Tagged<JSTypedArray>>(receiver.deref_object()).get_length()
    } else if is_js_object(receiver.deref_object()) {
        *Ptr::to(&mut cast::<JSObject, Object, _, Tagged<JSObject>>(receiver.deref_object()).elements().ulength())
            .value_move() as usize
    } else if is_string(receiver.deref_object()) {
        cast::<String, Object, _, Tagged<String>>(receiver.deref_object()).length() as usize
    } else {
        return false;
    };
    index >= length
}

pub unsafe fn get_new_keyed_load_mode(
    isolate: Ptr<Isolate>,
    receiver: DirectHandle<HeapObject>,
    index: usize,
    is_found: bool,
    result: MaybeDirectHandle<Object>,
) -> KeyedAccessLoadMode {
    let receiver_map = <DirectHandle<Map>>::with_object(
        cast::<HeapObject, HeapObject, _, DirectHandle<HeapObject>>(receiver).map(),
        isolate,
    );
    if !allow_convert_hole_element_to_undefined(isolate, receiver_map) {
        return KeyedAccessLoadMode::InBounds;
    }
    // Always handle holes when the elements kind is HOLEY_ELEMENTS, since the
    // optimizer compilers can not benefit from this information to narrow the
    // type. That is, the load type will always just be a generic tagged value.
    // This avoid an IC miss if we see a hole.
    let elements_kind = receiver_map.elements_kind();
    let mut always_handle_holes = matches!(elements_kind, ElementsKind::HOLEY_ELEMENTS);
    // In bound access and did not read a hole.
    if is_found {
        // We can encode undefined in HOLEY_DOUBLE_ELEMENTS, so we always have to
        // check for those even if we found a value.
        if matches!(elements_kind, ElementsKind::HOLEY_DOUBLE_ELEMENTS) {
            let mut result_handle = DirectHandle::<Object, Handle<Object>>::new();
            if result.to_handle_direct_handle_ptr(result_handle.p()) {
                if is_direct_handle::<
                    _,
                    _,
                    TaggedObject,
                    CastTraitsImpl<Undefined>,
                    CastTraitsUndefined,
                    CastTraitsUndefined,
                    (),
                    _,
                    _,
                >(result_handle)
                {
                    always_handle_holes = true;
                }
            }
        }
        return if always_handle_holes { KeyedAccessLoadMode::HandleHoles } else { KeyedAccessLoadMode::InBounds };
    }
    // OOB access.
    let is_oob_access = is_out_of_bounds_access(
        DirectHandle::<Object, Handle<Object>>::from_direct_handle_heap_object(receiver),
        index,
    );
    if is_oob_access {
        return if always_handle_holes {
            KeyedAccessLoadMode::HandleOOBAndHoles
        } else {
            KeyedAccessLoadMode::HandleOOB
        };
    }
    // Read a hole.
    rt::dcheck!(!is_found && !is_oob_access);
    let handle_hole = is_holey_elements_kind(elements_kind);
    rt::dcheck!(!always_handle_holes || handle_hole);
    if handle_hole { KeyedAccessLoadMode::HandleHoles } else { KeyedAccessLoadMode::InBounds }
}

pub unsafe fn get_updated_load_mode_for_map(
    isolate: Ptr<Isolate>,
    map: DirectHandle<Map>,
    old_load_mode: KeyedAccessLoadMode,
    load_mode: KeyedAccessLoadMode,
) -> KeyedAccessLoadMode {
    // If we are not allowed to convert a hole to undefined, then we should not
    // handle OOB nor reading holes.
    if !allow_convert_hole_element_to_undefined(isolate, map) {
        return KeyedAccessLoadMode::InBounds;
    }
    // Check if the elements kind allow reading a hole.
    let allow_reading_hole_element = is_holey_elements_kind(map.elements_kind());
    let old_allow_oob = load_mode_handles_oob(old_load_mode);
    let old_allow_holes = load_mode_handles_holes(old_load_mode);
    let new_allow_oob = load_mode_handles_oob(load_mode);
    let new_allow_holes = load_mode_handles_holes(load_mode);
    let updated_allow_oob = old_allow_oob || new_allow_oob;
    let updated_allow_holes = allow_reading_hole_element && (old_allow_holes || new_allow_holes);
    create_keyed_access_load_mode(updated_allow_oob, updated_allow_holes)
}

impl KeyedLoadIC {
    pub unsafe fn load_element_handler(
        &self,
        receiver_map: DirectHandle<Map>,
        new_load_mode: KeyedAccessLoadMode,
        maybe_transition_target: MaybeDirectHandle<Map>,
    ) -> Handle<Object> {
        let instance_type = receiver_map.instance_type();
        if instance_type < instance_types::FIRST_NONSTRING_TYPE {
            if self.is_any_has() {
                return Handle::from_handle_smi(LoadHandler::load_slow(self.isolate()));
            }
            return Handle::from_handle_smi(LoadHandler::load_indexed_string(self.isolate(), new_load_mode));
        }
        if instance_type < instance_types::FIRST_JS_RECEIVER_TYPE {
            return Handle::from_handle_smi(LoadHandler::load_slow(self.isolate()));
        }
        if instance_type == instance_types::JS_PROXY_TYPE {
            return Handle::from_handle_smi(LoadHandler::load_proxy(self.isolate()));
        }
        if receiver_map.is_access_check_needed() {
            return Handle::from_handle_smi(LoadHandler::load_slow(self.isolate()));
        }
        // Has a getter interceptor, or is any has and has a query interceptor.
        if receiver_map.has_indexed_interceptor()
            && (receiver_map.get_indexed_interceptor().has_getter()
                || (self.is_any_has() && receiver_map.get_indexed_interceptor().has_query()))
            && !receiver_map.get_indexed_interceptor().non_masking()
        {
            // DCHECK(!receiver_map->is_access_check_needed());
            return Handle::from_handle::<Code>(if self.is_any_has() {
                self.isolate().builtins().code_handle(builtin::HasIndexedInterceptorIC)
            } else {
                self.isolate().builtins().code_handle(builtin::LoadIndexedInterceptorIC)
            });
        }
        if is_wasm_object(instance_type) {
            return Handle::from_handle_smi(LoadHandler::load_slow(self.isolate()));
        }
        let elements_kind = receiver_map.elements_kind();
        if is_sloppy_arguments_elements_kind(elements_kind) {
            return Handle::from_handle::<Code>(if self.is_any_has() {
                self.isolate().builtins().code_handle(builtin::KeyedHasIC_SloppyArguments)
            } else {
                self.isolate().builtins().code_handle(builtin::KeyedLoadIC_SloppyArguments)
            });
        }
        let is_js_array = instance_type == instance_types::JS_ARRAY_TYPE;
        if matches!(elements_kind, ElementsKind::DICTIONARY_ELEMENTS) {
            return Handle::from_handle_smi(LoadHandler::load_element(
                self.isolate(),
                elements_kind,
                is_js_array,
                new_load_mode,
            ));
        }
        rt::dcheck!(
            is_fast_elements_kind(elements_kind)
                || is_any_nonextensible_elements_kind(elements_kind)
                || is_typed_array_or_rab_gsab_typed_array_elements_kind(elements_kind)
        );
        rt::dcheck!(
            !load_mode_handles_holes(new_load_mode)
                || (is_holey_elements_kind(elements_kind)
                    && allow_convert_hole_element_to_undefined(IC::isolate(self), receiver_map))
        );
        let mut transition_target = <DirectHandle<Map>>::new();
        if is_js_array && maybe_transition_target.to_handle(transition_target.p()) {
            rt::dcheck!(is_fast_elements_kind(elements_kind));
            return Handle::from_handle_smi(LoadHandler::transition_and_load_element(
                self.isolate(),
                transition_target.elements_kind(),
                new_load_mode,
            ));
        }
        Handle::from_handle_smi(LoadHandler::load_element(self.isolate(), elements_kind, is_js_array, new_load_mode))
    }

    pub unsafe fn load_element_polymorphic_handlers(
        &self,
        old_maps_and_handlers: Ptr<MapsAndHandlers>,
        new_maps_and_handlers: Ptr<MapsAndHandlers>,
        new_load_mode: KeyedAccessLoadMode,
    ) {
        let begin = old_maps_and_handlers.begin();
        let end = old_maps_and_handlers.end();
        while begin.ne(end) {
            'next: {
                let pair { first: old_map, second: maybe_old_handler } = begin.deref();
                // Filter out deprecated maps to ensure their instances get migrated.
                if old_map.is_deprecated() {
                    break 'next;
                }
                let mut old_load_mode = KeyedAccessLoadMode::InBounds;
                if !maybe_old_handler.is_null() {
                    old_load_mode = LoadHandler::get_keyed_access_load_mode(maybe_old_handler.deref());
                }
                let tmap = old_map.find_elements_kind_transitioned_map(
                    self.isolate(),
                    span::from_value(old_maps_and_handlers.maps()),
                    ConcurrencyMode::Synchronous,
                );
                // Do not transition on load for simple map-change transitions (such as
                // PACKED_ELEMENTS -> HOLEY_ELEMENTS or SMI -> OBJECT), as they share the
                // same backing store representation and optimized code
                // (consolidate_element_load) consolidates them without transitioning.
                if !tmap.base.is_null()
                    && !is_simple_map_change_transition(old_map.elements_kind(), tmap.elements_kind())
                {
                    // Mark all stable receiver maps that have elements kind transition map
                    // among receiver_maps as unstable because the ICs and the optimizing
                    // compilers may perform an elements kind transition for this kind of
                    // receivers.
                    if old_map.is_stable() {
                        old_map.notify_leaf_map_layout_change(self.isolate());
                    }
                    new_maps_and_handlers.emplace_back(
                        old_map,
                        MaybeObjectDirectHandle::from_maybe_object_handle(MaybeObjectHandle::with_object(
                            self.load_element_handler(
                                old_map,
                                get_updated_load_mode_for_map(self.isolate(), old_map, old_load_mode, new_load_mode),
                                MaybeDirectHandle::from_handle::<Map, _>(handle::<_, Handle_2<Map>>(
                                    tmap,
                                    self.isolate(),
                                )),
                            ),
                        )),
                    );
                } else {
                    new_maps_and_handlers.emplace_back(
                        old_map,
                        MaybeObjectDirectHandle::from_maybe_object_handle(MaybeObjectHandle::with_object(
                            self.load_element_handler(
                                old_map,
                                get_updated_load_mode_for_map(self.isolate(), old_map, old_load_mode, new_load_mode),
                                MaybeDirectHandle::new(),
                            ),
                        )),
                    );
                }
            }
            begin.inc();
        }
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum KeyType {
    IntPtr,
    Name,
    Bailout,
}

/// The cases where IntPtr is returned must match what
/// CodeStubAssembler::try_to_intptr can handle!
pub unsafe fn try_convert_key(
    mut key: Handle<Object>,
    isolate: Ptr<Isolate>,
    index_out: Ptr<isize>,
    name_out: Ptr<Handle_2<Name>>,
) -> KeyType {
    let roots = ReadOnlyRoots::from_isolate(isolate);
    if key.deref_object().eq(roots.undefined_value().base.base.base) {
        *name_out.m() = Handle_2::from_handle(isolate.factory().undefined_string());
        return KeyType::Name;
    }
    if key.deref_object().eq(roots.null_value().base.base.base) {
        *name_out.m() = Handle_2::from_handle(isolate.factory().null_string());
        return KeyType::Name;
    }
    if key.deref_object().eq(roots.true_value().base.base.base) {
        *name_out.m() = Handle_2::from_handle(isolate.factory().true_string());
        return KeyType::Name;
    }
    if key.deref_object().eq(roots.false_value().base.base.base) {
        *name_out.m() = Handle_2::from_handle(isolate.factory().false_string());
        return KeyType::Name;
    }
    if is_smi_object(key.deref_object()) {
        *index_out.m() = Smi::to_int(key.deref_object()) as isize;
        return KeyType::IntPtr;
    }
    if is_heap_number(key.deref_object()) {
        let num = cast::<HeapNumber, Object, _, Tagged<HeapNumber>>(key.deref_object()).value();
        if !(num >= -MAX_SAFE_INTEGER) {
            return KeyType::Bailout;
        }
        if num > MAX_SAFE_INTEGER {
            return KeyType::Bailout;
        }
        *index_out.m() = rt::f64_to_isize(num);
        if *index_out as f64 != num {
            return KeyType::Bailout;
        }
        return KeyType::IntPtr;
    }
    if is_string(key.deref_object()) {
        key = Handle::<Object>::from_handle(
            isolate.factory().internalize_string_string(cast::<String, Object, _, _>(key)),
        );
        let mut maybe_array_index: u32 = 0;
        if cast::<String, Object, _, Tagged<String>>(key.deref_object()).as_array_index(maybe_array_index.p()) {
            if maybe_array_index <= 2147483647 {
                *index_out.m() = maybe_array_index as isize;
                return KeyType::IntPtr;
            }
            // {key} is a string representation of an array index beyond the range
            // that the IC could handle. Don't try to take the named-property path.
            return KeyType::Bailout;
        }
        *name_out.m() = Handle_2::from_handle(cast::<String, Object, _, Handle_2<String>>(key));
        return KeyType::Name;
    }
    if is_symbol(key.deref_object()) {
        *name_out.m() = Handle_2::from_handle(cast::<Symbol, Object, _, Handle_2<Symbol>>(key));
        return KeyType::Name;
    }
    KeyType::Bailout
}

pub unsafe fn int_ptr_key_to_size(index: isize, receiver: DirectHandle<HeapObject>, out: Ptr<usize>) -> bool {
    if index < 0 {
        if is_js_typed_array_heap_object(receiver.deref_heap_object()) {
            // For JSTypedArray receivers, we can support negative keys, which we
            // just map to a very large value. This is valid because all OOB accesses
            // (negative or positive) are handled the same way, and size_t::max is
            // guaranteed to be an OOB access.
            *out.m() = usize::MAX;
            return true;
        }
        return false;
    }
    if index > JSObject::MAX_ELEMENT_INDEX as isize && !is_js_typed_array_heap_object(receiver.deref_heap_object()) {
        return false;
    }
    *out.m() = index as usize;
    true
}

pub unsafe fn can_cache(receiver: DirectHandle<Object, Handle<Object>>, state: InlineCacheState) -> bool {
    if !V8_FLAGS.use_ic.to_value() || matches!(state, InlineCacheState::NO_FEEDBACK) {
        return false;
    }
    if !is_js_receiver(receiver.deref_object()) && !is_string(receiver.deref_object()) {
        return false;
    }
    !is_access_check_needed(receiver.deref_object()) && !is_js_primitive_wrapper(receiver.deref_object())
}

impl KeyedLoadIC {
    pub unsafe fn runtime_load(
        &self,
        object: DirectHandle<JSAny, Handle<JSAny>>,
        key: DirectHandle<Object, Handle<Object>>,
        is_found: Ptr<bool>,
    ) -> MaybeDirectHandle<Object> {
        let mut result = DirectHandle::<Object, Handle<Object>>::new();
        if self.is_keyed_load_ic() {
            assign_return_on_exception_6!(
                result.p(),
                Runtime::get_object_property(self.isolate(), object, key, DirectHandle::new(), is_found)
            );
        } else if !Runtime::has_property(self.isolate(), DirectHandle::from_direct_handle_js_any(object), key)
            .to_direct_handle_ptr(result.p())
        {
            rt::dcheck!(IC::isolate(self).has_exception());
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        MaybeDirectHandle::from_direct_handle_2(result)
    }

    pub unsafe fn load_name(
        &self,
        object: Handle<JSAny>,
        key: DirectHandle<Object, Handle<Object>>,
        name: Handle_2<Name>,
    ) -> MaybeDirectHandle<Object> {
        let mut load_handle = DirectHandle::<Object, Handle<Object>>::new();
        // DCHECK((isolate)->has_exception());
        assign_return_on_exception_6!(load_handle.p(), LoadIC::load(self, object, name, true, DirectHandle::new()));
        if self.vector_needs_update() {
            self.configure_vector_state(InlineCacheState::MEGAMORPHIC, key);
            self.trace_ic(c"LoadIC".p(), key);
        }
        // DCHECK(!load_handle.is_null());
        MaybeDirectHandle::from_direct_handle_2(load_handle)
    }

    pub unsafe fn load(&self, object: Handle<JSAny>, key: Handle<Object>) -> MaybeDirectHandle<Object> {
        if migrate_deprecated(self.isolate(), DirectHandle::from_handle_js_any(object)) {
            return self.runtime_load(DirectHandle::from_handle(object), DirectHandle::from_handle(key), Ptr::null());
        }
        let mut maybe_index: isize = 0;
        let mut maybe_name = Handle_2::<Name>::new();
        let key_type = try_convert_key(key, self.isolate(), maybe_index.p(), maybe_name.p());
        if matches!(key_type, KeyType::Name) {
            return self.load_name(object, DirectHandle::from_handle(key), maybe_name);
        }
        let mut is_found = false;
        let result = self.runtime_load(DirectHandle::from_handle(object), DirectHandle::from_handle(key), is_found.p());
        let mut index: usize = 0;
        if matches!(key_type, KeyType::IntPtr)
            && can_cache(DirectHandle::from_handle_js_any(object), self.state())
            && int_ptr_key_to_size(
                maybe_index,
                DirectHandle::from_handle(cast::<HeapObject, JSAny, _, Handle_2<HeapObject>>(object)),
                index.p(),
            )
        {
            let receiver =
                <DirectHandle<HeapObject>>::from_handle(cast::<HeapObject, JSAny, _, Handle_2<HeapObject>>(object));
            let load_mode = get_new_keyed_load_mode(self.isolate(), receiver, index, is_found, result);
            self.update_load_element(receiver, load_mode);
            if self.is_vector_set() {
                self.trace_ic(c"LoadIC".p(), DirectHandle::from_handle(key));
            }
        }
        if self.vector_needs_update() {
            self.configure_vector_state(InlineCacheState::MEGAMORPHIC, DirectHandle::from_handle(key));
            self.trace_ic(c"LoadIC".p(), DirectHandle::from_handle(key));
        }
        result
    }
}

impl StoreIC {
    pub unsafe fn lookup_for_write(
        &self,
        it: Ptr<LookupIterator>,
        value: DirectHandle<Object, Handle<Object>>,
        store_origin: StoreOrigin,
    ) -> bool {
        // Disable ICs for non-JSObjects for now.
        let object = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_any(it.get_receiver());
        if is_js_proxy(object.deref_object()) {
            return true;
        }
        if !is_js_object(object.deref_object()) && !heap_object::is_wasm_object(object.deref_object()) {
            return false;
        }
        let mut receiver = cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(object);
        // DCHECK(!receiver->map()->is_deprecated());
        loop {
            'next: {
                match it.state() {
                    LookupIteratorState::TRANSITION => {
                        unreachable!();
                    }
                    LookupIteratorState::WASM_OBJECT => {
                        // Continue to the prototype, if present.
                    }
                    LookupIteratorState::JSPROXY => return true,
                    LookupIteratorState::MODULE_NAMESPACE => return false,
                    LookupIteratorState::INTERCEPTOR => {
                        let holder = it.get_holder::<JSObject, Handle_2<JSObject>>();
                        let info = holder.get_named_interceptor();
                        if it.holder_is_receiver_or_hidden_prototype() || info.has_getter() || info.has_query() {
                            return true;
                        }
                    }
                    LookupIteratorState::ACCESS_CHECK => {
                        // ICs only support access checks on the lookup start object (when it
                        // is a global proxy), not on objects in the prototype chain.
                        if it
                            .get_holder::<JSObject, Handle_2<JSObject>>()
                            .is_identical_to_direct_handle_2(it.lookup_start_object())
                            && !is_access_check_needed_heap_object(
                                it.get_holder::<JSObject, Handle_2<JSObject>>().deref().base,
                            )
                        {
                            break 'next;
                        }
                        return false;
                    }
                    LookupIteratorState::ACCESSOR => return !it.is_read_only(),
                    LookupIteratorState::TYPED_ARRAY_INDEX_NOT_FOUND => return false,
                    LookupIteratorState::DATA => {
                        if it.is_read_only() {
                            return false;
                        }
                        if self.is_any_define_own() && it.property_attributes() != NONE {
                            // IC doesn't support reconfiguration of property attributes,
                            // so just bail out to the slow handler.
                            return false;
                        }
                        let holder = it.get_holder::<JSObject, Handle_2<JSObject>>();
                        if receiver.is_identical_to_direct_handle(holder) {
                            it.prepare_for_data_property(value);
                            // The previous receiver map might just have been deprecated,
                            // so reload it.
                            self.update_lookup_start_object_map(DirectHandle::from_direct_handle_js_receiver(receiver));
                            return true;
                        }
                        // Receiver != holder.
                        if is_js_global_proxy_heap_object(receiver.deref().base) {
                            rt::local!(
                                iter = PrototypeIterator::construct(
                                    self.isolate(),
                                    receiver,
                                    WhereToStart::StartAtPrototype,
                                    WhereToEnd::END_AT_NULL
                                )
                            );
                            return it.get_holder::<Object, Handle<Object>>().is_identical_to_direct_handle(
                                PrototypeIterator::get_current_with_iterator::<JSPrototype, Handle<JSPrototype>>(iter),
                            );
                        }
                        if it.holder_is_receiver_or_hidden_prototype() {
                            return false;
                        }
                        if it.extending_non_extensible(receiver) {
                            return false;
                        }
                        let rec = cast::<Union<JSObject, JSProxy>, JSReceiver, _, DirectHandleJSObject>(receiver);
                        it.prepare_transition_to_data_property(rec, value, NONE, store_origin);
                        return it.is_cacheable_transition();
                    }
                    LookupIteratorState::STRING_LOOKUP_START_OBJECT => {
                        unreachable!();
                    }
                    LookupIteratorState::NOT_FOUND => {
                        // If we are in StoreGlobal then check if we should throw on
                        // non-existent properties.
                        // TODO(ishell): make store global ic kind reliable, currently it is
                        // not if the feedback vector is not available.
                        if self.is_store_global_ic()
                            && matches!(
                                get_should_throw(it.isolate(), nothing::<ShouldThrow>()),
                                ShouldThrow::ThrowOnError
                            )
                        {
                            // ICs typically does the store in two steps: prepare receiver for the
                            // transition followed by the actual store. For global objects we
                            // create a property cell when preparing for transition and install
                            // this cell in the handler. In strict mode, we throw and never
                            // initialize this property cell. The IC handler assumes that the
                            // property cell it is holding is for a property that is existing.
                            // This case violates this assumption. If we happen to invalidate this
                            // property cell later, it leads to incorrect behaviour. For now just
                            // use a slow stub and don't install the property cell for these
                            // cases. Hopefully these cases are not frequent enough to impact
                            // performance.
                            //
                            // TODO(mythria): If we find this to be happening often, we could
                            // install a new kind of handler for non-existent properties. These
                            // handlers can then miss to runtime if the value is not hole (i.e.
                            // cell got invalidated) and handle these stores correctly.
                            return false;
                        }
                        receiver = it.get_store_target::<JSReceiver, Handle_2<JSReceiver>>();
                        if it.extending_non_extensible(receiver) {
                            return false;
                        }
                        let rec = cast::<Union<JSObject, JSProxy>, JSReceiver, _, DirectHandleJSObject>(receiver);
                        it.prepare_transition_to_data_property(rec, value, NONE, store_origin);
                        return it.is_cacheable_transition();
                    }
                }
            }
            it.next();
        }
    }
}

impl StoreGlobalIC {
    pub unsafe fn store(
        &self,
        name: Handle_2<Name>,
        value: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Object> {
        // DCHECK(IsString(*name));
        // Look up in script context table.
        let str_name = <DirectHandle<String>>::from_handle(cast::<String, Name, _, Handle_2<String>>(name));
        let global = self.isolate().global_object();
        let script_contexts = <DirectHandle<ScriptContextTable>>::with_object(
            global.native_context().script_context_table(),
            self.isolate(),
        );
        let mut lookup_result = rt::room!(VariableLookupResult);
        if script_contexts.lookup(str_name, lookup_result.p()) {
            let script_context = script_contexts.get(lookup_result.context_index);
            if is_immutable_lexical_variable_mode(lookup_result.mode) {
                throw_new_error_5!(self.isolate(), new_type_error(MessageTemplate::ConstAssign));
            }
            if script_context.is_element_tdz_hole(lookup_result.slot_index) {
                // Do not install stubs and stay pre-monomorphic for uninitialized
                // accesses.
                let isolate = self.isolate();
                isolate.throw(
                    TaggedObject::from_tagged_impl(
                        isolate
                            .factory()
                            .new_reference_error_with_args_name_handle(
                                MessageTemplate::AccessedUninitializedVariable,
                                name,
                            )
                            .deref()
                            .base
                            .base,
                    ),
                    Ptr::null(),
                    false,
                );
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            let use_ic = !matches!(self.state(), InlineCacheState::NO_FEEDBACK) && V8_FLAGS.use_ic.to_value();
            if use_ic {
                if !self.nexus_mut().configure_lexical_var_mode(
                    lookup_result.context_index,
                    lookup_result.slot_index,
                    is_immutable_lexical_variable_mode(lookup_result.mode),
                ) {
                    self.set_cache(
                        DirectHandle::from_handle(name),
                        Handle::from_handle_smi(StoreHandler::store_slow_isolate(
                            self.isolate(),
                            KeyedAccessStoreMode::InBounds,
                        )),
                    );
                }
                self.trace_ic(c"StoreGlobalIC".p(), DirectHandle::<Object, Handle<Object>>::from_handle_name(name));
            } else if matches!(self.state(), InlineCacheState::NO_FEEDBACK) {
                self.trace_ic(c"StoreGlobalIC".p(), DirectHandle::<Object, Handle<Object>>::from_handle_name(name));
            }
            Context::set_context(
                DirectHandle::from_handle(handle::<_, Handle_2<Context>>(script_context, self.isolate())),
                lookup_result.slot_index,
                value,
                self.isolate(),
            );
            return MaybeDirectHandle::from_direct_handle_2(value);
        }
        StoreIC::store(self, Handle::from_handle(global), name, value, StoreOrigin::Named)
    }
}

pub unsafe fn define_own_data_property(
    it: Ptr<LookupIterator>,
    original_state: LookupIteratorState,
    value: DirectHandle<JSAny, Handle<JSAny>>,
    should_throw: Maybe<ShouldThrow>,
    store_origin: StoreOrigin,
) -> Maybe<bool> {
    // It should not be possible to call define_own_data_property in a
    // contextual store (indicated by is_js_global_object()).
    // DCHECK(!is_js_global_object(*it->get_receiver()));
    // Handle special cases that can't be handled by
    // define_own_property_ignore_attributes first.
    match it.state() {
        LookupIteratorState::JSPROXY => {
            let mut new_desc = PropertyDescriptor::new();
            new_desc.set_value(value);
            new_desc.set_writable(true);
            new_desc.set_enumerable(true);
            new_desc.set_configurable(true);
            rt::dcheck!(matches!(original_state, LookupIteratorState::JSPROXY));
            // TODO(joyee): this will start the lookup again. Ideally we should
            // implement something that reuses the existing LookupIterator.
            return JSProxy::define_own_property(
                it.isolate(),
                it.get_holder::<JSProxy, Handle_2<JSProxy>>(),
                DirectHandle::from_direct_handle_name(it.get_name()),
                new_desc.p(),
                should_throw,
            );
        }
        LookupIteratorState::WASM_OBJECT => {
            return_failure!(
                it.isolate(),
                ShouldThrow::ThrowOnError,
                new_type_error(MessageTemplate::WasmObjectsAreOpaque)
            );
        }
        // When lazy feedback is disabled, the original state could be different
        // while the object is already prepared for TRANSITION.
        LookupIteratorState::TRANSITION => {
            match original_state {
                LookupIteratorState::MODULE_NAMESPACE
                | LookupIteratorState::JSPROXY
                | LookupIteratorState::WASM_OBJECT
                | LookupIteratorState::TRANSITION
                | LookupIteratorState::DATA
                | LookupIteratorState::INTERCEPTOR
                | LookupIteratorState::ACCESSOR
                | LookupIteratorState::TYPED_ARRAY_INDEX_NOT_FOUND
                | LookupIteratorState::STRING_LOOKUP_START_OBJECT => {
                    unreachable!();
                }
                // DCHECK(!is_access_check_needed(*it->get_holder<JSObject>()));
                LookupIteratorState::ACCESS_CHECK | LookupIteratorState::NOT_FOUND => {
                    return Object::add_data_property(
                        it,
                        DirectHandle::from_direct_handle_js_any(value),
                        NONE,
                        nothing::<ShouldThrow>(),
                        store_origin,
                        EnforceDefineSemantics::Define,
                    );
                }
            }
        }
        LookupIteratorState::MODULE_NAMESPACE
        | LookupIteratorState::ACCESS_CHECK
        | LookupIteratorState::NOT_FOUND
        | LookupIteratorState::DATA
        | LookupIteratorState::ACCESSOR
        | LookupIteratorState::INTERCEPTOR
        | LookupIteratorState::TYPED_ARRAY_INDEX_NOT_FOUND => {}
        LookupIteratorState::STRING_LOOKUP_START_OBJECT => {
            unreachable!();
        }
    }
    // We need to restart to handle interceptors properly.
    it.restart();
    JSObject::define_own_property_ignore_attributes_object(
        it,
        DirectHandle::from_direct_handle_js_any(value),
        NONE,
        should_throw,
        AccessorInfoHandling::DONT_FORCE_FIELD,
        EnforceDefineSemantics::Define,
        store_origin,
        MaybeDirectHandle::new(),
    )
}

impl StoreIC {
    pub unsafe fn store(
        &self,
        object: Handle<JSAny>,
        name: Handle_2<Name>,
        value: DirectHandle<Object, Handle<Object>>,
        store_origin: StoreOrigin,
    ) -> MaybeDirectHandle<Object> {
        // TODO(verwaest): Let set_property do the migration, since storing a property
        // might deprecate the current map again, if value does not fit.
        if migrate_deprecated(self.isolate(), DirectHandle::from_handle_js_any(object)) {
            // KeyedStoreIC should handle define_keyed_own_ic with deprecated maps directly
            // instead of reusing this method.
            rt::dcheck!(!IC::is_define_keyed_own_ic(self));
            // DCHECK(!name->is_any_private_name());
            rt::local!(key = PropertyKey::construct_handle(self.isolate(), name));
            if self.is_define_named_own_ic() {
                maybe_return_null!(JSReceiver::create_data_property_js_any(
                    self.isolate(),
                    DirectHandle::from_handle(object),
                    *key,
                    value,
                    nothing::<ShouldThrow>()
                ));
            } else {
                rt::local!(
                    it = LookupIterator::construct_with_key(
                        self.isolate(),
                        DirectHandle::from_handle(object),
                        *key,
                        LookupIteratorConfiguration::DEFAULT
                    )
                );
                maybe_return_null!(Object::set_property(it, value, StoreOrigin::Named, nothing::<ShouldThrow>()));
            }
            return MaybeDirectHandle::from_direct_handle_2(value);
        }
        let mut use_ic = !matches!(self.state(), InlineCacheState::NO_FEEDBACK) && V8_FLAGS.use_ic.to_value();
        // If the object is undefined or null it's illegal to try to set any
        // properties on it; throw a type_error in that case.
        if is_null_or_undefined(object.deref().base) {
            if use_ic {
                self.update_lookup_start_object_map(DirectHandle::from_handle_js_any(object));
                self.set_cache(
                    DirectHandle::from_handle(name),
                    Handle::from_handle_smi(StoreHandler::store_slow_isolate(
                        self.isolate(),
                        KeyedAccessStoreMode::InBounds,
                    )),
                );
                self.trace_ic(c"StoreIC".p(), DirectHandle::<Object, Handle<Object>>::from_handle_name(name));
            }
            return self.type_error(
                MessageTemplate::NonObjectPropertyStoreWithProperty,
                Handle::from_handle(name),
                Handle::from_handle_js_any(object),
            );
        }
        JSObject::make_prototypes_fast(
            DirectHandle::from_handle_js_any(object),
            WhereToStart::StartAtPrototype,
            self.isolate(),
        );
        rt::local!(key = PropertyKey::construct_handle(self.isolate(), name));
        rt::local!(
            it = LookupIterator::construct_with_key(
                self.isolate(),
                DirectHandle::from_handle(object),
                *key,
                if self.is_any_define_own() {
                    LookupIteratorConfiguration::OWN
                } else {
                    LookupIteratorConfiguration::DEFAULT
                }
            )
        );
        if name.is_any_private() {
            if name.is_any_private_name() {
                rt::dcheck!(!IC::is_define_named_own_ic(self));
                let can_store = JSReceiver::check_private_name_store(it, self.is_define_keyed_own_ic());
                maybe_return_null!(can_store);
                if !can_store.from_just() {
                    return MaybeDirectHandle::from_handle::<Undefined, _>(self.isolate().factory().undefined_value());
                }
                // Restart the lookup iterator updated by check_private_name_store() for
                // update_caches() to handle access checks.
                if use_ic && is_access_check_needed(object.deref().base) {
                    it.restart();
                }
            }
            // IC handling of private fields/symbols stores on JSProxy is not
            // supported.
            if is_js_proxy(object.deref().base) {
                use_ic = false;
            }
        }
        // For is_any_define_own(), we can't simply do create_data_property below
        // because we need to check the attributes before update_caches updates
        // the state of the LookupIterator.
        let original_state = it.state();
        // We'll defer the check for JSProxy and objects with named interceptors,
        // because the defineProperty traps need to be called first if they are
        // present. We can also skip this for private names since they are not
        // bound by configurability or extensibility checks, and errors would've
        // been thrown if the private field already exists in the object.
        if self.is_any_define_own()
            && !name.is_any_private_name()
            && is_js_object(object.deref().base)
            && !cast::<JSObject, JSAny, _, Handle_2<JSObject>>(object).has_named_interceptor()
        {
            let can_define =
                JSObject::check_if_can_define_as_configurable(self.isolate(), it, value, nothing::<ShouldThrow>());
            maybe_return_null!(can_define);
            if !can_define.from_just() {
                return MaybeDirectHandle::from_handle::<Undefined, _>(self.isolate().factory().undefined_value());
            }
            // Restart the lookup iterator updated by check_if_can_define_as_configurable()
            // for update_caches() to handle access checks.
            if use_ic && is_access_check_needed(object.deref().base) {
                it.restart();
            }
        }
        if use_ic {
            self.update_caches(it, value, store_origin);
        } else if matches!(self.state(), InlineCacheState::NO_FEEDBACK) {
            // Tracing IC Stats for No Feedback State.
            if self.is_store_global_ic() {
                self.trace_ic(c"StoreGlobalIC".p(), DirectHandle::<Object, Handle<Object>>::from_handle_name(name));
            } else {
                self.trace_ic(c"StoreIC".p(), DirectHandle::<Object, Handle<Object>>::from_handle_name(name));
            }
        }
        // TODO(v8:12548): refactor DefinedNamedOwnIC and SetNamedIC as subclasses
        // of StoreIC so their logic doesn't get mixed here.
        // https://tc39.es/ecma262/#sec-definefield
        // https://tc39.es/ecma262/#sec-runtime-semantics-propertydefinitionevaluation
        // is_any_define_own() can be true when this method is reused by KeyedStoreIC.
        if self.is_any_define_own() {
            if name.is_any_private_name() {
                // We should define private fields without triggering traps or checking
                // extensibility.
                maybe_return_null!(JSReceiver::add_private_field(it, value, nothing::<ShouldThrow>()));
            } else if define_own_data_property(
                it,
                original_state,
                cast::<JSAny, Object, _, _>(value),
                nothing::<ShouldThrow>(),
                store_origin,
            )
            .is_empty()
            {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
        } else {
            // TODO(ishell): deduce should throw from IC kind once it's reliable,
            // currently it is not if the feedback vector is not available.
            maybe_return_null!(Object::set_property(it, value, store_origin, nothing::<ShouldThrow>()));
        }
        MaybeDirectHandle::from_direct_handle_2(value)
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Stub accessors.
    /// Update the inline cache and the global stub cache based on the
    /// lookup result.
    pub unsafe fn update_caches(
        &self,
        lookup: Ptr<LookupIterator>,
        value: DirectHandle<Object, Handle<Object>>,
        store_origin: StoreOrigin,
    ) {
        let handler: MaybeObjectHandle = if lookup.is_element()
            && !self.is_any_define_own()
            && is_js_object(lookup.get_receiver().deref().base)
            && may_have_typed_array_in_prototype_chain(
                self.isolate(),
                cast::<JSObject, JSAny, _, _>(lookup.get_receiver()),
            ) {
            // Make sure we don't handle this in IC if there's any JSTypedArray in
            // the {receiver}'s prototype chain, since that prototype is going to
            // swallow all stores that are out-of-bounds for said prototype, and we
            // just let the runtime deal with the complexity of this.
            self.set_slow_stub_reason(c"typed array in the prototype chain".p());
            MaybeObjectHandle::with_object(Handle::from_handle_smi(StoreHandler::store_slow_isolate(
                self.isolate(),
                KeyedAccessStoreMode::InBounds,
            )))
        } else if self.lookup_for_write(lookup, value, store_origin) {
            if self.is_store_global_ic() {
                if matches!(lookup.state(), LookupIteratorState::DATA)
                    && lookup
                        .get_receiver()
                        .is_identical_to_direct_handle(lookup.get_holder::<Object, Handle<Object>>())
                {
                    // DCHECK(is_js_global_object(*lookup->get_receiver()));
                    // Now update the cell in the feedback vector.
                    self.nexus_mut().configure_property_cell_mode(lookup.get_property_cell());
                    self.trace_ic(c"StoreGlobalIC".p(), DirectHandle::from_direct_handle_name(lookup.get_name()));
                    return;
                }
                // See comment in LoadIC::update_caches: own DATA properties above use
                // PropertyCell on the JSGlobalObject directly, whereas other handlers
                // (e.g. prototype accessors) substitute global_proxy as the receiver,
                // which may have been rebound to a cross-origin context upon detachment.
                if cast::<JSGlobalObject, JSAny, _, Tagged<JSGlobalObject>>(lookup.get_receiver().deref()).is_detached()
                {
                    self.set_slow_stub_reason(c"detached global object".p());
                    self.set_cache(
                        lookup.get_name(),
                        Handle::from_handle_smi(StoreHandler::store_slow_isolate(
                            self.isolate(),
                            KeyedAccessStoreMode::InBounds,
                        )),
                    );
                    self.trace_ic(c"StoreGlobalIC".p(), DirectHandle::from_direct_handle_name(lookup.get_name()));
                    return;
                }
            }
            self.compute_handler(lookup)
        } else {
            self.set_slow_stub_reason(c"LookupForWrite said 'false'".p());
            MaybeObjectHandle::with_object(Handle::from_handle_smi(StoreHandler::store_slow_isolate(
                self.isolate(),
                KeyedAccessStoreMode::InBounds,
            )))
        };
        // Can't use {lookup->name()} because the LookupIterator might be in
        // "elements" mode for keys that are strings representing integers above
        // JSArray::kMaxIndex.
        self.set_cache_maybe_object_handle(lookup.get_name(), handler.p());
        self.trace_ic(c"StoreIC".p(), DirectHandle::from_direct_handle_name(lookup.get_name()));
    }

    pub unsafe fn compute_handler(&self, lookup: Ptr<LookupIterator>) -> MaybeObjectHandle {
        match lookup.state() {
            LookupIteratorState::TRANSITION => {
                let store_target = lookup.get_store_target::<JSObject, Handle_2<JSObject>>();
                if is_js_global_object_heap_object(store_target.deref().base) {
                    if self.is_define_keyed_own_ic() {
                        return MaybeObjectHandle::with_object(Handle::from_handle_smi(
                            StoreHandler::store_slow_isolate(self.isolate(), KeyedAccessStoreMode::InBounds),
                        ));
                    }
                    let smi_handler = StoreHandler::store_global_proxy(self.isolate());
                    let handler = StoreHandler::store_through_prototype(
                        self.isolate(),
                        DirectHandle::from_handle(self.lookup_start_object_map()),
                        DirectHandle::from_direct_handle_js_object(store_target),
                        smi_handler.deref_smi(),
                        MaybeObjectDirectHandle::weak(
                            DirectHandle::<Object, Handle<Object>>::from_direct_handle_property_cell(
                                lookup.transition_cell(),
                            ),
                        ),
                        MaybeObjectDirectHandle::new(),
                    );
                    return MaybeObjectHandle::with_object(handler);
                }
                // Dictionary-to-fast transitions are not expected and not supported.
                // DCHECK_IMPLIES(!lookup->transition_map()->is_dictionary_map(),
                //     !lookup_start_object_map()->is_dictionary_map());
                rt::dcheck!(lookup.is_cacheable_transition());
                if self.is_any_define_own() {
                    return StoreHandler::store_own_transition(
                        self.isolate(),
                        indirect_handle_with_isolate(lookup.transition_map(), self.isolate()),
                    );
                }
                StoreHandler::store_transition(
                    self.isolate(),
                    indirect_handle_with_isolate(lookup.transition_map(), self.isolate()),
                )
            }
            LookupIteratorState::INTERCEPTOR => {
                let holder = lookup.get_holder::<JSObject, Handle_2<JSObject>>();
                let info = <DirectHandle<InterceptorInfo>>::with_object(holder.get_named_interceptor(), self.isolate());
                if lookup.holder_is_receiver_or_hidden_prototype() {
                    // TODO(ishell): make store global ic kind reliable, currently it is
                    // not if the feedback vector is not available.
                    if self.is_store_global_ic()
                        && matches!(
                            get_should_throw(self.isolate(), nothing::<ShouldThrow>()),
                            ShouldThrow::ThrowOnError
                        )
                    {
                        // DCHECK(is_js_global_object(*lookup->get_holder<Object>()));
                        // This is a contextual store to an interceptor object. Use slow
                        // handler because before calling the setter callback we need to
                        // check whether the property exists. See
                        // https://tc39.es/ecma262/#sec-object-environment-records-setmutablebinding-n-v-s
                        let smi_handler =
                            StoreHandler::store_slow_isolate(self.isolate(), KeyedAccessStoreMode::InBounds);
                        return MaybeObjectHandle::with_object(Handle::from_handle_smi(smi_handler));
                    }
                    if info.has_setter() && !self.is_any_define_own() {
                        info.non_masking();
                        // We use complex data handler in order to cache the holder and
                        // interceptor info while also being able to use validity cell
                        // guarding against prototype chain modifications necessary for
                        // non-masking interceptors.
                        let handler = StoreHandler::store_interceptor_holder_is_receiver(
                            self.isolate(),
                            DirectHandle::from_handle(self.lookup_start_object_map()),
                            info,
                        );
                        return MaybeObjectHandle::with_object(Handle::from_handle(handler));
                    }
                    let smi_handler = StoreHandler::store_slow_isolate(self.isolate(), KeyedAccessStoreMode::InBounds);
                    return MaybeObjectHandle::with_object(Handle::from_handle_smi(smi_handler));
                }
                // If the interceptor is a getter/query interceptor on the prototype
                // chain, return an invalidatable slow handler so it can turn fast
                // if the interceptor is masked by a regular property later.
                // Note, that in this case we don't need to call the setter callback
                // at all, we just need to query the interceptor to ensure that the
                // property does not exist or it's writable.
                // TODO(ishell): consider creating an appropriate simple store handler
                // instead of Slow when possible.
                // DCHECK(info->has_getter() || info->has_query());
                let holder_for_api = <DirectHandle<JSObject>>::with_object(lookup.get_holder_for_api(), self.isolate());
                let smi_handler = StoreHandler::store_slow(KeyedAccessStoreMode::InBounds);
                let handler = StoreHandler::store_through_prototype(
                    self.isolate(),
                    DirectHandle::from_handle(self.lookup_start_object_map()),
                    DirectHandle::from_direct_handle_js_object(holder_for_api),
                    smi_handler,
                    MaybeObjectDirectHandle::new(),
                    MaybeObjectDirectHandle::new(),
                );
                MaybeObjectHandle::with_object(handler)
            }
            LookupIteratorState::ACCESSOR => {
                // This is currently guaranteed by checks in StoreIC::Store.
                let receiver = cast::<JSReceiver, JSAny, _, DirectHandle<JSReceiver>>(lookup.get_receiver());
                let holder =
                    indirect_handle_with_isolate(lookup.get_holder::<JSObject, Handle_2<JSObject>>(), self.isolate());
                // DCHECK(!is_access_check_needed(*receiver) || lookup->name()->is_any_private());
                if self.is_any_define_own() {
                    self.set_slow_stub_reason(c"define own with existing accessor".p());
                    return MaybeObjectHandle::with_object(Handle::from_handle_smi(StoreHandler::store_slow_isolate(
                        self.isolate(),
                        KeyedAccessStoreMode::InBounds,
                    )));
                }
                if !holder.has_fast_properties() {
                    self.set_slow_stub_reason(c"accessor on slow map".p());
                    return MaybeObjectHandle::with_object(Handle::from_handle_smi(StoreHandler::store_slow_isolate(
                        self.isolate(),
                        KeyedAccessStoreMode::InBounds,
                    )));
                }
                let accessors = LookupIterator::get_accessors(lookup.raw());
                if is_accessor_info(accessors.deref_object()) {
                    let info = cast::<AccessorInfo, Object, _, DirectHandle<AccessorInfo>>(accessors);
                    if !info.has_setter(self.isolate()) {
                        self.set_slow_stub_reason(c"setter == kNullAddress".p());
                        return MaybeObjectHandle::with_object(Handle::from_handle_smi(
                            StoreHandler::store_slow_isolate(self.isolate(), KeyedAccessStoreMode::InBounds),
                        ));
                    }
                    if !lookup.holder_is_receiver_or_hidden_prototype() {
                        self.set_slow_stub_reason(c"native data property in prototype chain".p());
                        return MaybeObjectHandle::with_object(Handle::from_handle_smi(
                            StoreHandler::store_slow_isolate(self.isolate(), KeyedAccessStoreMode::InBounds),
                        ));
                    }
                    let smi_handler =
                        StoreHandler::store_native_data_property(self.isolate(), lookup.get_accessor_index());
                    if receiver.is_identical_to(holder) {
                        return MaybeObjectHandle::with_object(Handle::from_handle_smi(smi_handler));
                    }
                    return MaybeObjectHandle::with_object(StoreHandler::store_through_prototype(
                        self.isolate(),
                        DirectHandle::from_handle(self.lookup_start_object_map()),
                        DirectHandle::from_handle_js_object(holder),
                        smi_handler.deref_smi(),
                        MaybeObjectDirectHandle::new(),
                        MaybeObjectDirectHandle::new(),
                    ));
                } else if is_accessor_pair(accessors.deref_object()) {
                    let accessor_pair = cast::<AccessorPair, Object, _, DirectHandle<AccessorPair>>(accessors);
                    let setter = Handle::<Object>::with_object_object(accessor_pair.setter(), self.isolate());
                    if !is_callable_js_function(setter.deref_object())
                        && !is_function_template_info(setter.deref_object())
                    {
                        self.set_slow_stub_reason(c"setter not a function".p());
                        return MaybeObjectHandle::with_object(Handle::from_handle_smi(
                            StoreHandler::store_slow_isolate(self.isolate(), KeyedAccessStoreMode::InBounds),
                        ));
                    }
                    if (is_function_template_info(setter.deref_object())
                        && cast::<FunctionTemplateInfo, Object, _, Tagged<FunctionTemplateInfo>>(setter.deref_object())
                            .break_at_entry(self.isolate()))
                        || (is_js_function(setter.deref_object())
                            && cast::<JSFunction, Object, _, Tagged<JSFunction>>(setter.deref_object())
                                .shared()
                                .break_at_entry(self.isolate()))
                    {
                        return MaybeObjectHandle::with_object(Handle::from_handle_smi(
                            StoreHandler::store_slow_isolate(self.isolate(), KeyedAccessStoreMode::InBounds),
                        ));
                    }
                    rt::local!(
                        CallOptimization,
                        call_optimization = CallOptimization::construct::<Isolate>(self.isolate(), setter)
                    );
                    if call_optimization.is_simple_api_call() {
                        let mut holder_lookup = HolderLookup::HolderNotFound;
                        let api_holder =
                            <DirectHandle<JSObject>>::from_handle(call_optimization.lookup_holder_of_expected_type(
                                self.isolate(),
                                DirectHandle::from_handle(self.lookup_start_object_map()),
                                holder_lookup.p(),
                            ));
                        if call_optimization.is_compatible_receiver_map(api_holder, holder, holder_lookup) {
                            let smi_handler = StoreHandler::store_api_setter(self.isolate());
                            let accessor_context =
                                get_accessor_context(call_optimization, holder.map(), self.isolate());
                            return MaybeObjectHandle::with_object(StoreHandler::store_through_prototype(
                                self.isolate(),
                                DirectHandle::from_handle(self.lookup_start_object_map()),
                                DirectHandle::from_handle_js_object(holder),
                                smi_handler.deref_smi(),
                                MaybeObjectDirectHandle::weak(DirectHandle::from_direct_handle_function_template_info(
                                    call_optimization.api_call_info(),
                                )),
                                MaybeObjectDirectHandle::weak(DirectHandle::from_direct_handle_native_context(
                                    accessor_context,
                                )),
                            ));
                        }
                        self.set_slow_stub_reason(c"incompatible receiver".p());
                        return MaybeObjectHandle::with_object(Handle::from_handle_smi(
                            StoreHandler::store_slow_isolate(self.isolate(), KeyedAccessStoreMode::InBounds),
                        ));
                    } else if is_function_template_info(setter.deref_object()) {
                        self.set_slow_stub_reason(c"setter non-simple template".p());
                        return MaybeObjectHandle::with_object(Handle::from_handle_smi(
                            StoreHandler::store_slow_isolate(self.isolate(), KeyedAccessStoreMode::InBounds),
                        ));
                    }
                    rt::dcheck!(is_callable_js_function(setter.deref_object()));
                    if receiver.is_identical_to(holder) {
                        return MaybeObjectHandle::weak(Handle::from_handle(indirect_handle_with_isolate(
                            accessor_pair,
                            self.isolate(),
                        )));
                    }
                    return MaybeObjectHandle::with_object(StoreHandler::store_through_prototype(
                        self.isolate(),
                        DirectHandle::from_handle(self.lookup_start_object_map()),
                        DirectHandle::from_handle_js_object(holder),
                        StoreHandler::store_accessor_from_prototype(self.isolate()).deref_smi(),
                        MaybeObjectDirectHandle::weak(DirectHandle::from_handle(setter)),
                        MaybeObjectDirectHandle::new(),
                    ));
                }
                MaybeObjectHandle::with_object(Handle::from_handle_smi(StoreHandler::store_slow_isolate(
                    self.isolate(),
                    KeyedAccessStoreMode::InBounds,
                )))
            }
            LookupIteratorState::DATA => {
                // This is currently guaranteed by checks in StoreIC::Store.
                let holder = lookup.get_holder::<JSObject, Handle_2<JSObject>>();
                // DCHECK(!is_access_check_needed(*receiver) || lookup->name()->is_any_private());
                rt::dcheck!(matches!(lookup.property_details().kind(), PropertyKind::Data));
                // -------------- Elements (for TypedArrays) -------------
                if lookup.is_element_with_object(Tagged::from_tagged(holder.deref())) {
                    return MaybeObjectHandle::with_object(Handle::from_handle_smi(StoreHandler::store_slow_isolate(
                        self.isolate(),
                        KeyedAccessStoreMode::InBounds,
                    )));
                }
                if lookup.is_dictionary_holder() {
                    if is_js_global_object_heap_object(holder.deref().base) {
                        rt::dcheck!(!IC::is_store_global_ic(self));
                        // DCHECK(is_js_global_proxy(*receiver));
                        if self.is_any_define_own() {
                            return MaybeObjectHandle::with_object(Handle::from_handle_smi(
                                StoreHandler::store_slow_isolate(self.isolate(), KeyedAccessStoreMode::InBounds),
                            ));
                        }
                        let smi_handler = StoreHandler::store_global_proxy(self.isolate());
                        let handler = StoreHandler::store_through_prototype(
                            self.isolate(),
                            DirectHandle::from_handle(self.lookup_start_object_map()),
                            DirectHandle::from_direct_handle_js_object(holder),
                            smi_handler.deref_smi(),
                            MaybeObjectDirectHandle::weak(
                                DirectHandle::<Object, Handle<Object>>::from_direct_handle_property_cell(
                                    lookup.get_property_cell(),
                                ),
                            ),
                            MaybeObjectDirectHandle::new(),
                        );
                        return MaybeObjectHandle::with_object(handler);
                    }
                    // DCHECK(holder.is_identical_to(receiver));
                    rt::dcheck!(!!false || matches!(lookup.constness(), PropertyConstness::Mutable));
                    let handler = StoreHandler::store_normal(self.isolate());
                    return MaybeObjectHandle::with_object(Handle::from_handle_smi(handler));
                }
                // -------------- Fields --------------
                if matches!(lookup.property_details().location(), PropertyLocation::Field) {
                    let descriptor = lookup.get_field_descriptor_index();
                    let index = lookup.get_field_index();
                    // The type of a field never becomes narrower.
                    let is_any_type = is_any(holder.map().instance_descriptors().get_field_type(descriptor));
                    return MaybeObjectHandle::with_object(Handle::from_handle_smi(
                        StoreHandler::store_field_internal_index(
                            self.isolate(),
                            descriptor,
                            index,
                            lookup.constness(),
                            lookup.representation(),
                            is_any_type,
                        ),
                    ));
                }
                // -------------- Constant properties --------------
                rt::dcheck!(matches!(lookup.property_details().location(), PropertyLocation::Descriptor));
                self.set_slow_stub_reason(c"constant property".p());
                MaybeObjectHandle::with_object(Handle::from_handle_smi(StoreHandler::store_slow_isolate(
                    self.isolate(),
                    KeyedAccessStoreMode::InBounds,
                )))
            }
            LookupIteratorState::JSPROXY => {
                let receiver = cast::<JSReceiver, JSAny, _, DirectHandle<JSReceiver>>(lookup.get_receiver());
                let holder =
                    indirect_handle_with_isolate(lookup.get_holder::<JSProxy, Handle_2<JSProxy>>(), self.isolate());
                // is_define_named_own_ic() is true when we are defining public fields on a
                // Proxy. is_define_keyed_own_ic() is true when we are defining computed
                // fields in a Proxy. In these cases use the slow stub to invoke the
                // define trap.
                if self.is_define_named_own_ic() || self.is_define_keyed_own_ic() {
                    return MaybeObjectHandle::with_object(Handle::from_handle_smi(StoreHandler::store_slow_isolate(
                        self.isolate(),
                        KeyedAccessStoreMode::InBounds,
                    )));
                }
                MaybeObjectHandle::with_object(StoreHandler::store_proxy_with_isolate_and_receiver_map(
                    self.isolate(),
                    DirectHandle::from_handle(self.lookup_start_object_map()),
                    holder,
                    receiver,
                ))
            }
            LookupIteratorState::MODULE_NAMESPACE
            | LookupIteratorState::TYPED_ARRAY_INDEX_NOT_FOUND
            | LookupIteratorState::ACCESS_CHECK
            | LookupIteratorState::NOT_FOUND
            | LookupIteratorState::WASM_OBJECT
            | LookupIteratorState::STRING_LOOKUP_START_OBJECT => unreachable!(),
        }
    }
}

impl KeyedStoreIC {
    pub unsafe fn update_store_element(
        &self,
        receiver_map: Handle_2<Map>,
        mut store_mode: KeyedAccessStoreMode,
        new_receiver_map: Handle_2<Map>,
    ) {
        if !self.can_update_element_ic() {
            return;
        }
        rt::object!(target_maps_and_handlers = MapsAndHandlers::construct(self.isolate()));
        self.nexus_mut().extract_maps_and_handlers(
            target_maps_and_handlers,
            Ptr::to(
                &mut rt::scoped::<function_2<*mut Handle_2<Map>, MaybeHandle<Map>>>(rt::function!(
                    move |map: *mut Handle_2<Map>| -> MaybeHandle<Map> {
                        let map = *map;
                        Map::try_update(self.isolate(), map)
                    }
                ))
                .0,
            ),
        );
        if target_maps_and_handlers.empty() {
            let mut monomorphic_map = <DirectHandle<Map>>::from_handle(receiver_map);
            // If we transitioned to a map that is a more general map than incoming
            // then use the new map.
            if self.is_transition_of_monomorphic_target(receiver_map.deref(), new_receiver_map.deref()) {
                monomorphic_map = <DirectHandle<Map>>::from_handle(new_receiver_map);
            }
            let handler = DirectHandle::<Object, Handle<Object>>::from_handle(self.store_element_handler(
                monomorphic_map,
                store_mode,
                MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            ));
            self.configure_vector_state_name_map(DirectHandle::new(), monomorphic_map, handler);
            return;
        }
        let range = target_maps_and_handlers.maps();
        for map in rt::values(range.begin(), range.end()) {
            if !map.is_null() && map.instance_type() == instance_types::JS_PRIMITIVE_WRAPPER_TYPE {
                rt::dcheck!(!IC::is_store_in_array_literal_ic(self));
                self.set_slow_stub_reason(c"JSPrimitiveWrapper".p());
                return;
            }
        }
        // There are several special cases where an IC that is MONOMORPHIC can still
        // transition to a different IC that handles a superset of the original IC.
        // Handle those here if the receiver map hasn't changed or it has transitioned
        // to a more general kind.
        let old_store_mode = self.get_keyed_access_store_mode();
        let previous_receiver_map = *target_maps_and_handlers.maps().index(0);
        if matches!(self.state(), InlineCacheState::MONOMORPHIC) {
            let transitioned_receiver_map = <DirectHandle<Map>>::from_handle(new_receiver_map);
            if self
                .is_transition_of_monomorphic_target(previous_receiver_map.deref(), transitioned_receiver_map.deref())
            {
                // If the "old" and "new" maps are in the same elements map family, or
                // if they at least come from the same origin for a transitioning store,
                // stay MONOMORPHIC and use the map for the most generic ElementsKind.
                let handler = DirectHandle::<Object, Handle<Object>>::from_handle(self.store_element_handler(
                    transitioned_receiver_map,
                    store_mode,
                    MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
                ));
                self.configure_vector_state_name_map(DirectHandle::new(), transitioned_receiver_map, handler);
                return;
            }
            // If there is no transition and if we have seen the same map earlier and
            // there is only a change in the store_mode we can still stay monomorphic.
            if receiver_map.base.is_identical_to(previous_receiver_map)
                && new_receiver_map.base.is_identical_to_handle_base(receiver_map.base)
                && store_mode_is_in_bounds(old_store_mode)
                && !store_mode_is_in_bounds(store_mode)
            {
                if is_js_array_map(receiver_map.deref()) && JSArray::may_have_read_only_length(receiver_map.deref()) {
                    self.set_slow_stub_reason(c"can't generalize store mode (potentially read-only length)".p());
                    return;
                }
                // A "normal" IC that handles stores can switch to a version that can
                // grow at the end of the array, handle OOB accesses or copy COW arrays
                // and still stay MONOMORPHIC.
                let handler = DirectHandle::<Object, Handle<Object>>::from_handle(self.store_element_handler(
                    DirectHandle::from_handle(receiver_map),
                    store_mode,
                    MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
                ));
                self.configure_vector_state_name_map(
                    DirectHandle::new(),
                    DirectHandle::from_handle(receiver_map),
                    handler,
                );
                return;
            }
        }
        rt::dcheck!(!matches!(IC::state(self), InlineCacheState::GENERIC));
        let mut map_added = add_one_receiver_map_if_missing(target_maps_and_handlers, receiver_map);
        if self.is_transition_of_monomorphic_target(receiver_map.deref(), new_receiver_map.deref()) {
            map_added |= add_one_receiver_map_if_missing(target_maps_and_handlers, new_receiver_map);
        }
        if !map_added {
            // If the miss wasn't due to an unseen map, a polymorphic stub
            // won't help, use the megamorphic stub which can handle everything.
            self.set_slow_stub_reason(c"same map added twice".p());
            return;
        }
        // If the maximum number of receiver maps has been exceeded, use the
        // megamorphic version of the IC.
        if target_maps_and_handlers.size() as i32 > V8_FLAGS.max_valid_polymorphic_map_count.to_value() {
            return;
        }
        // Make sure all polymorphic handlers have the same store mode, otherwise the
        // megamorphic stub must be used.
        if !store_mode_is_in_bounds(old_store_mode) {
            if store_mode_is_in_bounds(store_mode) {
                store_mode = old_store_mode;
            } else if store_mode != old_store_mode {
                self.set_slow_stub_reason(c"store mode mismatch".p());
                return;
            }
        }
        // If the store mode isn't the standard mode, make sure that all polymorphic
        // receivers are either external arrays, or all "normal" arrays with writable
        // length. Otherwise, use the megamorphic stub.
        if !store_mode_is_in_bounds(store_mode) {
            let mut external_arrays: usize = 0;
            let range_2 = target_maps_and_handlers.maps();
            for map in rt::values(range_2.begin(), range_2.end()) {
                if is_js_array_map(map.deref()) && JSArray::may_have_read_only_length(map.deref()) {
                    self.set_slow_stub_reason(c"unsupported combination of arrays (potentially read-only length)".p());
                    return;
                } else if map.has_typed_array_or_rab_gsab_typed_array_elements() {
                    rt::dcheck!(!IC::is_store_in_array_literal_ic(self));
                    external_arrays = external_arrays.wrapping_add(1);
                }
            }
            if external_arrays != 0 && external_arrays != target_maps_and_handlers.size() {
                rt::dcheck!(!IC::is_store_in_array_literal_ic(self));
                self.set_slow_stub_reason(c"unsupported combination of external and normal arrays".p());
                return;
            }
        }
        self.store_element_polymorphic_handlers(target_maps_and_handlers, store_mode);
        if target_maps_and_handlers.empty() {
            let handler = DirectHandle::<Object, Handle<Object>>::from_handle(self.store_element_handler(
                DirectHandle::from_handle(receiver_map),
                store_mode,
                MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            ));
            self.configure_vector_state_name_map(DirectHandle::new(), DirectHandle::from_handle(receiver_map), handler);
        } else if target_maps_and_handlers.size() == 1 {
            let pair { first: map, second: handler } = target_maps_and_handlers.index(0);
            self.configure_vector_state_name_map_maybe_object_direct_handle(DirectHandle::new(), map, handler.p());
        } else {
            self.configure_vector_state_name(DirectHandle::new(), target_maps_and_handlers);
        }
    }

    pub unsafe fn store_element_handler(
        &self,
        receiver_map: DirectHandle<Map>,
        store_mode: KeyedAccessStoreMode,
        prev_validity_cell: MaybeDirectHandle<Union<Smi, Cell>>,
    ) -> Handle<Object> {
        if !is_js_object_map(receiver_map.deref())
            || receiver_map.is_access_check_needed()
            || receiver_map.has_indexed_interceptor()
            || receiver_map.is_map_in_array_prototype_chain(self.isolate())
        {
            // define_keyed_own_ic, which is used to define computed fields in instances,
            // should handled by the slow stub below instead of the proxy stub.
            if is_js_proxy_map(receiver_map.deref()) && !self.is_define_keyed_own_ic() {
                return Handle::from_handle_smi(StoreHandler::store_proxy_with_isolate(self.isolate()));
            }
            if is_any_wasm_object_map(receiver_map.deref()) {
                self.set_slow_stub_reason(c"wasm object".p());
            }
            return Handle::from_handle_smi(StoreHandler::store_slow_isolate(self.isolate(), store_mode));
        }
        // The only case when could keep using non-slow element store handler for
        // a fast array with potentially read-only elements is when it's an
        // initializing store to array literal.
        // DCHECK_IMPLIES(!receiver_map->has_dictionary_elements() &&
        //     receiver_map->should_check_for_read_only_elements_in_prototype_chain(isolate()), is_store_in_array_literal_ic());
        // TODO(ishell): move to StoreHandler::store_element().
        let code: Handle_2<Code>;
        if receiver_map.has_sloppy_arguments_elements() {
            code = StoreHandler::store_sloppy_arguments_builtin(self.isolate(), store_mode);
        } else if receiver_map.has_fast_elements()
            || receiver_map.has_sealed_elements()
            || receiver_map.has_nonextensible_elements()
            || receiver_map.has_typed_array_or_rab_gsab_typed_array_elements()
        {
            if is_js_arguments_object_map(receiver_map.deref()) && receiver_map.has_fast_packed_elements() {
                // Allow fast behaviour for in-bounds stores while making it miss and
                // properly handle the out of bounds store case.
                code = StoreHandler::store_fast_element_builtin(self.isolate(), KeyedAccessStoreMode::InBounds);
            } else {
                code = StoreHandler::store_fast_element_builtin(self.isolate(), store_mode);
                if receiver_map.has_typed_array_or_rab_gsab_typed_array_elements() {
                    return Handle::from_handle(code);
                }
            }
        } else if self.is_store_in_array_literal_ic() {
            return Handle::from_handle_smi(StoreHandler::store_slow_isolate(self.isolate(), store_mode));
        } else {
            // DCHECK(DICTIONARY_ELEMENTS == receiver_map->elements_kind() || receiver_map->has_frozen_elements());
            return Handle::from_handle_smi(StoreHandler::store_slow_isolate(self.isolate(), store_mode));
        }
        if self.is_any_define_own() || self.is_store_in_array_literal_ic() {
            return Handle::from_handle(code);
        }
        let mut validity_cell = DirectHandleSmiCell::new();
        if !prev_validity_cell.to_handle_direct_handle_ptr(validity_cell.p()) {
            validity_cell = DirectHandleSmiCell::from_handle(Map::get_or_create_prototype_chain_validity_cell(
                receiver_map,
                self.isolate(),
                Ptr::null(),
            ));
        }
        if validity_cell.deref().eq(Map::NO_VALIDITY_CELL_SENTINEL.base) {
            // There's no prototype validity cell to check, so we can just use the stub.
            return Handle::from_handle(code);
        }
        let handler = self.isolate().factory().new_store_handler(0);
        handler.set_validity_cell(validity_cell.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        handler.set_smi_handler_code(code.deref());
        Handle::from_handle(handler)
    }

    pub unsafe fn store_element_polymorphic_handlers(
        &self,
        receiver_maps_and_handlers: Ptr<MapsAndHandlers>,
        store_mode: KeyedAccessStoreMode,
    ) {
        rt::scoped!(DirectHandleVector<Map>, receiver_maps = <DirectHandleVector<Map>>::new(self.isolate()));
        receiver_maps.reserve(receiver_maps_and_handlers.size());
        let range = receiver_maps_and_handlers.maps();
        for map in rt::values(range.begin(), range.end()) {
            receiver_maps.push_back(map);
        }
        let mut i: usize = 0;
        while i < receiver_maps_and_handlers.size() {
            let pair { first: receiver_map, second: old_handler } = receiver_maps_and_handlers.index(i);
            // DCHECK(!receiver_map->is_deprecated());
            let mut transition = <DirectHandle<Map>>::new();
            let handler: DirectHandle<Object, Handle<Object>> = if receiver_map.instance_type()
                < instance_types::FIRST_JS_RECEIVER_TYPE
                || receiver_map.should_check_for_read_only_elements_in_prototype_chain(self.isolate())
            {
                DirectHandle::<Object, Handle<Object>>::from_handle_smi(StoreHandler::store_slow_isolate(
                    self.isolate(),
                    KeyedAccessStoreMode::InBounds,
                ))
            } else {
                let tmap = receiver_map.find_elements_kind_transitioned_map(
                    self.isolate(),
                    span::<DirectHandle<Map>>::from_value_map(receiver_maps.p()),
                    ConcurrencyMode::Synchronous,
                );
                if !tmap.base.is_null() {
                    if receiver_map.is_stable() {
                        receiver_map.notify_leaf_map_layout_change(self.isolate());
                    }
                    transition = direct_handle_tagged::<Map, _, Handle_2<Map>>(tmap, self.isolate());
                }
                let mut validity_cell = MaybeDirectHandle::<Union<Smi, Cell>>::new();
                let mut old_handler_obj = TaggedHeapObject::new();
                if !old_handler.is_null()
                    && old_handler.deref().get_heap_object_with_result_weak(old_handler_obj.p())
                    && is_data_handler_heap_object(old_handler_obj)
                {
                    validity_cell = MaybeDirectHandle::from_direct_handle_2(direct_handle_tagged::<
                        Union<Smi, Cell>,
                        _,
                        Handle<Union<Smi, Cell>>,
                    >(
                        cast::<DataHandler, HeapObject, _, Tagged<DataHandler>>(old_handler_obj).validity_cell(),
                        self.isolate(),
                    ));
                }
                // TODO(mythria): Do not recompute the handler if we know there is no
                // change in the handler.
                // TODO(mvstanton): The code below is doing pessimistic elements
                // transitions. I would like to stop doing that and rely on Allocation
                // Site Tracking to do a better job of ensuring the data types are what
                // they need to be. Not all the elements are in place yet, pessimistic
                // elements transitions are still important for performance.
                if !transition.is_null() {
                    DirectHandle::<Object, Handle<Object>>::from_handle(StoreHandler::store_element_transition(
                        self.isolate(),
                        receiver_map,
                        transition,
                        store_mode,
                        validity_cell,
                    ))
                } else {
                    DirectHandle::<Object, Handle<Object>>::from_handle(self.store_element_handler(
                        receiver_map,
                        store_mode,
                        validity_cell,
                    ))
                }
            };
            // DCHECK(!handler.is_null());
            receiver_maps_and_handlers.set_map(i, receiver_map);
            receiver_maps_and_handlers.set_handler(i, MaybeObjectDirectHandle::with_object(handler));
            i += 1;
        }
    }
}

pub unsafe fn get_store_mode(receiver: DirectHandle<JSObject>, index: usize) -> KeyedAccessStoreMode {
    let oob_access = is_out_of_bounds_access(DirectHandle::from_direct_handle_js_object(receiver), index);
    // Don't consider this a growing store if the store would send the receiver to
    // dictionary mode.
    let allow_growth = is_js_array_heap_object(receiver.deref().base)
        && oob_access
        && index <= JSArray::MAX_ARRAY_INDEX as usize
        && !receiver.would_convert_to_slow_elements(index as u32);
    if allow_growth {
        return KeyedAccessStoreMode::GrowAndHandleCOW;
    }
    if receiver.map().has_typed_array_or_rab_gsab_typed_array_elements() && oob_access {
        return KeyedAccessStoreMode::IgnoreTypedArrayOOB;
    }
    if receiver.elements().is_cow_array() { KeyedAccessStoreMode::HandleCOW } else { KeyedAccessStoreMode::InBounds }
}

impl KeyedStoreIC {
    pub unsafe fn store(
        &self,
        object: Handle<JSAny>,
        key: Handle<Object>,
        value: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Object> {
        // TODO(verwaest): Let set_property do the migration, since storing a property
        // might deprecate the current map again, if value does not fit.
        if migrate_deprecated(self.isolate(), DirectHandle::from_handle_js_any(object)) {
            let mut result = DirectHandle::<Object, Handle<Object>>::new();
            // TODO(v8:12548): refactor define_keyed_own_ic as a subclass of StoreIC
            // so the logic doesn't get mixed here.
            assign_return_on_exception_6!(
                result.p(),
                (if self.is_define_keyed_own_ic() {
                    Runtime::define_object_own_property(
                        self.isolate(),
                        DirectHandle::from_handle(object),
                        DirectHandle::from_handle(key),
                        value,
                        StoreOrigin::Named,
                    )
                } else {
                    Runtime::set_object_property(
                        self.isolate(),
                        DirectHandle::from_handle(object),
                        DirectHandle::from_handle(key),
                        value,
                        StoreOrigin::MaybeKeyed,
                        nothing::<ShouldThrow>(),
                    )
                    // DCHECK((isolate)->has_exception());
                })
            );
            return MaybeDirectHandle::from_direct_handle_2(result);
        }
        let mut store_handle = DirectHandle::<Object, Handle<Object>>::new();
        let mut maybe_index: isize = 0;
        let mut maybe_name = Handle_2::<Name>::new();
        let key_type = try_convert_key(key, self.isolate(), maybe_index.p(), maybe_name.p());
        if matches!(key_type, KeyType::Name) {
            // DCHECK((isolate)->has_exception());
            assign_return_on_exception_6!(
                store_handle.p(),
                StoreIC::store(self, object, maybe_name, value, StoreOrigin::MaybeKeyed)
            );
            if self.vector_needs_update() {
                if self.configure_vector_state(InlineCacheState::MEGAMORPHIC, DirectHandle::from_handle(key)) {
                    self.set_slow_stub_reason(c"unhandled internalized string key".p());
                    self.trace_ic(c"StoreIC".p(), DirectHandle::from_handle(key));
                }
            }
            return MaybeDirectHandle::from_direct_handle_2(store_handle);
        }
        JSObject::make_prototypes_fast(
            DirectHandle::from_handle_js_any(object),
            WhereToStart::StartAtPrototype,
            self.isolate(),
        );
        // TODO(jkummerow): Refactor the condition logic here and below.
        let mut use_ic = !matches!(self.state(), InlineCacheState::NO_FEEDBACK)
            && V8_FLAGS.use_ic.to_value()
            && !is_string_wrapper(object.deref().base)
            && !is_access_check_needed(object.deref().base)
            && !is_js_global_proxy(object.deref().base);
        if use_ic && !is_smi_object(object.deref().base) {
            // Don't use ICs for maps of the objects in Array's prototype chain. We
            // expect to be able to trap element sets to objects with those maps in
            // the runtime to enable optimization of element hole access.
            let heap_object =
                <DirectHandle<HeapObject>>::from_handle(cast::<HeapObject, JSAny, _, Handle_2<HeapObject>>(object));
            if heap_object.map().is_map_in_array_prototype_chain(self.isolate()) {
                self.set_slow_stub_reason(c"map in array prototype".p());
                use_ic = false;
            }
        }
        let mut old_receiver_map = Handle_2::<Map>::new();
        let mut is_arguments = false;
        let mut key_is_valid_index = matches!(key_type, KeyType::IntPtr);
        let mut store_mode = KeyedAccessStoreMode::InBounds;
        if use_ic && is_js_receiver(object.deref().base) && key_is_valid_index {
            let receiver =
                <DirectHandle<JSReceiver>>::from_handle(cast::<JSReceiver, JSAny, _, Handle_2<JSReceiver>>(object));
            old_receiver_map = handle::<_, Handle_2<Map>>(receiver.map(), self.isolate());
            is_arguments = is_js_arguments_object_heap_object(receiver.deref().base);
            let is_jsobject = is_js_object_heap_object(receiver.deref().base);
            let mut index: usize = 0;
            key_is_valid_index =
                int_ptr_key_to_size(maybe_index, DirectHandle::from_direct_handle_js_receiver(receiver), index.p());
            if is_jsobject && !is_arguments && key_is_valid_index {
                let receiver_object =
                    <DirectHandle<JSObject>>::from_handle(cast::<JSObject, JSAny, _, Handle_2<JSObject>>(object));
                store_mode = get_store_mode(receiver_object, index);
            }
        }
        // DCHECK(store_handle.is_null());
        // TODO(v8:12548): refactor define_keyed_own_ic as a subclass of StoreIC
        // so the logic doesn't get mixed here.
        let mut result: MaybeDirectHandle<Object> = if self.is_define_keyed_own_ic() {
            Runtime::define_object_own_property(
                self.isolate(),
                DirectHandle::from_handle(object),
                DirectHandle::from_handle(key),
                value,
                StoreOrigin::Named,
            )
        } else {
            Runtime::set_object_property(
                self.isolate(),
                DirectHandle::from_handle(object),
                DirectHandle::from_handle(key),
                value,
                StoreOrigin::MaybeKeyed,
                nothing::<ShouldThrow>(),
            )
        };
        if result.is_null() {
            rt::dcheck!(IC::isolate(self).has_exception());
            self.set_slow_stub_reason(c"failed to set property".p());
            use_ic = false;
        }
        if use_ic {
            if !old_receiver_map.base.is_null() {
                if is_arguments {
                    self.set_slow_stub_reason(c"arguments receiver".p());
                } else if is_js_array(object.deref().base)
                    && store_mode_can_grow(store_mode)
                    && JSArray::has_read_only_length(DirectHandle::from_handle(cast::<
                        JSArray,
                        JSAny,
                        _,
                        Handle_2<JSArray>,
                    >(object)))
                {
                    self.set_slow_stub_reason(c"array has read only length".p());
                } else if is_js_object(object.deref().base)
                    && may_have_typed_array_in_prototype_chain(
                        self.isolate(),
                        DirectHandle::from_handle(cast::<JSObject, JSAny, _, Handle_2<JSObject>>(object)),
                    )
                {
                    // Make sure we don't handle this in IC if there's any JSTypedArray in
                    // the {receiver}'s prototype chain, since that prototype is going to
                    // swallow all stores that are out-of-bounds for said prototype, and we
                    // just let the runtime deal with the complexity of this.
                    self.set_slow_stub_reason(c"typed array in the prototype chain".p());
                } else if key_is_valid_index {
                    if old_receiver_map.is_abandoned_prototype_map() {
                        self.set_slow_stub_reason(c"receiver with prototype map".p());
                    } else if is_any_wasm_object_map(old_receiver_map.deref()) {
                        // Handle object types for which we don't need to check for
                        // read-only prototype elements because we'll use the slow handler
                        // anyway.
                        let receiver =
                            <DirectHandle<HeapObject>>::from_handle(
                                cast::<HeapObject, JSAny, _, Handle_2<HeapObject>>(object),
                            );
                        self.update_store_element(old_receiver_map, store_mode, handle(receiver.map(), self.isolate()));
                    } else if old_receiver_map.has_dictionary_elements()
                        || !old_receiver_map.should_check_for_read_only_elements_in_prototype_chain(self.isolate())
                    {
                        // We should go generic if receiver isn't a dictionary, but our
                        // prototype chain does have dictionary elements. This ensures that
                        // other non-dictionary receivers in the polymorphic case benefit
                        // from fast path keyed stores.
                        let receiver =
                            <DirectHandle<HeapObject>>::from_handle(
                                cast::<HeapObject, JSAny, _, Handle_2<HeapObject>>(object),
                            );
                        self.update_store_element(old_receiver_map, store_mode, handle(receiver.map(), self.isolate()));
                    } else {
                        self.set_slow_stub_reason(c"prototype with potentially read-only elements".p());
                    }
                } else {
                    self.set_slow_stub_reason(c"non-smi-like key".p());
                }
            } else {
                self.set_slow_stub_reason(c"non-JSObject receiver".p());
            }
        }
        if self.vector_needs_update() {
            self.configure_vector_state(InlineCacheState::MEGAMORPHIC, DirectHandle::from_handle(key));
        }
        self.trace_ic(c"StoreIC".p(), DirectHandle::from_handle(key));
        result
    }
}

pub unsafe fn store_own_element(
    isolate: Ptr<Isolate>,
    array: DirectHandle<JSArray>,
    index: Handle<Object>,
    value: DirectHandle<Object, Handle<Object>>,
) -> MaybeDirectHandle<Object> {
    rt::dcheck!(is_number(index.deref_object()));
    rt::local!(PropertyKey, key = PropertyKey::construct::<Object, Handle<Object>>(isolate, index));
    rt::local!(
        it = LookupIterator::construct_with_key(
            isolate,
            DirectHandle::from_direct_handle_js_array(array),
            *key,
            LookupIteratorConfiguration::OWN
        )
    );
    JSObject::define_own_property_ignore_attributes_object_direct_handle(
        it,
        value,
        NONE,
        AccessorInfoHandling::DONT_FORCE_FIELD,
        EnforceDefineSemantics::Set,
    )
}

impl StoreInArrayLiteralIC {
    pub unsafe fn store(
        &self,
        array: DirectHandle<JSArray>,
        index: Handle<Object>,
        value: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Object> {
        // DCHECK(!array->map()->is_map_in_array_prototype_chain(isolate()));
        rt::dcheck!(is_number(index.deref_object()));
        if !V8_FLAGS.use_ic.to_value()
            || matches!(self.state(), InlineCacheState::NO_FEEDBACK)
            || migrate_deprecated(self.isolate(), DirectHandle::from_direct_handle_js_array(array))
        {
            // DCHECK((isolate)->has_exception());
            return_on_exception!(store_own_element(self.isolate(), array, index, value));
            self.trace_ic(c"StoreInArrayLiteralIC".p(), DirectHandle::from_handle(index));
            return MaybeDirectHandle::from_direct_handle_2(value);
        }
        // TODO(neis): Convert HeapNumber to Smi if possible?

        let mut store_mode = KeyedAccessStoreMode::InBounds;
        if is_smi_object(index.deref_object()) {
            rt::dcheck!(Smi::to_int(index.deref_object()) >= 0);
            let index32 = Smi::to_int(index.deref_object()) as u32;
            store_mode = get_store_mode(DirectHandle::from_direct_handle_js_array(array), index32 as usize);
        }
        let old_array_map = Handle_2::with_object(array.map(), self.isolate());
        // DCHECK((isolate)->has_exception());
        return_on_exception!(store_own_element(self.isolate(), array, index, value));
        if is_smi_object(index.deref_object()) {
            // DCHECK(!old_array_map->is_abandoned_prototype_map());
            self.update_store_element(old_array_map, store_mode, handle(array.map(), self.isolate()));
        } else {
            self.set_slow_stub_reason(c"index out of Smi range".p());
        }
        if self.vector_needs_update() {
            self.configure_vector_state(InlineCacheState::MEGAMORPHIC, DirectHandle::from_handle(index));
        }
        self.trace_ic(c"StoreInArrayLiteralIC".p(), DirectHandle::from_handle(index));
        MaybeDirectHandle::from_direct_handle_2(value)
    }
}

/// ----------------------------------------------------------------------------
/// Static IC stub generators.
pub unsafe fn runtime_load_ic_miss(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    // ----------------------------------------------------------------------------
    // Static IC stub generators.
    //
    //
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_load_ic_miss_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_load_ic_miss_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(4, args.length());
    // Runtime functions don't follow the IC's calling convention.
    let mut receiver = args.at::<JSAny, Handle<JSAny>>(0);
    let key = args.at::<Name, Handle_2<Name>>(1);
    let slot = args.tagged_index_value_at(2);
    let vector = args.at::<FeedbackVector, Handle_2<FeedbackVector>>(3);
    let vector_slot = FeedbackVector::to_slot(slot as isize);
    // A monomorphic or polymorphic KeyedLoadIC with a string key can call the
    // LoadIC miss handler if the handler misses. Since the vector Nexus is
    // set up outside the IC, handle that here.
    let kind = vector.get_kind(vector_slot);
    if is_load_ic_kind(kind) {
        rt::object!(ic = LoadIC::construct(isolate, vector, vector_slot, kind, CallerFrameType::Any));
        ic.update_state(
            DirectHandle::from_handle_js_any(receiver),
            DirectHandle::<Object, Handle<Object>>::from_handle_name(key),
        );
        return_result_or_failure!(isolate, ic.load(receiver, key, true, DirectHandle::new()));
    } else if is_load_global_ic_kind(kind) {
        // DCHECK_EQ(isolate->native_context()->global_proxy(), *receiver);
        receiver = Handle::<JSAny>::from_handle(isolate.global_object());
        rt::object!(ic = LoadGlobalIC::construct(isolate, vector, vector_slot, kind));
        ic.update_state(
            DirectHandle::from_handle_js_any(receiver),
            DirectHandle::<Object, Handle<Object>>::from_handle_name(key),
        );
        return_result_or_failure!(isolate, ic.load(key, true));
    } else {
        rt::dcheck!(is_keyed_load_ic_kind(kind));
        rt::object!(ic = KeyedLoadIC::construct(isolate, vector, vector_slot, kind));
        ic.update_state(
            DirectHandle::from_handle_js_any(receiver),
            DirectHandle::<Object, Handle<Object>>::from_handle_name(key),
        );
        return_result_or_failure!(isolate, ic.load(receiver, Handle::from_handle(key)));
    }
}

pub unsafe fn runtime_load_ic_miss_from_baseline(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_load_ic_miss_from_baseline_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_load_ic_miss_from_baseline_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(4, args.length());
    // Runtime functions don't follow the IC's calling convention.
    let receiver = args.at::<JSAny, Handle<JSAny>>(0);
    let key = args.at::<Name, Handle_2<Name>>(1);
    let slot = args.tagged_index_value_at(2);
    let vector = args.at::<FeedbackVector, Handle_2<FeedbackVector>>(3);
    let vector_slot = FeedbackVector::to_slot(slot as isize);
    let kind = vector.get_kind(vector_slot);
    rt::dcheck!(is_load_ic_kind(kind));
    rt::object!(ic = LoadIC::construct(isolate, vector, vector_slot, kind, CallerFrameType::Baseline));
    ic.update_state(
        DirectHandle::from_handle_js_any(receiver),
        DirectHandle::<Object, Handle<Object>>::from_handle_name(key),
    );
    return_result_or_failure!(isolate, ic.load(receiver, key, true, DirectHandle::new()));
}

pub unsafe fn runtime_patch_load_ic_uninitialized_baseline(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_patch_load_ic_uninitialized_baseline_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_patch_load_ic_uninitialized_baseline_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    // DCHECK(v8_flags.sparkplug_plus);
    check!(isolate.is_short_builtin_calls_enabled(), c"isolate->is_short_builtin_calls_enabled()");
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(4, args.length());
    // Runtime functions don't follow the IC's calling convention.
    let receiver = args.at::<JSAny, Handle<JSAny>>(0);
    let key = args.at::<Name, Handle_2<Name>>(1);
    let slot = args.tagged_index_value_at(2);
    let vector = args.at::<FeedbackVector, Handle_2<FeedbackVector>>(3);
    let vector_slot = FeedbackVector::to_slot(slot as isize);
    let kind = vector.get_kind(vector_slot);
    // Get target builtin's address.
    rt::local!(nexus = FeedbackNexus::construct(isolate, vector, vector_slot));
    let target_builtin = nexus.ic_handler();
    sbxcheck!(
        target_builtin > builtin::FirstLoadICHandler && target_builtin <= builtin::LastLoadICHandler,
        c"target_builtin > Builtin::kFirstLoadICHandler && target_builtin <= Builtin::kLastLoadICHandler"
    );
    let target = Builtins::EntryOf(target_builtin, isolate);
    {
        // Get Caller's pc.
        let entry = Isolate::c_entry_fp(isolate.thread_local_top_mut());
        let pc_address = Ptr::new(entry.wrapping_add(CommonFrameConstants::CALLER_PC_OFFSET as usize) as *mut usize);
        let pc = StackFrame::read_pc(pc_address).wrapping_sub(Assembler::CALL_TARGET_ADDRESS_OFFSET as usize);
        rt::dcheck!(
            Assembler::target_address_at(pc, NULL_ADDRESS)
                == Builtins::EntryOf(builtin::LoadICUninitializedBaseline, isolate)
        );
        // Patch caller to the target address.
        rt::object!(mut jit_allocation = WritableJitAllocation::for_patchable_baseline_jit(pc, Assembler::CALL_TARGET_ADDRESS_OFFSET as usize));
        Assembler::set_target_address_at(
            pc,
            NULL_ADDRESS,
            target,
            jit_allocation.p(),
            ICacheFlushMode::FLUSH_ICACHE_IF_NEEDED,
        );
    }
    // TODO(chromium:429351411): LoadIC as NO_FEEDBACK. This will go down the slow
    // path and might fail to update the feedback. However, in the future we would
    // like to directly generate a call to the handler and then it will be less
    // likely to go to this path.
    rt::object!(ic = LoadIC::construct(isolate, Handle_2::new(), vector_slot, kind, CallerFrameType::Any));
    return_result_or_failure!(isolate, ic.load(receiver, key, true, DirectHandle::new()));
}

pub unsafe fn runtime_get_string_length_and_update_feedback(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_string_length_and_update_feedback_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_string_length_and_update_feedback_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = args.at::<String, Handle_2<String>>(0);
    let slot = args.tagged_index_value_at(1);
    let vector = args.at::<FeedbackVector, Handle_2<FeedbackVector>>(2);
    let vector_slot = FeedbackVector::to_slot(slot as isize);
    rt::local!(nexus = FeedbackNexus::construct(isolate, vector, vector_slot));
    let handler = MaybeObjectHandle::with_object(Handle::<Object>::from_handle(
        isolate.builtins().code_handle(builtin::LoadIC_StringLength),
    ));
    let receiver_map = <DirectHandle<Map>>::with_object(receiver.map(), isolate);
    // Update feedback.
    nexus.configure_monomorphic(
        DirectHandle::from_handle(Handle_2::<Name>::null()),
        receiver_map,
        Ptr::to(&mut MaybeObjectDirectHandle::from_maybe_object_handle(handler)),
    );
    IC::on_feedback_changed_isolate(isolate, vector.deref(), vector_slot, c"Monomorphic".p());
    TaggedObject::from_tagged_impl(Smi::from_int(receiver.length() as i32).base)
}

pub unsafe fn runtime_load_no_feedback_ic_miss(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_load_no_feedback_ic_miss_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_load_no_feedback_ic_miss_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    // Runtime functions don't follow the IC's calling convention.
    let receiver = args.at::<JSAny, Handle<JSAny>>(0);
    let key = args.at::<Name, Handle_2<Name>>(1);
    let slot_kind = args.smi_value_at(2);
    let kind = FeedbackSlotKind::from_raw(slot_kind as u8);
    let vector = Handle_2::<FeedbackVector>::new();
    let vector_slot = FeedbackSlot::invalid();
    // This function is only called after looking up in the ScriptContextTable so
    // it is safe to call LoadIC::load for global loads as well.
    rt::object!(ic = LoadIC::construct(isolate, vector, vector_slot, kind, CallerFrameType::Any));
    ic.update_state(
        DirectHandle::from_handle_js_any(receiver),
        DirectHandle::<Object, Handle<Object>>::from_handle_name(key),
    );
    return_result_or_failure!(isolate, ic.load(receiver, key, true, DirectHandle::new()));
}

pub unsafe fn runtime_load_with_receiver_no_feedback_ic_miss(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_load_with_receiver_no_feedback_ic_miss_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_load_with_receiver_no_feedback_ic_miss_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    // Runtime functions don't follow the IC's calling convention.
    let receiver = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(args.at::<JSAny, Handle<JSAny>>(0));
    let object = args.at::<JSAny, Handle<JSAny>>(1);
    let key = args.at::<Name, Handle_2<Name>>(2);
    let vector = Handle_2::<FeedbackVector>::new();
    let vector_slot = FeedbackSlot::invalid();
    rt::object!(
        ic = LoadIC::construct(isolate, vector, vector_slot, FeedbackSlotKind::LoadProperty, CallerFrameType::Any)
    );
    ic.update_state(
        DirectHandle::from_handle_js_any(object),
        DirectHandle::<Object, Handle<Object>>::from_handle_name(key),
    );
    return_result_or_failure!(isolate, ic.load(object, key, true, receiver));
}

pub unsafe fn runtime_load_global_ic_miss(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_load_global_ic_miss_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_load_global_ic_miss_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(4, args.length());
    // Runtime functions don't follow the IC's calling convention.
    let global = <DirectHandle<JSGlobalObject>>::from_handle(isolate.global_object());
    let name = args.at::<String, Handle_2<String>>(0);
    let slot = args.tagged_index_value_at(1);
    let maybe_vector = args.at::<HeapObject, Handle_2<HeapObject>>(2);
    let typeof_value = args.smi_value_at(3);
    let typeof_mode = TypeofMode::from_raw(typeof_value);
    let vector_slot = FeedbackVector::to_slot(slot as isize);
    let mut vector = Handle_2::<FeedbackVector>::new();
    if !is_undefined(maybe_vector.deref_heap_object()) {
        rt::dcheck!(is_feedback_vector_heap_object(maybe_vector.deref_heap_object()));
        vector = cast::<FeedbackVector, HeapObject, _, Handle_2<FeedbackVector>>(maybe_vector);
    }
    let kind: FeedbackSlotKind = if matches!(typeof_mode, TypeofMode::Inside) {
        FeedbackSlotKind::LoadGlobalInsideTypeof
    } else {
        FeedbackSlotKind::LoadGlobalNotInsideTypeof
    };
    rt::object!(ic = LoadGlobalIC::construct(isolate, vector, vector_slot, kind));
    ic.update_state(DirectHandle::from_direct_handle_js_global_object(global), DirectHandle::from_handle_string(name));
    let mut result = DirectHandle::<Object, Handle<Object>>::new();
    assign_return_failure_on_exception_5!(isolate, result.p(), ic.load(Handle_2::from_handle(name), true));
    result.deref_object()
}

pub unsafe fn runtime_load_global_ic_slow(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_load_global_ic_slow_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_load_global_ic_slow_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    let name = args.at::<String, Handle_2<String>>(0);
    let slot = args.tagged_index_value_at(1);
    let vector = args.at::<FeedbackVector, Handle_2<FeedbackVector>>(2);
    let vector_slot = FeedbackVector::to_slot(slot as isize);
    let kind = vector.get_kind(vector_slot);
    rt::object!(ic = LoadGlobalIC::construct(isolate, vector, vector_slot, kind));
    let mut result = DirectHandle::<Object, Handle<Object>>::new();
    assign_return_failure_on_exception_5!(isolate, result.p(), ic.load(Handle_2::from_handle(name), false));
    result.deref_object()
}

pub unsafe fn runtime_load_with_receiver_ic_miss(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_load_with_receiver_ic_miss_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_load_with_receiver_ic_miss_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(5, args.length());
    // Runtime functions don't follow the IC's calling convention.
    let receiver = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(args.at::<JSAny, Handle<JSAny>>(0));
    let object = args.at::<JSAny, Handle<JSAny>>(1);
    let key = args.at::<Name, Handle_2<Name>>(2);
    let slot = args.tagged_index_value_at(3);
    let vector = args.at::<FeedbackVector, Handle_2<FeedbackVector>>(4);
    let vector_slot = FeedbackVector::to_slot(slot as isize);
    // DCHECK(is_load_ic_kind(vector->get_kind(vector_slot)));
    rt::object!(
        ic = LoadIC::construct(isolate, vector, vector_slot, FeedbackSlotKind::LoadProperty, CallerFrameType::Any)
    );
    ic.update_state(
        DirectHandle::from_handle_js_any(object),
        DirectHandle::<Object, Handle<Object>>::from_handle_name(key),
    );
    return_result_or_failure!(isolate, ic.load(object, key, true, receiver));
}

pub unsafe fn runtime_keyed_load_ic_miss(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_keyed_load_ic_miss_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_keyed_load_ic_miss_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(4, args.length());
    // Runtime functions don't follow the IC's calling convention.
    let receiver = args.at::<JSAny, Handle<JSAny>>(0);
    let key = args.at::<Object, Handle<Object>>(1);
    let slot = args.tagged_index_value_at(2);
    let maybe_vector = args.at::<HeapObject, Handle_2<HeapObject>>(3);
    let mut vector = Handle_2::<FeedbackVector>::new();
    if !is_undefined(maybe_vector.deref_heap_object()) {
        rt::dcheck!(is_feedback_vector_heap_object(maybe_vector.deref_heap_object()));
        vector = cast::<FeedbackVector, HeapObject, _, Handle_2<FeedbackVector>>(maybe_vector);
    }
    let vector_slot = FeedbackVector::to_slot(slot as isize);
    rt::object!(ic = KeyedLoadIC::construct(isolate, vector, vector_slot, FeedbackSlotKind::LoadKeyed));
    ic.update_state(DirectHandle::from_handle_js_any(receiver), DirectHandle::from_handle(key));
    return_result_or_failure!(isolate, ic.load(receiver, key));
}

pub unsafe fn runtime_store_ic_miss(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_store_ic_miss_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_store_ic_miss_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(5, args.length());
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
    let slot = args.tagged_index_value_at(1);
    let maybe_vector = args.at::<HeapObject, Handle_2<HeapObject>>(2);
    let receiver = args.at::<JSAny, Handle<JSAny>>(3);
    let key = args.at::<Name, Handle_2<Name>>(4);
    let vector_slot = FeedbackVector::to_slot(slot as isize);
    // When there is no feedback vector it is OK to use SetNamedStrict as the
    // feedback slot kind because StoreIC::Store deduces strictness from the
    // caller frame rather than the feedback slot kind.
    let mut kind = FeedbackSlotKind::SetNamedStrict;
    let mut vector = Handle_2::<FeedbackVector>::new();
    if !is_undefined(maybe_vector.deref_heap_object()) {
        rt::dcheck!(is_feedback_vector_heap_object(maybe_vector.deref_heap_object()));
        rt::dcheck!(!vector_slot.is_invalid());
        vector = cast::<FeedbackVector, HeapObject, _, Handle_2<FeedbackVector>>(maybe_vector);
        kind = vector.get_kind(vector_slot);
    }
    // DCHECK(IsSetNamedICKind(kind) || is_define_named_own_ic_kind(kind));
    rt::object!(ic = StoreIC::construct(isolate, vector, vector_slot, kind));
    ic.update_state(
        DirectHandle::from_handle_js_any(receiver),
        DirectHandle::<Object, Handle<Object>>::from_handle_name(key),
    );
    return_result_or_failure!(isolate, ic.store(receiver, key, value, StoreOrigin::Named));
}

/// Shared between DefineNamedOwn and DefineNamedOwnInLiteral. This
/// is fine, since the IC handlers we create are identical - only when using the
/// handler we check whether we're in the "in literal" case or not.
pub unsafe fn runtime_define_named_own_ic_miss(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    // Shared between DefineNamedOwn and DefineNamedOwnInLiteral. This
    // is fine, since the IC handlers we create are identical - only when using the
    // handler we check whether we're in the "in literal" case or not.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_define_named_own_ic_miss_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_define_named_own_ic_miss_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(5, args.length());
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
    let slot = args.tagged_index_value_at(1);
    let maybe_vector = args.at::<HeapObject, Handle_2<HeapObject>>(2);
    let receiver = args.at::<JSAny, Handle<JSAny>>(3);
    let key = args.at::<Name, Handle_2<Name>>(4);
    let vector_slot = FeedbackVector::to_slot(slot as isize);
    // When there is no feedback vector it is OK to use the DefineNamedOwn
    // feedback kind. There _should_ be a vector, though.
    let mut kind = FeedbackSlotKind::DefineNamedOwn;
    let mut vector = Handle_2::<FeedbackVector>::new();
    if !is_undefined(maybe_vector.deref_heap_object()) {
        rt::dcheck!(is_feedback_vector_heap_object(maybe_vector.deref_heap_object()));
        rt::dcheck!(!vector_slot.is_invalid());
        vector = cast::<FeedbackVector, HeapObject, _, Handle_2<FeedbackVector>>(maybe_vector);
        kind = vector.get_kind(vector_slot);
    }
    rt::dcheck!(is_define_named_own_ic_kind(kind));
    // TODO(v8:12548): refactor define_named_own_ic as a subclass of StoreIC, which
    // can be called here.
    rt::object!(ic = StoreIC::construct(isolate, vector, vector_slot, kind));
    ic.update_state(
        DirectHandle::from_handle_js_any(receiver),
        DirectHandle::<Object, Handle<Object>>::from_handle_name(key),
    );
    return_result_or_failure!(isolate, ic.store(receiver, key, value, StoreOrigin::Named));
}

/// Also usable for both DefineNamedOwn and DefineNamedOwnInLiteral.
pub unsafe fn runtime_define_named_own_ic_slow(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    // Also usable for both DefineNamedOwn and DefineNamedOwnInLiteral.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_define_named_own_ic_slow_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_define_named_own_ic_slow_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    let value = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
    let object = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(args.at::<JSAny, Handle<JSAny>>(1));
    let key = args.at::<Object, Handle<Object>>(2);
    // Unlike define_keyed_own_ic, define_named_own_ic doesn't handle private
    // fields and is used for defining data properties in object literals
    // and defining named public class fields.
    // DCHECK(!IsSymbol(*key) || !Cast<Symbol>(*key)->is_any_private_name());
    rt::local!(PropertyKey, lookup_key = PropertyKey::construct::<Object, Handle<Object>>(isolate, key));
    maybe_return!(
        JSReceiver::create_data_property_js_any(isolate, object, *lookup_key, value, nothing::<ShouldThrow>()),
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    value.deref_object()
}

pub unsafe fn runtime_store_global_ic_miss(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_store_global_ic_miss_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_store_global_ic_miss_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(4, args.length());
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
    let slot = args.tagged_index_value_at(1);
    let vector = args.at::<FeedbackVector, Handle_2<FeedbackVector>>(2);
    let key = args.at::<Name, Handle_2<Name>>(3);
    let vector_slot = FeedbackVector::to_slot(slot as isize);
    let kind = vector.get_kind(vector_slot);
    rt::object!(ic = StoreGlobalIC::construct(isolate, vector, vector_slot, kind));
    let global = <DirectHandle<JSGlobalObject>>::from_handle(isolate.global_object());
    ic.update_state(
        DirectHandle::from_direct_handle_js_global_object(global),
        DirectHandle::<Object, Handle<Object>>::from_handle_name(key),
    );
    return_result_or_failure!(isolate, ic.store(key, value));
}

pub unsafe fn runtime_store_global_ic_no_feedback_miss(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_store_global_ic_no_feedback_miss_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_store_global_ic_no_feedback_miss_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
    let key = args.at::<Name, Handle_2<Name>>(1);
    // TODO(mythria): Replace StoreGlobalStrict/Sloppy with set_named_property.
    rt::object!(
        ic = StoreGlobalIC::construct(
            isolate,
            Handle_2::new(),
            FeedbackSlot::new(),
            FeedbackSlotKind::StoreGlobalStrict
        )
    );
    return_result_or_failure!(isolate, ic.store(key, value));
}

/// TODO(mythria): Remove Feedback vector and slot. Since they are not used apart
/// from the DCHECK.
pub unsafe fn runtime_store_global_ic_slow(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    // TODO(mythria): Remove Feedback vector and slot. Since they are not used apart
    // from the DCHECK.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_store_global_ic_slow_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_store_global_ic_slow_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(5, args.length());
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
    let name = args.at::<String, Handle_2<String>>(4);
    let global = isolate.global_object();
    let native_context = <DirectHandle<Context>>::from_handle_native_context(isolate.native_context());
    let script_contexts =
        <DirectHandle<ScriptContextTable>>::with_object(native_context.script_context_table(), isolate);
    let mut lookup_result = rt::room!(VariableLookupResult);
    if script_contexts.lookup(DirectHandle::from_handle(name), lookup_result.p()) {
        let script_context =
            <DirectHandle<Context>>::with_object(script_contexts.get(lookup_result.context_index), isolate);
        if is_immutable_lexical_variable_mode(lookup_result.mode) {
            throw_new_error_return_failure!(isolate, new_type_error(MessageTemplate::ConstAssign));
        }
        if script_context.is_element_tdz_hole(lookup_result.slot_index) {
            throw_new_error_return_failure!(
                isolate,
                new_reference_error_with_args_string_handle(MessageTemplate::AccessedUninitializedVariable, name)
            );
        }
        Context::set_context(script_context, lookup_result.slot_index, value, isolate);
        return value.deref_object();
    }
    return_result_or_failure!(
        isolate,
        Runtime::set_object_property(
            isolate,
            DirectHandle::from_handle_js_global_object(global),
            DirectHandle::from_handle_string(name),
            value,
            StoreOrigin::MaybeKeyed,
            nothing::<ShouldThrow>()
        )
    );
}

pub unsafe fn runtime_keyed_store_ic_miss(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_keyed_store_ic_miss_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_keyed_store_ic_miss_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(5, args.length());
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
    let maybe_vector = args.at::<HeapObject, Handle_2<HeapObject>>(2);
    let receiver = args.at::<JSAny, Handle<JSAny>>(3);
    let key = args.at::<Object, Handle<Object>>(4);
    let mut vector_slot = FeedbackSlot::new();
    // When the feedback vector is not valid the slot can only be of type
    // StoreKeyed. Storing in array literals falls back to
    // StoreInArrayLiterIC_Miss. This function is also used from store handlers
    // installed in feedback vectors. In such cases, we need to get the kind from
    // feedback vector slot since the handlers are used for both for StoreKeyed
    // and store_in_array_literal kinds.
    let mut kind = FeedbackSlotKind::SetKeyedStrict;
    let mut vector = Handle_2::<FeedbackVector>::new();
    if !is_undefined(maybe_vector.deref_heap_object()) {
        rt::dcheck!(is_feedback_vector_heap_object(maybe_vector.deref_heap_object()));
        vector = cast::<FeedbackVector, HeapObject, _, Handle_2<FeedbackVector>>(maybe_vector);
        let slot = args.tagged_index_value_at(1);
        vector_slot = FeedbackVector::to_slot(slot as isize);
        kind = vector.get_kind(vector_slot);
    }
    // The elements store stubs miss into this function, but they are shared by
    // different ICs.
    // TODO(v8:12548): refactor define_keyed_own_ic as a subclass of KeyedStoreIC,
    // which can be called here.
    if is_keyed_store_ic_kind(kind) || is_define_keyed_own_ic_kind(kind) {
        rt::object!(ic = KeyedStoreIC::construct(isolate, vector, vector_slot, kind));
        ic.update_state(DirectHandle::from_handle_js_any(receiver), DirectHandle::from_handle(key));
        return_result_or_failure!(isolate, ic.store(receiver, key, value));
    } else {
        rt::dcheck!(is_store_in_array_literal_ic_kind(kind));
        // DCHECK(is_js_array(*receiver));
        rt::dcheck!(is_number(key.deref_object()));
        rt::object!(ic = StoreInArrayLiteralIC::construct(isolate, vector, vector_slot));
        ic.update_state(DirectHandle::from_handle_js_any(receiver), DirectHandle::from_handle(key));
        return_result_or_failure!(
            isolate,
            ic.store(DirectHandle::from_handle(cast::<JSArray, JSAny, _, Handle_2<JSArray>>(receiver)), key, value)
        );
    }
}

pub unsafe fn runtime_define_keyed_own_ic_miss(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_define_keyed_own_ic_miss_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_define_keyed_own_ic_miss_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(5, args.length());
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
    let slot = args.tagged_index_value_at(1);
    let maybe_vector = args.at::<HeapObject, Handle_2<HeapObject>>(2);
    let receiver = args.at::<JSAny, Handle<JSAny>>(3);
    let key = args.at::<Object, Handle<Object>>(4);
    let vector_slot = FeedbackVector::to_slot(slot as isize);
    let mut kind = FeedbackSlotKind::DefineKeyedOwn;
    let mut vector = Handle_2::<FeedbackVector>::new();
    if !is_undefined(maybe_vector.deref_heap_object()) {
        rt::dcheck!(is_feedback_vector_heap_object(maybe_vector.deref_heap_object()));
        vector = cast::<FeedbackVector, HeapObject, _, Handle_2<FeedbackVector>>(maybe_vector);
        kind = vector.get_kind(vector_slot);
        rt::dcheck!(is_define_keyed_own_ic_kind(kind));
    }
    // TODO(v8:12548): refactor define_keyed_own_ic as a subclass of KeyedStoreIC,
    // which can be called here.
    rt::object!(ic = KeyedStoreIC::construct(isolate, vector, vector_slot, kind));
    ic.update_state(DirectHandle::from_handle_js_any(receiver), DirectHandle::from_handle(key));
    return_result_or_failure!(isolate, ic.store(receiver, key, value));
}

pub unsafe fn runtime_store_in_array_literal_ic_miss(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_store_in_array_literal_ic_miss_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_store_in_array_literal_ic_miss_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(5, args.length());
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
    let slot = args.tagged_index_value_at(1);
    let maybe_vector = args.at::<HeapObject, Handle_2<HeapObject>>(2);
    let receiver = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(args.at::<JSAny, Handle<JSAny>>(3));
    let key = args.at::<Object, Handle<Object>>(4);
    let mut vector = Handle_2::<FeedbackVector>::new();
    if !is_undefined(maybe_vector.deref_heap_object()) {
        rt::dcheck!(is_feedback_vector_heap_object(maybe_vector.deref_heap_object()));
        vector = cast::<FeedbackVector, HeapObject, _, Handle_2<FeedbackVector>>(maybe_vector);
    }
    // DCHECK(is_js_array(*receiver));
    rt::dcheck!(is_number(key.deref_object()));
    let vector_slot = FeedbackVector::to_slot(slot as isize);
    rt::object!(ic = StoreInArrayLiteralIC::construct(isolate, vector, vector_slot));
    return_result_or_failure!(isolate, ic.store(cast::<JSArray, JSAny, _, _>(receiver), key, value));
}

pub unsafe fn runtime_keyed_store_ic_slow(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_keyed_store_ic_slow_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_keyed_store_ic_slow_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
    let object = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(args.at::<JSAny, Handle<JSAny>>(1));
    let key = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(2));
    return_result_or_failure!(
        isolate,
        Runtime::set_object_property(isolate, object, key, value, StoreOrigin::MaybeKeyed, nothing::<ShouldThrow>())
    );
}

pub unsafe fn runtime_define_keyed_own_ic_slow(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_define_keyed_own_ic_slow_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_define_keyed_own_ic_slow_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
    let object = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(args.at::<JSAny, Handle<JSAny>>(1));
    let key = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(2));
    return_result_or_failure!(
        isolate,
        Runtime::define_object_own_property(isolate, object, key, value, StoreOrigin::Named)
    );
}

pub unsafe fn runtime_store_in_array_literal_ic_slow(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_store_in_array_literal_ic_slow_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_store_in_array_literal_ic_slow_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
    let array = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(1));
    let index = args.at::<Object, Handle<Object>>(2);
    return_result_or_failure!(isolate, store_own_element(isolate, cast::<JSArray, Object, _, _>(array), index, value));
}

pub unsafe fn runtime_elements_transition_and_store_ic_miss(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_elements_transition_and_store_ic_miss_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_elements_transition_and_store_ic_miss_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(6, args.length());
    // Runtime functions don't follow the IC's calling convention.
    let object = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(args.at::<JSAny, Handle<JSAny>>(0));
    let key = args.at::<Object, Handle<Object>>(1);
    let value = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(2));
    let map = <DirectHandle<Map>>::from_handle(args.at::<Map, Handle_2<Map>>(3));
    let slot = args.tagged_index_value_at(4);
    let vector = <DirectHandle<FeedbackVector>>::from_handle(args.at::<FeedbackVector, Handle_2<FeedbackVector>>(5));
    let vector_slot = FeedbackVector::to_slot(slot as isize);
    let kind = vector.get_kind(vector_slot);
    if is_js_object(object.deref().base) {
        JSObject::transition_elements_kind(isolate, cast::<JSObject, JSAny, _, _>(object), map.elements_kind());
    }
    if is_store_in_array_literal_ic_kind(kind) {
        return_result_or_failure!(
            isolate,
            store_own_element(isolate, cast::<JSArray, JSAny, _, _>(object), key, value)
        );
    } else {
        // DCHECK(is_keyed_store_ic_kind(kind) || IsSetNamedICKind(kind) || is_define_keyed_own_ic_kind(kind));
        return_result_or_failure!(
            isolate,
            (if is_define_keyed_own_ic_kind(kind) {
                Runtime::define_object_own_property(
                    isolate,
                    object,
                    DirectHandle::from_handle(key),
                    value,
                    StoreOrigin::Named,
                )
            } else {
                Runtime::set_object_property(
                    isolate,
                    object,
                    DirectHandle::from_handle(key),
                    value,
                    StoreOrigin::MaybeKeyed,
                    nothing::<ShouldThrow>(),
                )
            })
        );
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FastCloneObjectMode {
    /// The clone has the same map as the input.
    IdenticalMap,
    /// The clone is the empty object literal.
    EmptyObject,
    /// The clone has an empty object literal map.
    DifferentMap,
    /// The source map is to complicated to handle.
    NotSupported,
    /// Returned by PreCheck
    MaybeSupported,
}

pub unsafe fn get_clone_mode_for_map_pre_check(
    map: DirectHandle<Map>,
    null_proto_literal: bool,
    isolate: Ptr<Isolate>,
) -> FastCloneObjectMode {
    if !is_js_object_map(map.deref()) {
        // Everything that produces the empty object literal can be supported since
        // we have a special case for that.
        if null_proto_literal {
            return FastCloneObjectMode::NotSupported;
        }
        return if is_null_or_undefined_map(map.deref())
            || is_boolean_map(map.deref())
            || is_heap_number_map(map.deref())
        {
            FastCloneObjectMode::EmptyObject
        } else {
            FastCloneObjectMode::NotSupported
        };
    }
    let elements_kind = map.elements_kind();
    if !is_smi_or_object_elements_kind(elements_kind) && !is_any_nonextensible_elements_kind(elements_kind) {
        return FastCloneObjectMode::NotSupported;
    }
    if !map.only_has_simple_properties() {
        return FastCloneObjectMode::NotSupported;
    }
    // TODO(olivf): Think about cases where cross-context copies are safe.
    if !map.belongs_to_same_native_context_as(isolate.context()) {
        return FastCloneObjectMode::NotSupported;
    }
    FastCloneObjectMode::MaybeSupported
}

pub unsafe fn get_clone_mode_for_map(
    map: DirectHandle<Map>,
    null_proto_literal: bool,
    isolate: Ptr<Isolate>,
) -> FastCloneObjectMode {
    let pre_check = get_clone_mode_for_map_pre_check(map, null_proto_literal, isolate);
    if !matches!(pre_check, FastCloneObjectMode::MaybeSupported) {
        return pre_check;
    }
    // The clone must always start from an object literal map, it must be an
    // instance of the object function, have the default prototype and not be a
    // prototype itself. Only if the source map fits that criterion we can
    // directly use it as the target map.
    let mut mode: FastCloneObjectMode = if map.instance_type() == instance_types::JS_OBJECT_TYPE
        && !is_any_nonextensible_elements_kind(map.elements_kind())
        && map.get_constructor().eq(isolate.object_function().deref().base.base)
        && map.prototype().base.base.eq(isolate.object_function_prototype().deref().base.base)
        && !map.is_prototype_map()
    {
        FastCloneObjectMode::IdenticalMap
    } else {
        FastCloneObjectMode::DifferentMap
    };
    if null_proto_literal || is_null(map.prototype().base) {
        mode = FastCloneObjectMode::DifferentMap;
    }
    let descriptors = map.instance_descriptors();
    let range = map.iterate_own_descriptors();
    let begin = range.begin();
    let end = range.end();
    while begin.ne(end) {
        let i = begin.deref();
        let details = descriptors.get_details(i);
        let key = descriptors.get_key(i);
        if !matches!(details.kind(), PropertyKind::Data) || !details.is_enumerable() || key.is_any_private_name() {
            return FastCloneObjectMode::NotSupported;
        }
        if !details.is_configurable() || details.is_read_only() {
            mode = FastCloneObjectMode::DifferentMap;
        }
        begin.inc();
    }
    // DCHECK_IMPLIES(mode == FastCloneObjectMode::IdenticalMap, !map->is_prototype_map());
    mode
}

pub unsafe fn can_cache_clone_target_map_transition(
    source_map: DirectHandle<Map>,
    target_map: optional_3<DirectHandle<Map>>,
    null_proto_literal: bool,
    isolate: Ptr<Isolate>,
) -> bool {
    if !V8_FLAGS.clone_object_sidestep_transitions.to_value() || null_proto_literal {
        return false;
    }
    // As of now any R/O source object should end up in the EmptyObject case, but
    // there is not really a way of ensuring it. Thus, we also check it below.
    // This is a performance dcheck. If it fails, the clone IC does not handle a
    // case it probably could.
    // TODO(olivf): Either remove that dcheck or move it to get_clone_mode_for_map.
    // DCHECK(!HeapLayout::in_read_only_space(*source_map));
    if HeapLayout::in_read_only_space(source_map.deref().base)
        || source_map.is_deprecated()
        || source_map.is_prototype_map()
    {
        return false;
    }
    if !target_map.to_bool() {
        return true;
    }
    check!(
        !HeapLayout::in_read_only_space((*target_map.deref_mut_2()).deref().base),
        c"!HeapLayout::InReadOnlySpace(**target_map)"
    );
    !target_map.deref_mut_2().is_deprecated()
}

/// Check if an object with `source_map` can be cloned by `fast_clone_js_object`
/// when the result shall have `target_map`. Optionally `override_map` is the map
/// of an already existing object that will be written into. If no `override_map`
/// is given, we assume that a fresh target object can be allocated with
/// already the correct `target_map`.
pub unsafe fn can_fast_clone_object_to_object_literal(
    source_map: DirectHandle<Map>,
    target_map: DirectHandle<Map>,
    override_map: DirectHandle<Map>,
    null_proto_literal: bool,
    isolate: Ptr<Isolate>,
) -> bool {
    // DCHECK(!target_map->is_deprecated());
    // DCHECK(source_map->only_has_simple_properties());
    // DCHECK(!source_map->is_inobject_slack_tracking_in_progress());
    // DCHECK(!target_map->is_inobject_slack_tracking_in_progress());
    // DCHECK_EQ(target_map->map(), source_map->map());
    // DCHECK_EQ(target_map->get_constructor(), *isolate->object_function());
    // DCHECK_IMPLIES(!null_proto_literal, target_map->prototype() == *isolate->object_function_prototype());
    // Ensure source and target have identical binary representation of properties
    // and elements as the IC relies on copying the raw bytes. This also excludes
    // cases with non-enumerable properties or accessors on the source object.
    if source_map.instance_type() != instance_types::JS_OBJECT_TYPE
        || target_map.instance_type() != instance_types::JS_OBJECT_TYPE
        || !target_map.only_has_simple_properties()
        || !target_map.has_fast_elements()
    {
        return false;
    }
    if !override_map.is_null() {
        // No cross-context object reuse.
        if target_map.map().base.base.ne(override_map.map().base.base) {
            return false;
        }
        // In case we want to clone into an existing target object, we must ensure
        // that this existing object has a compatible size. In particular we cannot
        // shrink or grow the already given object. We also exclude a different
        // start offset, since this doesn't allow us to change the object in-place
        // in a GC safe way.
        // DCHECK_EQ(*override_map, isolate->object_function()->initial_map());
        // DCHECK(override_map->instance_type() == JS_OBJECT_TYPE);
        // DCHECK_EQ(override_map->number_of_own_descriptors(), 0);
        // DCHECK(!override_map->is_inobject_slack_tracking_in_progress());
        if override_map.instance_size() != target_map.instance_size()
            || override_map.get_in_object_properties_start_in_words()
                != target_map.get_in_object_properties_start_in_words()
        {
            return false;
        }
    }
    // There are no transitions between prototype maps.
    if source_map.is_prototype_map() || target_map.is_prototype_map() {
        return false;
    }
    // Exclude edge-cases like not copying a __proto__ property.
    if source_map.number_of_own_descriptors() != target_map.number_of_own_descriptors() {
        return false;
    }
    // Check that the source inobject properties fit into the target.
    let source_used_inobj_properties =
        source_map.get_in_object_properties().wrapping_sub(source_map.unused_in_object_properties());
    let target_used_inobj_properties =
        target_map.get_in_object_properties().wrapping_sub(target_map.unused_in_object_properties());
    if source_used_inobj_properties != target_used_inobj_properties {
        return false;
    }
    // The properties backing store must be of the same size as the clone ic again
    // blindly copies it.
    if source_map.has_out_of_object_properties() != target_map.has_out_of_object_properties()
        || (target_map.has_out_of_object_properties()
            && source_map.unused_property_fields() != target_map.unused_property_fields())
    {
        return false;
    }
    let descriptors = source_map.instance_descriptors();
    let target_descriptors = target_map.instance_descriptors();
    let range = target_map.iterate_own_descriptors();
    let begin = range.begin();
    let end = range.end();
    while begin.ne(end) {
        let i = begin.deref();
        if descriptors.get_key(i).base.base.ne(target_descriptors.get_key(i).base.base) {
            return false;
        }
        let details = descriptors.get_details(i);
        let target_details = target_descriptors.get_details(i);
        rt::dcheck!(matches!(details.kind(), PropertyKind::Data));
        rt::dcheck!(matches!(target_details.kind(), PropertyKind::Data));
        let type_ = descriptors.get_field_type(i);
        let target_type = target_descriptors.get_field_type(i);
        // This DCHECK rests on the fact that we only clear field types when there
        // are no instances of the host map left. Thus, to enter the clone IC at
        // least one object of the source map needs to be created, which in turn
        // will re-initialize the source maps field type. This is guaranteed to also
        // update the target map through the sidestep transition, unless the target
        // map is deprecated.
        rt::dcheck!(!is_none(type_));
        rt::dcheck!(!is_none(target_type));
        // Field updates don't generalize across prototype transitions, because the
        // transitions happen on root maps (i.e., before any field is added). In
        // other words we cannot rely on changes in the source map propagating to
        // the target map when there is a set_prototype involved.
        let prototype_transition_is_shortcutted = source_map.prototype().base.base.ne(target_map.prototype().base.base);
        if !prototype_transition_is_shortcutted
            && can_cache_clone_target_map_transition(
                source_map,
                optional_3::from_value_2(target_map),
                null_proto_literal,
                isolate,
            )
        {
            if !details.representation().fits_into(target_details.representation())
                || (target_details.representation().is_double() && details.representation().is_smi())
            {
                return false;
            }
            if !FieldType::now_is(type_, target_type) {
                return false;
            }
        } else {
            // In the case we cannot connect the maps in the transition tree (e.g.,
            // the clone also involves a proto transition) we cannot keep track of
            // representation dependencies. We can only allow the most generic target
            // representation. The same goes for field types.
            if !details.representation().most_generic_in_place_change().equals(target_details.representation())
                || !is_any(target_type)
            {
                return false;
            }
        }
        begin.inc();
    }
    true
}

pub unsafe fn clone_object_slow_path(
    isolate: Ptr<Isolate>,
    source: DirectHandle<Object, Handle<Object>>,
    flags: i32,
) -> MaybeDirectHandle<JSObject> {
    let new_object: DirectHandle<JSObject> = if (flags & ObjectLiteral::HAS_NULL_PROTOTYPE as i32) != 0 {
        <DirectHandle<JSObject>>::from_handle(isolate.factory().new_js_object_with_null_proto())
    } else if is_js_object(source.deref_object())
        && cast::<JSObject, Object, _, Tagged<JSObject>>(source.deref_object()).map().only_has_simple_properties()
    {
        let source_map = cast::<JSObject, Object, _, Tagged<JSObject>>(source.deref_object()).map();
        // TODO(olivf, chrome:1204540) It might be interesting to pick a map with
        // more properties, depending how many properties are added by the
        // surrounding literal.
        let properties = source_map.get_in_object_properties().wrapping_sub(source_map.unused_in_object_properties());
        let map = <DirectHandle<Map>>::from_handle(
            isolate
                .factory()
                .object_literal_map_from_cache(DirectHandle::from_handle(isolate.native_context()), properties),
        );
        <DirectHandle<JSObject>>::from_handle(isolate.factory().new_fast_or_slow_js_object_from_map(map))
    } else {
        let constructor = <DirectHandle<JSFunction>>::with_object(isolate.native_context().object_function(), isolate);
        <DirectHandle<JSObject>>::from_handle(isolate.factory().new_js_object(
            constructor,
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ))
    };
    if is_null_or_undefined(source.deref_object()) {
        return MaybeDirectHandle::from_direct_handle(new_object);
    }
    maybe_return!(
        JSReceiver::set_or_copy_data_properties(
            isolate,
            DirectHandle::from_direct_handle_js_object(new_object),
            source,
            PropertiesEnumerationMode::PropertyAdditionOrder,
            Vector::new(),
            false
        ),
        MaybeDirectHandle::<JSObject>::new()
    );
    MaybeDirectHandle::from_direct_handle(new_object)
}

pub unsafe fn runtime_clone_object_ic_slow(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_clone_object_ic_slow_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_clone_object_ic_slow_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let source = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
    let flags = args.smi_value_at(1);
    return_result_or_failure_3!(isolate, clone_object_slow_path(isolate, source, flags));
}

pub unsafe fn get_clone_target_map_clone_object(
    isolate: Ptr<Isolate>,
    source_map: DirectHandle<Map>,
    override_map: DirectHandle<Map>,
) -> TaggedObject {
    if !V8_FLAGS.clone_object_sidestep_transitions.to_value() {
        return TaggedObject::from_tagged_impl(SideStepTransition::EMPTY.base);
    }
    // Ensure we can follow the sidestep transition NativeContext-wise.
    if !source_map.belongs_to_same_native_context_as(isolate.context()) {
        return TaggedObject::from_tagged_impl(SideStepTransition::EMPTY.base);
    }
    let mut result = TaggedObject::from_tagged_impl(SideStepTransition::EMPTY.base);
    let transitions = TransitionsAccessor::new(isolate, source_map.deref(), false);
    if transitions.has_side_step_transitions() {
        result = transitions.get_side_step_transition(SideStepTransitionKind::CloneObject);
        if result.is_heap_object_strong() {
            // Exclude deprecated maps.
            let map = cast::<Map, HeapObject, _, Tagged<Map>>(result.get_heap_object_strong());
            let is_valid = !map.is_deprecated();
            // In the case of object assign we need to check the prototype validity
            // cell on the override map. If the override map changed we cannot assume
            // that it is correct to set all properties without any getter/setter in
            // the prototype chain interfering.
            if is_valid {
                if result.is_heap_object_strong() {
                    let _cmp = matches!(
                        get_clone_mode_for_map_pre_check(source_map, false, isolate),
                        FastCloneObjectMode::MaybeSupported
                    );
                    rt::check!(_cmp, v8_fatal, c"GetCloneModeForMapPreCheck(source_map, false, isolate) == FastCloneObjectMode::kMaybeSupported");
                }
            } else {
                result.assign(SideStepTransition::EMPTY.base);
            }
        }
    }
    result
}

pub unsafe fn get_clone_target_map_object_assign(
    isolate: Ptr<Isolate>,
    source_map: DirectHandle<Map>,
    override_map: DirectHandle<Map>,
) -> TaggedObject {
    if !V8_FLAGS.clone_object_sidestep_transitions.to_value() {
        return TaggedObject::from_tagged_impl(SideStepTransition::EMPTY.base);
    }
    // Ensure we can follow the sidestep transition NativeContext-wise.
    if !source_map.belongs_to_same_native_context_as(isolate.context()) {
        return TaggedObject::from_tagged_impl(SideStepTransition::EMPTY.base);
    }
    let mut result = TaggedObject::from_tagged_impl(SideStepTransition::EMPTY.base);
    let transitions = TransitionsAccessor::new(isolate, source_map.deref(), false);
    if transitions.has_side_step_transitions() {
        result = transitions.get_side_step_transition(SideStepTransitionKind::ObjectAssign);
        if result.is_heap_object_strong() {
            // Exclude deprecated maps.
            let map = cast::<Map, HeapObject, _, Tagged<Map>>(result.get_heap_object_strong());
            let mut is_valid = !map.is_deprecated();
            // In the case of object assign we need to check the prototype validity
            // cell on the override map. If the override map changed we cannot assume
            // that it is correct to set all properties without any getter/setter in
            // the prototype chain interfering.
            if is_valid {
                // DCHECK_EQ(*override_map, isolate->object_function()->initial_map());
                let validity_cell =
                    transitions.get_side_step_transition(SideStepTransitionKind::ObjectAssignValidityCell);
                is_valid = validity_cell.is_heap_object_strong()
                    && cast::<Cell, Object, _, Tagged<Cell>>(validity_cell)
                        .maybe_value()
                        .ne(Map::PROTOTYPE_CHAIN_INVALID.base);
            }
            if is_valid {
                if result.is_heap_object_strong() {
                    let _cmp = matches!(
                        get_clone_mode_for_map_pre_check(source_map, false, isolate),
                        FastCloneObjectMode::MaybeSupported
                    );
                    rt::check!(_cmp, v8_fatal, c"GetCloneModeForMapPreCheck(source_map, false, isolate) == FastCloneObjectMode::kMaybeSupported");
                }
            } else {
                result.assign(SideStepTransition::EMPTY.base);
            }
        }
    }
    result
}

pub unsafe fn set_clone_target_map_clone_object(
    isolate: Ptr<Isolate>,
    source_map: DirectHandle<Map>,
    new_target_map: DirectHandle<Map>,
    override_map: DirectHandle<Map>,
) {
    if !V8_FLAGS.clone_object_sidestep_transitions.to_value() {
        return;
    }
    // DCHECK(can_cache_clone_target_map_transition(source_map, new_target_map, false, isolate));
    // DCHECK_EQ(get_clone_target_map<kind>(isolate, source_map, override_map), SideStepTransition::Empty);
    // DCHECK(!new_target_map->is_deprecated());
    // Adding this transition also ensures that when the source map field
    // generalizes, we also generalize the target map.
    // DCHECK(is_smi_or_object_elements_kind(new_target_map->elements_kind()));
    TransitionsAccessor::ensure_has_side_step_transitions(isolate, source_map);
    let transitions = TransitionsAccessor::new(isolate, source_map.deref(), false);
    transitions.set_side_step_transition(
        SideStepTransitionKind::CloneObject,
        TaggedObject::from_tagged_impl(new_target_map.deref().base.base),
    );
    // DCHECK_EQ(get_clone_target_map<kind>(isolate, source_map, override_map), *new_target_map);
}

pub unsafe fn set_clone_target_map_object_assign(
    isolate: Ptr<Isolate>,
    source_map: DirectHandle<Map>,
    new_target_map: DirectHandle<Map>,
    override_map: DirectHandle<Map>,
) {
    if !V8_FLAGS.clone_object_sidestep_transitions.to_value() {
        return;
    }
    // DCHECK(can_cache_clone_target_map_transition(source_map, new_target_map, false, isolate));
    // DCHECK_EQ(get_clone_target_map<kind>(isolate, source_map, override_map), SideStepTransition::Empty);
    // DCHECK(!new_target_map->is_deprecated());
    // Adding this transition also ensures that when the source map field
    // generalizes, we also generalize the target map.
    // DCHECK(is_smi_or_object_elements_kind(new_target_map->elements_kind()));
    // Since we only clone into empty object literals we only need one validity
    // cell on that prototype chain.
    // DCHECK_EQ(*override_map, isolate->object_function()->initial_map());
    let validity_cell = <DirectHandle<Cell>>::from_handle(cast::<Cell, Union<Smi, Cell>, _, Handle_2<Cell>>(
        Map::get_or_create_prototype_chain_validity_cell(override_map, isolate, Ptr::null()),
    ));
    TransitionsAccessor::ensure_has_side_step_transitions(isolate, source_map);
    let transitions = TransitionsAccessor::new(isolate, source_map.deref(), false);
    transitions.set_side_step_transition(
        SideStepTransitionKind::ObjectAssign,
        TaggedObject::from_tagged_impl(new_target_map.deref().base.base),
    );
    transitions.set_side_step_transition(
        SideStepTransitionKind::ObjectAssignValidityCell,
        TaggedObject::from_tagged_impl(validity_cell.deref().base.base),
    );
    // DCHECK_EQ(get_clone_target_map<kind>(isolate, source_map, override_map), *new_target_map);
}

pub unsafe fn set_clone_target_map_unsupported<const KIND: u32>(
    isolate: Ptr<Isolate>,
    source_map: DirectHandle<Map>,
    override_map: DirectHandle<Map>,
) {
    if !V8_FLAGS.clone_object_sidestep_transitions.to_value() {
        return;
    }
    // DCHECK_EQ(get_clone_target_map<kind>(isolate, source_map, override_map), SideStepTransition::Empty);
    // DCHECK(can_cache_clone_target_map_transition(source_map, {}, false, isolate));
    // Adding this transition also ensures that when the source map field
    // generalizes, we also generalize the target map.
    TransitionsAccessor::ensure_has_side_step_transitions(isolate, source_map);
    Ptr::to(&mut TransitionsAccessor::new(isolate, source_map.deref(), false)).set_side_step_transition(
        SideStepTransitionKind::from_raw(KIND),
        TaggedObject::from_tagged_impl(SideStepTransition::UNREACHABLE.base),
    );
    // DCHECK_EQ(get_clone_target_map<kind>(isolate, source_map, override_map), SideStepTransition::UNREACHABLE);
}

pub unsafe fn runtime_clone_object_ic_miss(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_clone_object_ic_miss_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_clone_object_ic_miss_impl(args: RuntimeArguments, mut isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(4, args.length());
    let source = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
    let flags = args.smi_value_at(1);
    if !migrate_deprecated(isolate, source) {
        let maybe_vector = args.at::<HeapObject, Handle_2<HeapObject>>(3);
        let mut nexus = OptionalFeedbackNexus::new();
        if is_feedback_vector_heap_object(maybe_vector.deref_heap_object()) {
            let index = args.tagged_index_value_at(2);
            let mut slot = FeedbackVector::to_slot(index as isize);
            nexus.emplace_isolate(
                isolate.p(),
                Ptr::to(&mut cast::<FeedbackVector, HeapObject, _, Handle_2<FeedbackVector>>(maybe_vector)),
                slot.p(),
            );
        }
        if !is_smi_object(source.deref_object())
            && (!nexus.to_bool_3() || !nexus.arrow_mut_feedback_nexus().is_megamorphic())
        {
            let null_proto_literal = (flags & ObjectLiteral::HAS_NULL_PROTOTYPE as i32) != 0;
            let source_map =
                Handle_2::with_object(cast::<HeapObject, Object, _, DirectHandle<HeapObject>>(source).map(), isolate);
            // In case we are still slack tracking let's defer a decision. The fast
            // case does not support it.
            if !source_map.is_inobject_slack_tracking_in_progress() {
                let update_nexus = {
                    let nexus = nexus.p();
                    move |target_map: Handle<Object>| {
                        if !nexus.to_bool_3() {
                            return;
                        }
                        nexus.arrow_mut_feedback_nexus().configure_clone_object(
                            DirectHandle::from_handle(source_map),
                            Ptr::to(&mut MaybeObjectHandle::with_object(target_map)),
                        );
                    }
                };
                let mut unsupported = false;
                if !null_proto_literal {
                    let maybe_target = get_clone_target_map_clone_object(
                        isolate,
                        DirectHandle::from_handle(source_map),
                        DirectHandle::new(),
                    );
                    if maybe_target.eq(SideStepTransition::UNREACHABLE.base) {
                        unsupported = true;
                    } else if maybe_target.ne(SideStepTransition::EMPTY.base) {
                        let target = handle::<_, Handle_2<Map>>(
                            cast::<Map, HeapObject, _, Tagged<Map>>(maybe_target.get_heap_object_strong()),
                            isolate,
                        );
                        update_nexus(Handle::<Object>::from_handle(target));
                        return TaggedObject::from_tagged_impl(target.deref().base.base);
                    }
                }
                let clone_mode: FastCloneObjectMode = if unsupported {
                    FastCloneObjectMode::NotSupported
                } else {
                    get_clone_mode_for_map(DirectHandle::from_handle(source_map), null_proto_literal, isolate)
                };
                let update_state = {
                    let isolate = isolate.p();
                    move |target_map: Handle_2<Map>| {
                        update_nexus(Handle::<Object>::from_handle(target_map));
                        if can_cache_clone_target_map_transition(
                            DirectHandle::from_handle(source_map),
                            optional_3::from_value_3::<_, Map>(target_map),
                            null_proto_literal,
                            *isolate,
                        ) {
                            set_clone_target_map_clone_object(
                                *isolate,
                                DirectHandle::from_handle(source_map),
                                DirectHandle::from_handle(target_map),
                                DirectHandle::new(),
                            );
                        }
                    }
                };
                match clone_mode {
                    FastCloneObjectMode::IdenticalMap => {
                        update_state(source_map);
                        // When returning a map the IC miss handler re-starts from the top.
                        return TaggedObject::from_tagged_impl(source_map.deref().base.base);
                    }
                    FastCloneObjectMode::EmptyObject => {
                        update_nexus(Handle::<Object>::from_handle_smi(handle(Smi::zero(), isolate)));
                        let mut result = <DirectHandle<JSObject>>::new();
                        let isolate_2 = isolate;
                        if !clone_object_slow_path(isolate, source, flags).to(result.p()) {
                            rt::dcheck!(isolate_2.has_exception());
                            return TaggedObject::from_tagged_impl(
                                ReadOnlyRoots::from_isolate(isolate_2).exception().base.base.base,
                            );
                        }
                        rt::dcheck!(!isolate_2.has_exception());
                        return TaggedObject::from_tagged_impl(result.deref().base.base);
                    }
                    FastCloneObjectMode::DifferentMap => {
                        let mut res = DirectHandle::<Object, Handle<Object>>::new();
                        let isolate_2 = isolate;
                        if !clone_object_slow_path(isolate, source, flags).to_js_object(res.p()) {
                            // DCHECK((isolate)->has_exception());
                            return TaggedObject::from_tagged_impl(
                                ReadOnlyRoots::from_isolate(isolate_2).exception().base.base.base,
                            );
                        }
                        let result_map = Handle_2::with_object(
                            cast::<HeapObject, Object, _, DirectHandle<HeapObject>>(res).map(),
                            isolate,
                        );
                        if result_map.is_inobject_slack_tracking_in_progress() {
                            return res.deref_object();
                        }
                        if can_fast_clone_object_to_object_literal(
                            DirectHandle::from_handle(source_map),
                            DirectHandle::from_handle(result_map),
                            DirectHandle::new(),
                            null_proto_literal,
                            isolate,
                        ) {
                            // DCHECK(result_map->only_has_simple_properties());
                            // DCHECK_EQ(source_map->get_in_object_properties() - source_map->unused_in_object_properties(),
                            //     result_map->get_in_object_properties() - result_map->unused_in_object_properties());
                            update_state(result_map);
                        } else {
                            if can_cache_clone_target_map_transition(
                                DirectHandle::from_handle(source_map),
                                optional_3::new(),
                                null_proto_literal,
                                isolate,
                            ) {
                                set_clone_target_map_unsupported::<{ SideStepTransitionKind::CloneObject as u32 }>(
                                    isolate,
                                    DirectHandle::from_handle(source_map),
                                    DirectHandle::new(),
                                );
                            }
                            if nexus.to_bool_3() {
                                nexus.arrow_mut_feedback_nexus().configure_megamorphic();
                            }
                        }
                        return res.deref_object();
                    }
                    FastCloneObjectMode::NotSupported => {}
                    FastCloneObjectMode::MaybeSupported => {
                        unreachable!();
                    }
                }
                rt::dcheck!(matches!(clone_mode, FastCloneObjectMode::NotSupported));
                if nexus.to_bool_3() {
                    nexus.arrow_mut_feedback_nexus().configure_megamorphic();
                }
            }
        }
    }
    let mut result = <DirectHandle<JSObject>>::new();
    let isolate_2 = isolate;
    if !clone_object_slow_path(isolate, source, flags).to(result.p()) {
        // DCHECK(__isolate__->has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate_2).exception().base.base.base);
    }
    // DCHECK(!__isolate__->has_exception());
    return TaggedObject::from_tagged_impl(result.deref().base.base);
}

pub unsafe fn runtime_store_callback_property(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_store_callback_property_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_store_callback_property_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let receiver = <DirectHandle<JSObject>>::from_handle(args.at::<JSObject, Handle_2<JSObject>>(0));
    let holder = <DirectHandle<JSObject>>::from_handle(args.at::<JSObject, Handle_2<JSObject>>(1));
    let info = <DirectHandle<AccessorInfo>>::from_handle(args.at::<AccessorInfo, Handle_2<AccessorInfo>>(2));
    let name = <DirectHandle<Name>>::from_handle(args.at::<Name, Handle_2<Name>>(3));
    let value = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(4));
    let _scope = rt::scoped(HandleScope::new(isolate));
    let should_throw = nothing::<ShouldThrow>();
    rt::object!(
        arguments = PropertyCallbackArguments::construct_with_should_throw(isolate, holder.deref(), should_throw)
    );
    let result = arguments.call_accessor_setter(isolate, info, name, value);
    return_failure_if_exception!(isolate);
    if !result && matches!(get_should_throw(isolate, should_throw), ShouldThrow::ThrowOnError) {
        // Throw type_error if necessary in case the callback failed
        // to set the property.
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_2_args_js_object_direct_handle(
                MessageTemplate::StrictCannotSetProperty,
                name,
                receiver
            )
        );
    }
    value.deref_object()
}

pub unsafe fn maybe_can_clone_object_for_object_assign(
    source: DirectHandle<JSReceiver>,
    source_map: DirectHandle<Map>,
    target: DirectHandle<JSReceiver>,
    isolate: Ptr<Isolate>,
) -> bool {
    let clone_mode = get_clone_mode_for_map(source_map, false, isolate);
    match clone_mode {
        FastCloneObjectMode::IdenticalMap | FastCloneObjectMode::DifferentMap => {}
        FastCloneObjectMode::NotSupported => return false,
        FastCloneObjectMode::EmptyObject | FastCloneObjectMode::MaybeSupported => {
            // Cannot happen since we should only be called with JSObjects.
            unreachable!();
        }
    }
    // We need to be sure that there are no setters or other nastiness installed
    // on the Object.prototype which clash with the properties we intende to copy.
    let mut keys = <DirectHandle<FixedArray>>::new();
    let res = KeyAccumulator::get_keys_isolate(
        isolate,
        source,
        KeyCollectionMode::OwnOnly,
        ONLY_ENUMERABLE,
        GetKeysConversion::KeepNumbers,
        false,
        false,
    );
    check!(res.to_handle_direct_handle(keys.p()), c"res.ToHandle(&keys)");
    let keys_len = *Ptr::to(&mut keys.ulength()).value_move();
    for i in 0..keys_len {
        let next_key = Handle::<Object>::with_object_object(keys.get(i), isolate);
        rt::local!(PropertyKey, key = PropertyKey::construct::<Object, Handle<Object>>(isolate, next_key));
        rt::local!(
            it = LookupIterator::construct_with_key(
                isolate,
                DirectHandle::from_direct_handle_js_receiver(target),
                *key,
                LookupIteratorConfiguration::DEFAULT
            )
        );
        match it.state() {
            LookupIteratorState::NOT_FOUND => {}
            LookupIteratorState::DATA => {
                if (it.property_attributes() & READ_ONLY) as i32 != 0 {
                    return false;
                }
            }
            LookupIteratorState::MODULE_NAMESPACE
            | LookupIteratorState::INTERCEPTOR
            | LookupIteratorState::TRANSITION
            | LookupIteratorState::ACCESS_CHECK
            | LookupIteratorState::JSPROXY
            | LookupIteratorState::WASM_OBJECT
            | LookupIteratorState::TYPED_ARRAY_INDEX_NOT_FOUND
            | LookupIteratorState::ACCESSOR => return false,
            LookupIteratorState::STRING_LOOKUP_START_OBJECT => {
                unreachable!();
            }
        }
    }
    true
}

/// Returns one of:
/// * A map to be used with fast_clone_js_object
/// * Undefined if fast cloning is not possible
/// * True if assignment must be skipped (i.e., the runtime already did it)
pub unsafe fn runtime_object_assign_try_fastcase(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    // Returns one of:
    // * A map to be used with fast_clone_js_object
    // * Undefined if fast cloning is not possible
    // * True if assignment must be skipped (i.e., the runtime already did it)
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_object_assign_try_fastcase_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_object_assign_try_fastcase_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let source = cast::<JSReceiver, Object, _, Handle_2<JSReceiver>>(args.at::<Object, Handle<Object>>(0));
    let target = cast::<JSReceiver, Object, _, Handle_2<JSReceiver>>(args.at::<Object, Handle<Object>>(1));
    // DCHECK(is_js_object(*source));
    // DCHECK(is_js_object(*target));
    let source_map = handle::<_, Handle_2<Map>>(source.map(), isolate);
    let target_map = handle::<_, Handle_2<Map>>(target.map(), isolate);
    // DCHECK_EQ(target_map->number_of_own_descriptors(), 0);
    // DCHECK(!source_map->is_dictionary_map());
    // DCHECK(!target_map->is_dictionary_map());
    // DCHECK(!source_map->is_deprecated());
    // DCHECK(!target_map->is_deprecated());
    // DCHECK(target_map->is_extensible());
    // DCHECK(!IsUndefined(*source) && !is_null(*source));
    // DCHECK(source_map->belongs_to_same_native_context_as(isolate->context()));
    let roots = ReadOnlyRoots::from_isolate(isolate);
    let maybe_clone_target = get_clone_target_map_object_assign(
        isolate,
        DirectHandle::from_handle(source_map),
        DirectHandle::from_handle(target_map),
    );
    if maybe_clone_target.eq(SideStepTransition::UNREACHABLE.base) {
        return TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base);
    } else if maybe_clone_target.ne(SideStepTransition::EMPTY.base) {
        return TaggedObject::from_tagged_impl(
            cast::<Map, HeapObject, _, Tagged<Map>>(maybe_clone_target.get_heap_object_strong()).base.base,
        );
    }
    let update_cache = move |clone_target_map: Handle_2<Map>| {
        if can_cache_clone_target_map_transition(
            DirectHandle::from_handle(source_map),
            optional_3::from_value_3::<_, Map>(clone_target_map),
            false,
            isolate,
        ) {
            set_clone_target_map_object_assign(
                isolate,
                DirectHandle::from_handle(source_map),
                DirectHandle::from_handle(clone_target_map),
                DirectHandle::from_handle(target_map),
            );
        }
    };
    let update_cache_not_clonable = move || {
        if can_cache_clone_target_map_transition(
            DirectHandle::from_handle(source_map),
            optional_3::new(),
            false,
            isolate,
        ) {
            set_clone_target_map_unsupported::<{ SideStepTransitionKind::ObjectAssign as u32 }>(
                isolate,
                DirectHandle::from_handle(source_map),
                DirectHandle::from_handle(target_map),
            );
        }
    };
    // In case we are still slack tracking let's defer a decision. The fast case
    // does not support it.
    if source_map.is_inobject_slack_tracking_in_progress() || target_map.is_inobject_slack_tracking_in_progress() {
        return TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base);
    }
    if maybe_can_clone_object_for_object_assign(
        DirectHandle::from_handle(source),
        DirectHandle::from_handle(source_map),
        DirectHandle::from_handle(target),
        isolate,
    ) {
        check!(target.map().only_has_simple_properties(), c"target->map()->OnlyHasSimpleProperties()");
        JSReceiver::set_or_copy_data_properties(
            isolate,
            DirectHandle::from_handle(target),
            DirectHandle::from_handle_js_receiver(source),
            PropertiesEnumerationMode::EnumerationOrder,
            Vector::new(),
            true,
        );
        // DCHECK(res.from_just());
        let clone_target_map = handle::<_, Handle_2<Map>>(target.map(), isolate);
        if clone_target_map.is_inobject_slack_tracking_in_progress() {
            return TaggedObject::from_tagged_impl(roots.true_value().base.base.base);
        }
        if can_fast_clone_object_to_object_literal(
            DirectHandle::from_handle(source_map),
            DirectHandle::from_handle(clone_target_map),
            DirectHandle::from_handle(target_map),
            false,
            isolate,
        ) {
            check!(target.map().only_has_simple_properties(), c"target->map()->OnlyHasSimpleProperties()");
            update_cache(clone_target_map);
        } else {
            update_cache_not_clonable();
        }
        // We already did the copying here. Thus, returning true to cause the
        // CSA builtin to skip assigning anything.
        return TaggedObject::from_tagged_impl(roots.true_value().base.base.base);
    }
    update_cache_not_clonable();
    TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base)
}

/// Loads a property with an interceptor performing post interceptor
/// lookup if interceptor failed.
pub unsafe fn runtime_load_property_past_interceptor(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    // Loads a property with an interceptor performing post interceptor
    // lookup if interceptor failed.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_load_property_past_interceptor_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_load_property_past_interceptor_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(6, args.length());
    let name = <DirectHandle<Name>>::from_handle(args.at::<Name, Handle_2<Name>>(0));
    let receiver = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(args.at::<JSAny, Handle<JSAny>>(1));
    let holder = <DirectHandle<JSObject>>::from_handle(args.at::<JSObject, Handle_2<JSObject>>(2));
    let interceptor =
        <DirectHandle<InterceptorInfo>>::from_handle(args.at::<InterceptorInfo, Handle_2<InterceptorInfo>>(3));
    // If the interceptor hasn't handled the store request then
    //  - for non-masking interceptor the lookup is over,
    //  - for masking interceptor the store lookup needs to be proceed past the
    //    interceptor.
    if !interceptor.non_masking() {
        rt::local!(
            it = LookupIterator::construct_with_lookup_start_object(
                isolate,
                receiver,
                name,
                DirectHandle::from_direct_handle_js_object(holder),
                LookupIteratorConfiguration::DEFAULT
            )
        );
        // Skip any lookup work until we hit the interceptor.
        while !matches!(it.state(), LookupIteratorState::INTERCEPTOR) {
            rt::dcheck!(!matches!(it.state(), LookupIteratorState::ACCESS_CHECK) || it.has_access());
            check!(it.is_found(), c"it.IsFound()");
            it.next();
        }
        // Skip past the interceptor.
        it.next();
        let mut result = DirectHandle::<Object, Handle<Object>>::new();
        assign_return_failure_on_exception_4!(isolate, result.p(), Object::get_property(it, false));
        if it.is_found() {
            return result.deref_object();
        }
    }
    let slot = args.tagged_index_value_at(4);
    let vector = <DirectHandle<FeedbackVector>>::from_handle(args.at::<FeedbackVector, Handle_2<FeedbackVector>>(5));
    let vector_slot = FeedbackVector::to_slot(slot as isize);
    let slot_kind = vector.get_kind(vector_slot);
    // It could actually be any kind of load IC slot here but the predicate
    // handles all the cases properly.
    if !LoadIC::should_throw_reference_error_with_kind(slot_kind) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    // Throw a reference error.
    throw_new_error_return_failure!(
        isolate,
        new_reference_error_with_args_name_direct_handle(MessageTemplate::NotDefined, name)
    );
}

pub unsafe fn runtime_store_property_past_interceptor(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_store_property_past_interceptor_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_store_property_past_interceptor_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(4, args.length());
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
    let receiver = <DirectHandle<JSObject>>::from_handle(args.at::<JSObject, Handle_2<JSObject>>(1));
    let name = <DirectHandle<Name>>::from_handle(args.at::<Name, Handle_2<Name>>(2));
    let interceptor =
        <DirectHandle<InterceptorInfo>>::from_handle(args.at::<InterceptorInfo, Handle_2<InterceptorInfo>>(3));
    let holder = receiver;
    let non_masking = interceptor.non_masking();
    // If the interceptor hasn't handled the store request then
    //  - for non-masking interceptor the lookup is over and we should proceed
    //    adding property to the receiver,
    //  - for masking interceptor the store lookup needs to be proceed past the
    //    interceptor.
    let config: LookupIteratorConfiguration = if non_masking {
        LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
    } else {
        LookupIteratorConfiguration::DEFAULT
    };
    rt::local!(
        it = LookupIterator::construct_with_lookup_start_object(
            isolate,
            DirectHandle::from_direct_handle_js_object(receiver),
            name,
            DirectHandle::from_direct_handle_js_object(holder),
            config
        )
    );
    // Skip past any access check on the receiver - they were already done
    // by the IC dispatcher.
    while matches!(it.state(), LookupIteratorState::ACCESS_CHECK) {
        rt::dcheck!(it.has_access());
        it.next();
    }
    if !non_masking {
        // Skip past the interceptor on the interceptor_holder.
        rt::dcheck!(matches!(it.state(), LookupIteratorState::INTERCEPTOR));
        it.next();
    }
    maybe_return!(
        Object::set_property(it, value, StoreOrigin::Named, nothing::<ShouldThrow>()),
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    value.deref_object()
}

pub unsafe fn runtime_load_element_with_interceptor(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_load_element_with_interceptor_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_load_element_with_interceptor_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    // TODO(verwaest): This should probably get the holder and receiver as input.
    let _scope = rt::scoped(HandleScope::new(isolate));
    let holder = <DirectHandle<JSObject>>::from_handle(args.at::<JSObject, Handle_2<JSObject>>(0));
    // This function is called only for receiver-is-holder case.
    let receiver = holder;
    rt::dcheck!(args.smi_value_at(1) >= 0);
    let index = args.smi_value_at(1) as u32;
    let interceptor = <DirectHandle<InterceptorInfo>>::with_object(holder.get_indexed_interceptor(), isolate);
    rt::object!(arguments = PropertyCallbackArguments::construct(isolate, holder.deref()));
    let mut result = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_any(arguments.call_indexed_getter(
        isolate,
        interceptor,
        index,
    ));
    // An exception was thrown in the interceptor. Propagate.
    return_failure_if_exception_detector!(isolate);
    if result.is_null() {
        rt::local!(
            it = LookupIterator::construct_with_index_and_lookup_start_object(
                isolate,
                DirectHandle::from_direct_handle_js_object(receiver),
                index as usize,
                DirectHandle::from_direct_handle_js_object(holder),
                LookupIteratorConfiguration::DEFAULT
            )
        );
        rt::dcheck!(matches!(it.state(), LookupIteratorState::INTERCEPTOR));
        it.next();
        assign_return_failure_on_exception_4!(isolate, result.p(), Object::get_property(it, false));
    }
    result.deref_object()
}

pub unsafe fn runtime_keyed_has_ic_miss(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_keyed_has_ic_miss_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_keyed_has_ic_miss_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(4, args.length());
    // Runtime functions don't follow the IC's calling convention.
    let receiver = args.at::<JSAny, Handle<JSAny>>(0);
    let key = args.at::<Object, Handle<Object>>(1);
    let slot = args.tagged_index_value_at(2);
    let maybe_vector = args.at::<HeapObject, Handle_2<HeapObject>>(3);
    let mut vector = Handle_2::<FeedbackVector>::new();
    if !is_undefined(maybe_vector.deref_heap_object()) {
        rt::dcheck!(is_feedback_vector_heap_object(maybe_vector.deref_heap_object()));
        vector = cast::<FeedbackVector, HeapObject, _, Handle_2<FeedbackVector>>(maybe_vector);
    }
    let vector_slot = FeedbackVector::to_slot(slot as isize);
    rt::object!(ic = KeyedLoadIC::construct(isolate, vector, vector_slot, FeedbackSlotKind::HasKeyed));
    ic.update_state(DirectHandle::from_handle_js_any(receiver), DirectHandle::from_handle(key));
    return_result_or_failure!(isolate, ic.load(receiver, key));
}

pub unsafe fn runtime_has_element_with_interceptor(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_element_with_interceptor_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_has_element_with_interceptor_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let holder = <DirectHandle<JSObject>>::from_handle(args.at::<JSObject, Handle_2<JSObject>>(0));
    rt::dcheck!(args.smi_value_at(1) >= 0);
    let index = args.smi_value_at(1) as u32;
    {
        let interceptor = <DirectHandle<InterceptorInfo>>::with_object(holder.get_indexed_interceptor(), isolate);
        rt::object!(arguments = PropertyCallbackArguments::construct(isolate, holder.deref()));
        if interceptor.has_query() {
            let result = arguments.call_indexed_query(isolate, interceptor, index);
            // An exception was thrown in the interceptor. Propagate.
            return_failure_if_exception_detector!(isolate);
            if !result.is_null() {
                let mut value: i32 = 0;
                check!(Object::to_int32_object(result.deref_object(), value.p()), c"Object::ToInt32(*result, &value)");
                // TODO(ishell): PropertyAttributes::ABSENT is not exposed in the Api,
                // so it can't be officially returned. We should fix the tests instead.
                if value == ABSENT as i32 {
                    return TaggedObject::from_tagged_impl(
                        ReadOnlyRoots::from_isolate(isolate).false_value().base.base.base,
                    );
                }
                return TaggedObject::from_tagged_impl(
                    ReadOnlyRoots::from_isolate(isolate).true_value().base.base.base,
                );
            }
        } else if interceptor.has_getter() {
            let result = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_any(
                arguments.call_indexed_getter(isolate, interceptor, index),
            );
            // An exception was thrown in the interceptor. Propagate.
            return_failure_if_exception_detector!(isolate);
            if !result.is_null() {
                return TaggedObject::from_tagged_impl(
                    ReadOnlyRoots::from_isolate(isolate).true_value().base.base.base,
                );
            }
        }
        // If the interceptor didn't handle the request, then there must be no
        // side effects.
    }
    rt::local!(
        it = LookupIterator::construct_with_index_and_lookup_start_object(
            isolate,
            DirectHandle::from_direct_handle_js_object(holder),
            index as usize,
            DirectHandle::from_direct_handle_js_object(holder),
            LookupIteratorConfiguration::DEFAULT
        )
    );
    rt::dcheck!(matches!(it.state(), LookupIteratorState::INTERCEPTOR));
    it.next();
    let maybe = JSReceiver::has_property(it);
    if maybe.is_nothing() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).boolean_value(maybe.from_just()).base.base.base)
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/ic/ic.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
