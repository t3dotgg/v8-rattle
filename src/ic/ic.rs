// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ic/ic-inl.h, src/ic/ic.cc, src/ic/ic.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::experimental::redline::commands::minimize_command::Call;
use crate::include::v8_internal::NULL_ADDRESS;
use crate::include::v8_maybe::{Maybe, NULL_MAYBE, nothing_should_throw};
use crate::lib::atomic::{AtomicBasePerThreadSynchState, MEMORY_ORDER_RELAXED};
use crate::lib::functional::function_51;
use crate::lib::optional::{OptionalMoveBaseFeedbackNexus, optional, optional_2};
use crate::lib::span::span;
use crate::lib::string::basic_string;
use crate::lib::utility::PairMapDirectHandle;
use crate::lib::vector::VectorMaybeObjectHandle;
use crate::opaque::{AllowAllocationTag, HeapObjectSizeTag};
use crate::src::api::api_arguments::PropertyCallbackArguments;
use crate::src::ast::ast::ObjectLiteral;
use crate::src::base::bit_field::BitFieldLoadHandlerKind;
use crate::src::base::logging::{check, check_3, unreachable, v8_fatal};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::Vector;
use crate::src::builtins::accessors::Accessors;
use crate::src::builtins::builtins::{Builtin, Builtins, lt};
use crate::src::codegen::reloc_info::ICacheFlushMode;
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::common::code_memory_access::WritableJitAllocation;
use crate::src::common::globals::{
    AllocationType, ArgumentsType, ConcurrencyMode, IcCheckType, InlineCacheState, KeyedAccessLoadMode,
    KeyedAccessStoreMode, MAX_SAFE_INTEGER, NewJSObjectType, PropertiesEnumerationMode, ShouldThrow, StoreOrigin,
    TAGGED_SIZE_LOG2, TypeofMode, WhereToStart, create_keyed_access_load_mode, generalize_keyed_access_load_mode,
    is_immutable_lexical_variable_mode, load_mode_handles_holes, load_mode_handles_oob, store_mode_can_grow,
    store_mode_is_in_bounds,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::copies::base::logging::{cmp_eq_impl_fast_clone_object_mode, cmp_eq_impl_inline_cache_state};
use crate::src::execution::arguments::Arguments;
use crate::src::execution::frame_constants::CommonFrameConstants;
use crate::src::execution::frames::{JavaScriptFrame, JavaScriptStackFrameIterator, StackFrame};
use crate::src::execution::isolate::{
    Isolate, assign_return_failure_on_exception, assign_return_failure_on_exception_2, assign_return_on_exception,
    maybe_return, maybe_return_null, return_failure, return_failure_if_exception, return_failure_if_exception_detector,
    return_result_or_failure, return_result_or_failure_3,
};
use crate::src::execution::messages::{ErrorUtils, MessageLocation};
use crate::src::execution::protectors::Protectors;
use crate::src::execution::tiering_manager::TieringManager;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{
    DirectHandle, DirectHandleCell, DirectHandleJSProxy, DirectHandleSmallVector, DirectHandleVector, Handle,
    HandleCell, HandleScope, direct_handle_tagged, handle, indirect_handle_with_isolate, is_direct_handle_object,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle, MaybeDirectHandleSmi, MaybeHandle, MaybeObjectDirectHandle, MaybeObjectHandle, NULL_MAYBE_HANDLE,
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
use crate::src::objects::casting::{cast, try_cast_object_direct_handle, try_cast_tagged_smi};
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
    HashTable, ObjectHashTable, ObjectHashTableBase, ObjectHashTableShape, ObjectHashTableShapeBase,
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
use crate::src::objects::oddball::{Boolean, Null, Undefined};
use crate::src::objects::oddball_predicates::{is_null, is_null_or_undefined, is_undefined};
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::property_details::{
    ABSENT, NONE, ONLY_ENUMERABLE, PropertyConstness, PropertyKind, PropertyLocation, READ_ONLY, Representation,
};
use crate::src::objects::prototype::{PrototypeIterator, WhereToEnd};
use crate::src::objects::prototype_info::PrototypeInfo;
use crate::src::objects::scope_info::VariableLookupResult;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String, ThinString};
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::{
    Tagged, TaggedHeapObject, TaggedJSPrototype, TaggedMaybeObject, TaggedObject, TaggedSmi, TaggedSmiUnionCell,
    TaggedUnion, make_weak,
};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::transitions::{SideStepTransition, SideStepTransitionKind, TransitionsAccessor};
use crate::src::objects::union::{Union, UnionHeapNumberBigInt, UnionHeapObject};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::runtime::runtime::Runtime;
use crate::src::sandbox::check::sbxcheck;
use crate::src::snapshot::embedded::embedded_data::OffHeapInstructionStream;
use crate::src::tracing::tracing_category_observer::TracingCategoryObserver;
use crate::src::utils::utils::FeedbackSlot;
use crate::third_party::libc__::src::src::string::to_string;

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
///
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
    pub target_maps: DirectHandleSmallVector<Map, 4>,
    pub target_maps_set: bool,
    pub caller_frame_type: CallerFrameType,
    pub slow_stub_reason: *const i8,
    pub nexus: FeedbackNexus,
}

