// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ic/ic-inl.h, src/ic/ic.cc, src/ic/ic.h

use std::ptr;
use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_internal::NULL_ADDRESS;
use crate::include::v8_maybe::{Maybe, NULL_MAYBE};
use crate::lib::atomic::{MEMORY_ORDER_RELAXED, __atomic_base};
use crate::lib::functional::function_3;
use crate::lib::memory::allocator;
use crate::lib::optional::{OptionalFeedbackNexus, optional};
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::type_traits::CallWithSeed;
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::api::api_arguments::PropertyCallbackArguments;
use crate::src::ast::ast::ObjectLiteral;
use crate::src::base::bit_field::BitField;
use crate::src::base::logging::{check, check_3, unreachable, v8_fatal};
use crate::src::base::strong_alias::{AllowAllocation, SafeHeapObjectSize};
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
use crate::src::copies::base::logging::{cmp_eq_impl_fast_clone_object_mode, cmp_eq_impl_inline_cache_state};
use crate::src::copies::base::small_vector::INLINE_SIZE_4;
use crate::src::copies::include::v8_maybe::nothing_should_throw;
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::frame_constants::CommonFrameConstants;
use crate::src::execution::frames::{JavaScriptFrame, JavaScriptStackFrameIterator, StackFrame};
use crate::src::execution::isolate::{
    Isolate, assign_return_failure_on_exception, assign_return_failure_on_exception_2, assign_return_on_exception,
    assign_return_on_exception_3, maybe_return, maybe_return_null, return_failure, return_failure_if_exception,
    return_failure_if_exception_detector, return_on_exception, return_result_or_failure, throw_new_error_4,
    throw_new_error_return_failure,
};
use crate::src::execution::messages::ErrorUtils;
use crate::src::execution::protectors::Protectors;
use crate::src::execution::tiering_manager::TieringManager;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{
    DirectHandle, DirectHandleVector, Handle, HandleScope, MapHandles, direct_handle_tagged, handle,
    indirect_handle_with_isolate, is_direct_handle,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle, MaybeHandle, MaybeObjectDirectHandle, MaybeObjectHandle, NULL_MAYBE_HANDLE,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::ic::call_optimization::{CallOptimization, HolderLookup};
use crate::src::ic::handler_configuration::{LoadHandler, LoadHandlerKind, StoreHandler};
use crate::src::ic::ic_stats::ICStats;
use crate::src::ic::stub_cache::StubCache;
use crate::src::logging::log::V8FileLogger;
use crate::src::logging::tracing_flags::{IC_STATS, TracingFlags};
use crate::src::objects::heap_object;
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::casting::{cast, try_cast_direct_handle, try_cast_tagged_smi};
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
    FeedbackIterator, FeedbackNexus, FeedbackSlotKind, FeedbackVector, MapsAndHandlers, MapsAndHandlersIterator,
    is_define_keyed_own_ic_kind, is_define_named_own_ic_kind, is_keyed_has_ic_kind, is_keyed_load_ic_kind,
    is_keyed_store_ic_kind, is_load_global_ic_kind, is_load_ic_kind, is_store_global_ic_kind,
    is_store_in_array_literal_ic_kind,
};
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::field_type::{FieldType, is_any};
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase, WeakHomomorphicFixedArray};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::hash_table::{
    ELEMENTS_START_INDEX, ENTRY_SIZE, HashTable, ObjectHashTable, ObjectHashTableBase, ObjectHashTableShape,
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
use crate::src::objects::internal_index::{InternalIndex, InternalIndexRange};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::JSTypedArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{AccessorInfoHandling, JSGlobalObject, JSObject, JSReceiver};
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::keys::{GetKeysConversion, KeyAccumulator, KeyCollectionMode};
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration, LookupIteratorState, PropertyKey};
use crate::src::objects::map::{Map, is_boolean_map, is_null_or_undefined_map};
use crate::src::objects::module::{JSDeferredModuleNamespace, JSModuleNamespace, Module};
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::{
    EnforceDefineSemantics, Object, WriteBarrierMode, get_should_throw, is_access_check_needed,
    is_access_check_needed_heap_object, is_special_receiver_map, is_string_wrapper,
};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::{is_null, is_null_or_undefined, is_undefined};
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::property_details::{
    ABSENT, NONE, ONLY_ENUMERABLE, PropertyConstness, PropertyKind, PropertyLocation, READ_ONLY, Representation,
};
use crate::src::objects::prototype::{PrototypeIterator, WhereToEnd};
use crate::src::objects::scope_info::VariableLookupResult;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String, ThinString};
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
    pub vptr: *const rt::Table,
    pub isolate: *mut Isolate,
    pub vector_set: bool,
    /// For saving if we marked as prototype failure.
    pub old_state: InlineCacheState,
    pub state: InlineCacheState,
    pub kind: FeedbackSlotKind,
    pub lookup_start_object_map: Handle<Map>,
    pub accessor: MaybeHandle<Object>,
    pub target_maps: MapHandles,
    pub target_maps_set: bool,
    pub caller_frame_type: CallerFrameType,
    pub slow_stub_reason: *const i8,
    pub nexus: FeedbackNexus,
}