impl IC {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = &raw const IC_VTABLE.0.0.slots as *const rt::Table;
        DirectHandleSmallVector::<Map, 4>::destroy(&raw mut (*this).target_maps);
    }

    #[inline]
    pub unsafe fn state(this: *const Self) -> InlineCacheState { (*this).state }

    #[inline]
    pub unsafe fn mark_recompute_handler(this: *mut Self, name: DirectHandle<Object>) {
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
        (*this).accessor = MaybeHandle::<Object>::from_handle::<Object>(accessor);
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
        if !DirectHandleSmallVector::<Map, 4>::empty(&raw const (*this).target_maps) {
            (*DirectHandleSmallVector::<Map, 4>::index(&raw mut (*this).target_maps, 0)).deref()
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
    type_info: std::ptr::null(),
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
        (*this).base.vptr = &raw const LOAD_IC_VTABLE.0.0.slots as *const rt::Table;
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
    type_info: std::ptr::null(),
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
        (*this).base.base.vptr = &raw const LOAD_GLOBAL_IC_VTABLE.0.0.slots as *const rt::Table;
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
    type_info: std::ptr::null(),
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
        (*this).base.base.vptr = &raw const KEYED_LOAD_IC_VTABLE.0.0.slots as *const rt::Table;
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
    type_info: std::ptr::null(),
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
        (*this).base.vptr = &raw const STORE_IC_VTABLE.0.0.slots as *const rt::Table;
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
    type_info: std::ptr::null(),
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
        (*this).base.base.vptr = &raw const STORE_GLOBAL_IC_VTABLE.0.0.slots as *const rt::Table;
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
    type_info: std::ptr::null(),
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
        (*this).base.base.vptr = &raw const KEYED_STORE_IC_VTABLE.0.0.slots as *const rt::Table;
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
    type_info: std::ptr::null(),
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
        *(this as *mut *const rt::Table) = &raw const STORE_IN_ARRAY_LITERAL_IC_VTABLE.0.0.slots as *const rt::Table;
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
        type_info: std::ptr::null(),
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
            (*this).lookup_start_object_map = handle::<Tagged<Map>, Map>(
                HeapObject::map(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(object.deref_object()).arrow(),
                ),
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
                <Tagged<JSReceiver>>::from_tagged::<JSObject>(object.deref()),
                WhereToStart::StartAtPrototype,
                WhereToEnd::END_AT_NULL
            )
        );
        while !PrototypeIterator::is_at_end(iter) {
            // Be conservative, don't walk into proxies.
            if is_js_proxy_heap_object(
                PrototypeIterator::get_current::<TaggedJSPrototype, Union<JSReceiver, Null>>(iter).base,
            ) {
                return true;
            }
            if is_js_typed_array_heap_object(
                PrototypeIterator::get_current::<TaggedJSPrototype, Union<JSReceiver, Null>>(iter).base,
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
        let map = DirectHandle::<Map>::from_handle(Self::lookup_start_object_map(this)); // Might be empty.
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
        if (AtomicBasePerThreadSynchState::load(&raw const (*IC_STATS.p()).base.base, MEMORY_ORDER_RELAXED)
            & TracingCategoryObserver::ENABLED_BY_TRACING)
            == 0
        {
            if (*V8_FLAGS.p()).log.to_bool() {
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
        let function: Tagged<JSFunction> = JavaScriptFrame::function(frame);
        let ic_info = ICStats::current(ic_stats);
        <basic_string<i8>>::assign_str_2(
            &raw mut (*ic_info).type_,
            if keyed_prefix { c"Keyed".as_ptr() } else { rt::EMPTY.as_ptr() },
        );
        <basic_string<i8>>::add_assign_2(&raw mut (*ic_info).type_, type_);
        let (code, code_offset) = JavaScriptFrame::get_active_code_and_offset(frame).parts();
        JavaScriptFrame::collect_function_and_offset_for_ic_stats(Self::isolate(this), function, code, code_offset);
        // Reserve enough space for IC transition state, the longest length is 17.
        <basic_string<i8>>::reserve(&raw mut (*ic_info).state, 17);
        <basic_string<i8>>::assign_str_2(&raw mut (*ic_info).state, c"(".as_ptr());
        <basic_string<i8>>::add_assign_i8(&raw mut (*ic_info).state, Self::transition_mark_from_state(this, old_state));
        <basic_string<i8>>::add_assign_2(&raw mut (*ic_info).state, c"->".as_ptr());
        <basic_string<i8>>::add_assign_i8(&raw mut (*ic_info).state, Self::transition_mark_from_state(this, new_state));
        <basic_string<i8>>::add_assign_2(&raw mut (*ic_info).state, modifier);
        <basic_string<i8>>::add_assign_i8(&raw mut (*ic_info).state, b')' as i8);
        if !map.is_null() {
            (*ic_info).map = HeapObject::ptr(map.arrow().arrow().arrow() as *const HeapObject) as *mut rt::c_void;
            (*ic_info).is_dictionary_map = Map::is_dictionary_map(map.arrow().arrow().arrow());
            (*ic_info).number_of_own_descriptors = Map::number_of_own_descriptors(map.arrow().arrow().arrow()) as u32;
            {
                rt::temp!(t_2, basic_string<i8>);
                to_string(t_2.p(), Map::instance_type(map.arrow().arrow().arrow()) as i32);
                <basic_string<i8>>::assign_move(&raw mut (*ic_info).instance_type, t_2.live());
            }
        } else {
            (*ic_info).map = std::ptr::null_mut::<rt::c_void>();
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
        (*this).vptr = &raw const IC_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate = isolate;
        (*this).vector_set = false;
        (*this).kind = kind;
        (*this).lookup_start_object_map = Handle::<Map>::new();
        (*this).accessor = MaybeHandle::<Object>::new();
        DirectHandleSmallVector::<Map, 4>::construct::<Isolate>(&raw mut (*this).target_maps, isolate);
        (*this).target_maps_set = false;
        (*this).slow_stub_reason = std::ptr::null::<i8>();
        FeedbackNexus::construct(&raw mut (*this).nexus, isolate, vector, slot);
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
                        .is_identical_to_direct_handle::<UnionHeapNumberBigInt>(LookupIterator::lookup_start_object(it))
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
        if !Self::recompute_handler_for_name(this, DirectHandle::<Object>::from_direct_handle_name(name)) {
            return false;
        }
        // This is a contextual access, always just update the handler and stay
        // monomorphic.
        if Self::is_global_ic(this) {
            return true;
        }
        let maybe_handler = FeedbackNexus::find_handler_for_map(
            Self::nexus_mut(this),
            DirectHandle::<Map>::from_handle(Self::lookup_start_object_map(this)),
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
            let old_map = DirectHandle::<Map>::with_object(first_map, Self::isolate(this));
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
        if Self::should_recompute_handler(this, cast::<DirectHandle<Object>, DirectHandle<Name>, Name, Object>(name)) {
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
                Factory::new_type_error_with_args_and_args::<Handle<Object>, Handle<Object>, Object, Object>(
                    Isolate::factory(isolate),
                    index,
                    key,
                    object,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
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
                Factory::new_reference_error_with_args_name(
                    Isolate::factory(isolate),
                    MessageTemplate::NotDefined,
                    name,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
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
    let receiver = cast::<DirectHandle<Object>, DirectHandle<JSObject>, JSObject, Object>(object);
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
                name = DirectHandle::<Name>::from_handle(Handle::<Name>::null());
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
        handlers: *mut VectorMaybeObjectHandle,
    ) {
        rt::object!(maps_and_handlers = MapsAndHandlers::construct(Self::isolate(this)));
        MapsAndHandlers::reserve(maps_and_handlers, maps.size());
        for i in 0..maps.size() {
            MapsAndHandlers::emplace_back(
                maps_and_handlers,
                *maps.index_2(i),
                MaybeObjectDirectHandle::from_maybe_object_handle(*VectorMaybeObjectHandle::at(handlers, i)),
            );
        }
        Self::configure_vector_state_name(this, name, maps_and_handlers);
    }

    pub unsafe fn configure_vector_state_name(
        this: *mut Self,
        mut name: DirectHandle<Name>,
        maps_and_handlers: *const MapsAndHandlers,
    ) {
        // Non-keyed ICs don't track the name explicitly.
        if !Self::is_keyed(this) {
            name = DirectHandle::<Name>::from_handle(Handle::<Name>::null());
        }
        FeedbackNexus::configure_polymorphic(Self::nexus_mut(this), name, maps_and_handlers);
        Self::on_feedback_changed(this, c"Polymorphic".as_ptr());
    }
}

impl LoadIC {
    /// If receiver is empty, use object as the receiver.
    pub unsafe fn load(
        this: *mut Self,
        object: Handle<UnionHeapNumberBigInt>,
        name: Handle<Name>,
        update_feedback: bool,
        mut receiver: DirectHandle<UnionHeapNumberBigInt>,
    ) -> MaybeDirectHandle<Object> {
        let use_ic = !matches!(IC::state(this as *const IC), InlineCacheState::NO_FEEDBACK)
            && (*V8_FLAGS.p()).use_ic.to_bool()
            && update_feedback;
        if receiver.is_null() {
            receiver = DirectHandle::<UnionHeapNumberBigInt>::from_handle(object);
        }
        // If the object is undefined or null it's illegal to try to get any
        // of its properties; throw a type_error in that case.
        if if IC::is_any_has(this as *const IC) {
            !is_js_receiver(object.deref_3().base)
        } else {
            is_null_or_undefined(object.deref_3().base)
        } {
            if use_ic {
                IC::update_lookup_start_object_map(this as *mut IC, DirectHandle::<Object>::from_handle_js_any(object));
                IC::set_cache(
                    this as *mut IC,
                    DirectHandle::<Name>::from_handle(name),
                    Handle::<Object>::from_handle::<Smi>(LoadHandler::load_slow(IC::isolate(this as *const IC))),
                );
                IC::trace_ic(this as *mut IC, c"LoadIC".as_ptr(), DirectHandle::<Object>::from_handle_name(name));
            }
            if IC::is_any_has(this as *const IC) {
                return IC::type_error(
                    this as *mut IC,
                    MessageTemplate::InvalidInOperatorUse,
                    Handle::<Object>::from_handle::<UnionHeapNumberBigInt>(object),
                    Handle::<Object>::from_handle::<Name>(name),
                );
            } else {
                ErrorUtils::throw_load_from_null_or_undefined(
                    IC::isolate(this as *const IC),
                    DirectHandle::<Object>::from_handle_js_any(object),
                    MaybeDirectHandle::<Object>::from_handle::<Name>(name),
                );
                return MaybeDirectHandle::new();
            }
        }
        // If we encounter an object with a deprecated map, we want to update the
        // feedback vector with the migrated map.
        // Mark ourselves as RECOMPUTE_HANDLER so that we don't turn megamorphic due
        // to seeing the same map and handler.
        if migrate_deprecated(IC::isolate(this as *const IC), DirectHandle::<Object>::from_handle_js_any(object)) {
            IC::update_state(
                this as *mut IC,
                DirectHandle::<Object>::from_handle_js_any(object),
                DirectHandle::<Object>::from_handle_name(name),
            );
        }
        JSObject::make_prototypes_fast(
            DirectHandle::<Object>::from_handle_js_any(object),
            WhereToStart::StartAtReceiver,
            IC::isolate(this as *const IC),
        );
        IC::update_lookup_start_object_map(this as *mut IC, DirectHandle::<Object>::from_handle_js_any(object));
        rt::local!(key = PropertyKey::construct_handle(IC::isolate(this as *const IC), name));
        rt::local!(
            it = LookupIterator::construct_with_key_and_lookup_start_object(
                IC::isolate(this as *const IC),
                receiver,
                *key,
                DirectHandle::<UnionHeapNumberBigInt>::from_handle(object),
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
                return MaybeDirectHandle::from_handle::<Boolean>(FactoryBase::<Factory>::to_boolean(
                    Isolate::factory(IC::isolate(this as *const IC)) as *mut FactoryBase<Factory>,
                    Maybe::<bool>::from_just(&raw const maybe),
                ));
            }
            // Get the property.
            let mut result = DirectHandle::<Object>::new();
            assign_return_on_exception!(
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
            let str_name =
                DirectHandle::<String>::from_handle(cast::<Handle<Name>, Handle<String>, String, Name>(name));
            let script_contexts = DirectHandle::<ScriptContextTable>::with_object(
                Context::script_context_table(
                    JSGlobalObject::native_context(global.arrow().arrow()).arrow() as *const Context
                ),
                IC::isolate(this as *const IC),
            );
            let mut lookup_result = rt::room!(VariableLookupResult);
            if ScriptContextTable::lookup(script_contexts.arrow().arrow().arrow(), str_name, &raw mut lookup_result) {
                let script_context = DirectHandle::<Context>::with_object(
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
                            Factory::new_reference_error_with_args_name(
                                Isolate::factory(isolate),
                                MessageTemplate::AccessedUninitializedVariable,
                                name,
                            )
                            .deref()
                            .base
                            .base,
                        ),
                        std::ptr::null_mut::<MessageLocation>(),
                        false,
                    );
                    return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
                }
                let use_ic = !matches!(IC::state(this as *const IC), InlineCacheState::NO_FEEDBACK)
                    && (*V8_FLAGS.p()).use_ic.to_bool()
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
                            DirectHandle::<Name>::from_handle(name),
                            Handle::<Object>::from_handle::<Smi>(LoadHandler::load_slow(IC::isolate(
                                this as *const IC,
                            ))),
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
        LoadIC::load(
            this as *mut LoadIC,
            Handle::<UnionHeapNumberBigInt>::from_handle::<JSGlobalObject>(global),
            name,
            update_feedback,
            DirectHandle::<UnionHeapNumberBigInt>::new(),
        )
    }
}

pub unsafe fn add_one_receiver_map_if_missing(
    receiver_maps_and_handlers: *mut MapsAndHandlers,
    new_receiver_map: Handle<Map>,
) -> bool {
    if Map::is_deprecated(new_receiver_map.arrow().arrow()) {
        return false;
    }
    let range = MapsAndHandlers::maps(receiver_maps_and_handlers);
    for map in rt::values(range.begin(), range.end()) {
        if !map.is_null() && map.is_identical_to::<Map>(new_receiver_map) {
            return false;
        }
    }
    MapsAndHandlers::emplace_back(
        receiver_maps_and_handlers,
        DirectHandle::<Map>::from_handle(new_receiver_map),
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
    direct_handle_tagged::<Tagged<NativeContext>, NativeContext>(
        *optional::<Tagged<NativeContext>>::value_mut(&raw mut maybe_context),
        isolate,
    )
}

impl IC {
    pub unsafe fn update_homomorphic_ic(
        this: *mut Self,
        new_handler: *const MaybeObjectDirectHandle,
        name: DirectHandle<Name>,
    ) -> bool {
        if !(*V8_FLAGS.p()).homomorphic_ic.to_bool() {
            return false;
        }
        // TODO(leszeks): Support KeyedLoadIC, StoreIC and KeyedStoreIC.
        if !Self::is_load_ic(this) {
            return false;
        }
        // TODO(leszeks): Support non-Smi handlers (particularly for prototype
        // access in subclasses).
        let mut new_smi_handler = TaggedSmi::new();
        if !try_cast_tagged_smi::<UnionHeapObject>((*new_handler).deref(), &raw mut new_smi_handler) {
            return false;
        }
        // TODO(leszeks): Support non-field cases
        if !matches!(
            BitFieldLoadHandlerKind::decode_load_handler_kind(new_smi_handler.value() as u32),
            LoadHandlerKind::Field
        ) {
            return false;
        }
        rt::object!(maps_and_handlers = MapsAndHandlers::construct(Self::isolate(this)));
        if matches!(Self::state(this), InlineCacheState::MONOMORPHIC)
            || matches!(Self::state(this), InlineCacheState::POLYMORPHIC)
        {
            FeedbackNexus::extract_maps_and_handlers(
                Self::nexus_mut(this),
                maps_and_handlers,
                &mut rt::scoped(function_51::new()).0,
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
            if (*V8_FLAGS.p()).sparkplug_plus.to_bool()
                && matches!(Self::caller_frame_type(this), CallerFrameType::Baseline)
            {
                return true;
            }
            return false;
        } else {
            let _cmp = cmp_eq_impl_inline_cache_state(Self::state(this), InlineCacheState::RECOMPUTE_HANDLER);
            rt::check!(_cmp, v8_fatal, c"state() == RECOMPUTE_HANDLER");
        }
        let mut capacity = (*V8_FLAGS.p()).homomorphic_ic_count.to_u32();
        let array = DirectHandle::<WeakHomomorphicFixedArray>::from_handle(WeakHomomorphicFixedArray::make(
            Self::isolate(this),
            capacity,
            AllocationType::Old,
            MaybeDirectHandle::<Object>::new(),
        ));
        let get_hash = UpdateHomomorphicICClosure { capacity: &raw mut capacity };
        let mut begin = MapsAndHandlers::begin(maps_and_handlers);
        let end = MapsAndHandlers::end(maps_and_handlers);
        while MapsAndHandlersIterator::ne(&raw mut begin, end) {
            let map = begin.deref().first;
            <TaggedArrayBase<WeakHomomorphicFixedArray, UnionHeapObject>>::set_value_u32(
                array.arrow().arrow().arrow() as *mut TaggedArrayBase<WeakHomomorphicFixedArray, UnionHeapObject>,
                UpdateHomomorphicICClosure::call(&raw const get_hash, map.deref()) as u32,
                TaggedMaybeObject::from_tagged_weak::<Map>(make_weak::<Map>(map.deref())),
                DEFAULT_MODE,
            );
            MapsAndHandlersIterator::inc(&raw mut begin);
        }
        <TaggedArrayBase<WeakHomomorphicFixedArray, UnionHeapObject>>::set_value_u32(
            array.arrow().arrow().arrow() as *mut TaggedArrayBase<WeakHomomorphicFixedArray, UnionHeapObject>,
            UpdateHomomorphicICClosure::call(&raw const get_hash, Self::lookup_start_object_map(this).deref()) as u32,
            TaggedMaybeObject::from_tagged_weak::<Map>(make_weak::<Map>(Self::lookup_start_object_map(this).deref())),
            DEFAULT_MODE,
        );
        FeedbackNexus::configure_homomorphic(Self::nexus_mut(this), array, new_handler);
        Self::on_feedback_changed(this, c"Homomorphic".as_ptr());
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UpdateHomomorphicICClosure {
    pub capacity: *mut u32,
}

impl UpdateHomomorphicICClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, map: Tagged<Map>) -> i32 {
        ((map.base.base.ptr() >> TAGGED_SIZE_LOG2) & (*(*this).capacity).wrapping_sub(1) as usize) as i32
    }
}

impl IC {
    pub unsafe fn update_mega_domic(
        this: *mut Self,
        handler: *const MaybeObjectDirectHandle,
        name: DirectHandle<Name>,
    ) -> bool {
        if !(*V8_FLAGS.p()).mega_dom_ic.to_bool() {
            return false;
        }
        // TODO(gsathya): Enable fuzzing once this feature is more stable.
        if (*V8_FLAGS.p()).fuzzing.to_bool() {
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
        let map = DirectHandle::<Map>::from_handle(Self::lookup_start_object_map(this));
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
            direct_handle_tagged::<Tagged<FunctionTemplateInfo>, FunctionTemplateInfo>(
                SharedFunctionInfo::api_func_data(
                    JSFunction::shared(
                        cast::<TaggedObject, Tagged<JSFunction>, JSFunction, Object>(accessor_obj.deref_object())
                            .arrow(),
                    )
                    .arrow(),
                ),
                Self::isolate(this),
            )
        } else {
            DirectHandle::<FunctionTemplateInfo>::from_handle(cast::<
                Handle<Object>,
                Handle<FunctionTemplateInfo>,
                FunctionTemplateInfo,
                Object,
            >(accessor_obj))
        };
        let new_handler = Factory::new_mega_dom_handler(
            Isolate::factory(Self::isolate(this)),
            MaybeObjectDirectHandle::weak(DirectHandle::<Object>::from_direct_handle_function_template_info(fti)),
            MaybeObjectDirectHandle::weak(DirectHandle::<Object>::from_direct_handle_native_context(accessor_context)),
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
            DirectHandle::<Name>::new(),
            DirectHandle::<Map>::from_handle(Self::lookup_start_object_map(this)),
            DirectHandle::<Object>::from_direct_handle_smi(generic),
        );
        true
    }

    pub unsafe fn update_polymorphic_ic(
        this: *mut Self,
        name: DirectHandle<Name>,
        handler: *const MaybeObjectDirectHandle,
    ) -> bool {
        if Self::is_keyed(this) && !matches!(Self::state(this), InlineCacheState::RECOMPUTE_HANDLER) {
            if FeedbackNexus::get_name(Self::nexus_mut(this)).base.base.ne(name.deref().base.base) {
                return false;
            }
        }
        let map = DirectHandle::<Map>::from_handle(Self::lookup_start_object_map(this));
        rt::object!(maps_and_handlers = MapsAndHandlers::construct(Self::isolate(this)));
        MapsAndHandlers::reserve(maps_and_handlers, (*V8_FLAGS.p()).max_valid_polymorphic_map_count.to_i32() as usize);
        let mut deprecated_maps: i32 = 0;
        let mut handler_to_overwrite: i32 = -1;
        let mut override_handler = *handler;
        let mut i: i32 = 0;
        {
            rt::local!(it = FeedbackIterator::construct(Self::nexus_mut(this)));
            while !FeedbackIterator::done(it) {
                'next: {
                    if FeedbackIterator::handler(it).base.is_cleared() {
                        break 'next;
                    }
                    let existing_handler = MaybeObjectDirectHandle::with_object_tagged_maybe_object(
                        FeedbackIterator::handler(it),
                        Self::isolate(this),
                    );
                    let existing_map = DirectHandle::<Map>::with_object(FeedbackIterator::map(it), Self::isolate(this));
                    MapsAndHandlers::emplace_back(maps_and_handlers, existing_map, existing_handler);
                    if Map::is_deprecated(existing_map.arrow().arrow().arrow()) {
                        // Filter out deprecated maps to ensure their instances get migrated.
                        deprecated_maps = deprecated_maps.wrapping_add(1);
                    } else if map.is_identical_to_direct_handle::<Map>(existing_map) {
                        if LoadHandler::is_fast_proxy_handler((*handler).deref())
                            && !DataHandler::are_equivalent(handler, &raw const existing_handler)
                        {
                            // Special case for FastProxy: if we are seeing the same map again,
                            // this means the inner loadIC or the inner callIC missed. We
                            // downgrade to a normal slow proxy handler and not directly to
                            // MEGAMORPHIC.
                            override_handler = MaybeObjectDirectHandle::with_object(
                                DirectHandle::<Object>::from_handle_smi(LoadHandler::load_proxy(Self::isolate(this))),
                            );
                        }
                        // If both map and handler stayed the same (and the name is also the
                        // same as checked above, for keyed accesses), we're not progressing
                        // in the lattice and need to go MEGAMORPHIC instead. There's one
                        // exception to this rule, which is when we're in RECOMPUTE_HANDLER
                        // state, there we allow to migrate to a new handler.
                        if DataHandler::are_equivalent(&raw const override_handler, &raw const existing_handler)
                            && !matches!(Self::state(this), InlineCacheState::RECOMPUTE_HANDLER)
                        {
                            if (*V8_FLAGS.p()).sparkplug_plus.to_bool()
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
        let number_of_maps = MapsAndHandlers::size(maps_and_handlers) as i32;
        let mut number_of_valid_maps =
            number_of_maps.wrapping_sub(deprecated_maps).wrapping_sub((handler_to_overwrite != -1) as i32);
        if number_of_valid_maps >= (*V8_FLAGS.p()).max_valid_polymorphic_map_count.to_i32() {
            return false;
        }
        if deprecated_maps >= (*V8_FLAGS.p()).max_valid_polymorphic_map_count.to_i32() {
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
                DirectHandle::<Map>::from_handle(Self::lookup_start_object_map(this)),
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
                if !map.is_identical_to_direct_handle::<Map>(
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
        let entry = Isolate::c_entry_fp(Isolate::thread_local_top((*this).isolate));
        let pc_address = entry.wrapping_add(CommonFrameConstants::CALLER_PC_OFFSET as usize) as *mut usize;
        let pc = StackFrame::read_pc(pc_address).wrapping_sub(Assembler::CALL_TARGET_ADDRESS_OFFSET as usize);
        if !out_pc.is_null() {
            *out_pc = pc;
        }
        let current = Assembler::target_address_at(pc, NULL_ADDRESS);
        let current_builtin = OffHeapInstructionStream::try_lookup_code((*this).isolate, current);
        current_builtin
    }

    pub unsafe fn maybe_patch_code(this: *mut Self, handler: Builtin) {
        check_3!((*V8_FLAGS.p()).sparkplug_plus, c"v8_flags.sparkplug_plus");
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
        Self::configure_vector_state_name_map_maybe_object_direct_handle(
            this,
            name,
            DirectHandle::<Map>::from_handle(Self::lookup_start_object_map(this)),
            handler,
        );
    }

    pub unsafe fn copy_ic_to_megamorphic_cache(this: *mut Self, name: DirectHandle<Name>) {
        rt::object!(maps_and_handlers = MapsAndHandlers::construct(Self::isolate(this)));
        FeedbackNexus::extract_maps_and_handlers(
            Self::nexus_mut(this),
            maps_and_handlers,
            &mut rt::scoped(function_51::new()).0,
        );
        let mut begin = MapsAndHandlers::begin(maps_and_handlers);
        let end = MapsAndHandlers::end(maps_and_handlers);
        while MapsAndHandlersIterator::ne(&raw mut begin, end) {
            let PairMapDirectHandle { first: map, second: handler } = begin.deref();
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
                [direct_handle_tagged::<Tagged<Map>, Map>(target_map, (*this).isolate)];
            transitioned_map = Map::find_elements_kind_transitioned_map(
                source_map.arrow(),
                Self::isolate(this),
                <span<DirectHandle<Map>>>::from_arr_array_ref::<1>(&raw mut single_map),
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
        if !(*V8_FLAGS.p()).sparkplug_plus.to_bool() {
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
            DirectHandle::<Map>::from_handle(Self::lookup_start_object_map(this)),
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
        let current_builtin = Self::get_current_baseline_builtin(this, std::ptr::null_mut::<usize>());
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
        // Currently only load and store ICs support non-code handlers.
        let on = Self::state(this);
        match on {
            InlineCacheState::NO_FEEDBACK => {
                unreachable!();
            }
            InlineCacheState::UNINITIALIZED => {
                Self::update_monomorphic_ic(this, &MaybeObjectDirectHandle::from_maybe_object_handle(*handler), name);
                if (*V8_FLAGS.p()).sparkplug_plus.to_bool() {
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
                                if (*V8_FLAGS.p()).sparkplug_plus.to_bool() {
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
                            if (*V8_FLAGS.p()).sparkplug_plus.to_bool() {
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
                        DirectHandle::<Object>::from_direct_handle_name(name),
                    );
                }
                Self::update_megamorphic_cache(
                    this,
                    DirectHandle::<Map>::from_handle(Self::lookup_start_object_map(this)),
                    name,
                    &MaybeObjectDirectHandle::from_maybe_object_handle(*handler),
                );
                if (*V8_FLAGS.p()).sparkplug_plus.to_bool() {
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

impl LoadIC {
    /// Update the inline cache and the global stub cache based on the
    /// lookup result.
    pub unsafe fn update_caches(this: *mut Self, lookup: *mut LookupIterator) {
        let handler: MaybeObjectHandle;
        if matches!(LookupIterator::state(lookup), LookupIteratorState::ACCESS_CHECK) {
            handler = MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<Smi>(LoadHandler::load_slow(
                IC::isolate(this as *const IC),
            )));
        } else if !LookupIterator::is_found(lookup) {
            if LookupIterator::is_any_private_name(lookup) {
                handler = MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<Smi>(LoadHandler::load_slow(
                    IC::isolate(this as *const IC),
                )));
            } else {
                handler = MaybeObjectHandle::with_object(LoadHandler::load_non_existent_with_lookup_start_object_map(
                    IC::isolate(this as *const IC),
                    DirectHandle::<Map>::from_handle(IC::lookup_start_object_map(this as *mut IC)),
                ));
            }
        } else if IC::is_load_global_ic(this as *const IC)
            && matches!(LookupIterator::state(lookup), LookupIteratorState::JSPROXY)
        {
            // If there is proxy just install the slow stub since we need to call the
            // has_property trap for global loads. The ProxyGetProperty builtin doesn't
            // handle this case.
            handler = MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<Smi>(LoadHandler::load_slow(
                IC::isolate(this as *const IC),
            )));
        } else if matches!(LookupIterator::state(lookup), LookupIteratorState::MODULE_NAMESPACE) {
            return;
        } else {
            if IC::is_load_global_ic(this as *const IC) {
                LookupIterator::try_lookup_cached_property(lookup);
                if matches!(LookupIterator::state(lookup), LookupIteratorState::DATA)
                    && LookupIterator::get_receiver(lookup)
                        .is_identical_to_direct_handle::<Object>(LookupIterator::get_holder::<Object>(lookup))
                {
                    // Now update the cell in the feedback vector.
                    FeedbackNexus::configure_property_cell_mode(
                        IC::nexus_mut(this as *mut IC),
                        LookupIterator::get_property_cell(lookup),
                    );
                    IC::trace_ic(
                        this as *mut IC,
                        c"LoadGlobalIC".as_ptr(),
                        DirectHandle::<Object>::from_direct_handle_name(LookupIterator::name(lookup)),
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
                    cast::<
                        TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                        Tagged<JSGlobalObject>,
                        JSGlobalObject,
                        UnionHeapNumberBigInt,
                    >(LookupIterator::get_receiver(lookup).deref_3())
                    .arrow(),
                ) {
                    IC::set_cache(
                        this as *mut IC,
                        LookupIterator::get_name(lookup),
                        Handle::<Object>::from_handle::<Smi>(LoadHandler::load_slow(IC::isolate(this as *const IC))),
                    );
                    IC::trace_ic(
                        this as *mut IC,
                        c"LoadGlobalIC".as_ptr(),
                        DirectHandle::<Object>::from_direct_handle_name(LookupIterator::get_name(lookup)),
                    );
                    return;
                }
            }
            handler = Self::compute_handler(this, lookup);
            check!(matches!(LookupIterator::state(lookup), LookupIteratorState::STRING_LOOKUP_START_OBJECT) || LookupIterator::get_holder::<Object>(lookup).deref_object().base.eq(LookupIterator::lookup_start_object(lookup).deref_3().base.base) || LoadHandler::can_handle_holder_not_lookup_start(handler.object().deref_object()), c"lookup->state() == LookupIterator::STRING_LOOKUP_START_OBJECT || *lookup->GetHolder<Object>() == *(lookup->lookup_start_object()) || LoadHandler::CanHandleHolderNotLookupStart(*handler.object())");
        }
        // Can't use {lookup->name()} because the LookupIterator might be in
        // "elements" mode for keys that are strings representing integers above
        // JSArray::kMaxIndex.
        IC::set_cache_maybe_object_handle(this as *mut IC, LookupIterator::get_name(lookup), &raw const handler);
        IC::trace_ic(
            this as *mut IC,
            c"LoadIC".as_ptr(),
            DirectHandle::<Object>::from_direct_handle_name(LookupIterator::get_name(lookup)),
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
                MaybeObjectDirectHandle::with_object(DirectHandle::<Object>::from_handle_smi(LoadHandler::load_proxy(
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
                return MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<Code>(Builtins::code_handle(
                    Isolate::builtins(IC::isolate(this as *const IC)),
                    builtin::LoadIC_StringLength,
                )));
            }
            if is_string_wrapper(lookup_start_object.deref_object())
                && LookupIterator::name(lookup).deref().base.base.eq(roots.length_string().base.base.base)
            {
                return MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<Code>(Builtins::code_handle(
                    Isolate::builtins(IC::isolate(this as *const IC)),
                    builtin::LoadIC_StringWrapperLength,
                )));
            }
            // Use specialized code for getting prototype of functions.
            if is_js_function(lookup_start_object.deref_object())
                && LookupIterator::name(lookup).deref().base.base.eq(roots.prototype_string().base.base.base)
                && !JSFunction::prototype_requires_runtime_lookup(
                    cast::<TaggedObject, Tagged<JSFunction>, JSFunction, Object>(lookup_start_object.deref_object())
                        .arrow(),
                )
            {
                return MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<Code>(Builtins::code_handle(
                    Isolate::builtins(IC::isolate(this as *const IC)),
                    builtin::LoadIC_FunctionPrototype,
                )));
            }
        }
        let map = DirectHandle::<Map>::from_handle(IC::lookup_start_object_map(this as *mut IC));
        let holder_is_lookup_start_object = lookup_start_object
            .is_identical_to_direct_handle::<JSReceiver>(LookupIterator::get_holder::<JSReceiver>(lookup));
        match LookupIterator::state(lookup) {
            LookupIteratorState::INTERCEPTOR => {
                let holder = LookupIterator::get_holder::<JSObject>(lookup);
                let interceptor_info = DirectHandle::<InterceptorInfo>::with_object(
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
                    return MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<LoadHandler>(handler));
                }
                let holder_for_api = DirectHandle::<JSObject>::with_object(
                    LookupIterator::get_holder_for_api(lookup),
                    IC::isolate(this as *const IC),
                );
                let mut smi_handler = LoadHandler::load_interceptor(InterceptorInfo::non_masking(
                    interceptor_info.arrow().arrow().arrow(),
                ));
                let handler = LoadHandler::load_from_prototype(
                    IC::isolate(this as *const IC),
                    map,
                    DirectHandle::<JSReceiver>::from_direct_handle_js_object(holder_for_api),
                    smi_handler,
                    /* no data1 (make it use holder instead). */ MaybeObjectDirectHandle::new(),
                    MaybeObjectDirectHandle::with_object(DirectHandle::<Object>::from_direct_handle_interceptor_info(
                        interceptor_info,
                    )),
                );
                MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<LoadHandler>(handler))
            }
            LookupIteratorState::ACCESSOR => {
                let holder = indirect_handle_with_isolate::<JSObject>(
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
                    return MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<Smi>(
                        LoadHandler::load_field(IC::isolate(this as *const IC), field_index, fake_descriptor_index),
                    ));
                }
                if is_js_module_namespace_heap_object(holder.deref().base) {
                    let exports = DirectHandle::<ObjectHashTable>::with_object(
                        Module::exports(
                            JSModuleNamespace::module(
                                cast::<Handle<JSObject>, Handle<JSModuleNamespace>, JSModuleNamespace, JSObject>(
                                    holder,
                                )
                                .arrow()
                                .arrow(),
                            )
                            .arrow(),
                        ),
                        IC::isolate(this as *const IC),
                    );
                    let entry = HashTable::<ObjectHashTable, ObjectHashTableShape>::find_entry_read_only_roots::<
                        DirectHandle<Object>,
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
                        return MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<Smi>(smi_handler));
                    }
                    return MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<LoadHandler>(
                        LoadHandler::load_from_prototype(
                            IC::isolate(this as *const IC),
                            map,
                            DirectHandle::<JSReceiver>::from_handle_js_object(holder),
                            smi_handler.deref_smi(),
                            MaybeObjectDirectHandle::new(),
                            MaybeObjectDirectHandle::new(),
                        ),
                    ));
                }
                let accessors = LookupIterator::get_accessors(lookup);
                if is_accessor_pair(accessors.deref_object()) {
                    let accessor_pair =
                        cast::<DirectHandle<Object>, DirectHandle<AccessorPair>, AccessorPair, Object>(accessors);
                    if LookupIterator::try_lookup_cached_property_with_accessor(lookup, accessor_pair) {
                        return Self::compute_handler(this, lookup);
                    }
                    let getter = Handle::<Object>::with_object_object(
                        AccessorPair::getter(accessor_pair.arrow().arrow().arrow()),
                        IC::isolate(this as *const IC),
                    );
                    if !is_callable_js_function(getter.deref_object())
                        && !is_function_template_info(getter.deref_object())
                    {
                        return MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<Smi>(
                            LoadHandler::load_slow(IC::isolate(this as *const IC)),
                        ));
                    }
                    IC::set_accessor(this as *mut IC, getter);
                    if (is_function_template_info(getter.deref_object())
                        && FunctionTemplateInfo::break_at_entry(
                            cast::<TaggedObject, Tagged<FunctionTemplateInfo>, FunctionTemplateInfo, Object>(
                                getter.deref_object(),
                            )
                            .arrow(),
                            IC::isolate(this as *const IC),
                        ))
                        || (is_js_function(getter.deref_object())
                            && SharedFunctionInfo::break_at_entry(
                                JSFunction::shared(
                                    cast::<TaggedObject, Tagged<JSFunction>, JSFunction, Object>(getter.deref_object())
                                        .arrow(),
                                )
                                .arrow(),
                                IC::isolate(this as *const IC),
                            ))
                    {
                        return MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<Smi>(
                            LoadHandler::load_slow(IC::isolate(this as *const IC)),
                        ));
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
                            DirectHandle::<JSObject>::from_handle(CallOptimization::lookup_holder_of_expected_type::<
                                Isolate,
                            >(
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
                            return MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<Smi>(
                                LoadHandler::load_slow(IC::isolate(this as *const IC)),
                            ));
                        }
                        smi_handler = LoadHandler::load_api_getter(IC::isolate(this as *const IC));
                        let accessor_context = get_accessor_context(
                            call_optimization,
                            HeapObject::map(holder.arrow().arrow() as *const HeapObject),
                            IC::isolate(this as *const IC),
                        );
                        return MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<LoadHandler>(
                            LoadHandler::load_from_prototype(
                                IC::isolate(this as *const IC),
                                map,
                                DirectHandle::<JSReceiver>::from_handle_js_object(holder),
                                smi_handler.deref_smi(),
                                MaybeObjectDirectHandle::weak(
                                    DirectHandle::<Object>::from_direct_handle_function_template_info(
                                        CallOptimization::api_call_info(call_optimization),
                                    ),
                                ),
                                MaybeObjectDirectHandle::weak(
                                    DirectHandle::<Object>::from_direct_handle_native_context(accessor_context),
                                ),
                            ),
                        ));
                    }
                    if JSReceiver::has_fast_properties(holder.arrow().arrow() as *const JSReceiver) {
                        if holder_is_lookup_start_object {
                            return MaybeObjectHandle::weak(Handle::<Object>::from_handle::<AccessorPair>(
                                indirect_handle_with_isolate::<AccessorPair>(
                                    accessor_pair,
                                    IC::isolate(this as *const IC),
                                ),
                            ));
                        }
                        return MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<LoadHandler>(
                            LoadHandler::load_from_prototype(
                                IC::isolate(this as *const IC),
                                map,
                                DirectHandle::<JSReceiver>::from_handle_js_object(holder),
                                LoadHandler::load_accessor_from_prototype(IC::isolate(this as *const IC)).deref_smi(),
                                MaybeObjectDirectHandle::weak(DirectHandle::<Object>::from_handle(getter)),
                                MaybeObjectDirectHandle::new(),
                            ),
                        ));
                    }
                    if is_js_global_object_heap_object(holder.deref().base) {
                        smi_handler = LoadHandler::load_global(IC::isolate(this as *const IC));
                        return MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<LoadHandler>(
                            LoadHandler::load_from_prototype(
                                IC::isolate(this as *const IC),
                                map,
                                DirectHandle::<JSReceiver>::from_handle_js_object(holder),
                                smi_handler.deref_smi(),
                                MaybeObjectDirectHandle::weak(
                                    DirectHandle::<Object>::from_direct_handle_property_cell(
                                        LookupIterator::get_property_cell(lookup),
                                    ),
                                ),
                                MaybeObjectDirectHandle::new(),
                            ),
                        ));
                    }
                    smi_handler = LoadHandler::load_normal(
                        IC::isolate(this as *const IC),
                        LookupIterator::dictionary_entry(lookup),
                        matches!(LookupIterator::state(lookup), LookupIteratorState::DATA),
                    );
                    if holder_is_lookup_start_object {
                        return MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<Smi>(smi_handler));
                    }
                    return MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<LoadHandler>(
                        LoadHandler::load_from_prototype(
                            IC::isolate(this as *const IC),
                            map,
                            DirectHandle::<JSReceiver>::from_handle_js_object(holder),
                            smi_handler.deref_smi(),
                            MaybeObjectDirectHandle::new(),
                            MaybeObjectDirectHandle::new(),
                        ),
                    ));
                }
                let info = cast::<DirectHandle<Object>, DirectHandle<AccessorInfo>, AccessorInfo, Object>(accessors);
                if AccessorInfo::replace_on_access(info.arrow().arrow().arrow()) {
                    IC::set_slow_stub_reason(
                        this as *mut IC,
                        c"getter needs to be reconfigured to data property".as_ptr(),
                    );
                    return MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<Smi>(
                        LoadHandler::load_slow(IC::isolate(this as *const IC)),
                    ));
                }
                if !AccessorInfo::has_getter(info.arrow().arrow().arrow(), IC::isolate(this as *const IC))
                    || !JSReceiver::has_fast_properties(holder.arrow().arrow() as *const JSReceiver)
                    || (AccessorInfo::is_sloppy(info.arrow().arrow().arrow())
                        && !is_js_receiver(receiver.deref_object()))
                {
                    return MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<Smi>(
                        LoadHandler::load_slow(IC::isolate(this as *const IC)),
                    ));
                }
                let mut smi_handler = LoadHandler::load_native_data_property(
                    IC::isolate(this as *const IC),
                    LookupIterator::get_accessor_index(lookup),
                );
                if holder_is_lookup_start_object {
                    return MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<Smi>(smi_handler));
                }
                MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<LoadHandler>(
                    LoadHandler::load_from_prototype(
                        IC::isolate(this as *const IC),
                        map,
                        DirectHandle::<JSReceiver>::from_handle_js_object(holder),
                        smi_handler.deref_smi(),
                        MaybeObjectDirectHandle::new(),
                        MaybeObjectDirectHandle::new(),
                    ),
                ))
            }
            LookupIteratorState::DATA => {
                let holder = LookupIterator::get_holder::<JSReceiver>(lookup);
                let mut smi_handler = Handle::<Smi>::new();
                if LookupIterator::is_element_with_object(lookup, holder.deref()) {
                    return MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<Smi>(
                        LoadHandler::load_slow(IC::isolate(this as *const IC)),
                    ));
                }
                if LookupIterator::is_dictionary_holder(lookup) {
                    if is_js_global_object_heap_object(holder.deref().base) {
                        smi_handler = LoadHandler::load_global(IC::isolate(this as *const IC));
                        return MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<LoadHandler>(
                            LoadHandler::load_from_prototype(
                                IC::isolate(this as *const IC),
                                map,
                                holder,
                                smi_handler.deref_smi(),
                                MaybeObjectDirectHandle::weak(
                                    DirectHandle::<Object>::from_direct_handle_property_cell(
                                        LookupIterator::get_property_cell(lookup),
                                    ),
                                ),
                                MaybeObjectDirectHandle::new(),
                            ),
                        ));
                    }
                    smi_handler = LoadHandler::load_normal(
                        IC::isolate(this as *const IC),
                        LookupIterator::dictionary_entry(lookup),
                        matches!(LookupIterator::state(lookup), LookupIteratorState::DATA),
                    );
                    if holder_is_lookup_start_object {
                        return MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<Smi>(smi_handler));
                    }
                } else {
                    let field = LookupIterator::get_field_index(lookup);
                    let descriptor = LookupIterator::get_field_descriptor_index(lookup);
                    smi_handler = LoadHandler::load_field(IC::isolate(this as *const IC), field, descriptor);
                    if holder_is_lookup_start_object {
                        return MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<Smi>(smi_handler));
                    }
                }
                if matches!(LookupIterator::constness(lookup), PropertyConstness::Const)
                    && !holder_is_lookup_start_object
                {
                    let mut value = DirectHandle::<Object>::from_handle(LookupIterator::get_data_value(
                        lookup,
                        StrongAlias::<AllowAllocationTag, bool>::from_move(true),
                    ));
                    if is_thin_string(value.deref_object()) {
                        value = DirectHandle::<Object>::from_direct_handle_internalized_string(direct_handle_tagged::<
                            Tagged<InternalizedString>,
                            InternalizedString,
                        >(
                            ThinString::actual(
                                cast::<TaggedObject, Tagged<ThinString>, ThinString, Object>(value.deref_object())
                                    .arrow(),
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
                        return MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<LoadHandler>(
                            LoadHandler::load_from_prototype(
                                IC::isolate(this as *const IC),
                                map,
                                holder,
                                smi_handler.deref_smi(),
                                weak_value,
                                MaybeObjectDirectHandle::new(),
                            ),
                        ));
                    }
                }
                MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<LoadHandler>(
                    LoadHandler::load_from_prototype(
                        IC::isolate(this as *const IC),
                        map,
                        holder,
                        smi_handler.deref_smi(),
                        MaybeObjectDirectHandle::new(),
                        MaybeObjectDirectHandle::new(),
                    ),
                ))
            }
            LookupIteratorState::TYPED_ARRAY_INDEX_NOT_FOUND => MaybeObjectHandle::with_object(
                Handle::<Object>::from_handle::<Smi>(LoadHandler::load_non_existent(IC::isolate(this as *const IC))),
            ),
            LookupIteratorState::JSPROXY => {
                // Private names on JSProxy is currently not supported.
                if Name::is_any_private(LookupIterator::name(lookup).arrow().arrow().arrow()) {
                    return MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<Smi>(
                        LoadHandler::load_slow(IC::isolate(this as *const IC)),
                    ));
                }
                let slow_proxy_handler = MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<Smi>(
                    LoadHandler::load_proxy(IC::isolate(this as *const IC)),
                ));
                if holder_is_lookup_start_object {
                    if !(*V8_FLAGS.p()).fast_proxy_ic.to_bool()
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
                        let js_proxy_handler =
                            cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(proxy_handler);
                        let handler_map = DirectHandle::<Map>::with_object(
                            HeapObject::map(js_proxy_handler.arrow().arrow().arrow() as *const HeapObject),
                            IC::isolate(this as *const IC),
                        );
                        let target =
                            cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(proxy_target);
                        let target_map = DirectHandle::<Map>::with_object(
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
                        let descriptors = DirectHandle::<DescriptorArray>::with_object(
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
                                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(js_proxy_handler),
                                DirectHandle::<Name>::from_direct_handle(get_string),
                                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(js_proxy_handler),
                                LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
                            )
                        );
                        if matches!(LookupIterator::state(it), LookupIteratorState::DATA)
                            && LookupIterator::holder_is_receiver(it)
                            && JSReceiver::has_fast_properties(js_proxy_handler.arrow().arrow().arrow())
                            && matches!(LookupIterator::property_details(it).location(), PropertyLocation::Field)
                        {
                            let trap_method = DirectHandle::<Object>::from_handle(LookupIterator::get_data_value(
                                it,
                                StrongAlias::<AllowAllocationTag, bool>::from_move(true),
                            ));
                            let get_smi_handler = DirectHandle::<Smi>::from_handle(LoadHandler::load_field(
                                IC::isolate(this as *const IC),
                                LookupIterator::get_field_index(it),
                                LookupIterator::get_field_descriptor_index(it),
                            ));
                            let mut trap = DirectHandle::<JSFunction>::new();
                            if try_cast_object_direct_handle::<JSFunction, (), (), (), ()>(trap_method, &raw mut trap) {
                                if !SharedFunctionInfo::is_class_constructor(
                                    JSFunction::shared(trap.arrow().arrow().arrow()).arrow(),
                                ) {
                                    return MaybeObjectHandle::with_object(
                                        Handle::<Object>::from_handle::<LoadHandler>(LoadHandler::load_proxy_fast(
                                            IC::isolate(this as *const IC),
                                            target_map,
                                            handler_map,
                                            get_smi_handler,
                                            DirectHandle::<Object>::from_direct_handle_js_function(trap),
                                        )),
                                    );
                                }
                            }
                        }
                    }
                    return slow_proxy_handler;
                }
                let holder_proxy = LookupIterator::get_holder::<JSProxy>(lookup);
                MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<LoadHandler>(
                    LoadHandler::load_from_prototype(
                        IC::isolate(this as *const IC),
                        map,
                        DirectHandle::<JSReceiver>::from_direct_handle_js_proxy(holder_proxy),
                        LoadHandler::load_proxy(IC::isolate(this as *const IC)).deref_smi(),
                        MaybeObjectDirectHandle::new(),
                        MaybeObjectDirectHandle::new(),
                    ),
                ))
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
        let receiver_map = Handle::<Map>::with_object(
            HeapObject::map(receiver.arrow().arrow_heap_object().arrow()),
            IC::isolate(this as *const IC),
        );
        rt::object!(target_maps_and_handlers = MapsAndHandlers::construct(IC::isolate(this as *const IC)));
        FeedbackNexus::extract_maps_and_handlers(
            IC::nexus_mut(this as *mut IC),
            target_maps_and_handlers,
            &mut rt::scoped(function_51::new()).0,
        );
        if MapsAndHandlers::empty(target_maps_and_handlers) {
            let handler = DirectHandle::<Object>::from_handle(Self::load_element_handler(
                this,
                DirectHandle::<Map>::from_handle(receiver_map),
                new_load_mode,
                MaybeDirectHandle::<Map>::new(),
            ));
            IC::configure_vector_state_name_map(
                this as *mut IC,
                DirectHandle::<Name>::new(),
                DirectHandle::<Map>::from_handle(receiver_map),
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
                        cast::<DirectHandle<HeapObject>, DirectHandle<JSObject>, JSObject, HeapObject>(receiver)
                            .arrow()
                            .arrow()
                            .arrow(),
                    ),
                ))
                || is_wasm_object_heap_object(receiver.deref_heap_object())
            {
                let handler = DirectHandle::<Object>::from_handle(Self::load_element_handler(
                    this,
                    DirectHandle::<Map>::from_handle(receiver_map),
                    new_load_mode,
                    MaybeDirectHandle::<Map>::new(),
                ));
                IC::configure_vector_state_name_map(
                    this as *mut IC,
                    DirectHandle::<Name>::new(),
                    DirectHandle::<Map>::from_handle(receiver_map),
                    handler,
                );
                return;
            }
        }
        // Determine the list of receiver maps that this call site has seen,
        // adding the map that was just encountered.
        let mut old_load_mode = KeyedAccessLoadMode::InBounds;
        if !add_one_receiver_map_if_missing(target_maps_and_handlers, receiver_map) {
            old_load_mode = Self::get_keyed_access_load_mode_for(this, DirectHandle::<Map>::from_handle(receiver_map));
            if !allowed_handler_change(old_load_mode, new_load_mode) {
                IC::set_slow_stub_reason(this as *mut IC, c"same map added twice".as_ptr());
                return;
            }
        }
        // If the maximum number of receiver maps has been exceeded, use the generic
        // version of the IC.
        if MapsAndHandlers::size(target_maps_and_handlers) as i32
            > (*V8_FLAGS.p()).max_valid_polymorphic_map_count.to_i32()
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
            let handler = DirectHandle::<Object>::from_handle(Self::load_element_handler(
                this,
                DirectHandle::<Map>::from_handle(receiver_map),
                new_load_mode,
                MaybeDirectHandle::<Map>::new(),
            ));
            IC::configure_vector_state_name_map(
                this as *mut IC,
                DirectHandle::<Name>::new(),
                DirectHandle::<Map>::from_handle(receiver_map),
                handler,
            );
        } else if MapsAndHandlers::size(new_maps_and_handlers) == 1 {
            IC::configure_vector_state_name_map_maybe_object_direct_handle(
                this as *mut IC,
                DirectHandle::<Name>::new(),
                MapsAndHandlers::index(new_maps_and_handlers, 0).first,
                &MapsAndHandlers::index(new_maps_and_handlers, 0).second,
            );
        } else {
            IC::configure_vector_state_name(this as *mut IC, DirectHandle::<Name>::new(), new_maps_and_handlers);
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
            cast::<TaggedObject, Tagged<JSArray>, JSArray, Object>(receiver.deref_object()).arrow(),
        )))
    } else if is_js_typed_array(receiver.deref_object()) {
        JSTypedArray::get_length(
            cast::<TaggedObject, Tagged<JSTypedArray>, JSTypedArray, Object>(receiver.deref_object()).arrow(),
        )
    } else if is_js_object(receiver.deref_object()) {
        *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            JSObject::elements(
                cast::<TaggedObject, Tagged<JSObject>, JSObject, Object>(receiver.deref_object()).arrow(),
            )
            .arrow(),
        )) as usize
    } else if is_string(receiver.deref_object()) {
        String::length(cast::<TaggedObject, Tagged<String>, String, Object>(receiver.deref_object()).arrow()) as usize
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
    let receiver_map = DirectHandle::<Map>::with_object(
        HeapObject::map(
            cast::<DirectHandle<HeapObject>, DirectHandle<HeapObject>, HeapObject, HeapObject>(receiver)
                .arrow()
                .arrow_heap_object()
                .arrow(),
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
                if is_direct_handle_object::<Undefined, (), (), (), ()>(result_handle) {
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
    let handle_hole = is_holey_elements_kind(elements_kind);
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
                return Handle::from_handle::<Smi>(LoadHandler::load_slow(IC::isolate(this as *const IC)));
            }
            return Handle::from_handle::<Smi>(LoadHandler::load_indexed_string(
                IC::isolate(this as *const IC),
                new_load_mode,
            ));
        }
        if instance_type < instance_types::FIRST_JS_RECEIVER_TYPE {
            return Handle::from_handle::<Smi>(LoadHandler::load_slow(IC::isolate(this as *const IC)));
        }
        if instance_type == instance_types::JS_PROXY_TYPE {
            return Handle::from_handle::<Smi>(LoadHandler::load_proxy(IC::isolate(this as *const IC)));
        }
        if Map::is_access_check_needed(receiver_map.arrow().arrow().arrow()) {
            return Handle::from_handle::<Smi>(LoadHandler::load_slow(IC::isolate(this as *const IC)));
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
            return Handle::from_handle::<Smi>(LoadHandler::load_slow(IC::isolate(this as *const IC)));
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
            return Handle::from_handle::<Smi>(LoadHandler::load_element(
                IC::isolate(this as *const IC),
                elements_kind,
                is_js_array,
                new_load_mode,
            ));
        }
        let mut transition_target = DirectHandle::<Map>::new();
        if is_js_array && maybe_transition_target.to_handle(&raw mut transition_target) {
            return Handle::from_handle::<Smi>(LoadHandler::transition_and_load_element(
                IC::isolate(this as *const IC),
                Map::elements_kind(transition_target.arrow().arrow().arrow()),
                new_load_mode,
            ));
        }
        Handle::from_handle::<Smi>(LoadHandler::load_element(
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
                let PairMapDirectHandle { first: old_map, second: maybe_old_handler } = begin.deref();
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
                    <span<DirectHandle<Map>>>::from_r(MapsAndHandlers::maps(old_maps_and_handlers)),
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
                                MaybeDirectHandle::<Map>::from_handle::<Map>(handle::<Tagged<Map>, Map>(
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
                                MaybeDirectHandle::<Map>::new(),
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
        *name_out = Handle::<Name>::from_handle::<InternalizedString>(FactoryBase::<Factory>::undefined_string(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ));
        return KeyType::Name;
    }
    if key.deref_object().base.eq(roots.null_value().base.base.base) {
        *name_out = Handle::<Name>::from_handle::<InternalizedString>(FactoryBase::<Factory>::null_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ));
        return KeyType::Name;
    }
    if key.deref_object().base.eq(roots.true_value().base.base.base) {
        *name_out = Handle::<Name>::from_handle::<InternalizedString>(FactoryBase::<Factory>::true_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ));
        return KeyType::Name;
    }
    if key.deref_object().base.eq(roots.false_value().base.base.base) {
        *name_out = Handle::<Name>::from_handle::<InternalizedString>(FactoryBase::<Factory>::false_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ));
        return KeyType::Name;
    }
    if is_smi_object(key.deref_object()) {
        *index_out = Smi::to_int(key.deref_object()) as isize;
        return KeyType::IntPtr;
    }
    if is_heap_number(key.deref_object()) {
        let num =
            HeapNumber::value(cast::<TaggedObject, Tagged<HeapNumber>, HeapNumber, Object>(key.deref_object()).arrow());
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
        key = Handle::<Object>::from_handle::<String>(Factory::internalize_string_string(
            Isolate::factory(isolate),
            cast::<Handle<Object>, Handle<String>, String, Object>(key),
        ));
        let mut maybe_array_index: u32 = 0;
        if String::as_array_index(
            cast::<TaggedObject, Tagged<String>, String, Object>(key.deref_object()).arrow(),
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
        *name_out = Handle::<Name>::from_handle::<String>(cast::<Handle<Object>, Handle<String>, String, Object>(key));
        return KeyType::Name;
    }
    if is_symbol(key.deref_object()) {
        *name_out = Handle::<Name>::from_handle::<Symbol>(cast::<Handle<Object>, Handle<Symbol>, Symbol, Object>(key));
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
    if !(*V8_FLAGS.p()).use_ic.to_bool() || matches!(state, InlineCacheState::NO_FEEDBACK) {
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
        object: DirectHandle<UnionHeapNumberBigInt>,
        key: DirectHandle<Object>,
        is_found: *mut bool,
    ) -> MaybeDirectHandle<Object> {
        let mut result = DirectHandle::<Object>::new();
        if IC::is_keyed_load_ic(this as *const IC) {
            if !Runtime::get_object_property(
                IC::isolate(this as *const IC),
                object,
                key,
                DirectHandle::<UnionHeapNumberBigInt>::new(),
                is_found,
            )
            .to(&raw mut result)
            {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
        } else if !Runtime::has_property(
            IC::isolate(this as *const IC),
            DirectHandle::<Object>::from_direct_handle_js_any(object),
            key,
        )
        .to(&raw mut result)
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        MaybeDirectHandle::from_direct_handle(result)
    }

    pub unsafe fn load_name(
        this: *mut Self,
        object: Handle<UnionHeapNumberBigInt>,
        key: DirectHandle<Object>,
        name: Handle<Name>,
    ) -> MaybeDirectHandle<Object> {
        let mut load_handle = DirectHandle::<Object>::new();
        if !LoadIC::load(this as *mut LoadIC, object, name, true, DirectHandle::<UnionHeapNumberBigInt>::new())
            .to(&raw mut load_handle)
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        if IC::vector_needs_update(this as *mut IC) {
            IC::configure_vector_state(this as *mut IC, InlineCacheState::MEGAMORPHIC, key);
            IC::trace_ic(this as *mut IC, c"LoadIC".as_ptr(), key);
        }
        MaybeDirectHandle::from_direct_handle(load_handle)
    }

    pub unsafe fn load(
        this: *mut Self,
        object: Handle<UnionHeapNumberBigInt>,
        key: Handle<Object>,
    ) -> MaybeDirectHandle<Object> {
        if migrate_deprecated(IC::isolate(this as *const IC), DirectHandle::<Object>::from_handle_js_any(object)) {
            return Self::runtime_load(
                this,
                DirectHandle::<UnionHeapNumberBigInt>::from_handle(object),
                DirectHandle::<Object>::from_handle(key),
                std::ptr::null_mut::<bool>(),
            );
        }
        let mut maybe_index: isize = 0;
        let mut maybe_name = Handle::<Name>::new();
        let key_type = try_convert_key(key, IC::isolate(this as *const IC), &raw mut maybe_index, &raw mut maybe_name);
        if matches!(key_type, KeyType::Name) {
            return Self::load_name(this, object, DirectHandle::<Object>::from_handle(key), maybe_name);
        }
        let mut is_found = false;
        let result = Self::runtime_load(
            this,
            DirectHandle::<UnionHeapNumberBigInt>::from_handle(object),
            DirectHandle::<Object>::from_handle(key),
            &raw mut is_found,
        );
        let mut index: usize = 0;
        if matches!(key_type, KeyType::IntPtr)
            && can_cache(DirectHandle::<Object>::from_handle_js_any(object), IC::state(this as *const IC))
            && int_ptr_key_to_size(
                maybe_index,
                DirectHandle::<HeapObject>::from_handle(cast::<
                    Handle<UnionHeapNumberBigInt>,
                    Handle<HeapObject>,
                    HeapObject,
                    UnionHeapNumberBigInt,
                >(object)),
                &raw mut index,
            )
        {
            let receiver = DirectHandle::<HeapObject>::from_handle(cast::<
                Handle<UnionHeapNumberBigInt>,
                Handle<HeapObject>,
                HeapObject,
                UnionHeapNumberBigInt,
            >(object));
            let load_mode = get_new_keyed_load_mode(IC::isolate(this as *const IC), receiver, index, is_found, result);
            Self::update_load_element(this, receiver, load_mode);
            if IC::is_vector_set(this as *mut IC) {
                IC::trace_ic(this as *mut IC, c"LoadIC".as_ptr(), DirectHandle::<Object>::from_handle(key));
            }
        }
        if IC::vector_needs_update(this as *mut IC) {
            IC::configure_vector_state(
                this as *mut IC,
                InlineCacheState::MEGAMORPHIC,
                DirectHandle::<Object>::from_handle(key),
            );
            IC::trace_ic(this as *mut IC, c"LoadIC".as_ptr(), DirectHandle::<Object>::from_handle(key));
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
        let mut receiver = cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(object);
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
                            .is_identical_to_direct_handle::<UnionHeapNumberBigInt>(
                                LookupIterator::lookup_start_object(it),
                            )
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
                        if receiver.is_identical_to_direct_handle::<JSObject>(holder) {
                            LookupIterator::prepare_for_data_property(it, value);
                            // The previous receiver map might just have been deprecated,
                            // so reload it.
                            IC::update_lookup_start_object_map(
                                this as *mut IC,
                                DirectHandle::<Object>::from_direct_handle_js_receiver(receiver),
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
                            return LookupIterator::get_holder::<Object>(it)
                                .is_identical_to_direct_handle::<Union<JSReceiver, Null>>(
                                    PrototypeIterator::get_current_with_iterator::<Union<JSReceiver, Null>>(iter),
                                );
                        }
                        if LookupIterator::holder_is_receiver_or_hidden_prototype(it) {
                            return false;
                        }
                        if LookupIterator::extending_non_extensible(it, receiver) {
                            return false;
                        }
                        let rec = cast::<
                            DirectHandle<JSReceiver>,
                            DirectHandleJSProxy,
                            Union<JSObject, JSProxy>,
                            JSReceiver,
                        >(receiver);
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
                        let rec = cast::<
                            DirectHandle<JSReceiver>,
                            DirectHandleJSProxy,
                            Union<JSObject, JSProxy>,
                            JSReceiver,
                        >(receiver);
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
        // Look up in script context table.
        let str_name = DirectHandle::<String>::from_handle(cast::<Handle<Name>, Handle<String>, String, Name>(name));
        let global = Isolate::global_object(IC::isolate(this as *const IC));
        let script_contexts = DirectHandle::<ScriptContextTable>::with_object(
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
                let isolate = IC::isolate(this as *const IC);
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::ConstAssign)
                            .deref()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            if Context::is_element_tdz_hole(script_context.arrow(), lookup_result.slot_index) {
                // Do not install stubs and stay pre-monomorphic for uninitialized
                // accesses.
                let isolate = IC::isolate(this as *const IC);
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_reference_error_with_args_name(
                            Isolate::factory(isolate),
                            MessageTemplate::AccessedUninitializedVariable,
                            name,
                        )
                        .deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            let use_ic = !matches!(IC::state(this as *const IC), InlineCacheState::NO_FEEDBACK)
                && (*V8_FLAGS.p()).use_ic.to_bool();
            if use_ic {
                if !FeedbackNexus::configure_lexical_var_mode(
                    IC::nexus_mut(this as *mut IC),
                    lookup_result.context_index,
                    lookup_result.slot_index,
                    is_immutable_lexical_variable_mode(lookup_result.mode),
                ) {
                    IC::set_cache(
                        this as *mut IC,
                        DirectHandle::<Name>::from_handle(name),
                        Handle::<Object>::from_handle::<Smi>(StoreHandler::store_slow_isolate(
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
                DirectHandle::<Context>::from_handle(handle::<Tagged<Context>, Context>(
                    script_context,
                    IC::isolate(this as *const IC),
                )),
                lookup_result.slot_index,
                value,
                IC::isolate(this as *const IC),
            );
            return MaybeDirectHandle::from_direct_handle(value);
        }
        StoreIC::store(
            this as *mut StoreIC,
            Handle::<UnionHeapNumberBigInt>::from_handle::<JSGlobalObject>(global),
            name,
            value,
            StoreOrigin::Named,
        )
    }
}

pub unsafe fn define_own_data_property(
    it: *mut LookupIterator,
    original_state: LookupIteratorState,
    value: DirectHandle<UnionHeapNumberBigInt>,
    should_throw: Maybe<ShouldThrow>,
    store_origin: StoreOrigin,
) -> Maybe<bool> {
    // It should not be possible to call define_own_data_property in a
    // contextual store (indicated by is_js_global_object()).
    // Handle special cases that can't be handled by
    // define_own_property_ignore_attributes first.
    match LookupIterator::state(it) {
        LookupIteratorState::JSPROXY => {
            let mut new_desc = PropertyDescriptor::new();
            PropertyDescriptor::set_value(&raw mut new_desc, value);
            PropertyDescriptor::set_writable(&raw mut new_desc, true);
            PropertyDescriptor::set_enumerable(&raw mut new_desc, true);
            PropertyDescriptor::set_configurable(&raw mut new_desc, true);
            // TODO(joyee): this will start the lookup again. Ideally we should
            // implement something that reuses the existing LookupIterator.
            return JSProxy::define_own_property(
                LookupIterator::isolate(it),
                LookupIterator::get_holder::<JSProxy>(it),
                DirectHandle::<Object>::from_direct_handle_name(LookupIterator::get_name(it)),
                &raw mut new_desc,
                should_throw,
            );
        }
        LookupIteratorState::WASM_OBJECT => {
            return_failure!(LookupIterator::isolate(it), ShouldThrow::ThrowOnError);
        }
        // When lazy feedback is disabled, the original state could be different
        // while the object is already prepared for TRANSITION.
        LookupIteratorState::TRANSITION => match original_state {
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
            LookupIteratorState::ACCESS_CHECK | LookupIteratorState::NOT_FOUND => {
                return Object::add_data_property(
                    it,
                    DirectHandle::<Object>::from_direct_handle_js_any(value),
                    NONE,
                    nothing_should_throw(),
                    store_origin,
                    EnforceDefineSemantics::Define,
                );
            }
        },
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
        DirectHandle::<Object>::from_direct_handle_js_any(value),
        NONE,
        should_throw,
        AccessorInfoHandling::DONT_FORCE_FIELD,
        EnforceDefineSemantics::Define,
        store_origin,
        MaybeDirectHandle::<Object>::new(),
    )
}

impl StoreIC {
    pub unsafe fn store(
        this: *mut Self,
        object: Handle<UnionHeapNumberBigInt>,
        name: Handle<Name>,
        value: DirectHandle<Object>,
        store_origin: StoreOrigin,
    ) -> MaybeDirectHandle<Object> {
        // TODO(verwaest): Let set_property do the migration, since storing a property
        // might deprecate the current map again, if value does not fit.
        if migrate_deprecated(IC::isolate(this as *const IC), DirectHandle::<Object>::from_handle_js_any(object)) {
            // KeyedStoreIC should handle define_keyed_own_ic with deprecated maps directly
            // instead of reusing this method.
            rt::local!(key = PropertyKey::construct_handle(IC::isolate(this as *const IC), name));
            if IC::is_define_named_own_ic(this as *const IC) {
                maybe_return_null!(JSReceiver::create_data_property_js_any(
                    IC::isolate(this as *const IC),
                    DirectHandle::<UnionHeapNumberBigInt>::from_handle(object),
                    *key,
                    value,
                    nothing_should_throw()
                ));
            } else {
                rt::local!(
                    it = LookupIterator::construct_with_key(
                        IC::isolate(this as *const IC),
                        DirectHandle::<UnionHeapNumberBigInt>::from_handle(object),
                        *key,
                        LookupIteratorConfiguration::DEFAULT
                    )
                );
                maybe_return_null!(Object::set_property(it, value, StoreOrigin::Named, nothing_should_throw()));
            }
            return MaybeDirectHandle::from_direct_handle(value);
        }
        let mut use_ic =
            !matches!(IC::state(this as *const IC), InlineCacheState::NO_FEEDBACK) && (*V8_FLAGS.p()).use_ic.to_bool();
        // If the object is undefined or null it's illegal to try to set any
        // properties on it; throw a type_error in that case.
        if is_null_or_undefined(object.deref_3().base) {
            if use_ic {
                IC::update_lookup_start_object_map(this as *mut IC, DirectHandle::<Object>::from_handle_js_any(object));
                IC::set_cache(
                    this as *mut IC,
                    DirectHandle::<Name>::from_handle(name),
                    Handle::<Object>::from_handle::<Smi>(StoreHandler::store_slow_isolate(
                        IC::isolate(this as *const IC),
                        KeyedAccessStoreMode::InBounds,
                    )),
                );
                IC::trace_ic(this as *mut IC, c"StoreIC".as_ptr(), DirectHandle::<Object>::from_handle_name(name));
            }
            return IC::type_error(
                this as *mut IC,
                MessageTemplate::NonObjectPropertyStoreWithProperty,
                Handle::<Object>::from_handle::<Name>(name),
                Handle::<Object>::from_handle::<UnionHeapNumberBigInt>(object),
            );
        }
        JSObject::make_prototypes_fast(
            DirectHandle::<Object>::from_handle_js_any(object),
            WhereToStart::StartAtPrototype,
            IC::isolate(this as *const IC),
        );
        rt::local!(key = PropertyKey::construct_handle(IC::isolate(this as *const IC), name));
        rt::local!(
            it = LookupIterator::construct_with_key(
                IC::isolate(this as *const IC),
                DirectHandle::<UnionHeapNumberBigInt>::from_handle(object),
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
                let can_store = JSReceiver::check_private_name_store(it, IC::is_define_keyed_own_ic(this as *const IC));
                maybe_return_null!(can_store);
                if !Maybe::<bool>::from_just(&raw const can_store) {
                    return MaybeDirectHandle::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
                        Isolate::factory(IC::isolate(this as *const IC)) as *mut FactoryBase<Factory>,
                    ));
                }
                // Restart the lookup iterator updated by check_private_name_store() for
                // update_caches() to handle access checks.
                if use_ic && is_access_check_needed(object.deref_3().base) {
                    LookupIterator::restart(it);
                }
            }
            // IC handling of private fields/symbols stores on JSProxy is not
            // supported.
            if is_js_proxy(object.deref_3().base) {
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
            && is_js_object(object.deref_3().base)
            && !JSObject::has_named_interceptor(
                cast::<Handle<UnionHeapNumberBigInt>, Handle<JSObject>, JSObject, UnionHeapNumberBigInt>(object)
                    .arrow()
                    .arrow(),
            )
        {
            let can_define = JSObject::check_if_can_define_as_configurable(
                IC::isolate(this as *const IC),
                it,
                value,
                nothing_should_throw(),
            );
            maybe_return_null!(can_define);
            if !Maybe::<bool>::from_just(&raw const can_define) {
                return MaybeDirectHandle::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
                    Isolate::factory(IC::isolate(this as *const IC)) as *mut FactoryBase<Factory>,
                ));
            }
            // Restart the lookup iterator updated by check_if_can_define_as_configurable()
            // for update_caches() to handle access checks.
            if use_ic && is_access_check_needed(object.deref_3().base) {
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
                cast::<DirectHandle<Object>, DirectHandle<UnionHeapNumberBigInt>, UnionHeapNumberBigInt, Object>(value),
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
            && is_js_object(LookupIterator::get_receiver(lookup).deref_3().base)
            && may_have_typed_array_in_prototype_chain(
                IC::isolate(this as *const IC),
                cast::<DirectHandle<UnionHeapNumberBigInt>, DirectHandle<JSObject>, JSObject, UnionHeapNumberBigInt>(
                    LookupIterator::get_receiver(lookup),
                ),
            ) {
            // Make sure we don't handle this in IC if there's any JSTypedArray in
            // the {receiver}'s prototype chain, since that prototype is going to
            // swallow all stores that are out-of-bounds for said prototype, and we
            // just let the runtime deal with the complexity of this.
            IC::set_slow_stub_reason(this as *mut IC, c"typed array in the prototype chain".as_ptr());
            MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<Smi>(StoreHandler::store_slow_isolate(
                IC::isolate(this as *const IC),
                KeyedAccessStoreMode::InBounds,
            )))
        } else if Self::lookup_for_write(this, lookup, value, store_origin) {
            if IC::is_store_global_ic(this as *const IC) {
                if matches!(LookupIterator::state(lookup), LookupIteratorState::DATA)
                    && LookupIterator::get_receiver(lookup)
                        .is_identical_to_direct_handle::<Object>(LookupIterator::get_holder::<Object>(lookup))
                {
                    // Now update the cell in the feedback vector.
                    FeedbackNexus::configure_property_cell_mode(
                        IC::nexus_mut(this as *mut IC),
                        LookupIterator::get_property_cell(lookup),
                    );
                    IC::trace_ic(
                        this as *mut IC,
                        c"StoreGlobalIC".as_ptr(),
                        DirectHandle::<Object>::from_direct_handle_name(LookupIterator::get_name(lookup)),
                    );
                    return;
                }
                // See comment in LoadIC::update_caches: own DATA properties above use
                // PropertyCell on the JSGlobalObject directly, whereas other handlers
                // (e.g. prototype accessors) substitute global_proxy as the receiver,
                // which may have been rebound to a cross-origin context upon detachment.
                if JSGlobalObject::is_detached(
                    cast::<
                        TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                        Tagged<JSGlobalObject>,
                        JSGlobalObject,
                        UnionHeapNumberBigInt,
                    >(LookupIterator::get_receiver(lookup).deref_3())
                    .arrow(),
                ) {
                    IC::set_slow_stub_reason(this as *mut IC, c"detached global object".as_ptr());
                    IC::set_cache(
                        this as *mut IC,
                        LookupIterator::get_name(lookup),
                        Handle::<Object>::from_handle::<Smi>(StoreHandler::store_slow_isolate(
                            IC::isolate(this as *const IC),
                            KeyedAccessStoreMode::InBounds,
                        )),
                    );
                    IC::trace_ic(
                        this as *mut IC,
                        c"StoreGlobalIC".as_ptr(),
                        DirectHandle::<Object>::from_direct_handle_name(LookupIterator::get_name(lookup)),
                    );
                    return;
                }
            }
            Self::compute_handler(this, lookup)
        } else {
            IC::set_slow_stub_reason(this as *mut IC, c"LookupForWrite said 'false'".as_ptr());
            MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<Smi>(StoreHandler::store_slow_isolate(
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
            DirectHandle::<Object>::from_direct_handle_name(LookupIterator::get_name(lookup)),
        );
    }

    pub unsafe fn compute_handler(this: *mut Self, lookup: *mut LookupIterator) -> MaybeObjectHandle {
        match LookupIterator::state(lookup) {
            LookupIteratorState::TRANSITION => {
                let store_target = LookupIterator::get_store_target::<JSObject>(lookup);
                if is_js_global_object_heap_object(store_target.deref().base) {
                    if IC::is_define_keyed_own_ic(this as *const IC) {
                        return MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<Smi>(
                            StoreHandler::store_slow_isolate(
                                IC::isolate(this as *const IC),
                                KeyedAccessStoreMode::InBounds,
                            ),
                        ));
                    }
                    let smi_handler = StoreHandler::store_global_proxy(IC::isolate(this as *const IC));
                    let handler = StoreHandler::store_through_prototype(
                        IC::isolate(this as *const IC),
                        DirectHandle::<Map>::from_handle(IC::lookup_start_object_map(this as *mut IC)),
                        DirectHandle::<JSReceiver>::from_direct_handle_js_object(store_target),
                        smi_handler.deref_smi(),
                        MaybeObjectDirectHandle::weak(DirectHandle::<Object>::from_direct_handle_property_cell(
                            LookupIterator::transition_cell(lookup),
                        )),
                        MaybeObjectDirectHandle::new(),
                    );
                    return MaybeObjectHandle::with_object(handler);
                }
                // Dictionary-to-fast transitions are not expected and not supported.
                if IC::is_any_define_own(this as *const IC) {
                    return StoreHandler::store_own_transition(
                        IC::isolate(this as *const IC),
                        indirect_handle_with_isolate::<Map>(
                            LookupIterator::transition_map(lookup),
                            IC::isolate(this as *const IC),
                        ),
                    );
                }
                StoreHandler::store_transition(
                    IC::isolate(this as *const IC),
                    indirect_handle_with_isolate::<Map>(
                        LookupIterator::transition_map(lookup),
                        IC::isolate(this as *const IC),
                    ),
                )
            }
            LookupIteratorState::INTERCEPTOR => {
                let holder = LookupIterator::get_holder::<JSObject>(lookup);
                let info = DirectHandle::<InterceptorInfo>::with_object(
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
                        // This is a contextual store to an interceptor object. Use slow
                        // handler because before calling the setter callback we need to
                        // check whether the property exists. See
                        // https://tc39.es/ecma262/#sec-object-environment-records-setmutablebinding-n-v-s
                        let smi_handler = StoreHandler::store_slow_isolate(
                            IC::isolate(this as *const IC),
                            KeyedAccessStoreMode::InBounds,
                        );
                        return MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<Smi>(smi_handler));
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
                            DirectHandle::<Map>::from_handle(IC::lookup_start_object_map(this as *mut IC)),
                            info,
                        );
                        return MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<StoreHandler>(handler));
                    }
                    let smi_handler = StoreHandler::store_slow_isolate(
                        IC::isolate(this as *const IC),
                        KeyedAccessStoreMode::InBounds,
                    );
                    return MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<Smi>(smi_handler));
                }
                // If the interceptor is a getter/query interceptor on the prototype
                // chain, return an invalidatable slow handler so it can turn fast
                // if the interceptor is masked by a regular property later.
                // Note, that in this case we don't need to call the setter callback
                // at all, we just need to query the interceptor to ensure that the
                // property does not exist or it's writable.
                // TODO(ishell): consider creating an appropriate simple store handler
                // instead of Slow when possible.
                let holder_for_api = DirectHandle::<JSObject>::with_object(
                    LookupIterator::get_holder_for_api(lookup),
                    IC::isolate(this as *const IC),
                );
                let smi_handler = StoreHandler::store_slow(KeyedAccessStoreMode::InBounds);
                let handler = StoreHandler::store_through_prototype(
                    IC::isolate(this as *const IC),
                    DirectHandle::<Map>::from_handle(IC::lookup_start_object_map(this as *mut IC)),
                    DirectHandle::<JSReceiver>::from_direct_handle_js_object(holder_for_api),
                    smi_handler,
                    MaybeObjectDirectHandle::new(),
                    MaybeObjectDirectHandle::new(),
                );
                MaybeObjectHandle::with_object(handler)
            }
            LookupIteratorState::ACCESSOR => {
                // This is currently guaranteed by checks in StoreIC::Store.
                let receiver = cast::<
                    DirectHandle<UnionHeapNumberBigInt>,
                    DirectHandle<JSReceiver>,
                    JSReceiver,
                    UnionHeapNumberBigInt,
                >(LookupIterator::get_receiver(lookup));
                let holder = indirect_handle_with_isolate::<JSObject>(
                    LookupIterator::get_holder::<JSObject>(lookup),
                    IC::isolate(this as *const IC),
                );
                if IC::is_any_define_own(this as *const IC) {
                    IC::set_slow_stub_reason(this as *mut IC, c"define own with existing accessor".as_ptr());
                    return MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<Smi>(
                        StoreHandler::store_slow_isolate(
                            IC::isolate(this as *const IC),
                            KeyedAccessStoreMode::InBounds,
                        ),
                    ));
                }
                if !JSReceiver::has_fast_properties(holder.arrow().arrow() as *const JSReceiver) {
                    IC::set_slow_stub_reason(this as *mut IC, c"accessor on slow map".as_ptr());
                    return MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<Smi>(
                        StoreHandler::store_slow_isolate(
                            IC::isolate(this as *const IC),
                            KeyedAccessStoreMode::InBounds,
                        ),
                    ));
                }
                let accessors = LookupIterator::get_accessors(lookup);
                if is_accessor_info(accessors.deref_object()) {
                    let info =
                        cast::<DirectHandle<Object>, DirectHandle<AccessorInfo>, AccessorInfo, Object>(accessors);
                    if !AccessorInfo::has_setter(info.arrow().arrow().arrow(), IC::isolate(this as *const IC)) {
                        IC::set_slow_stub_reason(this as *mut IC, c"setter == kNullAddress".as_ptr());
                        return MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<Smi>(
                            StoreHandler::store_slow_isolate(
                                IC::isolate(this as *const IC),
                                KeyedAccessStoreMode::InBounds,
                            ),
                        ));
                    }
                    if !LookupIterator::holder_is_receiver_or_hidden_prototype(lookup) {
                        IC::set_slow_stub_reason(this as *mut IC, c"native data property in prototype chain".as_ptr());
                        return MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<Smi>(
                            StoreHandler::store_slow_isolate(
                                IC::isolate(this as *const IC),
                                KeyedAccessStoreMode::InBounds,
                            ),
                        ));
                    }
                    let smi_handler = StoreHandler::store_native_data_property(
                        IC::isolate(this as *const IC),
                        LookupIterator::get_accessor_index(lookup),
                    );
                    if receiver.is_identical_to::<JSObject>(holder) {
                        return MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<Smi>(smi_handler));
                    }
                    return MaybeObjectHandle::with_object(StoreHandler::store_through_prototype(
                        IC::isolate(this as *const IC),
                        DirectHandle::<Map>::from_handle(IC::lookup_start_object_map(this as *mut IC)),
                        DirectHandle::<JSReceiver>::from_handle_js_object(holder),
                        smi_handler.deref_smi(),
                        MaybeObjectDirectHandle::new(),
                        MaybeObjectDirectHandle::new(),
                    ));
                } else if is_accessor_pair(accessors.deref_object()) {
                    let accessor_pair =
                        cast::<DirectHandle<Object>, DirectHandle<AccessorPair>, AccessorPair, Object>(accessors);
                    let setter = Handle::<Object>::with_object_object(
                        AccessorPair::setter(accessor_pair.arrow().arrow().arrow()),
                        IC::isolate(this as *const IC),
                    );
                    if !is_callable_js_function(setter.deref_object())
                        && !is_function_template_info(setter.deref_object())
                    {
                        IC::set_slow_stub_reason(this as *mut IC, c"setter not a function".as_ptr());
                        return MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<Smi>(
                            StoreHandler::store_slow_isolate(
                                IC::isolate(this as *const IC),
                                KeyedAccessStoreMode::InBounds,
                            ),
                        ));
                    }
                    if (is_function_template_info(setter.deref_object())
                        && FunctionTemplateInfo::break_at_entry(
                            cast::<TaggedObject, Tagged<FunctionTemplateInfo>, FunctionTemplateInfo, Object>(
                                setter.deref_object(),
                            )
                            .arrow(),
                            IC::isolate(this as *const IC),
                        ))
                        || (is_js_function(setter.deref_object())
                            && SharedFunctionInfo::break_at_entry(
                                JSFunction::shared(
                                    cast::<TaggedObject, Tagged<JSFunction>, JSFunction, Object>(setter.deref_object())
                                        .arrow(),
                                )
                                .arrow(),
                                IC::isolate(this as *const IC),
                            ))
                    {
                        return MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<Smi>(
                            StoreHandler::store_slow_isolate(
                                IC::isolate(this as *const IC),
                                KeyedAccessStoreMode::InBounds,
                            ),
                        ));
                    }
                    rt::local!(
                        CallOptimization,
                        call_optimization =
                            CallOptimization::construct::<Isolate>(IC::isolate(this as *const IC), setter)
                    );
                    if CallOptimization::is_simple_api_call(call_optimization) {
                        let mut holder_lookup = HolderLookup::HolderNotFound;
                        let api_holder =
                            DirectHandle::<JSObject>::from_handle(CallOptimization::lookup_holder_of_expected_type::<
                                Isolate,
                            >(
                                call_optimization,
                                IC::isolate(this as *const IC),
                                DirectHandle::<Map>::from_handle(IC::lookup_start_object_map(this as *mut IC)),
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
                                DirectHandle::<Map>::from_handle(IC::lookup_start_object_map(this as *mut IC)),
                                DirectHandle::<JSReceiver>::from_handle_js_object(holder),
                                smi_handler.deref_smi(),
                                MaybeObjectDirectHandle::weak(
                                    DirectHandle::<Object>::from_direct_handle_function_template_info(
                                        CallOptimization::api_call_info(call_optimization),
                                    ),
                                ),
                                MaybeObjectDirectHandle::weak(
                                    DirectHandle::<Object>::from_direct_handle_native_context(accessor_context),
                                ),
                            ));
                        }
                        IC::set_slow_stub_reason(this as *mut IC, c"incompatible receiver".as_ptr());
                        return MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<Smi>(
                            StoreHandler::store_slow_isolate(
                                IC::isolate(this as *const IC),
                                KeyedAccessStoreMode::InBounds,
                            ),
                        ));
                    } else if is_function_template_info(setter.deref_object()) {
                        IC::set_slow_stub_reason(this as *mut IC, c"setter non-simple template".as_ptr());
                        return MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<Smi>(
                            StoreHandler::store_slow_isolate(
                                IC::isolate(this as *const IC),
                                KeyedAccessStoreMode::InBounds,
                            ),
                        ));
                    }
                    if receiver.is_identical_to::<JSObject>(holder) {
                        return MaybeObjectHandle::weak(Handle::<Object>::from_handle::<AccessorPair>(
                            indirect_handle_with_isolate::<AccessorPair>(accessor_pair, IC::isolate(this as *const IC)),
                        ));
                    }
                    return MaybeObjectHandle::with_object(StoreHandler::store_through_prototype(
                        IC::isolate(this as *const IC),
                        DirectHandle::<Map>::from_handle(IC::lookup_start_object_map(this as *mut IC)),
                        DirectHandle::<JSReceiver>::from_handle_js_object(holder),
                        StoreHandler::store_accessor_from_prototype(IC::isolate(this as *const IC)).deref_smi(),
                        MaybeObjectDirectHandle::weak(DirectHandle::<Object>::from_handle(setter)),
                        MaybeObjectDirectHandle::new(),
                    ));
                }
                MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<Smi>(StoreHandler::store_slow_isolate(
                    IC::isolate(this as *const IC),
                    KeyedAccessStoreMode::InBounds,
                )))
            }
            LookupIteratorState::DATA => {
                // This is currently guaranteed by checks in StoreIC::Store.
                let holder = LookupIterator::get_holder::<JSObject>(lookup);
                // -------------- Elements (for TypedArrays) -------------
                if LookupIterator::is_element_with_object(
                    lookup,
                    <Tagged<JSReceiver>>::from_tagged::<JSObject>(holder.deref()),
                ) {
                    return MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<Smi>(
                        StoreHandler::store_slow_isolate(
                            IC::isolate(this as *const IC),
                            KeyedAccessStoreMode::InBounds,
                        ),
                    ));
                }
                if LookupIterator::is_dictionary_holder(lookup) {
                    if is_js_global_object_heap_object(holder.deref().base) {
                        if IC::is_any_define_own(this as *const IC) {
                            return MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<Smi>(
                                StoreHandler::store_slow_isolate(
                                    IC::isolate(this as *const IC),
                                    KeyedAccessStoreMode::InBounds,
                                ),
                            ));
                        }
                        let smi_handler = StoreHandler::store_global_proxy(IC::isolate(this as *const IC));
                        let handler = StoreHandler::store_through_prototype(
                            IC::isolate(this as *const IC),
                            DirectHandle::<Map>::from_handle(IC::lookup_start_object_map(this as *mut IC)),
                            DirectHandle::<JSReceiver>::from_direct_handle_js_object(holder),
                            smi_handler.deref_smi(),
                            MaybeObjectDirectHandle::weak(DirectHandle::<Object>::from_direct_handle_property_cell(
                                LookupIterator::get_property_cell(lookup),
                            )),
                            MaybeObjectDirectHandle::new(),
                        );
                        return MaybeObjectHandle::with_object(handler);
                    }
                    let handler = StoreHandler::store_normal(IC::isolate(this as *const IC));
                    return MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<Smi>(handler));
                }
                // -------------- Fields --------------
                if matches!(LookupIterator::property_details(lookup).location(), PropertyLocation::Field) {
                    let descriptor = LookupIterator::get_field_descriptor_index(lookup);
                    let index = LookupIterator::get_field_index(lookup);
                    return MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<Smi>(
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
                IC::set_slow_stub_reason(this as *mut IC, c"constant property".as_ptr());
                MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<Smi>(StoreHandler::store_slow_isolate(
                    IC::isolate(this as *const IC),
                    KeyedAccessStoreMode::InBounds,
                )))
            }
            LookupIteratorState::JSPROXY => {
                let receiver = cast::<
                    DirectHandle<UnionHeapNumberBigInt>,
                    DirectHandle<JSReceiver>,
                    JSReceiver,
                    UnionHeapNumberBigInt,
                >(LookupIterator::get_receiver(lookup));
                let holder = indirect_handle_with_isolate::<JSProxy>(
                    LookupIterator::get_holder::<JSProxy>(lookup),
                    IC::isolate(this as *const IC),
                );
                // is_define_named_own_ic() is true when we are defining public fields on a
                // Proxy. is_define_keyed_own_ic() is true when we are defining computed
                // fields in a Proxy. In these cases use the slow stub to invoke the
                // define trap.
                if IC::is_define_named_own_ic(this as *const IC) || IC::is_define_keyed_own_ic(this as *const IC) {
                    return MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<Smi>(
                        StoreHandler::store_slow_isolate(
                            IC::isolate(this as *const IC),
                            KeyedAccessStoreMode::InBounds,
                        ),
                    ));
                }
                MaybeObjectHandle::with_object(StoreHandler::store_proxy_with_isolate_and_receiver_map(
                    IC::isolate(this as *const IC),
                    DirectHandle::<Map>::from_handle(IC::lookup_start_object_map(this as *mut IC)),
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
            rt::temp!(t, function_51);
            FeedbackNexus::extract_maps_and_handlers(IC::nexus_mut(this as *mut IC), target_maps_and_handlers, {
                function_51::construct_2::<UpdateStoreElementClosure>(t.p(), UpdateStoreElementClosure { this_: this });
                t.live()
            });
        }
        if MapsAndHandlers::empty(target_maps_and_handlers) {
            let mut monomorphic_map = DirectHandle::<Map>::from_handle(receiver_map);
            // If we transitioned to a map that is a more general map than incoming
            // then use the new map.
            if IC::is_transition_of_monomorphic_target(this as *mut IC, receiver_map.deref(), new_receiver_map.deref())
            {
                monomorphic_map = DirectHandle::<Map>::from_handle(new_receiver_map);
            }
            let handler = DirectHandle::<Object>::from_handle(Self::store_element_handler(
                this,
                monomorphic_map,
                store_mode,
                MaybeDirectHandleSmi::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            ));
            IC::configure_vector_state_name_map(this as *mut IC, DirectHandle::<Name>::new(), monomorphic_map, handler);
            return;
        }
        let range = MapsAndHandlers::maps(target_maps_and_handlers);
        for map in rt::values(range.begin(), range.end()) {
            if !map.is_null()
                && Map::instance_type(map.arrow().arrow().arrow()) == instance_types::JS_PRIMITIVE_WRAPPER_TYPE
            {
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
            let transitioned_receiver_map = DirectHandle::<Map>::from_handle(new_receiver_map);
            if IC::is_transition_of_monomorphic_target(
                this as *mut IC,
                previous_receiver_map.deref(),
                transitioned_receiver_map.deref(),
            ) {
                // If the "old" and "new" maps are in the same elements map family, or
                // if they at least come from the same origin for a transitioning store,
                // stay MONOMORPHIC and use the map for the most generic ElementsKind.
                let handler = DirectHandle::<Object>::from_handle(Self::store_element_handler(
                    this,
                    transitioned_receiver_map,
                    store_mode,
                    MaybeDirectHandleSmi::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
                ));
                IC::configure_vector_state_name_map(
                    this as *mut IC,
                    DirectHandle::<Name>::new(),
                    transitioned_receiver_map,
                    handler,
                );
                return;
            }
            // If there is no transition and if we have seen the same map earlier and
            // there is only a change in the store_mode we can still stay monomorphic.
            if receiver_map.base.is_identical_to::<Map>(previous_receiver_map)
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
                let handler = DirectHandle::<Object>::from_handle(Self::store_element_handler(
                    this,
                    DirectHandle::<Map>::from_handle(receiver_map),
                    store_mode,
                    MaybeDirectHandleSmi::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
                ));
                IC::configure_vector_state_name_map(
                    this as *mut IC,
                    DirectHandle::<Name>::new(),
                    DirectHandle::<Map>::from_handle(receiver_map),
                    handler,
                );
                return;
            }
        }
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
        if MapsAndHandlers::size(target_maps_and_handlers) as i32
            > (*V8_FLAGS.p()).max_valid_polymorphic_map_count.to_i32()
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
                    external_arrays = external_arrays.wrapping_add(1);
                }
            }
            if external_arrays != 0 && external_arrays != MapsAndHandlers::size(target_maps_and_handlers) {
                IC::set_slow_stub_reason(
                    this as *mut IC,
                    c"unsupported combination of external and normal arrays".as_ptr(),
                );
                return;
            }
        }
        Self::store_element_polymorphic_handlers(this, target_maps_and_handlers, store_mode);
        if MapsAndHandlers::empty(target_maps_and_handlers) {
            let handler = DirectHandle::<Object>::from_handle(Self::store_element_handler(
                this,
                DirectHandle::<Map>::from_handle(receiver_map),
                store_mode,
                MaybeDirectHandleSmi::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            ));
            IC::configure_vector_state_name_map(
                this as *mut IC,
                DirectHandle::<Name>::new(),
                DirectHandle::<Map>::from_handle(receiver_map),
                handler,
            );
        } else if MapsAndHandlers::size(target_maps_and_handlers) == 1 {
            let PairMapDirectHandle { first: map, second: handler } =
                MapsAndHandlers::index(target_maps_and_handlers, 0);
            IC::configure_vector_state_name_map_maybe_object_direct_handle(
                this as *mut IC,
                DirectHandle::<Name>::new(),
                map,
                &raw const handler,
            );
        } else {
            IC::configure_vector_state_name(this as *mut IC, DirectHandle::<Name>::new(), target_maps_and_handlers);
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

impl Call<Handle<Map>, MaybeHandle<Map>, 0, (), 0> for UpdateStoreElementClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, map: Handle<Map>) -> MaybeHandle<Map> {
        UpdateStoreElementClosure::call(this, map)
    }
}