impl IC {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = rt::table!(IC_VTABLE);
        MapHandles::destroy(&raw mut (*this).target_maps);
    }

    #[inline]
    pub unsafe fn state(this: *const Self) -> InlineCacheState { (*this).state }

    #[inline]
    pub unsafe fn mark_recompute_handler(this: *mut Self, name: DirectHandle<Object>) {
        rt::dcheck!(Self::recompute_handler_for_name(this, name));
        (*this).old_state = (*this).state;
        (*this).state = InlineCacheState::RECOMPUTE_HANDLER;
    }

    #[inline]
    pub unsafe fn is_any_has(this: *const Self) -> bool { Self::is_keyed_has_ic(this) }

    #[inline]
    pub unsafe fn is_any_load(this: *const Self) -> bool {
        Self::is_load_ic(this) || Self::is_load_global_ic(this) || Self::is_keyed_load_ic(this)
    }

    #[inline]
    pub unsafe fn is_any_define_own(this: *const Self) -> bool {
        Self::is_define_named_own_ic(this) || Self::is_define_keyed_own_ic(this)
    }

    #[inline]
    pub unsafe fn set_slow_stub_reason(this: *mut Self, reason: *const i8) { (*this).slow_stub_reason = reason; }

    #[inline]
    pub unsafe fn set_accessor(this: *mut Self, accessor: Handle<Object>) {
        (*this).accessor = MaybeHandle::from_handle(accessor);
    }

    #[inline]
    pub unsafe fn accessor(this: *const Self) -> MaybeHandle<Object> { (*this).accessor }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate }

    #[inline]
    pub unsafe fn is_vector_set(this: *mut Self) -> bool { (*this).vector_set }

    #[inline]
    pub unsafe fn kind(this: *const Self) -> FeedbackSlotKind { (*this).kind }

    #[inline]
    pub unsafe fn is_global_ic(this: *const Self) -> bool {
        Self::is_load_global_ic(this) || Self::is_store_global_ic(this)
    }

    #[inline]
    pub unsafe fn is_load_ic(this: *const Self) -> bool { is_load_ic_kind((*this).kind) }

    #[inline]
    pub unsafe fn is_load_global_ic(this: *const Self) -> bool { is_load_global_ic_kind((*this).kind) }

    #[inline]
    pub unsafe fn is_keyed_load_ic(this: *const Self) -> bool { is_keyed_load_ic_kind((*this).kind) }

    #[inline]
    pub unsafe fn is_store_global_ic(this: *const Self) -> bool { is_store_global_ic_kind((*this).kind) }

    #[inline]
    pub unsafe fn is_define_named_own_ic(this: *const Self) -> bool { is_define_named_own_ic_kind((*this).kind) }

    #[inline]
    pub unsafe fn is_store_in_array_literal_ic(this: *const Self) -> bool {
        is_store_in_array_literal_ic_kind((*this).kind)
    }

    #[inline]
    pub unsafe fn is_keyed_store_ic(this: *const Self) -> bool { is_keyed_store_ic_kind((*this).kind) }

    #[inline]
    pub unsafe fn is_keyed_has_ic(this: *const Self) -> bool { is_keyed_has_ic_kind((*this).kind) }

    #[inline]
    pub unsafe fn is_define_keyed_own_ic(this: *const Self) -> bool { is_define_keyed_own_ic_kind((*this).kind) }

    #[inline]
    pub unsafe fn is_keyed(this: *const Self) -> bool {
        Self::is_keyed_load_ic(this)
            || Self::is_keyed_store_ic(this)
            || Self::is_store_in_array_literal_ic(this)
            || Self::is_keyed_has_ic(this)
            || Self::is_define_keyed_own_ic(this)
    }

    #[inline]
    pub unsafe fn lookup_start_object_map(this: *mut Self) -> Handle<Map> { (*this).lookup_start_object_map }

    #[inline]
    pub unsafe fn first_target_map(this: *mut Self) -> Tagged<Map> {
        Self::find_target_maps(this);
        if !MapHandles::empty(&raw const (*this).target_maps) {
            (*MapHandles::index_mut(&raw mut (*this).target_maps, 0)).deref()
        } else {
            <Tagged<Map>>::new()
        }
    }

    #[inline]
    pub unsafe fn nexus(this: *const Self) -> *const FeedbackNexus { &raw const (*this).nexus }

    #[inline]
    pub unsafe fn nexus_mut(this: *mut Self) -> *mut FeedbackNexus { &raw mut (*this).nexus }

    #[inline]
    pub unsafe fn caller_frame_type(this: *const Self) -> CallerFrameType { (*this).caller_frame_type }

    #[inline]
    pub unsafe fn find_target_maps(this: *mut Self) {
        if (*this).target_maps_set {
            return;
        }
        (*this).target_maps_set = true;
        FeedbackNexus::extract_maps(Self::nexus_mut(this), &raw mut (*this).target_maps);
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
        destroy: IC::destroy,
        delete: |p0| unsafe {
            IC::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadIC {
    pub base: IC,
}

impl LoadIC {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { IC::destroy(this as *mut IC); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        vector: Handle<FeedbackVector>,
        slot: FeedbackSlot,
        kind: FeedbackSlotKind,
        caller_frame_type: CallerFrameType,
    ) {
        IC::construct(this as *mut IC, isolate, vector, slot, kind, caller_frame_type);
        (*this).base.vptr = rt::table!(LOAD_IC_VTABLE);
        rt::dcheck!(IC::is_any_load(this as *const IC) || IC::is_any_has(this as *const IC));
    }

    #[inline]
    pub unsafe fn should_throw_reference_error_with_kind(kind: FeedbackSlotKind) -> bool {
        matches!(kind, FeedbackSlotKind::LoadGlobalNotInsideTypeof)
    }

    #[inline]
    pub unsafe fn should_throw_reference_error(this: *const Self) -> bool {
        Self::should_throw_reference_error_with_kind(IC::kind(this as *const IC))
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
    unsafe fn destroy(this: *mut LoadIC) { LoadIC::destroy(this) }
}

pub static LOAD_IC_VTABLE: rt::Const<(rt::VTable<LoadICVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoadICVtable {
        destroy: LoadIC::destroy,
        delete: |p0| unsafe {
            LoadIC::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadGlobalIC {
    pub base: LoadIC,
}

impl LoadGlobalIC {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoadIC::destroy(this as *mut LoadIC); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        vector: Handle<FeedbackVector>,
        slot: FeedbackSlot,
        kind: FeedbackSlotKind,
    ) {
        LoadIC::construct(this as *mut LoadIC, isolate, vector, slot, kind, CallerFrameType::Any);
        (*this).base.base.vptr = rt::table!(LOAD_GLOBAL_IC_VTABLE);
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
    unsafe fn destroy(this: *mut LoadGlobalIC) { LoadGlobalIC::destroy(this) }
}

pub static LOAD_GLOBAL_IC_VTABLE: rt::Const<(rt::VTable<LoadGlobalICVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoadGlobalICVtable {
        destroy: LoadGlobalIC::destroy,
        delete: |p0| unsafe {
            LoadGlobalIC::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyedLoadIC {
    pub base: LoadIC,
}

impl KeyedLoadIC {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoadIC::destroy(this as *mut LoadIC); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        vector: Handle<FeedbackVector>,
        slot: FeedbackSlot,
        kind: FeedbackSlotKind,
    ) {
        LoadIC::construct(this as *mut LoadIC, isolate, vector, slot, kind, CallerFrameType::Any);
        (*this).base.base.vptr = rt::table!(KEYED_LOAD_IC_VTABLE);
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
    unsafe fn destroy(this: *mut KeyedLoadIC) { KeyedLoadIC::destroy(this) }
}

pub static KEYED_LOAD_IC_VTABLE: rt::Const<(rt::VTable<KeyedLoadICVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: KeyedLoadICVtable {
        destroy: KeyedLoadIC::destroy,
        delete: |p0| unsafe {
            KeyedLoadIC::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreIC {
    pub base: IC,
}

impl StoreIC {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { IC::destroy(this as *mut IC); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        vector: Handle<FeedbackVector>,
        slot: FeedbackSlot,
        kind: FeedbackSlotKind,
    ) {
        IC::construct(this as *mut IC, isolate, vector, slot, kind, CallerFrameType::Any);
        (*this).base.vptr = rt::table!(STORE_IC_VTABLE);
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
    unsafe fn destroy(this: *mut StoreIC) { StoreIC::destroy(this) }
}

pub static STORE_IC_VTABLE: rt::Const<(rt::VTable<StoreICVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StoreICVtable {
        destroy: StoreIC::destroy,
        delete: |p0| unsafe {
            StoreIC::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreGlobalIC {
    pub base: StoreIC,
}

impl StoreGlobalIC {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StoreIC::destroy(this as *mut StoreIC); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        vector: Handle<FeedbackVector>,
        slot: FeedbackSlot,
        kind: FeedbackSlotKind,
    ) {
        StoreIC::construct(this as *mut StoreIC, isolate, vector, slot, kind);
        (*this).base.base.vptr = rt::table!(STORE_GLOBAL_IC_VTABLE);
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
    unsafe fn destroy(this: *mut StoreGlobalIC) { StoreGlobalIC::destroy(this) }
}

pub static STORE_GLOBAL_IC_VTABLE: rt::Const<(rt::VTable<StoreGlobalICVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StoreGlobalICVtable {
        destroy: StoreGlobalIC::destroy,
        delete: |p0| unsafe {
            StoreGlobalIC::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyedStoreIC {
    pub base: StoreIC,
}

impl KeyedStoreIC {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StoreIC::destroy(this as *mut StoreIC); }

    #[inline]
    pub unsafe fn get_keyed_access_store_mode(this: *mut Self) -> KeyedAccessStoreMode {
        FeedbackNexus::get_keyed_access_store_mode(IC::nexus_mut(this as *mut IC))
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        vector: Handle<FeedbackVector>,
        slot: FeedbackSlot,
        kind: FeedbackSlotKind,
    ) {
        StoreIC::construct(this as *mut StoreIC, isolate, vector, slot, kind);
        (*this).base.base.vptr = rt::table!(KEYED_STORE_IC_VTABLE);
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
    unsafe fn destroy(this: *mut KeyedStoreIC) { KeyedStoreIC::destroy(this) }
}

pub static KEYED_STORE_IC_VTABLE: rt::Const<(rt::VTable<KeyedStoreICVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: KeyedStoreICVtable {
        destroy: KeyedStoreIC::destroy,
        delete: |p0| unsafe {
            KeyedStoreIC::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreInArrayLiteralIC {
    pub base: KeyedStoreIC,
}

impl StoreInArrayLiteralIC {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { KeyedStoreIC::destroy(this as *mut KeyedStoreIC); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        vector: Handle<FeedbackVector>,
        slot: FeedbackSlot,
    ) {
        KeyedStoreIC::construct(
            this as *mut KeyedStoreIC,
            isolate,
            vector,
            slot,
            FeedbackSlotKind::StoreInArrayLiteral,
        );
        *(this as *mut *const rt::Table) = rt::table!(STORE_IN_ARRAY_LITERAL_IC_VTABLE);
        rt::dcheck!(is_store_in_array_literal_ic_kind(IC::kind(this as *const IC)));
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
    unsafe fn destroy(this: *mut StoreInArrayLiteralIC) { StoreInArrayLiteralIC::destroy(this) }
}

pub static STORE_IN_ARRAY_LITERAL_IC_VTABLE: rt::Const<(rt::VTable<StoreInArrayLiteralICVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StoreInArrayLiteralICVtable {
            destroy: StoreInArrayLiteralIC::destroy,
            delete: |p0| unsafe {
                StoreInArrayLiteralIC::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl IC {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn update_lookup_start_object_map(this: *mut Self, object: DirectHandle<Object>) {
        if is_smi_object(object.deref_object()) {
            (*this).lookup_start_object_map =
                FactoryBase::<Factory>::heap_number_map(Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>);
        } else {
            (*this).lookup_start_object_map = handle::<Map, Tagged<Map>>(
                HeapObject::map(cast::<HeapObject, Object, _, TaggedHeapObject>(object.deref_object()).arrow()),
                (*this).isolate,
            );
        }
    }

    #[inline]
    pub unsafe fn vector_needs_update(this: *mut Self) -> bool {
        if matches!(Self::state(this), InlineCacheState::NO_FEEDBACK) {
            return false;
        }
        !(*this).vector_set
            && (!matches!(Self::state(this), InlineCacheState::MEGAMORPHIC)
                || !matches!(FeedbackNexus::get_key_type(Self::nexus_mut(this)), IcCheckType::Element))
    }

    pub unsafe fn transition_mark_from_state(this: *mut Self, state: InlineCacheState) -> i8 {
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

pub unsafe fn may_have_typed_array_in_prototype_chain(isolate: *mut Isolate, object: DirectHandle<JSObject>) -> bool {
    {
        rt::local!(
            iter = PrototypeIterator::construct_tagged(
                isolate,
                <Tagged<JSReceiver>>::from_tagged(object.deref()),
                WhereToStart::StartAtPrototype,
                WhereToEnd::END_AT_NULL
            )
        );
        while !PrototypeIterator::is_at_end(iter) {
            // Be conservative, don't walk into proxies.
            if is_js_proxy_heap_object(
                PrototypeIterator::get_current::<JSPrototype, TaggedUnion<JSPrototype>>(iter).base,
            ) {
                return true;
            }
            if is_js_typed_array_heap_object(
                PrototypeIterator::get_current::<JSPrototype, TaggedUnion<JSPrototype>>(iter).base,
            ) {
                return true;
            }
            PrototypeIterator::advance(iter);
        }
    }
    false
}

pub unsafe fn get_modifier(mode: KeyedAccessLoadMode) -> *const i8 {
    match mode {
        KeyedAccessLoadMode::HandleOOB => c".OOB".as_ptr(),
        KeyedAccessLoadMode::HandleHoles => c".HOLES".as_ptr(),
        KeyedAccessLoadMode::HandleOOBAndHoles => c".OOB+HOLES".as_ptr(),
        KeyedAccessLoadMode::InBounds => rt::EMPTY.as_ptr(),
    }
}

pub unsafe fn get_modifier_keyed_access_store_mode(mode: KeyedAccessStoreMode) -> *const i8 {
    match mode {
        KeyedAccessStoreMode::HandleCOW => c".COW".as_ptr(),
        KeyedAccessStoreMode::GrowAndHandleCOW => c".STORE+COW".as_ptr(),
        KeyedAccessStoreMode::IgnoreTypedArrayOOB => c".IGNORE_OOB".as_ptr(),
        KeyedAccessStoreMode::InBounds => rt::EMPTY.as_ptr(),
    }
}

impl IC {
    pub unsafe fn trace_ic(this: *mut Self, type_: *const i8, name: DirectHandle<Object>) {
        if !TracingFlags::is_ic_stats_enabled() {
            return;
        }
        let new_state: InlineCacheState = if matches!(Self::state(this), InlineCacheState::NO_FEEDBACK) {
            InlineCacheState::NO_FEEDBACK
        } else {
            FeedbackNexus::ic_state(Self::nexus_mut(this))
        };
        Self::trace_ic_with_old_state(this, type_, name, Self::state(this), new_state);
    }

    pub unsafe fn trace_ic_with_old_state(
        this: *mut Self,
        type_: *const i8,
        name: DirectHandle<Object>,
        old_state: InlineCacheState,
        new_state: InlineCacheState,
    ) {
        if !TracingFlags::is_ic_stats_enabled() {
            return;
        }
        let map = DirectHandle::from_handle(Self::lookup_start_object_map(this)); // Might be empty.
        let mut modifier: *const i8 = rt::EMPTY.as_ptr();
        if matches!(Self::state(this), InlineCacheState::NO_FEEDBACK) {
            modifier = rt::EMPTY.as_ptr();
        } else if Self::is_keyed_load_ic(this) {
            let mode = FeedbackNexus::get_keyed_access_load_mode(Self::nexus_mut(this));
            modifier = get_modifier(mode);
        } else if Self::is_keyed_store_ic(this)
            || Self::is_store_in_array_literal_ic(this)
            || Self::is_define_keyed_own_ic(this)
        {
            let mode = FeedbackNexus::get_keyed_access_store_mode(Self::nexus_mut(this));
            modifier = get_modifier_keyed_access_store_mode(mode);
        }
        let keyed_prefix = Self::is_keyed(this) && !Self::is_store_in_array_literal_ic(this);
        if (__atomic_base::load(&raw const (*IC_STATS.p()).base.base, MEMORY_ORDER_RELAXED)
            & TracingCategoryObserver::ENABLED_BY_TRACING)
            == 0
        {
            if V8_FLAGS.log.to_value() {
                V8FileLogger::ic_event(
                    Isolate::v8_file_logger(Self::isolate(this)),
                    type_,
                    keyed_prefix,
                    map,
                    name,
                    Self::transition_mark_from_state(this, old_state),
                    Self::transition_mark_from_state(this, new_state),
                    modifier,
                    (*this).slow_stub_reason,
                );
            }
            return;
        }
        rt::local!(it = JavaScriptStackFrameIterator::construct(Self::isolate(this)));
        let frame = JavaScriptStackFrameIterator::frame(it);
        let ic_stats = ICStats::instance();
        if !ICStats::begin(ic_stats) {
            return;
        }
        let function = JavaScriptFrame::function(frame);
        let ic_info = ICStats::current(ic_stats);
        string::assign_str_2(
            &raw mut (*ic_info).type_,
            if keyed_prefix { c"Keyed".as_ptr() } else { rt::EMPTY.as_ptr() },
        );
        string::add_assign_2(&raw mut (*ic_info).type_, type_);
        let (code, code_offset) = JavaScriptFrame::get_active_code_and_offset(frame).parts();
        JavaScriptFrame::collect_function_and_offset_for_ic_stats(Self::isolate(this), function, code, code_offset);
        // Reserve enough space for IC transition state, the longest length is 17.
        string::reserve(&raw mut (*ic_info).state, 17);
        string::assign_str_2(&raw mut (*ic_info).state, c"(".as_ptr());
        string::add_assign_i8(&raw mut (*ic_info).state, Self::transition_mark_from_state(this, old_state));
        string::add_assign_2(&raw mut (*ic_info).state, c"->".as_ptr());
        string::add_assign_i8(&raw mut (*ic_info).state, Self::transition_mark_from_state(this, new_state));
        string::add_assign_2(&raw mut (*ic_info).state, modifier);
        string::add_assign_i8(&raw mut (*ic_info).state, b')' as i8);
        if !map.is_null() {
            (*ic_info).map = HeapObject::ptr(map.arrow().arrow().arrow() as *const HeapObject) as *mut rt::c_void;
            (*ic_info).is_dictionary_map = Map::is_dictionary_map(map.arrow().arrow().arrow());
            (*ic_info).number_of_own_descriptors = Map::number_of_own_descriptors(map.arrow().arrow().arrow()) as u32;
            {
                rt::temp!(t_2, string);
                to_string(t_2.p(), Map::instance_type(map.arrow().arrow().arrow()) as i32);
                string::assign_move(&raw mut (*ic_info).instance_type, t_2.live());
            }
        } else {
            (*ic_info).map = ptr::null_mut();
        }
        // TODO(lpy) Add name as key field in ICStats.
        ICStats::end(ic_stats);
    }

    /// Construct the IC structure with the given number of extra
    /// JavaScript frames on the stack.
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        vector: Handle<FeedbackVector>,
        slot: FeedbackSlot,
        kind: FeedbackSlotKind,
        caller_frame_type: CallerFrameType,
    ) {
        (*this).vptr = rt::table!(IC_VTABLE);
        (*this).isolate = isolate;
        (*this).vector_set = false;
        (*this).kind = kind;
        (*this).lookup_start_object_map = Handle::new();
        (*this).accessor = MaybeHandle::new();
        MapHandles::construct::<_, { INLINE_SIZE_4 }>(&raw mut (*this).target_maps, isolate);
        (*this).target_maps_set = false;
        (*this).slow_stub_reason = ptr::null();
        FeedbackNexus::construct(&raw mut (*this).nexus, isolate, vector, slot);
        rt::dcheck!(!!vector.base.is_null() || (*this).kind == FeedbackNexus::kind(&raw const (*this).nexus));
        (*this).state = if vector.base.is_null() {
            InlineCacheState::NO_FEEDBACK
        } else {
            FeedbackNexus::ic_state(&raw const (*this).nexus)
        };
        (*this).old_state = (*this).state;
        (*this).caller_frame_type = caller_frame_type;
    }
}

pub unsafe fn lookup_for_read(it: *mut LookupIterator, is_has_property: bool) {
    loop {
        'next: {
            match LookupIterator::state(it) {
                LookupIteratorState::TRANSITION => {
                    unreachable!();
                }
                LookupIteratorState::JSPROXY => return,
                LookupIteratorState::WASM_OBJECT => {
                    // Continue to the prototype, if present.
                }
                LookupIteratorState::INTERCEPTOR => {
                    // If there is a getter, return; otherwise loop to perform the lookup.
                    let holder = LookupIterator::get_holder::<JSObject>(it);
                    let interceptor = JSObject::get_named_interceptor(holder.arrow().arrow().arrow());
                    if InterceptorInfo::has_getter(interceptor.arrow()) {
                        return;
                    }
                    if is_has_property && InterceptorInfo::has_query(interceptor.arrow()) {
                        return;
                    }
                }
                LookupIteratorState::ACCESS_CHECK => {
                    // ICs only support access checks on the lookup start object (when it
                    // is a global proxy), not on objects in the prototype chain.
                    if LookupIterator::get_holder::<JSObject>(it)
                        .is_identical_to_direct_handle(LookupIterator::lookup_start_object(it))
                        && !is_access_check_needed_heap_object(LookupIterator::get_holder::<JSObject>(it).deref().base)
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
        LookupIterator::next(it);
    }
}

impl IC {
    pub unsafe fn should_recompute_handler(this: *mut Self, name: DirectHandle<Name>) -> bool {
        if !Self::recompute_handler_for_name(this, DirectHandle::from_direct_handle_name(name)) {
            return false;
        }
        // This is a contextual access, always just update the handler and stay
        // monomorphic.
        if Self::is_global_ic(this) {
            return true;
        }
        let maybe_handler = FeedbackNexus::find_handler_for_map(
            Self::nexus_mut(this),
            DirectHandle::from_handle(Self::lookup_start_object_map(this)),
        );
        // The current map wasn't handled yet. There's no reason to stay monomorphic,
        // *unless* we're moving from a deprecated map to its replacement, or
        // to a more general elements kind.
        // TODO(verwaest): Check if the current map is actually what the old map
        // would transition to.
        if maybe_handler.is_null() {
            if !is_js_object_map(Self::lookup_start_object_map(this).deref()) {
                return false;
            }
            let first_map = Self::first_target_map(this);
            if first_map.base.is_null() {
                return false;
            }
            let old_map = DirectHandle::with_object(first_map, Self::isolate(this));
            if Map::is_deprecated(old_map.arrow().arrow().arrow()) {
                return true;
            }
            return is_more_general_elements_kind_transition(
                Map::elements_kind(old_map.arrow().arrow().arrow()),
                Map::elements_kind(Self::lookup_start_object_map(this).arrow().arrow()),
            );
        }
        true
    }

    pub unsafe fn recompute_handler_for_name(this: *mut Self, name: DirectHandle<Object>) -> bool {
        if Self::is_keyed(this) {
            // Determine whether the failure is due to a name failure.
            if !is_name(name.deref_object()) {
                return false;
            }
            let stub_name = FeedbackNexus::get_name(Self::nexus_mut(this));
            if name.deref_object().base.ne(stub_name.base.base) {
                return false;
            }
        }
        true
    }

    /// Compute the current IC state based on the target stub, lookup_start_object
    /// and name.
    pub unsafe fn update_state(this: *mut Self, lookup_start_object: DirectHandle<Object>, name: DirectHandle<Object>) {
        if matches!(Self::state(this), InlineCacheState::NO_FEEDBACK) {
            return;
        }
        Self::update_lookup_start_object_map(this, lookup_start_object);
        if !is_name(name.deref_object()) {
            return;
        }
        if !matches!(Self::state(this), InlineCacheState::MONOMORPHIC)
            && !matches!(Self::state(this), InlineCacheState::POLYMORPHIC)
        {
            return;
        }
        if is_null_or_undefined(lookup_start_object.deref_object()) {
            return;
        }
        // Remove the target from the code cache if it became invalid
        // because of changes in the prototype chain to avoid hitting it
        // again.
        if Self::should_recompute_handler(this, cast::<Name, Object, _, _>(name)) {
            Self::mark_recompute_handler(this, name);
        }
    }

    pub unsafe fn can_update_element_ic(this: *const Self) -> bool {
        matches!(Self::state(this), InlineCacheState::UNINITIALIZED)
            || ((matches!(Self::state(this), InlineCacheState::MONOMORPHIC)
                || matches!(Self::state(this), InlineCacheState::POLYMORPHIC))
                && matches!(FeedbackNexus::get_key_type(Self::nexus(this)), IcCheckType::Element))
    }

    pub unsafe fn type_error(
        this: *mut Self,
        index: MessageTemplate,
        object: Handle<Object>,
        key: Handle<Object>,
    ) -> MaybeDirectHandle<Object> {
        let _scope = rt::scoped(HandleScope::new(Self::isolate(this)));
        let isolate = Self::isolate(this);
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_object_handle_object(Isolate::factory(isolate), index, key, object)
                    .deref()
                    .base
                    .base,
            ),
            ptr::null_mut(),
            false,
        );
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }

    pub unsafe fn reference_error(this: *mut Self, name: Handle<Name>) -> MaybeDirectHandle<Object> {
        let _scope = rt::scoped(HandleScope::new(Self::isolate(this)));
        let isolate = Self::isolate(this);
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_reference_error_with_args_name_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::NotDefined,
                    name,
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }

    pub unsafe fn on_feedback_changed(this: *mut Self, reason: *const i8) {
        (*this).vector_set = true;
        let vector = FeedbackNexus::vector(Self::nexus_mut(this));
        let slot = FeedbackNexus::slot(Self::nexus_mut(this));
        Self::on_feedback_changed_isolate(Self::isolate(this), vector, slot, reason);
    }

    /// Notify the IC system that a feedback has changed.
    pub unsafe fn on_feedback_changed_isolate(
        isolate: *mut Isolate,
        vector: Tagged<FeedbackVector>,
        slot: FeedbackSlot,
        reason: *const i8,
    ) {
        TieringManager::notify_ic_changed(Isolate::tiering_manager(isolate), vector);
    }
}

pub unsafe fn migrate_deprecated(isolate: *mut Isolate, object: DirectHandle<Object>) -> bool {
    if !is_js_object(object.deref_object()) {
        return false;
    }
    let receiver = cast::<JSObject, Object, _, DirectHandle<JSObject>>(object);
    if !Map::is_deprecated(HeapObject::map(receiver.arrow().arrow().arrow() as *const HeapObject).arrow()) {
        return false;
    }
    JSObject::migrate_instance(isolate, receiver);
    true
}

impl IC {
    /// Configure for most states.
    pub unsafe fn configure_vector_state(
        this: *mut Self,
        new_state: InlineCacheState,
        key: DirectHandle<Object>,
    ) -> bool {
        rt::dcheck!(matches!(new_state, InlineCacheState::MEGAMORPHIC));
        rt::dcheck!(!!Self::is_keyed(this) || is_name(key.deref_object()));
        let check_type: IcCheckType = if is_name(key.deref_object())
            && (!Self::is_keyed(this)
                || matches!(Self::state(this), InlineCacheState::UNINITIALIZED)
                || matches!(FeedbackNexus::get_key_type(Self::nexus_mut(this)), IcCheckType::Property))
        {
            IcCheckType::Property
        } else {
            IcCheckType::Element
        };
        let changed = FeedbackNexus::configure_megamorphic_with_property_type(Self::nexus_mut(this), check_type);
        if changed {
            Self::on_feedback_changed(this, c"Megamorphic".as_ptr());
        }
        changed
    }

    /// Configure the vector for MONOMORPHIC.
    pub unsafe fn configure_vector_state_name_map(
        this: *mut Self,
        name: DirectHandle<Name>,
        map: DirectHandle<Map>,
        handler: DirectHandle<Object>,
    ) {
        Self::configure_vector_state_name_map_maybe_object_direct_handle(
            this,
            name,
            map,
            &MaybeObjectDirectHandle::with_object(handler),
        );
    }

    pub unsafe fn configure_vector_state_name_map_maybe_object_direct_handle(
        this: *mut Self,
        mut name: DirectHandle<Name>,
        map: DirectHandle<Map>,
        handler: *const MaybeObjectDirectHandle,
    ) {
        if Self::is_global_ic(this) {
            FeedbackNexus::configure_handler_mode(Self::nexus_mut(this), handler);
        } else {
            // Non-keyed ICs don't track the name explicitly.
            if !Self::is_keyed(this) {
                name = DirectHandle::from_handle(Handle::<Name>::null());
            }
            FeedbackNexus::configure_monomorphic(Self::nexus_mut(this), name, map, handler);
        }
        Self::on_feedback_changed(
            this,
            if Self::is_load_global_ic(this) { c"LoadGlobal".as_ptr() } else { c"Monomorphic".as_ptr() },
        );
    }

    /// Configure the vector for POLYMORPHIC.
    pub unsafe fn configure_vector_state_name_map_span(
        this: *mut Self,
        name: DirectHandle<Name>,
        maps: span<DirectHandle<Map>>,
        handlers: *mut vector<MaybeObjectHandle, allocator<MaybeObjectHandle>>,
    ) {
        rt::dcheck!(!Self::is_global_ic(this));
        rt::object!(maps_and_handlers = MapsAndHandlers::construct(Self::isolate(this)));
        MapsAndHandlers::reserve(maps_and_handlers, maps.size());
        // DCHECK_EQ(maps.size(), handlers->size());
        for i in 0..maps.size() {
            MapsAndHandlers::emplace_back(
                maps_and_handlers,
                *maps.index(i),
                MaybeObjectDirectHandle::from_maybe_object_handle(*vector::at_mut(handlers, i)),
            );
        }
        Self::configure_vector_state_name(this, name, maps_and_handlers);
    }

    pub unsafe fn configure_vector_state_name(
        this: *mut Self,
        mut name: DirectHandle<Name>,
        maps_and_handlers: *const MapsAndHandlers,
    ) {
        rt::dcheck!(!Self::is_global_ic(this));
        // Non-keyed ICs don't track the name explicitly.
        if !Self::is_keyed(this) {
            name = DirectHandle::from_handle(Handle::<Name>::null());
        }
        FeedbackNexus::configure_polymorphic(Self::nexus_mut(this), name, maps_and_handlers);
        Self::on_feedback_changed(this, c"Polymorphic".as_ptr());
    }
}

impl LoadIC {
    /// If receiver is empty, use object as the receiver.
    pub unsafe fn load(
        this: *mut Self,
        object: Handle<JSAny>,
        name: Handle<Name>,
        update_feedback: bool,
        mut receiver: DirectHandle<JSAny>,
    ) -> MaybeDirectHandle<Object> {
        let use_ic = !matches!(IC::state(this as *const IC), InlineCacheState::NO_FEEDBACK)
            && V8_FLAGS.use_ic.to_value()
            && update_feedback;
        if receiver.is_null() {
            receiver = DirectHandle::from_handle(object);
        }
        // If the object is undefined or null it's illegal to try to get any
        // of its properties; throw a type_error in that case.
        if if IC::is_any_has(this as *const IC) {
            !is_js_receiver(object.deref_2().base)
        } else {
            is_null_or_undefined(object.deref_2().base)
        } {
            if use_ic {
                IC::update_lookup_start_object_map(this as *mut IC, DirectHandle::from_handle_js_any(object));
                IC::set_cache(
                    this as *mut IC,
                    DirectHandle::from_handle(name),
                    Handle::from_handle(LoadHandler::load_slow(IC::isolate(this as *const IC))),
                );
                IC::trace_ic(this as *mut IC, c"LoadIC".as_ptr(), DirectHandle::<Object>::from_handle_name(name));
            }
            if IC::is_any_has(this as *const IC) {
                return IC::type_error(
                    this as *mut IC,
                    MessageTemplate::InvalidInOperatorUse,
                    Handle::from_handle(object),
                    Handle::from_handle(name),
                );
            } else {
                // DCHECK(IsNullOrUndefined(*object));
                ErrorUtils::throw_load_from_null_or_undefined(
                    IC::isolate(this as *const IC),
                    DirectHandle::from_handle_js_any(object),
                    MaybeDirectHandle::from_handle(name),
                );
                return MaybeDirectHandle::new();
            }
        }
        // If we encounter an object with a deprecated map, we want to update the
        // feedback vector with the migrated map.
        // Mark ourselves as RECOMPUTE_HANDLER so that we don't turn megamorphic due
        // to seeing the same map and handler.
        if migrate_deprecated(IC::isolate(this as *const IC), DirectHandle::from_handle_js_any(object)) {
            IC::update_state(
                this as *mut IC,
                DirectHandle::from_handle_js_any(object),
                DirectHandle::<Object>::from_handle_name(name),
            );
        }
        JSObject::make_prototypes_fast(
            DirectHandle::from_handle_js_any(object),
            WhereToStart::StartAtReceiver,
            IC::isolate(this as *const IC),
        );
        IC::update_lookup_start_object_map(this as *mut IC, DirectHandle::from_handle_js_any(object));
        rt::local!(key = PropertyKey::construct_handle(IC::isolate(this as *const IC), name));
        rt::local!(
            it = LookupIterator::construct_with_key_and_lookup_start_object(
                IC::isolate(this as *const IC),
                receiver,
                *key,
                DirectHandle::from_handle(object),
                LookupIteratorConfiguration::DEFAULT
            )
        );
        // Named lookup in the object.
        lookup_for_read(it, IC::is_any_has(this as *const IC));
        if LookupIterator::is_found(it) || !Self::should_throw_reference_error(this) {
            // Update inline cache and stub cache.
            if use_ic {
                Self::update_caches(this, it);
            } else if matches!(IC::state(this as *const IC), InlineCacheState::NO_FEEDBACK) {
                // Tracing IC stats
                if IC::is_load_global_ic(this as *const IC) {
                    IC::trace_ic(
                        this as *mut IC,
                        c"LoadGlobalIC".as_ptr(),
                        DirectHandle::<Object>::from_handle_name(name),
                    );
                } else {
                    IC::trace_ic(this as *mut IC, c"LoadIC".as_ptr(), DirectHandle::<Object>::from_handle_name(name));
                }
            }
            if IC::is_any_has(this as *const IC) {
                // Named lookup in the object.
                let maybe = JSReceiver::has_property(it);
                if maybe.is_nothing() {
                    return MaybeDirectHandle::new();
                }
                return MaybeDirectHandle::from_handle(FactoryBase::to_boolean(
                    Isolate::factory(IC::isolate(this as *const IC)) as *mut FactoryBase<Factory>,
                    Maybe::from_just(&raw const maybe),
                ));
            }
            // Get the property.
            let mut result = DirectHandle::<Object>::new();
            // DCHECK((isolate)->has_exception());
            assign_return_on_exception_3!(
                &raw mut result,
                Object::get_property(it, IC::is_load_global_ic(this as *const IC))
            );
            if LookupIterator::is_found(it) {
                return MaybeDirectHandle::from_direct_handle(result);
            } else if !Self::should_throw_reference_error(this) {
                return MaybeDirectHandle::from_direct_handle(result);
            }
        }
        IC::reference_error(this as *mut IC, name)
    }
}

impl LoadGlobalIC {
    pub unsafe fn load(this: *mut Self, name: Handle<Name>, update_feedback: bool) -> MaybeDirectHandle<Object> {
        let global = Isolate::global_object(IC::isolate(this as *const IC));
        if is_string_heap_object(name.deref().base) {
            // Look up in script context table.
            let str_name = DirectHandle::from_handle(cast::<String, Name, _, Handle<String>>(name));
            let script_contexts = DirectHandle::with_object(
                Context::script_context_table(
                    JSGlobalObject::native_context(global.arrow().arrow()).arrow() as *const Context
                ),
                IC::isolate(this as *const IC),
            );
            let mut lookup_result = rt::room!(VariableLookupResult);
            if ScriptContextTable::lookup(script_contexts.arrow().arrow().arrow(), str_name, &raw mut lookup_result) {
                let script_context = DirectHandle::with_object(
                    ScriptContextTable::get(script_contexts.arrow().arrow().arrow(), lookup_result.context_index),
                    IC::isolate(this as *const IC),
                );
                if Context::is_element_tdz_hole(script_context.arrow().arrow().arrow(), lookup_result.slot_index) {
                    // Do not install stubs and stay pre-monomorphic for
                    // uninitialized accesses.
                    let isolate = IC::isolate(this as *const IC);
                    Isolate::throw(
                        isolate,
                        TaggedObject::from_tagged_impl(
                            Factory::new_reference_error_with_args_name_handle(
                                Isolate::factory(isolate),
                                MessageTemplate::AccessedUninitializedVariable,
                                name,
                            )
                            .deref()
                            .base
                            .base,
                        ),
                        ptr::null_mut(),
                        false,
                    );
                    return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
                }
                let use_ic = !matches!(IC::state(this as *const IC), InlineCacheState::NO_FEEDBACK)
                    && V8_FLAGS.use_ic.to_value()
                    && update_feedback;
                if use_ic {
                    // 'const' Variables are mutable if REPL mode is enabled. This disables
                    // compiler inlining for all 'const' variables declared in REPL mode.
                    if !FeedbackNexus::configure_lexical_var_mode(
                        IC::nexus_mut(this as *mut IC),
                        lookup_result.context_index,
                        lookup_result.slot_index,
                        is_immutable_lexical_variable_mode(lookup_result.mode) && !lookup_result.is_repl_mode,
                    ) {
                        IC::set_cache(
                            this as *mut IC,
                            DirectHandle::from_handle(name),
                            Handle::from_handle(LoadHandler::load_slow(IC::isolate(this as *const IC))),
                        );
                    }
                    IC::trace_ic(
                        this as *mut IC,
                        c"LoadGlobalIC".as_ptr(),
                        DirectHandle::<Object>::from_handle_name(name),
                    );
                } else if matches!(IC::state(this as *const IC), InlineCacheState::NO_FEEDBACK) {
                    IC::trace_ic(
                        this as *mut IC,
                        c"LoadGlobalIC".as_ptr(),
                        DirectHandle::<Object>::from_handle_name(name),
                    );
                }
                return MaybeDirectHandle::from_direct_handle(Context::get_context(
                    script_context,
                    lookup_result.slot_index,
                    IC::isolate(this as *const IC),
                ));
            }
        }
        LoadIC::load(this as *mut LoadIC, Handle::from_handle(global), name, update_feedback, DirectHandle::new())
    }
}

pub unsafe fn add_one_receiver_map_if_missing(
    receiver_maps_and_handlers: *mut MapsAndHandlers,
    new_receiver_map: Handle<Map>,
) -> bool {
    rt::dcheck!(!new_receiver_map.base.is_null());
    if Map::is_deprecated(new_receiver_map.arrow().arrow()) {
        return false;
    }
    let range = MapsAndHandlers::maps(receiver_maps_and_handlers);
    for map in rt::values(range.begin(), range.end()) {
        if !map.is_null() && map.is_identical_to(new_receiver_map) {
            return false;
        }
    }
    MapsAndHandlers::emplace_back(
        receiver_maps_and_handlers,
        DirectHandle::from_handle(new_receiver_map),
        MaybeObjectDirectHandle::new(),
    );
    true
}

pub unsafe fn get_accessor_context(
    call_optimization: *const CallOptimization,
    holder_map: Tagged<Map>,
    isolate: *mut Isolate,
) -> DirectHandle<NativeContext> {
    let mut maybe_context = CallOptimization::get_accessor_context(call_optimization, holder_map);
    // Holders which are remote objects are not expected in the IC system.
    check!(maybe_context.base.base.base.base.base.has_value(), c"maybe_context.has_value()");
    direct_handle_tagged::<NativeContext, Tagged<NativeContext>>(*optional::value_mut(&raw mut maybe_context), isolate)
}

impl IC {
    pub unsafe fn update_homomorphic_ic(
        this: *mut Self,
        new_handler: *const MaybeObjectDirectHandle,
        name: DirectHandle<Name>,
    ) -> bool {
        if !V8_FLAGS.homomorphic_ic.to_value() {
            return false;
        }
        // TODO(leszeks): Support KeyedLoadIC, StoreIC and KeyedStoreIC.
        if !Self::is_load_ic(this) {
            return false;
        }
        // TODO(leszeks): Support non-Smi handlers (particularly for prototype
        // access in subclasses).
        let mut new_smi_handler = TaggedSmi::new();
        if !try_cast_tagged_smi::<MaybeObject>((*new_handler).deref(), &raw mut new_smi_handler) {
            return false;
        }
        // TODO(leszeks): Support non-field cases
        if !matches!(<BitField<LoadHandlerKind, 0, 4>>::decode(new_smi_handler.value() as u32), LoadHandlerKind::Field)
        {
            return false;
        }
        rt::object!(maps_and_handlers = MapsAndHandlers::construct(Self::isolate(this)));
        if matches!(Self::state(this), InlineCacheState::MONOMORPHIC)
            || matches!(Self::state(this), InlineCacheState::POLYMORPHIC)
        {
            FeedbackNexus::extract_maps_and_handlers(
                Self::nexus_mut(this),
                maps_and_handlers,
                &mut rt::scoped(function_3::<*mut Handle<Map>, MaybeHandle<Map>>::new()).0,
            );
            let mut begin = MapsAndHandlers::begin(maps_and_handlers);
            let end = MapsAndHandlers::end(maps_and_handlers);
            while MapsAndHandlersIterator::ne(&raw mut begin, end) {
                let old_handler = begin.deref().second;
                if old_handler.deref().base.ne_strong(new_smi_handler.base) {
                    return false;
                }
                MapsAndHandlersIterator::inc(&raw mut begin);
            }
        } else if matches!(Self::state(this), InlineCacheState::HOMOMORPHIC) {
            // TODO(leszeks): We should expect to never hit this path when the handlers
            // match, since they should be handled in the IC, but we currently do for
            // LoadIC_Megamorphic called from optimized code that saw homomorphic
            // feedback. Once we have handling of homomorphic feedback in optimized
            // code, we should harden this path, e.g. with:
            //
            // DCHECK_NE(nexus()->get_feedback_extra(), new_smi_handler);
            if V8_FLAGS.sparkplug_plus.to_value() && matches!(Self::caller_frame_type(this), CallerFrameType::Baseline)
            {
                return true;
            }
            return false;
        } else {
            let _cmp = cmp_eq_impl_inline_cache_state(Self::state(this), InlineCacheState::RECOMPUTE_HANDLER);
            rt::check!(_cmp, v8_fatal, c"state() == RECOMPUTE_HANDLER");
        }
        let capacity = V8_FLAGS.homomorphic_ic_count.to_value();
        rt::dcheck!(is_power_of_two_u32(capacity));
        let array = DirectHandle::from_handle(WeakHomomorphicFixedArray::make(
            Self::isolate(this),
            capacity,
            AllocationType::Old,
            MaybeDirectHandle::new(),
        ));
        let get_hash = move |map: Tagged<Map>| {
            ((map.base.base.ptr() >> TAGGED_SIZE_LOG2) & capacity.wrapping_sub(1) as usize) as i32
        };
        let mut begin = MapsAndHandlers::begin(maps_and_handlers);
        let end = MapsAndHandlers::end(maps_and_handlers);
        while MapsAndHandlersIterator::ne(&raw mut begin, end) {
            let map = begin.deref().first;
            <TaggedArrayBase<WeakHomomorphicFixedArray, MaybeObject>>::set_value(
                array.arrow().arrow().arrow() as *mut TaggedArrayBase<WeakHomomorphicFixedArray, MaybeObject>,
                get_hash(map.deref()) as u32,
                TaggedUnion::from_tagged_weak(make_weak(map.deref())),
                DEFAULT_MODE,
            );
            MapsAndHandlersIterator::inc(&raw mut begin);
        }
        <TaggedArrayBase<WeakHomomorphicFixedArray, MaybeObject>>::set_value(
            array.arrow().arrow().arrow() as *mut TaggedArrayBase<WeakHomomorphicFixedArray, MaybeObject>,
            get_hash(Self::lookup_start_object_map(this).deref()) as u32,
            TaggedUnion::from_tagged_weak(make_weak(Self::lookup_start_object_map(this).deref())),
            DEFAULT_MODE,
        );
        FeedbackNexus::configure_homomorphic(Self::nexus_mut(this), array, new_handler);
        Self::on_feedback_changed(this, c"Homomorphic".as_ptr());
        true
    }

    pub unsafe fn update_mega_domic(
        this: *mut Self,
        handler: *const MaybeObjectDirectHandle,
        name: DirectHandle<Name>,
    ) -> bool {
        if !V8_FLAGS.mega_dom_ic.to_value() {
            return false;
        }
        // TODO(gsathya): Enable fuzzing once this feature is more stable.
        if V8_FLAGS.fuzzing.to_value() {
            return false;
        }
        // TODO(gsathya): Support KeyedLoadIC, StoreIC and KeyedStoreIC.
        if !Self::is_load_ic(this) {
            return false;
        }
        // Check if DOM protector cell is valid.
        if !Protectors::is_mega_dom_intact(Self::isolate(this)) {
            return false;
        }
        // Check if current lookup object is an API object
        let map = DirectHandle::from_handle(Self::lookup_start_object_map(this));
        if !is_js_api_object(Map::instance_type(map.arrow().arrow().arrow())) {
            return false;
        }
        let mut accessor_obj = Handle::<Object>::new();
        // TODO(gsathya): Check if there are overloads possible for this accessor and
        // transition only if it isn't possible.
        if !Self::accessor(this).to_handle(&raw mut accessor_obj) {
            return false;
        }
        // TODO(gsathya): This is also created in IC::compute_handler, find a way to
        // reuse it here.
        rt::local!(
            CallOptimization,
            call_optimization = CallOptimization::construct::<Isolate>(Self::isolate(this), accessor_obj)
        );
        // Check if accessor is an API function
        if !CallOptimization::is_simple_api_call(call_optimization) {
            return false;
        }
        // Check if accessor requires access checks
        if CallOptimization::accept_any_receiver(call_optimization) {
            return false;
        }
        // Check if accessor requires signature checks
        if !CallOptimization::requires_signature_check(call_optimization) {
            return false;
        }
        // Check if the receiver is the holder
        let mut holder_lookup = HolderLookup::HolderNotFound;
        CallOptimization::lookup_holder_of_expected_type::<Isolate>(
            call_optimization,
            Self::isolate(this),
            map,
            &raw mut holder_lookup,
        );
        if !matches!(holder_lookup, HolderLookup::HolderIsReceiver) {
            return false;
        }
        let accessor_context = get_accessor_context(call_optimization, map.deref(), Self::isolate(this));
        let fti: DirectHandle<FunctionTemplateInfo> = if is_js_function(accessor_obj.deref_object()) {
            direct_handle_tagged::<FunctionTemplateInfo, Tagged<FunctionTemplateInfo>>(
                SharedFunctionInfo::api_func_data(
                    JSFunction::shared(
                        cast::<JSFunction, Object, _, Tagged<JSFunction>>(accessor_obj.deref_object()).arrow(),
                    )
                    .arrow(),
                ),
                Self::isolate(this),
            )
        } else {
            DirectHandle::from_handle(cast::<FunctionTemplateInfo, Object, _, Handle<FunctionTemplateInfo>>(
                accessor_obj,
            ))
        };
        let new_handler = Factory::new_mega_dom_handler(
            Isolate::factory(Self::isolate(this)),
            MaybeObjectDirectHandle::weak(DirectHandle::from_direct_handle_function_template_info(fti)),
            MaybeObjectDirectHandle::weak(DirectHandle::from_direct_handle_native_context(accessor_context)),
        );
        FeedbackNexus::configure_mega_dom(
            Self::nexus_mut(this),
            &MaybeObjectDirectHandle::with_object(DirectHandle::<Object>::from_direct_handle_mega_dom_handler(
                new_handler,
            )),
        );
        true
    }

    pub unsafe fn update_one_map_many_names_ic(this: *mut Self, new_name: DirectHandle<Name>) -> bool {
        if !matches!(Self::state(this), InlineCacheState::MONOMORPHIC) {
            return false;
        }
        if !Self::is_keyed_load_ic(this) && !Self::is_keyed_store_ic(this) {
            return false;
        }
        // For JS objects, using the generic stub is faster. Wasm objects benefit
        // from collecting a map that the optimizing compiler can use.
        let old_map = FeedbackNexus::get_first_map(Self::nexus_mut(this));
        if old_map.base.is_null() || !is_any_wasm_object_map(old_map) {
            return false;
        }
        if old_map.base.base.ne(Self::lookup_start_object_map(this).deref().base.base) {
            return false;
        }
        let old_name = FeedbackNexus::get_name(Self::nexus_mut(this));
        if old_name.base.is_null() {
            // Saw indexed access before.
            return false;
        }
        if old_name.base.base.eq(new_name.deref().base.base) {
            // Something else is wrong.
            return false;
        }
        let generic = DirectHandle::<Smi>::from_handle(if Self::is_keyed_load_ic(this) {
            LoadHandler::load_generic_with_isolate(Self::isolate(this))
        } else {
            StoreHandler::store_generic_with_isolate(Self::isolate(this))
        });
        Self::configure_vector_state_name_map(
            this,
            DirectHandle::new(),
            DirectHandle::from_handle(Self::lookup_start_object_map(this)),
            DirectHandle::from_direct_handle_smi(generic),
        );
        true
    }

    pub unsafe fn update_polymorphic_ic(
        this: *mut Self,
        name: DirectHandle<Name>,
        handler: *const MaybeObjectDirectHandle,
    ) -> bool {
        // DCHECK(is_handler(*handler));
        if Self::is_keyed(this) && !matches!(Self::state(this), InlineCacheState::RECOMPUTE_HANDLER) {
            if FeedbackNexus::get_name(Self::nexus_mut(this)).base.base.ne(name.deref().base.base) {
                return false;
            }
        }
        let map = DirectHandle::from_handle(Self::lookup_start_object_map(this));
        rt::object!(maps_and_handlers = MapsAndHandlers::construct(Self::isolate(this)));
        MapsAndHandlers::reserve(maps_and_handlers, V8_FLAGS.max_valid_polymorphic_map_count.to_value() as usize);
        let mut deprecated_maps: i32 = 0;
        let mut handler_to_overwrite: i32 = -1;
        let mut override_handler = *handler;
        let mut i: i32 = 0;
        {
            rt::local!(it = FeedbackIterator::construct(Self::nexus_mut(this)));
            while !FeedbackIterator::done(it) {
                'next: {
                    if FeedbackIterator::handler(it).base.is_cleared_weak() {
                        break 'next;
                    }
                    let existing_handler = MaybeObjectDirectHandle::with_object_tagged_maybe_object(
                        FeedbackIterator::handler(it),
                        Self::isolate(this),
                    );
                    let existing_map = DirectHandle::with_object(FeedbackIterator::map(it), Self::isolate(this));
                    MapsAndHandlers::emplace_back(maps_and_handlers, existing_map, existing_handler);
                    if Map::is_deprecated(existing_map.arrow().arrow().arrow()) {
                        // Filter out deprecated maps to ensure their instances get migrated.
                        deprecated_maps = deprecated_maps.wrapping_add(1);
                    } else if map.is_identical_to_direct_handle(existing_map) {
                        if LoadHandler::is_fast_proxy_handler((*handler).deref())
                            && !DataHandler::are_equivalent(handler, &raw const existing_handler)
                        {
                            // Special case for FastProxy: if we are seeing the same map again,
                            // this means the inner loadIC or the inner callIC missed. We
                            // downgrade to a normal slow proxy handler and not directly to
                            // MEGAMORPHIC.
                            override_handler = MaybeObjectDirectHandle::with_object(DirectHandle::from_handle_smi(
                                LoadHandler::load_proxy(Self::isolate(this)),
                            ));
                        }
                        // If both map and handler stayed the same (and the name is also the
                        // same as checked above, for keyed accesses), we're not progressing
                        // in the lattice and need to go MEGAMORPHIC instead. There's one
                        // exception to this rule, which is when we're in RECOMPUTE_HANDLER
                        // state, there we allow to migrate to a new handler.
                        if DataHandler::are_equivalent(&raw const override_handler, &raw const existing_handler)
                            && !matches!(Self::state(this), InlineCacheState::RECOMPUTE_HANDLER)
                        {
                            if V8_FLAGS.sparkplug_plus.to_value()
                                && matches!(Self::caller_frame_type(this), CallerFrameType::Baseline)
                            {
                                return true;
                            }
                            return false;
                        }
                        if Map::is_dictionary_map(map.arrow().arrow().arrow()) && !is_js_proxy_map(map.deref()) {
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
                        && Self::is_transition_of_monomorphic_target(this, existing_map.deref(), map.deref())
                    {
                        handler_to_overwrite = i;
                    }
                    i = i.wrapping_add(1);
                }
                FeedbackIterator::advance(it);
            }
        }
        rt::dcheck!(i as i128 <= MapsAndHandlers::size(maps_and_handlers) as i128);
        let number_of_maps = MapsAndHandlers::size(maps_and_handlers) as i32;
        let mut number_of_valid_maps =
            number_of_maps.wrapping_sub(deprecated_maps).wrapping_sub((handler_to_overwrite != -1) as i32);
        if number_of_valid_maps >= V8_FLAGS.max_valid_polymorphic_map_count.to_value() {
            return false;
        }
        if deprecated_maps >= V8_FLAGS.max_valid_polymorphic_map_count.to_value() {
            return false;
        }
        if number_of_maps == 0
            && !matches!(Self::state(this), InlineCacheState::MONOMORPHIC)
            && !matches!(Self::state(this), InlineCacheState::POLYMORPHIC)
        {
            return false;
        }
        number_of_valid_maps += 1;
        if number_of_valid_maps == 1 {
            Self::configure_vector_state_name_map_maybe_object_direct_handle(
                this,
                name,
                DirectHandle::from_handle(Self::lookup_start_object_map(this)),
                &raw const override_handler,
            );
        } else {
            if Self::is_keyed(this)
                && FeedbackNexus::get_name(Self::nexus_mut(this)).base.base.ne(name.deref().base.base)
            {
                return false;
            }
            if handler_to_overwrite >= 0 {
                MapsAndHandlers::set_handler(maps_and_handlers, handler_to_overwrite as usize, override_handler);
                if !map.is_identical_to_direct_handle(
                    *MapsAndHandlers::maps(maps_and_handlers).index(handler_to_overwrite as usize),
                ) {
                    MapsAndHandlers::set_map(maps_and_handlers, handler_to_overwrite as usize, map);
                }
            } else {
                MapsAndHandlers::emplace_back(maps_and_handlers, map, override_handler);
            }
            Self::configure_vector_state_name(this, name, maps_and_handlers);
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
    pub unsafe fn get_current_baseline_builtin(this: *const Self, out_pc: *mut usize) -> Builtin {
        if !matches!(Self::caller_frame_type(this), CallerFrameType::Baseline) {
            return builtin::NoBuiltinId;
        }
        if !Isolate::is_short_builtin_calls_enabled(Self::isolate(this)) {
            return builtin::NoBuiltinId;
        }
        let entry = Isolate::c_entry_fp(Isolate::thread_local_top_mut((*this).isolate));
        let pc_address = entry.wrapping_add(CommonFrameConstants::CALLER_PC_OFFSET as usize) as *mut usize;
        let pc = StackFrame::read_pc(pc_address).wrapping_sub(Assembler::CALL_TARGET_ADDRESS_OFFSET as usize);
        if !out_pc.is_null() {
            *out_pc = pc;
        }
        let current = Assembler::target_address_at(pc, NULL_ADDRESS);
        let current_builtin = OffHeapInstructionStream::try_lookup_code((*this).isolate, current);
        rt::dcheck!(current == Builtins::EntryOf(current_builtin, (*this).isolate));
        current_builtin
    }

    pub unsafe fn maybe_patch_code(this: *mut Self, handler: Builtin) {
        check_3!(V8_FLAGS.sparkplug_plus, c"v8_flags.sparkplug_plus");
        if handler == builtin::Illegal {
            return;
        }
        let mut pc: usize = 0;
        let current_builtin = Self::get_current_baseline_builtin(this, &raw mut pc);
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
        let target = Builtins::EntryOf(target_builtin, (*this).isolate);
        let mut jit_allocation = rt::room!(WritableJitAllocation);
        WritableJitAllocation::for_patchable_baseline_jit(
            &raw mut jit_allocation,
            pc,
            Assembler::CALL_TARGET_ADDRESS_OFFSET as usize,
        );
        let _jit_allocation = rt::guard(&raw mut jit_allocation);
        Assembler::set_target_address_at(
            pc,
            NULL_ADDRESS,
            target,
            &raw mut jit_allocation,
            ICacheFlushMode::FLUSH_ICACHE_IF_NEEDED,
        );
    }

    pub unsafe fn update_monomorphic_ic(
        this: *mut Self,
        handler: *const MaybeObjectDirectHandle,
        name: DirectHandle<Name>,
    ) {
        // DCHECK(is_handler(*handler));
        Self::configure_vector_state_name_map_maybe_object_direct_handle(
            this,
            name,
            DirectHandle::from_handle(Self::lookup_start_object_map(this)),
            handler,
        );
    }

    pub unsafe fn copy_ic_to_megamorphic_cache(this: *mut Self, name: DirectHandle<Name>) {
        rt::object!(maps_and_handlers = MapsAndHandlers::construct(Self::isolate(this)));
        FeedbackNexus::extract_maps_and_handlers(
            Self::nexus_mut(this),
            maps_and_handlers,
            &mut rt::scoped(function_3::<*mut Handle<Map>, MaybeHandle<Map>>::new()).0,
        );
        let mut begin = MapsAndHandlers::begin(maps_and_handlers);
        let end = MapsAndHandlers::end(maps_and_handlers);
        while MapsAndHandlersIterator::ne(&raw mut begin, end) {
            let pair { first: map, second: handler } = begin.deref();
            Self::update_megamorphic_cache(this, map, name, &raw const handler);
            MapsAndHandlersIterator::inc(&raw mut begin);
        }
    }

    pub unsafe fn is_transition_of_monomorphic_target(
        this: *mut Self,
        source_map: Tagged<Map>,
        target_map: Tagged<Map>,
    ) -> bool {
        if source_map.base.is_null() {
            return true;
        }
        if target_map.base.is_null() {
            return false;
        }
        if Map::is_abandoned_prototype_map(source_map.arrow()) {
            return false;
        }
        let target_elements_kind = Map::elements_kind(target_map.arrow());
        let more_general_transition =
            is_more_general_elements_kind_transition(Map::elements_kind(source_map.arrow()), target_elements_kind);
        let mut transitioned_map = <Tagged<Map>>::new();
        if more_general_transition {
            let mut single_map: [DirectHandle<Map>; 1] =
                [direct_handle_tagged::<Map, Tagged<Map>>(target_map, (*this).isolate)];
            transitioned_map = Map::find_elements_kind_transitioned_map(
                source_map.arrow(),
                Self::isolate(this),
                <span<DirectHandle<Map>>>::from_arr(&raw mut single_map),
                ConcurrencyMode::Synchronous,
            );
        }
        transitioned_map.base.base.eq(target_map.base.base)
    }

    pub unsafe fn get_handler_polymorphic(this: *mut Self) -> Builtin {
        if Self::is_load_ic(this) {
            return builtin::LoadICGenericBaseline;
        }
        builtin::Illegal
    }

    pub unsafe fn get_handler_homomorphic(this: *mut Self) -> Builtin {
        if Self::is_load_ic(this) {
            return builtin::LoadICGenericBaseline;
        }
        builtin::Illegal
    }

    pub unsafe fn get_handler_megamorphic(this: *mut Self) -> Builtin {
        if Self::is_load_ic(this) {
            return builtin::LoadICGenericBaseline;
        }
        builtin::Illegal
    }

    pub unsafe fn try_heal_monomorphic_ic(this: *mut Self, handler: *const MaybeObjectHandle) -> bool {
        if !V8_FLAGS.sparkplug_plus.to_value() {
            return false;
        }
        if !matches!(Self::caller_frame_type(this), CallerFrameType::Baseline) {
            return false;
        }
        let feedback_map = FeedbackNexus::get_first_map(Self::nexus_mut(this));
        if feedback_map.base.is_null() {
            return false;
        }
        if feedback_map.base.base.ne(Self::lookup_start_object_map(this).deref().base.base) {
            return false;
        }
        let feedback_handler = FeedbackNexus::find_handler_for_map(
            Self::nexus_mut(this),
            DirectHandle::from_handle(Self::lookup_start_object_map(this)),
        );
        if feedback_handler.is_null() {
            return false;
        }
        if !DataHandler::are_equivalent(
            &raw const feedback_handler,
            &MaybeObjectDirectHandle::from_maybe_object_handle(*handler),
        ) {
            return false;
        }
        let current_builtin = Self::get_current_baseline_builtin(this, ptr::null_mut());
        // DCHECK(current_builtin == Builtin::kLoadICUninitializedBaseline ||
        //     IsMonomorphicLoadICHandler(current_builtin));
        if current_builtin != builtin::LoadICUninitializedBaseline {
            return false;
        }
        // The map/handler is already in the feedback, but we missed in baseline.
        // This means the baseline code was out of sync (still uninitialized).
        // We patch it to the monomorphic handler.
        Self::maybe_patch_code(
            this,
            FeedbackNexus::ic_handler_with_feedback_extra(feedback_handler.deref(), Self::kind(this)),
        );
        true
    }

    pub unsafe fn set_cache(this: *mut Self, name: DirectHandle<Name>, handler: Handle<Object>) {
        Self::set_cache_maybe_object_handle(this, name, &MaybeObjectHandle::with_object(handler));
    }

    pub unsafe fn set_cache_maybe_object_handle(
        this: *mut Self,
        name: DirectHandle<Name>,
        handler: *const MaybeObjectHandle,
    ) {
        // DCHECK(is_handler(*handler));
        // Currently only load and store ICs support non-code handlers.
        // DCHECK(is_any_load() || is_any_store() || is_any_has());
        let on = Self::state(this);
        match on {
            InlineCacheState::NO_FEEDBACK => {
                unreachable!();
            }
            InlineCacheState::UNINITIALIZED => {
                Self::update_monomorphic_ic(this, &MaybeObjectDirectHandle::from_maybe_object_handle(*handler), name);
                if V8_FLAGS.sparkplug_plus.to_value() {
                    let ic_handler =
                        FeedbackNexus::ic_handler_with_feedback_extra((*handler).deref(), Self::kind(this));
                    Self::maybe_patch_code(this, ic_handler);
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
                                if Self::is_global_ic(this) {
                                    Self::update_monomorphic_ic(
                                        this,
                                        &MaybeObjectDirectHandle::from_maybe_object_handle(*handler),
                                        name,
                                    );
                                    break 'switch;
                                }
                                if Self::try_heal_monomorphic_ic(this, handler) {
                                    break 'switch;
                                }
                                if Self::update_one_map_many_names_ic(this, name) {
                                    break 'switch;
                                }
                            }
                            if Self::update_polymorphic_ic(
                                this,
                                name,
                                &MaybeObjectDirectHandle::from_maybe_object_handle(*handler),
                            ) {
                                if V8_FLAGS.sparkplug_plus.to_value() {
                                    Self::maybe_patch_code(this, Self::get_handler_polymorphic(this));
                                }
                                break 'switch;
                            }
                            if Self::update_mega_domic(
                                this,
                                &MaybeObjectDirectHandle::from_maybe_object_handle(*handler),
                                name,
                            ) {
                                break 'switch;
                            }
                        }
                        if Self::update_homomorphic_ic(
                            this,
                            &MaybeObjectDirectHandle::from_maybe_object_handle(*handler),
                            name,
                        ) {
                            if V8_FLAGS.sparkplug_plus.to_value() {
                                Self::maybe_patch_code(this, Self::get_handler_homomorphic(this));
                            }
                            break 'switch;
                        }
                        if !Self::is_keyed(this) || matches!(Self::state(this), InlineCacheState::RECOMPUTE_HANDLER) {
                            Self::copy_ic_to_megamorphic_cache(this, name);
                        }
                    }
                    Self::configure_vector_state(
                        this,
                        InlineCacheState::MEGAMORPHIC,
                        DirectHandle::from_direct_handle_name(name),
                    );
                }
                Self::update_megamorphic_cache(
                    this,
                    DirectHandle::from_handle(Self::lookup_start_object_map(this)),
                    name,
                    &MaybeObjectDirectHandle::from_maybe_object_handle(*handler),
                );
                if V8_FLAGS.sparkplug_plus.to_value() {
                    Self::maybe_patch_code(this, Self::get_handler_megamorphic(this));
                }
                // Indicate that we've handled this case.
                (*this).vector_set = true;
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
    pub unsafe fn update_caches(this: *mut Self, lookup: *mut LookupIterator) {
        let handler: MaybeObjectHandle;
        if matches!(LookupIterator::state(lookup), LookupIteratorState::ACCESS_CHECK) {
            handler = MaybeObjectHandle::with_object(Handle::from_handle(LoadHandler::load_slow(IC::isolate(
                this as *const IC,
            ))));
        } else if !LookupIterator::is_found(lookup) {
            if LookupIterator::is_any_private_name(lookup) {
                handler = MaybeObjectHandle::with_object(Handle::from_handle(LoadHandler::load_slow(IC::isolate(
                    this as *const IC,
                ))));
            } else {
                handler = MaybeObjectHandle::with_object(LoadHandler::load_non_existent_with_lookup_start_object_map(
                    IC::isolate(this as *const IC),
                    DirectHandle::from_handle(IC::lookup_start_object_map(this as *mut IC)),
                ));
            }
        } else if IC::is_load_global_ic(this as *const IC)
            && matches!(LookupIterator::state(lookup), LookupIteratorState::JSPROXY)
        {
            // If there is proxy just install the slow stub since we need to call the
            // has_property trap for global loads. The ProxyGetProperty builtin doesn't
            // handle this case.
            handler = MaybeObjectHandle::with_object(Handle::from_handle(LoadHandler::load_slow(IC::isolate(
                this as *const IC,
            ))));
        } else if matches!(LookupIterator::state(lookup), LookupIteratorState::MODULE_NAMESPACE) {
            return;
        } else {
            if IC::is_load_global_ic(this as *const IC) {
                // DCHECK_EQ(LookupIterator::DATA, lookup->state());
                LookupIterator::try_lookup_cached_property(lookup);
                if matches!(LookupIterator::state(lookup), LookupIteratorState::DATA)
                    && LookupIterator::get_receiver(lookup)
                        .is_identical_to_direct_handle(LookupIterator::get_holder::<Object>(lookup))
                {
                    // DCHECK(is_js_global_object(*lookup->get_receiver()));
                    // Now update the cell in the feedback vector.
                    FeedbackNexus::configure_property_cell_mode(
                        IC::nexus_mut(this as *mut IC),
                        LookupIterator::get_property_cell(lookup),
                    );
                    IC::trace_ic(
                        this as *mut IC,
                        c"LoadGlobalIC".as_ptr(),
                        DirectHandle::from_direct_handle_name(LookupIterator::name(lookup)),
                    );
                    return;
                }
                // Own DATA properties above are accessed directly via PropertyCell on the
                // JSGlobalObject and don't involve the JSGlobalProxy. For anything else
                // (e.g. prototype accessors), the handler would substitute global_proxy
                // as the receiver without performing an access check on it, and
                // LookupIterator didn't fail an access check because JSGlobalObject
                // belongs to the current (detached) native context while its global_proxy
                // may have been rebound to a new cross-origin context.
                if JSGlobalObject::is_detached(
                    cast::<JSGlobalObject, JSAny, _, Tagged<JSGlobalObject>>(
                        LookupIterator::get_receiver(lookup).deref_2(),
                    )
                    .arrow(),
                ) {
                    IC::set_cache(
                        this as *mut IC,
                        LookupIterator::get_name(lookup),
                        Handle::from_handle(LoadHandler::load_slow(IC::isolate(this as *const IC))),
                    );
                    IC::trace_ic(
                        this as *mut IC,
                        c"LoadGlobalIC".as_ptr(),
                        DirectHandle::from_direct_handle_name(LookupIterator::get_name(lookup)),
                    );
                    return;
                }
            }
            handler = Self::compute_handler(this, lookup);
            check!(matches!(LookupIterator::state(lookup), LookupIteratorState::STRING_LOOKUP_START_OBJECT) || LookupIterator::get_holder::<Object>(lookup).deref_object().base.eq(LookupIterator::lookup_start_object(lookup).deref_2().base.base) || LoadHandler::can_handle_holder_not_lookup_start(handler.object().deref_object()), c"lookup->state() == LookupIterator::STRING_LOOKUP_START_OBJECT || *lookup->GetHolder<Object>() == *(lookup->lookup_start_object()) || LoadHandler::CanHandleHolderNotLookupStart(*handler.object())");
        }
        // Can't use {lookup->name()} because the LookupIterator might be in
        // "elements" mode for keys that are strings representing integers above
        // JSArray::kMaxIndex.
        IC::set_cache_maybe_object_handle(this as *mut IC, LookupIterator::get_name(lookup), &raw const handler);
        IC::trace_ic(
            this as *mut IC,
            c"LoadIC".as_ptr(),
            DirectHandle::from_direct_handle_name(LookupIterator::get_name(lookup)),
        );
    }
}

impl IC {
    pub unsafe fn stub_cache(this: *mut Self) -> *mut StubCache {
        // Each IC kind needs its own stub cache: a has-handler and a load-handler
        // for the same (map, name) pair are not interchangeable.
        if Self::is_any_has(this) {
            Isolate::has_stub_cache(Self::isolate(this))
        } else if Self::is_any_load(this) {
            Isolate::load_stub_cache(Self::isolate(this))
        } else if Self::is_any_define_own(this) {
            Isolate::define_own_stub_cache(Self::isolate(this))
        } else {
            Isolate::store_stub_cache(Self::isolate(this))
        }
    }

    pub unsafe fn update_megamorphic_cache(
        this: *mut Self,
        map: DirectHandle<Map>,
        name: DirectHandle<Name>,
        handler: *const MaybeObjectDirectHandle,
    ) {
        if !Self::is_any_has(this) && LoadHandler::is_fast_proxy_handler((*handler).deref()) {
            // Special case for FastProxy: if we are seeing the same map again,
            // this means the inner loadIC or the inner callIC missed. We downgrade
            // to a normal slow proxy handler and not directly to MEGAMORPHIC.
            StubCache::set(
                Self::stub_cache(this),
                name.deref(),
                map.deref(),
                MaybeObjectDirectHandle::with_object(DirectHandle::from_handle_smi(LoadHandler::load_proxy(
                    Self::isolate(this),
                )))
                .deref(),
            );
        } else {
            StubCache::set(Self::stub_cache(this), name.deref(), map.deref(), (*handler).deref());
        }
    }
}

impl LoadIC {
    pub unsafe fn compute_handler(this: *mut Self, lookup: *mut LookupIterator) -> MaybeObjectHandle {
        let receiver = DirectHandle::<Object>::from_direct_handle_js_any(LookupIterator::get_receiver(lookup));
        let roots = ReadOnlyRoots::from_isolate(IC::isolate(this as *const IC));
        let lookup_start_object =
            DirectHandle::<Object>::from_direct_handle_js_any(LookupIterator::lookup_start_object(lookup));
        // `in` cannot be called on strings, and will always return true for string
        // wrapper length and function prototypes. The latter two cases are given
        // LoadHandler::load_native_data_property below.
        if !IC::is_any_has(this as *const IC) && !LookupIterator::is_element(lookup) {
            if is_string(lookup_start_object.deref_object())
                && LookupIterator::name(lookup).deref().base.base.eq(roots.length_string().base.base.base)
            {
                return MaybeObjectHandle::with_object(Handle::<Object>::from_handle(Builtins::code_handle(
                    Isolate::builtins(IC::isolate(this as *const IC)),
                    builtin::LoadIC_StringLength,
                )));
            }
            if is_string_wrapper(lookup_start_object.deref_object())
                && LookupIterator::name(lookup).deref().base.base.eq(roots.length_string().base.base.base)
            {
                return MaybeObjectHandle::with_object(Handle::<Object>::from_handle(Builtins::code_handle(
                    Isolate::builtins(IC::isolate(this as *const IC)),
                    builtin::LoadIC_StringWrapperLength,
                )));
            }
            // Use specialized code for getting prototype of functions.
            if is_js_function(lookup_start_object.deref_object())
                && LookupIterator::name(lookup).deref().base.base.eq(roots.prototype_string().base.base.base)
                && !JSFunction::prototype_requires_runtime_lookup(
                    cast::<JSFunction, Object, _, Tagged<JSFunction>>(lookup_start_object.deref_object()).arrow(),
                )
            {
                return MaybeObjectHandle::with_object(Handle::<Object>::from_handle(Builtins::code_handle(
                    Isolate::builtins(IC::isolate(this as *const IC)),
                    builtin::LoadIC_FunctionPrototype,
                )));
            }
        }
        let map = DirectHandle::from_handle(IC::lookup_start_object_map(this as *mut IC));
        let holder_is_lookup_start_object =
            lookup_start_object.is_identical_to_direct_handle(LookupIterator::get_holder::<JSReceiver>(lookup));
        match LookupIterator::state(lookup) {
            LookupIteratorState::INTERCEPTOR => {
                let holder = LookupIterator::get_holder::<JSObject>(lookup);
                let interceptor_info = DirectHandle::with_object(
                    JSObject::get_named_interceptor(holder.arrow().arrow().arrow()),
                    IC::isolate(this as *const IC),
                );
                if holder_is_lookup_start_object {
                    InterceptorInfo::non_masking(interceptor_info.arrow().arrow().arrow());
                    let handler = LoadHandler::load_interceptor_holder_is_lookup_startup_object(
                        IC::isolate(this as *const IC),
                        map,
                        interceptor_info,
                    );
                    return MaybeObjectHandle::with_object(Handle::from_handle(handler));
                }
                let holder_for_api = DirectHandle::with_object(
                    LookupIterator::get_holder_for_api(lookup),
                    IC::isolate(this as *const IC),
                );
                let mut smi_handler = LoadHandler::load_interceptor(InterceptorInfo::non_masking(
                    interceptor_info.arrow().arrow().arrow(),
                ));
                let handler = LoadHandler::load_from_prototype(
                    IC::isolate(this as *const IC),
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
                let holder = indirect_handle_with_isolate(
                    LookupIterator::get_holder::<JSObject>(lookup),
                    IC::isolate(this as *const IC),
                );
                // Use simple field loads for some well-known callback properties.
                // The method will only return true for absolute truths based on the
                // lookup start object maps.
                let mut field_index = FieldIndex::new();
                let mut fake_descriptor_index = InternalIndex::not_found();
                if Accessors::is_js_object_field_accessor(
                    IC::isolate(this as *const IC),
                    map,
                    LookupIterator::name(lookup),
                    &raw mut field_index,
                    &raw mut fake_descriptor_index,
                ) {
                    // TODO(leszeks): Add magic value to handle accessor fields.
                    return MaybeObjectHandle::with_object(Handle::from_handle(LoadHandler::load_field(
                        IC::isolate(this as *const IC),
                        field_index,
                        fake_descriptor_index,
                    )));
                }
                if is_js_module_namespace_heap_object(holder.deref().base) {
                    let exports = DirectHandle::with_object(
                        Module::exports(
                            JSModuleNamespace::module(
                                cast::<JSModuleNamespace, JSObject, _, Handle<JSModuleNamespace>>(holder)
                                    .arrow()
                                    .arrow(),
                            )
                            .arrow(),
                        ),
                        IC::isolate(this as *const IC),
                    );
                    let entry = HashTable::find_entry_read_only_roots::<
                        _,
                        { ENTRY_SIZE },
                        { ELEMENTS_START_INDEX },
                        { ObjectHashTableShapeBase::MATCH_NEEDS_HOLE_CHECK },
                        ObjectHashTableShapeBase,
                    >(
                        exports.arrow().arrow().arrow() as *mut HashTable<ObjectHashTable, ObjectHashTableShape>,
                        roots,
                        DirectHandle::<Object>::from_direct_handle_name(LookupIterator::name(lookup)),
                        Smi::to_int(Object::get_hash(TaggedObject::from_tagged_impl(
                            LookupIterator::name(lookup).deref().base.base,
                        ))),
                    );
                    // We found the accessor, so the entry must exist.
                    check!(entry.is_found(), c"entry.is_found()");
                    let value_index =
                        ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::entry_to_value_index(entry);
                    let mut smi_handler = LoadHandler::load_module_export(IC::isolate(this as *const IC), value_index);
                    if holder_is_lookup_start_object {
                        return MaybeObjectHandle::with_object(Handle::from_handle(smi_handler));
                    }
                    return MaybeObjectHandle::with_object(Handle::from_handle(LoadHandler::load_from_prototype(
                        IC::isolate(this as *const IC),
                        map,
                        DirectHandle::from_handle_js_object(holder),
                        smi_handler.deref_smi(),
                        MaybeObjectDirectHandle::new(),
                        MaybeObjectDirectHandle::new(),
                    )));
                }
                let accessors = LookupIterator::get_accessors(lookup);
                if is_accessor_pair(accessors.deref_object()) {
                    let accessor_pair = cast::<AccessorPair, Object, _, DirectHandle<AccessorPair>>(accessors);
                    if LookupIterator::try_lookup_cached_property_with_accessor(lookup, accessor_pair) {
                        rt::dcheck!(matches!(LookupIterator::state(lookup), LookupIteratorState::DATA));
                        return Self::compute_handler(this, lookup);
                    }
                    let getter = Handle::<Object>::with_object_object(
                        AccessorPair::getter(accessor_pair.arrow().arrow().arrow()),
                        IC::isolate(this as *const IC),
                    );
                    if !is_callable_js_function(getter.deref_object())
                        && !is_function_template_info(getter.deref_object())
                    {
                        return MaybeObjectHandle::with_object(Handle::from_handle(LoadHandler::load_slow(
                            IC::isolate(this as *const IC),
                        )));
                    }
                    IC::set_accessor(this as *mut IC, getter);
                    if (is_function_template_info(getter.deref_object())
                        && FunctionTemplateInfo::break_at_entry(
                            cast::<FunctionTemplateInfo, Object, _, Tagged<FunctionTemplateInfo>>(
                                getter.deref_object(),
                            )
                            .arrow(),
                            IC::isolate(this as *const IC),
                        ))
                        || (is_js_function(getter.deref_object())
                            && SharedFunctionInfo::break_at_entry(
                                JSFunction::shared(
                                    cast::<JSFunction, Object, _, Tagged<JSFunction>>(getter.deref_object()).arrow(),
                                )
                                .arrow(),
                                IC::isolate(this as *const IC),
                            ))
                    {
                        return MaybeObjectHandle::with_object(Handle::from_handle(LoadHandler::load_slow(
                            IC::isolate(this as *const IC),
                        )));
                    }
                    let mut smi_handler = Handle::<Smi>::new();
                    rt::local!(
                        CallOptimization,
                        call_optimization =
                            CallOptimization::construct::<Isolate>(IC::isolate(this as *const IC), getter)
                    );
                    if CallOptimization::is_simple_api_call(call_optimization) {
                        let mut holder_lookup = HolderLookup::HolderNotFound;
                        let api_holder =
                            DirectHandle::from_handle(CallOptimization::lookup_holder_of_expected_type::<Isolate>(
                                call_optimization,
                                IC::isolate(this as *const IC),
                                map,
                                &raw mut holder_lookup,
                            ));
                        if !CallOptimization::is_compatible_receiver_map(
                            call_optimization,
                            api_holder,
                            holder,
                            holder_lookup,
                        ) || !JSReceiver::has_fast_properties(holder.arrow().arrow() as *const JSReceiver)
                        {
                            return MaybeObjectHandle::with_object(Handle::from_handle(LoadHandler::load_slow(
                                IC::isolate(this as *const IC),
                            )));
                        }
                        smi_handler = LoadHandler::load_api_getter(IC::isolate(this as *const IC));
                        let accessor_context = get_accessor_context(
                            call_optimization,
                            HeapObject::map(holder.arrow().arrow() as *const HeapObject),
                            IC::isolate(this as *const IC),
                        );
                        return MaybeObjectHandle::with_object(Handle::from_handle(LoadHandler::load_from_prototype(
                            IC::isolate(this as *const IC),
                            map,
                            DirectHandle::from_handle_js_object(holder),
                            smi_handler.deref_smi(),
                            MaybeObjectDirectHandle::weak(DirectHandle::from_direct_handle_function_template_info(
                                CallOptimization::api_call_info(call_optimization),
                            )),
                            MaybeObjectDirectHandle::weak(DirectHandle::from_direct_handle_native_context(
                                accessor_context,
                            )),
                        )));
                    }
                    if JSReceiver::has_fast_properties(holder.arrow().arrow() as *const JSReceiver) {
                        rt::dcheck!(is_callable_js_function(getter.deref_object()));
                        if holder_is_lookup_start_object {
                            return MaybeObjectHandle::weak(Handle::from_handle(indirect_handle_with_isolate(
                                accessor_pair,
                                IC::isolate(this as *const IC),
                            )));
                        }
                        return MaybeObjectHandle::with_object(Handle::from_handle(LoadHandler::load_from_prototype(
                            IC::isolate(this as *const IC),
                            map,
                            DirectHandle::from_handle_js_object(holder),
                            LoadHandler::load_accessor_from_prototype(IC::isolate(this as *const IC)).deref_smi(),
                            MaybeObjectDirectHandle::weak(DirectHandle::from_handle(getter)),
                            MaybeObjectDirectHandle::new(),
                        )));
                    }
                    if is_js_global_object_heap_object(holder.deref().base) {
                        smi_handler = LoadHandler::load_global(IC::isolate(this as *const IC));
                        return MaybeObjectHandle::with_object(Handle::from_handle(LoadHandler::load_from_prototype(
                            IC::isolate(this as *const IC),
                            map,
                            DirectHandle::from_handle_js_object(holder),
                            smi_handler.deref_smi(),
                            MaybeObjectDirectHandle::weak(DirectHandle::<Object>::from_direct_handle_property_cell(
                                LookupIterator::get_property_cell(lookup),
                            )),
                            MaybeObjectDirectHandle::new(),
                        )));
                    }
                    smi_handler = LoadHandler::load_normal(
                        IC::isolate(this as *const IC),
                        LookupIterator::dictionary_entry(lookup),
                        matches!(LookupIterator::state(lookup), LookupIteratorState::DATA),
                    );
                    if holder_is_lookup_start_object {
                        return MaybeObjectHandle::with_object(Handle::from_handle(smi_handler));
                    }
                    return MaybeObjectHandle::with_object(Handle::from_handle(LoadHandler::load_from_prototype(
                        IC::isolate(this as *const IC),
                        map,
                        DirectHandle::from_handle_js_object(holder),
                        smi_handler.deref_smi(),
                        MaybeObjectDirectHandle::new(),
                        MaybeObjectDirectHandle::new(),
                    )));
                }
                let info = cast::<AccessorInfo, Object, _, DirectHandle<AccessorInfo>>(accessors);
                if AccessorInfo::replace_on_access(info.arrow().arrow().arrow()) {
                    IC::set_slow_stub_reason(
                        this as *mut IC,
                        c"getter needs to be reconfigured to data property".as_ptr(),
                    );
                    return MaybeObjectHandle::with_object(Handle::from_handle(LoadHandler::load_slow(IC::isolate(
                        this as *const IC,
                    ))));
                }
                if !AccessorInfo::has_getter(info.arrow().arrow().arrow(), IC::isolate(this as *const IC))
                    || !JSReceiver::has_fast_properties(holder.arrow().arrow() as *const JSReceiver)
                    || (AccessorInfo::is_sloppy(info.arrow().arrow().arrow())
                        && !is_js_receiver(receiver.deref_object()))
                {
                    return MaybeObjectHandle::with_object(Handle::from_handle(LoadHandler::load_slow(IC::isolate(
                        this as *const IC,
                    ))));
                }
                let mut smi_handler = LoadHandler::load_native_data_property(
                    IC::isolate(this as *const IC),
                    LookupIterator::get_accessor_index(lookup),
                );
                if holder_is_lookup_start_object {
                    return MaybeObjectHandle::with_object(Handle::from_handle(smi_handler));
                }
                MaybeObjectHandle::with_object(Handle::from_handle(LoadHandler::load_from_prototype(
                    IC::isolate(this as *const IC),
                    map,
                    DirectHandle::from_handle_js_object(holder),
                    smi_handler.deref_smi(),
                    MaybeObjectDirectHandle::new(),
                    MaybeObjectDirectHandle::new(),
                )))
            }
            LookupIteratorState::DATA => {
                let holder = LookupIterator::get_holder::<JSReceiver>(lookup);
                rt::dcheck!(matches!(LookupIterator::property_details(lookup).kind(), PropertyKind::Data));
                let mut smi_handler = Handle::<Smi>::new();
                if LookupIterator::is_element_with_object(lookup, holder.deref()) {
                    return MaybeObjectHandle::with_object(Handle::from_handle(LoadHandler::load_slow(IC::isolate(
                        this as *const IC,
                    ))));
                }
                if LookupIterator::is_dictionary_holder(lookup) {
                    if is_js_global_object_heap_object(holder.deref().base) {
                        smi_handler = LoadHandler::load_global(IC::isolate(this as *const IC));
                        return MaybeObjectHandle::with_object(Handle::from_handle(LoadHandler::load_from_prototype(
                            IC::isolate(this as *const IC),
                            map,
                            holder,
                            smi_handler.deref_smi(),
                            MaybeObjectDirectHandle::weak(DirectHandle::<Object>::from_direct_handle_property_cell(
                                LookupIterator::get_property_cell(lookup),
                            )),
                            MaybeObjectDirectHandle::new(),
                        )));
                    }
                    smi_handler = LoadHandler::load_normal(
                        IC::isolate(this as *const IC),
                        LookupIterator::dictionary_entry(lookup),
                        matches!(LookupIterator::state(lookup), LookupIteratorState::DATA),
                    );
                    if holder_is_lookup_start_object {
                        return MaybeObjectHandle::with_object(Handle::from_handle(smi_handler));
                    }
                } else {
                    rt::dcheck!(matches!(LookupIterator::property_details(lookup).location(), PropertyLocation::Field));
                    // DCHECK(is_js_object(*holder));
                    let field = LookupIterator::get_field_index(lookup);
                    let descriptor = LookupIterator::get_field_descriptor_index(lookup);
                    smi_handler = LoadHandler::load_field(IC::isolate(this as *const IC), field, descriptor);
                    if holder_is_lookup_start_object {
                        return MaybeObjectHandle::with_object(Handle::from_handle(smi_handler));
                    }
                }
                if matches!(LookupIterator::constness(lookup), PropertyConstness::Const)
                    && !holder_is_lookup_start_object
                {
                    rt::dcheck!(!!false || !LookupIterator::is_dictionary_holder(lookup));
                    let mut value =
                        DirectHandle::from_handle(LookupIterator::get_data_value(lookup, AllowAllocation::new(true)));
                    if is_thin_string(value.deref_object()) {
                        value = DirectHandle::<Object>::from_direct_handle_internalized_string(direct_handle_tagged::<
                            InternalizedString,
                            Tagged<InternalizedString>,
                        >(
                            ThinString::actual(
                                cast::<ThinString, Object, _, Tagged<ThinString>>(value.deref_object()).arrow(),
                            ),
                            IC::isolate(this as *const IC),
                        ));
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
                                MaybeObjectHandle::with_object_tagged(
                                    value.deref_object(),
                                    IC::isolate(this as *const IC),
                                )
                            } else {
                                MaybeObjectHandle::weak_tagged(value.deref_object(), IC::isolate(this as *const IC))
                            });
                        smi_handler = LoadHandler::load_constant_from_prototype(IC::isolate(this as *const IC));
                        return MaybeObjectHandle::with_object(Handle::from_handle(LoadHandler::load_from_prototype(
                            IC::isolate(this as *const IC),
                            map,
                            holder,
                            smi_handler.deref_smi(),
                            weak_value,
                            MaybeObjectDirectHandle::new(),
                        )));
                    }
                }
                MaybeObjectHandle::with_object(Handle::from_handle(LoadHandler::load_from_prototype(
                    IC::isolate(this as *const IC),
                    map,
                    holder,
                    smi_handler.deref_smi(),
                    MaybeObjectDirectHandle::new(),
                    MaybeObjectDirectHandle::new(),
                )))
            }
            LookupIteratorState::TYPED_ARRAY_INDEX_NOT_FOUND => MaybeObjectHandle::with_object(Handle::from_handle(
                LoadHandler::load_non_existent(IC::isolate(this as *const IC)),
            )),
            LookupIteratorState::JSPROXY => {
                // Private names on JSProxy is currently not supported.
                if Name::is_any_private(LookupIterator::name(lookup).arrow().arrow().arrow()) {
                    return MaybeObjectHandle::with_object(Handle::from_handle(LoadHandler::load_slow(IC::isolate(
                        this as *const IC,
                    ))));
                }
                let slow_proxy_handler = MaybeObjectHandle::with_object(Handle::from_handle(LoadHandler::load_proxy(
                    IC::isolate(this as *const IC),
                )));
                if holder_is_lookup_start_object {
                    if !V8_FLAGS.fast_proxy_ic.to_value()
                        || IC::is_any_has(this as *const IC)
                        || LookupIterator::is_element(lookup)
                    {
                        return slow_proxy_handler;
                    }
                    // Try to install a fast proxy IC
                    let proxy = LookupIterator::get_holder::<JSProxy>(lookup);
                    let proxy_handler = DirectHandle::<Object>::with_object_object(
                        TaggedObject::from_tagged_impl(JSProxy::handler(proxy.arrow().arrow().arrow()).base.base),
                        IC::isolate(this as *const IC),
                    );
                    let proxy_target = DirectHandle::<Object>::with_object_object(
                        TaggedObject::from_tagged_impl(JSProxy::target(proxy.arrow().arrow().arrow()).base.base),
                        IC::isolate(this as *const IC),
                    );
                    if is_js_receiver(proxy_handler.deref_object()) && is_js_receiver(proxy_target.deref_object()) {
                        let js_proxy_handler = cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(proxy_handler);
                        let handler_map = DirectHandle::with_object(
                            HeapObject::map(js_proxy_handler.arrow().arrow().arrow() as *const HeapObject),
                            IC::isolate(this as *const IC),
                        );
                        let target = cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(proxy_target);
                        let target_map = DirectHandle::with_object(
                            HeapObject::map(target.arrow().arrow().arrow() as *const HeapObject),
                            IC::isolate(this as *const IC),
                        );
                        // We require the target object to be extensible (to avoid proxy
                        // consistency checks) and neither handler nor target to have special
                        // properties (such as interceptors or access checks).
                        if !Map::is_extensible(target_map.arrow().arrow().arrow())
                            || Map::is_dictionary_map(target_map.arrow().arrow().arrow())
                            || Map::is_dictionary_map(handler_map.arrow().arrow().arrow())
                            || is_special_receiver_map(target_map.deref())
                            || is_special_receiver_map(handler_map.deref())
                        {
                            return slow_proxy_handler;
                        }
                        let name = LookupIterator::get_name(lookup);
                        // Non configurable property on the target object requires more checks
                        // (e.g., the proxy must return a value compatible with the target
                        // object value). The fast case only supports cases where the check is
                        // not needed.
                        let mut has_non_configurable = false;
                        let descriptors = DirectHandle::with_object(
                            Map::instance_descriptors(target_map.arrow().arrow().arrow()),
                            IC::isolate(this as *const IC),
                        );
                        let descriptor = DescriptorArray::search_map(
                            descriptors.arrow().arrow().arrow(),
                            name.deref(),
                            target_map.deref(),
                            false,
                        );
                        if descriptor.is_found() {
                            let details = DescriptorArray::get_details(
                                Map::instance_descriptors(target_map.arrow().arrow().arrow()).arrow(),
                                descriptor,
                            );
                            if !details.is_configurable() {
                                has_non_configurable = true;
                            }
                        }
                        if has_non_configurable {
                            return slow_proxy_handler;
                        }
                        // Finally, check if the get trap can be loaded as a fast property and
                        // if it is a JSFunction.
                        let get_string = DirectHandle::<String>::from_handle_internalized_string(
                            FactoryBase::<Factory>::get_string(
                                Isolate::factory(IC::isolate(this as *const IC)) as *mut FactoryBase<Factory>
                            ),
                        );
                        rt::local!(
                            it = LookupIterator::construct_with_lookup_start_object(
                                IC::isolate(this as *const IC),
                                DirectHandle::<JSAny>::from_direct_handle_js_receiver(js_proxy_handler),
                                DirectHandle::<Name>::from_direct_handle(get_string),
                                DirectHandle::<JSAny>::from_direct_handle_js_receiver(js_proxy_handler),
                                LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
                            )
                        );
                        if matches!(LookupIterator::state(it), LookupIteratorState::DATA)
                            && LookupIterator::holder_is_receiver(it)
                            && JSReceiver::has_fast_properties(js_proxy_handler.arrow().arrow().arrow())
                            && matches!(LookupIterator::property_details(it).location(), PropertyLocation::Field)
                        {
                            let trap_method = DirectHandle::from_handle(LookupIterator::get_data_value(
                                it,
                                AllowAllocation::new(true),
                            ));
                            let get_smi_handler = DirectHandle::from_handle(LoadHandler::load_field(
                                IC::isolate(this as *const IC),
                                LookupIterator::get_field_index(it),
                                LookupIterator::get_field_descriptor_index(it),
                            ));
                            let mut trap = DirectHandle::<JSFunction>::new();
                            if try_cast_direct_handle::<_, _, TaggedObject, _, _, _, _>(trap_method, &raw mut trap) {
                                if !SharedFunctionInfo::is_class_constructor(
                                    JSFunction::shared(trap.arrow().arrow().arrow()).arrow(),
                                ) {
                                    return MaybeObjectHandle::with_object(Handle::from_handle(
                                        LoadHandler::load_proxy_fast(
                                            IC::isolate(this as *const IC),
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
                let holder_proxy = LookupIterator::get_holder::<JSProxy>(lookup);
                MaybeObjectHandle::with_object(Handle::from_handle(LoadHandler::load_from_prototype(
                    IC::isolate(this as *const IC),
                    map,
                    DirectHandle::from_direct_handle_js_proxy(holder_proxy),
                    LoadHandler::load_proxy(IC::isolate(this as *const IC)).deref_smi(),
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
    pub unsafe fn get_keyed_access_load_mode_for(
        this: *const Self,
        receiver_map: DirectHandle<Map>,
    ) -> KeyedAccessLoadMode {
        let handler = FeedbackNexus::find_handler_for_map(IC::nexus(this as *const IC), receiver_map);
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
    pub unsafe fn update_load_element(
        this: *mut Self,
        receiver: DirectHandle<HeapObject>,
        new_load_mode: KeyedAccessLoadMode,
    ) {
        if !IC::can_update_element_ic(this as *const IC) {
            return;
        }
        let receiver_map = Handle::with_object(
            HeapObject::map(receiver.arrow().arrow_heap_object().arrow()),
            IC::isolate(this as *const IC),
        );
        // DCHECK(receiver_map->instance_type() != JS_PRIMITIVE_WRAPPER_TYPE);  // Checked by caller.
        rt::object!(target_maps_and_handlers = MapsAndHandlers::construct(IC::isolate(this as *const IC)));
        FeedbackNexus::extract_maps_and_handlers(
            IC::nexus_mut(this as *mut IC),
            target_maps_and_handlers,
            &mut rt::scoped(function_3::<*mut Handle<Map>, MaybeHandle<Map>>::new()).0,
        );
        if MapsAndHandlers::empty(target_maps_and_handlers) {
            let handler = DirectHandle::from_handle(Self::load_element_handler(
                this,
                DirectHandle::from_handle(receiver_map),
                new_load_mode,
                MaybeDirectHandle::new(),
            ));
            IC::configure_vector_state_name_map(
                this as *mut IC,
                DirectHandle::new(),
                DirectHandle::from_handle(receiver_map),
                handler,
            );
            return;
        }
        let range = MapsAndHandlers::maps(target_maps_and_handlers);
        for map in rt::values(range.begin(), range.end()) {
            if map.is_null() {
                continue;
            }
            if Map::instance_type(map.arrow().arrow().arrow()) == instance_types::JS_PRIMITIVE_WRAPPER_TYPE {
                IC::set_slow_stub_reason(this as *mut IC, c"JSPrimitiveWrapper".as_ptr());
                return;
            }
            if Map::instance_type(map.arrow().arrow().arrow()) == instance_types::JS_PROXY_TYPE {
                IC::set_slow_stub_reason(this as *mut IC, c"JSProxy".as_ptr());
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
        if matches!(IC::state(this as *const IC), InlineCacheState::MONOMORPHIC) {
            if (is_js_object_heap_object(receiver.deref_heap_object())
                && is_more_general_elements_kind_transition(
                    Map::elements_kind(
                        MapsAndHandlers::index(target_maps_and_handlers, 0).first.arrow().arrow().arrow(),
                    ),
                    JSObject::get_elements_kind(
                        cast::<JSObject, HeapObject, _, DirectHandle<JSObject>>(receiver).arrow().arrow().arrow(),
                    ),
                ))
                || is_wasm_object_heap_object(receiver.deref_heap_object())
            {
                let handler = DirectHandle::from_handle(Self::load_element_handler(
                    this,
                    DirectHandle::from_handle(receiver_map),
                    new_load_mode,
                    MaybeDirectHandle::new(),
                ));
                IC::configure_vector_state_name_map(
                    this as *mut IC,
                    DirectHandle::new(),
                    DirectHandle::from_handle(receiver_map),
                    handler,
                );
                return;
            }
        }
        rt::dcheck!(!matches!(IC::state(this as *const IC), InlineCacheState::GENERIC));
        // Determine the list of receiver maps that this call site has seen,
        // adding the map that was just encountered.
        let mut old_load_mode = KeyedAccessLoadMode::InBounds;
        if !add_one_receiver_map_if_missing(target_maps_and_handlers, receiver_map) {
            old_load_mode = Self::get_keyed_access_load_mode_for(this, DirectHandle::from_handle(receiver_map));
            if !allowed_handler_change(old_load_mode, new_load_mode) {
                IC::set_slow_stub_reason(this as *mut IC, c"same map added twice".as_ptr());
                return;
            }
        }
        // If the maximum number of receiver maps has been exceeded, use the generic
        // version of the IC.
        if MapsAndHandlers::size(target_maps_and_handlers) as i32 > V8_FLAGS.max_valid_polymorphic_map_count.to_value()
        {
            IC::set_slow_stub_reason(this as *mut IC, c"max polymorph exceeded".as_ptr());
            return;
        }
        rt::object!(new_maps_and_handlers = MapsAndHandlers::construct(IC::isolate(this as *const IC)));
        MapsAndHandlers::reserve(new_maps_and_handlers, MapsAndHandlers::size(target_maps_and_handlers));
        let load_mode = generalize_keyed_access_load_mode(old_load_mode, new_load_mode);
        // Update the polymorphic handlers with load_mode.
        Self::load_element_polymorphic_handlers(this, target_maps_and_handlers, new_maps_and_handlers, load_mode);
        if MapsAndHandlers::empty(new_maps_and_handlers) {
            let handler = DirectHandle::from_handle(Self::load_element_handler(
                this,
                DirectHandle::from_handle(receiver_map),
                new_load_mode,
                MaybeDirectHandle::new(),
            ));
            IC::configure_vector_state_name_map(
                this as *mut IC,
                DirectHandle::new(),
                DirectHandle::from_handle(receiver_map),
                handler,
            );
        } else if MapsAndHandlers::size(new_maps_and_handlers) == 1 {
            IC::configure_vector_state_name_map_maybe_object_direct_handle(
                this as *mut IC,
                DirectHandle::new(),
                MapsAndHandlers::index(new_maps_and_handlers, 0).first,
                &MapsAndHandlers::index(new_maps_and_handlers, 0).second,
            );
        } else {
            IC::configure_vector_state_name(this as *mut IC, DirectHandle::new(), new_maps_and_handlers);
        }
    }
}

pub unsafe fn allow_convert_hole_element_to_undefined(isolate: *mut Isolate, receiver_map: DirectHandle<Map>) -> bool {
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
            let receiver_prototype = Map::prototype(receiver_map.arrow().arrow().arrow()).base;
            if Map::is_map_in_array_prototype_chain(HeapObject::map(receiver_prototype.arrow()).arrow(), isolate) {
                return true;
            }
        }
    }
    false
}

pub unsafe fn is_out_of_bounds_access(receiver: DirectHandle<Object>, index: usize) -> bool {
    let length: usize = if is_js_array(receiver.deref_object()) {
        rt::f64_to_usize(Object::number_value(JSArray::length(
            cast::<JSArray, Object, _, Tagged<JSArray>>(receiver.deref_object()).arrow(),
        )))
    } else if is_js_typed_array(receiver.deref_object()) {
        JSTypedArray::get_length(cast::<JSTypedArray, Object, _, Tagged<JSTypedArray>>(receiver.deref_object()).arrow())
    } else if is_js_object(receiver.deref_object()) {
        *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            JSObject::elements(cast::<JSObject, Object, _, Tagged<JSObject>>(receiver.deref_object()).arrow()).arrow(),
        )) as usize
    } else if is_string(receiver.deref_object()) {
        String::length(cast::<String, Object, _, Tagged<String>>(receiver.deref_object()).arrow()) as usize
    } else {
        return false;
    };
    index >= length
}

pub unsafe fn get_new_keyed_load_mode(
    isolate: *mut Isolate,
    receiver: DirectHandle<HeapObject>,
    index: usize,
    is_found: bool,
    result: MaybeDirectHandle<Object>,
) -> KeyedAccessLoadMode {
    let receiver_map = DirectHandle::with_object(
        HeapObject::map(
            cast::<HeapObject, HeapObject, _, DirectHandle<HeapObject>>(receiver).arrow().arrow_heap_object().arrow(),
        ),
        isolate,
    );
    if !allow_convert_hole_element_to_undefined(isolate, receiver_map) {
        return KeyedAccessLoadMode::InBounds;
    }
    // Always handle holes when the elements kind is HOLEY_ELEMENTS, since the
    // optimizer compilers can not benefit from this information to narrow the
    // type. That is, the load type will always just be a generic tagged value.
    // This avoid an IC miss if we see a hole.
    let elements_kind = Map::elements_kind(receiver_map.arrow().arrow().arrow());
    let mut always_handle_holes = matches!(elements_kind, ElementsKind::HOLEY_ELEMENTS);
    // In bound access and did not read a hole.
    if is_found {
        // We can encode undefined in HOLEY_DOUBLE_ELEMENTS, so we always have to
        // check for those even if we found a value.
        if matches!(elements_kind, ElementsKind::HOLEY_DOUBLE_ELEMENTS) {
            let mut result_handle = DirectHandle::<Object>::new();
            if result.to_handle(&raw mut result_handle) {
                if is_direct_handle::<Undefined, _, TaggedObject, _, _, _, _>(result_handle) {
                    always_handle_holes = true;
                }
            }
        }
        return if always_handle_holes { KeyedAccessLoadMode::HandleHoles } else { KeyedAccessLoadMode::InBounds };
    }
    // OOB access.
    let is_oob_access =
        is_out_of_bounds_access(DirectHandle::<Object>::from_direct_handle_heap_object(receiver), index);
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
    isolate: *mut Isolate,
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
    let allow_reading_hole_element = is_holey_elements_kind(Map::elements_kind(map.arrow().arrow().arrow()));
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
        this: *mut Self,
        receiver_map: DirectHandle<Map>,
        new_load_mode: KeyedAccessLoadMode,
        maybe_transition_target: MaybeDirectHandle<Map>,
    ) -> Handle<Object> {
        let instance_type = Map::instance_type(receiver_map.arrow().arrow().arrow());
        if instance_type < instance_types::FIRST_NONSTRING_TYPE {
            if IC::is_any_has(this as *const IC) {
                return Handle::from_handle(LoadHandler::load_slow(IC::isolate(this as *const IC)));
            }
            return Handle::from_handle(LoadHandler::load_indexed_string(
                IC::isolate(this as *const IC),
                new_load_mode,
            ));
        }
        if instance_type < instance_types::FIRST_JS_RECEIVER_TYPE {
            return Handle::from_handle(LoadHandler::load_slow(IC::isolate(this as *const IC)));
        }
        if instance_type == instance_types::JS_PROXY_TYPE {
            return Handle::from_handle(LoadHandler::load_proxy(IC::isolate(this as *const IC)));
        }
        if Map::is_access_check_needed(receiver_map.arrow().arrow().arrow()) {
            return Handle::from_handle(LoadHandler::load_slow(IC::isolate(this as *const IC)));
        }
        // Has a getter interceptor, or is any has and has a query interceptor.
        if Map::has_indexed_interceptor(receiver_map.arrow().arrow().arrow())
            && (InterceptorInfo::has_getter(Map::get_indexed_interceptor(receiver_map.arrow().arrow().arrow()).arrow())
                || (IC::is_any_has(this as *const IC)
                    && InterceptorInfo::has_query(
                        Map::get_indexed_interceptor(receiver_map.arrow().arrow().arrow()).arrow(),
                    )))
            && !InterceptorInfo::non_masking(Map::get_indexed_interceptor(receiver_map.arrow().arrow().arrow()).arrow())
        {
            // DCHECK(!receiver_map->is_access_check_needed());
            return Handle::from_handle::<Code>(if IC::is_any_has(this as *const IC) {
                Builtins::code_handle(
                    Isolate::builtins(IC::isolate(this as *const IC)),
                    builtin::HasIndexedInterceptorIC,
                )
            } else {
                Builtins::code_handle(
                    Isolate::builtins(IC::isolate(this as *const IC)),
                    builtin::LoadIndexedInterceptorIC,
                )
            });
        }
        if is_wasm_object(instance_type) {
            return Handle::from_handle(LoadHandler::load_slow(IC::isolate(this as *const IC)));
        }
        let elements_kind = Map::elements_kind(receiver_map.arrow().arrow().arrow());
        if is_sloppy_arguments_elements_kind(elements_kind) {
            return Handle::from_handle::<Code>(if IC::is_any_has(this as *const IC) {
                Builtins::code_handle(
                    Isolate::builtins(IC::isolate(this as *const IC)),
                    builtin::KeyedHasIC_SloppyArguments,
                )
            } else {
                Builtins::code_handle(
                    Isolate::builtins(IC::isolate(this as *const IC)),
                    builtin::KeyedLoadIC_SloppyArguments,
                )
            });
        }
        let is_js_array = instance_type == instance_types::JS_ARRAY_TYPE;
        if matches!(elements_kind, ElementsKind::DICTIONARY_ELEMENTS) {
            return Handle::from_handle(LoadHandler::load_element(
                IC::isolate(this as *const IC),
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
                    && allow_convert_hole_element_to_undefined(IC::isolate(this as *const IC), receiver_map))
        );
        let mut transition_target = DirectHandle::<Map>::new();
        if is_js_array && maybe_transition_target.to_handle(&raw mut transition_target) {
            rt::dcheck!(is_fast_elements_kind(elements_kind));
            return Handle::from_handle(LoadHandler::transition_and_load_element(
                IC::isolate(this as *const IC),
                Map::elements_kind(transition_target.arrow().arrow().arrow()),
                new_load_mode,
            ));
        }
        Handle::from_handle(LoadHandler::load_element(
            IC::isolate(this as *const IC),
            elements_kind,
            is_js_array,
            new_load_mode,
        ))
    }

    pub unsafe fn load_element_polymorphic_handlers(
        this: *mut Self,
        old_maps_and_handlers: *mut MapsAndHandlers,
        new_maps_and_handlers: *mut MapsAndHandlers,
        new_load_mode: KeyedAccessLoadMode,
    ) {
        let mut begin = MapsAndHandlers::begin(old_maps_and_handlers);
        let end = MapsAndHandlers::end(old_maps_and_handlers);
        while MapsAndHandlersIterator::ne(&raw mut begin, end) {
            'next: {
                let pair { first: old_map, second: maybe_old_handler } = begin.deref();
                // Filter out deprecated maps to ensure their instances get migrated.
                if Map::is_deprecated(old_map.arrow().arrow().arrow()) {
                    break 'next;
                }
                let mut old_load_mode = KeyedAccessLoadMode::InBounds;
                if !maybe_old_handler.is_null() {
                    old_load_mode = LoadHandler::get_keyed_access_load_mode(maybe_old_handler.deref());
                }
                let tmap = Map::find_elements_kind_transitioned_map(
                    old_map.arrow().arrow().arrow(),
                    IC::isolate(this as *const IC),
                    <span<DirectHandle<Map>>>::from_value(MapsAndHandlers::maps(old_maps_and_handlers)),
                    ConcurrencyMode::Synchronous,
                );
                // Do not transition on load for simple map-change transitions (such as
                // PACKED_ELEMENTS -> HOLEY_ELEMENTS or SMI -> OBJECT), as they share the
                // same backing store representation and optimized code
                // (consolidate_element_load) consolidates them without transitioning.
                if !tmap.base.is_null()
                    && !is_simple_map_change_transition(
                        Map::elements_kind(old_map.arrow().arrow().arrow()),
                        Map::elements_kind(tmap.arrow()),
                    )
                {
                    // Mark all stable receiver maps that have elements kind transition map
                    // among receiver_maps as unstable because the ICs and the optimizing
                    // compilers may perform an elements kind transition for this kind of
                    // receivers.
                    if Map::is_stable(old_map.arrow().arrow().arrow()) {
                        Map::notify_leaf_map_layout_change(
                            old_map.arrow().arrow().arrow(),
                            IC::isolate(this as *const IC),
                        );
                    }
                    MapsAndHandlers::emplace_back(
                        new_maps_and_handlers,
                        old_map,
                        MaybeObjectDirectHandle::from_maybe_object_handle(MaybeObjectHandle::with_object(
                            Self::load_element_handler(
                                this,
                                old_map,
                                get_updated_load_mode_for_map(
                                    IC::isolate(this as *const IC),
                                    old_map,
                                    old_load_mode,
                                    new_load_mode,
                                ),
                                MaybeDirectHandle::from_handle(handle::<Map, Tagged<Map>>(
                                    tmap,
                                    IC::isolate(this as *const IC),
                                )),
                            ),
                        )),
                    );
                } else {
                    MapsAndHandlers::emplace_back(
                        new_maps_and_handlers,
                        old_map,
                        MaybeObjectDirectHandle::from_maybe_object_handle(MaybeObjectHandle::with_object(
                            Self::load_element_handler(
                                this,
                                old_map,
                                get_updated_load_mode_for_map(
                                    IC::isolate(this as *const IC),
                                    old_map,
                                    old_load_mode,
                                    new_load_mode,
                                ),
                                MaybeDirectHandle::new(),
                            ),
                        )),
                    );
                }
            }
            MapsAndHandlersIterator::inc(&raw mut begin);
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
    isolate: *mut Isolate,
    index_out: *mut isize,
    name_out: *mut Handle<Name>,
) -> KeyType {
    let roots = ReadOnlyRoots::from_isolate(isolate);
    if key.deref_object().base.eq(roots.undefined_value().base.base.base) {
        *name_out = Handle::from_handle(FactoryBase::<Factory>::undefined_string(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        ));
        return KeyType::Name;
    }
    if key.deref_object().base.eq(roots.null_value().base.base.base) {
        *name_out = Handle::from_handle(FactoryBase::null_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        ));
        return KeyType::Name;
    }
    if key.deref_object().base.eq(roots.true_value().base.base.base) {
        *name_out = Handle::from_handle(FactoryBase::true_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        ));
        return KeyType::Name;
    }
    if key.deref_object().base.eq(roots.false_value().base.base.base) {
        *name_out = Handle::from_handle(FactoryBase::false_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        ));
        return KeyType::Name;
    }
    if is_smi_object(key.deref_object()) {
        *index_out = Smi::to_int(key.deref_object()) as isize;
        return KeyType::IntPtr;
    }
    if is_heap_number(key.deref_object()) {
        let num = HeapNumber::value(cast::<HeapNumber, Object, _, Tagged<HeapNumber>>(key.deref_object()).arrow());
        if !(num >= -MAX_SAFE_INTEGER) {
            return KeyType::Bailout;
        }
        if num > MAX_SAFE_INTEGER {
            return KeyType::Bailout;
        }
        *index_out = rt::f64_to_isize(num);
        if *index_out as f64 != num {
            return KeyType::Bailout;
        }
        return KeyType::IntPtr;
    }
    if is_string(key.deref_object()) {
        key = Handle::<Object>::from_handle(Factory::internalize_string_string(
            Isolate::factory(isolate),
            cast::<String, Object, _, _>(key),
        ));
        let mut maybe_array_index: u32 = 0;
        if String::as_array_index(
            cast::<String, Object, _, Tagged<String>>(key.deref_object()).arrow(),
            &raw mut maybe_array_index,
        ) {
            if maybe_array_index <= 2147483647 {
                *index_out = maybe_array_index as isize;
                return KeyType::IntPtr;
            }
            // {key} is a string representation of an array index beyond the range
            // that the IC could handle. Don't try to take the named-property path.
            return KeyType::Bailout;
        }
        *name_out = Handle::from_handle(cast::<String, Object, _, Handle<String>>(key));
        return KeyType::Name;
    }
    if is_symbol(key.deref_object()) {
        *name_out = Handle::from_handle(cast::<Symbol, Object, _, Handle<Symbol>>(key));
        return KeyType::Name;
    }
    KeyType::Bailout
}

pub unsafe fn int_ptr_key_to_size(index: isize, receiver: DirectHandle<HeapObject>, out: *mut usize) -> bool {
    if index < 0 {
        if is_js_typed_array_heap_object(receiver.deref_heap_object()) {
            // For JSTypedArray receivers, we can support negative keys, which we
            // just map to a very large value. This is valid because all OOB accesses
            // (negative or positive) are handled the same way, and size_t::max is
            // guaranteed to be an OOB access.
            *out = usize::MAX;
            return true;
        }
        return false;
    }
    if index > JSObject::MAX_ELEMENT_INDEX as isize && !is_js_typed_array_heap_object(receiver.deref_heap_object()) {
        return false;
    }
    *out = index as usize;
    true
}

pub unsafe fn can_cache(receiver: DirectHandle<Object>, state: InlineCacheState) -> bool {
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
        this: *mut Self,
        object: DirectHandle<JSAny>,
        key: DirectHandle<Object>,
        is_found: *mut bool,
    ) -> MaybeDirectHandle<Object> {
        let mut result = DirectHandle::<Object>::new();
        if IC::is_keyed_load_ic(this as *const IC) {
            assign_return_on_exception!(
                &raw mut result,
                Runtime::get_object_property(
                    IC::isolate(this as *const IC),
                    object,
                    key,
                    DirectHandle::new(),
                    is_found
                )
            );
        } else if !Runtime::has_property(
            IC::isolate(this as *const IC),
            DirectHandle::from_direct_handle_js_any(object),
            key,
        )
        .to(&raw mut result)
        {
            rt::dcheck!(Isolate::has_exception(IC::isolate(this as *const IC)));
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        MaybeDirectHandle::from_direct_handle(result)
    }

    pub unsafe fn load_name(
        this: *mut Self,
        object: Handle<JSAny>,
        key: DirectHandle<Object>,
        name: Handle<Name>,
    ) -> MaybeDirectHandle<Object> {
        let mut load_handle = DirectHandle::<Object>::new();
        // DCHECK((isolate)->has_exception());
        assign_return_on_exception!(
            &raw mut load_handle,
            LoadIC::load(this as *mut LoadIC, object, name, true, DirectHandle::new())
        );
        if IC::vector_needs_update(this as *mut IC) {
            IC::configure_vector_state(this as *mut IC, InlineCacheState::MEGAMORPHIC, key);
            IC::trace_ic(this as *mut IC, c"LoadIC".as_ptr(), key);
        }
        // DCHECK(!load_handle.is_null());
        MaybeDirectHandle::from_direct_handle(load_handle)
    }

    pub unsafe fn load(this: *mut Self, object: Handle<JSAny>, key: Handle<Object>) -> MaybeDirectHandle<Object> {
        if migrate_deprecated(IC::isolate(this as *const IC), DirectHandle::from_handle_js_any(object)) {
            return Self::runtime_load(
                this,
                DirectHandle::from_handle(object),
                DirectHandle::from_handle(key),
                ptr::null_mut(),
            );
        }
        let mut maybe_index: isize = 0;
        let mut maybe_name = Handle::<Name>::new();
        let key_type = try_convert_key(key, IC::isolate(this as *const IC), &raw mut maybe_index, &raw mut maybe_name);
        if matches!(key_type, KeyType::Name) {
            return Self::load_name(this, object, DirectHandle::from_handle(key), maybe_name);
        }
        let mut is_found = false;
        let result = Self::runtime_load(
            this,
            DirectHandle::from_handle(object),
            DirectHandle::from_handle(key),
            &raw mut is_found,
        );
        let mut index: usize = 0;
        if matches!(key_type, KeyType::IntPtr)
            && can_cache(DirectHandle::from_handle_js_any(object), IC::state(this as *const IC))
            && int_ptr_key_to_size(
                maybe_index,
                DirectHandle::from_handle(cast::<HeapObject, JSAny, _, Handle<HeapObject>>(object)),
                &raw mut index,
            )
        {
            let receiver = DirectHandle::from_handle(cast::<HeapObject, JSAny, _, Handle<HeapObject>>(object));
            let load_mode = get_new_keyed_load_mode(IC::isolate(this as *const IC), receiver, index, is_found, result);
            Self::update_load_element(this, receiver, load_mode);
            if IC::is_vector_set(this as *mut IC) {
                IC::trace_ic(this as *mut IC, c"LoadIC".as_ptr(), DirectHandle::from_handle(key));
            }
        }
        if IC::vector_needs_update(this as *mut IC) {
            IC::configure_vector_state(this as *mut IC, InlineCacheState::MEGAMORPHIC, DirectHandle::from_handle(key));
            IC::trace_ic(this as *mut IC, c"LoadIC".as_ptr(), DirectHandle::from_handle(key));
        }
        result
    }
}

impl StoreIC {
    pub unsafe fn lookup_for_write(
        this: *mut Self,
        it: *mut LookupIterator,
        value: DirectHandle<Object>,
        store_origin: StoreOrigin,
    ) -> bool {
        // Disable ICs for non-JSObjects for now.
        let object = DirectHandle::<Object>::from_direct_handle_js_any(LookupIterator::get_receiver(it));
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
                match LookupIterator::state(it) {
                    LookupIteratorState::TRANSITION => {
                        unreachable!();
                    }
                    LookupIteratorState::WASM_OBJECT => {
                        // Continue to the prototype, if present.
                    }
                    LookupIteratorState::JSPROXY => return true,
                    LookupIteratorState::MODULE_NAMESPACE => return false,
                    LookupIteratorState::INTERCEPTOR => {
                        let holder = LookupIterator::get_holder::<JSObject>(it);
                        let info = JSObject::get_named_interceptor(holder.arrow().arrow().arrow());
                        if LookupIterator::holder_is_receiver_or_hidden_prototype(it)
                            || InterceptorInfo::has_getter(info.arrow())
                            || InterceptorInfo::has_query(info.arrow())
                        {
                            return true;
                        }
                    }
                    LookupIteratorState::ACCESS_CHECK => {
                        // ICs only support access checks on the lookup start object (when it
                        // is a global proxy), not on objects in the prototype chain.
                        if LookupIterator::get_holder::<JSObject>(it)
                            .is_identical_to_direct_handle(LookupIterator::lookup_start_object(it))
                            && !is_access_check_needed_heap_object(
                                LookupIterator::get_holder::<JSObject>(it).deref().base,
                            )
                        {
                            break 'next;
                        }
                        return false;
                    }
                    LookupIteratorState::ACCESSOR => return !LookupIterator::is_read_only(it),
                    LookupIteratorState::TYPED_ARRAY_INDEX_NOT_FOUND => return false,
                    LookupIteratorState::DATA => {
                        if LookupIterator::is_read_only(it) {
                            return false;
                        }
                        if IC::is_any_define_own(this as *const IC) && LookupIterator::property_attributes(it) != NONE {
                            // IC doesn't support reconfiguration of property attributes,
                            // so just bail out to the slow handler.
                            return false;
                        }
                        let holder = LookupIterator::get_holder::<JSObject>(it);
                        if receiver.is_identical_to_direct_handle(holder) {
                            LookupIterator::prepare_for_data_property(it, value);
                            // The previous receiver map might just have been deprecated,
                            // so reload it.
                            IC::update_lookup_start_object_map(
                                this as *mut IC,
                                DirectHandle::from_direct_handle_js_receiver(receiver),
                            );
                            return true;
                        }
                        // Receiver != holder.
                        if is_js_global_proxy_heap_object(receiver.deref().base) {
                            rt::local!(
                                iter = PrototypeIterator::construct(
                                    IC::isolate(this as *const IC),
                                    receiver,
                                    WhereToStart::StartAtPrototype,
                                    WhereToEnd::END_AT_NULL
                                )
                            );
                            return LookupIterator::get_holder::<Object>(it).is_identical_to_direct_handle(
                                PrototypeIterator::get_current_with_iterator::<JSPrototype>(iter),
                            );
                        }
                        if LookupIterator::holder_is_receiver_or_hidden_prototype(it) {
                            return false;
                        }
                        if LookupIterator::extending_non_extensible(it, receiver) {
                            return false;
                        }
                        let rec = cast::<Union<JSObject, JSProxy>, JSReceiver, _, DirectHandle<Union<JSObject, JSProxy>>>(
                            receiver,
                        );
                        LookupIterator::prepare_transition_to_data_property(it, rec, value, NONE, store_origin);
                        return LookupIterator::is_cacheable_transition(it);
                    }
                    LookupIteratorState::STRING_LOOKUP_START_OBJECT => {
                        unreachable!();
                    }
                    LookupIteratorState::NOT_FOUND => {
                        // If we are in StoreGlobal then check if we should throw on
                        // non-existent properties.
                        // TODO(ishell): make store global ic kind reliable, currently it is
                        // not if the feedback vector is not available.
                        if IC::is_store_global_ic(this as *const IC)
                            && matches!(
                                get_should_throw(LookupIterator::isolate(it), nothing_should_throw()),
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
                        receiver = LookupIterator::get_store_target::<JSReceiver>(it);
                        if LookupIterator::extending_non_extensible(it, receiver) {
                            return false;
                        }
                        let rec = cast::<Union<JSObject, JSProxy>, JSReceiver, _, DirectHandle<Union<JSObject, JSProxy>>>(
                            receiver,
                        );
                        LookupIterator::prepare_transition_to_data_property(it, rec, value, NONE, store_origin);
                        return LookupIterator::is_cacheable_transition(it);
                    }
                }
            }
            LookupIterator::next(it);
        }
    }
}

impl StoreGlobalIC {
    pub unsafe fn store(this: *mut Self, name: Handle<Name>, value: DirectHandle<Object>) -> MaybeDirectHandle<Object> {
        // DCHECK(IsString(*name));
        // Look up in script context table.
        let str_name = DirectHandle::from_handle(cast::<String, Name, _, Handle<String>>(name));
        let global = Isolate::global_object(IC::isolate(this as *const IC));
        let script_contexts = DirectHandle::with_object(
            Context::script_context_table(
                JSGlobalObject::native_context(global.arrow().arrow()).arrow() as *const Context
            ),
            IC::isolate(this as *const IC),
        );
        let mut lookup_result = rt::room!(VariableLookupResult);
        if ScriptContextTable::lookup(script_contexts.arrow().arrow().arrow(), str_name, &raw mut lookup_result) {
            let script_context =
                ScriptContextTable::get(script_contexts.arrow().arrow().arrow(), lookup_result.context_index);
            if is_immutable_lexical_variable_mode(lookup_result.mode) {
                throw_new_error_4!(IC::isolate(this as *const IC), new_type_error(MessageTemplate::ConstAssign));
            }
            if Context::is_element_tdz_hole(script_context.arrow(), lookup_result.slot_index) {
                // Do not install stubs and stay pre-monomorphic for uninitialized
                // accesses.
                let isolate = IC::isolate(this as *const IC);
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_reference_error_with_args_name_handle(
                            Isolate::factory(isolate),
                            MessageTemplate::AccessedUninitializedVariable,
                            name,
                        )
                        .deref()
                        .base
                        .base,
                    ),
                    ptr::null_mut(),
                    false,
                );
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            let use_ic =
                !matches!(IC::state(this as *const IC), InlineCacheState::NO_FEEDBACK) && V8_FLAGS.use_ic.to_value();
            if use_ic {
                if !FeedbackNexus::configure_lexical_var_mode(
                    IC::nexus_mut(this as *mut IC),
                    lookup_result.context_index,
                    lookup_result.slot_index,
                    is_immutable_lexical_variable_mode(lookup_result.mode),
                ) {
                    IC::set_cache(
                        this as *mut IC,
                        DirectHandle::from_handle(name),
                        Handle::from_handle(StoreHandler::store_slow_isolate(
                            IC::isolate(this as *const IC),
                            KeyedAccessStoreMode::InBounds,
                        )),
                    );
                }
                IC::trace_ic(
                    this as *mut IC,
                    c"StoreGlobalIC".as_ptr(),
                    DirectHandle::<Object>::from_handle_name(name),
                );
            } else if matches!(IC::state(this as *const IC), InlineCacheState::NO_FEEDBACK) {
                IC::trace_ic(
                    this as *mut IC,
                    c"StoreGlobalIC".as_ptr(),
                    DirectHandle::<Object>::from_handle_name(name),
                );
            }
            Context::set_context(
                DirectHandle::from_handle(handle::<Context, Tagged<Context>>(
                    script_context,
                    IC::isolate(this as *const IC),
                )),
                lookup_result.slot_index,
                value,
                IC::isolate(this as *const IC),
            );
            return MaybeDirectHandle::from_direct_handle(value);
        }
        StoreIC::store(this as *mut StoreIC, Handle::from_handle(global), name, value, StoreOrigin::Named)
    }
}

pub unsafe fn define_own_data_property(
    it: *mut LookupIterator,
    original_state: LookupIteratorState,
    value: DirectHandle<JSAny>,
    should_throw: Maybe<ShouldThrow>,
    store_origin: StoreOrigin,
) -> Maybe<bool> {
    // It should not be possible to call define_own_data_property in a
    // contextual store (indicated by is_js_global_object()).
    // DCHECK(!is_js_global_object(*it->get_receiver()));
    // Handle special cases that can't be handled by
    // define_own_property_ignore_attributes first.
    match LookupIterator::state(it) {
        LookupIteratorState::JSPROXY => {
            let mut new_desc = PropertyDescriptor::new();
            PropertyDescriptor::set_value(&raw mut new_desc, value);
            PropertyDescriptor::set_writable(&raw mut new_desc, true);
            PropertyDescriptor::set_enumerable(&raw mut new_desc, true);
            PropertyDescriptor::set_configurable(&raw mut new_desc, true);
            rt::dcheck!(matches!(original_state, LookupIteratorState::JSPROXY));
            // TODO(joyee): this will start the lookup again. Ideally we should
            // implement something that reuses the existing LookupIterator.
            return JSProxy::define_own_property(
                LookupIterator::isolate(it),
                LookupIterator::get_holder::<JSProxy>(it),
                DirectHandle::from_direct_handle_name(LookupIterator::get_name(it)),
                &raw mut new_desc,
                should_throw,
            );
        }
        LookupIteratorState::WASM_OBJECT => {
            return_failure!(
                LookupIterator::isolate(it),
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
                // DCHECK(!is_access_check_needed(*it->GetHolder<JSObject>()));
                LookupIteratorState::ACCESS_CHECK | LookupIteratorState::NOT_FOUND => {
                    return Object::add_data_property(
                        it,
                        DirectHandle::from_direct_handle_js_any(value),
                        NONE,
                        nothing_should_throw(),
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
    LookupIterator::restart(it);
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
        this: *mut Self,
        object: Handle<JSAny>,
        name: Handle<Name>,
        value: DirectHandle<Object>,
        store_origin: StoreOrigin,
    ) -> MaybeDirectHandle<Object> {
        // TODO(verwaest): Let set_property do the migration, since storing a property
        // might deprecate the current map again, if value does not fit.
        if migrate_deprecated(IC::isolate(this as *const IC), DirectHandle::from_handle_js_any(object)) {
            // KeyedStoreIC should handle define_keyed_own_ic with deprecated maps directly
            // instead of reusing this method.
            rt::dcheck!(!IC::is_define_keyed_own_ic(this as *const IC));
            // DCHECK(!name->is_any_private_name());
            rt::local!(key = PropertyKey::construct_handle(IC::isolate(this as *const IC), name));
            if IC::is_define_named_own_ic(this as *const IC) {
                maybe_return_null!(JSReceiver::create_data_property_js_any(
                    IC::isolate(this as *const IC),
                    DirectHandle::from_handle(object),
                    *key,
                    value,
                    nothing_should_throw()
                ));
            } else {
                rt::local!(
                    it = LookupIterator::construct_with_key(
                        IC::isolate(this as *const IC),
                        DirectHandle::from_handle(object),
                        *key,
                        LookupIteratorConfiguration::DEFAULT
                    )
                );
                maybe_return_null!(Object::set_property(it, value, StoreOrigin::Named, nothing_should_throw()));
            }
            return MaybeDirectHandle::from_direct_handle(value);
        }
        let mut use_ic =
            !matches!(IC::state(this as *const IC), InlineCacheState::NO_FEEDBACK) && V8_FLAGS.use_ic.to_value();
        // If the object is undefined or null it's illegal to try to set any
        // properties on it; throw a type_error in that case.
        if is_null_or_undefined(object.deref_2().base) {
            if use_ic {
                IC::update_lookup_start_object_map(this as *mut IC, DirectHandle::from_handle_js_any(object));
                IC::set_cache(
                    this as *mut IC,
                    DirectHandle::from_handle(name),
                    Handle::from_handle(StoreHandler::store_slow_isolate(
                        IC::isolate(this as *const IC),
                        KeyedAccessStoreMode::InBounds,
                    )),
                );
                IC::trace_ic(this as *mut IC, c"StoreIC".as_ptr(), DirectHandle::<Object>::from_handle_name(name));
            }
            return IC::type_error(
                this as *mut IC,
                MessageTemplate::NonObjectPropertyStoreWithProperty,
                Handle::from_handle(name),
                Handle::from_handle(object),
            );
        }
        JSObject::make_prototypes_fast(
            DirectHandle::from_handle_js_any(object),
            WhereToStart::StartAtPrototype,
            IC::isolate(this as *const IC),
        );
        rt::local!(key = PropertyKey::construct_handle(IC::isolate(this as *const IC), name));
        rt::local!(
            it = LookupIterator::construct_with_key(
                IC::isolate(this as *const IC),
                DirectHandle::from_handle(object),
                *key,
                if IC::is_any_define_own(this as *const IC) {
                    LookupIteratorConfiguration::OWN
                } else {
                    LookupIteratorConfiguration::DEFAULT
                }
            )
        );
        if Name::is_any_private(name.arrow().arrow()) {
            if Name::is_any_private_name(name.arrow().arrow()) {
                rt::dcheck!(!IC::is_define_named_own_ic(this as *const IC));
                let can_store = JSReceiver::check_private_name_store(it, IC::is_define_keyed_own_ic(this as *const IC));
                maybe_return_null!(can_store);
                if !Maybe::from_just(&raw const can_store) {
                    return MaybeDirectHandle::from_handle(FactoryBase::<Factory>::undefined_value(Isolate::factory(
                        IC::isolate(this as *const IC),
                    )
                        as *mut FactoryBase<Factory>));
                }
                // Restart the lookup iterator updated by check_private_name_store() for
                // update_caches() to handle access checks.
                if use_ic && is_access_check_needed(object.deref_2().base) {
                    LookupIterator::restart(it);
                }
            }
            // IC handling of private fields/symbols stores on JSProxy is not
            // supported.
            if is_js_proxy(object.deref_2().base) {
                use_ic = false;
            }
        }
        // For is_any_define_own(), we can't simply do create_data_property below
        // because we need to check the attributes before update_caches updates
        // the state of the LookupIterator.
        let original_state = LookupIterator::state(it);
        // We'll defer the check for JSProxy and objects with named interceptors,
        // because the defineProperty traps need to be called first if they are
        // present. We can also skip this for private names since they are not
        // bound by configurability or extensibility checks, and errors would've
        // been thrown if the private field already exists in the object.
        if IC::is_any_define_own(this as *const IC)
            && !Name::is_any_private_name(name.arrow().arrow())
            && is_js_object(object.deref_2().base)
            && !JSObject::has_named_interceptor(cast::<JSObject, JSAny, _, Handle<JSObject>>(object).arrow().arrow())
        {
            let can_define = JSObject::check_if_can_define_as_configurable(
                IC::isolate(this as *const IC),
                it,
                value,
                nothing_should_throw(),
            );
            maybe_return_null!(can_define);
            if !Maybe::from_just(&raw const can_define) {
                return MaybeDirectHandle::from_handle(FactoryBase::<Factory>::undefined_value(Isolate::factory(
                    IC::isolate(this as *const IC),
                )
                    as *mut FactoryBase<Factory>));
            }
            // Restart the lookup iterator updated by check_if_can_define_as_configurable()
            // for update_caches() to handle access checks.
            if use_ic && is_access_check_needed(object.deref_2().base) {
                LookupIterator::restart(it);
            }
        }
        if use_ic {
            Self::update_caches(this, it, value, store_origin);
        } else if matches!(IC::state(this as *const IC), InlineCacheState::NO_FEEDBACK) {
            // Tracing IC Stats for No Feedback State.
            if IC::is_store_global_ic(this as *const IC) {
                IC::trace_ic(
                    this as *mut IC,
                    c"StoreGlobalIC".as_ptr(),
                    DirectHandle::<Object>::from_handle_name(name),
                );
            } else {
                IC::trace_ic(this as *mut IC, c"StoreIC".as_ptr(), DirectHandle::<Object>::from_handle_name(name));
            }
        }
        // TODO(v8:12548): refactor DefinedNamedOwnIC and SetNamedIC as subclasses
        // of StoreIC so their logic doesn't get mixed here.
        // https://tc39.es/ecma262/#sec-definefield
        // https://tc39.es/ecma262/#sec-runtime-semantics-propertydefinitionevaluation
        // is_any_define_own() can be true when this method is reused by KeyedStoreIC.
        if IC::is_any_define_own(this as *const IC) {
            if Name::is_any_private_name(name.arrow().arrow()) {
                // We should define private fields without triggering traps or checking
                // extensibility.
                maybe_return_null!(JSReceiver::add_private_field(it, value, nothing_should_throw()));
            } else if define_own_data_property(
                it,
                original_state,
                cast::<JSAny, Object, _, _>(value),
                nothing_should_throw(),
                store_origin,
            )
            .is_empty()
            {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
        } else {
            // TODO(ishell): deduce should throw from IC kind once it's reliable,
            // currently it is not if the feedback vector is not available.
            maybe_return_null!(Object::set_property(it, value, store_origin, nothing_should_throw()));
        }
        MaybeDirectHandle::from_direct_handle(value)
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Stub accessors.
    /// Update the inline cache and the global stub cache based on the
    /// lookup result.
    pub unsafe fn update_caches(
        this: *mut Self,
        lookup: *mut LookupIterator,
        value: DirectHandle<Object>,
        store_origin: StoreOrigin,
    ) {
        let handler: MaybeObjectHandle = if LookupIterator::is_element(lookup)
            && !IC::is_any_define_own(this as *const IC)
            && is_js_object(LookupIterator::get_receiver(lookup).deref_2().base)
            && may_have_typed_array_in_prototype_chain(
                IC::isolate(this as *const IC),
                cast::<JSObject, JSAny, _, _>(LookupIterator::get_receiver(lookup)),
            ) {
            // Make sure we don't handle this in IC if there's any JSTypedArray in
            // the {receiver}'s prototype chain, since that prototype is going to
            // swallow all stores that are out-of-bounds for said prototype, and we
            // just let the runtime deal with the complexity of this.
            IC::set_slow_stub_reason(this as *mut IC, c"typed array in the prototype chain".as_ptr());
            MaybeObjectHandle::with_object(Handle::from_handle(StoreHandler::store_slow_isolate(
                IC::isolate(this as *const IC),
                KeyedAccessStoreMode::InBounds,
            )))
        } else if Self::lookup_for_write(this, lookup, value, store_origin) {
            if IC::is_store_global_ic(this as *const IC) {
                if matches!(LookupIterator::state(lookup), LookupIteratorState::DATA)
                    && LookupIterator::get_receiver(lookup)
                        .is_identical_to_direct_handle(LookupIterator::get_holder::<Object>(lookup))
                {
                    // DCHECK(is_js_global_object(*lookup->get_receiver()));
                    // Now update the cell in the feedback vector.
                    FeedbackNexus::configure_property_cell_mode(
                        IC::nexus_mut(this as *mut IC),
                        LookupIterator::get_property_cell(lookup),
                    );
                    IC::trace_ic(
                        this as *mut IC,
                        c"StoreGlobalIC".as_ptr(),
                        DirectHandle::from_direct_handle_name(LookupIterator::get_name(lookup)),
                    );
                    return;
                }
                // See comment in LoadIC::update_caches: own DATA properties above use
                // PropertyCell on the JSGlobalObject directly, whereas other handlers
                // (e.g. prototype accessors) substitute global_proxy as the receiver,
                // which may have been rebound to a cross-origin context upon detachment.
                if JSGlobalObject::is_detached(
                    cast::<JSGlobalObject, JSAny, _, Tagged<JSGlobalObject>>(
                        LookupIterator::get_receiver(lookup).deref_2(),
                    )
                    .arrow(),
                ) {
                    IC::set_slow_stub_reason(this as *mut IC, c"detached global object".as_ptr());
                    IC::set_cache(
                        this as *mut IC,
                        LookupIterator::get_name(lookup),
                        Handle::from_handle(StoreHandler::store_slow_isolate(
                            IC::isolate(this as *const IC),
                            KeyedAccessStoreMode::InBounds,
                        )),
                    );
                    IC::trace_ic(
                        this as *mut IC,
                        c"StoreGlobalIC".as_ptr(),
                        DirectHandle::from_direct_handle_name(LookupIterator::get_name(lookup)),
                    );
                    return;
                }
            }
            Self::compute_handler(this, lookup)
        } else {
            IC::set_slow_stub_reason(this as *mut IC, c"LookupForWrite said 'false'".as_ptr());
            MaybeObjectHandle::with_object(Handle::from_handle(StoreHandler::store_slow_isolate(
                IC::isolate(this as *const IC),
                KeyedAccessStoreMode::InBounds,
            )))
        };
        // Can't use {lookup->name()} because the LookupIterator might be in
        // "elements" mode for keys that are strings representing integers above
        // JSArray::kMaxIndex.
        IC::set_cache_maybe_object_handle(this as *mut IC, LookupIterator::get_name(lookup), &raw const handler);
        IC::trace_ic(
            this as *mut IC,
            c"StoreIC".as_ptr(),
            DirectHandle::from_direct_handle_name(LookupIterator::get_name(lookup)),
        );
    }

    pub unsafe fn compute_handler(this: *mut Self, lookup: *mut LookupIterator) -> MaybeObjectHandle {
        match LookupIterator::state(lookup) {
            LookupIteratorState::TRANSITION => {
                let store_target = LookupIterator::get_store_target::<JSObject>(lookup);
                if is_js_global_object_heap_object(store_target.deref().base) {
                    if IC::is_define_keyed_own_ic(this as *const IC) {
                        return MaybeObjectHandle::with_object(Handle::from_handle(StoreHandler::store_slow_isolate(
                            IC::isolate(this as *const IC),
                            KeyedAccessStoreMode::InBounds,
                        )));
                    }
                    let smi_handler = StoreHandler::store_global_proxy(IC::isolate(this as *const IC));
                    let handler = StoreHandler::store_through_prototype(
                        IC::isolate(this as *const IC),
                        DirectHandle::from_handle(IC::lookup_start_object_map(this as *mut IC)),
                        DirectHandle::from_direct_handle_js_object(store_target),
                        smi_handler.deref_smi(),
                        MaybeObjectDirectHandle::weak(DirectHandle::<Object>::from_direct_handle_property_cell(
                            LookupIterator::transition_cell(lookup),
                        )),
                        MaybeObjectDirectHandle::new(),
                    );
                    return MaybeObjectHandle::with_object(handler);
                }
                // Dictionary-to-fast transitions are not expected and not supported.
                // DCHECK_IMPLIES(!lookup->transition_map()->is_dictionary_map(),
                //     !lookup_start_object_map()->is_dictionary_map());
                rt::dcheck!(LookupIterator::is_cacheable_transition(lookup));
                if IC::is_any_define_own(this as *const IC) {
                    return StoreHandler::store_own_transition(
                        IC::isolate(this as *const IC),
                        indirect_handle_with_isolate(
                            LookupIterator::transition_map(lookup),
                            IC::isolate(this as *const IC),
                        ),
                    );
                }
                StoreHandler::store_transition(
                    IC::isolate(this as *const IC),
                    indirect_handle_with_isolate(
                        LookupIterator::transition_map(lookup),
                        IC::isolate(this as *const IC),
                    ),
                )
            }
            LookupIteratorState::INTERCEPTOR => {
                let holder = LookupIterator::get_holder::<JSObject>(lookup);
                let info = DirectHandle::with_object(
                    JSObject::get_named_interceptor(holder.arrow().arrow().arrow()),
                    IC::isolate(this as *const IC),
                );
                if LookupIterator::holder_is_receiver_or_hidden_prototype(lookup) {
                    // TODO(ishell): make store global ic kind reliable, currently it is
                    // not if the feedback vector is not available.
                    if IC::is_store_global_ic(this as *const IC)
                        && matches!(
                            get_should_throw(IC::isolate(this as *const IC), nothing_should_throw()),
                            ShouldThrow::ThrowOnError
                        )
                    {
                        // DCHECK(is_js_global_object(*lookup->GetHolder<Object>()));
                        // This is a contextual store to an interceptor object. Use slow
                        // handler because before calling the setter callback we need to
                        // check whether the property exists. See
                        // https://tc39.es/ecma262/#sec-object-environment-records-setmutablebinding-n-v-s
                        let smi_handler = StoreHandler::store_slow_isolate(
                            IC::isolate(this as *const IC),
                            KeyedAccessStoreMode::InBounds,
                        );
                        return MaybeObjectHandle::with_object(Handle::from_handle(smi_handler));
                    }
                    if InterceptorInfo::has_setter(info.arrow().arrow().arrow())
                        && !IC::is_any_define_own(this as *const IC)
                    {
                        InterceptorInfo::non_masking(info.arrow().arrow().arrow());
                        // We use complex data handler in order to cache the holder and
                        // interceptor info while also being able to use validity cell
                        // guarding against prototype chain modifications necessary for
                        // non-masking interceptors.
                        let handler = StoreHandler::store_interceptor_holder_is_receiver(
                            IC::isolate(this as *const IC),
                            DirectHandle::from_handle(IC::lookup_start_object_map(this as *mut IC)),
                            info,
                        );
                        return MaybeObjectHandle::with_object(Handle::from_handle(handler));
                    }
                    let smi_handler = StoreHandler::store_slow_isolate(
                        IC::isolate(this as *const IC),
                        KeyedAccessStoreMode::InBounds,
                    );
                    return MaybeObjectHandle::with_object(Handle::from_handle(smi_handler));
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
                let holder_for_api = DirectHandle::with_object(
                    LookupIterator::get_holder_for_api(lookup),
                    IC::isolate(this as *const IC),
                );
                let smi_handler = StoreHandler::store_slow(KeyedAccessStoreMode::InBounds);
                let handler = StoreHandler::store_through_prototype(
                    IC::isolate(this as *const IC),
                    DirectHandle::from_handle(IC::lookup_start_object_map(this as *mut IC)),
                    DirectHandle::from_direct_handle_js_object(holder_for_api),
                    smi_handler,
                    MaybeObjectDirectHandle::new(),
                    MaybeObjectDirectHandle::new(),
                );
                MaybeObjectHandle::with_object(handler)
            }
            LookupIteratorState::ACCESSOR => {
                // This is currently guaranteed by checks in StoreIC::Store.
                let receiver =
                    cast::<JSReceiver, JSAny, _, DirectHandle<JSReceiver>>(LookupIterator::get_receiver(lookup));
                let holder = indirect_handle_with_isolate(
                    LookupIterator::get_holder::<JSObject>(lookup),
                    IC::isolate(this as *const IC),
                );
                // DCHECK(!is_access_check_needed(*receiver) || lookup->name()->is_any_private());
                if IC::is_any_define_own(this as *const IC) {
                    IC::set_slow_stub_reason(this as *mut IC, c"define own with existing accessor".as_ptr());
                    return MaybeObjectHandle::with_object(Handle::from_handle(StoreHandler::store_slow_isolate(
                        IC::isolate(this as *const IC),
                        KeyedAccessStoreMode::InBounds,
                    )));
                }
                if !JSReceiver::has_fast_properties(holder.arrow().arrow() as *const JSReceiver) {
                    IC::set_slow_stub_reason(this as *mut IC, c"accessor on slow map".as_ptr());
                    return MaybeObjectHandle::with_object(Handle::from_handle(StoreHandler::store_slow_isolate(
                        IC::isolate(this as *const IC),
                        KeyedAccessStoreMode::InBounds,
                    )));
                }
                let accessors = LookupIterator::get_accessors(lookup);
                if is_accessor_info(accessors.deref_object()) {
                    let info = cast::<AccessorInfo, Object, _, DirectHandle<AccessorInfo>>(accessors);
                    if !AccessorInfo::has_setter(info.arrow().arrow().arrow(), IC::isolate(this as *const IC)) {
                        IC::set_slow_stub_reason(this as *mut IC, c"setter == kNullAddress".as_ptr());
                        return MaybeObjectHandle::with_object(Handle::from_handle(StoreHandler::store_slow_isolate(
                            IC::isolate(this as *const IC),
                            KeyedAccessStoreMode::InBounds,
                        )));
                    }
                    if !LookupIterator::holder_is_receiver_or_hidden_prototype(lookup) {
                        IC::set_slow_stub_reason(this as *mut IC, c"native data property in prototype chain".as_ptr());
                        return MaybeObjectHandle::with_object(Handle::from_handle(StoreHandler::store_slow_isolate(
                            IC::isolate(this as *const IC),
                            KeyedAccessStoreMode::InBounds,
                        )));
                    }
                    let smi_handler = StoreHandler::store_native_data_property(
                        IC::isolate(this as *const IC),
                        LookupIterator::get_accessor_index(lookup),
                    );
                    if receiver.is_identical_to(holder) {
                        return MaybeObjectHandle::with_object(Handle::from_handle(smi_handler));
                    }
                    return MaybeObjectHandle::with_object(StoreHandler::store_through_prototype(
                        IC::isolate(this as *const IC),
                        DirectHandle::from_handle(IC::lookup_start_object_map(this as *mut IC)),
                        DirectHandle::from_handle_js_object(holder),
                        smi_handler.deref_smi(),
                        MaybeObjectDirectHandle::new(),
                        MaybeObjectDirectHandle::new(),
                    ));
                } else if is_accessor_pair(accessors.deref_object()) {
                    let accessor_pair = cast::<AccessorPair, Object, _, DirectHandle<AccessorPair>>(accessors);
                    let setter = Handle::<Object>::with_object_object(
                        AccessorPair::setter(accessor_pair.arrow().arrow().arrow()),
                        IC::isolate(this as *const IC),
                    );
                    if !is_callable_js_function(setter.deref_object())
                        && !is_function_template_info(setter.deref_object())
                    {
                        IC::set_slow_stub_reason(this as *mut IC, c"setter not a function".as_ptr());
                        return MaybeObjectHandle::with_object(Handle::from_handle(StoreHandler::store_slow_isolate(
                            IC::isolate(this as *const IC),
                            KeyedAccessStoreMode::InBounds,
                        )));
                    }
                    if (is_function_template_info(setter.deref_object())
                        && FunctionTemplateInfo::break_at_entry(
                            cast::<FunctionTemplateInfo, Object, _, Tagged<FunctionTemplateInfo>>(
                                setter.deref_object(),
                            )
                            .arrow(),
                            IC::isolate(this as *const IC),
                        ))
                        || (is_js_function(setter.deref_object())
                            && SharedFunctionInfo::break_at_entry(
                                JSFunction::shared(
                                    cast::<JSFunction, Object, _, Tagged<JSFunction>>(setter.deref_object()).arrow(),
                                )
                                .arrow(),
                                IC::isolate(this as *const IC),
                            ))
                    {
                        return MaybeObjectHandle::with_object(Handle::from_handle(StoreHandler::store_slow_isolate(
                            IC::isolate(this as *const IC),
                            KeyedAccessStoreMode::InBounds,
                        )));
                    }
                    rt::local!(
                        CallOptimization,
                        call_optimization =
                            CallOptimization::construct::<Isolate>(IC::isolate(this as *const IC), setter)
                    );
                    if CallOptimization::is_simple_api_call(call_optimization) {
                        let mut holder_lookup = HolderLookup::HolderNotFound;
                        let api_holder =
                            DirectHandle::from_handle(CallOptimization::lookup_holder_of_expected_type::<Isolate>(
                                call_optimization,
                                IC::isolate(this as *const IC),
                                DirectHandle::from_handle(IC::lookup_start_object_map(this as *mut IC)),
                                &raw mut holder_lookup,
                            ));
                        if CallOptimization::is_compatible_receiver_map(
                            call_optimization,
                            api_holder,
                            holder,
                            holder_lookup,
                        ) {
                            let smi_handler = StoreHandler::store_api_setter(IC::isolate(this as *const IC));
                            let accessor_context = get_accessor_context(
                                call_optimization,
                                HeapObject::map(holder.arrow().arrow() as *const HeapObject),
                                IC::isolate(this as *const IC),
                            );
                            return MaybeObjectHandle::with_object(StoreHandler::store_through_prototype(
                                IC::isolate(this as *const IC),
                                DirectHandle::from_handle(IC::lookup_start_object_map(this as *mut IC)),
                                DirectHandle::from_handle_js_object(holder),
                                smi_handler.deref_smi(),
                                MaybeObjectDirectHandle::weak(DirectHandle::from_direct_handle_function_template_info(
                                    CallOptimization::api_call_info(call_optimization),
                                )),
                                MaybeObjectDirectHandle::weak(DirectHandle::from_direct_handle_native_context(
                                    accessor_context,
                                )),
                            ));
                        }
                        IC::set_slow_stub_reason(this as *mut IC, c"incompatible receiver".as_ptr());
                        return MaybeObjectHandle::with_object(Handle::from_handle(StoreHandler::store_slow_isolate(
                            IC::isolate(this as *const IC),
                            KeyedAccessStoreMode::InBounds,
                        )));
                    } else if is_function_template_info(setter.deref_object()) {
                        IC::set_slow_stub_reason(this as *mut IC, c"setter non-simple template".as_ptr());
                        return MaybeObjectHandle::with_object(Handle::from_handle(StoreHandler::store_slow_isolate(
                            IC::isolate(this as *const IC),
                            KeyedAccessStoreMode::InBounds,
                        )));
                    }
                    rt::dcheck!(is_callable_js_function(setter.deref_object()));
                    if receiver.is_identical_to(holder) {
                        return MaybeObjectHandle::weak(Handle::from_handle(indirect_handle_with_isolate(
                            accessor_pair,
                            IC::isolate(this as *const IC),
                        )));
                    }
                    return MaybeObjectHandle::with_object(StoreHandler::store_through_prototype(
                        IC::isolate(this as *const IC),
                        DirectHandle::from_handle(IC::lookup_start_object_map(this as *mut IC)),
                        DirectHandle::from_handle_js_object(holder),
                        StoreHandler::store_accessor_from_prototype(IC::isolate(this as *const IC)).deref_smi(),
                        MaybeObjectDirectHandle::weak(DirectHandle::from_handle(setter)),
                        MaybeObjectDirectHandle::new(),
                    ));
                }
                MaybeObjectHandle::with_object(Handle::from_handle(StoreHandler::store_slow_isolate(
                    IC::isolate(this as *const IC),
                    KeyedAccessStoreMode::InBounds,
                )))
            }
            LookupIteratorState::DATA => {
                // This is currently guaranteed by checks in StoreIC::Store.
                let holder = LookupIterator::get_holder::<JSObject>(lookup);
                // DCHECK(!is_access_check_needed(*receiver) || lookup->name()->is_any_private());
                rt::dcheck!(matches!(LookupIterator::property_details(lookup).kind(), PropertyKind::Data));
                // -------------- Elements (for TypedArrays) -------------
                if LookupIterator::is_element_with_object(lookup, Tagged::from_tagged(holder.deref())) {
                    return MaybeObjectHandle::with_object(Handle::from_handle(StoreHandler::store_slow_isolate(
                        IC::isolate(this as *const IC),
                        KeyedAccessStoreMode::InBounds,
                    )));
                }
                if LookupIterator::is_dictionary_holder(lookup) {
                    if is_js_global_object_heap_object(holder.deref().base) {
                        rt::dcheck!(!IC::is_store_global_ic(this as *const IC));
                        // DCHECK(is_js_global_proxy(*receiver));
                        if IC::is_any_define_own(this as *const IC) {
                            return MaybeObjectHandle::with_object(Handle::from_handle(
                                StoreHandler::store_slow_isolate(
                                    IC::isolate(this as *const IC),
                                    KeyedAccessStoreMode::InBounds,
                                ),
                            ));
                        }
                        let smi_handler = StoreHandler::store_global_proxy(IC::isolate(this as *const IC));
                        let handler = StoreHandler::store_through_prototype(
                            IC::isolate(this as *const IC),
                            DirectHandle::from_handle(IC::lookup_start_object_map(this as *mut IC)),
                            DirectHandle::from_direct_handle_js_object(holder),
                            smi_handler.deref_smi(),
                            MaybeObjectDirectHandle::weak(DirectHandle::<Object>::from_direct_handle_property_cell(
                                LookupIterator::get_property_cell(lookup),
                            )),
                            MaybeObjectDirectHandle::new(),
                        );
                        return MaybeObjectHandle::with_object(handler);
                    }
                    // DCHECK(holder.is_identical_to(receiver));
                    rt::dcheck!(!!false || matches!(LookupIterator::constness(lookup), PropertyConstness::Mutable));
                    let handler = StoreHandler::store_normal(IC::isolate(this as *const IC));
                    return MaybeObjectHandle::with_object(Handle::from_handle(handler));
                }
                // -------------- Fields --------------
                if matches!(LookupIterator::property_details(lookup).location(), PropertyLocation::Field) {
                    let descriptor = LookupIterator::get_field_descriptor_index(lookup);
                    let index = LookupIterator::get_field_index(lookup);
                    return MaybeObjectHandle::with_object(Handle::from_handle(
                        StoreHandler::store_field_internal_index(
                            IC::isolate(this as *const IC),
                            descriptor,
                            index,
                            LookupIterator::constness(lookup),
                            LookupIterator::representation(lookup),
                        ),
                    ));
                }
                // -------------- Constant properties --------------
                rt::dcheck!(matches!(
                    LookupIterator::property_details(lookup).location(),
                    PropertyLocation::Descriptor
                ));
                IC::set_slow_stub_reason(this as *mut IC, c"constant property".as_ptr());
                MaybeObjectHandle::with_object(Handle::from_handle(StoreHandler::store_slow_isolate(
                    IC::isolate(this as *const IC),
                    KeyedAccessStoreMode::InBounds,
                )))
            }
            LookupIteratorState::JSPROXY => {
                let receiver =
                    cast::<JSReceiver, JSAny, _, DirectHandle<JSReceiver>>(LookupIterator::get_receiver(lookup));
                let holder = indirect_handle_with_isolate(
                    LookupIterator::get_holder::<JSProxy>(lookup),
                    IC::isolate(this as *const IC),
                );
                // is_define_named_own_ic() is true when we are defining public fields on a
                // Proxy. is_define_keyed_own_ic() is true when we are defining computed
                // fields in a Proxy. In these cases use the slow stub to invoke the
                // define trap.
                if IC::is_define_named_own_ic(this as *const IC) || IC::is_define_keyed_own_ic(this as *const IC) {
                    return MaybeObjectHandle::with_object(Handle::from_handle(StoreHandler::store_slow_isolate(
                        IC::isolate(this as *const IC),
                        KeyedAccessStoreMode::InBounds,
                    )));
                }
                MaybeObjectHandle::with_object(StoreHandler::store_proxy_with_isolate_and_receiver_map(
                    IC::isolate(this as *const IC),
                    DirectHandle::from_handle(IC::lookup_start_object_map(this as *mut IC)),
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
        this: *mut Self,
        receiver_map: Handle<Map>,
        mut store_mode: KeyedAccessStoreMode,
        new_receiver_map: Handle<Map>,
    ) {
        if !IC::can_update_element_ic(this as *const IC) {
            return;
        }
        rt::object!(target_maps_and_handlers = MapsAndHandlers::construct(IC::isolate(this as *const IC)));
        {
            rt::temp!(t, function_3<*mut Handle<Map>, MaybeHandle<Map>>);
            FeedbackNexus::extract_maps_and_handlers(IC::nexus_mut(this as *mut IC), target_maps_and_handlers, {
                function_3::<*mut Handle<Map>, MaybeHandle<Map>>::construct_2(
                    t.p(),
                    UpdateStoreElementClosure { this_: this },
                );
                t.live()
            });
        }
        if MapsAndHandlers::empty(target_maps_and_handlers) {
            let mut monomorphic_map = DirectHandle::from_handle(receiver_map);
            // If we transitioned to a map that is a more general map than incoming
            // then use the new map.
            if IC::is_transition_of_monomorphic_target(this as *mut IC, receiver_map.deref(), new_receiver_map.deref())
            {
                monomorphic_map = DirectHandle::from_handle(new_receiver_map);
            }
            let handler = DirectHandle::from_handle(Self::store_element_handler(
                this,
                monomorphic_map,
                store_mode,
                MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            ));
            IC::configure_vector_state_name_map(this as *mut IC, DirectHandle::new(), monomorphic_map, handler);
            return;
        }
        let range = MapsAndHandlers::maps(target_maps_and_handlers);
        for map in rt::values(range.begin(), range.end()) {
            if !map.is_null()
                && Map::instance_type(map.arrow().arrow().arrow()) == instance_types::JS_PRIMITIVE_WRAPPER_TYPE
            {
                rt::dcheck!(!IC::is_store_in_array_literal_ic(this as *const IC));
                IC::set_slow_stub_reason(this as *mut IC, c"JSPrimitiveWrapper".as_ptr());
                return;
            }
        }
        // There are several special cases where an IC that is MONOMORPHIC can still
        // transition to a different IC that handles a superset of the original IC.
        // Handle those here if the receiver map hasn't changed or it has transitioned
        // to a more general kind.
        let old_store_mode = Self::get_keyed_access_store_mode(this);
        let previous_receiver_map = *MapsAndHandlers::maps(target_maps_and_handlers).index(0);
        if matches!(IC::state(this as *const IC), InlineCacheState::MONOMORPHIC) {
            let transitioned_receiver_map = DirectHandle::from_handle(new_receiver_map);
            if IC::is_transition_of_monomorphic_target(
                this as *mut IC,
                previous_receiver_map.deref(),
                transitioned_receiver_map.deref(),
            ) {
                // If the "old" and "new" maps are in the same elements map family, or
                // if they at least come from the same origin for a transitioning store,
                // stay MONOMORPHIC and use the map for the most generic ElementsKind.
                let handler = DirectHandle::from_handle(Self::store_element_handler(
                    this,
                    transitioned_receiver_map,
                    store_mode,
                    MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
                ));
                IC::configure_vector_state_name_map(
                    this as *mut IC,
                    DirectHandle::new(),
                    transitioned_receiver_map,
                    handler,
                );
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
                    IC::set_slow_stub_reason(
                        this as *mut IC,
                        c"can't generalize store mode (potentially read-only length)".as_ptr(),
                    );
                    return;
                }
                // A "normal" IC that handles stores can switch to a version that can
                // grow at the end of the array, handle OOB accesses or copy COW arrays
                // and still stay MONOMORPHIC.
                let handler = DirectHandle::from_handle(Self::store_element_handler(
                    this,
                    DirectHandle::from_handle(receiver_map),
                    store_mode,
                    MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
                ));
                IC::configure_vector_state_name_map(
                    this as *mut IC,
                    DirectHandle::new(),
                    DirectHandle::from_handle(receiver_map),
                    handler,
                );
                return;
            }
        }
        rt::dcheck!(!matches!(IC::state(this as *const IC), InlineCacheState::GENERIC));
        let mut map_added = add_one_receiver_map_if_missing(target_maps_and_handlers, receiver_map);
        if IC::is_transition_of_monomorphic_target(this as *mut IC, receiver_map.deref(), new_receiver_map.deref()) {
            map_added |= add_one_receiver_map_if_missing(target_maps_and_handlers, new_receiver_map);
        }
        if !map_added {
            // If the miss wasn't due to an unseen map, a polymorphic stub
            // won't help, use the megamorphic stub which can handle everything.
            IC::set_slow_stub_reason(this as *mut IC, c"same map added twice".as_ptr());
            return;
        }
        // If the maximum number of receiver maps has been exceeded, use the
        // megamorphic version of the IC.
        if MapsAndHandlers::size(target_maps_and_handlers) as i32 > V8_FLAGS.max_valid_polymorphic_map_count.to_value()
        {
            return;
        }
        // Make sure all polymorphic handlers have the same store mode, otherwise the
        // megamorphic stub must be used.
        if !store_mode_is_in_bounds(old_store_mode) {
            if store_mode_is_in_bounds(store_mode) {
                store_mode = old_store_mode;
            } else if store_mode != old_store_mode {
                IC::set_slow_stub_reason(this as *mut IC, c"store mode mismatch".as_ptr());
                return;
            }
        }
        // If the store mode isn't the standard mode, make sure that all polymorphic
        // receivers are either external arrays, or all "normal" arrays with writable
        // length. Otherwise, use the megamorphic stub.
        if !store_mode_is_in_bounds(store_mode) {
            let mut external_arrays: usize = 0;
            let range_2 = MapsAndHandlers::maps(target_maps_and_handlers);
            for map in rt::values(range_2.begin(), range_2.end()) {
                if is_js_array_map(map.deref()) && JSArray::may_have_read_only_length(map.deref()) {
                    IC::set_slow_stub_reason(
                        this as *mut IC,
                        c"unsupported combination of arrays (potentially read-only length)".as_ptr(),
                    );
                    return;
                } else if Map::has_typed_array_or_rab_gsab_typed_array_elements(map.arrow().arrow().arrow()) {
                    rt::dcheck!(!IC::is_store_in_array_literal_ic(this as *const IC));
                    external_arrays = external_arrays.wrapping_add(1);
                }
            }
            if external_arrays != 0 && external_arrays != MapsAndHandlers::size(target_maps_and_handlers) {
                rt::dcheck!(!IC::is_store_in_array_literal_ic(this as *const IC));
                IC::set_slow_stub_reason(
                    this as *mut IC,
                    c"unsupported combination of external and normal arrays".as_ptr(),
                );
                return;
            }
        }
        Self::store_element_polymorphic_handlers(this, target_maps_and_handlers, store_mode);
        if MapsAndHandlers::empty(target_maps_and_handlers) {
            let handler = DirectHandle::from_handle(Self::store_element_handler(
                this,
                DirectHandle::from_handle(receiver_map),
                store_mode,
                MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            ));
            IC::configure_vector_state_name_map(
                this as *mut IC,
                DirectHandle::new(),
                DirectHandle::from_handle(receiver_map),
                handler,
            );
        } else if MapsAndHandlers::size(target_maps_and_handlers) == 1 {
            let pair { first: map, second: handler } = MapsAndHandlers::index(target_maps_and_handlers, 0);
            IC::configure_vector_state_name_map_maybe_object_direct_handle(
                this as *mut IC,
                DirectHandle::new(),
                map,
                &raw const handler,
            );
        } else {
            IC::configure_vector_state_name(this as *mut IC, DirectHandle::new(), target_maps_and_handlers);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UpdateStoreElementClosure {
    pub this_: *mut KeyedStoreIC,
}

impl UpdateStoreElementClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, map: Handle<Map>) -> MaybeHandle<Map> {
        Map::try_update(IC::isolate((*this).this_ as *const IC), map)
    }
}

rt::forward!(UpdateStoreElementClosure as CallWithSeed<Handle<Map>, MaybeHandle<Map>, 0, 0>: call(this: *const Self, map: Handle<Map>) -> MaybeHandle<Map> = Self::call);

impl KeyedStoreIC {
    pub unsafe fn store_element_handler(
        this: *mut Self,
        receiver_map: DirectHandle<Map>,
        store_mode: KeyedAccessStoreMode,
        prev_validity_cell: MaybeDirectHandle<Union<Smi, Cell>>,
    ) -> Handle<Object> {
        if !is_js_object_map(receiver_map.deref())
            || Map::is_access_check_needed(receiver_map.arrow().arrow().arrow())
            || Map::has_indexed_interceptor(receiver_map.arrow().arrow().arrow())
            || Map::is_map_in_array_prototype_chain(
                receiver_map.arrow().arrow().arrow(),
                IC::isolate(this as *const IC),
            )
        {
            // define_keyed_own_ic, which is used to define computed fields in instances,
            // should handled by the slow stub below instead of the proxy stub.
            if is_js_proxy_map(receiver_map.deref()) && !IC::is_define_keyed_own_ic(this as *const IC) {
                return Handle::from_handle(StoreHandler::store_proxy_with_isolate(IC::isolate(this as *const IC)));
            }
            if is_any_wasm_object_map(receiver_map.deref()) {
                IC::set_slow_stub_reason(this as *mut IC, c"wasm object".as_ptr());
            }
            return Handle::from_handle(StoreHandler::store_slow_isolate(IC::isolate(this as *const IC), store_mode));
        }
        // The only case when could keep using non-slow element store handler for
        // a fast array with potentially read-only elements is when it's an
        // initializing store to array literal.
        // DCHECK_IMPLIES(!receiver_map->has_dictionary_elements() &&
        //     receiver_map->should_check_for_read_only_elements_in_prototype_chain(isolate()), is_store_in_array_literal_ic());
        // TODO(ishell): move to StoreHandler::StoreElement().
        let code: Handle<Code>;
        if Map::has_sloppy_arguments_elements(receiver_map.arrow().arrow().arrow()) {
            code = StoreHandler::store_sloppy_arguments_builtin(IC::isolate(this as *const IC), store_mode);
        } else if Map::has_fast_elements(receiver_map.arrow().arrow().arrow())
            || Map::has_sealed_elements(receiver_map.arrow().arrow().arrow())
            || Map::has_nonextensible_elements(receiver_map.arrow().arrow().arrow())
            || Map::has_typed_array_or_rab_gsab_typed_array_elements(receiver_map.arrow().arrow().arrow())
        {
            if is_js_arguments_object_map(receiver_map.deref())
                && Map::has_fast_packed_elements(receiver_map.arrow().arrow().arrow())
            {
                // Allow fast behaviour for in-bounds stores while making it miss and
                // properly handle the out of bounds store case.
                code = StoreHandler::store_fast_element_builtin(
                    IC::isolate(this as *const IC),
                    KeyedAccessStoreMode::InBounds,
                );
            } else {
                code = StoreHandler::store_fast_element_builtin(IC::isolate(this as *const IC), store_mode);
                if Map::has_typed_array_or_rab_gsab_typed_array_elements(receiver_map.arrow().arrow().arrow()) {
                    return Handle::from_handle(code);
                }
            }
        } else if IC::is_store_in_array_literal_ic(this as *const IC) {
            return Handle::from_handle(StoreHandler::store_slow_isolate(IC::isolate(this as *const IC), store_mode));
        } else {
            // DCHECK(DICTIONARY_ELEMENTS == receiver_map->elements_kind() || receiver_map->has_frozen_elements());
            return Handle::from_handle(StoreHandler::store_slow_isolate(IC::isolate(this as *const IC), store_mode));
        }
        if IC::is_any_define_own(this as *const IC) || IC::is_store_in_array_literal_ic(this as *const IC) {
            return Handle::from_handle(code);
        }
        let mut validity_cell = DirectHandle::<Union<Smi, Cell>>::new();
        if !prev_validity_cell.to_handle(&raw mut validity_cell) {
            validity_cell = DirectHandle::from_handle(Map::get_or_create_prototype_chain_validity_cell(
                receiver_map,
                IC::isolate(this as *const IC),
                ptr::null_mut(),
            ));
        }
        if validity_cell.deref_2().base.base.eq(Map::NO_VALIDITY_CELL_SENTINEL.base) {
            // There's no prototype validity cell to check, so we can just use the stub.
            return Handle::from_handle(code);
        }
        let handler = Factory::new_store_handler(Isolate::factory(IC::isolate(this as *const IC)), 0);
        DataHandler::set_validity_cell(
            handler.arrow().arrow() as *mut DataHandler,
            validity_cell.deref_2(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        DataHandler::set_smi_handler_code(handler.arrow().arrow() as *mut DataHandler, code.deref());
        Handle::from_handle(handler)
    }

    pub unsafe fn store_element_polymorphic_handlers(
        this: *mut Self,
        receiver_maps_and_handlers: *mut MapsAndHandlers,
        store_mode: KeyedAccessStoreMode,
    ) {
        rt::scoped!(
            DirectHandleVector<Map>,
            receiver_maps = DirectHandleVector::<Map>::new(IC::isolate(this as *const IC))
        );
        DirectHandleVector::reserve(&raw mut receiver_maps, MapsAndHandlers::size(receiver_maps_and_handlers));
        let range = MapsAndHandlers::maps(receiver_maps_and_handlers);
        for map in rt::values(range.begin(), range.end()) {
            DirectHandleVector::push_back(&raw mut receiver_maps, map);
        }
        let mut i: usize = 0;
        while i < MapsAndHandlers::size(receiver_maps_and_handlers) {
            let pair { first: receiver_map, second: old_handler } =
                MapsAndHandlers::index(receiver_maps_and_handlers, i);
            // DCHECK(!receiver_map->is_deprecated());
            let mut transition = DirectHandle::<Map>::new();
            let handler: DirectHandle<Object> = if Map::instance_type(receiver_map.arrow().arrow().arrow())
                < instance_types::FIRST_JS_RECEIVER_TYPE
                || Map::should_check_for_read_only_elements_in_prototype_chain(
                    receiver_map.arrow().arrow().arrow(),
                    IC::isolate(this as *const IC),
                ) {
                DirectHandle::<Object>::from_handle_smi(StoreHandler::store_slow_isolate(
                    IC::isolate(this as *const IC),
                    KeyedAccessStoreMode::InBounds,
                ))
            } else {
                let tmap = Map::find_elements_kind_transitioned_map(
                    receiver_map.arrow().arrow().arrow(),
                    IC::isolate(this as *const IC),
                    span::from_value_ref(&raw mut receiver_maps),
                    ConcurrencyMode::Synchronous,
                );
                if !tmap.base.is_null() {
                    if Map::is_stable(receiver_map.arrow().arrow().arrow()) {
                        Map::notify_leaf_map_layout_change(
                            receiver_map.arrow().arrow().arrow(),
                            IC::isolate(this as *const IC),
                        );
                    }
                    transition = direct_handle_tagged::<Map, Tagged<Map>>(tmap, IC::isolate(this as *const IC));
                }
                let mut validity_cell = MaybeDirectHandle::<Union<Smi, Cell>>::new();
                let mut old_handler_obj = TaggedHeapObject::new();
                if !old_handler.is_null()
                    && old_handler.deref().base.get_heap_object_with_result_weak(&raw mut old_handler_obj)
                    && is_data_handler_heap_object(old_handler_obj)
                {
                    validity_cell = MaybeDirectHandle::from_direct_handle(direct_handle_tagged::<
                        Union<Smi, Cell>,
                        TaggedUnion<Union<Smi, Cell>, TaggedObject>,
                    >(
                        DataHandler::validity_cell(
                            cast::<DataHandler, HeapObject, _, Tagged<DataHandler>>(old_handler_obj).arrow(),
                        ),
                        IC::isolate(this as *const IC),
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
                    DirectHandle::from_handle(StoreHandler::store_element_transition(
                        IC::isolate(this as *const IC),
                        receiver_map,
                        transition,
                        store_mode,
                        validity_cell,
                    ))
                } else {
                    DirectHandle::from_handle(Self::store_element_handler(
                        this,
                        receiver_map,
                        store_mode,
                        validity_cell,
                    ))
                }
            };
            // DCHECK(!handler.is_null());
            MapsAndHandlers::set_map(receiver_maps_and_handlers, i, receiver_map);
            MapsAndHandlers::set_handler(receiver_maps_and_handlers, i, MaybeObjectDirectHandle::with_object(handler));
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
        && !JSObject::would_convert_to_slow_elements(receiver.arrow().arrow().arrow(), index as u32);
    if allow_growth {
        return KeyedAccessStoreMode::GrowAndHandleCOW;
    }
    if Map::has_typed_array_or_rab_gsab_typed_array_elements(
        HeapObject::map(receiver.arrow().arrow().arrow() as *const HeapObject).arrow(),
    ) && oob_access
    {
        return KeyedAccessStoreMode::IgnoreTypedArrayOOB;
    }
    if FixedArrayBase::is_cow_array(JSObject::elements(receiver.arrow().arrow().arrow()).arrow()) {
        KeyedAccessStoreMode::HandleCOW
    } else {
        KeyedAccessStoreMode::InBounds
    }
}

impl KeyedStoreIC {
    pub unsafe fn store(
        this: *mut Self,
        object: Handle<JSAny>,
        key: Handle<Object>,
        value: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Object> {
        // TODO(verwaest): Let set_property do the migration, since storing a property
        // might deprecate the current map again, if value does not fit.
        if migrate_deprecated(IC::isolate(this as *const IC), DirectHandle::from_handle_js_any(object)) {
            let mut result = DirectHandle::<Object>::new();
            // TODO(v8:12548): refactor define_keyed_own_ic as a subclass of StoreIC
            // so the logic doesn't get mixed here.
            assign_return_on_exception!(
                &raw mut result,
                (if IC::is_define_keyed_own_ic(this as *const IC) {
                    Runtime::define_object_own_property(
                        IC::isolate(this as *const IC),
                        DirectHandle::from_handle(object),
                        DirectHandle::from_handle(key),
                        value,
                        StoreOrigin::Named,
                    )
                } else {
                    Runtime::set_object_property(
                        IC::isolate(this as *const IC),
                        DirectHandle::from_handle(object),
                        DirectHandle::from_handle(key),
                        value,
                        StoreOrigin::MaybeKeyed,
                        nothing_should_throw(),
                    )
                    // DCHECK((isolate)->has_exception());
                })
            );
            return MaybeDirectHandle::from_direct_handle(result);
        }
        let mut store_handle = DirectHandle::<Object>::new();
        let mut maybe_index: isize = 0;
        let mut maybe_name = Handle::<Name>::new();
        let key_type = try_convert_key(key, IC::isolate(this as *const IC), &raw mut maybe_index, &raw mut maybe_name);
        if matches!(key_type, KeyType::Name) {
            // DCHECK((isolate)->has_exception());
            assign_return_on_exception!(
                &raw mut store_handle,
                StoreIC::store(this as *mut StoreIC, object, maybe_name, value, StoreOrigin::MaybeKeyed)
            );
            if IC::vector_needs_update(this as *mut IC) {
                if IC::configure_vector_state(
                    this as *mut IC,
                    InlineCacheState::MEGAMORPHIC,
                    DirectHandle::from_handle(key),
                ) {
                    IC::set_slow_stub_reason(this as *mut IC, c"unhandled internalized string key".as_ptr());
                    IC::trace_ic(this as *mut IC, c"StoreIC".as_ptr(), DirectHandle::from_handle(key));
                }
            }
            return MaybeDirectHandle::from_direct_handle(store_handle);
        }
        JSObject::make_prototypes_fast(
            DirectHandle::from_handle_js_any(object),
            WhereToStart::StartAtPrototype,
            IC::isolate(this as *const IC),
        );
        // TODO(jkummerow): Refactor the condition logic here and below.
        let mut use_ic = !matches!(IC::state(this as *const IC), InlineCacheState::NO_FEEDBACK)
            && V8_FLAGS.use_ic.to_value()
            && !is_string_wrapper(object.deref_2().base)
            && !is_access_check_needed(object.deref_2().base)
            && !is_js_global_proxy(object.deref_2().base);
        if use_ic && !is_smi_object(object.deref_2().base) {
            // Don't use ICs for maps of the objects in Array's prototype chain. We
            // expect to be able to trap element sets to objects with those maps in
            // the runtime to enable optimization of element hole access.
            let heap_object = DirectHandle::from_handle(cast::<HeapObject, JSAny, _, Handle<HeapObject>>(object));
            if Map::is_map_in_array_prototype_chain(
                HeapObject::map(heap_object.arrow().arrow_heap_object().arrow()).arrow(),
                IC::isolate(this as *const IC),
            ) {
                IC::set_slow_stub_reason(this as *mut IC, c"map in array prototype".as_ptr());
                use_ic = false;
            }
        }
        let mut old_receiver_map = Handle::<Map>::new();
        let mut is_arguments = false;
        let mut key_is_valid_index = matches!(key_type, KeyType::IntPtr);
        let mut store_mode = KeyedAccessStoreMode::InBounds;
        if use_ic && is_js_receiver(object.deref_2().base) && key_is_valid_index {
            let receiver = DirectHandle::from_handle(cast::<JSReceiver, JSAny, _, Handle<JSReceiver>>(object));
            old_receiver_map = handle::<Map, Tagged<Map>>(
                HeapObject::map(receiver.arrow().arrow().arrow() as *const HeapObject),
                IC::isolate(this as *const IC),
            );
            is_arguments = is_js_arguments_object_heap_object(receiver.deref().base);
            let is_jsobject = is_js_object_heap_object(receiver.deref().base);
            let mut index: usize = 0;
            key_is_valid_index = int_ptr_key_to_size(
                maybe_index,
                DirectHandle::from_direct_handle_js_receiver(receiver),
                &raw mut index,
            );
            if is_jsobject && !is_arguments && key_is_valid_index {
                let receiver_object = DirectHandle::from_handle(cast::<JSObject, JSAny, _, Handle<JSObject>>(object));
                store_mode = get_store_mode(receiver_object, index);
            }
        }
        // DCHECK(store_handle.is_null());
        // TODO(v8:12548): refactor define_keyed_own_ic as a subclass of StoreIC
        // so the logic doesn't get mixed here.
        let mut result: MaybeDirectHandle<Object> = if IC::is_define_keyed_own_ic(this as *const IC) {
            Runtime::define_object_own_property(
                IC::isolate(this as *const IC),
                DirectHandle::from_handle(object),
                DirectHandle::from_handle(key),
                value,
                StoreOrigin::Named,
            )
        } else {
            Runtime::set_object_property(
                IC::isolate(this as *const IC),
                DirectHandle::from_handle(object),
                DirectHandle::from_handle(key),
                value,
                StoreOrigin::MaybeKeyed,
                nothing_should_throw(),
            )
        };
        if result.is_null() {
            rt::dcheck!(Isolate::has_exception(IC::isolate(this as *const IC)));
            IC::set_slow_stub_reason(this as *mut IC, c"failed to set property".as_ptr());
            use_ic = false;
        }
        if use_ic {
            if !old_receiver_map.base.is_null() {
                if is_arguments {
                    IC::set_slow_stub_reason(this as *mut IC, c"arguments receiver".as_ptr());
                } else if is_js_array(object.deref_2().base)
                    && store_mode_can_grow(store_mode)
                    && JSArray::has_read_only_length(DirectHandle::from_handle(cast::<
                        JSArray,
                        JSAny,
                        _,
                        Handle<JSArray>,
                    >(object)))
                {
                    IC::set_slow_stub_reason(this as *mut IC, c"array has read only length".as_ptr());
                } else if is_js_object(object.deref_2().base)
                    && may_have_typed_array_in_prototype_chain(
                        IC::isolate(this as *const IC),
                        DirectHandle::from_handle(cast::<JSObject, JSAny, _, Handle<JSObject>>(object)),
                    )
                {
                    // Make sure we don't handle this in IC if there's any JSTypedArray in
                    // the {receiver}'s prototype chain, since that prototype is going to
                    // swallow all stores that are out-of-bounds for said prototype, and we
                    // just let the runtime deal with the complexity of this.
                    IC::set_slow_stub_reason(this as *mut IC, c"typed array in the prototype chain".as_ptr());
                } else if key_is_valid_index {
                    if Map::is_abandoned_prototype_map(old_receiver_map.arrow().arrow()) {
                        IC::set_slow_stub_reason(this as *mut IC, c"receiver with prototype map".as_ptr());
                    } else if is_any_wasm_object_map(old_receiver_map.deref()) {
                        // Handle object types for which we don't need to check for
                        // read-only prototype elements because we'll use the slow handler
                        // anyway.
                        let receiver =
                            DirectHandle::from_handle(cast::<HeapObject, JSAny, _, Handle<HeapObject>>(object));
                        Self::update_store_element(
                            this,
                            old_receiver_map,
                            store_mode,
                            handle::<Map, Tagged<Map>>(
                                HeapObject::map(receiver.arrow().arrow_heap_object().arrow()),
                                IC::isolate(this as *const IC),
                            ),
                        );
                    } else if Map::has_dictionary_elements(old_receiver_map.arrow().arrow())
                        || !Map::should_check_for_read_only_elements_in_prototype_chain(
                            old_receiver_map.arrow().arrow(),
                            IC::isolate(this as *const IC),
                        )
                    {
                        // We should go generic if receiver isn't a dictionary, but our
                        // prototype chain does have dictionary elements. This ensures that
                        // other non-dictionary receivers in the polymorphic case benefit
                        // from fast path keyed stores.
                        let receiver =
                            DirectHandle::from_handle(cast::<HeapObject, JSAny, _, Handle<HeapObject>>(object));
                        Self::update_store_element(
                            this,
                            old_receiver_map,
                            store_mode,
                            handle::<Map, Tagged<Map>>(
                                HeapObject::map(receiver.arrow().arrow_heap_object().arrow()),
                                IC::isolate(this as *const IC),
                            ),
                        );
                    } else {
                        IC::set_slow_stub_reason(
                            this as *mut IC,
                            c"prototype with potentially read-only elements".as_ptr(),
                        );
                    }
                } else {
                    IC::set_slow_stub_reason(this as *mut IC, c"non-smi-like key".as_ptr());
                }
            } else {
                IC::set_slow_stub_reason(this as *mut IC, c"non-JSObject receiver".as_ptr());
            }
        }
        if IC::vector_needs_update(this as *mut IC) {
            IC::configure_vector_state(this as *mut IC, InlineCacheState::MEGAMORPHIC, DirectHandle::from_handle(key));
        }
        IC::trace_ic(this as *mut IC, c"StoreIC".as_ptr(), DirectHandle::from_handle(key));
        result
    }
}

pub unsafe fn store_own_element(
    isolate: *mut Isolate,
    array: DirectHandle<JSArray>,
    index: Handle<Object>,
    value: DirectHandle<Object>,
) -> MaybeDirectHandle<Object> {
    rt::dcheck!(is_number(index.deref_object()));
    rt::local!(PropertyKey, key = PropertyKey::construct::<Object>(isolate, index));
    rt::local!(
        it = LookupIterator::construct_with_key(
            isolate,
            DirectHandle::<JSAny>::from_direct_handle_js_array(array),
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
        this: *mut Self,
        array: DirectHandle<JSArray>,
        index: Handle<Object>,
        value: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Object> {
        // DCHECK(!array->map()->is_map_in_array_prototype_chain(isolate()));
        rt::dcheck!(is_number(index.deref_object()));
        if !V8_FLAGS.use_ic.to_value()
            || matches!(IC::state(this as *const IC), InlineCacheState::NO_FEEDBACK)
            || migrate_deprecated(IC::isolate(this as *const IC), DirectHandle::from_direct_handle_js_array(array))
        {
            // DCHECK((isolate)->has_exception());
            return_on_exception!(store_own_element(IC::isolate(this as *const IC), array, index, value));
            IC::trace_ic(this as *mut IC, c"StoreInArrayLiteralIC".as_ptr(), DirectHandle::from_handle(index));
            return MaybeDirectHandle::from_direct_handle(value);
        }
        // TODO(neis): Convert HeapNumber to Smi if possible?

        let mut store_mode = KeyedAccessStoreMode::InBounds;
        if is_smi_object(index.deref_object()) {
            rt::dcheck!(Smi::to_int(index.deref_object()) >= 0);
            let index32 = Smi::to_int(index.deref_object()) as u32;
            store_mode = get_store_mode(DirectHandle::from_direct_handle_js_array(array), index32 as usize);
        }
        let old_array_map = Handle::with_object(
            HeapObject::map(array.arrow().arrow().arrow() as *const HeapObject),
            IC::isolate(this as *const IC),
        );
        // DCHECK((isolate)->has_exception());
        return_on_exception!(store_own_element(IC::isolate(this as *const IC), array, index, value));
        if is_smi_object(index.deref_object()) {
            // DCHECK(!old_array_map->is_abandoned_prototype_map());
            KeyedStoreIC::update_store_element(
                this as *mut KeyedStoreIC,
                old_array_map,
                store_mode,
                handle::<Map, Tagged<Map>>(
                    HeapObject::map(array.arrow().arrow().arrow() as *const HeapObject),
                    IC::isolate(this as *const IC),
                ),
            );
        } else {
            IC::set_slow_stub_reason(this as *mut IC, c"index out of Smi range".as_ptr());
        }
        if IC::vector_needs_update(this as *mut IC) {
            IC::configure_vector_state(
                this as *mut IC,
                InlineCacheState::MEGAMORPHIC,
                DirectHandle::from_handle(index),
            );
        }
        IC::trace_ic(this as *mut IC, c"StoreInArrayLiteralIC".as_ptr(), DirectHandle::from_handle(index));
        MaybeDirectHandle::from_direct_handle(value)
    }
}

/// ----------------------------------------------------------------------------
/// Static IC stub generators.
pub unsafe fn runtime_load_ic_miss(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // ----------------------------------------------------------------------------
    // Static IC stub generators.
    //
    //
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_load_ic_miss_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_load_ic_miss_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(4, args.length());
    // Runtime functions don't follow the IC's calling convention.
    let mut receiver = args.at::<JSAny>(0);
    let key = args.at::<Name>(1);
    let slot = args.tagged_index_value_at(2);
    let vector = args.at::<FeedbackVector>(3);
    let vector_slot = FeedbackVector::to_slot(slot as isize);
    // A monomorphic or polymorphic KeyedLoadIC with a string key can call the
    // LoadIC miss handler if the handler misses. Since the vector Nexus is
    // set up outside the IC, handle that here.
    let kind = FeedbackVector::get_kind(vector.arrow().arrow(), vector_slot);
    if is_load_ic_kind(kind) {
        rt::object!(ic = LoadIC::construct(isolate, vector, vector_slot, kind, CallerFrameType::Any));
        IC::update_state(
            ic as *mut IC,
            DirectHandle::from_handle_js_any(receiver),
            DirectHandle::<Object>::from_handle_name(key),
        );
        return_result_or_failure!(isolate, LoadIC::load(ic, receiver, key, true, DirectHandle::new()));
    } else if is_load_global_ic_kind(kind) {
        // DCHECK_EQ(isolate->native_context()->global_proxy(), *receiver);
        receiver = Handle::<JSAny>::from_handle(Isolate::global_object(isolate));
        rt::object!(ic = LoadGlobalIC::construct(isolate, vector, vector_slot, kind));
        IC::update_state(
            ic as *mut IC,
            DirectHandle::from_handle_js_any(receiver),
            DirectHandle::<Object>::from_handle_name(key),
        );
        return_result_or_failure!(isolate, LoadGlobalIC::load(ic, key, true));
    } else {
        rt::dcheck!(is_keyed_load_ic_kind(kind));
        rt::object!(ic = KeyedLoadIC::construct(isolate, vector, vector_slot, kind));
        IC::update_state(
            ic as *mut IC,
            DirectHandle::from_handle_js_any(receiver),
            DirectHandle::<Object>::from_handle_name(key),
        );
        return_result_or_failure!(isolate, KeyedLoadIC::load(ic, receiver, Handle::from_handle(key)));
    }
}

pub unsafe fn runtime_load_ic_miss_from_baseline(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_load_ic_miss_from_baseline_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_load_ic_miss_from_baseline_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(4, args.length());
    // Runtime functions don't follow the IC's calling convention.
    let receiver = args.at::<JSAny>(0);
    let key = args.at::<Name>(1);
    let slot = args.tagged_index_value_at(2);
    let vector = args.at::<FeedbackVector>(3);
    let vector_slot = FeedbackVector::to_slot(slot as isize);
    let kind = FeedbackVector::get_kind(vector.arrow().arrow(), vector_slot);
    rt::dcheck!(is_load_ic_kind(kind));
    rt::object!(ic = LoadIC::construct(isolate, vector, vector_slot, kind, CallerFrameType::Baseline));
    IC::update_state(
        ic as *mut IC,
        DirectHandle::from_handle_js_any(receiver),
        DirectHandle::<Object>::from_handle_name(key),
    );
    return_result_or_failure!(isolate, LoadIC::load(ic, receiver, key, true, DirectHandle::new()));
}

pub unsafe fn runtime_patch_load_ic_uninitialized_baseline(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_patch_load_ic_uninitialized_baseline_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_patch_load_ic_uninitialized_baseline_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // DCHECK(v8_flags.sparkplug_plus);
    check!(Isolate::is_short_builtin_calls_enabled(isolate), c"isolate->is_short_builtin_calls_enabled()");
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(4, args.length());
    // Runtime functions don't follow the IC's calling convention.
    let receiver = args.at::<JSAny>(0);
    let key = args.at::<Name>(1);
    let slot = args.tagged_index_value_at(2);
    let vector = args.at::<FeedbackVector>(3);
    let vector_slot = FeedbackVector::to_slot(slot as isize);
    let kind = FeedbackVector::get_kind(vector.arrow().arrow(), vector_slot);
    // Get target builtin's address.
    rt::local!(nexus = FeedbackNexus::construct(isolate, vector, vector_slot));
    let target_builtin = FeedbackNexus::ic_handler(nexus);
    sbxcheck!(
        target_builtin > builtin::FirstLoadICHandler && target_builtin <= builtin::LastLoadICHandler,
        c"target_builtin > Builtin::kFirstLoadICHandler && target_builtin <= Builtin::kLastLoadICHandler"
    );
    let target = Builtins::EntryOf(target_builtin, isolate);
    {
        // Get Caller's pc.
        let entry = Isolate::c_entry_fp(Isolate::thread_local_top_mut(isolate));
        let pc_address = entry.wrapping_add(CommonFrameConstants::CALLER_PC_OFFSET as usize) as *mut usize;
        let pc = StackFrame::read_pc(pc_address).wrapping_sub(Assembler::CALL_TARGET_ADDRESS_OFFSET as usize);
        rt::dcheck!(
            Assembler::target_address_at(pc, NULL_ADDRESS)
                == Builtins::EntryOf(builtin::LoadICUninitializedBaseline, isolate)
        );
        // Patch caller to the target address.
        let mut jit_allocation = rt::room!(WritableJitAllocation);
        WritableJitAllocation::for_patchable_baseline_jit(
            &raw mut jit_allocation,
            pc,
            Assembler::CALL_TARGET_ADDRESS_OFFSET as usize,
        );
        let _jit_allocation = rt::guard(&raw mut jit_allocation);
        Assembler::set_target_address_at(
            pc,
            NULL_ADDRESS,
            target,
            &raw mut jit_allocation,
            ICacheFlushMode::FLUSH_ICACHE_IF_NEEDED,
        );
    }
    // TODO(chromium:429351411): LoadIC as NO_FEEDBACK. This will go down the slow
    // path and might fail to update the feedback. However, in the future we would
    // like to directly generate a call to the handler and then it will be less
    // likely to go to this path.
    rt::object!(
        ic = LoadIC::construct(isolate, Handle::<FeedbackVector>::new(), vector_slot, kind, CallerFrameType::Any)
    );
    return_result_or_failure!(isolate, LoadIC::load(ic, receiver, key, true, DirectHandle::new()));
}

pub unsafe fn runtime_get_string_length_and_update_feedback(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_string_length_and_update_feedback_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_string_length_and_update_feedback_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = args.at::<String>(0);
    let slot = args.tagged_index_value_at(1);
    let vector = args.at::<FeedbackVector>(2);
    let vector_slot = FeedbackVector::to_slot(slot as isize);
    rt::local!(nexus = FeedbackNexus::construct(isolate, vector, vector_slot));
    let handler = MaybeObjectHandle::with_object(Handle::<Object>::from_handle(Builtins::code_handle(
        Isolate::builtins(isolate),
        builtin::LoadIC_StringLength,
    )));
    let receiver_map =
        DirectHandle::with_object(HeapObject::map(receiver.arrow().arrow() as *const HeapObject), isolate);
    // Update feedback.
    FeedbackNexus::configure_monomorphic(
        nexus,
        DirectHandle::from_handle(Handle::<Name>::null()),
        receiver_map,
        &MaybeObjectDirectHandle::from_maybe_object_handle(handler),
    );
    IC::on_feedback_changed_isolate(isolate, vector.deref(), vector_slot, c"Monomorphic".as_ptr());
    TaggedObject::from_tagged_impl(Smi::from_int(String::length(receiver.arrow().arrow()) as i32).base)
}

pub unsafe fn runtime_load_no_feedback_ic_miss(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_load_no_feedback_ic_miss_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_load_no_feedback_ic_miss_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    // Runtime functions don't follow the IC's calling convention.
    let receiver = args.at::<JSAny>(0);
    let key = args.at::<Name>(1);
    let slot_kind = args.smi_value_at(2);
    let kind = FeedbackSlotKind::from_raw(slot_kind as u8);
    let vector = Handle::<FeedbackVector>::new();
    let vector_slot = FeedbackSlot::invalid();
    // This function is only called after looking up in the ScriptContextTable so
    // it is safe to call LoadIC::Load for global loads as well.
    rt::object!(ic = LoadIC::construct(isolate, vector, vector_slot, kind, CallerFrameType::Any));
    IC::update_state(
        ic as *mut IC,
        DirectHandle::from_handle_js_any(receiver),
        DirectHandle::<Object>::from_handle_name(key),
    );
    return_result_or_failure!(isolate, LoadIC::load(ic, receiver, key, true, DirectHandle::new()));
}

pub unsafe fn runtime_load_with_receiver_no_feedback_ic_miss(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_load_with_receiver_no_feedback_ic_miss_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_load_with_receiver_no_feedback_ic_miss_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    // Runtime functions don't follow the IC's calling convention.
    let receiver = DirectHandle::from_handle(args.at::<JSAny>(0));
    let object = args.at::<JSAny>(1);
    let key = args.at::<Name>(2);
    let vector = Handle::<FeedbackVector>::new();
    let vector_slot = FeedbackSlot::invalid();
    rt::object!(
        ic = LoadIC::construct(isolate, vector, vector_slot, FeedbackSlotKind::LoadProperty, CallerFrameType::Any)
    );
    IC::update_state(
        ic as *mut IC,
        DirectHandle::from_handle_js_any(object),
        DirectHandle::<Object>::from_handle_name(key),
    );
    return_result_or_failure!(isolate, LoadIC::load(ic, object, key, true, receiver));
}

pub unsafe fn runtime_load_global_ic_miss(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_load_global_ic_miss_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_load_global_ic_miss_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(4, args.length());
    // Runtime functions don't follow the IC's calling convention.
    let global = DirectHandle::from_handle(Isolate::global_object(isolate));
    let name = args.at::<String>(0);
    let slot = args.tagged_index_value_at(1);
    let maybe_vector = args.at::<HeapObject>(2);
    let typeof_value = args.smi_value_at(3);
    let typeof_mode = TypeofMode::from_raw(typeof_value);
    let vector_slot = FeedbackVector::to_slot(slot as isize);
    let mut vector = Handle::<FeedbackVector>::new();
    if !is_undefined(maybe_vector.deref_heap_object()) {
        rt::dcheck!(is_feedback_vector_heap_object(maybe_vector.deref_heap_object()));
        vector = cast::<FeedbackVector, HeapObject, _, Handle<FeedbackVector>>(maybe_vector);
    }
    let kind: FeedbackSlotKind = if matches!(typeof_mode, TypeofMode::Inside) {
        FeedbackSlotKind::LoadGlobalInsideTypeof
    } else {
        FeedbackSlotKind::LoadGlobalNotInsideTypeof
    };
    rt::object!(ic = LoadGlobalIC::construct(isolate, vector, vector_slot, kind));
    IC::update_state(
        ic as *mut IC,
        DirectHandle::from_direct_handle_js_global_object(global),
        DirectHandle::from_handle_string(name),
    );
    let mut result = DirectHandle::<Object>::new();
    assign_return_failure_on_exception!(
        isolate,
        &raw mut result,
        LoadGlobalIC::load(ic, Handle::from_handle(name), true)
    );
    result.deref_object()
}

pub unsafe fn runtime_load_global_ic_slow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_load_global_ic_slow_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_load_global_ic_slow_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    let name = args.at::<String>(0);
    let slot = args.tagged_index_value_at(1);
    let vector = args.at::<FeedbackVector>(2);
    let vector_slot = FeedbackVector::to_slot(slot as isize);
    let kind = FeedbackVector::get_kind(vector.arrow().arrow(), vector_slot);
    rt::object!(ic = LoadGlobalIC::construct(isolate, vector, vector_slot, kind));
    let mut result = DirectHandle::<Object>::new();
    assign_return_failure_on_exception!(
        isolate,
        &raw mut result,
        LoadGlobalIC::load(ic, Handle::from_handle(name), false)
    );
    result.deref_object()
}

pub unsafe fn runtime_load_with_receiver_ic_miss(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_load_with_receiver_ic_miss_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_load_with_receiver_ic_miss_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(5, args.length());
    // Runtime functions don't follow the IC's calling convention.
    let receiver = DirectHandle::from_handle(args.at::<JSAny>(0));
    let object = args.at::<JSAny>(1);
    let key = args.at::<Name>(2);
    let slot = args.tagged_index_value_at(3);
    let vector = args.at::<FeedbackVector>(4);
    let vector_slot = FeedbackVector::to_slot(slot as isize);
    // DCHECK(is_load_ic_kind(vector->get_kind(vector_slot)));
    rt::object!(
        ic = LoadIC::construct(isolate, vector, vector_slot, FeedbackSlotKind::LoadProperty, CallerFrameType::Any)
    );
    IC::update_state(
        ic as *mut IC,
        DirectHandle::from_handle_js_any(object),
        DirectHandle::<Object>::from_handle_name(key),
    );
    return_result_or_failure!(isolate, LoadIC::load(ic, object, key, true, receiver));
}

pub unsafe fn runtime_keyed_load_ic_miss(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_keyed_load_ic_miss_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_keyed_load_ic_miss_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(4, args.length());
    // Runtime functions don't follow the IC's calling convention.
    let receiver = args.at::<JSAny>(0);
    let key = args.at::<Object>(1);
    let slot = args.tagged_index_value_at(2);
    let maybe_vector = args.at::<HeapObject>(3);
    let mut vector = Handle::<FeedbackVector>::new();
    if !is_undefined(maybe_vector.deref_heap_object()) {
        rt::dcheck!(is_feedback_vector_heap_object(maybe_vector.deref_heap_object()));
        vector = cast::<FeedbackVector, HeapObject, _, Handle<FeedbackVector>>(maybe_vector);
    }
    let vector_slot = FeedbackVector::to_slot(slot as isize);
    rt::object!(ic = KeyedLoadIC::construct(isolate, vector, vector_slot, FeedbackSlotKind::LoadKeyed));
    IC::update_state(ic as *mut IC, DirectHandle::from_handle_js_any(receiver), DirectHandle::from_handle(key));
    return_result_or_failure!(isolate, KeyedLoadIC::load(ic, receiver, key));
}

pub unsafe fn runtime_store_ic_miss(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_store_ic_miss_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_store_ic_miss_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(5, args.length());
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle::from_handle(args.at::<Object>(0));
    let slot = args.tagged_index_value_at(1);
    let maybe_vector = args.at::<HeapObject>(2);
    let receiver = args.at::<JSAny>(3);
    let key = args.at::<Name>(4);
    let vector_slot = FeedbackVector::to_slot(slot as isize);
    // When there is no feedback vector it is OK to use SetNamedStrict as the
    // feedback slot kind because StoreIC::Store deduces strictness from the
    // caller frame rather than the feedback slot kind.
    let mut kind = FeedbackSlotKind::SetNamedStrict;
    let mut vector = Handle::<FeedbackVector>::new();
    if !is_undefined(maybe_vector.deref_heap_object()) {
        rt::dcheck!(is_feedback_vector_heap_object(maybe_vector.deref_heap_object()));
        rt::dcheck!(!vector_slot.is_invalid());
        vector = cast::<FeedbackVector, HeapObject, _, Handle<FeedbackVector>>(maybe_vector);
        kind = FeedbackVector::get_kind(vector.arrow().arrow(), vector_slot);
    }
    // DCHECK(IsSetNamedICKind(kind) || is_define_named_own_ic_kind(kind));
    rt::object!(ic = StoreIC::construct(isolate, vector, vector_slot, kind));
    IC::update_state(
        ic as *mut IC,
        DirectHandle::from_handle_js_any(receiver),
        DirectHandle::<Object>::from_handle_name(key),
    );
    return_result_or_failure!(isolate, StoreIC::store(ic, receiver, key, value, StoreOrigin::Named));
}

/// Shared between DefineNamedOwn and DefineNamedOwnInLiteral. This
/// is fine, since the IC handlers we create are identical - only when using the
/// handler we check whether we're in the "in literal" case or not.
pub unsafe fn runtime_define_named_own_ic_miss(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // Shared between DefineNamedOwn and DefineNamedOwnInLiteral. This
    // is fine, since the IC handlers we create are identical - only when using the
    // handler we check whether we're in the "in literal" case or not.
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_define_named_own_ic_miss_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_define_named_own_ic_miss_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(5, args.length());
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle::from_handle(args.at::<Object>(0));
    let slot = args.tagged_index_value_at(1);
    let maybe_vector = args.at::<HeapObject>(2);
    let receiver = args.at::<JSAny>(3);
    let key = args.at::<Name>(4);
    let vector_slot = FeedbackVector::to_slot(slot as isize);
    // When there is no feedback vector it is OK to use the DefineNamedOwn
    // feedback kind. There _should_ be a vector, though.
    let mut kind = FeedbackSlotKind::DefineNamedOwn;
    let mut vector = Handle::<FeedbackVector>::new();
    if !is_undefined(maybe_vector.deref_heap_object()) {
        rt::dcheck!(is_feedback_vector_heap_object(maybe_vector.deref_heap_object()));
        rt::dcheck!(!vector_slot.is_invalid());
        vector = cast::<FeedbackVector, HeapObject, _, Handle<FeedbackVector>>(maybe_vector);
        kind = FeedbackVector::get_kind(vector.arrow().arrow(), vector_slot);
    }
    rt::dcheck!(is_define_named_own_ic_kind(kind));
    // TODO(v8:12548): refactor define_named_own_ic as a subclass of StoreIC, which
    // can be called here.
    rt::object!(ic = StoreIC::construct(isolate, vector, vector_slot, kind));
    IC::update_state(
        ic as *mut IC,
        DirectHandle::from_handle_js_any(receiver),
        DirectHandle::<Object>::from_handle_name(key),
    );
    return_result_or_failure!(isolate, StoreIC::store(ic, receiver, key, value, StoreOrigin::Named));
}

/// Also usable for both DefineNamedOwn and DefineNamedOwnInLiteral.
pub unsafe fn runtime_define_named_own_ic_slow(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // Also usable for both DefineNamedOwn and DefineNamedOwnInLiteral.
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_define_named_own_ic_slow_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_define_named_own_ic_slow_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    let value = DirectHandle::from_handle(args.at::<Object>(0));
    let object = DirectHandle::from_handle(args.at::<JSAny>(1));
    let key = args.at::<Object>(2);
    // Unlike define_keyed_own_ic, define_named_own_ic doesn't handle private
    // fields and is used for defining data properties in object literals
    // and defining named public class fields.
    // DCHECK(!IsSymbol(*key) || !Cast<Symbol>(*key)->is_any_private_name());
    rt::local!(PropertyKey, lookup_key = PropertyKey::construct::<Object>(isolate, key));
    maybe_return!(
        JSReceiver::create_data_property_js_any(isolate, object, *lookup_key, value, nothing_should_throw()),
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    value.deref_object()
}

pub unsafe fn runtime_store_global_ic_miss(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_store_global_ic_miss_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_store_global_ic_miss_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(4, args.length());
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle::from_handle(args.at::<Object>(0));
    let slot = args.tagged_index_value_at(1);
    let vector = args.at::<FeedbackVector>(2);
    let key = args.at::<Name>(3);
    let vector_slot = FeedbackVector::to_slot(slot as isize);
    let kind = FeedbackVector::get_kind(vector.arrow().arrow(), vector_slot);
    rt::object!(ic = StoreGlobalIC::construct(isolate, vector, vector_slot, kind));
    let global = DirectHandle::from_handle(Isolate::global_object(isolate));
    IC::update_state(
        ic as *mut IC,
        DirectHandle::from_direct_handle_js_global_object(global),
        DirectHandle::<Object>::from_handle_name(key),
    );
    return_result_or_failure!(isolate, StoreGlobalIC::store(ic, key, value));
}

pub unsafe fn runtime_store_global_ic_no_feedback_miss(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_store_global_ic_no_feedback_miss_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_store_global_ic_no_feedback_miss_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle::from_handle(args.at::<Object>(0));
    let key = args.at::<Name>(1);
    // TODO(mythria): Replace StoreGlobalStrict/Sloppy with set_named_property.
    rt::object!(
        ic = StoreGlobalIC::construct(
            isolate,
            Handle::<FeedbackVector>::new(),
            FeedbackSlot::new(),
            FeedbackSlotKind::StoreGlobalStrict
        )
    );
    return_result_or_failure!(isolate, StoreGlobalIC::store(ic, key, value));
}

/// TODO(mythria): Remove Feedback vector and slot. Since they are not used apart
/// from the DCHECK.
pub unsafe fn runtime_store_global_ic_slow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // TODO(mythria): Remove Feedback vector and slot. Since they are not used apart
    // from the DCHECK.
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_store_global_ic_slow_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_store_global_ic_slow_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(5, args.length());
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle::from_handle(args.at::<Object>(0));
    let name = args.at::<String>(4);
    let global = Isolate::global_object(isolate);
    let native_context = DirectHandle::<Context>::from_handle_native_context(Isolate::native_context(isolate));
    let script_contexts =
        DirectHandle::with_object(Context::script_context_table(native_context.arrow().arrow().arrow()), isolate);
    let mut lookup_result = rt::room!(VariableLookupResult);
    if ScriptContextTable::lookup(
        script_contexts.arrow().arrow().arrow(),
        DirectHandle::from_handle(name),
        &raw mut lookup_result,
    ) {
        let script_context = DirectHandle::with_object(
            ScriptContextTable::get(script_contexts.arrow().arrow().arrow(), lookup_result.context_index),
            isolate,
        );
        if is_immutable_lexical_variable_mode(lookup_result.mode) {
            throw_new_error_return_failure!(isolate, new_type_error(MessageTemplate::ConstAssign));
        }
        if Context::is_element_tdz_hole(script_context.arrow().arrow().arrow(), lookup_result.slot_index) {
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
            nothing_should_throw()
        )
    );
}

pub unsafe fn runtime_keyed_store_ic_miss(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_keyed_store_ic_miss_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_keyed_store_ic_miss_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(5, args.length());
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle::from_handle(args.at::<Object>(0));
    let maybe_vector = args.at::<HeapObject>(2);
    let receiver = args.at::<JSAny>(3);
    let key = args.at::<Object>(4);
    let mut vector_slot = FeedbackSlot::new();
    // When the feedback vector is not valid the slot can only be of type
    // StoreKeyed. Storing in array literals falls back to
    // StoreInArrayLiterIC_Miss. This function is also used from store handlers
    // installed in feedback vectors. In such cases, we need to get the kind from
    // feedback vector slot since the handlers are used for both for StoreKeyed
    // and store_in_array_literal kinds.
    let mut kind = FeedbackSlotKind::SetKeyedStrict;
    let mut vector = Handle::<FeedbackVector>::new();
    if !is_undefined(maybe_vector.deref_heap_object()) {
        rt::dcheck!(is_feedback_vector_heap_object(maybe_vector.deref_heap_object()));
        vector = cast::<FeedbackVector, HeapObject, _, Handle<FeedbackVector>>(maybe_vector);
        let slot = args.tagged_index_value_at(1);
        vector_slot = FeedbackVector::to_slot(slot as isize);
        kind = FeedbackVector::get_kind(vector.arrow().arrow(), vector_slot);
    }
    // The elements store stubs miss into this function, but they are shared by
    // different ICs.
    // TODO(v8:12548): refactor define_keyed_own_ic as a subclass of KeyedStoreIC,
    // which can be called here.
    if is_keyed_store_ic_kind(kind) || is_define_keyed_own_ic_kind(kind) {
        rt::object!(ic = KeyedStoreIC::construct(isolate, vector, vector_slot, kind));
        IC::update_state(ic as *mut IC, DirectHandle::from_handle_js_any(receiver), DirectHandle::from_handle(key));
        return_result_or_failure!(isolate, KeyedStoreIC::store(ic, receiver, key, value));
    } else {
        rt::dcheck!(is_store_in_array_literal_ic_kind(kind));
        // DCHECK(is_js_array(*receiver));
        rt::dcheck!(is_number(key.deref_object()));
        rt::object!(ic = StoreInArrayLiteralIC::construct(isolate, vector, vector_slot));
        IC::update_state(ic as *mut IC, DirectHandle::from_handle_js_any(receiver), DirectHandle::from_handle(key));
        return_result_or_failure!(
            isolate,
            StoreInArrayLiteralIC::store(
                ic,
                DirectHandle::from_handle(cast::<JSArray, JSAny, _, Handle<JSArray>>(receiver)),
                key,
                value
            )
        );
    }
}

pub unsafe fn runtime_define_keyed_own_ic_miss(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_define_keyed_own_ic_miss_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_define_keyed_own_ic_miss_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(5, args.length());
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle::from_handle(args.at::<Object>(0));
    let slot = args.tagged_index_value_at(1);
    let maybe_vector = args.at::<HeapObject>(2);
    let receiver = args.at::<JSAny>(3);
    let key = args.at::<Object>(4);
    let vector_slot = FeedbackVector::to_slot(slot as isize);
    let mut kind = FeedbackSlotKind::DefineKeyedOwn;
    let mut vector = Handle::<FeedbackVector>::new();
    if !is_undefined(maybe_vector.deref_heap_object()) {
        rt::dcheck!(is_feedback_vector_heap_object(maybe_vector.deref_heap_object()));
        vector = cast::<FeedbackVector, HeapObject, _, Handle<FeedbackVector>>(maybe_vector);
        kind = FeedbackVector::get_kind(vector.arrow().arrow(), vector_slot);
        rt::dcheck!(is_define_keyed_own_ic_kind(kind));
    }
    // TODO(v8:12548): refactor define_keyed_own_ic as a subclass of KeyedStoreIC,
    // which can be called here.
    rt::object!(ic = KeyedStoreIC::construct(isolate, vector, vector_slot, kind));
    IC::update_state(ic as *mut IC, DirectHandle::from_handle_js_any(receiver), DirectHandle::from_handle(key));
    return_result_or_failure!(isolate, KeyedStoreIC::store(ic, receiver, key, value));
}

pub unsafe fn runtime_store_in_array_literal_ic_miss(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_store_in_array_literal_ic_miss_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_store_in_array_literal_ic_miss_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(5, args.length());
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle::from_handle(args.at::<Object>(0));
    let slot = args.tagged_index_value_at(1);
    let maybe_vector = args.at::<HeapObject>(2);
    let receiver = DirectHandle::from_handle(args.at::<JSAny>(3));
    let key = args.at::<Object>(4);
    let mut vector = Handle::<FeedbackVector>::new();
    if !is_undefined(maybe_vector.deref_heap_object()) {
        rt::dcheck!(is_feedback_vector_heap_object(maybe_vector.deref_heap_object()));
        vector = cast::<FeedbackVector, HeapObject, _, Handle<FeedbackVector>>(maybe_vector);
    }
    // DCHECK(is_js_array(*receiver));
    rt::dcheck!(is_number(key.deref_object()));
    let vector_slot = FeedbackVector::to_slot(slot as isize);
    rt::object!(ic = StoreInArrayLiteralIC::construct(isolate, vector, vector_slot));
    return_result_or_failure!(
        isolate,
        StoreInArrayLiteralIC::store(ic, cast::<JSArray, JSAny, _, _>(receiver), key, value)
    );
}

pub unsafe fn runtime_keyed_store_ic_slow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_keyed_store_ic_slow_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_keyed_store_ic_slow_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle::from_handle(args.at::<Object>(0));
    let object = DirectHandle::from_handle(args.at::<JSAny>(1));
    let key = DirectHandle::from_handle(args.at::<Object>(2));
    return_result_or_failure!(
        isolate,
        Runtime::set_object_property(isolate, object, key, value, StoreOrigin::MaybeKeyed, nothing_should_throw())
    );
}

pub unsafe fn runtime_define_keyed_own_ic_slow(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_define_keyed_own_ic_slow_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_define_keyed_own_ic_slow_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle::from_handle(args.at::<Object>(0));
    let object = DirectHandle::from_handle(args.at::<JSAny>(1));
    let key = DirectHandle::from_handle(args.at::<Object>(2));
    return_result_or_failure!(
        isolate,
        Runtime::define_object_own_property(isolate, object, key, value, StoreOrigin::Named)
    );
}

pub unsafe fn runtime_store_in_array_literal_ic_slow(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_store_in_array_literal_ic_slow_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_store_in_array_literal_ic_slow_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle::from_handle(args.at::<Object>(0));
    let array = DirectHandle::from_handle(args.at::<Object>(1));
    let index = args.at::<Object>(2);
    return_result_or_failure!(isolate, store_own_element(isolate, cast::<JSArray, Object, _, _>(array), index, value));
}

pub unsafe fn runtime_elements_transition_and_store_ic_miss(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_elements_transition_and_store_ic_miss_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_elements_transition_and_store_ic_miss_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(6, args.length());
    // Runtime functions don't follow the IC's calling convention.
    let object = DirectHandle::from_handle(args.at::<JSAny>(0));
    let key = args.at::<Object>(1);
    let value = DirectHandle::from_handle(args.at::<Object>(2));
    let map = DirectHandle::from_handle(args.at::<Map>(3));
    let slot = args.tagged_index_value_at(4);
    let vector = DirectHandle::from_handle(args.at::<FeedbackVector>(5));
    let vector_slot = FeedbackVector::to_slot(slot as isize);
    let kind = FeedbackVector::get_kind(vector.arrow().arrow().arrow(), vector_slot);
    if is_js_object(object.deref_2().base) {
        JSObject::transition_elements_kind(
            isolate,
            cast::<JSObject, JSAny, _, _>(object),
            Map::elements_kind(map.arrow().arrow().arrow()),
        );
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
                    nothing_should_throw(),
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
    isolate: *mut Isolate,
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
    let elements_kind = Map::elements_kind(map.arrow().arrow().arrow());
    if !is_smi_or_object_elements_kind(elements_kind) && !is_any_nonextensible_elements_kind(elements_kind) {
        return FastCloneObjectMode::NotSupported;
    }
    if !Map::only_has_simple_properties(map.arrow().arrow().arrow()) {
        return FastCloneObjectMode::NotSupported;
    }
    // TODO(olivf): Think about cases where cross-context copies are safe.
    if !Map::belongs_to_same_native_context_as(map.arrow().arrow().arrow(), Isolate::context(isolate)) {
        return FastCloneObjectMode::NotSupported;
    }
    FastCloneObjectMode::MaybeSupported
}

pub unsafe fn get_clone_mode_for_map(
    map: DirectHandle<Map>,
    null_proto_literal: bool,
    isolate: *mut Isolate,
) -> FastCloneObjectMode {
    let pre_check = get_clone_mode_for_map_pre_check(map, null_proto_literal, isolate);
    if !matches!(pre_check, FastCloneObjectMode::MaybeSupported) {
        return pre_check;
    }
    // The clone must always start from an object literal map, it must be an
    // instance of the object function, have the default prototype and not be a
    // prototype itself. Only if the source map fits that criterion we can
    // directly use it as the target map.
    let mut mode: FastCloneObjectMode = if Map::instance_type(map.arrow().arrow().arrow())
        == instance_types::JS_OBJECT_TYPE
        && !is_any_nonextensible_elements_kind(Map::elements_kind(map.arrow().arrow().arrow()))
        && Map::get_constructor(map.arrow().arrow().arrow())
            .base
            .eq(Isolate::object_function(isolate).deref().base.base)
        && Map::prototype(map.arrow().arrow().arrow())
            .base
            .base
            .eq(Isolate::object_function_prototype(isolate).deref().base.base)
        && !Map::is_prototype_map(map.arrow().arrow().arrow())
    {
        FastCloneObjectMode::IdenticalMap
    } else {
        FastCloneObjectMode::DifferentMap
    };
    if null_proto_literal || is_null(Map::prototype(map.arrow().arrow().arrow()).base) {
        mode = FastCloneObjectMode::DifferentMap;
    }
    let descriptors = Map::instance_descriptors(map.arrow().arrow().arrow());
    let mut range = Map::iterate_own_descriptors(map.arrow().arrow().arrow());
    let mut begin = InternalIndexRange::begin(&raw mut range);
    let end = InternalIndexRange::end(&raw mut range);
    while begin.ne(end) {
        let i = InternalIndex::deref(&raw mut begin);
        let details = DescriptorArray::get_details(descriptors.arrow(), i);
        let key = DescriptorArray::get_key(descriptors.arrow(), i);
        if !matches!(details.kind(), PropertyKind::Data)
            || !details.is_enumerable()
            || Name::is_any_private_name(key.arrow())
        {
            return FastCloneObjectMode::NotSupported;
        }
        if !details.is_configurable() || details.is_read_only() {
            mode = FastCloneObjectMode::DifferentMap;
        }
        InternalIndex::inc(&raw mut begin);
    }
    // DCHECK_IMPLIES(mode == FastCloneObjectMode::IdenticalMap, !map->is_prototype_map());
    mode
}

pub unsafe fn can_cache_clone_target_map_transition(
    source_map: DirectHandle<Map>,
    mut target_map: optional<DirectHandle<Map>>,
    null_proto_literal: bool,
    isolate: *mut Isolate,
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
        || Map::is_deprecated(source_map.arrow().arrow().arrow())
        || Map::is_prototype_map(source_map.arrow().arrow().arrow())
    {
        return false;
    }
    if !target_map.to_bool() {
        return true;
    }
    check!(
        !HeapLayout::in_read_only_space((*optional::deref_mut(&raw mut target_map)).deref().base),
        c"!HeapLayout::InReadOnlySpace(**target_map)"
    );
    !Map::is_deprecated((*optional::deref_mut(&raw mut target_map)).arrow().arrow().arrow())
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
    isolate: *mut Isolate,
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
    if Map::instance_type(source_map.arrow().arrow().arrow()) != instance_types::JS_OBJECT_TYPE
        || Map::instance_type(target_map.arrow().arrow().arrow()) != instance_types::JS_OBJECT_TYPE
        || !Map::only_has_simple_properties(target_map.arrow().arrow().arrow())
        || !Map::has_fast_elements(target_map.arrow().arrow().arrow())
    {
        return false;
    }
    if !override_map.is_null() {
        // No cross-context object reuse.
        if HeapObject::map(target_map.arrow().arrow().arrow() as *const HeapObject).base.base.ne(HeapObject::map(
            override_map.arrow().arrow().arrow() as *const HeapObject,
        )
        .base
        .base)
        {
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
        if Map::instance_size(override_map.arrow().arrow().arrow())
            != Map::instance_size(target_map.arrow().arrow().arrow())
            || Map::get_in_object_properties_start_in_words(override_map.arrow().arrow().arrow())
                != Map::get_in_object_properties_start_in_words(target_map.arrow().arrow().arrow())
        {
            return false;
        }
    }
    // There are no transitions between prototype maps.
    if Map::is_prototype_map(source_map.arrow().arrow().arrow())
        || Map::is_prototype_map(target_map.arrow().arrow().arrow())
    {
        return false;
    }
    // Exclude edge-cases like not copying a __proto__ property.
    if Map::number_of_own_descriptors(source_map.arrow().arrow().arrow())
        != Map::number_of_own_descriptors(target_map.arrow().arrow().arrow())
    {
        return false;
    }
    // Check that the source inobject properties fit into the target.
    let source_used_inobj_properties = Map::get_in_object_properties(source_map.arrow().arrow().arrow())
        .wrapping_sub(Map::unused_in_object_properties(source_map.arrow().arrow().arrow()));
    let target_used_inobj_properties = Map::get_in_object_properties(target_map.arrow().arrow().arrow())
        .wrapping_sub(Map::unused_in_object_properties(target_map.arrow().arrow().arrow()));
    if source_used_inobj_properties != target_used_inobj_properties {
        return false;
    }
    // The properties backing store must be of the same size as the clone ic again
    // blindly copies it.
    if Map::has_out_of_object_properties(source_map.arrow().arrow().arrow())
        != Map::has_out_of_object_properties(target_map.arrow().arrow().arrow())
        || (Map::has_out_of_object_properties(target_map.arrow().arrow().arrow())
            && Map::unused_property_fields(source_map.arrow().arrow().arrow())
                != Map::unused_property_fields(target_map.arrow().arrow().arrow()))
    {
        return false;
    }
    let descriptors = Map::instance_descriptors(source_map.arrow().arrow().arrow());
    let target_descriptors = Map::instance_descriptors(target_map.arrow().arrow().arrow());
    let mut range = Map::iterate_own_descriptors(target_map.arrow().arrow().arrow());
    let mut begin = InternalIndexRange::begin(&raw mut range);
    let end = InternalIndexRange::end(&raw mut range);
    while begin.ne(end) {
        let i = InternalIndex::deref(&raw mut begin);
        if DescriptorArray::get_key(descriptors.arrow(), i).base.base.ne(DescriptorArray::get_key(
            target_descriptors.arrow(),
            i,
        )
        .base
        .base)
        {
            return false;
        }
        let details = DescriptorArray::get_details(descriptors.arrow(), i);
        let target_details = DescriptorArray::get_details(target_descriptors.arrow(), i);
        rt::dcheck!(matches!(details.kind(), PropertyKind::Data));
        rt::dcheck!(matches!(target_details.kind(), PropertyKind::Data));
        let type_ = DescriptorArray::get_field_type(descriptors.arrow(), i);
        let target_type = DescriptorArray::get_field_type(target_descriptors.arrow(), i);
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
        let prototype_transition_is_shortcutted = Map::prototype(source_map.arrow().arrow().arrow())
            .base
            .base
            .ne(Map::prototype(target_map.arrow().arrow().arrow()).base.base);
        if !prototype_transition_is_shortcutted
            && can_cache_clone_target_map_transition(
                source_map,
                optional::from_value_ref(target_map),
                null_proto_literal,
                isolate,
            )
        {
            if !Representation::fits_into(&details.representation(), target_details.representation())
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
        InternalIndex::inc(&raw mut begin);
    }
    true
}

pub unsafe fn clone_object_slow_path(
    isolate: *mut Isolate,
    source: DirectHandle<Object>,
    flags: i32,
) -> MaybeDirectHandle<JSObject> {
    let new_object: DirectHandle<JSObject> = if (flags & ObjectLiteral::HAS_NULL_PROTOTYPE as i32) != 0 {
        DirectHandle::from_handle(Factory::new_js_object_with_null_proto(Isolate::factory(isolate)))
    } else if is_js_object(source.deref_object())
        && Map::only_has_simple_properties(
            HeapObject::map(
                cast::<JSObject, Object, _, Tagged<JSObject>>(source.deref_object()).arrow() as *const HeapObject
            )
            .arrow(),
        )
    {
        let source_map = HeapObject::map(
            cast::<JSObject, Object, _, Tagged<JSObject>>(source.deref_object()).arrow() as *const HeapObject
        );
        // TODO(olivf, chrome:1204540) It might be interesting to pick a map with
        // more properties, depending how many properties are added by the
        // surrounding literal.
        let properties = Map::get_in_object_properties(source_map.arrow())
            .wrapping_sub(Map::unused_in_object_properties(source_map.arrow()));
        let map = DirectHandle::from_handle(Factory::object_literal_map_from_cache(
            Isolate::factory(isolate),
            DirectHandle::from_handle(Isolate::native_context(isolate)),
            properties,
        ));
        DirectHandle::from_handle(Factory::new_fast_or_slow_js_object_from_map(Isolate::factory(isolate), map))
    } else {
        let constructor = DirectHandle::with_object(
            Context::object_function(Isolate::native_context(isolate).arrow().arrow() as *const Context),
            isolate,
        );
        DirectHandle::from_handle(Factory::new_js_object(
            Isolate::factory(isolate),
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

pub unsafe fn runtime_clone_object_ic_slow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_clone_object_ic_slow_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_clone_object_ic_slow_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let source = DirectHandle::from_handle(args.at::<Object>(0));
    let flags = args.smi_value_at(1);
    return_result_or_failure!(isolate, clone_object_slow_path(isolate, source, flags), JSObject);
}

pub unsafe fn get_clone_target_map_clone_object(
    isolate: *mut Isolate,
    source_map: DirectHandle<Map>,
    override_map: DirectHandle<Map>,
) -> TaggedObject {
    if !V8_FLAGS.clone_object_sidestep_transitions.to_value() {
        return TaggedObject::from_tagged_impl(SideStepTransition::EMPTY.base);
    }
    // Ensure we can follow the sidestep transition NativeContext-wise.
    if !Map::belongs_to_same_native_context_as(source_map.arrow().arrow().arrow(), Isolate::context(isolate)) {
        return TaggedObject::from_tagged_impl(SideStepTransition::EMPTY.base);
    }
    let mut result = TaggedObject::from_tagged_impl(SideStepTransition::EMPTY.base);
    let mut transitions = TransitionsAccessor::new(isolate, source_map.deref(), false);
    if TransitionsAccessor::has_side_step_transitions(&raw mut transitions) {
        result =
            TransitionsAccessor::get_side_step_transition(&raw mut transitions, SideStepTransitionKind::CloneObject);
        if result.base.is_heap_object_strong() {
            // Exclude deprecated maps.
            let map = cast::<Map, HeapObject, _, Tagged<Map>>(result.base.get_heap_object_strong());
            let is_valid = !Map::is_deprecated(map.arrow());
            // In the case of object assign we need to check the prototype validity
            // cell on the override map. If the override map changed we cannot assume
            // that it is correct to set all properties without any getter/setter in
            // the prototype chain interfering.
            if is_valid {
                if result.base.is_heap_object_strong() {
                    let _cmp = cmp_eq_impl_fast_clone_object_mode(
                        get_clone_mode_for_map_pre_check(source_map, false, isolate),
                        FastCloneObjectMode::MaybeSupported,
                    );
                    rt::check!(_cmp, v8_fatal, c"GetCloneModeForMapPreCheck(source_map, false, isolate) == FastCloneObjectMode::kMaybeSupported");
                }
            } else {
                TaggedObject::assign(&raw mut result, SideStepTransition::EMPTY.base);
            }
        }
    }
    result
}

pub unsafe fn get_clone_target_map_object_assign(
    isolate: *mut Isolate,
    source_map: DirectHandle<Map>,
    override_map: DirectHandle<Map>,
) -> TaggedObject {
    if !V8_FLAGS.clone_object_sidestep_transitions.to_value() {
        return TaggedObject::from_tagged_impl(SideStepTransition::EMPTY.base);
    }
    // Ensure we can follow the sidestep transition NativeContext-wise.
    if !Map::belongs_to_same_native_context_as(source_map.arrow().arrow().arrow(), Isolate::context(isolate)) {
        return TaggedObject::from_tagged_impl(SideStepTransition::EMPTY.base);
    }
    let mut result = TaggedObject::from_tagged_impl(SideStepTransition::EMPTY.base);
    let mut transitions = TransitionsAccessor::new(isolate, source_map.deref(), false);
    if TransitionsAccessor::has_side_step_transitions(&raw mut transitions) {
        result =
            TransitionsAccessor::get_side_step_transition(&raw mut transitions, SideStepTransitionKind::ObjectAssign);
        if result.base.is_heap_object_strong() {
            // Exclude deprecated maps.
            let map = cast::<Map, HeapObject, _, Tagged<Map>>(result.base.get_heap_object_strong());
            let mut is_valid = !Map::is_deprecated(map.arrow());
            // In the case of object assign we need to check the prototype validity
            // cell on the override map. If the override map changed we cannot assume
            // that it is correct to set all properties without any getter/setter in
            // the prototype chain interfering.
            if is_valid {
                // DCHECK_EQ(*override_map, isolate->object_function()->initial_map());
                let validity_cell = TransitionsAccessor::get_side_step_transition(
                    &raw mut transitions,
                    SideStepTransitionKind::ObjectAssignValidityCell,
                );
                is_valid = validity_cell.base.is_heap_object_strong()
                    && Cell::maybe_value(cast::<Cell, Object, _, Tagged<Cell>>(validity_cell).arrow())
                        .base
                        .ne(Map::PROTOTYPE_CHAIN_INVALID.base);
            }
            if is_valid {
                if result.base.is_heap_object_strong() {
                    let _cmp = cmp_eq_impl_fast_clone_object_mode(
                        get_clone_mode_for_map_pre_check(source_map, false, isolate),
                        FastCloneObjectMode::MaybeSupported,
                    );
                    rt::check!(_cmp, v8_fatal, c"GetCloneModeForMapPreCheck(source_map, false, isolate) == FastCloneObjectMode::kMaybeSupported");
                }
            } else {
                TaggedObject::assign(&raw mut result, SideStepTransition::EMPTY.base);
            }
        }
    }
    result
}

pub unsafe fn set_clone_target_map_clone_object(
    isolate: *mut Isolate,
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
    let mut transitions = TransitionsAccessor::new(isolate, source_map.deref(), false);
    TransitionsAccessor::set_side_step_transition(
        &raw mut transitions,
        SideStepTransitionKind::CloneObject,
        TaggedObject::from_tagged_impl(new_target_map.deref().base.base),
    );
    // DCHECK_EQ(get_clone_target_map<kind>(isolate, source_map, override_map), *new_target_map);
}

pub unsafe fn set_clone_target_map_object_assign(
    isolate: *mut Isolate,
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
    let validity_cell = DirectHandle::from_handle(cast::<Cell, Union<Smi, Cell>, _, Handle<Cell>>(
        Map::get_or_create_prototype_chain_validity_cell(override_map, isolate, ptr::null_mut()),
    ));
    TransitionsAccessor::ensure_has_side_step_transitions(isolate, source_map);
    let mut transitions = TransitionsAccessor::new(isolate, source_map.deref(), false);
    TransitionsAccessor::set_side_step_transition(
        &raw mut transitions,
        SideStepTransitionKind::ObjectAssign,
        TaggedObject::from_tagged_impl(new_target_map.deref().base.base),
    );
    TransitionsAccessor::set_side_step_transition(
        &raw mut transitions,
        SideStepTransitionKind::ObjectAssignValidityCell,
        TaggedObject::from_tagged_impl(validity_cell.deref().base.base),
    );
    // DCHECK_EQ(get_clone_target_map<kind>(isolate, source_map, override_map), *new_target_map);
}

pub unsafe fn set_clone_target_map_unsupported<const KIND: u32>(
    isolate: *mut Isolate,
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
    TransitionsAccessor::set_side_step_transition(
        &mut TransitionsAccessor::new(isolate, source_map.deref(), false),
        SideStepTransitionKind::from_raw(KIND),
        TaggedObject::from_tagged_impl(SideStepTransition::UNREACHABLE.base),
    );
    // DCHECK_EQ(get_clone_target_map<kind>(isolate, source_map, override_map), SideStepTransition::UNREACHABLE);
}

pub unsafe fn runtime_clone_object_ic_miss(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_clone_object_ic_miss_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_clone_object_ic_miss_impl(args: RuntimeArguments, mut isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(4, args.length());
    let source = DirectHandle::from_handle(args.at::<Object>(0));
    let flags = args.smi_value_at(1);
    if !migrate_deprecated(isolate, source) {
        let maybe_vector = args.at::<HeapObject>(3);
        let mut nexus = OptionalFeedbackNexus::new();
        if is_feedback_vector_heap_object(maybe_vector.deref_heap_object()) {
            let index = args.tagged_index_value_at(2);
            let mut slot = FeedbackVector::to_slot(index as isize);
            OptionalFeedbackNexus::emplace_isolate_ptr_ref(
                &raw mut nexus,
                &raw mut isolate,
                &mut cast::<FeedbackVector, HeapObject, _, Handle<FeedbackVector>>(maybe_vector),
                &raw mut slot,
            );
        }
        if !is_smi_object(source.deref_object())
            && (!OptionalFeedbackNexus::to_bool_3(&raw const nexus)
                || !FeedbackNexus::is_megamorphic(OptionalFeedbackNexus::arrow_mut_feedback_nexus(&raw mut nexus)))
        {
            let null_proto_literal = (flags & ObjectLiteral::HAS_NULL_PROTOTYPE as i32) != 0;
            let source_map = Handle::with_object(
                HeapObject::map(
                    cast::<HeapObject, Object, _, DirectHandle<HeapObject>>(source).arrow().arrow_heap_object().arrow(),
                ),
                isolate,
            );
            // In case we are still slack tracking let's defer a decision. The fast
            // case does not support it.
            if !Map::is_inobject_slack_tracking_in_progress(source_map.arrow().arrow()) {
                let update_nexus = {
                    let nexus = &raw mut nexus;
                    move |target_map: Handle<Object>| {
                        if !OptionalFeedbackNexus::to_bool_3(nexus) {
                            return;
                        }
                        FeedbackNexus::configure_clone_object(
                            OptionalFeedbackNexus::arrow_mut_feedback_nexus(nexus),
                            DirectHandle::from_handle(source_map),
                            &MaybeObjectHandle::with_object(target_map),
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
                    if maybe_target.base.eq(SideStepTransition::UNREACHABLE.base) {
                        unsupported = true;
                    } else if maybe_target.base.ne(SideStepTransition::EMPTY.base) {
                        let target = handle::<Map, Tagged<Map>>(
                            cast::<Map, HeapObject, _, Tagged<Map>>(maybe_target.base.get_heap_object_strong()),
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
                    let isolate = &raw const isolate;
                    move |target_map: Handle<Map>| {
                        update_nexus(Handle::<Object>::from_handle(target_map));
                        if can_cache_clone_target_map_transition(
                            DirectHandle::from_handle(source_map),
                            optional::from_value_3::<_, Map>(target_map),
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
                        update_nexus(Handle::<Object>::from_handle(handle::<Smi, TaggedSmi>(Smi::zero(), isolate)));
                        let mut result = DirectHandle::<JSObject>::new();
                        let isolate_2 = isolate;
                        if !clone_object_slow_path(isolate, source, flags).to(&raw mut result) {
                            rt::dcheck!(Isolate::has_exception(isolate_2));
                            return TaggedObject::from_tagged_impl(
                                ReadOnlyRoots::from_isolate(isolate_2).exception().base.base.base,
                            );
                        }
                        rt::dcheck!(!Isolate::has_exception(isolate_2));
                        return TaggedObject::from_tagged_impl(result.deref().base.base);
                    }
                    FastCloneObjectMode::DifferentMap => {
                        let mut res = DirectHandle::<Object>::new();
                        let isolate_2 = isolate;
                        if !clone_object_slow_path(isolate, source, flags).to_object(&raw mut res) {
                            // DCHECK((isolate)->has_exception());
                            return TaggedObject::from_tagged_impl(
                                ReadOnlyRoots::from_isolate(isolate_2).exception().base.base.base,
                            );
                        }
                        let result_map = Handle::with_object(
                            HeapObject::map(
                                cast::<HeapObject, Object, _, DirectHandle<HeapObject>>(res)
                                    .arrow()
                                    .arrow_heap_object()
                                    .arrow(),
                            ),
                            isolate,
                        );
                        if Map::is_inobject_slack_tracking_in_progress(result_map.arrow().arrow()) {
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
                                optional::new(),
                                null_proto_literal,
                                isolate,
                            ) {
                                set_clone_target_map_unsupported::<{ SideStepTransitionKind::CloneObject as u32 }>(
                                    isolate,
                                    DirectHandle::from_handle(source_map),
                                    DirectHandle::new(),
                                );
                            }
                            if OptionalFeedbackNexus::to_bool_3(&raw const nexus) {
                                FeedbackNexus::configure_megamorphic(OptionalFeedbackNexus::arrow_mut_feedback_nexus(
                                    &raw mut nexus,
                                ));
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
                if OptionalFeedbackNexus::to_bool_3(&raw const nexus) {
                    FeedbackNexus::configure_megamorphic(OptionalFeedbackNexus::arrow_mut_feedback_nexus(
                        &raw mut nexus,
                    ));
                }
            }
        }
    }
    let mut result = DirectHandle::<JSObject>::new();
    let isolate_2 = isolate;
    if !clone_object_slow_path(isolate, source, flags).to(&raw mut result) {
        // DCHECK(__isolate__->has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate_2).exception().base.base.base);
    }
    // DCHECK(!__isolate__->has_exception());
    return TaggedObject::from_tagged_impl(result.deref().base.base);
}

pub unsafe fn runtime_store_callback_property(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_store_callback_property_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_store_callback_property_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let receiver = DirectHandle::from_handle(args.at::<JSObject>(0));
    let holder = DirectHandle::from_handle(args.at::<JSObject>(1));
    let info = DirectHandle::from_handle(args.at::<AccessorInfo>(2));
    let name = DirectHandle::from_handle(args.at::<Name>(3));
    let value = DirectHandle::from_handle(args.at::<Object>(4));
    let _scope = rt::scoped(HandleScope::new(isolate));
    let should_throw = nothing_should_throw();
    rt::object!(
        arguments = PropertyCallbackArguments::construct_with_should_throw(isolate, holder.deref(), should_throw)
    );
    let result = PropertyCallbackArguments::call_accessor_setter(arguments, isolate, info, name, value);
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
    isolate: *mut Isolate,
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
    let mut keys = DirectHandle::<FixedArray>::new();
    let res = KeyAccumulator::get_keys_isolate(
        isolate,
        source,
        KeyCollectionMode::OwnOnly,
        ONLY_ENUMERABLE,
        GetKeysConversion::KeepNumbers,
        false,
        false,
    );
    check!(res.to_handle_direct_handle(&raw mut keys), c"res.ToHandle(&keys)");
    let keys_len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
        keys.arrow().arrow().arrow() as *const FixedArrayBase
    ));
    for i in 0..keys_len {
        let next_key = Handle::<Object>::with_object_object(
            <TaggedArrayBase<FixedArray, Object>>::get(
                keys.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i,
            ),
            isolate,
        );
        rt::local!(PropertyKey, key = PropertyKey::construct::<Object>(isolate, next_key));
        rt::local!(
            it = LookupIterator::construct_with_key(
                isolate,
                DirectHandle::<JSAny>::from_direct_handle_js_receiver(target),
                *key,
                LookupIteratorConfiguration::DEFAULT
            )
        );
        match LookupIterator::state(it) {
            LookupIteratorState::NOT_FOUND => {}
            LookupIteratorState::DATA => {
                if (LookupIterator::property_attributes(it) & READ_ONLY) as i32 != 0 {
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
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // Returns one of:
    // * A map to be used with fast_clone_js_object
    // * Undefined if fast cloning is not possible
    // * True if assignment must be skipped (i.e., the runtime already did it)
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_object_assign_try_fastcase_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_object_assign_try_fastcase_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let source = cast::<JSReceiver, Object, _, Handle<JSReceiver>>(args.at::<Object>(0));
    let target = cast::<JSReceiver, Object, _, Handle<JSReceiver>>(args.at::<Object>(1));
    // DCHECK(is_js_object(*source));
    // DCHECK(is_js_object(*target));
    let source_map = handle::<Map, Tagged<Map>>(HeapObject::map(source.arrow().arrow() as *const HeapObject), isolate);
    let target_map = handle::<Map, Tagged<Map>>(HeapObject::map(target.arrow().arrow() as *const HeapObject), isolate);
    // DCHECK_EQ(target_map->number_of_own_descriptors(), 0);
    // DCHECK(!source_map->is_dictionary_map());
    // DCHECK(!target_map->is_dictionary_map());
    // DCHECK(!source_map->is_deprecated());
    // DCHECK(!target_map->is_deprecated());
    // DCHECK(target_map->is_extensible());
    // DCHECK(!IsUndefined(*source) && !IsNull(*source));
    // DCHECK(source_map->belongs_to_same_native_context_as(isolate->context()));
    let roots = ReadOnlyRoots::from_isolate(isolate);
    let maybe_clone_target = get_clone_target_map_object_assign(
        isolate,
        DirectHandle::from_handle(source_map),
        DirectHandle::from_handle(target_map),
    );
    if maybe_clone_target.base.eq(SideStepTransition::UNREACHABLE.base) {
        return TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base);
    } else if maybe_clone_target.base.ne(SideStepTransition::EMPTY.base) {
        return TaggedObject::from_tagged_impl(
            cast::<Map, HeapObject, _, Tagged<Map>>(maybe_clone_target.base.get_heap_object_strong()).base.base,
        );
    }
    let update_cache = move |clone_target_map: Handle<Map>| {
        if can_cache_clone_target_map_transition(
            DirectHandle::from_handle(source_map),
            optional::from_value_3::<_, Map>(clone_target_map),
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
        if can_cache_clone_target_map_transition(DirectHandle::from_handle(source_map), optional::new(), false, isolate)
        {
            set_clone_target_map_unsupported::<{ SideStepTransitionKind::ObjectAssign as u32 }>(
                isolate,
                DirectHandle::from_handle(source_map),
                DirectHandle::from_handle(target_map),
            );
        }
    };
    // In case we are still slack tracking let's defer a decision. The fast case
    // does not support it.
    if Map::is_inobject_slack_tracking_in_progress(source_map.arrow().arrow())
        || Map::is_inobject_slack_tracking_in_progress(target_map.arrow().arrow())
    {
        return TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base);
    }
    if maybe_can_clone_object_for_object_assign(
        DirectHandle::from_handle(source),
        DirectHandle::from_handle(source_map),
        DirectHandle::from_handle(target),
        isolate,
    ) {
        check!(
            Map::only_has_simple_properties(HeapObject::map(target.arrow().arrow() as *const HeapObject).arrow()),
            c"target->map()->OnlyHasSimpleProperties()"
        );
        JSReceiver::set_or_copy_data_properties(
            isolate,
            DirectHandle::from_handle(target),
            DirectHandle::from_handle_js_receiver(source),
            PropertiesEnumerationMode::EnumerationOrder,
            Vector::new(),
            true,
        );
        // DCHECK(res.from_just());
        let clone_target_map =
            handle::<Map, Tagged<Map>>(HeapObject::map(target.arrow().arrow() as *const HeapObject), isolate);
        if Map::is_inobject_slack_tracking_in_progress(clone_target_map.arrow().arrow()) {
            return TaggedObject::from_tagged_impl(roots.true_value().base.base.base);
        }
        if can_fast_clone_object_to_object_literal(
            DirectHandle::from_handle(source_map),
            DirectHandle::from_handle(clone_target_map),
            DirectHandle::from_handle(target_map),
            false,
            isolate,
        ) {
            check!(
                Map::only_has_simple_properties(HeapObject::map(target.arrow().arrow() as *const HeapObject).arrow()),
                c"target->map()->OnlyHasSimpleProperties()"
            );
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
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // Loads a property with an interceptor performing post interceptor
    // lookup if interceptor failed.
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_load_property_past_interceptor_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_load_property_past_interceptor_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(6, args.length());
    let name = DirectHandle::from_handle(args.at::<Name>(0));
    let receiver = DirectHandle::from_handle(args.at::<JSAny>(1));
    let holder = DirectHandle::from_handle(args.at::<JSObject>(2));
    let interceptor = DirectHandle::from_handle(args.at::<InterceptorInfo>(3));
    // If the interceptor hasn't handled the store request then
    //  - for non-masking interceptor the lookup is over,
    //  - for masking interceptor the store lookup needs to be proceed past the
    //    interceptor.
    if !InterceptorInfo::non_masking(interceptor.arrow().arrow().arrow()) {
        rt::local!(
            it = LookupIterator::construct_with_lookup_start_object(
                isolate,
                receiver,
                name,
                DirectHandle::<JSAny>::from_direct_handle_js_object(holder),
                LookupIteratorConfiguration::DEFAULT
            )
        );
        // Skip any lookup work until we hit the interceptor.
        while !matches!(LookupIterator::state(it), LookupIteratorState::INTERCEPTOR) {
            rt::dcheck!(
                !matches!(LookupIterator::state(it), LookupIteratorState::ACCESS_CHECK)
                    || LookupIterator::has_access(it)
            );
            check!(LookupIterator::is_found(it), c"it.IsFound()");
            LookupIterator::next(it);
        }
        // Skip past the interceptor.
        LookupIterator::next(it);
        let mut result = DirectHandle::<Object>::new();
        assign_return_failure_on_exception_2!(isolate, &raw mut result, Object::get_property(it, false));
        if LookupIterator::is_found(it) {
            return result.deref_object();
        }
    }
    let slot = args.tagged_index_value_at(4);
    let vector = DirectHandle::from_handle(args.at::<FeedbackVector>(5));
    let vector_slot = FeedbackVector::to_slot(slot as isize);
    let slot_kind = FeedbackVector::get_kind(vector.arrow().arrow().arrow(), vector_slot);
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
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_store_property_past_interceptor_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_store_property_past_interceptor_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(4, args.length());
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle::from_handle(args.at::<Object>(0));
    let receiver = DirectHandle::from_handle(args.at::<JSObject>(1));
    let name = DirectHandle::from_handle(args.at::<Name>(2));
    let interceptor = DirectHandle::from_handle(args.at::<InterceptorInfo>(3));
    let holder = receiver;
    let non_masking = InterceptorInfo::non_masking(interceptor.arrow().arrow().arrow());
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
            DirectHandle::<JSAny>::from_direct_handle_js_object(receiver),
            name,
            DirectHandle::<JSAny>::from_direct_handle_js_object(holder),
            config
        )
    );
    // Skip past any access check on the receiver - they were already done
    // by the IC dispatcher.
    while matches!(LookupIterator::state(it), LookupIteratorState::ACCESS_CHECK) {
        rt::dcheck!(LookupIterator::has_access(it));
        LookupIterator::next(it);
    }
    if !non_masking {
        // Skip past the interceptor on the interceptor_holder.
        rt::dcheck!(matches!(LookupIterator::state(it), LookupIteratorState::INTERCEPTOR));
        LookupIterator::next(it);
    }
    maybe_return!(
        Object::set_property(it, value, StoreOrigin::Named, nothing_should_throw()),
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    value.deref_object()
}

pub unsafe fn runtime_load_element_with_interceptor(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_load_element_with_interceptor_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_load_element_with_interceptor_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // TODO(verwaest): This should probably get the holder and receiver as input.
    let _scope = rt::scoped(HandleScope::new(isolate));
    let holder = DirectHandle::from_handle(args.at::<JSObject>(0));
    // This function is called only for receiver-is-holder case.
    let receiver = holder;
    rt::dcheck!(args.smi_value_at(1) >= 0);
    let index = args.smi_value_at(1) as u32;
    let interceptor =
        DirectHandle::with_object(JSObject::get_indexed_interceptor(holder.arrow().arrow().arrow()), isolate);
    rt::object!(arguments = PropertyCallbackArguments::construct(isolate, holder.deref()));
    let mut result = DirectHandle::<Object>::from_direct_handle_js_any(PropertyCallbackArguments::call_indexed_getter(
        arguments,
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
                DirectHandle::<JSAny>::from_direct_handle_js_object(receiver),
                index as usize,
                DirectHandle::<JSAny>::from_direct_handle_js_object(holder),
                LookupIteratorConfiguration::DEFAULT
            )
        );
        rt::dcheck!(matches!(LookupIterator::state(it), LookupIteratorState::INTERCEPTOR));
        LookupIterator::next(it);
        assign_return_failure_on_exception_2!(isolate, &raw mut result, Object::get_property(it, false));
    }
    result.deref_object()
}

pub unsafe fn runtime_keyed_has_ic_miss(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_keyed_has_ic_miss_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_keyed_has_ic_miss_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(4, args.length());
    // Runtime functions don't follow the IC's calling convention.
    let receiver = args.at::<JSAny>(0);
    let key = args.at::<Object>(1);
    let slot = args.tagged_index_value_at(2);
    let maybe_vector = args.at::<HeapObject>(3);
    let mut vector = Handle::<FeedbackVector>::new();
    if !is_undefined(maybe_vector.deref_heap_object()) {
        rt::dcheck!(is_feedback_vector_heap_object(maybe_vector.deref_heap_object()));
        vector = cast::<FeedbackVector, HeapObject, _, Handle<FeedbackVector>>(maybe_vector);
    }
    let vector_slot = FeedbackVector::to_slot(slot as isize);
    rt::object!(ic = KeyedLoadIC::construct(isolate, vector, vector_slot, FeedbackSlotKind::HasKeyed));
    IC::update_state(ic as *mut IC, DirectHandle::from_handle_js_any(receiver), DirectHandle::from_handle(key));
    return_result_or_failure!(isolate, KeyedLoadIC::load(ic, receiver, key));
}

pub unsafe fn runtime_has_element_with_interceptor(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_element_with_interceptor_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_has_element_with_interceptor_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let holder = DirectHandle::from_handle(args.at::<JSObject>(0));
    rt::dcheck!(args.smi_value_at(1) >= 0);
    let index = args.smi_value_at(1) as u32;
    {
        let interceptor =
            DirectHandle::with_object(JSObject::get_indexed_interceptor(holder.arrow().arrow().arrow()), isolate);
        rt::object!(arguments = PropertyCallbackArguments::construct(isolate, holder.deref()));
        if InterceptorInfo::has_query(interceptor.arrow().arrow().arrow()) {
            let result = PropertyCallbackArguments::call_indexed_query(arguments, isolate, interceptor, index);
            // An exception was thrown in the interceptor. Propagate.
            return_failure_if_exception_detector!(isolate);
            if !result.is_null() {
                let mut value: i32 = 0;
                check!(
                    Object::to_int32_object(result.deref_object(), &raw mut value),
                    c"Object::ToInt32(*result, &value)"
                );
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
        } else if InterceptorInfo::has_getter(interceptor.arrow().arrow().arrow()) {
            let result = DirectHandle::<Object>::from_direct_handle_js_any(
                PropertyCallbackArguments::call_indexed_getter(arguments, isolate, interceptor, index),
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
            DirectHandle::<JSAny>::from_direct_handle_js_object(holder),
            index as usize,
            DirectHandle::<JSAny>::from_direct_handle_js_object(holder),
            LookupIteratorConfiguration::DEFAULT
        )
    );
    rt::dcheck!(matches!(LookupIterator::state(it), LookupIteratorState::INTERCEPTOR));
    LookupIterator::next(it);
    let maybe = JSReceiver::has_property(it);
    if maybe.is_nothing() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate).boolean_value(Maybe::from_just(&raw const maybe)).base.base.base,
    )
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/ic/ic.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