impl KeyedStoreIC {
    pub unsafe fn store_element_handler(
        this: *mut Self,
        receiver_map: DirectHandle<Map>,
        store_mode: KeyedAccessStoreMode,
        prev_validity_cell: MaybeDirectHandleSmi,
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
                return Handle::from_handle::<Smi>(StoreHandler::store_proxy_with_isolate(IC::isolate(
                    this as *const IC,
                )));
            }
            if is_any_wasm_object_map(receiver_map.deref()) {
                IC::set_slow_stub_reason(this as *mut IC, c"wasm object".as_ptr());
            }
            return Handle::from_handle::<Smi>(StoreHandler::store_slow_isolate(
                IC::isolate(this as *const IC),
                store_mode,
            ));
        }
        // The only case when could keep using non-slow element store handler for
        // a fast array with potentially read-only elements is when it's an
        // initializing store to array literal.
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
                    return Handle::from_handle::<Code>(code);
                }
            }
        } else if IC::is_store_in_array_literal_ic(this as *const IC) {
            return Handle::from_handle::<Smi>(StoreHandler::store_slow_isolate(
                IC::isolate(this as *const IC),
                store_mode,
            ));
        } else {
            return Handle::from_handle::<Smi>(StoreHandler::store_slow_isolate(
                IC::isolate(this as *const IC),
                store_mode,
            ));
        }
        if IC::is_any_define_own(this as *const IC) || IC::is_store_in_array_literal_ic(this as *const IC) {
            return Handle::from_handle::<Code>(code);
        }
        let mut validity_cell = DirectHandleCell::new();
        if !prev_validity_cell.to_handle(&raw mut validity_cell) {
            validity_cell = DirectHandleCell::from_handle(Map::get_or_create_prototype_chain_validity_cell(
                receiver_map,
                IC::isolate(this as *const IC),
                std::ptr::null_mut::<DirectHandle<PrototypeInfo>>(),
            ));
        }
        if validity_cell.deref_3().base.base.eq(Map::NO_VALIDITY_CELL_SENTINEL.base) {
            // There's no prototype validity cell to check, so we can just use the stub.
            return Handle::from_handle::<Code>(code);
        }
        let handler = Factory::new_store_handler(Isolate::factory(IC::isolate(this as *const IC)), 0);
        DataHandler::set_validity_cell(
            handler.arrow().arrow() as *mut DataHandler,
            validity_cell.deref_3(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        DataHandler::set_smi_handler_code(handler.arrow().arrow() as *mut DataHandler, code.deref());
        Handle::from_handle::<StoreHandler>(handler)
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
        DirectHandleVector::<Map>::reserve(&raw mut receiver_maps, MapsAndHandlers::size(receiver_maps_and_handlers));
        let range = MapsAndHandlers::maps(receiver_maps_and_handlers);
        for map in rt::values(range.begin(), range.end()) {
            DirectHandleVector::<Map>::push_back(&raw mut receiver_maps, map);
        }
        let mut i: usize = 0;
        while i < MapsAndHandlers::size(receiver_maps_and_handlers) {
            let PairMapDirectHandle { first: receiver_map, second: old_handler } =
                MapsAndHandlers::index(receiver_maps_and_handlers, i);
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
                    <span<DirectHandle<Map>>>::from_r_ref::<DirectHandleVector<Map>>(&raw mut receiver_maps),
                    ConcurrencyMode::Synchronous,
                );
                if !tmap.base.is_null() {
                    if Map::is_stable(receiver_map.arrow().arrow().arrow()) {
                        Map::notify_leaf_map_layout_change(
                            receiver_map.arrow().arrow().arrow(),
                            IC::isolate(this as *const IC),
                        );
                    }
                    transition = direct_handle_tagged::<Tagged<Map>, Map>(tmap, IC::isolate(this as *const IC));
                }
                let mut validity_cell = MaybeDirectHandleSmi::new();
                let mut old_handler_obj = TaggedHeapObject::new();
                if !old_handler.is_null()
                    && old_handler.deref().base.get_heap_object_with_result(&raw mut old_handler_obj)
                    && is_data_handler_heap_object(old_handler_obj)
                {
                    validity_cell = MaybeDirectHandleSmi::from_direct_handle(direct_handle_tagged::<
                        TaggedSmiUnionCell,
                        Union<Smi, Cell>,
                    >(
                        DataHandler::validity_cell(
                            cast::<TaggedHeapObject, Tagged<DataHandler>, DataHandler, HeapObject>(old_handler_obj)
                                .arrow(),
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
                    DirectHandle::<Object>::from_handle(StoreHandler::store_element_transition(
                        IC::isolate(this as *const IC),
                        receiver_map,
                        transition,
                        store_mode,
                        validity_cell,
                    ))
                } else {
                    DirectHandle::<Object>::from_handle(Self::store_element_handler(
                        this,
                        receiver_map,
                        store_mode,
                        validity_cell,
                    ))
                }
            };
            MapsAndHandlers::set_map(receiver_maps_and_handlers, i, receiver_map);
            MapsAndHandlers::set_handler(receiver_maps_and_handlers, i, MaybeObjectDirectHandle::with_object(handler));
            i += 1;
        }
    }
}

pub unsafe fn get_store_mode(receiver: DirectHandle<JSObject>, index: usize) -> KeyedAccessStoreMode {
    let oob_access = is_out_of_bounds_access(DirectHandle::<Object>::from_direct_handle_js_object(receiver), index);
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
        object: Handle<UnionHeapNumberBigInt>,
        key: Handle<Object>,
        value: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Object> {
        // TODO(verwaest): Let set_property do the migration, since storing a property
        // might deprecate the current map again, if value does not fit.
        if migrate_deprecated(IC::isolate(this as *const IC), DirectHandle::<Object>::from_handle_js_any(object)) {
            let mut result = DirectHandle::<Object>::new();
            // TODO(v8:12548): refactor define_keyed_own_ic as a subclass of StoreIC
            // so the logic doesn't get mixed here.
            if !(if IC::is_define_keyed_own_ic(this as *const IC) {
                Runtime::define_object_own_property(
                    IC::isolate(this as *const IC),
                    DirectHandle::<UnionHeapNumberBigInt>::from_handle(object),
                    DirectHandle::<Object>::from_handle(key),
                    value,
                    StoreOrigin::Named,
                )
            } else {
                Runtime::set_object_property(
                    IC::isolate(this as *const IC),
                    DirectHandle::<UnionHeapNumberBigInt>::from_handle(object),
                    DirectHandle::<Object>::from_handle(key),
                    value,
                    StoreOrigin::MaybeKeyed,
                    nothing_should_throw(),
                )
            })
            .to(&raw mut result)
            {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            return MaybeDirectHandle::from_direct_handle(result);
        }
        let mut store_handle = DirectHandle::<Object>::new();
        let mut maybe_index: isize = 0;
        let mut maybe_name = Handle::<Name>::new();
        let key_type = try_convert_key(key, IC::isolate(this as *const IC), &raw mut maybe_index, &raw mut maybe_name);
        if matches!(key_type, KeyType::Name) {
            if !StoreIC::store(this as *mut StoreIC, object, maybe_name, value, StoreOrigin::MaybeKeyed)
                .to(&raw mut store_handle)
            {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            if IC::vector_needs_update(this as *mut IC) {
                if IC::configure_vector_state(
                    this as *mut IC,
                    InlineCacheState::MEGAMORPHIC,
                    DirectHandle::<Object>::from_handle(key),
                ) {
                    IC::set_slow_stub_reason(this as *mut IC, c"unhandled internalized string key".as_ptr());
                    IC::trace_ic(this as *mut IC, c"StoreIC".as_ptr(), DirectHandle::<Object>::from_handle(key));
                }
            }
            return MaybeDirectHandle::from_direct_handle(store_handle);
        }
        JSObject::make_prototypes_fast(
            DirectHandle::<Object>::from_handle_js_any(object),
            WhereToStart::StartAtPrototype,
            IC::isolate(this as *const IC),
        );
        // TODO(jkummerow): Refactor the condition logic here and below.
        let mut use_ic = !matches!(IC::state(this as *const IC), InlineCacheState::NO_FEEDBACK)
            && (*V8_FLAGS.p()).use_ic.to_bool()
            && !is_string_wrapper(object.deref_3().base)
            && !is_access_check_needed(object.deref_3().base)
            && !is_js_global_proxy(object.deref_3().base);
        if use_ic && !is_smi_object(object.deref_3().base) {
            // Don't use ICs for maps of the objects in Array's prototype chain. We
            // expect to be able to trap element sets to objects with those maps in
            // the runtime to enable optimization of element hole access.
            let heap_object = DirectHandle::<HeapObject>::from_handle(cast::<
                Handle<UnionHeapNumberBigInt>,
                Handle<HeapObject>,
                HeapObject,
                UnionHeapNumberBigInt,
            >(object));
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
        if use_ic && is_js_receiver(object.deref_3().base) && key_is_valid_index {
            let receiver = DirectHandle::<JSReceiver>::from_handle(cast::<
                Handle<UnionHeapNumberBigInt>,
                Handle<JSReceiver>,
                JSReceiver,
                UnionHeapNumberBigInt,
            >(object));
            old_receiver_map = handle::<Tagged<Map>, Map>(
                HeapObject::map(receiver.arrow().arrow().arrow() as *const HeapObject),
                IC::isolate(this as *const IC),
            );
            is_arguments = is_js_arguments_object_heap_object(receiver.deref().base);
            let is_jsobject = is_js_object_heap_object(receiver.deref().base);
            let mut index: usize = 0;
            key_is_valid_index = int_ptr_key_to_size(
                maybe_index,
                DirectHandle::<HeapObject>::from_direct_handle_js_receiver(receiver),
                &raw mut index,
            );
            if is_jsobject && !is_arguments && key_is_valid_index {
                let receiver_object = DirectHandle::<JSObject>::from_handle(cast::<
                    Handle<UnionHeapNumberBigInt>,
                    Handle<JSObject>,
                    JSObject,
                    UnionHeapNumberBigInt,
                >(object));
                store_mode = get_store_mode(receiver_object, index);
            }
        }
        // TODO(v8:12548): refactor define_keyed_own_ic as a subclass of StoreIC
        // so the logic doesn't get mixed here.
        let mut result: MaybeDirectHandle<Object> = if IC::is_define_keyed_own_ic(this as *const IC) {
            Runtime::define_object_own_property(
                IC::isolate(this as *const IC),
                DirectHandle::<UnionHeapNumberBigInt>::from_handle(object),
                DirectHandle::<Object>::from_handle(key),
                value,
                StoreOrigin::Named,
            )
        } else {
            Runtime::set_object_property(
                IC::isolate(this as *const IC),
                DirectHandle::<UnionHeapNumberBigInt>::from_handle(object),
                DirectHandle::<Object>::from_handle(key),
                value,
                StoreOrigin::MaybeKeyed,
                nothing_should_throw(),
            )
        };
        if result.is_null() {
            IC::set_slow_stub_reason(this as *mut IC, c"failed to set property".as_ptr());
            use_ic = false;
        }
        if use_ic {
            if !old_receiver_map.base.is_null() {
                if is_arguments {
                    IC::set_slow_stub_reason(this as *mut IC, c"arguments receiver".as_ptr());
                } else if is_js_array(object.deref_3().base)
                    && store_mode_can_grow(store_mode)
                    && JSArray::has_read_only_length(DirectHandle::<JSArray>::from_handle(cast::<
                        Handle<UnionHeapNumberBigInt>,
                        Handle<JSArray>,
                        JSArray,
                        UnionHeapNumberBigInt,
                    >(object)))
                {
                    IC::set_slow_stub_reason(this as *mut IC, c"array has read only length".as_ptr());
                } else if is_js_object(object.deref_3().base)
                    && may_have_typed_array_in_prototype_chain(
                        IC::isolate(this as *const IC),
                        DirectHandle::<JSObject>::from_handle(cast::<
                            Handle<UnionHeapNumberBigInt>,
                            Handle<JSObject>,
                            JSObject,
                            UnionHeapNumberBigInt,
                        >(object)),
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
                        let receiver = DirectHandle::<HeapObject>::from_handle(cast::<
                            Handle<UnionHeapNumberBigInt>,
                            Handle<HeapObject>,
                            HeapObject,
                            UnionHeapNumberBigInt,
                        >(object));
                        Self::update_store_element(
                            this,
                            old_receiver_map,
                            store_mode,
                            handle::<Tagged<Map>, Map>(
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
                        let receiver = DirectHandle::<HeapObject>::from_handle(cast::<
                            Handle<UnionHeapNumberBigInt>,
                            Handle<HeapObject>,
                            HeapObject,
                            UnionHeapNumberBigInt,
                        >(object));
                        Self::update_store_element(
                            this,
                            old_receiver_map,
                            store_mode,
                            handle::<Tagged<Map>, Map>(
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
            IC::configure_vector_state(
                this as *mut IC,
                InlineCacheState::MEGAMORPHIC,
                DirectHandle::<Object>::from_handle(key),
            );
        }
        IC::trace_ic(this as *mut IC, c"StoreIC".as_ptr(), DirectHandle::<Object>::from_handle(key));
        result
    }
}

pub unsafe fn store_own_element(
    isolate: *mut Isolate,
    array: DirectHandle<JSArray>,
    index: Handle<Object>,
    value: DirectHandle<Object>,
) -> MaybeDirectHandle<Object> {
    rt::local!(PropertyKey, key = PropertyKey::construct_handle_2::<Object>(isolate, index));
    rt::local!(
        it = LookupIterator::construct_with_key(
            isolate,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_array(array),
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
        if !(*V8_FLAGS.p()).use_ic.to_bool()
            || matches!(IC::state(this as *const IC), InlineCacheState::NO_FEEDBACK)
            || migrate_deprecated(
                IC::isolate(this as *const IC),
                DirectHandle::<Object>::from_direct_handle_js_array(array),
            )
        {
            if store_own_element(IC::isolate(this as *const IC), array, index, value).is_empty() {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            IC::trace_ic(
                this as *mut IC,
                c"StoreInArrayLiteralIC".as_ptr(),
                DirectHandle::<Object>::from_handle(index),
            );
            return MaybeDirectHandle::from_direct_handle(value);
        }
        // TODO(neis): Convert HeapNumber to Smi if possible?

        let mut store_mode = KeyedAccessStoreMode::InBounds;
        if is_smi_object(index.deref_object()) {
            let index32 = Smi::to_int(index.deref_object()) as u32;
            store_mode = get_store_mode(DirectHandle::<JSObject>::from_direct_handle_js_array(array), index32 as usize);
        }
        let old_array_map = Handle::<Map>::with_object(
            HeapObject::map(array.arrow().arrow().arrow() as *const HeapObject),
            IC::isolate(this as *const IC),
        );
        if store_own_element(IC::isolate(this as *const IC), array, index, value).is_empty() {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        if is_smi_object(index.deref_object()) {
            KeyedStoreIC::update_store_element(
                this as *mut KeyedStoreIC,
                old_array_map,
                store_mode,
                handle::<Tagged<Map>, Map>(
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
                DirectHandle::<Object>::from_handle(index),
            );
        }
        IC::trace_ic(this as *mut IC, c"StoreInArrayLiteralIC".as_ptr(), DirectHandle::<Object>::from_handle(index));
        MaybeDirectHandle::from_direct_handle(value)
    }
}

/// ----------------------------------------------------------------------------
/// Static IC stub generators.
///
///
pub unsafe fn runtime_load_ic_miss(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // ----------------------------------------------------------------------------
    // Static IC stub generators.
    //
    //
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_load_ic_miss_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_load_ic_miss_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let mut receiver = args.at::<UnionHeapNumberBigInt>(0);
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
            DirectHandle::<Object>::from_handle_js_any(receiver),
            DirectHandle::<Object>::from_handle_name(key),
        );
        return_result_or_failure!(
            LoadIC::load(ic, receiver, key, true, DirectHandle::<UnionHeapNumberBigInt>::new()),
            isolate
        );
    } else if is_load_global_ic_kind(kind) {
        receiver = Handle::<UnionHeapNumberBigInt>::from_handle::<JSGlobalObject>(Isolate::global_object(isolate));
        rt::object!(ic = LoadGlobalIC::construct(isolate, vector, vector_slot, kind));
        IC::update_state(
            ic as *mut IC,
            DirectHandle::<Object>::from_handle_js_any(receiver),
            DirectHandle::<Object>::from_handle_name(key),
        );
        return_result_or_failure!(LoadGlobalIC::load(ic, key, true), isolate);
    } else {
        rt::object!(ic = KeyedLoadIC::construct(isolate, vector, vector_slot, kind));
        IC::update_state(
            ic as *mut IC,
            DirectHandle::<Object>::from_handle_js_any(receiver),
            DirectHandle::<Object>::from_handle_name(key),
        );
        return_result_or_failure!(KeyedLoadIC::load(ic, receiver, Handle::<Object>::from_handle::<Name>(key)), isolate);
    }
}

pub unsafe fn runtime_load_ic_miss_from_baseline(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_load_ic_miss_from_baseline_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_load_ic_miss_from_baseline_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let receiver = args.at::<UnionHeapNumberBigInt>(0);
    let key = args.at::<Name>(1);
    let slot = args.tagged_index_value_at(2);
    let vector = args.at::<FeedbackVector>(3);
    let vector_slot = FeedbackVector::to_slot(slot as isize);
    let kind = FeedbackVector::get_kind(vector.arrow().arrow(), vector_slot);
    rt::object!(ic = LoadIC::construct(isolate, vector, vector_slot, kind, CallerFrameType::Baseline));
    IC::update_state(
        ic as *mut IC,
        DirectHandle::<Object>::from_handle_js_any(receiver),
        DirectHandle::<Object>::from_handle_name(key),
    );
    return_result_or_failure!(
        LoadIC::load(ic, receiver, key, true, DirectHandle::<UnionHeapNumberBigInt>::new()),
        isolate
    );
}

pub unsafe fn runtime_patch_load_ic_uninitialized_baseline(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_patch_load_ic_uninitialized_baseline_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_patch_load_ic_uninitialized_baseline_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    check!(Isolate::is_short_builtin_calls_enabled(isolate), c"isolate->is_short_builtin_calls_enabled()");
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let receiver = args.at::<UnionHeapNumberBigInt>(0);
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
        let entry = Isolate::c_entry_fp(Isolate::thread_local_top(isolate));
        let pc_address = entry.wrapping_add(CommonFrameConstants::CALLER_PC_OFFSET as usize) as *mut usize;
        let pc = StackFrame::read_pc(pc_address).wrapping_sub(Assembler::CALL_TARGET_ADDRESS_OFFSET as usize);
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
    return_result_or_failure!(
        LoadIC::load(ic, receiver, key, true, DirectHandle::<UnionHeapNumberBigInt>::new()),
        isolate
    );
}

pub unsafe fn runtime_get_string_length_and_update_feedback(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_get_string_length_and_update_feedback_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_string_length_and_update_feedback_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = args.at::<String>(0);
    let slot = args.tagged_index_value_at(1);
    let vector = args.at::<FeedbackVector>(2);
    let vector_slot = FeedbackVector::to_slot(slot as isize);
    rt::local!(nexus = FeedbackNexus::construct(isolate, vector, vector_slot));
    let handler = MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<Code>(Builtins::code_handle(
        Isolate::builtins(isolate),
        builtin::LoadIC_StringLength,
    )));
    let receiver_map =
        DirectHandle::<Map>::with_object(HeapObject::map(receiver.arrow().arrow() as *const HeapObject), isolate);
    // Update feedback.
    FeedbackNexus::configure_monomorphic(
        nexus,
        DirectHandle::<Name>::from_handle(Handle::<Name>::null()),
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
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_load_no_feedback_ic_miss_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_load_no_feedback_ic_miss_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let receiver = args.at::<UnionHeapNumberBigInt>(0);
    let key = args.at::<Name>(1);
    let slot_kind = args.smi_value_at(2);
    let kind = FeedbackSlotKind::feedback_slot_kind(slot_kind as u8);
    let vector = Handle::<FeedbackVector>::new();
    let vector_slot = FeedbackSlot::invalid();
    // This function is only called after looking up in the ScriptContextTable so
    // it is safe to call LoadIC::load for global loads as well.
    rt::object!(ic = LoadIC::construct(isolate, vector, vector_slot, kind, CallerFrameType::Any));
    IC::update_state(
        ic as *mut IC,
        DirectHandle::<Object>::from_handle_js_any(receiver),
        DirectHandle::<Object>::from_handle_name(key),
    );
    return_result_or_failure!(
        LoadIC::load(ic, receiver, key, true, DirectHandle::<UnionHeapNumberBigInt>::new()),
        isolate
    );
}

pub unsafe fn runtime_load_with_receiver_no_feedback_ic_miss(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_load_with_receiver_no_feedback_ic_miss_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_load_with_receiver_no_feedback_ic_miss_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let receiver = DirectHandle::<UnionHeapNumberBigInt>::from_handle(args.at::<UnionHeapNumberBigInt>(0));
    let object = args.at::<UnionHeapNumberBigInt>(1);
    let key = args.at::<Name>(2);
    let vector = Handle::<FeedbackVector>::new();
    let vector_slot = FeedbackSlot::invalid();
    rt::object!(
        ic = LoadIC::construct(isolate, vector, vector_slot, FeedbackSlotKind::LoadProperty, CallerFrameType::Any)
    );
    IC::update_state(
        ic as *mut IC,
        DirectHandle::<Object>::from_handle_js_any(object),
        DirectHandle::<Object>::from_handle_name(key),
    );
    return_result_or_failure!(LoadIC::load(ic, object, key, true, receiver), isolate);
}

pub unsafe fn runtime_load_global_ic_miss(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_load_global_ic_miss_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_load_global_ic_miss_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let global = DirectHandle::<JSGlobalObject>::from_handle(Isolate::global_object(isolate));
    let name = args.at::<String>(0);
    let slot = args.tagged_index_value_at(1);
    let maybe_vector = args.at::<HeapObject>(2);
    let typeof_value = args.smi_value_at(3);
    let typeof_mode = TypeofMode::typeof_mode(typeof_value);
    let vector_slot = FeedbackVector::to_slot(slot as isize);
    let mut vector = Handle::<FeedbackVector>::new();
    if !is_undefined(maybe_vector.deref_heap_object()) {
        vector = cast::<Handle<HeapObject>, Handle<FeedbackVector>, FeedbackVector, HeapObject>(maybe_vector);
    }
    let kind: FeedbackSlotKind = if matches!(typeof_mode, TypeofMode::Inside) {
        FeedbackSlotKind::LoadGlobalInsideTypeof
    } else {
        FeedbackSlotKind::LoadGlobalNotInsideTypeof
    };
    rt::object!(ic = LoadGlobalIC::construct(isolate, vector, vector_slot, kind));
    IC::update_state(
        ic as *mut IC,
        DirectHandle::<Object>::from_direct_handle_js_global_object(global),
        DirectHandle::<Object>::from_handle_string(name),
    );
    let mut result = DirectHandle::<Object>::new();
    assign_return_failure_on_exception!(
        &raw mut result,
        LoadGlobalIC::load(ic, Handle::<Name>::from_handle::<String>(name), true),
        isolate
    );
    result.deref_object()
}

pub unsafe fn runtime_load_global_ic_slow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_load_global_ic_slow_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_load_global_ic_slow_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let name = args.at::<String>(0);
    let slot = args.tagged_index_value_at(1);
    let vector = args.at::<FeedbackVector>(2);
    let vector_slot = FeedbackVector::to_slot(slot as isize);
    let kind = FeedbackVector::get_kind(vector.arrow().arrow(), vector_slot);
    rt::object!(ic = LoadGlobalIC::construct(isolate, vector, vector_slot, kind));
    let mut result = DirectHandle::<Object>::new();
    assign_return_failure_on_exception!(
        &raw mut result,
        LoadGlobalIC::load(ic, Handle::<Name>::from_handle::<String>(name), false),
        isolate
    );
    result.deref_object()
}

pub unsafe fn runtime_load_with_receiver_ic_miss(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_load_with_receiver_ic_miss_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_load_with_receiver_ic_miss_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let receiver = DirectHandle::<UnionHeapNumberBigInt>::from_handle(args.at::<UnionHeapNumberBigInt>(0));
    let object = args.at::<UnionHeapNumberBigInt>(1);
    let key = args.at::<Name>(2);
    let slot = args.tagged_index_value_at(3);
    let vector = args.at::<FeedbackVector>(4);
    let vector_slot = FeedbackVector::to_slot(slot as isize);
    rt::object!(
        ic = LoadIC::construct(isolate, vector, vector_slot, FeedbackSlotKind::LoadProperty, CallerFrameType::Any)
    );
    IC::update_state(
        ic as *mut IC,
        DirectHandle::<Object>::from_handle_js_any(object),
        DirectHandle::<Object>::from_handle_name(key),
    );
    return_result_or_failure!(LoadIC::load(ic, object, key, true, receiver), isolate);
}

pub unsafe fn runtime_keyed_load_ic_miss(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_keyed_load_ic_miss_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_keyed_load_ic_miss_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let receiver = args.at::<UnionHeapNumberBigInt>(0);
    let key = args.at::<Object>(1);
    let slot = args.tagged_index_value_at(2);
    let maybe_vector = args.at::<HeapObject>(3);
    let mut vector = Handle::<FeedbackVector>::new();
    if !is_undefined(maybe_vector.deref_heap_object()) {
        vector = cast::<Handle<HeapObject>, Handle<FeedbackVector>, FeedbackVector, HeapObject>(maybe_vector);
    }
    let vector_slot = FeedbackVector::to_slot(slot as isize);
    rt::object!(ic = KeyedLoadIC::construct(isolate, vector, vector_slot, FeedbackSlotKind::LoadKeyed));
    IC::update_state(
        ic as *mut IC,
        DirectHandle::<Object>::from_handle_js_any(receiver),
        DirectHandle::<Object>::from_handle(key),
    );
    return_result_or_failure!(KeyedLoadIC::load(ic, receiver, key), isolate);
}

pub unsafe fn runtime_store_ic_miss(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_store_ic_miss_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_store_ic_miss_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle::<Object>::from_handle(args.at::<Object>(0));
    let slot = args.tagged_index_value_at(1);
    let maybe_vector = args.at::<HeapObject>(2);
    let receiver = args.at::<UnionHeapNumberBigInt>(3);
    let key = args.at::<Name>(4);
    let vector_slot = FeedbackVector::to_slot(slot as isize);
    // When there is no feedback vector it is OK to use SetNamedStrict as the
    // feedback slot kind because StoreIC::Store deduces strictness from the
    // caller frame rather than the feedback slot kind.
    let mut kind = FeedbackSlotKind::SetNamedStrict;
    let mut vector = Handle::<FeedbackVector>::new();
    if !is_undefined(maybe_vector.deref_heap_object()) {
        vector = cast::<Handle<HeapObject>, Handle<FeedbackVector>, FeedbackVector, HeapObject>(maybe_vector);
        kind = FeedbackVector::get_kind(vector.arrow().arrow(), vector_slot);
    }
    rt::object!(ic = StoreIC::construct(isolate, vector, vector_slot, kind));
    IC::update_state(
        ic as *mut IC,
        DirectHandle::<Object>::from_handle_js_any(receiver),
        DirectHandle::<Object>::from_handle_name(key),
    );
    return_result_or_failure!(StoreIC::store(ic, receiver, key, value, StoreOrigin::Named), isolate);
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
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_define_named_own_ic_miss_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_define_named_own_ic_miss_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle::<Object>::from_handle(args.at::<Object>(0));
    let slot = args.tagged_index_value_at(1);
    let maybe_vector = args.at::<HeapObject>(2);
    let receiver = args.at::<UnionHeapNumberBigInt>(3);
    let key = args.at::<Name>(4);
    let vector_slot = FeedbackVector::to_slot(slot as isize);
    // When there is no feedback vector it is OK to use the DefineNamedOwn
    // feedback kind. There _should_ be a vector, though.
    let mut kind = FeedbackSlotKind::DefineNamedOwn;
    let mut vector = Handle::<FeedbackVector>::new();
    if !is_undefined(maybe_vector.deref_heap_object()) {
        vector = cast::<Handle<HeapObject>, Handle<FeedbackVector>, FeedbackVector, HeapObject>(maybe_vector);
        kind = FeedbackVector::get_kind(vector.arrow().arrow(), vector_slot);
    }
    // TODO(v8:12548): refactor define_named_own_ic as a subclass of StoreIC, which
    // can be called here.
    rt::object!(ic = StoreIC::construct(isolate, vector, vector_slot, kind));
    IC::update_state(
        ic as *mut IC,
        DirectHandle::<Object>::from_handle_js_any(receiver),
        DirectHandle::<Object>::from_handle_name(key),
    );
    return_result_or_failure!(StoreIC::store(ic, receiver, key, value, StoreOrigin::Named), isolate);
}

/// Also usable for both DefineNamedOwn and DefineNamedOwnInLiteral.
pub unsafe fn runtime_define_named_own_ic_slow(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // Also usable for both DefineNamedOwn and DefineNamedOwnInLiteral.
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_define_named_own_ic_slow_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_define_named_own_ic_slow_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let value = DirectHandle::<Object>::from_handle(args.at::<Object>(0));
    let object = DirectHandle::<UnionHeapNumberBigInt>::from_handle(args.at::<UnionHeapNumberBigInt>(1));
    let key = args.at::<Object>(2);
    // Unlike define_keyed_own_ic, define_named_own_ic doesn't handle private
    // fields and is used for defining data properties in object literals
    // and defining named public class fields.
    rt::local!(PropertyKey, lookup_key = PropertyKey::construct_handle_2::<Object>(isolate, key));
    maybe_return!(
        JSReceiver::create_data_property_js_any(isolate, object, *lookup_key, value, nothing_should_throw()),
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    value.deref_object()
}

pub unsafe fn runtime_store_global_ic_miss(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_store_global_ic_miss_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_store_global_ic_miss_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle::<Object>::from_handle(args.at::<Object>(0));
    let slot = args.tagged_index_value_at(1);
    let vector = args.at::<FeedbackVector>(2);
    let key = args.at::<Name>(3);
    let vector_slot = FeedbackVector::to_slot(slot as isize);
    let kind = FeedbackVector::get_kind(vector.arrow().arrow(), vector_slot);
    rt::object!(ic = StoreGlobalIC::construct(isolate, vector, vector_slot, kind));
    let global = DirectHandle::<JSGlobalObject>::from_handle(Isolate::global_object(isolate));
    IC::update_state(
        ic as *mut IC,
        DirectHandle::<Object>::from_direct_handle_js_global_object(global),
        DirectHandle::<Object>::from_handle_name(key),
    );
    return_result_or_failure!(StoreGlobalIC::store(ic, key, value), isolate);
}

pub unsafe fn runtime_store_global_ic_no_feedback_miss(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_store_global_ic_no_feedback_miss_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_store_global_ic_no_feedback_miss_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle::<Object>::from_handle(args.at::<Object>(0));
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
    return_result_or_failure!(StoreGlobalIC::store(ic, key, value), isolate);
}

/// TODO(mythria): Remove Feedback vector and slot. Since they are not used apart
/// from the DCHECK.
pub unsafe fn runtime_store_global_ic_slow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // TODO(mythria): Remove Feedback vector and slot. Since they are not used apart
    // from the DCHECK.
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_store_global_ic_slow_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_store_global_ic_slow_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle::<Object>::from_handle(args.at::<Object>(0));
    let name = args.at::<String>(4);
    let global = Isolate::global_object(isolate);
    let native_context = DirectHandle::<Context>::from_handle_native_context(Isolate::native_context(isolate));
    let script_contexts = DirectHandle::<ScriptContextTable>::with_object(
        Context::script_context_table(native_context.arrow().arrow().arrow()),
        isolate,
    );
    let mut lookup_result = rt::room!(VariableLookupResult);
    if ScriptContextTable::lookup(
        script_contexts.arrow().arrow().arrow(),
        DirectHandle::<String>::from_handle(name),
        &raw mut lookup_result,
    ) {
        let script_context = DirectHandle::<Context>::with_object(
            ScriptContextTable::get(script_contexts.arrow().arrow().arrow(), lookup_result.context_index),
            isolate,
        );
        if is_immutable_lexical_variable_mode(lookup_result.mode) {
            return Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::ConstAssign).deref().base.base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        if Context::is_element_tdz_hole(script_context.arrow().arrow().arrow(), lookup_result.slot_index) {
            return Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_reference_error_with_args_string(
                        Isolate::factory(isolate),
                        MessageTemplate::AccessedUninitializedVariable,
                        name,
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        Context::set_context(script_context, lookup_result.slot_index, value, isolate);
        return value.deref_object();
    }
    return_result_or_failure!(
        Runtime::set_object_property(
            isolate,
            DirectHandle::<UnionHeapNumberBigInt>::from_handle_js_global_object(global),
            DirectHandle::<Object>::from_handle_string(name),
            value,
            StoreOrigin::MaybeKeyed,
            nothing_should_throw()
        ),
        isolate
    );
}

pub unsafe fn runtime_keyed_store_ic_miss(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_keyed_store_ic_miss_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_keyed_store_ic_miss_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle::<Object>::from_handle(args.at::<Object>(0));
    let maybe_vector = args.at::<HeapObject>(2);
    let receiver = args.at::<UnionHeapNumberBigInt>(3);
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
        vector = cast::<Handle<HeapObject>, Handle<FeedbackVector>, FeedbackVector, HeapObject>(maybe_vector);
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
        IC::update_state(
            ic as *mut IC,
            DirectHandle::<Object>::from_handle_js_any(receiver),
            DirectHandle::<Object>::from_handle(key),
        );
        return_result_or_failure!(KeyedStoreIC::store(ic, receiver, key, value), isolate);
    } else {
        rt::object!(ic = StoreInArrayLiteralIC::construct(isolate, vector, vector_slot));
        IC::update_state(
            ic as *mut IC,
            DirectHandle::<Object>::from_handle_js_any(receiver),
            DirectHandle::<Object>::from_handle(key),
        );
        return_result_or_failure!(
            StoreInArrayLiteralIC::store(
                ic,
                DirectHandle::<JSArray>::from_handle(cast::<
                    Handle<UnionHeapNumberBigInt>,
                    Handle<JSArray>,
                    JSArray,
                    UnionHeapNumberBigInt,
                >(receiver)),
                key,
                value
            ),
            isolate
        );
    }
}

pub unsafe fn runtime_define_keyed_own_ic_miss(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_define_keyed_own_ic_miss_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_define_keyed_own_ic_miss_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle::<Object>::from_handle(args.at::<Object>(0));
    let slot = args.tagged_index_value_at(1);
    let maybe_vector = args.at::<HeapObject>(2);
    let receiver = args.at::<UnionHeapNumberBigInt>(3);
    let key = args.at::<Object>(4);
    let vector_slot = FeedbackVector::to_slot(slot as isize);
    let mut kind = FeedbackSlotKind::DefineKeyedOwn;
    let mut vector = Handle::<FeedbackVector>::new();
    if !is_undefined(maybe_vector.deref_heap_object()) {
        vector = cast::<Handle<HeapObject>, Handle<FeedbackVector>, FeedbackVector, HeapObject>(maybe_vector);
        kind = FeedbackVector::get_kind(vector.arrow().arrow(), vector_slot);
    }
    // TODO(v8:12548): refactor define_keyed_own_ic as a subclass of KeyedStoreIC,
    // which can be called here.
    rt::object!(ic = KeyedStoreIC::construct(isolate, vector, vector_slot, kind));
    IC::update_state(
        ic as *mut IC,
        DirectHandle::<Object>::from_handle_js_any(receiver),
        DirectHandle::<Object>::from_handle(key),
    );
    return_result_or_failure!(KeyedStoreIC::store(ic, receiver, key, value), isolate);
}

pub unsafe fn runtime_store_in_array_literal_ic_miss(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_store_in_array_literal_ic_miss_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_store_in_array_literal_ic_miss_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle::<Object>::from_handle(args.at::<Object>(0));
    let slot = args.tagged_index_value_at(1);
    let maybe_vector = args.at::<HeapObject>(2);
    let receiver = DirectHandle::<UnionHeapNumberBigInt>::from_handle(args.at::<UnionHeapNumberBigInt>(3));
    let key = args.at::<Object>(4);
    let mut vector = Handle::<FeedbackVector>::new();
    if !is_undefined(maybe_vector.deref_heap_object()) {
        vector = cast::<Handle<HeapObject>, Handle<FeedbackVector>, FeedbackVector, HeapObject>(maybe_vector);
    }
    let vector_slot = FeedbackVector::to_slot(slot as isize);
    rt::object!(ic = StoreInArrayLiteralIC::construct(isolate, vector, vector_slot));
    return_result_or_failure!(
        StoreInArrayLiteralIC::store(
            ic,
            cast::<DirectHandle<UnionHeapNumberBigInt>, DirectHandle<JSArray>, JSArray, UnionHeapNumberBigInt>(
                receiver
            ),
            key,
            value
        ),
        isolate
    );
}

pub unsafe fn runtime_keyed_store_ic_slow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_keyed_store_ic_slow_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_keyed_store_ic_slow_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle::<Object>::from_handle(args.at::<Object>(0));
    let object = DirectHandle::<UnionHeapNumberBigInt>::from_handle(args.at::<UnionHeapNumberBigInt>(1));
    let key = DirectHandle::<Object>::from_handle(args.at::<Object>(2));
    return_result_or_failure!(
        Runtime::set_object_property(isolate, object, key, value, StoreOrigin::MaybeKeyed, nothing_should_throw()),
        isolate
    );
}

pub unsafe fn runtime_define_keyed_own_ic_slow(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_define_keyed_own_ic_slow_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_define_keyed_own_ic_slow_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle::<Object>::from_handle(args.at::<Object>(0));
    let object = DirectHandle::<UnionHeapNumberBigInt>::from_handle(args.at::<UnionHeapNumberBigInt>(1));
    let key = DirectHandle::<Object>::from_handle(args.at::<Object>(2));
    return_result_or_failure!(
        Runtime::define_object_own_property(isolate, object, key, value, StoreOrigin::Named),
        isolate
    );
}

pub unsafe fn runtime_store_in_array_literal_ic_slow(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_store_in_array_literal_ic_slow_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_store_in_array_literal_ic_slow_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle::<Object>::from_handle(args.at::<Object>(0));
    let array = DirectHandle::<Object>::from_handle(args.at::<Object>(1));
    let index = args.at::<Object>(2);
    return_result_or_failure!(
        store_own_element(
            isolate,
            cast::<DirectHandle<Object>, DirectHandle<JSArray>, JSArray, Object>(array),
            index,
            value
        ),
        isolate
    );
}

pub unsafe fn runtime_elements_transition_and_store_ic_miss(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_elements_transition_and_store_ic_miss_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_elements_transition_and_store_ic_miss_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let object = DirectHandle::<UnionHeapNumberBigInt>::from_handle(args.at::<UnionHeapNumberBigInt>(0));
    let key = args.at::<Object>(1);
    let value = DirectHandle::<Object>::from_handle(args.at::<Object>(2));
    let map = DirectHandle::<Map>::from_handle(args.at::<Map>(3));
    let slot = args.tagged_index_value_at(4);
    let vector = DirectHandle::<FeedbackVector>::from_handle(args.at::<FeedbackVector>(5));
    let vector_slot = FeedbackVector::to_slot(slot as isize);
    let kind = FeedbackVector::get_kind(vector.arrow().arrow().arrow(), vector_slot);
    if is_js_object(object.deref_3().base) {
        JSObject::transition_elements_kind(
            isolate,
            cast::<DirectHandle<UnionHeapNumberBigInt>, DirectHandle<JSObject>, JSObject, UnionHeapNumberBigInt>(
                object,
            ),
            Map::elements_kind(map.arrow().arrow().arrow()),
        );
    }
    if is_store_in_array_literal_ic_kind(kind) {
        return_result_or_failure!(
            store_own_element(
                isolate,
                cast::<DirectHandle<UnionHeapNumberBigInt>, DirectHandle<JSArray>, JSArray, UnionHeapNumberBigInt>(
                    object
                ),
                key,
                value
            ),
            isolate
        );
    } else {
        return_result_or_failure!(
            if is_define_keyed_own_ic_kind(kind) {
                Runtime::define_object_own_property(
                    isolate,
                    object,
                    DirectHandle::<Object>::from_handle(key),
                    value,
                    StoreOrigin::Named,
                )
            } else {
                Runtime::set_object_property(
                    isolate,
                    object,
                    DirectHandle::<Object>::from_handle(key),
                    value,
                    StoreOrigin::MaybeKeyed,
                    nothing_should_throw(),
                )
            },
            isolate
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
    mode
}

pub unsafe fn can_cache_clone_target_map_transition(
    source_map: DirectHandle<Map>,
    mut target_map: optional<DirectHandle<Map>>,
    null_proto_literal: bool,
    isolate: *mut Isolate,
) -> bool {
    if !(*V8_FLAGS.p()).clone_object_sidestep_transitions.to_bool() || null_proto_literal {
        return false;
    }
    // As of now any R/O source object should end up in the EmptyObject case, but
    // there is not really a way of ensuring it. Thus, we also check it below.
    // This is a performance dcheck. If it fails, the clone IC does not handle a
    // case it probably could.
    // TODO(olivf): Either remove that dcheck or move it to get_clone_mode_for_map.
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
        !HeapLayout::in_read_only_space((*optional::<DirectHandle<Map>>::deref_mut(&raw mut target_map)).deref().base),
        c"!HeapLayout::InReadOnlySpace(**target_map)"
    );
    !Map::is_deprecated((*optional::<DirectHandle<Map>>::deref_mut(&raw mut target_map)).arrow().arrow().arrow())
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
        let type_ = DescriptorArray::get_field_type(descriptors.arrow(), i);
        let target_type = DescriptorArray::get_field_type(target_descriptors.arrow(), i);
        // This DCHECK rests on the fact that we only clear field types when there
        // are no instances of the host map left. Thus, to enter the clone IC at
        // least one object of the source map needs to be created, which in turn
        // will re-initialize the source maps field type. This is guaranteed to also
        // update the target map through the sidestep transition, unless the target
        // map is deprecated.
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
                optional::<DirectHandle<Map>>::from_v_ref(target_map),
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
        DirectHandle::<JSObject>::from_handle(Factory::new_js_object_with_null_proto(Isolate::factory(isolate)))
    } else if is_js_object(source.deref_object())
        && Map::only_has_simple_properties(
            HeapObject::map(cast::<TaggedObject, Tagged<JSObject>, JSObject, Object>(source.deref_object()).arrow()
                as *const HeapObject)
            .arrow(),
        )
    {
        let source_map =
            HeapObject::map(cast::<TaggedObject, Tagged<JSObject>, JSObject, Object>(source.deref_object()).arrow()
                as *const HeapObject);
        // TODO(olivf, chrome:1204540) It might be interesting to pick a map with
        // more properties, depending how many properties are added by the
        // surrounding literal.
        let properties = Map::get_in_object_properties(source_map.arrow())
            .wrapping_sub(Map::unused_in_object_properties(source_map.arrow()));
        let map = DirectHandle::<Map>::from_handle(Factory::object_literal_map_from_cache(
            Isolate::factory(isolate),
            DirectHandle::<NativeContext>::from_handle(Isolate::native_context(isolate)),
            properties,
        ));
        DirectHandle::<JSObject>::from_handle(Factory::new_fast_or_slow_js_object_from_map(
            Isolate::factory(isolate),
            map,
        ))
    } else {
        let constructor = DirectHandle::<JSFunction>::with_object(
            Context::object_function(Isolate::native_context(isolate).arrow().arrow() as *const Context),
            isolate,
        );
        DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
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
            DirectHandle::<JSReceiver>::from_direct_handle_js_object(new_object),
            source,
            PropertiesEnumerationMode::PropertyAdditionOrder,
            Vector::<DirectHandle<Object>>::new(),
            false
        ),
        MaybeDirectHandle::<JSObject>::new()
    );
    MaybeDirectHandle::from_direct_handle(new_object)
}

pub unsafe fn runtime_clone_object_ic_slow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_clone_object_ic_slow_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_clone_object_ic_slow_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let source = DirectHandle::<Object>::from_handle(args.at::<Object>(0));
    let flags = args.smi_value_at(1);
    return_result_or_failure_3!(clone_object_slow_path(isolate, source, flags), isolate);
}

pub unsafe fn get_clone_target_map_clone_object(
    isolate: *mut Isolate,
    source_map: DirectHandle<Map>,
    override_map: DirectHandle<Map>,
) -> TaggedObject {
    if !(*V8_FLAGS.p()).clone_object_sidestep_transitions.to_bool() {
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
        if result.base.is_heap_object() {
            // Exclude deprecated maps.
            let map = cast::<TaggedHeapObject, Tagged<Map>, Map, HeapObject>(result.base.get_heap_object());
            let is_valid = !Map::is_deprecated(map.arrow());
            // In the case of object assign we need to check the prototype validity
            // cell on the override map. If the override map changed we cannot assume
            // that it is correct to set all properties without any getter/setter in
            // the prototype chain interfering.
            if is_valid {
                if result.base.is_heap_object() {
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
    if !(*V8_FLAGS.p()).clone_object_sidestep_transitions.to_bool() {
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
        if result.base.is_heap_object() {
            // Exclude deprecated maps.
            let map = cast::<TaggedHeapObject, Tagged<Map>, Map, HeapObject>(result.base.get_heap_object());
            let mut is_valid = !Map::is_deprecated(map.arrow());
            // In the case of object assign we need to check the prototype validity
            // cell on the override map. If the override map changed we cannot assume
            // that it is correct to set all properties without any getter/setter in
            // the prototype chain interfering.
            if is_valid {
                let validity_cell = TransitionsAccessor::get_side_step_transition(
                    &raw mut transitions,
                    SideStepTransitionKind::ObjectAssignValidityCell,
                );
                is_valid = validity_cell.base.is_heap_object()
                    && Cell::maybe_value(cast::<TaggedObject, Tagged<Cell>, Cell, Object>(validity_cell).arrow())
                        .base
                        .ne(Map::PROTOTYPE_CHAIN_INVALID.base);
            }
            if is_valid {
                if result.base.is_heap_object() {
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
    if !(*V8_FLAGS.p()).clone_object_sidestep_transitions.to_bool() {
        return;
    }
    // Adding this transition also ensures that when the source map field
    // generalizes, we also generalize the target map.
    TransitionsAccessor::ensure_has_side_step_transitions(isolate, source_map);
    let mut transitions = TransitionsAccessor::new(isolate, source_map.deref(), false);
    TransitionsAccessor::set_side_step_transition(
        &raw mut transitions,
        SideStepTransitionKind::CloneObject,
        TaggedObject::from_tagged_impl(new_target_map.deref().base.base),
    );
}

pub unsafe fn set_clone_target_map_object_assign(
    isolate: *mut Isolate,
    source_map: DirectHandle<Map>,
    new_target_map: DirectHandle<Map>,
    override_map: DirectHandle<Map>,
) {
    if !(*V8_FLAGS.p()).clone_object_sidestep_transitions.to_bool() {
        return;
    }
    // Adding this transition also ensures that when the source map field
    // generalizes, we also generalize the target map.
    // Since we only clone into empty object literals we only need one validity
    // cell on that prototype chain.
    let validity_cell = DirectHandle::<Cell>::from_handle(cast::<HandleCell, Handle<Cell>, Cell, Union<Smi, Cell>>(
        Map::get_or_create_prototype_chain_validity_cell(
            override_map,
            isolate,
            std::ptr::null_mut::<DirectHandle<PrototypeInfo>>(),
        ),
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
}

pub unsafe fn set_clone_target_map_unsupported<const KIND: u32>(
    isolate: *mut Isolate,
    source_map: DirectHandle<Map>,
    override_map: DirectHandle<Map>,
) {
    if !(*V8_FLAGS.p()).clone_object_sidestep_transitions.to_bool() {
        return;
    }
    // Adding this transition also ensures that when the source map field
    // generalizes, we also generalize the target map.
    TransitionsAccessor::ensure_has_side_step_transitions(isolate, source_map);
    TransitionsAccessor::set_side_step_transition(
        &mut TransitionsAccessor::new(isolate, source_map.deref(), false),
        SideStepTransitionKind::kind(KIND),
        TaggedObject::from_tagged_impl(SideStepTransition::UNREACHABLE.base),
    );
}

pub unsafe fn runtime_clone_object_ic_miss(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_clone_object_ic_miss_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_clone_object_ic_miss_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    mut isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let source = DirectHandle::<Object>::from_handle(args.at::<Object>(0));
    let flags = args.smi_value_at(1);
    if !migrate_deprecated(isolate, source) {
        let maybe_vector = args.at::<HeapObject>(3);
        let mut nexus = optional_2::<FeedbackNexus, OptionalMoveBaseFeedbackNexus>::new();
        if is_feedback_vector_heap_object(maybe_vector.deref_heap_object()) {
            let index = args.tagged_index_value_at(2);
            let mut slot = FeedbackVector::to_slot(index as isize);
            optional_2::<FeedbackNexus, OptionalMoveBaseFeedbackNexus>::emplace_isolate_ptr_ref(
                &raw mut nexus,
                &raw mut isolate,
                &mut cast::<Handle<HeapObject>, Handle<FeedbackVector>, FeedbackVector, HeapObject>(maybe_vector),
                &raw mut slot,
            );
        }
        if !is_smi_object(source.deref_object())
            && (!optional_2::<FeedbackNexus, OptionalMoveBaseFeedbackNexus>::to_bool_5(&raw const nexus)
                || !FeedbackNexus::is_megamorphic(
                    optional_2::<FeedbackNexus, OptionalMoveBaseFeedbackNexus>::arrow_mut_feedback_nexus(
                        &raw mut nexus,
                    ),
                ))
        {
            let mut null_proto_literal = (flags & ObjectLiteral::HAS_NULL_PROTOTYPE as i32) != 0;
            let mut source_map = Handle::<Map>::with_object(
                HeapObject::map(
                    cast::<DirectHandle<Object>, DirectHandle<HeapObject>, HeapObject, Object>(source)
                        .arrow()
                        .arrow_heap_object()
                        .arrow(),
                ),
                isolate,
            );
            // In case we are still slack tracking let's defer a decision. The fast
            // case does not support it.
            if !Map::is_inobject_slack_tracking_in_progress(source_map.arrow().arrow()) {
                let mut update_nexus =
                    RuntimeCloneObjectICMissImplClosure { nexus: &raw mut nexus, source_map: &raw mut source_map };
                let mut unsupported = false;
                if !null_proto_literal {
                    let maybe_target = get_clone_target_map_clone_object(
                        isolate,
                        DirectHandle::<Map>::from_handle(source_map),
                        DirectHandle::<Map>::new(),
                    );
                    if maybe_target.base.eq(SideStepTransition::UNREACHABLE.base) {
                        unsupported = true;
                    } else if maybe_target.base.ne(SideStepTransition::EMPTY.base) {
                        let target = handle::<Tagged<Map>, Map>(
                            cast::<TaggedHeapObject, Tagged<Map>, Map, HeapObject>(maybe_target.base.get_heap_object()),
                            isolate,
                        );
                        RuntimeCloneObjectICMissImplClosure::call(
                            &raw const update_nexus,
                            Handle::<Object>::from_handle::<Map>(target),
                        );
                        return TaggedObject::from_tagged_impl(target.deref().base.base);
                    }
                }
                let clone_mode: FastCloneObjectMode = if unsupported {
                    FastCloneObjectMode::NotSupported
                } else {
                    get_clone_mode_for_map(DirectHandle::<Map>::from_handle(source_map), null_proto_literal, isolate)
                };
                let update_state = RuntimeCloneObjectICMissImplClosure_2 {
                    update_nexus: &raw mut update_nexus,
                    source_map: &raw mut source_map,
                    null_proto_literal: &raw mut null_proto_literal,
                    isolate: &raw mut isolate,
                };
                match clone_mode {
                    FastCloneObjectMode::IdenticalMap => {
                        RuntimeCloneObjectICMissImplClosure_2::call(&raw const update_state, source_map);
                        // When returning a map the IC miss handler re-starts from the top.
                        return TaggedObject::from_tagged_impl(source_map.deref().base.base);
                    }
                    FastCloneObjectMode::EmptyObject => {
                        RuntimeCloneObjectICMissImplClosure::call(
                            &raw const update_nexus,
                            Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(Smi::zero(), isolate)),
                        );
                        let mut result = DirectHandle::<JSObject>::new();
                        let isolate_2 = isolate;
                        if !clone_object_slow_path(isolate, source, flags).to(&raw mut result) {
                            return TaggedObject::from_tagged_impl(
                                ReadOnlyRoots::from_isolate(isolate_2).exception().base.base.base,
                            );
                        }
                        return TaggedObject::from_tagged_impl(result.deref().base.base);
                    }
                    FastCloneObjectMode::DifferentMap => {
                        let mut res = DirectHandle::<Object>::new();
                        let isolate_2 = isolate;
                        if !clone_object_slow_path(isolate, source, flags).to_object(&raw mut res) {
                            return TaggedObject::from_tagged_impl(
                                ReadOnlyRoots::from_isolate(isolate_2).exception().base.base.base,
                            );
                        }
                        let result_map = Handle::<Map>::with_object(
                            HeapObject::map(
                                cast::<DirectHandle<Object>, DirectHandle<HeapObject>, HeapObject, Object>(res)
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
                            DirectHandle::<Map>::from_handle(source_map),
                            DirectHandle::<Map>::from_handle(result_map),
                            DirectHandle::<Map>::new(),
                            null_proto_literal,
                            isolate,
                        ) {
                            RuntimeCloneObjectICMissImplClosure_2::call(&raw const update_state, result_map);
                        } else {
                            if can_cache_clone_target_map_transition(
                                DirectHandle::<Map>::from_handle(source_map),
                                optional::<DirectHandle<Map>>::new(),
                                null_proto_literal,
                                isolate,
                            ) {
                                set_clone_target_map_unsupported::<{ SideStepTransitionKind::CloneObject as u32 }>(
                                    isolate,
                                    DirectHandle::<Map>::from_handle(source_map),
                                    DirectHandle::<Map>::new(),
                                );
                            }
                            if optional_2::<FeedbackNexus, OptionalMoveBaseFeedbackNexus>::to_bool_5(&raw const nexus) {
                                FeedbackNexus::configure_megamorphic(optional_2::<
                                    FeedbackNexus,
                                    OptionalMoveBaseFeedbackNexus,
                                >::arrow_mut_feedback_nexus(
                                    &raw mut nexus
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
                if optional_2::<FeedbackNexus, OptionalMoveBaseFeedbackNexus>::to_bool_5(&raw const nexus) {
                    FeedbackNexus::configure_megamorphic(
                        optional_2::<FeedbackNexus, OptionalMoveBaseFeedbackNexus>::arrow_mut_feedback_nexus(
                            &raw mut nexus,
                        ),
                    );
                }
            }
        }
    }
    let mut result = DirectHandle::<JSObject>::new();
    let isolate_2 = isolate;
    if !clone_object_slow_path(isolate, source, flags).to(&raw mut result) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate_2).exception().base.base.base);
    }
    return TaggedObject::from_tagged_impl(result.deref().base.base);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeCloneObjectICMissImplClosure {
    pub nexus: *mut optional_2<FeedbackNexus, OptionalMoveBaseFeedbackNexus>,
    pub source_map: *mut Handle<Map>,
}

impl RuntimeCloneObjectICMissImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, target_map: Handle<Object>) {
        if !optional_2::<FeedbackNexus, OptionalMoveBaseFeedbackNexus>::to_bool_5((*this).nexus) {
            return;
        }
        FeedbackNexus::configure_clone_object(
            optional_2::<FeedbackNexus, OptionalMoveBaseFeedbackNexus>::arrow_mut_feedback_nexus((*this).nexus),
            DirectHandle::<Map>::from_handle(*(*this).source_map),
            &MaybeObjectHandle::with_object(target_map),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeCloneObjectICMissImplClosure_2 {
    pub update_nexus: *mut RuntimeCloneObjectICMissImplClosure,
    pub source_map: *mut Handle<Map>,
    pub null_proto_literal: *mut bool,
    pub isolate: *mut *mut Isolate,
}

impl RuntimeCloneObjectICMissImplClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, target_map: Handle<Map>) {
        RuntimeCloneObjectICMissImplClosure::call(
            (*this).update_nexus,
            Handle::<Object>::from_handle::<Map>(target_map),
        );
        if can_cache_clone_target_map_transition(
            DirectHandle::<Map>::from_handle(*(*this).source_map),
            optional::<DirectHandle<Map>>::from_v_6::<Handle<Map>, Map>(target_map),
            *(*this).null_proto_literal,
            *(*this).isolate,
        ) {
            set_clone_target_map_clone_object(
                *(*this).isolate,
                DirectHandle::<Map>::from_handle(*(*this).source_map),
                DirectHandle::<Map>::from_handle(target_map),
                DirectHandle::<Map>::new(),
            );
        }
    }
}

pub unsafe fn runtime_store_callback_property(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_store_callback_property_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_store_callback_property_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let receiver = DirectHandle::<JSObject>::from_handle(args.at::<JSObject>(0));
    let holder = DirectHandle::<JSObject>::from_handle(args.at::<JSObject>(1));
    let info = DirectHandle::<AccessorInfo>::from_handle(args.at::<AccessorInfo>(2));
    let name = DirectHandle::<Name>::from_handle(args.at::<Name>(3));
    let value = DirectHandle::<Object>::from_handle(args.at::<Object>(4));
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
        return Isolate::throw(isolate, TaggedObject::from_tagged_impl(Factory::new_type_error_with_args_and_args::<DirectHandle<Name>, DirectHandle<JSObject>, Name, JSObject>(Isolate::factory(isolate), MessageTemplate::StrictCannotSetProperty, name, receiver).deref().base.base), std::ptr::null_mut::<MessageLocation>(), false);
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
    let keys_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
        keys.arrow().arrow().arrow() as *const FixedArrayBase,
    ));
    for i in 0..keys_len {
        let next_key = Handle::<Object>::with_object_object(
            <TaggedArrayBase<FixedArray, Object>>::get(
                keys.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i,
            ),
            isolate,
        );
        rt::local!(PropertyKey, key = PropertyKey::construct_handle_2::<Object>(isolate, next_key));
        rt::local!(
            it = LookupIterator::construct_with_key(
                isolate,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(target),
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
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_object_assign_try_fastcase_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_object_assign_try_fastcase_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    mut isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let source = cast::<Handle<Object>, Handle<JSReceiver>, JSReceiver, Object>(args.at::<Object>(0));
    let target = cast::<Handle<Object>, Handle<JSReceiver>, JSReceiver, Object>(args.at::<Object>(1));
    let mut source_map =
        handle::<Tagged<Map>, Map>(HeapObject::map(source.arrow().arrow() as *const HeapObject), isolate);
    let mut target_map =
        handle::<Tagged<Map>, Map>(HeapObject::map(target.arrow().arrow() as *const HeapObject), isolate);
    let roots = ReadOnlyRoots::from_isolate(isolate);
    let maybe_clone_target = get_clone_target_map_object_assign(
        isolate,
        DirectHandle::<Map>::from_handle(source_map),
        DirectHandle::<Map>::from_handle(target_map),
    );
    if maybe_clone_target.base.eq(SideStepTransition::UNREACHABLE.base) {
        return TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base);
    } else if maybe_clone_target.base.ne(SideStepTransition::EMPTY.base) {
        return TaggedObject::from_tagged_impl(
            cast::<TaggedHeapObject, Tagged<Map>, Map, HeapObject>(maybe_clone_target.base.get_heap_object()).base.base,
        );
    }
    let update_cache = RuntimeObjectAssignTryFastcaseImplClosure {
        source_map: &raw mut source_map,
        isolate: &raw mut isolate,
        target_map: &raw mut target_map,
    };
    let update_cache_not_clonable = RuntimeObjectAssignTryFastcaseImplClosure_2 {
        source_map: &raw mut source_map,
        isolate: &raw mut isolate,
        target_map: &raw mut target_map,
    };
    // In case we are still slack tracking let's defer a decision. The fast case
    // does not support it.
    if Map::is_inobject_slack_tracking_in_progress(source_map.arrow().arrow())
        || Map::is_inobject_slack_tracking_in_progress(target_map.arrow().arrow())
    {
        return TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base);
    }
    if maybe_can_clone_object_for_object_assign(
        DirectHandle::<JSReceiver>::from_handle(source),
        DirectHandle::<Map>::from_handle(source_map),
        DirectHandle::<JSReceiver>::from_handle(target),
        isolate,
    ) {
        check!(
            Map::only_has_simple_properties(HeapObject::map(target.arrow().arrow() as *const HeapObject).arrow()),
            c"target->map()->OnlyHasSimpleProperties()"
        );
        JSReceiver::set_or_copy_data_properties(
            isolate,
            DirectHandle::<JSReceiver>::from_handle(target),
            DirectHandle::<Object>::from_handle_js_receiver(source),
            PropertiesEnumerationMode::EnumerationOrder,
            Vector::<DirectHandle<Object>>::new(),
            true,
        );
        let clone_target_map =
            handle::<Tagged<Map>, Map>(HeapObject::map(target.arrow().arrow() as *const HeapObject), isolate);
        if Map::is_inobject_slack_tracking_in_progress(clone_target_map.arrow().arrow()) {
            return TaggedObject::from_tagged_impl(roots.true_value().base.base.base);
        }
        if can_fast_clone_object_to_object_literal(
            DirectHandle::<Map>::from_handle(source_map),
            DirectHandle::<Map>::from_handle(clone_target_map),
            DirectHandle::<Map>::from_handle(target_map),
            false,
            isolate,
        ) {
            check!(
                Map::only_has_simple_properties(HeapObject::map(target.arrow().arrow() as *const HeapObject).arrow()),
                c"target->map()->OnlyHasSimpleProperties()"
            );
            RuntimeObjectAssignTryFastcaseImplClosure::call(&raw const update_cache, clone_target_map);
        } else {
            RuntimeObjectAssignTryFastcaseImplClosure_2::call(&raw const update_cache_not_clonable);
        }
        // We already did the copying here. Thus, returning true to cause the
        // CSA builtin to skip assigning anything.
        return TaggedObject::from_tagged_impl(roots.true_value().base.base.base);
    }
    RuntimeObjectAssignTryFastcaseImplClosure_2::call(&raw const update_cache_not_clonable);
    TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeObjectAssignTryFastcaseImplClosure {
    pub source_map: *mut Handle<Map>,
    pub isolate: *mut *mut Isolate,
    pub target_map: *mut Handle<Map>,
}

impl RuntimeObjectAssignTryFastcaseImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, clone_target_map: Handle<Map>) {
        if can_cache_clone_target_map_transition(
            DirectHandle::<Map>::from_handle(*(*this).source_map),
            optional::<DirectHandle<Map>>::from_v_6::<Handle<Map>, Map>(clone_target_map),
            false,
            *(*this).isolate,
        ) {
            set_clone_target_map_object_assign(
                *(*this).isolate,
                DirectHandle::<Map>::from_handle(*(*this).source_map),
                DirectHandle::<Map>::from_handle(clone_target_map),
                DirectHandle::<Map>::from_handle(*(*this).target_map),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeObjectAssignTryFastcaseImplClosure_2 {
    pub source_map: *mut Handle<Map>,
    pub isolate: *mut *mut Isolate,
    pub target_map: *mut Handle<Map>,
}

impl RuntimeObjectAssignTryFastcaseImplClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if can_cache_clone_target_map_transition(
            DirectHandle::<Map>::from_handle(*(*this).source_map),
            optional::<DirectHandle<Map>>::new(),
            false,
            *(*this).isolate,
        ) {
            set_clone_target_map_unsupported::<{ SideStepTransitionKind::ObjectAssign as u32 }>(
                *(*this).isolate,
                DirectHandle::<Map>::from_handle(*(*this).source_map),
                DirectHandle::<Map>::from_handle(*(*this).target_map),
            );
        }
    }
}

/// *
/// Loads a property with an interceptor performing post interceptor
/// lookup if interceptor failed.
pub unsafe fn runtime_load_property_past_interceptor(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // *
    // Loads a property with an interceptor performing post interceptor
    // lookup if interceptor failed.
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_load_property_past_interceptor_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_load_property_past_interceptor_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let name = DirectHandle::<Name>::from_handle(args.at::<Name>(0));
    let receiver = DirectHandle::<UnionHeapNumberBigInt>::from_handle(args.at::<UnionHeapNumberBigInt>(1));
    let holder = DirectHandle::<JSObject>::from_handle(args.at::<JSObject>(2));
    let interceptor = DirectHandle::<InterceptorInfo>::from_handle(args.at::<InterceptorInfo>(3));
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
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(holder),
                LookupIteratorConfiguration::DEFAULT
            )
        );
        // Skip any lookup work until we hit the interceptor.
        while !matches!(LookupIterator::state(it), LookupIteratorState::INTERCEPTOR) {
            check!(LookupIterator::is_found(it), c"it.IsFound()");
            LookupIterator::next(it);
        }
        // Skip past the interceptor.
        LookupIterator::next(it);
        let mut result = DirectHandle::<Object>::new();
        assign_return_failure_on_exception_2!(&raw mut result, Object::get_property(it, false), isolate);
        if LookupIterator::is_found(it) {
            return result.deref_object();
        }
    }
    let slot = args.tagged_index_value_at(4);
    let vector = DirectHandle::<FeedbackVector>::from_handle(args.at::<FeedbackVector>(5));
    let vector_slot = FeedbackVector::to_slot(slot as isize);
    let slot_kind = FeedbackVector::get_kind(vector.arrow().arrow().arrow(), vector_slot);
    // It could actually be any kind of load IC slot here but the predicate
    // handles all the cases properly.
    if !LoadIC::should_throw_reference_error_with_kind(slot_kind) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    // Throw a reference error.
    return Isolate::throw(
        isolate,
        TaggedObject::from_tagged_impl(
            Factory::new_reference_error_with_args::<DirectHandle<Name>, Name>(
                Isolate::factory(isolate),
                MessageTemplate::NotDefined,
                name,
            )
            .deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
}

pub unsafe fn runtime_store_property_past_interceptor(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_store_property_past_interceptor_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_store_property_past_interceptor_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle::<Object>::from_handle(args.at::<Object>(0));
    let receiver = DirectHandle::<JSObject>::from_handle(args.at::<JSObject>(1));
    let name = DirectHandle::<Name>::from_handle(args.at::<Name>(2));
    let interceptor = DirectHandle::<InterceptorInfo>::from_handle(args.at::<InterceptorInfo>(3));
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
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(receiver),
            name,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(holder),
            config
        )
    );
    // Skip past any access check on the receiver - they were already done
    // by the IC dispatcher.
    while matches!(LookupIterator::state(it), LookupIteratorState::ACCESS_CHECK) {
        LookupIterator::next(it);
    }
    if !non_masking {
        // Skip past the interceptor on the interceptor_holder.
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
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_load_element_with_interceptor_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_load_element_with_interceptor_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    // TODO(verwaest): This should probably get the holder and receiver as input.
    let _scope = rt::scoped(HandleScope::new(isolate));
    let holder = DirectHandle::<JSObject>::from_handle(args.at::<JSObject>(0));
    // This function is called only for receiver-is-holder case.
    let receiver = holder;
    let index = args.smi_value_at(1) as u32;
    let interceptor = DirectHandle::<InterceptorInfo>::with_object(
        JSObject::get_indexed_interceptor(holder.arrow().arrow().arrow()),
        isolate,
    );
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
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(receiver),
                index as usize,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(holder),
                LookupIteratorConfiguration::DEFAULT
            )
        );
        LookupIterator::next(it);
        assign_return_failure_on_exception_2!(&raw mut result, Object::get_property(it, false), isolate);
    }
    result.deref_object()
}

pub unsafe fn runtime_keyed_has_ic_miss(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_keyed_has_ic_miss_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_keyed_has_ic_miss_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let receiver = args.at::<UnionHeapNumberBigInt>(0);
    let key = args.at::<Object>(1);
    let slot = args.tagged_index_value_at(2);
    let maybe_vector = args.at::<HeapObject>(3);
    let mut vector = Handle::<FeedbackVector>::new();
    if !is_undefined(maybe_vector.deref_heap_object()) {
        vector = cast::<Handle<HeapObject>, Handle<FeedbackVector>, FeedbackVector, HeapObject>(maybe_vector);
    }
    let vector_slot = FeedbackVector::to_slot(slot as isize);
    rt::object!(ic = KeyedLoadIC::construct(isolate, vector, vector_slot, FeedbackSlotKind::HasKeyed));
    IC::update_state(
        ic as *mut IC,
        DirectHandle::<Object>::from_handle_js_any(receiver),
        DirectHandle::<Object>::from_handle(key),
    );
    return_result_or_failure!(KeyedLoadIC::load(ic, receiver, key), isolate);
}

pub unsafe fn runtime_has_element_with_interceptor(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_has_element_with_interceptor_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_has_element_with_interceptor_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let holder = DirectHandle::<JSObject>::from_handle(args.at::<JSObject>(0));
    let index = args.smi_value_at(1) as u32;
    {
        let interceptor = DirectHandle::<InterceptorInfo>::with_object(
            JSObject::get_indexed_interceptor(holder.arrow().arrow().arrow()),
            isolate,
        );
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
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(holder),
            index as usize,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(holder),
            LookupIteratorConfiguration::DEFAULT
        )
    );
    LookupIterator::next(it);
    let maybe = JSReceiver::has_property(it);
    if maybe.is_nothing() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate).boolean_value(Maybe::<bool>::from_just(&raw const maybe)).base.base.base,
    )
}
