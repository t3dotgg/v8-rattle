// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ic/ic-inl.h, src/ic/ic.cc, src/ic/ic.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_internal::kNullAddress;
use crate::include::v8_maybe::{
    Just_bool_148, Maybe_ShouldThrow, Maybe_bool, Nothing_ShouldThrow, Nothing_bool, kNullMaybe,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::atomic::__atomic_base_u32_0;
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::string::string;
use crate::src::api::api_arguments::PropertyCallbackArguments;
use crate::src::ast::ast::ObjectLiteral;
use crate::src::base::bit_field::base_BitField_Kind_0_4_7db43;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::{AllowAllocation, SafeHeapObjectSize};
use crate::src::base::vector::Vector_DirectHandle_Object;
use crate::src::builtins::accessors::Accessors;
use crate::src::builtins::builtins::{Builtin, Builtins, op_lt};
use crate::src::codegen::reloc_info::FLUSH_ICACHE_IF_NEEDED;
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::common::code_memory_access::WritableJitAllocation;
use crate::src::common::globals::{
    CreateKeyedAccessLoadMode, GeneralizeKeyedAccessLoadMode, IcCheckType, InlineCacheState,
    IsImmutableLexicalVariableMode, KeyedAccessLoadMode, KeyedAccessStoreMode, LoadModeHandlesHoles,
    LoadModeHandlesOOB, StoreModeCanGrow, StoreModeIsInBounds, StoreOrigin, allocation_type, concurrency_mode,
    ic_check_type, inline_cache_state, kDontThrow, kEnumerationOrder, kMaxSafeInteger, kPropertyAdditionOrder,
    kStartAtPrototype, kStartAtReceiver, kTaggedSizeLog2, kThrowOnError, keyed_access_load_mode,
    keyed_access_store_mode, new_js_object_type, store_origin, typeof_mode,
};
use crate::src::common::message_template::{MessageTemplate, message_template};
use crate::src::copies::base::logging::{CmpEQImpl_InlineCacheState_609f, CmpEQImpl_bc2e};
use crate::src::copies::lib::__functional::function::__Cr_function_fn_c0c0a;
use crate::src::copies::lib::__optional::optional::{
    optional_DirectHandle_Map, optional_DisallowSandboxAccess, optional_FeedbackNexus, optional_Tagged_NativeContext,
};
use crate::src::copies::lib::__utility::pair::{get_0_55cd, get_1_54c7, pair_DirectHandle_Map_aa6b};
use crate::src::copies::lib::__vector::vector::vector_MaybeObjectHandle;
use crate::src::copies::lib::span::span_DirectHandle_Map;
use crate::src::copies::lib::tuple::{
    tie_Tagged_AbstractCode_i32, tuple_Tagged_AbstractCode_i32, tuple_Tagged_AbstractCode_ref_i32_ref,
};
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::frame_constants::CommonFrameConstants;
use crate::src::execution::frames::{JavaScriptFrame, JavaScriptStackFrameIterator, StackFrame};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::{ErrorUtils, MessageLocation};
use crate::src::execution::protectors::Protectors;
use crate::src::execution::tiering_manager::TieringManager;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandleVector_Map, DirectHandle_AccessorInfo, DirectHandle_Cell, DirectHandle_Context,
    DirectHandle_DescriptorArray, DirectHandle_FeedbackVector, DirectHandle_FixedArray,
    DirectHandle_FunctionTemplateInfo, DirectHandle_HeapObject, DirectHandle_InterceptorInfo, DirectHandle_JSAny,
    DirectHandle_JSArray, DirectHandle_JSFunction, DirectHandle_JSGlobalObject, DirectHandle_JSObject,
    DirectHandle_JSReceiver, DirectHandle_Map, DirectHandle_Name, DirectHandle_NativeContext, DirectHandle_Object,
    DirectHandle_ObjectHashTable, DirectHandle_PrototypeInfo, DirectHandle_ScriptContextTable, DirectHandle_Smi,
    DirectHandle_String_, DirectHandle_Union_Smi_Cell, DirectHandle_WeakHomomorphicFixedArray, HandleScope,
    Handle_Code, Handle_FeedbackVector, Handle_InstructionStream, Handle_JSAny, Handle_Map, Handle_Name, Handle_Object,
    Handle_Smi, Is_Undefined_Object, MapHandles, direct_handle_FunctionTemplateInfo, direct_handle_InternalizedString,
    direct_handle_Map, direct_handle_NativeContext, direct_handle_Union_Smi_Cell, handle_Context, handle_Map,
    handle_Smi, indirect_handle_AccessorPair, indirect_handle_JSObject_Isolate_ptr,
    indirect_handle_JSProxy_Isolate_ptr, indirect_handle_Map,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle_JSObject, MaybeDirectHandle_Map, MaybeDirectHandle_Object, MaybeDirectHandle_Union_Smi_Cell,
    MaybeHandle_Map, MaybeHandle_Object, MaybeObjectDirectHandle, MaybeObjectHandle, kNullMaybeHandle,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::ic::call_optimization::{CallOptimization, CallOptimization_HolderLookup};
use crate::src::ic::handler_configuration::{LoadHandler, StoreHandler, load_handler_kind};
use crate::src::ic::ic_stats::{ICInfo, ICStats};
use crate::src::ic::stub_cache::StubCache;
use crate::src::logging::log::V8FileLogger;
use crate::src::logging::tracing_flags::{TracingFlags, TracingFlags_ic_stats};
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::casting::{
    Cast_0593, Cast_0d39, Cast_2cdb, Cast_80ab, Cast_AccessorInfo_Object_DirectHandle,
    Cast_AccessorPair_Object_DirectHandle, Cast_Cell_Object_Tagged, Cast_Cell_Union_Smi_Cell_Handle,
    Cast_DataHandler_HeapObject_Tagged, Cast_FeedbackVector_HeapObject_Handle, Cast_HeapNumber_Object_Tagged,
    Cast_HeapObject_97f0, Cast_HeapObject_JSAny_Handle, Cast_HeapObject_Object_DirectHandle,
    Cast_HeapObject_Object_Tagged, Cast_JSAny_Object_DirectHandle, Cast_JSArray_JSAny_DirectHandle,
    Cast_JSArray_JSAny_Handle, Cast_JSArray_Object_DirectHandle, Cast_JSArray_Object_Tagged,
    Cast_JSFunction_Object_Tagged, Cast_JSGlobalObject_JSAny_Tagged, Cast_JSObject_HeapObject_DirectHandle,
    Cast_JSObject_JSAny_DirectHandle, Cast_JSObject_JSAny_Handle, Cast_JSObject_Object_DirectHandle,
    Cast_JSObject_Object_Tagged, Cast_JSReceiver_JSAny_DirectHandle, Cast_JSReceiver_JSAny_Handle,
    Cast_JSReceiver_Object_DirectHandle, Cast_JSReceiver_Object_Handle, Cast_JSTypedArray_Object_Tagged,
    Cast_Map_HeapObject_Tagged, Cast_Name_Object_DirectHandle, Cast_String__Name_Handle, Cast_String__Object_Handle,
    Cast_String__Object_Tagged, Cast_Symbol_Object_Handle, Cast_ThinString_Object_Tagged,
    TryCast_JSFunction_Object_DirectHandle, TryCast_Smi_MaybeObject_Tagged,
};
use crate::src::objects::cell::Cell;
use crate::src::objects::contexts::{Context, ScriptContextTable};
use crate::src::objects::data_handler::DataHandler;
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::elements_kind::{
    DICTIONARY_ELEMENTS, HOLEY_DOUBLE_ELEMENTS, HOLEY_ELEMENTS, IsAnyNonextensibleElementsKind, IsHoleyElementsKind,
    IsMoreGeneralElementsKindTransition, IsSimpleMapChangeTransition, IsSloppyArgumentsElementsKind,
    IsSmiOrObjectElementsKind,
};
use crate::src::objects::feedback_vector::{
    FeedbackIterator, FeedbackNexus, FeedbackSlotKind, FeedbackVector, IsDefineKeyedOwnICKind, IsDefineNamedOwnICKind,
    IsKeyedHasICKind, IsKeyedLoadICKind, IsKeyedStoreICKind, IsLoadGlobalICKind, IsLoadICKind, IsStoreGlobalICKind,
    IsStoreInArrayLiteralICKind, MapsAndHandlers, MapsAndHandlers_Iterator_, feedback_slot_kind,
};
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::field_type::{FieldType, IsAny};
use crate::src::objects::fixed_array::{TaggedArrayBase_56cf, TaggedArrayBase_FixedArray_Object, WeakHomomorphicFixedArray};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::hash_table::{HashTable_ObjectHashTable_132a, ObjectHashTableBase_ObjectHashTable_cadf};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{
    HeapObject, IsAccessorInfo, IsAccessorPair, IsCallableJSFunction, IsDataHandler_Tagged_HeapObject,
    IsFeedbackVector_Tagged_HeapObject, IsFunctionTemplateInfo, IsHeapNumber, IsInternalizedString,
    IsJSArgumentsObject_Tagged_HeapObject, IsJSArray, IsJSArray_Tagged_HeapObject, IsJSFunction,
    IsJSGlobalObject_Tagged_HeapObject, IsJSGlobalProxy, IsJSGlobalProxy_Tagged_HeapObject,
    IsJSModuleNamespace_Tagged_HeapObject, IsJSObject, IsJSObject_Tagged_HeapObject, IsJSPrimitiveWrapper, IsJSProxy,
    IsJSProxy_Tagged_HeapObject, IsJSReceiver, IsJSTypedArray, IsJSTypedArray_Tagged_HeapObject, IsName, IsString,
    IsString_Tagged_HeapObject, IsSymbol, IsThinString, IsWasmObject, IsWasmObject_Tagged_HeapObject,
};
use crate::src::objects::instance_type::{
    IsAnyWasmObjectMap, IsHeapNumberMap, IsJSApiObject_InstanceType, IsJSArgumentsObjectMap, IsJSArrayMap,
    IsJSObjectMap, IsJSProxyMap, IsJSTypedArrayMap, IsStringMap, IsWasmObject_InstanceType,
};
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::JSTypedArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSGlobalObject, JSObject, JSReceiver};
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::keys::{KeyAccumulator, get_keys_conversion, key_collection_mode};
use crate::src::objects::lookup::{LookupIterator, LookupIterator_Configuration, LookupIterator_State, PropertyKey};
use crate::src::objects::map::{IsBooleanMap, IsNullOrUndefinedMap, Map};
use crate::src::objects::module::{JSDeferredModuleNamespace, JSModuleNamespace, Module};
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::objects::{
    GetShouldThrow, IsAccessCheckNeeded, IsAccessCheckNeeded_Tagged_HeapObject, IsSpecialReceiverMap, IsStringWrapper,
    Object, UPDATE_WRITE_BARRIER, enforce_define_semantics,
};
use crate::src::objects::oddball_predicates::{IsNullOrUndefined, IsNull_Tagged_HeapObject, IsUndefined_Tagged_HeapObject};
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::property_details::{
    ABSENT, NONE, ONLY_ENUMERABLE, READ_ONLY, Representation, property_constness, property_kind, property_location,
};
use crate::src::objects::prototype::PrototypeIterator;
use crate::src::objects::scope_info::VariableLookupResult;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{String_, ThinString};
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::{
    MakeWeak_Map, Tagged_AbstractCode, Tagged_FeedbackVector, Tagged_HeapObject, Tagged_JSFunction, Tagged_JSReceiver,
    Tagged_Map, Tagged_MaybeObject, Tagged_Object, Tagged_Smi,
};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::transitions::{SideStepTransition, TransitionsAccessor, side_step_transition_kind};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::runtime::runtime::Runtime;
use crate::src::snapshot::embedded::embedded_data::OffHeapInstructionStream;
use crate::src::tracing::tracing_category_observer::TracingCategoryObserver;
use crate::src::utils::utils::FeedbackSlot;
use crate::third_party::libc__::src::src::string::to_string_i32;

impl IC {
    #[inline]
    pub unsafe fn update_lookup_start_object_map(this: *mut Self, object: DirectHandle_Object) {
        if IsSmi_Tagged_Object(object.op_deref()) {
            (*this).lookup_start_object_map_ =
                FactoryBase_Factory::heap_number_map(Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory);
        } else {
            (*this).lookup_start_object_map_ = handle_Map(
                HeapObject::map(
                    Cast_HeapObject_Object_Tagged(object.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                ),
                (*this).isolate_,
            );
        }
    }

    #[inline]
    pub unsafe fn vector_needs_update(this: *mut Self) -> bool {
        if Self::state(this) == inline_cache_state::NO_FEEDBACK {
            return false;
        }
        !(*this).vector_set_
            && (Self::state(this) != inline_cache_state::MEGAMORPHIC
                || FeedbackNexus::GetKeyType(Self::nexus(this)) != ic_check_type::kElement)
    }

    pub unsafe fn TransitionMarkFromState(this: *mut Self, state: InlineCacheState) -> i8 {
        match state {
            inline_cache_state::NO_FEEDBACK => return b'X' as i8,
            inline_cache_state::UNINITIALIZED => return b'0' as i8,
            inline_cache_state::MONOMORPHIC => return b'1' as i8,
            inline_cache_state::RECOMPUTE_HANDLER => return b'^' as i8,
            inline_cache_state::POLYMORPHIC => return b'P' as i8,
            inline_cache_state::HOMOMORPHIC => return b'H' as i8,
            inline_cache_state::MEGAMORPHIC => return b'N' as i8,
            inline_cache_state::MEGADOM => return b'D' as i8,
            inline_cache_state::GENERIC => return b'G' as i8,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

pub unsafe fn MayHaveTypedArrayInPrototypeChain(isolate: *mut Isolate, object: DirectHandle_JSObject) -> bool {
    {
        rt::local!(iter, PrototypeIterator);
        PrototypeIterator::ctor(
            iter,
            isolate,
            Tagged_JSReceiver::new_JSObject(object.op_deref()),
            kStartAtPrototype,
            PrototypeIterator::END_AT_NULL,
        );
        while !PrototypeIterator::IsAtEnd(iter) {
            // Be conservative, don't walk into proxies.
            if IsJSProxy_Tagged_HeapObject(PrototypeIterator::GetCurrent_JSPrototype(iter).base) {
                return true;
            }
            if IsJSTypedArray_Tagged_HeapObject(PrototypeIterator::GetCurrent_JSPrototype(iter).base) {
                return true;
            }
            PrototypeIterator::Advance(iter);
        }
    }
    false
}

pub unsafe fn GetModifier(mode: KeyedAccessLoadMode) -> *const i8 {
    match mode {
        keyed_access_load_mode::kHandleOOB => return c".OOB".as_ptr(),
        keyed_access_load_mode::kHandleHoles => return c".HOLES".as_ptr(),
        keyed_access_load_mode::kHandleOOBAndHoles => return c".OOB+HOLES".as_ptr(),
        keyed_access_load_mode::kInBounds => return rt::EMPTY.as_ptr(),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn GetModifier_KeyedAccessStoreMode(mode: KeyedAccessStoreMode) -> *const i8 {
    match mode {
        keyed_access_store_mode::kHandleCOW => return c".COW".as_ptr(),
        keyed_access_store_mode::kGrowAndHandleCOW => return c".STORE+COW".as_ptr(),
        keyed_access_store_mode::kIgnoreTypedArrayOOB => return c".IGNORE_OOB".as_ptr(),
        keyed_access_store_mode::kInBounds => return rt::EMPTY.as_ptr(),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl IC {
    pub unsafe fn TraceIC(this: *mut Self, type_: *const i8, name: DirectHandle_Object) {
        if !TracingFlags::is_ic_stats_enabled() {
            return;
        }
        let new_state: InlineCacheState = if Self::state(this) == inline_cache_state::NO_FEEDBACK {
            inline_cache_state::NO_FEEDBACK
        } else {
            FeedbackNexus::ic_state(Self::nexus(this))
        };
        Self::TraceIC_InlineCacheState(this, type_, name, Self::state(this), new_state);
    }

    pub unsafe fn TraceIC_InlineCacheState(
        this: *mut Self,
        type_: *const i8,
        name: DirectHandle_Object,
        old_state: InlineCacheState,
        new_state: InlineCacheState,
    ) {
        if !TracingFlags::is_ic_stats_enabled() {
            return;
        }
        let map = DirectHandle_Map::new_Map(Self::lookup_start_object_map(this));
        let mut modifier: *const i8 = rt::EMPTY.as_ptr();
        if Self::state(this) == inline_cache_state::NO_FEEDBACK {
            modifier = rt::EMPTY.as_ptr();
        } else if Self::IsKeyedLoadIC(this) {
            let mode = FeedbackNexus::GetKeyedAccessLoadMode(Self::nexus(this));
            modifier = GetModifier(mode);
        } else if Self::IsKeyedStoreIC(this) || Self::IsStoreInArrayLiteralIC(this) || Self::IsDefineKeyedOwnIC(this) {
            let mode = FeedbackNexus::GetKeyedAccessStoreMode(Self::nexus(this));
            modifier = GetModifier_KeyedAccessStoreMode(mode);
        }
        let keyed_prefix: bool = Self::is_keyed(this) && !Self::IsStoreInArrayLiteralIC(this);
        if (__atomic_base_u32_0::load(&raw const (*TracingFlags_ic_stats.p()).base.base, memory_order_relaxed)
            & TracingCategoryObserver::ENABLED_BY_TRACING)
            == 0
        {
            if (*v8_flags.p()).log.to_bool() {
                V8FileLogger::ICEvent(
                    Isolate::v8_file_logger(Self::isolate(this)),
                    type_,
                    keyed_prefix,
                    map,
                    name,
                    Self::TransitionMarkFromState(this, old_state),
                    Self::TransitionMarkFromState(this, new_state),
                    modifier,
                    (*this).slow_stub_reason_,
                );
            }
            return;
        }
        rt::local!(it, JavaScriptStackFrameIterator);
        JavaScriptStackFrameIterator::ctor(it, Self::isolate(this));
        let frame = JavaScriptStackFrameIterator::frame(it);
        let ic_stats = ICStats::instance();
        if !ICStats::Begin(ic_stats) {
            return;
        }
        let function: Tagged_JSFunction = JavaScriptFrame::function(frame);
        let ic_info: *mut ICInfo = ICStats::Current(ic_stats);
        string::op_assign_i8_ptr(
            &raw mut (*ic_info).type_,
            if keyed_prefix { c"Keyed".as_ptr() } else { rt::EMPTY.as_ptr() },
        );
        string::op_add_assign_i8_ptr(&raw mut (*ic_info).type_, type_);
        let mut code_offset: i32 = 0;
        let mut code = Tagged_AbstractCode::new();
        let mut t_2: tuple_Tagged_AbstractCode_i32 = JavaScriptFrame::GetActiveCodeAndOffset(frame);
        tuple_Tagged_AbstractCode_ref_i32_ref::op_assign_Tagged_AbstractCode_i32_0(
            &mut tie_Tagged_AbstractCode_i32(&raw mut code, &raw mut code_offset),
            &raw mut t_2,
        );
        JavaScriptFrame::CollectFunctionAndOffsetForICStats(Self::isolate(this), function, code, code_offset);
        // Reserve enough space for IC transition state, the longest length is 17.
        string::reserve(&raw mut (*ic_info).state, 17);
        string::op_assign_i8_ptr(&raw mut (*ic_info).state, c"(".as_ptr());
        string::op_add_assign(&raw mut (*ic_info).state, Self::TransitionMarkFromState(this, old_state));
        string::op_add_assign_i8_ptr(&raw mut (*ic_info).state, c"->".as_ptr());
        string::op_add_assign(&raw mut (*ic_info).state, Self::TransitionMarkFromState(this, new_state));
        string::op_add_assign_i8_ptr(&raw mut (*ic_info).state, modifier);
        string::op_add_assign(&raw mut (*ic_info).state, b')' as i8);
        if !map.is_null() {
            (*ic_info).map =
                HeapObject::ptr(map.op_arrow().op_arrow().op_arrow() as *const HeapObject) as *mut rt::c_void;
            (*ic_info).is_dictionary_map = Map::is_dictionary_map(map.op_arrow().op_arrow().op_arrow());
            (*ic_info).number_of_own_descriptors =
                Map::NumberOfOwnDescriptors(map.op_arrow().op_arrow().op_arrow()) as u32;
            {
                rt::temp!(t_3, string);
                to_string_i32(t_3.p(), Map::instance_type(map.op_arrow().op_arrow().op_arrow()) as i32);
                string::__Cr_op_assign_string_ref_7549b(&raw mut (*ic_info).instance_type, t_3.live())
            };
        } else {
            (*ic_info).map = std::ptr::null_mut::<rt::c_void>();
        }
        // TODO(lpy) Add name as key field in ICStats.
        ICStats::End(ic_stats);
    }

    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        vector: Handle_FeedbackVector,
        slot: FeedbackSlot,
        kind: FeedbackSlotKind,
        caller_frame_type: CallerFrameType,
    ) {
        (*this).vptr = &raw const IC_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).vector_set_ = false;
        (*this).kind_ = kind;
        (*this).lookup_start_object_map_ = Handle_Map::new();
        (*this).accessor_ = MaybeHandle_Object::new();
        MapHandles::ctor_Isolate(&raw mut (*this).target_maps_, isolate);
        (*this).target_maps_set_ = false;
        (*this).slow_stub_reason_ = std::ptr::null::<i8>();
        FeedbackNexus::ctor(&raw mut (*this).nexus_, isolate, vector, slot);
        (*this).state_ = if vector.base.is_null() {
            inline_cache_state::NO_FEEDBACK
        } else {
            FeedbackNexus::ic_state(&raw const (*this).nexus_)
        };
        (*this).old_state_ = (*this).state_;
        (*this).caller_frame_type_ = caller_frame_type;
    }
}

pub unsafe fn LookupForRead(it: *mut LookupIterator, is_has_property: bool) {
    loop {
        'next: {
            match LookupIterator::state(it) {
                LookupIterator::TRANSITION => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                LookupIterator::JSPROXY => return,
                LookupIterator::WASM_OBJECT => break 'next,
                LookupIterator::INTERCEPTOR => {
                    // If there is a getter, return; otherwise loop to perform the lookup.
                    let holder = LookupIterator::GetHolder_JSObject(it);
                    let interceptor = JSObject::GetNamedInterceptor(holder.op_arrow().op_arrow().op_arrow());
                    if InterceptorInfo::has_getter(interceptor.op_arrow()) {
                        return;
                    }
                    if is_has_property && InterceptorInfo::has_query(interceptor.op_arrow()) {
                        return;
                    }
                    break 'next;
                }
                LookupIterator::ACCESS_CHECK => {
                    // ICs only support access checks on the lookup start object (when it
                    // is a global proxy), not on objects in the prototype chain.
                    if LookupIterator::GetHolder_JSObject(it)
                        .is_identical_to_JSAny(LookupIterator::lookup_start_object(it))
                        && !IsAccessCheckNeeded_Tagged_HeapObject(
                            LookupIterator::GetHolder_JSObject(it).op_deref().base,
                        )
                    {
                        break 'next;
                    }
                    return;
                }
                LookupIterator::MODULE_NAMESPACE => {
                    if JSDeferredModuleNamespace::TriggersEvaluation(it) {
                        return;
                    }
                    JSModuleNamespace::MaybeCountMissingDefaultWithStarExport(it);
                    // Once a deferred module is evaluated, we will fallback to perform IC
                    // as an ordinary module namespace. This way it can be either ACCESSOR
                    // or NOT_FOUND state.
                    break 'next;
                }
                LookupIterator::ACCESSOR
                | LookupIterator::TYPED_ARRAY_INDEX_NOT_FOUND
                | LookupIterator::DATA
                | LookupIterator::STRING_LOOKUP_START_OBJECT
                | LookupIterator::NOT_FOUND => return,
                _ => {}
            }
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        LookupIterator::Next(it);
    }
}

impl IC {
    pub unsafe fn ShouldRecomputeHandler(this: *mut Self, name: DirectHandle_Name) -> bool {
        if !Self::RecomputeHandlerForName(this, DirectHandle_Object::new_Name_DirectHandle_Name(name)) {
            return false;
        }
        // This is a contextual access, always just update the handler and stay
        // monomorphic.
        if Self::IsGlobalIC(this) {
            return true;
        }
        let maybe_handler = FeedbackNexus::FindHandlerForMap(
            Self::nexus(this),
            DirectHandle_Map::new_Map(Self::lookup_start_object_map(this)),
        );
        // The current map wasn't handled yet. There's no reason to stay monomorphic,
        // *unless* we're moving from a deprecated map to its replacement, or
        // to a more general elements kind.
        // TODO(verwaest): Check if the current map is actually what the old map
        // would transition to.
        if maybe_handler.is_null() {
            if !IsJSObjectMap(Self::lookup_start_object_map(this).op_deref()) {
                return false;
            }
            let first_map = Self::FirstTargetMap(this);
            if first_map.base.is_null() {
                return false;
            }
            let old_map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(first_map, Self::isolate(this));
            if Map::is_deprecated(old_map.op_arrow().op_arrow().op_arrow()) {
                return true;
            }
            return IsMoreGeneralElementsKindTransition(
                Map::elements_kind(old_map.op_arrow().op_arrow().op_arrow()),
                Map::elements_kind(Self::lookup_start_object_map(this).op_arrow().op_arrow()),
            );
        }
        true
    }

    pub unsafe fn RecomputeHandlerForName(this: *mut Self, name: DirectHandle_Object) -> bool {
        if Self::is_keyed(this) {
            // Determine whether the failure is due to a name failure.
            if !IsName(name.op_deref()) {
                return false;
            }
            let stub_name = FeedbackNexus::GetName(Self::nexus(this));
            if name.op_deref().base.op_ne_1_usize(stub_name.base.base) {
                return false;
            }
        }
        true
    }

    pub unsafe fn UpdateState(this: *mut Self, lookup_start_object: DirectHandle_Object, name: DirectHandle_Object) {
        if Self::state(this) == inline_cache_state::NO_FEEDBACK {
            return;
        }
        Self::update_lookup_start_object_map(this, lookup_start_object);
        if !IsName(name.op_deref()) {
            return;
        }
        if Self::state(this) != inline_cache_state::MONOMORPHIC && Self::state(this) != inline_cache_state::POLYMORPHIC
        {
            return;
        }
        if IsNullOrUndefined(lookup_start_object.op_deref()) {
            return;
        }
        // Remove the target from the code cache if it became invalid
        // because of changes in the prototype chain to avoid hitting it
        // again.
        if Self::ShouldRecomputeHandler(this, Cast_Name_Object_DirectHandle(name, SourceLocation::CurrentIfDebug())) {
            Self::MarkRecomputeHandler(this, name);
        }
    }

    pub unsafe fn CanUpdateElementIC(this: *const Self) -> bool {
        Self::state(this) == inline_cache_state::UNINITIALIZED
            || ((Self::state(this) == inline_cache_state::MONOMORPHIC
                || Self::state(this) == inline_cache_state::POLYMORPHIC)
                && FeedbackNexus::GetKeyType(Self::nexus_const(this)) == ic_check_type::kElement)
    }

    pub unsafe fn TypeError(
        this: *mut Self,
        index: MessageTemplate,
        object: Handle_Object,
        key: Handle_Object,
    ) -> MaybeDirectHandle_Object {
        let _scope = rt::scoped(HandleScope::new(Self::isolate(this)));
        let isolate__ = Self::isolate(this);
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_Object_Handle_Object(Isolate::factory(isolate__), index, key, object)
                    .op_deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe)
    }

    pub unsafe fn ReferenceError(this: *mut Self, name: Handle_Name) -> MaybeDirectHandle_Object {
        let _scope = rt::scoped(HandleScope::new(Self::isolate(this)));
        let isolate__ = Self::isolate(this);
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewReferenceError_Handle_Name(
                    Isolate::factory(isolate__),
                    message_template::kNotDefined,
                    name,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe)
    }

    pub unsafe fn OnFeedbackChanged(this: *mut Self, reason: *const i8) {
        (*this).vector_set_ = true;
        let vector = FeedbackNexus::vector(Self::nexus(this));
        let slot = FeedbackNexus::slot(Self::nexus(this));
        Self::OnFeedbackChanged_Isolate_ptr(Self::isolate(this), vector, slot, reason);
    }

    // static
    pub unsafe fn OnFeedbackChanged_Isolate_ptr(
        isolate: *mut Isolate,
        vector: Tagged_FeedbackVector,
        slot: FeedbackSlot,
        reason: *const i8,
    ) {
        TieringManager::NotifyICChanged(Isolate::tiering_manager(isolate), vector);
    }
}

pub unsafe fn MigrateDeprecated(isolate: *mut Isolate, object: DirectHandle_Object) -> bool {
    if !IsJSObject(object.op_deref()) {
        return false;
    }
    let receiver = Cast_JSObject_Object_DirectHandle(object, SourceLocation::CurrentIfDebug());
    if !Map::is_deprecated(
        HeapObject::map(&raw const (*receiver.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
    ) {
        return false;
    }
    JSObject::MigrateInstance(isolate, receiver);
    true
}

impl IC {
    pub unsafe fn ConfigureVectorState(this: *mut Self, new_state: InlineCacheState, key: DirectHandle_Object) -> bool {
        let check_type: IcCheckType = if IsName(key.op_deref())
            && (!Self::is_keyed(this)
                || Self::state(this) == inline_cache_state::UNINITIALIZED
                || FeedbackNexus::GetKeyType(Self::nexus(this)) == ic_check_type::kProperty)
        {
            ic_check_type::kProperty
        } else {
            ic_check_type::kElement
        };
        let changed = FeedbackNexus::ConfigureMegamorphic_IcCheckType(Self::nexus(this), check_type);
        if changed {
            Self::OnFeedbackChanged(this, c"Megamorphic".as_ptr());
        }
        changed
    }

    pub unsafe fn ConfigureVectorState_DirectHandle_Name_DirectHandle_Map_DirectHandle(
        this: *mut Self,
        name: DirectHandle_Name,
        map: DirectHandle_Map,
        handler: DirectHandle_Object,
    ) {
        Self::ConfigureVectorState_DirectHandle_Name_DirectHandle_Map_MaybeObjectD(
            this,
            name,
            map,
            &MaybeObjectDirectHandle::new_DirectHandle_Object(handler),
        );
    }

    pub unsafe fn ConfigureVectorState_DirectHandle_Name_DirectHandle_Map_MaybeObjectD(
        this: *mut Self,
        mut name: DirectHandle_Name,
        map: DirectHandle_Map,
        handler: *const MaybeObjectDirectHandle,
    ) {
        if Self::IsGlobalIC(this) {
            FeedbackNexus::ConfigureHandlerMode(Self::nexus(this), handler);
        } else {
            // Non-keyed ICs don't track the name explicitly.
            if !Self::is_keyed(this) {
                name = DirectHandle_Name::new_Name(Handle_Name::null());
            }
            FeedbackNexus::ConfigureMonomorphic(Self::nexus(this), name, map, handler);
        }
        Self::OnFeedbackChanged(
            this,
            if Self::IsLoadGlobalIC(this) { c"LoadGlobal".as_ptr() } else { c"Monomorphic".as_ptr() },
        );
    }

    pub unsafe fn ConfigureVectorState_DirectHandle_Name_span_DirectHandle_Map_vector_(
        this: *mut Self,
        name: DirectHandle_Name,
        maps: span_DirectHandle_Map,
        handlers: *mut vector_MaybeObjectHandle,
    ) {
        rt::local!(maps_and_handlers, MapsAndHandlers);
        MapsAndHandlers::ctor(maps_and_handlers, Self::isolate(this));
        let _maps_and_handlers = rt::guard(maps_and_handlers);
        MapsAndHandlers::reserve(maps_and_handlers, maps.size());
        for i in 0..maps.size() {
            MapsAndHandlers::emplace_back(
                maps_and_handlers,
                *maps.op_index(i),
                MaybeObjectDirectHandle::new_MaybeObjectHandle(*vector_MaybeObjectHandle::at(handlers, i)),
            );
        }
        Self::ConfigureVectorState_DirectHandle_Name_MapsAndHandlers_ref(this, name, maps_and_handlers);
    }

    pub unsafe fn ConfigureVectorState_DirectHandle_Name_MapsAndHandlers_ref(
        this: *mut Self,
        mut name: DirectHandle_Name,
        maps_and_handlers: *const MapsAndHandlers,
    ) {
        // Non-keyed ICs don't track the name explicitly.
        if !Self::is_keyed(this) {
            name = DirectHandle_Name::new_Name(Handle_Name::null());
        }
        FeedbackNexus::ConfigurePolymorphic(Self::nexus(this), name, maps_and_handlers);
        Self::OnFeedbackChanged(this, c"Polymorphic".as_ptr());
    }
}

impl LoadIC {
    pub unsafe fn Load(
        this: *mut Self,
        object: Handle_JSAny,
        name: Handle_Name,
        update_feedback: bool,
        mut receiver: DirectHandle_JSAny,
    ) -> MaybeDirectHandle_Object {
        let use_ic: bool = IC::state(this as *const IC) != inline_cache_state::NO_FEEDBACK
            && (*v8_flags.p()).use_ic.to_bool()
            && update_feedback;
        if receiver.is_null() {
            receiver = DirectHandle_JSAny::new_JSAny(object);
        }
        // If the object is undefined or null it's illegal to try to get any
        // of its properties; throw a TypeError in that case.
        if if IC::IsAnyHas(this as *const IC) {
            !IsJSReceiver(object.op_deref().base)
        } else {
            IsNullOrUndefined(object.op_deref().base)
        } {
            if use_ic {
                IC::update_lookup_start_object_map(this as *mut IC, DirectHandle_Object::new_JSAny(object));
                IC::SetCache(
                    this as *mut IC,
                    DirectHandle_Name::new_Name(name),
                    Handle_Object::new_Smi(LoadHandler::LoadSlow(IC::isolate(this as *const IC))),
                );
                IC::TraceIC(this as *mut IC, c"LoadIC".as_ptr(), DirectHandle_Object::new_Name(name));
            }
            if IC::IsAnyHas(this as *const IC) {
                return IC::TypeError(
                    this as *mut IC,
                    message_template::kInvalidInOperatorUse,
                    Handle_Object::new_JSAny(object),
                    Handle_Object::new_Name(name),
                );
            } else {
                ErrorUtils::ThrowLoadFromNullOrUndefined(
                    IC::isolate(this as *const IC),
                    DirectHandle_Object::new_JSAny(object),
                    MaybeDirectHandle_Object::new_Name(name),
                );
                return MaybeDirectHandle_Object::new();
            }
        }
        // If we encounter an object with a deprecated map, we want to update the
        // feedback vector with the migrated map.
        // Mark ourselves as RECOMPUTE_HANDLER so that we don't turn megamorphic due
        // to seeing the same map and handler.
        if MigrateDeprecated(IC::isolate(this as *const IC), DirectHandle_Object::new_JSAny(object)) {
            IC::UpdateState(
                this as *mut IC,
                DirectHandle_Object::new_JSAny(object),
                DirectHandle_Object::new_Name(name),
            );
        }
        JSObject::MakePrototypesFast(
            DirectHandle_Object::new_JSAny(object),
            kStartAtReceiver,
            IC::isolate(this as *const IC),
        );
        IC::update_lookup_start_object_map(this as *mut IC, DirectHandle_Object::new_JSAny(object));
        rt::local!(key, PropertyKey);
        PropertyKey::ctor_Handle(key, IC::isolate(this as *const IC), name);
        rt::local!(it, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__c02d8(
            it,
            IC::isolate(this as *const IC),
            receiver,
            *key,
            DirectHandle_JSAny::new_JSAny(object),
            LookupIterator::DEFAULT,
        );
        // Named lookup in the object.
        LookupForRead(it, IC::IsAnyHas(this as *const IC));
        if LookupIterator::IsFound(it) || !Self::ShouldThrowReferenceError(this) {
            // Update inline cache and stub cache.
            if use_ic {
                Self::UpdateCaches(this, it);
            } else if IC::state(this as *const IC) == inline_cache_state::NO_FEEDBACK {
                // Tracing IC stats
                if IC::IsLoadGlobalIC(this as *const IC) {
                    IC::TraceIC(this as *mut IC, c"LoadGlobalIC".as_ptr(), DirectHandle_Object::new_Name(name));
                } else {
                    IC::TraceIC(this as *mut IC, c"LoadIC".as_ptr(), DirectHandle_Object::new_Name(name));
                }
            }
            if IC::IsAnyHas(this as *const IC) {
                // Named lookup in the object.
                let maybe = JSReceiver::HasProperty(it);
                if maybe.IsNothing() {
                    return MaybeDirectHandle_Object::new();
                }
                return MaybeDirectHandle_Object::new_Boolean(FactoryBase_Factory::ToBoolean(
                    Isolate::factory(IC::isolate(this as *const IC)) as *mut FactoryBase_Factory,
                    Maybe_bool::FromJust_const(&raw const maybe),
                ));
            }
            // Get the property.
            let mut result = DirectHandle_Object::new();
            if !Object::GetProperty(it, IC::IsLoadGlobalIC(this as *const IC))
                .To_Object_DirectHandle_Object_ptr(&raw mut result)
            {
                return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
            }
            if LookupIterator::IsFound(it) {
                return MaybeDirectHandle_Object::new_Object_DirectHandle_Object(result);
            } else if !Self::ShouldThrowReferenceError(this) {
                return MaybeDirectHandle_Object::new_Object_DirectHandle_Object(result);
            }
        }
        IC::ReferenceError(this as *mut IC, name)
    }
}

impl LoadGlobalIC {
    pub unsafe fn Load(this: *mut Self, name: Handle_Name, update_feedback: bool) -> MaybeDirectHandle_Object {
        let global = Isolate::global_object(IC::isolate(this as *const IC));
        if IsString_Tagged_HeapObject(name.op_deref().base) {
            // Look up in script context table.
            let str_name =
                DirectHandle_String_::new_String_(Cast_String__Name_Handle(name, SourceLocation::CurrentIfDebug()));
            let script_contexts = DirectHandle_ScriptContextTable::new(
                Context::script_context_table(
                    JSGlobalObject::native_context(global.op_arrow().op_arrow()).op_arrow() as *const Context
                ),
                IC::isolate(this as *const IC),
            );
            let mut lookup_result = rt::room!(VariableLookupResult);
            if ScriptContextTable::Lookup(
                script_contexts.op_arrow().op_arrow().op_arrow(),
                str_name,
                &raw mut lookup_result,
            ) {
                let script_context = DirectHandle_Context::new_Tagged_Context_Isolate_ptr(
                    ScriptContextTable::get(
                        script_contexts.op_arrow().op_arrow().op_arrow(),
                        lookup_result.context_index,
                    ),
                    IC::isolate(this as *const IC),
                );
                if Context::IsElementTdzHole(script_context.op_arrow().op_arrow().op_arrow(), lookup_result.slot_index)
                {
                    let isolate__ = IC::isolate(this as *const IC);
                    Isolate::Throw(
                        isolate__,
                        Tagged_Object::new_TaggedImpl_1_usize(
                            Factory::NewReferenceError_Handle_Name(
                                Isolate::factory(isolate__),
                                message_template::kAccessedUninitializedVariable,
                                name,
                            )
                            .op_deref()
                            .base
                            .base,
                        ),
                        std::ptr::null_mut::<MessageLocation>(),
                        false,
                    );
                    return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
                }
                let use_ic: bool = IC::state(this as *const IC) != inline_cache_state::NO_FEEDBACK
                    && (*v8_flags.p()).use_ic.to_bool()
                    && update_feedback;
                if use_ic {
                    // 'const' Variables are mutable if REPL mode is enabled. This disables
                    // compiler inlining for all 'const' variables declared in REPL mode.
                    if !FeedbackNexus::ConfigureLexicalVarMode(
                        IC::nexus(this as *mut IC),
                        lookup_result.context_index,
                        lookup_result.slot_index,
                        IsImmutableLexicalVariableMode(lookup_result.mode) && !lookup_result.is_repl_mode,
                    ) {
                        IC::SetCache(
                            this as *mut IC,
                            DirectHandle_Name::new_Name(name),
                            Handle_Object::new_Smi(LoadHandler::LoadSlow(IC::isolate(this as *const IC))),
                        );
                    }
                    IC::TraceIC(this as *mut IC, c"LoadGlobalIC".as_ptr(), DirectHandle_Object::new_Name(name));
                } else if IC::state(this as *const IC) == inline_cache_state::NO_FEEDBACK {
                    IC::TraceIC(this as *mut IC, c"LoadGlobalIC".as_ptr(), DirectHandle_Object::new_Name(name));
                }
                return MaybeDirectHandle_Object::new_Object_DirectHandle_Object(Context::Get(
                    script_context,
                    lookup_result.slot_index,
                    IC::isolate(this as *const IC),
                ));
            }
        }
        LoadIC::Load(
            this as *mut LoadIC,
            Handle_JSAny::new_JSGlobalObject(global),
            name,
            update_feedback,
            DirectHandle_JSAny::new(),
        )
    }
}

pub unsafe fn AddOneReceiverMapIfMissing(
    receiver_maps_and_handlers: *mut MapsAndHandlers,
    new_receiver_map: Handle_Map,
) -> bool {
    if Map::is_deprecated(new_receiver_map.op_arrow().op_arrow()) {
        return false;
    }
    let range_1 = MapsAndHandlers::maps(receiver_maps_and_handlers);
    for map in rt::values(range_1.begin(), range_1.end()) {
        if !map.is_null() && map.is_identical_to_Map(new_receiver_map) {
            return false;
        }
    }
    MapsAndHandlers::emplace_back(
        receiver_maps_and_handlers,
        DirectHandle_Map::new_Map(new_receiver_map),
        MaybeObjectDirectHandle::new(),
    );
    true
}

pub unsafe fn GetAccessorContext(
    call_optimization: *const CallOptimization,
    holder_map: Tagged_Map,
    isolate: *mut Isolate,
) -> DirectHandle_NativeContext {
    let mut maybe_context = CallOptimization::GetAccessorContext(call_optimization, holder_map);
    rt::check!(maybe_context.base.base.base.base.base.has_value(), V8_Fatal, c"maybe_context.has_value()");
    direct_handle_NativeContext(*optional_Tagged_NativeContext::__Cr_value_58c3c(&raw mut maybe_context), isolate)
}

impl IC {
    pub unsafe fn UpdateHomomorphicIC(
        this: *mut Self,
        new_handler: *const MaybeObjectDirectHandle,
        name: DirectHandle_Name,
    ) -> bool {
        if !(*v8_flags.p()).homomorphic_ic.to_bool() {
            return false;
        }
        // TODO(leszeks): Support KeyedLoadIC, StoreIC and KeyedStoreIC.
        if !Self::IsLoadIC(this) {
            return false;
        }
        // TODO(leszeks): Support non-Smi handlers (particularly for prototype
        // access in subclasses).
        let mut new_smi_handler = Tagged_Smi::new();
        if !TryCast_Smi_MaybeObject_Tagged((*new_handler).op_deref(), &raw mut new_smi_handler) {
            return false;
        }
        // TODO(leszeks): Support non-field cases
        if base_BitField_Kind_0_4_7db43::decode(new_smi_handler.value() as u32) != load_handler_kind::kField {
            return false;
        }
        rt::local!(maps_and_handlers, MapsAndHandlers);
        MapsAndHandlers::ctor(maps_and_handlers, Self::isolate(this));
        let _maps_and_handlers = rt::guard(maps_and_handlers);
        if Self::state(this) == inline_cache_state::MONOMORPHIC || Self::state(this) == inline_cache_state::POLYMORPHIC
        {
            FeedbackNexus::ExtractMapsAndHandlers(
                Self::nexus(this),
                maps_and_handlers,
                &mut rt::scoped(__Cr_function_fn_c0c0a::new()).0,
            );
            let mut begin_1 = MapsAndHandlers::begin(maps_and_handlers);
            let end_1 = MapsAndHandlers::end(maps_and_handlers);
            while MapsAndHandlers_Iterator_::op_ne(&raw mut begin_1, end_1) {
                let mut parts: pair_DirectHandle_Map_aa6b = begin_1.op_deref();
                let map: *mut DirectHandle_Map = get_0_55cd(&raw mut parts);
                let old_handler: *mut MaybeObjectDirectHandle = get_1_54c7(&raw mut parts);
                if (*old_handler).op_deref().base.op_ne_1_usize(new_smi_handler.base) {
                    return false;
                }
                MapsAndHandlers_Iterator_::op_inc(&raw mut begin_1);
            }
        } else if Self::state(this) == inline_cache_state::HOMOMORPHIC {
            // TODO(leszeks): We should expect to never hit this path when the handlers
            // match, since they should be handled in the IC, but we currently do for
            // LoadIC_Megamorphic called from optimized code that saw homomorphic
            // feedback. Once we have handling of homomorphic feedback in optimized
            // code, we should harden this path, e.g. with:
            //
            // DCHECK_NE(nexus()->GetFeedbackExtra(), new_smi_handler);
            if (*v8_flags.p()).sparkplug_plus.to_bool() && Self::caller_frame_type(this) == caller_frame_type::kBaseline
            {
                return true;
            }
            return false;
        } else {
            let _cmp = CmpEQImpl_InlineCacheState_609f(Self::state(this), inline_cache_state::RECOMPUTE_HANDLER);
            rt::check!(_cmp, V8_Fatal, c"state() == RECOMPUTE_HANDLER");
        }
        let mut capacity: u32 = (*v8_flags.p()).homomorphic_ic_count.to_u32();
        let array = DirectHandle_WeakHomomorphicFixedArray::new_WeakHomomorphicFixedArray(
            WeakHomomorphicFixedArray::New_Isolate(
                Self::isolate(this),
                capacity,
                allocation_type::kOld,
                MaybeDirectHandle_Object::new(),
            ),
        );
        let get_hash = IC_UpdateHomomorphicIC_Lambda { capacity: &raw mut capacity };
        let mut begin_2 = MapsAndHandlers::begin(maps_and_handlers);
        let end_2 = MapsAndHandlers::end(maps_and_handlers);
        while MapsAndHandlers_Iterator_::op_ne(&raw mut begin_2, end_2) {
            let mut parts_2: pair_DirectHandle_Map_aa6b = begin_2.op_deref();
            let map: *mut DirectHandle_Map = get_0_55cd(&raw mut parts_2);
            let old_handler: *mut MaybeObjectDirectHandle = get_1_54c7(&raw mut parts_2);
            TaggedArrayBase_56cf::set(
                array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_56cf,
                IC_UpdateHomomorphicIC_Lambda::call(&raw const get_hash, (*map).op_deref()) as u32,
                Tagged_MaybeObject::new_Weak_Map(MakeWeak_Map((*map).op_deref())),
                TaggedArrayBase_56cf::kDefaultMode,
            );
            MapsAndHandlers_Iterator_::op_inc(&raw mut begin_2);
        }
        TaggedArrayBase_56cf::set(
            array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_56cf,
            IC_UpdateHomomorphicIC_Lambda::call(&raw const get_hash, Self::lookup_start_object_map(this).op_deref())
                as u32,
            Tagged_MaybeObject::new_Weak_Map(MakeWeak_Map(Self::lookup_start_object_map(this).op_deref())),
            TaggedArrayBase_56cf::kDefaultMode,
        );
        FeedbackNexus::ConfigureHomomorphic(Self::nexus(this), array, new_handler);
        Self::OnFeedbackChanged(this, c"Homomorphic".as_ptr());
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IC_UpdateHomomorphicIC_Lambda {
    pub capacity: *mut u32,
}

impl IC_UpdateHomomorphicIC_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, map: Tagged_Map) -> i32 {
        (map.base.base.ptr().wrapping_shr(kTaggedSizeLog2 as u32) & (*(*this).capacity).wrapping_sub(1) as usize) as i32
    }
}

impl IC {
    pub unsafe fn UpdateMegaDOMIC(
        this: *mut Self,
        handler: *const MaybeObjectDirectHandle,
        name: DirectHandle_Name,
    ) -> bool {
        if !(*v8_flags.p()).mega_dom_ic.to_bool() {
            return false;
        }
        // TODO(gsathya): Enable fuzzing once this feature is more stable.
        if (*v8_flags.p()).fuzzing.to_bool() {
            return false;
        }
        // TODO(gsathya): Support KeyedLoadIC, StoreIC and KeyedStoreIC.
        if !Self::IsLoadIC(this) {
            return false;
        }
        // Check if DOM protector cell is valid.
        if !Protectors::IsMegaDOMIntact(Self::isolate(this)) {
            return false;
        }
        // Check if current lookup object is an API object
        let map = DirectHandle_Map::new_Map(Self::lookup_start_object_map(this));
        if !IsJSApiObject_InstanceType(Map::instance_type(map.op_arrow().op_arrow().op_arrow())) {
            return false;
        }
        let mut accessor_obj = Handle_Object::new();
        // TODO(gsathya): Check if there are overloads possible for this accessor and
        // transition only if it isn't possible.
        if !Self::accessor(this).ToHandle_Object(&raw mut accessor_obj) {
            return false;
        }
        // TODO(gsathya): This is also created in IC::ComputeHandler, find a way to
        // reuse it here.
        rt::local!(call_optimization, CallOptimization);
        CallOptimization::ctor_Isolate(call_optimization, Self::isolate(this), accessor_obj);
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
        let mut holder_lookup: CallOptimization_HolderLookup = 0;
        CallOptimization::LookupHolderOfExpectedType_Isolate(
            call_optimization,
            Self::isolate(this),
            map,
            &raw mut holder_lookup,
        );
        if holder_lookup != CallOptimization::kHolderIsReceiver {
            return false;
        }
        let accessor_context = GetAccessorContext(call_optimization, map.op_deref(), Self::isolate(this));
        let mut fti = DirectHandle_FunctionTemplateInfo::new();
        if IsJSFunction(accessor_obj.op_deref()) {
            fti = direct_handle_FunctionTemplateInfo(
                SharedFunctionInfo::api_func_data(
                    JSFunction::shared(
                        Cast_JSFunction_Object_Tagged(accessor_obj.op_deref(), SourceLocation::CurrentIfDebug())
                            .op_arrow(),
                    )
                    .op_arrow(),
                ),
                Self::isolate(this),
            );
        } else {
            fti = DirectHandle_FunctionTemplateInfo::new_FunctionTemplateInfo(Cast_0d39(
                accessor_obj,
                SourceLocation::CurrentIfDebug(),
            ));
        }
        let new_handler = Factory::NewMegaDomHandler(
            Isolate::factory(Self::isolate(this)),
            MaybeObjectDirectHandle::Weak(DirectHandle_Object::new_FunctionTemplateInfo(fti)),
            MaybeObjectDirectHandle::Weak(DirectHandle_Object::new_NativeContext(accessor_context)),
        );
        FeedbackNexus::ConfigureMegaDOM(
            Self::nexus(this),
            &MaybeObjectDirectHandle::new_DirectHandle_Object(DirectHandle_Object::new_MegaDomHandler(new_handler)),
        );
        true
    }

    pub unsafe fn UpdateOneMapManyNamesIC(this: *mut Self, new_name: DirectHandle_Name) -> bool {
        if Self::state(this) != inline_cache_state::MONOMORPHIC {
            return false;
        }
        if !Self::IsKeyedLoadIC(this) && !Self::IsKeyedStoreIC(this) {
            return false;
        }
        // For JS objects, using the generic stub is faster. Wasm objects benefit
        // from collecting a map that the optimizing compiler can use.
        let old_map = FeedbackNexus::GetFirstMap(Self::nexus(this));
        if old_map.base.is_null() || !IsAnyWasmObjectMap(old_map) {
            return false;
        }
        if old_map.base.base.op_ne_1_usize(Self::lookup_start_object_map(this).op_deref().base.base) {
            return false;
        }
        let old_name = FeedbackNexus::GetName(Self::nexus(this));
        if old_name.base.is_null() {
            return false;
        }
        if old_name.base.base.op_eq_1_usize(new_name.op_deref().base.base) {
            return false;
        }
        let generic = DirectHandle_Smi::new_Smi(if Self::IsKeyedLoadIC(this) {
            LoadHandler::LoadGeneric_Isolate_ptr(Self::isolate(this))
        } else {
            StoreHandler::StoreGeneric_Isolate_ptr(Self::isolate(this))
        });
        Self::ConfigureVectorState_DirectHandle_Name_DirectHandle_Map_DirectHandle(
            this,
            DirectHandle_Name::new(),
            DirectHandle_Map::new_Map(Self::lookup_start_object_map(this)),
            DirectHandle_Object::new_Smi_DirectHandle_Smi(generic),
        );
        true
    }

    pub unsafe fn UpdatePolymorphicIC(
        this: *mut Self,
        name: DirectHandle_Name,
        handler: *const MaybeObjectDirectHandle,
    ) -> bool {
        if Self::is_keyed(this) && Self::state(this) != inline_cache_state::RECOMPUTE_HANDLER {
            if FeedbackNexus::GetName(Self::nexus(this)).base.base.op_ne_1_usize(name.op_deref().base.base) {
                return false;
            }
        }
        let map = DirectHandle_Map::new_Map(Self::lookup_start_object_map(this));
        rt::local!(maps_and_handlers, MapsAndHandlers);
        MapsAndHandlers::ctor(maps_and_handlers, Self::isolate(this));
        let _maps_and_handlers = rt::guard(maps_and_handlers);
        MapsAndHandlers::reserve(maps_and_handlers, (*v8_flags.p()).max_valid_polymorphic_map_count.to_i32() as usize);
        let mut deprecated_maps: i32 = 0;
        let mut handler_to_overwrite: i32 = -1;
        let mut override_handler = *handler;
        let mut i: i32 = 0;
        {
            rt::local!(it, FeedbackIterator);
            FeedbackIterator::ctor(it, Self::nexus(this));
            while !FeedbackIterator::done(it) {
                'next: {
                    if FeedbackIterator::handler(it).base.IsCleared() {
                        break 'next;
                    }
                    let existing_handler =
                        MaybeObjectDirectHandle::new_MaybeObject(FeedbackIterator::handler(it), Self::isolate(this));
                    let existing_map =
                        DirectHandle_Map::new_Tagged_Map_Isolate_ptr(FeedbackIterator::map(it), Self::isolate(this));
                    MapsAndHandlers::emplace_back(maps_and_handlers, existing_map, existing_handler);
                    if Map::is_deprecated(existing_map.op_arrow().op_arrow().op_arrow()) {
                        // Filter out deprecated maps to ensure their instances get migrated.
                        deprecated_maps = deprecated_maps.wrapping_add(1);
                    } else if map.is_identical_to_Map_DirectHandle_Map(existing_map) {
                        if LoadHandler::IsFastProxyHandler((*handler).op_deref())
                            && !DataHandler::AreEquivalent(handler, &raw const existing_handler)
                        {
                            // Special case for FastProxy: if we are seeing the same map again,
                            // this means the inner loadIC or the inner callIC missed. We
                            // downgrade to a normal slow proxy handler and not directly to
                            // MEGAMORPHIC.
                            override_handler = MaybeObjectDirectHandle::new_DirectHandle_Object(
                                DirectHandle_Object::new_Smi(LoadHandler::LoadProxy(Self::isolate(this))),
                            );
                        }
                        // If both map and handler stayed the same (and the name is also the
                        // same as checked above, for keyed accesses), we're not progressing
                        // in the lattice and need to go MEGAMORPHIC instead. There's one
                        // exception to this rule, which is when we're in RECOMPUTE_HANDLER
                        // state, there we allow to migrate to a new handler.
                        if DataHandler::AreEquivalent(&raw const override_handler, &raw const existing_handler)
                            && Self::state(this) != inline_cache_state::RECOMPUTE_HANDLER
                        {
                            if (*v8_flags.p()).sparkplug_plus.to_bool()
                                && Self::caller_frame_type(this) == caller_frame_type::kBaseline
                            {
                                return true;
                            }
                            return false;
                        }
                        if Map::is_dictionary_map(map.op_arrow().op_arrow().op_arrow()) && !IsJSProxyMap(map.op_deref())
                        {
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
                        && Self::IsTransitionOfMonomorphicTarget(this, existing_map.op_deref(), map.op_deref())
                    {
                        handler_to_overwrite = i;
                    }
                    i = i.wrapping_add(1);
                }
                FeedbackIterator::Advance(it);
            }
        }
        let number_of_maps = MapsAndHandlers::size(maps_and_handlers) as i32;
        let mut number_of_valid_maps: i32 =
            number_of_maps.wrapping_sub(deprecated_maps).wrapping_sub((handler_to_overwrite != -1) as i32);
        if number_of_valid_maps >= (*v8_flags.p()).max_valid_polymorphic_map_count.to_i32() {
            return false;
        }
        if deprecated_maps >= (*v8_flags.p()).max_valid_polymorphic_map_count.to_i32() {
            return false;
        }
        if number_of_maps == 0
            && Self::state(this) != inline_cache_state::MONOMORPHIC
            && Self::state(this) != inline_cache_state::POLYMORPHIC
        {
            return false;
        }
        number_of_valid_maps = number_of_valid_maps.wrapping_add(1);
        if number_of_valid_maps == 1 {
            Self::ConfigureVectorState_DirectHandle_Name_DirectHandle_Map_MaybeObjectD(
                this,
                name,
                DirectHandle_Map::new_Map(Self::lookup_start_object_map(this)),
                &raw const override_handler,
            );
        } else {
            if Self::is_keyed(this)
                && FeedbackNexus::GetName(Self::nexus(this)).base.base.op_ne_1_usize(name.op_deref().base.base)
            {
                return false;
            }
            if handler_to_overwrite >= 0 {
                MapsAndHandlers::set_handler(maps_and_handlers, handler_to_overwrite as usize, override_handler);
                if !map.is_identical_to_Map_DirectHandle_Map(
                    *MapsAndHandlers::maps(maps_and_handlers).op_index(handler_to_overwrite as usize),
                ) {
                    MapsAndHandlers::set_map(maps_and_handlers, handler_to_overwrite as usize, map);
                }
            } else {
                MapsAndHandlers::emplace_back(maps_and_handlers, map, override_handler);
            }
            Self::ConfigureVectorState_DirectHandle_Name_MapsAndHandlers_ref(this, name, maps_and_handlers);
        }
        true
    }
}

pub unsafe fn CalculatePatchingTarget(current_builtin: Builtin, handler: Builtin) -> Builtin {
    let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
    optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
        &raw mut no_sandbox_access,
        c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
    );
    rt::check!(
        current_builtin >= builtin::FirstLoadICHandler && op_lt(current_builtin, builtin::LastLoadICHandler),
        V8_Fatal,
        c"current_builtin >= Builtin::kFirstLoadICHandler && current_builtin < Builtin::kLastLoadICHandler"
    );
    let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
    optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
        &raw mut no_sandbox_access,
        c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
    );
    rt::check!(
        handler > builtin::FirstLoadICHandler && handler <= builtin::LastLoadICHandler,
        V8_Fatal,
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
    pub unsafe fn GetCurrentBaselineBuiltin(this: *const Self, out_pc: *mut usize) -> Builtin {
        if Self::caller_frame_type(this) != caller_frame_type::kBaseline {
            return builtin::NoBuiltinId;
        }
        if !Isolate::is_short_builtin_calls_enabled(Self::isolate(this)) {
            return builtin::NoBuiltinId;
        }
        let entry = Isolate::c_entry_fp(Isolate::thread_local_top((*this).isolate_));
        let pc_address = entry.wrapping_add(CommonFrameConstants::kCallerPCOffset as usize) as *mut usize;
        let pc: usize = StackFrame::ReadPC(pc_address).wrapping_sub(Assembler::kCallTargetAddressOffset as usize);
        if !out_pc.is_null() {
            *out_pc = pc;
        }
        let current = Assembler::target_address_at(pc, kNullAddress);
        let current_builtin = OffHeapInstructionStream::TryLookupCode((*this).isolate_, current);
        current_builtin
    }

    pub unsafe fn MaybePatchCode(this: *mut Self, handler: Builtin) {
        rt::check!((*v8_flags.p()).sparkplug_plus.to_bool(), V8_Fatal, c"v8_flags.sparkplug_plus");
        if handler == builtin::Illegal {
            return;
        }
        let mut pc: usize = 0;
        let current_builtin = Self::GetCurrentBaselineBuiltin(this, &raw mut pc);
        if current_builtin == builtin::NoBuiltinId {
            return;
        }
        if current_builtin == builtin::LoadICGenericBaseline {
            return;
        }
        let target_builtin = CalculatePatchingTarget(current_builtin, handler);
        if target_builtin == builtin::NoBuiltinId {
            return;
        }
        let target = Builtins::EntryOf(target_builtin, (*this).isolate_);
        let mut jit_allocation = rt::room!(WritableJitAllocation);
        WritableJitAllocation::ForPatchableBaselineJIT(
            &raw mut jit_allocation,
            pc,
            Assembler::kCallTargetAddressOffset as usize,
        );
        let _jit_allocation = rt::guard(&raw mut jit_allocation);
        Assembler::set_target_address_at(pc, kNullAddress, target, &raw mut jit_allocation, FLUSH_ICACHE_IF_NEEDED);
    }

    pub unsafe fn UpdateMonomorphicIC(
        this: *mut Self,
        handler: *const MaybeObjectDirectHandle,
        name: DirectHandle_Name,
    ) {
        Self::ConfigureVectorState_DirectHandle_Name_DirectHandle_Map_MaybeObjectD(
            this,
            name,
            DirectHandle_Map::new_Map(Self::lookup_start_object_map(this)),
            handler,
        );
    }

    pub unsafe fn CopyICToMegamorphicCache(this: *mut Self, name: DirectHandle_Name) {
        rt::local!(maps_and_handlers, MapsAndHandlers);
        MapsAndHandlers::ctor(maps_and_handlers, Self::isolate(this));
        let _maps_and_handlers = rt::guard(maps_and_handlers);
        FeedbackNexus::ExtractMapsAndHandlers(
            Self::nexus(this),
            maps_and_handlers,
            &mut rt::scoped(__Cr_function_fn_c0c0a::new()).0,
        );
        let mut begin_1 = MapsAndHandlers::begin(maps_and_handlers);
        let end_1 = MapsAndHandlers::end(maps_and_handlers);
        while MapsAndHandlers_Iterator_::op_ne(&raw mut begin_1, end_1) {
            let mut parts: pair_DirectHandle_Map_aa6b = begin_1.op_deref();
            let map: *mut DirectHandle_Map = get_0_55cd(&raw mut parts);
            let handler: *mut MaybeObjectDirectHandle = get_1_54c7(&raw mut parts);
            Self::UpdateMegamorphicCache(this, *map, name, handler);
            MapsAndHandlers_Iterator_::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn IsTransitionOfMonomorphicTarget(
        this: *mut Self,
        source_map: Tagged_Map,
        target_map: Tagged_Map,
    ) -> bool {
        if source_map.base.is_null() {
            return true;
        }
        if target_map.base.is_null() {
            return false;
        }
        if Map::is_abandoned_prototype_map(source_map.op_arrow()) {
            return false;
        }
        let target_elements_kind = Map::elements_kind(target_map.op_arrow());
        let more_general_transition =
            IsMoreGeneralElementsKindTransition(Map::elements_kind(source_map.op_arrow()), target_elements_kind);
        let mut transitioned_map = Tagged_Map::new();
        if more_general_transition {
            let mut single_map: [DirectHandle_Map; 1] = [direct_handle_Map(target_map, (*this).isolate_)];
            transitioned_map = Map::FindElementsKindTransitionedMap(
                source_map.op_arrow(),
                Self::isolate(this),
                span_DirectHandle_Map::new_1(&raw mut single_map),
                concurrency_mode::kSynchronous,
            );
        }
        transitioned_map.base.base.op_eq_1_usize(target_map.base.base)
    }

    pub unsafe fn GetHandlerPolymorphic(this: *mut Self) -> Builtin {
        if Self::IsLoadIC(this) {
            return builtin::LoadICGenericBaseline;
        }
        builtin::Illegal
    }

    pub unsafe fn GetHandlerHomomorphic(this: *mut Self) -> Builtin {
        if Self::IsLoadIC(this) {
            return builtin::LoadICGenericBaseline;
        }
        builtin::Illegal
    }

    pub unsafe fn GetHandlerMegamorphic(this: *mut Self) -> Builtin {
        if Self::IsLoadIC(this) {
            return builtin::LoadICGenericBaseline;
        }
        builtin::Illegal
    }

    pub unsafe fn TryHealMonomorphicIC(this: *mut Self, handler: *const MaybeObjectHandle) -> bool {
        if !(*v8_flags.p()).sparkplug_plus.to_bool() {
            return false;
        }
        if Self::caller_frame_type(this) != caller_frame_type::kBaseline {
            return false;
        }
        let feedback_map = FeedbackNexus::GetFirstMap(Self::nexus(this));
        if feedback_map.base.is_null() {
            return false;
        }
        if feedback_map.base.base.op_ne_1_usize(Self::lookup_start_object_map(this).op_deref().base.base) {
            return false;
        }
        let feedback_handler = FeedbackNexus::FindHandlerForMap(
            Self::nexus(this),
            DirectHandle_Map::new_Map(Self::lookup_start_object_map(this)),
        );
        if feedback_handler.is_null() {
            return false;
        }
        if !DataHandler::AreEquivalent(
            &raw const feedback_handler,
            &MaybeObjectDirectHandle::new_MaybeObjectHandle(*handler),
        ) {
            return false;
        }
        let current_builtin = Self::GetCurrentBaselineBuiltin(this, std::ptr::null_mut::<usize>());
        if current_builtin != builtin::LoadICUninitializedBaseline {
            return false;
        }
        // The map/handler is already in the feedback, but we missed in baseline.
        // This means the baseline code was out of sync (still uninitialized).
        // We patch it to the monomorphic handler.
        Self::MaybePatchCode(
            this,
            FeedbackNexus::ic_handler_Tagged_MaybeObject(feedback_handler.op_deref(), Self::kind(this)),
        );
        true
    }

    pub unsafe fn SetCache(this: *mut Self, name: DirectHandle_Name, handler: Handle_Object) {
        Self::SetCache_MaybeObjectHandle_ref(this, name, &MaybeObjectHandle::new_Handle_Object(handler));
    }

    pub unsafe fn SetCache_MaybeObjectHandle_ref(
        this: *mut Self,
        name: DirectHandle_Name,
        handler: *const MaybeObjectHandle,
    ) {
        let on_1 = Self::state(this);
        match on_1 {
            inline_cache_state::NO_FEEDBACK => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            inline_cache_state::UNINITIALIZED => {
                Self::UpdateMonomorphicIC(this, &MaybeObjectDirectHandle::new_MaybeObjectHandle(*handler), name);
                if (*v8_flags.p()).sparkplug_plus.to_bool() {
                    let ic_handler =
                        FeedbackNexus::ic_handler_Tagged_MaybeObject((*handler).op_deref(), Self::kind(this));
                    Self::MaybePatchCode(this, ic_handler);
                }
            }
            inline_cache_state::RECOMPUTE_HANDLER
            | inline_cache_state::MONOMORPHIC
            | inline_cache_state::POLYMORPHIC
            | inline_cache_state::HOMOMORPHIC
            | inline_cache_state::MEGADOM
            | inline_cache_state::MEGAMORPHIC => 'switch: {
                'case: {
                    'case2: {
                        'case3: {
                            'case4: {
                                match on_1 {
                                    inline_cache_state::RECOMPUTE_HANDLER | inline_cache_state::MONOMORPHIC => {}
                                    inline_cache_state::POLYMORPHIC => break 'case4,
                                    inline_cache_state::HOMOMORPHIC => break 'case3,
                                    inline_cache_state::MEGADOM => break 'case2,
                                    _ => break 'case,
                                }
                                if Self::IsGlobalIC(this) {
                                    Self::UpdateMonomorphicIC(
                                        this,
                                        &MaybeObjectDirectHandle::new_MaybeObjectHandle(*handler),
                                        name,
                                    );
                                    break 'switch;
                                }
                                if Self::TryHealMonomorphicIC(this, handler) {
                                    break 'switch;
                                }
                                if Self::UpdateOneMapManyNamesIC(this, name) {
                                    break 'switch;
                                }
                            }
                            if Self::UpdatePolymorphicIC(
                                this,
                                name,
                                &MaybeObjectDirectHandle::new_MaybeObjectHandle(*handler),
                            ) {
                                if (*v8_flags.p()).sparkplug_plus.to_bool() {
                                    Self::MaybePatchCode(this, Self::GetHandlerPolymorphic(this));
                                }
                                break 'switch;
                            }
                            if Self::UpdateMegaDOMIC(
                                this,
                                &MaybeObjectDirectHandle::new_MaybeObjectHandle(*handler),
                                name,
                            ) {
                                break 'switch;
                            }
                        }
                        if Self::UpdateHomomorphicIC(
                            this,
                            &MaybeObjectDirectHandle::new_MaybeObjectHandle(*handler),
                            name,
                        ) {
                            if (*v8_flags.p()).sparkplug_plus.to_bool() {
                                Self::MaybePatchCode(this, Self::GetHandlerHomomorphic(this));
                            }
                            break 'switch;
                        }
                        if !Self::is_keyed(this) || Self::state(this) == inline_cache_state::RECOMPUTE_HANDLER {
                            Self::CopyICToMegamorphicCache(this, name);
                        }
                    }
                    Self::ConfigureVectorState(
                        this,
                        inline_cache_state::MEGAMORPHIC,
                        DirectHandle_Object::new_Name_DirectHandle_Name(name),
                    );
                }
                Self::UpdateMegamorphicCache(
                    this,
                    DirectHandle_Map::new_Map(Self::lookup_start_object_map(this)),
                    name,
                    &MaybeObjectDirectHandle::new_MaybeObjectHandle(*handler),
                );
                if (*v8_flags.p()).sparkplug_plus.to_bool() {
                    Self::MaybePatchCode(this, Self::GetHandlerMegamorphic(this));
                }
                // Indicate that we've handled this case.
                (*this).vector_set_ = true;
            }
            inline_cache_state::GENERIC => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
    }
}

impl LoadIC {
    pub unsafe fn UpdateCaches(this: *mut Self, lookup: *mut LookupIterator) {
        let mut handler = MaybeObjectHandle::new();
        if LookupIterator::state(lookup) == LookupIterator::ACCESS_CHECK {
            handler = MaybeObjectHandle::new_Handle_Object(Handle_Object::new_Smi(LoadHandler::LoadSlow(IC::isolate(
                this as *const IC,
            ))));
        } else if !LookupIterator::IsFound(lookup) {
            if LookupIterator::IsAnyPrivateName(lookup) {
                handler = MaybeObjectHandle::new_Handle_Object(Handle_Object::new_Smi(LoadHandler::LoadSlow(
                    IC::isolate(this as *const IC),
                )));
            } else {
                handler = MaybeObjectHandle::new_Handle_Object(LoadHandler::LoadNonExistent_DirectHandle_Map(
                    IC::isolate(this as *const IC),
                    DirectHandle_Map::new_Map(IC::lookup_start_object_map(this as *mut IC)),
                ));
            }
        } else if IC::IsLoadGlobalIC(this as *const IC) && LookupIterator::state(lookup) == LookupIterator::JSPROXY {
            // If there is proxy just install the slow stub since we need to call the
            // HasProperty trap for global loads. The ProxyGetProperty builtin doesn't
            // handle this case.
            handler = MaybeObjectHandle::new_Handle_Object(Handle_Object::new_Smi(LoadHandler::LoadSlow(IC::isolate(
                this as *const IC,
            ))));
        } else if LookupIterator::state(lookup) == LookupIterator::MODULE_NAMESPACE {
            return;
        } else {
            if IC::IsLoadGlobalIC(this as *const IC) {
                if LookupIterator::TryLookupCachedProperty(lookup) {}
                if LookupIterator::state(lookup) == LookupIterator::DATA
                    && LookupIterator::GetReceiver(lookup)
                        .is_identical_to_Object(LookupIterator::GetHolder_Object(lookup))
                {
                    // Now update the cell in the feedback vector.
                    FeedbackNexus::ConfigurePropertyCellMode(
                        IC::nexus(this as *mut IC),
                        LookupIterator::GetPropertyCell(lookup),
                    );
                    IC::TraceIC(
                        this as *mut IC,
                        c"LoadGlobalIC".as_ptr(),
                        DirectHandle_Object::new_Name_DirectHandle_Name(LookupIterator::name(lookup)),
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
                if JSGlobalObject::IsDetached(
                    Cast_JSGlobalObject_JSAny_Tagged(
                        LookupIterator::GetReceiver(lookup).op_deref(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                ) {
                    IC::SetCache(
                        this as *mut IC,
                        LookupIterator::GetName(lookup),
                        Handle_Object::new_Smi(LoadHandler::LoadSlow(IC::isolate(this as *const IC))),
                    );
                    IC::TraceIC(
                        this as *mut IC,
                        c"LoadGlobalIC".as_ptr(),
                        DirectHandle_Object::new_Name_DirectHandle_Name(LookupIterator::GetName(lookup)),
                    );
                    return;
                }
            }
            handler = Self::ComputeHandler(this, lookup);
            rt::check!(LookupIterator::state(lookup) == LookupIterator::STRING_LOOKUP_START_OBJECT || LookupIterator::GetHolder_Object(lookup).op_deref().base.op_eq_1_usize(LookupIterator::lookup_start_object(lookup).op_deref().base.base) || LoadHandler::CanHandleHolderNotLookupStart(handler.object().op_deref()), V8_Fatal, c"lookup->state() == LookupIterator::STRING_LOOKUP_START_OBJECT || *lookup->GetHolder<Object>() == *(lookup->lookup_start_object()) || LoadHandler::CanHandleHolderNotLookupStart(*handler.object())");
        }
        // Can't use {lookup->name()} because the LookupIterator might be in
        // "elements" mode for keys that are strings representing integers above
        // JSArray::kMaxIndex.
        IC::SetCache_MaybeObjectHandle_ref(this as *mut IC, LookupIterator::GetName(lookup), &raw const handler);
        IC::TraceIC(
            this as *mut IC,
            c"LoadIC".as_ptr(),
            DirectHandle_Object::new_Name_DirectHandle_Name(LookupIterator::GetName(lookup)),
        );
    }
}

impl IC {
    pub unsafe fn stub_cache(this: *mut Self) -> *mut StubCache {
        // Each IC kind needs its own stub cache: a has-handler and a load-handler
        // for the same (map, name) pair are not interchangeable.
        if Self::IsAnyHas(this) {
            Isolate::has_stub_cache(Self::isolate(this))
        } else if Self::IsAnyLoad(this) {
            Isolate::load_stub_cache(Self::isolate(this))
        } else if Self::IsAnyDefineOwn(this) {
            Isolate::define_own_stub_cache(Self::isolate(this))
        } else {
            Isolate::store_stub_cache(Self::isolate(this))
        }
    }

    pub unsafe fn UpdateMegamorphicCache(
        this: *mut Self,
        map: DirectHandle_Map,
        name: DirectHandle_Name,
        handler: *const MaybeObjectDirectHandle,
    ) {
        if !Self::IsAnyHas(this) && LoadHandler::IsFastProxyHandler((*handler).op_deref()) {
            // Special case for FastProxy: if we are seeing the same map again,
            // this means the inner loadIC or the inner callIC missed. We downgrade
            // to a normal slow proxy handler and not directly to MEGAMORPHIC.
            StubCache::Set(
                Self::stub_cache(this),
                name.op_deref(),
                map.op_deref(),
                MaybeObjectDirectHandle::new_DirectHandle_Object(DirectHandle_Object::new_Smi(LoadHandler::LoadProxy(
                    Self::isolate(this),
                )))
                .op_deref(),
            );
        } else {
            StubCache::Set(Self::stub_cache(this), name.op_deref(), map.op_deref(), (*handler).op_deref());
        }
    }
}

impl LoadIC {
    pub unsafe fn ComputeHandler(this: *mut Self, lookup: *mut LookupIterator) -> MaybeObjectHandle {
        let receiver = DirectHandle_Object::new_JSAny_DirectHandle_JSAny(LookupIterator::GetReceiver(lookup));
        let roots = ReadOnlyRoots::new_Isolate_ptr(IC::isolate(this as *const IC));
        let lookup_start_object =
            DirectHandle_Object::new_JSAny_DirectHandle_JSAny(LookupIterator::lookup_start_object(lookup));
        // `in` cannot be called on strings, and will always return true for string
        // wrapper length and function prototypes. The latter two cases are given
        // LoadHandler::LoadNativeDataProperty below.
        if !IC::IsAnyHas(this as *const IC) && !LookupIterator::IsElement(lookup) {
            if IsString(lookup_start_object.op_deref())
                && LookupIterator::name(lookup).op_deref().base.base.op_eq_1_usize(roots.length_string().base.base.base)
            {
                return MaybeObjectHandle::new_Handle_Object(Handle_Object::new_Code(Builtins::code_handle(
                    Isolate::builtins(IC::isolate(this as *const IC)),
                    builtin::LoadIC_StringLength,
                )));
            }
            if IsStringWrapper(lookup_start_object.op_deref())
                && LookupIterator::name(lookup).op_deref().base.base.op_eq_1_usize(roots.length_string().base.base.base)
            {
                return MaybeObjectHandle::new_Handle_Object(Handle_Object::new_Code(Builtins::code_handle(
                    Isolate::builtins(IC::isolate(this as *const IC)),
                    builtin::LoadIC_StringWrapperLength,
                )));
            }
            // Use specialized code for getting prototype of functions.
            if IsJSFunction(lookup_start_object.op_deref())
                && LookupIterator::name(lookup)
                    .op_deref()
                    .base
                    .base
                    .op_eq_1_usize(roots.prototype_string().base.base.base)
                && !JSFunction::PrototypeRequiresRuntimeLookup(
                    Cast_JSFunction_Object_Tagged(lookup_start_object.op_deref(), SourceLocation::CurrentIfDebug())
                        .op_arrow(),
                )
            {
                return MaybeObjectHandle::new_Handle_Object(Handle_Object::new_Code(Builtins::code_handle(
                    Isolate::builtins(IC::isolate(this as *const IC)),
                    builtin::LoadIC_FunctionPrototype,
                )));
            }
        }
        let map = DirectHandle_Map::new_Map(IC::lookup_start_object_map(this as *mut IC));
        let holder_is_lookup_start_object: bool =
            lookup_start_object.is_identical_to_JSReceiver(LookupIterator::GetHolder_JSReceiver(lookup));
        match LookupIterator::state(lookup) {
            LookupIterator::INTERCEPTOR => {
                let holder = LookupIterator::GetHolder_JSObject(lookup);
                let interceptor_info = DirectHandle_InterceptorInfo::new_Tagged_InterceptorInfo(
                    JSObject::GetNamedInterceptor(holder.op_arrow().op_arrow().op_arrow()),
                    IC::isolate(this as *const IC),
                );
                if holder_is_lookup_start_object {
                    if InterceptorInfo::non_masking(interceptor_info.op_arrow().op_arrow().op_arrow()) {}
                    let handler = LoadHandler::LoadInterceptorHolderIsLookupStartupObject(
                        IC::isolate(this as *const IC),
                        map,
                        interceptor_info,
                    );
                    return MaybeObjectHandle::new_Handle_Object(Handle_Object::new_LoadHandler(handler));
                }
                let holder_for_api = DirectHandle_JSObject::new_Tagged_JSObject(
                    LookupIterator::GetHolderForApi(lookup),
                    IC::isolate(this as *const IC),
                );
                let mut smi_handler = LoadHandler::LoadInterceptor(InterceptorInfo::non_masking(
                    interceptor_info.op_arrow().op_arrow().op_arrow(),
                ));
                let handler = LoadHandler::LoadFromPrototype(
                    IC::isolate(this as *const IC),
                    map,
                    DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(holder_for_api),
                    smi_handler,
                    MaybeObjectDirectHandle::new(),
                    MaybeObjectDirectHandle::new_DirectHandle_Object(DirectHandle_Object::new_InterceptorInfo(
                        interceptor_info,
                    )),
                );
                return MaybeObjectHandle::new_Handle_Object(Handle_Object::new_LoadHandler(handler));
            }
            LookupIterator::ACCESSOR => {
                let holder = indirect_handle_JSObject_Isolate_ptr(
                    LookupIterator::GetHolder_JSObject(lookup),
                    IC::isolate(this as *const IC),
                );
                // Use simple field loads for some well-known callback properties.
                // The method will only return true for absolute truths based on the
                // lookup start object maps.
                let mut field_index = FieldIndex::new();
                let mut fake_descriptor_index = InternalIndex::NotFound();
                if Accessors::IsJSObjectFieldAccessor(
                    IC::isolate(this as *const IC),
                    map,
                    LookupIterator::name(lookup),
                    &raw mut field_index,
                    &raw mut fake_descriptor_index,
                ) {
                    // TODO(leszeks): Add magic value to handle accessor fields.
                    return MaybeObjectHandle::new_Handle_Object(Handle_Object::new_Smi(LoadHandler::LoadField(
                        IC::isolate(this as *const IC),
                        field_index,
                        fake_descriptor_index,
                    )));
                }
                if IsJSModuleNamespace_Tagged_HeapObject(holder.op_deref().base) {
                    let exports = DirectHandle_ObjectHashTable::new_Tagged_ObjectHashTable(
                        Module::exports(
                            JSModuleNamespace::module(
                                Cast_2cdb(holder, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow(),
                            )
                            .op_arrow(),
                        ),
                        IC::isolate(this as *const IC),
                    );
                    let entry = HashTable_ObjectHashTable_132a::FindEntry(
                        &raw mut (*exports.op_arrow().op_arrow().op_arrow()).base.base,
                        roots,
                        DirectHandle_Object::new_Name_DirectHandle_Name(LookupIterator::name(lookup)),
                        Smi::ToInt(Object::GetHash(Tagged_Object::new_TaggedImpl_1_usize(
                            LookupIterator::name(lookup).op_deref().base.base,
                        ))),
                    );
                    rt::check!(entry.is_found(), V8_Fatal, c"entry.is_found()");
                    let value_index = ObjectHashTableBase_ObjectHashTable_cadf::EntryToValueIndex(entry);
                    let mut smi_handler = LoadHandler::LoadModuleExport(IC::isolate(this as *const IC), value_index);
                    if holder_is_lookup_start_object {
                        return MaybeObjectHandle::new_Handle_Object(Handle_Object::new_Smi(smi_handler));
                    }
                    return MaybeObjectHandle::new_Handle_Object(Handle_Object::new_LoadHandler(
                        LoadHandler::LoadFromPrototype(
                            IC::isolate(this as *const IC),
                            map,
                            DirectHandle_JSReceiver::new_JSObject(holder),
                            smi_handler.op_deref(),
                            MaybeObjectDirectHandle::new(),
                            MaybeObjectDirectHandle::new(),
                        ),
                    ));
                }
                let accessors = LookupIterator::GetAccessors(lookup);
                if IsAccessorPair(accessors.op_deref()) {
                    let accessor_pair =
                        Cast_AccessorPair_Object_DirectHandle(accessors, SourceLocation::CurrentIfDebug());
                    if LookupIterator::TryLookupCachedProperty_DirectHandle_AccessorPair(lookup, accessor_pair) {
                        return Self::ComputeHandler(this, lookup);
                    }
                    let getter = Handle_Object::new_Tagged_Object_Isolate_ptr(
                        AccessorPair::getter(accessor_pair.op_arrow().op_arrow().op_arrow()),
                        IC::isolate(this as *const IC),
                    );
                    if !IsCallableJSFunction(getter.op_deref()) && !IsFunctionTemplateInfo(getter.op_deref()) {
                        return MaybeObjectHandle::new_Handle_Object(Handle_Object::new_Smi(LoadHandler::LoadSlow(
                            IC::isolate(this as *const IC),
                        )));
                    }
                    IC::set_accessor(this as *mut IC, getter);
                    if (IsFunctionTemplateInfo(getter.op_deref())
                        && FunctionTemplateInfo::BreakAtEntry(
                            Cast_0593(getter.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                            IC::isolate(this as *const IC),
                        ))
                        || (IsJSFunction(getter.op_deref())
                            && SharedFunctionInfo::BreakAtEntry(
                                JSFunction::shared(
                                    Cast_JSFunction_Object_Tagged(getter.op_deref(), SourceLocation::CurrentIfDebug())
                                        .op_arrow(),
                                )
                                .op_arrow(),
                                IC::isolate(this as *const IC),
                            ))
                    {
                        return MaybeObjectHandle::new_Handle_Object(Handle_Object::new_Smi(LoadHandler::LoadSlow(
                            IC::isolate(this as *const IC),
                        )));
                    }
                    let mut smi_handler = Handle_Smi::new();
                    rt::local!(call_optimization, CallOptimization);
                    CallOptimization::ctor_Isolate(call_optimization, IC::isolate(this as *const IC), getter);
                    if CallOptimization::is_simple_api_call(call_optimization) {
                        let mut holder_lookup: CallOptimization_HolderLookup = 0;
                        let api_holder =
                            DirectHandle_JSObject::new_JSObject(CallOptimization::LookupHolderOfExpectedType_Isolate(
                                call_optimization,
                                IC::isolate(this as *const IC),
                                map,
                                &raw mut holder_lookup,
                            ));
                        if !CallOptimization::IsCompatibleReceiverMap(
                            call_optimization,
                            api_holder,
                            holder,
                            holder_lookup,
                        ) || !JSReceiver::HasFastProperties(holder.op_arrow().op_arrow() as *const JSReceiver)
                        {
                            return MaybeObjectHandle::new_Handle_Object(Handle_Object::new_Smi(
                                LoadHandler::LoadSlow(IC::isolate(this as *const IC)),
                            ));
                        }
                        smi_handler = LoadHandler::LoadApiGetter(IC::isolate(this as *const IC));
                        let accessor_context = GetAccessorContext(
                            call_optimization,
                            HeapObject::map(&raw const (*holder.op_arrow().op_arrow()).base.base),
                            IC::isolate(this as *const IC),
                        );
                        return MaybeObjectHandle::new_Handle_Object(Handle_Object::new_LoadHandler(
                            LoadHandler::LoadFromPrototype(
                                IC::isolate(this as *const IC),
                                map,
                                DirectHandle_JSReceiver::new_JSObject(holder),
                                smi_handler.op_deref(),
                                MaybeObjectDirectHandle::Weak(DirectHandle_Object::new_FunctionTemplateInfo(
                                    CallOptimization::api_call_info(call_optimization),
                                )),
                                MaybeObjectDirectHandle::Weak(DirectHandle_Object::new_NativeContext(accessor_context)),
                            ),
                        ));
                    }
                    if JSReceiver::HasFastProperties(holder.op_arrow().op_arrow() as *const JSReceiver) {
                        if holder_is_lookup_start_object {
                            return MaybeObjectHandle::Weak(Handle_Object::new_AccessorPair(
                                indirect_handle_AccessorPair(accessor_pair, IC::isolate(this as *const IC)),
                            ));
                        }
                        return MaybeObjectHandle::new_Handle_Object(Handle_Object::new_LoadHandler(
                            LoadHandler::LoadFromPrototype(
                                IC::isolate(this as *const IC),
                                map,
                                DirectHandle_JSReceiver::new_JSObject(holder),
                                LoadHandler::LoadAccessorFromPrototype(IC::isolate(this as *const IC)).op_deref(),
                                MaybeObjectDirectHandle::Weak(DirectHandle_Object::new_Object(getter)),
                                MaybeObjectDirectHandle::new(),
                            ),
                        ));
                    }
                    if IsJSGlobalObject_Tagged_HeapObject(holder.op_deref().base) {
                        smi_handler = LoadHandler::LoadGlobal(IC::isolate(this as *const IC));
                        return MaybeObjectHandle::new_Handle_Object(Handle_Object::new_LoadHandler(
                            LoadHandler::LoadFromPrototype(
                                IC::isolate(this as *const IC),
                                map,
                                DirectHandle_JSReceiver::new_JSObject(holder),
                                smi_handler.op_deref(),
                                MaybeObjectDirectHandle::Weak(
                                    DirectHandle_Object::new_PropertyCell_DirectHandle_PropertyCell(
                                        LookupIterator::GetPropertyCell(lookup),
                                    ),
                                ),
                                MaybeObjectDirectHandle::new(),
                            ),
                        ));
                    }
                    smi_handler = LoadHandler::LoadNormal(
                        IC::isolate(this as *const IC),
                        LookupIterator::dictionary_entry(lookup),
                        LookupIterator::state(lookup) == LookupIterator::DATA,
                    );
                    if holder_is_lookup_start_object {
                        return MaybeObjectHandle::new_Handle_Object(Handle_Object::new_Smi(smi_handler));
                    }
                    return MaybeObjectHandle::new_Handle_Object(Handle_Object::new_LoadHandler(
                        LoadHandler::LoadFromPrototype(
                            IC::isolate(this as *const IC),
                            map,
                            DirectHandle_JSReceiver::new_JSObject(holder),
                            smi_handler.op_deref(),
                            MaybeObjectDirectHandle::new(),
                            MaybeObjectDirectHandle::new(),
                        ),
                    ));
                }
                let info = Cast_AccessorInfo_Object_DirectHandle(accessors, SourceLocation::CurrentIfDebug());
                if AccessorInfo::replace_on_access(info.op_arrow().op_arrow().op_arrow()) {
                    IC::set_slow_stub_reason(
                        this as *mut IC,
                        c"getter needs to be reconfigured to data property".as_ptr(),
                    );
                    return MaybeObjectHandle::new_Handle_Object(Handle_Object::new_Smi(LoadHandler::LoadSlow(
                        IC::isolate(this as *const IC),
                    )));
                }
                if !AccessorInfo::has_getter(info.op_arrow().op_arrow().op_arrow(), IC::isolate(this as *const IC))
                    || !JSReceiver::HasFastProperties(holder.op_arrow().op_arrow() as *const JSReceiver)
                    || (AccessorInfo::is_sloppy(info.op_arrow().op_arrow().op_arrow())
                        && !IsJSReceiver(receiver.op_deref()))
                {
                    return MaybeObjectHandle::new_Handle_Object(Handle_Object::new_Smi(LoadHandler::LoadSlow(
                        IC::isolate(this as *const IC),
                    )));
                }
                let mut smi_handler = LoadHandler::LoadNativeDataProperty(
                    IC::isolate(this as *const IC),
                    LookupIterator::GetAccessorIndex(lookup),
                );
                if holder_is_lookup_start_object {
                    return MaybeObjectHandle::new_Handle_Object(Handle_Object::new_Smi(smi_handler));
                }
                return MaybeObjectHandle::new_Handle_Object(Handle_Object::new_LoadHandler(
                    LoadHandler::LoadFromPrototype(
                        IC::isolate(this as *const IC),
                        map,
                        DirectHandle_JSReceiver::new_JSObject(holder),
                        smi_handler.op_deref(),
                        MaybeObjectDirectHandle::new(),
                        MaybeObjectDirectHandle::new(),
                    ),
                ));
            }
            LookupIterator::DATA => {
                let holder = LookupIterator::GetHolder_JSReceiver(lookup);
                let mut smi_handler = Handle_Smi::new();
                if LookupIterator::IsElement_Tagged_JSReceiver(lookup, holder.op_deref()) {
                    return MaybeObjectHandle::new_Handle_Object(Handle_Object::new_Smi(LoadHandler::LoadSlow(
                        IC::isolate(this as *const IC),
                    )));
                }
                if LookupIterator::is_dictionary_holder(lookup) {
                    if IsJSGlobalObject_Tagged_HeapObject(holder.op_deref().base) {
                        smi_handler = LoadHandler::LoadGlobal(IC::isolate(this as *const IC));
                        return MaybeObjectHandle::new_Handle_Object(Handle_Object::new_LoadHandler(
                            LoadHandler::LoadFromPrototype(
                                IC::isolate(this as *const IC),
                                map,
                                holder,
                                smi_handler.op_deref(),
                                MaybeObjectDirectHandle::Weak(
                                    DirectHandle_Object::new_PropertyCell_DirectHandle_PropertyCell(
                                        LookupIterator::GetPropertyCell(lookup),
                                    ),
                                ),
                                MaybeObjectDirectHandle::new(),
                            ),
                        ));
                    }
                    smi_handler = LoadHandler::LoadNormal(
                        IC::isolate(this as *const IC),
                        LookupIterator::dictionary_entry(lookup),
                        LookupIterator::state(lookup) == LookupIterator::DATA,
                    );
                    if holder_is_lookup_start_object {
                        return MaybeObjectHandle::new_Handle_Object(Handle_Object::new_Smi(smi_handler));
                    }
                } else {
                    let field = LookupIterator::GetFieldIndex(lookup);
                    let descriptor = LookupIterator::GetFieldDescriptorIndex(lookup);
                    smi_handler = LoadHandler::LoadField(IC::isolate(this as *const IC), field, descriptor);
                    if holder_is_lookup_start_object {
                        return MaybeObjectHandle::new_Handle_Object(Handle_Object::new_Smi(smi_handler));
                    }
                }
                if LookupIterator::constness(lookup) == property_constness::kConst && !holder_is_lookup_start_object {
                    let mut value = DirectHandle_Object::new_Object(LookupIterator::GetDataValue(
                        lookup,
                        AllowAllocation::new(true),
                    ));
                    if IsThinString(value.op_deref()) {
                        value = DirectHandle_Object::new_InternalizedString_DirectHandle_InternalizedString(
                            direct_handle_InternalizedString(
                                ThinString::actual(
                                    Cast_ThinString_Object_Tagged(value.op_deref(), SourceLocation::CurrentIfDebug())
                                        .op_arrow(),
                                ),
                                IC::isolate(this as *const IC),
                            ),
                        );
                    }
                    // Non internalized strings could turn into thin/cons strings
                    // when internalized. Weak references to thin/cons strings are
                    // not supported in the GC. If concurrent marking is running
                    // and the thin/cons string is marked but the actual string is
                    // not, then the weak reference could be missed.
                    if !IsString(value.op_deref())
                        || (IsString(value.op_deref()) && IsInternalizedString(value.op_deref()))
                    {
                        let weak_value =
                            MaybeObjectDirectHandle::new_MaybeObjectHandle(if IsSmi_Tagged_Object(value.op_deref()) {
                                MaybeObjectHandle::new_Tagged_Object_Isolate_ptr(
                                    value.op_deref(),
                                    IC::isolate(this as *const IC),
                                )
                            } else {
                                MaybeObjectHandle::Weak_Tagged_Object(value.op_deref(), IC::isolate(this as *const IC))
                            });
                        smi_handler = LoadHandler::LoadConstantFromPrototype(IC::isolate(this as *const IC));
                        return MaybeObjectHandle::new_Handle_Object(Handle_Object::new_LoadHandler(
                            LoadHandler::LoadFromPrototype(
                                IC::isolate(this as *const IC),
                                map,
                                holder,
                                smi_handler.op_deref(),
                                weak_value,
                                MaybeObjectDirectHandle::new(),
                            ),
                        ));
                    }
                }
                return MaybeObjectHandle::new_Handle_Object(Handle_Object::new_LoadHandler(
                    LoadHandler::LoadFromPrototype(
                        IC::isolate(this as *const IC),
                        map,
                        holder,
                        smi_handler.op_deref(),
                        MaybeObjectDirectHandle::new(),
                        MaybeObjectDirectHandle::new(),
                    ),
                ));
            }
            LookupIterator::TYPED_ARRAY_INDEX_NOT_FOUND => {
                return MaybeObjectHandle::new_Handle_Object(Handle_Object::new_Smi(LoadHandler::LoadNonExistent(
                    IC::isolate(this as *const IC),
                )));
            }
            LookupIterator::JSPROXY => {
                // Private names on JSProxy is currently not supported.
                if Name::IsAnyPrivate(LookupIterator::name(lookup).op_arrow().op_arrow().op_arrow()) {
                    return MaybeObjectHandle::new_Handle_Object(Handle_Object::new_Smi(LoadHandler::LoadSlow(
                        IC::isolate(this as *const IC),
                    )));
                }
                let slow_proxy_handler = MaybeObjectHandle::new_Handle_Object(Handle_Object::new_Smi(
                    LoadHandler::LoadProxy(IC::isolate(this as *const IC)),
                ));
                if holder_is_lookup_start_object {
                    if !(*v8_flags.p()).fast_proxy_ic.to_bool()
                        || IC::IsAnyHas(this as *const IC)
                        || LookupIterator::IsElement(lookup)
                    {
                        return slow_proxy_handler;
                    }
                    // Try to install a fast proxy IC
                    let proxy = LookupIterator::GetHolder_JSProxy(lookup);
                    let proxy_handler = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                        Tagged_Object::new_TaggedImpl_1_usize(
                            JSProxy::handler(proxy.op_arrow().op_arrow().op_arrow()).base.base,
                        ),
                        IC::isolate(this as *const IC),
                    );
                    let proxy_target = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                        Tagged_Object::new_TaggedImpl_1_usize(
                            JSProxy::target(proxy.op_arrow().op_arrow().op_arrow()).base.base,
                        ),
                        IC::isolate(this as *const IC),
                    );
                    if IsJSReceiver(proxy_handler.op_deref()) && IsJSReceiver(proxy_target.op_deref()) {
                        let js_proxy_handler =
                            Cast_JSReceiver_Object_DirectHandle(proxy_handler, SourceLocation::CurrentIfDebug());
                        let handler_map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
                            HeapObject::map(js_proxy_handler.op_arrow().op_arrow().op_arrow() as *const HeapObject),
                            IC::isolate(this as *const IC),
                        );
                        let target =
                            Cast_JSReceiver_Object_DirectHandle(proxy_target, SourceLocation::CurrentIfDebug());
                        let target_map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
                            HeapObject::map(target.op_arrow().op_arrow().op_arrow() as *const HeapObject),
                            IC::isolate(this as *const IC),
                        );
                        // We require the target object to be extensible (to avoid proxy
                        // consistency checks) and neither handler nor target to have special
                        // properties (such as interceptors or access checks).
                        if !Map::is_extensible(target_map.op_arrow().op_arrow().op_arrow())
                            || Map::is_dictionary_map(target_map.op_arrow().op_arrow().op_arrow())
                            || Map::is_dictionary_map(handler_map.op_arrow().op_arrow().op_arrow())
                            || IsSpecialReceiverMap(target_map.op_deref())
                            || IsSpecialReceiverMap(handler_map.op_deref())
                        {
                            return slow_proxy_handler;
                        }
                        let name = LookupIterator::GetName(lookup);
                        // Non configurable property on the target object requires more checks
                        // (e.g., the proxy must return a value compatible with the target
                        // object value). The fast case only supports cases where the check is
                        // not needed.
                        let mut has_non_configurable: bool = false;
                        let descriptors = DirectHandle_DescriptorArray::new(
                            Map::instance_descriptors(target_map.op_arrow().op_arrow().op_arrow()),
                            IC::isolate(this as *const IC),
                        );
                        let descriptor = DescriptorArray::Search_Tagged_Map(
                            descriptors.op_arrow().op_arrow().op_arrow(),
                            name.op_deref(),
                            target_map.op_deref(),
                            false,
                        );
                        if descriptor.is_found() {
                            let details = DescriptorArray::GetDetails(
                                Map::instance_descriptors(target_map.op_arrow().op_arrow().op_arrow()).op_arrow(),
                                descriptor,
                            );
                            if !details.IsConfigurable() {
                                has_non_configurable = true;
                            }
                        }
                        if has_non_configurable {
                            return slow_proxy_handler;
                        }
                        // Finally, check if the get trap can be loaded as a fast property and
                        // if it is a JSFunction.
                        let get_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::get_string(
                            Isolate::factory(IC::isolate(this as *const IC)) as *mut FactoryBase_Factory,
                        ));
                        rt::local!(it, LookupIterator);
                        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8d631(
                            it,
                            IC::isolate(this as *const IC),
                            DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(js_proxy_handler),
                            DirectHandle_Name::new_String__DirectHandle_String_(get_string),
                            DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(js_proxy_handler),
                            LookupIterator::OWN_SKIP_INTERCEPTOR,
                        );
                        if LookupIterator::state(it) == LookupIterator::DATA
                            && LookupIterator::HolderIsReceiver(it)
                            && JSReceiver::HasFastProperties(js_proxy_handler.op_arrow().op_arrow().op_arrow())
                            && LookupIterator::property_details(it).location() == property_location::kField
                        {
                            let trap_method = DirectHandle_Object::new_Object(LookupIterator::GetDataValue(
                                it,
                                AllowAllocation::new(true),
                            ));
                            let get_smi_handler = DirectHandle_Smi::new_Smi(LoadHandler::LoadField(
                                IC::isolate(this as *const IC),
                                LookupIterator::GetFieldIndex(it),
                                LookupIterator::GetFieldDescriptorIndex(it),
                            ));
                            let mut trap = DirectHandle_JSFunction::new();
                            if TryCast_JSFunction_Object_DirectHandle(trap_method, &raw mut trap) {
                                if !SharedFunctionInfo::is_class_constructor(
                                    JSFunction::shared(trap.op_arrow().op_arrow().op_arrow()).op_arrow(),
                                ) {
                                    return MaybeObjectHandle::new_Handle_Object(Handle_Object::new_LoadHandler(
                                        LoadHandler::LoadProxyFast(
                                            IC::isolate(this as *const IC),
                                            target_map,
                                            handler_map,
                                            get_smi_handler,
                                            DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(trap),
                                        ),
                                    ));
                                }
                            }
                        }
                    }
                    return slow_proxy_handler;
                }
                let holder_proxy = LookupIterator::GetHolder_JSProxy(lookup);
                return MaybeObjectHandle::new_Handle_Object(Handle_Object::new_LoadHandler(
                    LoadHandler::LoadFromPrototype(
                        IC::isolate(this as *const IC),
                        map,
                        DirectHandle_JSReceiver::new_JSProxy_DirectHandle_JSProxy(holder_proxy),
                        LoadHandler::LoadProxy(IC::isolate(this as *const IC)).op_deref(),
                        MaybeObjectDirectHandle::new(),
                        MaybeObjectDirectHandle::new(),
                    ),
                ));
            }
            LookupIterator::MODULE_NAMESPACE
            | LookupIterator::WASM_OBJECT
            | LookupIterator::ACCESS_CHECK
            | LookupIterator::NOT_FOUND
            | LookupIterator::TRANSITION
            | LookupIterator::STRING_LOOKUP_START_OBJECT => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        MaybeObjectHandle::new_Handle_Object(Handle_Object::new_InstructionStream(Handle_InstructionStream::null()))
    }
}

impl KeyedLoadIC {
    pub unsafe fn GetKeyedAccessLoadModeFor(this: *const Self, receiver_map: DirectHandle_Map) -> KeyedAccessLoadMode {
        let handler = FeedbackNexus::FindHandlerForMap(IC::nexus_const(this as *const IC), receiver_map);
        if handler.is_null() {
            return keyed_access_load_mode::kInBounds;
        }
        LoadHandler::GetKeyedAccessLoadMode(handler.op_deref())
    }
}

// Returns whether the load mode transition is allowed.
pub unsafe fn AllowedHandlerChange(old_mode: KeyedAccessLoadMode, new_mode: KeyedAccessLoadMode) -> bool {
    // Only allow transitions to allow OOB or allow converting a hole to
    // undefined.
    ((old_mode ^ GeneralizeKeyedAccessLoadMode(old_mode, new_mode)) & 3) != 0
}

impl KeyedLoadIC {
    pub unsafe fn UpdateLoadElement(
        this: *mut Self,
        receiver: DirectHandle_HeapObject,
        new_load_mode: KeyedAccessLoadMode,
    ) {
        if !IC::CanUpdateElementIC(this as *const IC) {
            return;
        }
        let receiver_map = Handle_Map::new_Tagged_Map_Isolate_ptr(
            HeapObject::map(receiver.op_arrow().op_arrow().op_arrow()),
            IC::isolate(this as *const IC),
        );
        rt::local!(target_maps_and_handlers, MapsAndHandlers);
        MapsAndHandlers::ctor(target_maps_and_handlers, IC::isolate(this as *const IC));
        let _target_maps_and_handlers = rt::guard(target_maps_and_handlers);
        FeedbackNexus::ExtractMapsAndHandlers(
            IC::nexus(this as *mut IC),
            target_maps_and_handlers,
            &mut rt::scoped(__Cr_function_fn_c0c0a::new()).0,
        );
        if MapsAndHandlers::empty(target_maps_and_handlers) {
            let handler = DirectHandle_Object::new_Object(Self::LoadElementHandler(
                this,
                DirectHandle_Map::new_Map(receiver_map),
                new_load_mode,
                MaybeDirectHandle_Map::new(),
            ));
            IC::ConfigureVectorState_DirectHandle_Name_DirectHandle_Map_DirectHandle(
                this as *mut IC,
                DirectHandle_Name::new(),
                DirectHandle_Map::new_Map(receiver_map),
                handler,
            );
            return;
        }
        let range_1 = MapsAndHandlers::maps(target_maps_and_handlers);
        for map in rt::values(range_1.begin(), range_1.end()) {
            if map.is_null() {
                continue;
            }
            if Map::instance_type(map.op_arrow().op_arrow().op_arrow()) == instance_types::JS_PRIMITIVE_WRAPPER_TYPE {
                IC::set_slow_stub_reason(this as *mut IC, c"JSPrimitiveWrapper".as_ptr());
                return;
            }
            if Map::instance_type(map.op_arrow().op_arrow().op_arrow()) == instance_types::JS_PROXY_TYPE {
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
        if IC::state(this as *const IC) == inline_cache_state::MONOMORPHIC {
            if (IsJSObject_Tagged_HeapObject(receiver.op_deref())
                && IsMoreGeneralElementsKindTransition(
                    Map::elements_kind(
                        MapsAndHandlers::op_index(target_maps_and_handlers, 0).first.op_arrow().op_arrow().op_arrow(),
                    ),
                    JSObject::GetElementsKind(
                        Cast_JSObject_HeapObject_DirectHandle(receiver, SourceLocation::CurrentIfDebug())
                            .op_arrow()
                            .op_arrow()
                            .op_arrow(),
                    ),
                ))
                || IsWasmObject_Tagged_HeapObject(receiver.op_deref())
            {
                let handler = DirectHandle_Object::new_Object(Self::LoadElementHandler(
                    this,
                    DirectHandle_Map::new_Map(receiver_map),
                    new_load_mode,
                    MaybeDirectHandle_Map::new(),
                ));
                IC::ConfigureVectorState_DirectHandle_Name_DirectHandle_Map_DirectHandle(
                    this as *mut IC,
                    DirectHandle_Name::new(),
                    DirectHandle_Map::new_Map(receiver_map),
                    handler,
                );
                return;
            }
        }
        // Determine the list of receiver maps that this call site has seen,
        // adding the map that was just encountered.
        let mut old_load_mode: KeyedAccessLoadMode = keyed_access_load_mode::kInBounds;
        if !AddOneReceiverMapIfMissing(target_maps_and_handlers, receiver_map) {
            old_load_mode = Self::GetKeyedAccessLoadModeFor(this, DirectHandle_Map::new_Map(receiver_map));
            if !AllowedHandlerChange(old_load_mode, new_load_mode) {
                IC::set_slow_stub_reason(this as *mut IC, c"same map added twice".as_ptr());
                return;
            }
        }
        // If the maximum number of receiver maps has been exceeded, use the generic
        // version of the IC.
        if MapsAndHandlers::size(target_maps_and_handlers) as i32
            > (*v8_flags.p()).max_valid_polymorphic_map_count.to_i32()
        {
            IC::set_slow_stub_reason(this as *mut IC, c"max polymorph exceeded".as_ptr());
            return;
        }
        rt::local!(new_maps_and_handlers, MapsAndHandlers);
        MapsAndHandlers::ctor(new_maps_and_handlers, IC::isolate(this as *const IC));
        let _new_maps_and_handlers = rt::guard(new_maps_and_handlers);
        MapsAndHandlers::reserve(new_maps_and_handlers, MapsAndHandlers::size(target_maps_and_handlers));
        let load_mode = GeneralizeKeyedAccessLoadMode(old_load_mode, new_load_mode);
        // Update the polymorphic handlers with load_mode.
        Self::LoadElementPolymorphicHandlers(this, target_maps_and_handlers, new_maps_and_handlers, load_mode);
        if MapsAndHandlers::empty(new_maps_and_handlers) {
            let handler = DirectHandle_Object::new_Object(Self::LoadElementHandler(
                this,
                DirectHandle_Map::new_Map(receiver_map),
                new_load_mode,
                MaybeDirectHandle_Map::new(),
            ));
            IC::ConfigureVectorState_DirectHandle_Name_DirectHandle_Map_DirectHandle(
                this as *mut IC,
                DirectHandle_Name::new(),
                DirectHandle_Map::new_Map(receiver_map),
                handler,
            );
        } else if MapsAndHandlers::size(new_maps_and_handlers) == 1 {
            IC::ConfigureVectorState_DirectHandle_Name_DirectHandle_Map_MaybeObjectD(
                this as *mut IC,
                DirectHandle_Name::new(),
                MapsAndHandlers::op_index(new_maps_and_handlers, 0).first,
                &MapsAndHandlers::op_index(new_maps_and_handlers, 0).second,
            );
        } else {
            IC::ConfigureVectorState_DirectHandle_Name_MapsAndHandlers_ref(
                this as *mut IC,
                DirectHandle_Name::new(),
                new_maps_and_handlers,
            );
        }
    }
}

pub unsafe fn AllowConvertHoleElementToUndefined(isolate: *mut Isolate, receiver_map: DirectHandle_Map) -> bool {
    if IsJSTypedArrayMap(receiver_map.op_deref()) {
        // For JSTypedArray we never lookup elements in the prototype chain.
        return true;
    }
    // For other {receiver}s we need to check the "no elements" protector.
    if Protectors::IsNoElementsIntact(isolate) {
        if IsStringMap(receiver_map.op_deref()) {
            return true;
        }
        if IsJSObjectMap(receiver_map.op_deref()) {
            // For other JSObjects (including JSArrays) we can only continue if
            // the {receiver}s prototype is either the initial Object.prototype
            // or the initial Array.prototype, which are both guarded by the
            // "no elements" protector checked above.
            let receiver_prototype = Map::prototype(receiver_map.op_arrow().op_arrow().op_arrow()).base;
            if Map::IsMapInArrayPrototypeChain(HeapObject::map(receiver_prototype.op_arrow()).op_arrow(), isolate) {
                return true;
            }
        }
    }
    false
}

pub unsafe fn IsOutOfBoundsAccess(receiver: DirectHandle_Object, index: usize) -> bool {
    let mut length: usize = 0;
    if IsJSArray(receiver.op_deref()) {
        length = rt::f64_to_usize(Object::NumberValue_Tagged_Number(JSArray::length(
            Cast_JSArray_Object_Tagged(receiver.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
        )));
    } else if IsJSTypedArray(receiver.op_deref()) {
        length = JSTypedArray::GetLength(
            Cast_JSTypedArray_Object_Tagged(receiver.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
        );
    } else if IsJSObject(receiver.op_deref()) {
        length = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            JSObject::elements(
                Cast_JSObject_Object_Tagged(receiver.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
            )
            .op_arrow(),
        )) as usize;
    } else if IsString(receiver.op_deref()) {
        length = String_::length(
            Cast_String__Object_Tagged(receiver.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
        ) as usize;
    } else {
        return false;
    }
    index >= length
}

pub unsafe fn GetNewKeyedLoadMode(
    isolate: *mut Isolate,
    receiver: DirectHandle_HeapObject,
    index: usize,
    is_found: bool,
    result: MaybeDirectHandle_Object,
) -> KeyedAccessLoadMode {
    let receiver_map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
        HeapObject::map(
            Cast_HeapObject_97f0(receiver, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow().op_arrow(),
        ),
        isolate,
    );
    if !AllowConvertHoleElementToUndefined(isolate, receiver_map) {
        return keyed_access_load_mode::kInBounds;
    }
    // Always handle holes when the elements kind is HOLEY_ELEMENTS, since the
    // optimizer compilers can not benefit from this information to narrow the
    // type. That is, the load type will always just be a generic tagged value.
    // This avoid an IC miss if we see a hole.
    let elements_kind = Map::elements_kind(receiver_map.op_arrow().op_arrow().op_arrow());
    let mut always_handle_holes: bool = elements_kind == HOLEY_ELEMENTS;
    // In bound access and did not read a hole.
    if is_found {
        // We can encode undefined in HOLEY_DOUBLE_ELEMENTS, so we always have to
        // check for those even if we found a value.
        if elements_kind == HOLEY_DOUBLE_ELEMENTS {
            let mut result_handle = DirectHandle_Object::new();
            if result.ToHandle_Object(&raw mut result_handle) {
                if Is_Undefined_Object(result_handle) {
                    always_handle_holes = true;
                }
            }
        }
        return if always_handle_holes {
            keyed_access_load_mode::kHandleHoles
        } else {
            keyed_access_load_mode::kInBounds
        };
    }
    // OOB access.
    let is_oob_access =
        IsOutOfBoundsAccess(DirectHandle_Object::new_HeapObject_DirectHandle_HeapObject(receiver), index);
    if is_oob_access {
        return if always_handle_holes {
            keyed_access_load_mode::kHandleOOBAndHoles
        } else {
            keyed_access_load_mode::kHandleOOB
        };
    }
    let handle_hole = IsHoleyElementsKind(elements_kind);
    if handle_hole { keyed_access_load_mode::kHandleHoles } else { keyed_access_load_mode::kInBounds }
}

pub unsafe fn GetUpdatedLoadModeForMap(
    isolate: *mut Isolate,
    map: DirectHandle_Map,
    old_load_mode: KeyedAccessLoadMode,
    load_mode: KeyedAccessLoadMode,
) -> KeyedAccessLoadMode {
    // If we are not allowed to convert a hole to undefined, then we should not
    // handle OOB nor reading holes.
    if !AllowConvertHoleElementToUndefined(isolate, map) {
        return keyed_access_load_mode::kInBounds;
    }
    // Check if the elements kind allow reading a hole.
    let allow_reading_hole_element = IsHoleyElementsKind(Map::elements_kind(map.op_arrow().op_arrow().op_arrow()));
    let old_allow_oob = LoadModeHandlesOOB(old_load_mode);
    let old_allow_holes = LoadModeHandlesHoles(old_load_mode);
    let new_allow_oob = LoadModeHandlesOOB(load_mode);
    let new_allow_holes = LoadModeHandlesHoles(load_mode);
    let updated_allow_oob: bool = old_allow_oob || new_allow_oob;
    let updated_allow_holes: bool = allow_reading_hole_element && (old_allow_holes || new_allow_holes);
    CreateKeyedAccessLoadMode(updated_allow_oob, updated_allow_holes)
}

impl KeyedLoadIC {
    pub unsafe fn LoadElementHandler(
        this: *mut Self,
        receiver_map: DirectHandle_Map,
        new_load_mode: KeyedAccessLoadMode,
        maybe_transition_target: MaybeDirectHandle_Map,
    ) -> Handle_Object {
        let instance_type = Map::instance_type(receiver_map.op_arrow().op_arrow().op_arrow());
        if instance_type < instance_types::FIRST_NONSTRING_TYPE {
            if IC::IsAnyHas(this as *const IC) {
                return Handle_Object::new_Smi(LoadHandler::LoadSlow(IC::isolate(this as *const IC)));
            }
            return Handle_Object::new_Smi(LoadHandler::LoadIndexedString(
                IC::isolate(this as *const IC),
                new_load_mode,
            ));
        }
        if instance_type < instance_types::FIRST_JS_RECEIVER_TYPE {
            return Handle_Object::new_Smi(LoadHandler::LoadSlow(IC::isolate(this as *const IC)));
        }
        if instance_type == instance_types::JS_PROXY_TYPE {
            return Handle_Object::new_Smi(LoadHandler::LoadProxy(IC::isolate(this as *const IC)));
        }
        if Map::is_access_check_needed(receiver_map.op_arrow().op_arrow().op_arrow()) {
            return Handle_Object::new_Smi(LoadHandler::LoadSlow(IC::isolate(this as *const IC)));
        }
        // Has a getter interceptor, or is any has and has a query interceptor.
        if Map::has_indexed_interceptor(receiver_map.op_arrow().op_arrow().op_arrow())
            && (InterceptorInfo::has_getter(
                Map::GetIndexedInterceptor(receiver_map.op_arrow().op_arrow().op_arrow()).op_arrow(),
            ) || (IC::IsAnyHas(this as *const IC)
                && InterceptorInfo::has_query(
                    Map::GetIndexedInterceptor(receiver_map.op_arrow().op_arrow().op_arrow()).op_arrow(),
                )))
            && !InterceptorInfo::non_masking(
                Map::GetIndexedInterceptor(receiver_map.op_arrow().op_arrow().op_arrow()).op_arrow(),
            )
        {
            return Handle_Object::new_Code(if IC::IsAnyHas(this as *const IC) {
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
        if IsWasmObject_InstanceType(instance_type) {
            return Handle_Object::new_Smi(LoadHandler::LoadSlow(IC::isolate(this as *const IC)));
        }
        let elements_kind = Map::elements_kind(receiver_map.op_arrow().op_arrow().op_arrow());
        if IsSloppyArgumentsElementsKind(elements_kind) {
            return Handle_Object::new_Code(if IC::IsAnyHas(this as *const IC) {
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
        let is_js_array: bool = instance_type == instance_types::JS_ARRAY_TYPE;
        if elements_kind == DICTIONARY_ELEMENTS {
            return Handle_Object::new_Smi(LoadHandler::LoadElement(
                IC::isolate(this as *const IC),
                elements_kind,
                is_js_array,
                new_load_mode,
            ));
        }
        let mut transition_target = DirectHandle_Map::new();
        if is_js_array && maybe_transition_target.ToHandle_Map(&raw mut transition_target) {
            return Handle_Object::new_Smi(LoadHandler::TransitionAndLoadElement(
                IC::isolate(this as *const IC),
                Map::elements_kind(transition_target.op_arrow().op_arrow().op_arrow()),
                new_load_mode,
            ));
        }
        Handle_Object::new_Smi(LoadHandler::LoadElement(
            IC::isolate(this as *const IC),
            elements_kind,
            is_js_array,
            new_load_mode,
        ))
    }

    pub unsafe fn LoadElementPolymorphicHandlers(
        this: *mut Self,
        old_maps_and_handlers: *mut MapsAndHandlers,
        new_maps_and_handlers: *mut MapsAndHandlers,
        new_load_mode: KeyedAccessLoadMode,
    ) {
        let range_1: *mut MapsAndHandlers = old_maps_and_handlers;
        let mut begin_1 = MapsAndHandlers::begin(range_1);
        let end_1 = MapsAndHandlers::end(range_1);
        while MapsAndHandlers_Iterator_::op_ne(&raw mut begin_1, end_1) {
            'next: {
                let mut parts: pair_DirectHandle_Map_aa6b = begin_1.op_deref();
                let old_map: *mut DirectHandle_Map = get_0_55cd(&raw mut parts);
                let maybe_old_handler: *mut MaybeObjectDirectHandle = get_1_54c7(&raw mut parts);
                // Filter out deprecated maps to ensure their instances get migrated.
                if Map::is_deprecated((*old_map).op_arrow().op_arrow().op_arrow()) {
                    break 'next;
                }
                let mut old_load_mode: KeyedAccessLoadMode = keyed_access_load_mode::kInBounds;
                if !(*maybe_old_handler).is_null() {
                    old_load_mode = LoadHandler::GetKeyedAccessLoadMode((*maybe_old_handler).op_deref());
                }
                let tmap = Map::FindElementsKindTransitionedMap(
                    (*old_map).op_arrow().op_arrow().op_arrow(),
                    IC::isolate(this as *const IC),
                    span_DirectHandle_Map::new_Vector_DirectHandle_Map(MapsAndHandlers::maps(old_maps_and_handlers)),
                    concurrency_mode::kSynchronous,
                );
                // Do not transition on load for simple map-change transitions (such as
                // PACKED_ELEMENTS -> HOLEY_ELEMENTS or SMI -> OBJECT), as they share the
                // same backing store representation and optimized code
                // (ConsolidateElementLoad) consolidates them without transitioning.
                if !tmap.base.is_null()
                    && !IsSimpleMapChangeTransition(
                        Map::elements_kind((*old_map).op_arrow().op_arrow().op_arrow()),
                        Map::elements_kind(tmap.op_arrow()),
                    )
                {
                    // Mark all stable receiver maps that have elements kind transition map
                    // among receiver_maps as unstable because the ICs and the optimizing
                    // compilers may perform an elements kind transition for this kind of
                    // receivers.
                    if Map::is_stable((*old_map).op_arrow().op_arrow().op_arrow()) {
                        Map::NotifyLeafMapLayoutChange(
                            (*old_map).op_arrow().op_arrow().op_arrow(),
                            IC::isolate(this as *const IC),
                        );
                    }
                    MapsAndHandlers::emplace_back(
                        new_maps_and_handlers,
                        *old_map,
                        MaybeObjectDirectHandle::new_MaybeObjectHandle(MaybeObjectHandle::new_Handle_Object(
                            Self::LoadElementHandler(
                                this,
                                *old_map,
                                GetUpdatedLoadModeForMap(
                                    IC::isolate(this as *const IC),
                                    *old_map,
                                    old_load_mode,
                                    new_load_mode,
                                ),
                                MaybeDirectHandle_Map::new_Map(handle_Map(tmap, IC::isolate(this as *const IC))),
                            ),
                        )),
                    );
                } else {
                    MapsAndHandlers::emplace_back(
                        new_maps_and_handlers,
                        *old_map,
                        MaybeObjectDirectHandle::new_MaybeObjectHandle(MaybeObjectHandle::new_Handle_Object(
                            Self::LoadElementHandler(
                                this,
                                *old_map,
                                GetUpdatedLoadModeForMap(
                                    IC::isolate(this as *const IC),
                                    *old_map,
                                    old_load_mode,
                                    new_load_mode,
                                ),
                                MaybeDirectHandle_Map::new(),
                            ),
                        )),
                    );
                }
            }
            MapsAndHandlers_Iterator_::op_inc(&raw mut begin_1);
        }
    }
}

pub type KeyType = u32;
pub const kIntPtr: KeyType = 0;
pub const kName: KeyType = 1;
pub const kBailout: KeyType = 2;

// The cases where kIntPtr is returned must match what
// CodeStubAssembler::TryToIntptr can handle!
pub unsafe fn TryConvertKey(
    mut key: Handle_Object,
    isolate: *mut Isolate,
    index_out: *mut isize,
    name_out: *mut Handle_Name,
) -> KeyType {
    let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
    if key.op_deref().base.op_eq_1_usize(roots.undefined_value().base.base.base) {
        *name_out = Handle_Name::new_InternalizedString(FactoryBase_Factory::undefined_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
        return kName;
    }
    if key.op_deref().base.op_eq_1_usize(roots.null_value().base.base.base) {
        *name_out = Handle_Name::new_InternalizedString(FactoryBase_Factory::null_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        ));
        return kName;
    }
    if key.op_deref().base.op_eq_1_usize(roots.true_value().base.base.base) {
        *name_out = Handle_Name::new_InternalizedString(FactoryBase_Factory::true_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        ));
        return kName;
    }
    if key.op_deref().base.op_eq_1_usize(roots.false_value().base.base.base) {
        *name_out = Handle_Name::new_InternalizedString(FactoryBase_Factory::false_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        ));
        return kName;
    }
    if IsSmi_Tagged_Object(key.op_deref()) {
        *index_out = Smi::ToInt(key.op_deref()) as isize;
        return kIntPtr;
    }
    if IsHeapNumber(key.op_deref()) {
        let num = HeapNumber::value(
            Cast_HeapNumber_Object_Tagged(key.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
        );
        if !(num >= -kMaxSafeInteger) {
            return kBailout;
        }
        if num > kMaxSafeInteger {
            return kBailout;
        }
        *index_out = rt::f64_to_isize(num);
        if *index_out as f64 != num {
            return kBailout;
        }
        return kIntPtr;
    }
    if IsString(key.op_deref()) {
        key = Handle_Object::new_String_(Factory::InternalizeString_String_(
            Isolate::factory(isolate),
            Cast_String__Object_Handle(key, SourceLocation::CurrentIfDebug()),
        ));
        let mut maybe_array_index: u32 = 0;
        if String_::AsArrayIndex(
            Cast_String__Object_Tagged(key.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
            &raw mut maybe_array_index,
        ) {
            if maybe_array_index <= 2147483647 {
                *index_out = maybe_array_index as isize;
                return kIntPtr;
            }
            // {key} is a string representation of an array index beyond the range
            // that the IC could handle. Don't try to take the named-property path.
            return kBailout;
        }
        *name_out = Handle_Name::new_String_(Cast_String__Object_Handle(key, SourceLocation::CurrentIfDebug()));
        return kName;
    }
    if IsSymbol(key.op_deref()) {
        *name_out = Handle_Name::new_Symbol(Cast_Symbol_Object_Handle(key, SourceLocation::CurrentIfDebug()));
        return kName;
    }
    kBailout
}

pub unsafe fn IntPtrKeyToSize(index: isize, receiver: DirectHandle_HeapObject, out: *mut usize) -> bool {
    if index < 0 {
        if IsJSTypedArray_Tagged_HeapObject(receiver.op_deref()) {
            // For JSTypedArray receivers, we can support negative keys, which we
            // just map to a very large value. This is valid because all OOB accesses
            // (negative or positive) are handled the same way, and size_t::max is
            // guaranteed to be an OOB access.
            *out = usize::MAX;
            return true;
        }
        return false;
    }
    if index > JSObject::kMaxElementIndex as isize && !IsJSTypedArray_Tagged_HeapObject(receiver.op_deref()) {
        return false;
    }
    *out = index as usize;
    true
}

pub unsafe fn CanCache(receiver: DirectHandle_Object, state: InlineCacheState) -> bool {
    if !(*v8_flags.p()).use_ic.to_bool() || state == inline_cache_state::NO_FEEDBACK {
        return false;
    }
    if !IsJSReceiver(receiver.op_deref()) && !IsString(receiver.op_deref()) {
        return false;
    }
    !IsAccessCheckNeeded(receiver.op_deref()) && !IsJSPrimitiveWrapper(receiver.op_deref())
}

impl KeyedLoadIC {
    pub unsafe fn RuntimeLoad(
        this: *mut Self,
        object: DirectHandle_JSAny,
        key: DirectHandle_Object,
        is_found: *mut bool,
    ) -> MaybeDirectHandle_Object {
        let mut result = DirectHandle_Object::new();
        if IC::IsKeyedLoadIC(this as *const IC) {
            if !Runtime::GetObjectProperty(
                IC::isolate(this as *const IC),
                object,
                key,
                DirectHandle_JSAny::new(),
                is_found,
            )
            .To_Object(&raw mut result)
            {
                return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
            }
        } else if !Runtime::HasProperty(
            IC::isolate(this as *const IC),
            DirectHandle_Object::new_JSAny_DirectHandle_JSAny(object),
            key,
        )
        .To_Object(&raw mut result)
        {
            return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        MaybeDirectHandle_Object::new_Object_DirectHandle_Object(result)
    }

    pub unsafe fn LoadName(
        this: *mut Self,
        object: Handle_JSAny,
        key: DirectHandle_Object,
        name: Handle_Name,
    ) -> MaybeDirectHandle_Object {
        let mut load_handle = DirectHandle_Object::new();
        if !LoadIC::Load(this as *mut LoadIC, object, name, true, DirectHandle_JSAny::new())
            .To_Object(&raw mut load_handle)
        {
            return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        if IC::vector_needs_update(this as *mut IC) {
            IC::ConfigureVectorState(this as *mut IC, inline_cache_state::MEGAMORPHIC, key);
            IC::TraceIC(this as *mut IC, c"LoadIC".as_ptr(), key);
        }
        MaybeDirectHandle_Object::new_Object_DirectHandle_Object(load_handle)
    }

    pub unsafe fn Load(this: *mut Self, object: Handle_JSAny, key: Handle_Object) -> MaybeDirectHandle_Object {
        if MigrateDeprecated(IC::isolate(this as *const IC), DirectHandle_Object::new_JSAny(object)) {
            return Self::RuntimeLoad(
                this,
                DirectHandle_JSAny::new_JSAny(object),
                DirectHandle_Object::new_Object(key),
                std::ptr::null_mut::<bool>(),
            );
        }
        let mut maybe_index: isize = 0;
        let mut maybe_name = Handle_Name::new();
        let key_type = TryConvertKey(key, IC::isolate(this as *const IC), &raw mut maybe_index, &raw mut maybe_name);
        if key_type == kName {
            return Self::LoadName(this, object, DirectHandle_Object::new_Object(key), maybe_name);
        }
        let mut is_found: bool = false;
        let result = Self::RuntimeLoad(
            this,
            DirectHandle_JSAny::new_JSAny(object),
            DirectHandle_Object::new_Object(key),
            &raw mut is_found,
        );
        let mut index: usize = 0;
        if key_type == kIntPtr
            && CanCache(DirectHandle_Object::new_JSAny(object), IC::state(this as *const IC))
            && IntPtrKeyToSize(
                maybe_index,
                DirectHandle_HeapObject::new_HeapObject(Cast_HeapObject_JSAny_Handle(
                    object,
                    SourceLocation::CurrentIfDebug(),
                )),
                &raw mut index,
            )
        {
            let receiver = DirectHandle_HeapObject::new_HeapObject(Cast_HeapObject_JSAny_Handle(
                object,
                SourceLocation::CurrentIfDebug(),
            ));
            let load_mode = GetNewKeyedLoadMode(IC::isolate(this as *const IC), receiver, index, is_found, result);
            Self::UpdateLoadElement(this, receiver, load_mode);
            if IC::is_vector_set(this as *mut IC) {
                IC::TraceIC(this as *mut IC, c"LoadIC".as_ptr(), DirectHandle_Object::new_Object(key));
            }
        }
        if IC::vector_needs_update(this as *mut IC) {
            IC::ConfigureVectorState(
                this as *mut IC,
                inline_cache_state::MEGAMORPHIC,
                DirectHandle_Object::new_Object(key),
            );
            IC::TraceIC(this as *mut IC, c"LoadIC".as_ptr(), DirectHandle_Object::new_Object(key));
        }
        result
    }
}

impl StoreIC {
    pub unsafe fn LookupForWrite(
        this: *mut Self,
        it: *mut LookupIterator,
        value: DirectHandle_Object,
        store_origin: StoreOrigin,
    ) -> bool {
        // Disable ICs for non-JSObjects for now.
        let object = DirectHandle_Object::new_JSAny_DirectHandle_JSAny(LookupIterator::GetReceiver(it));
        if IsJSProxy(object.op_deref()) {
            return true;
        }
        if !IsJSObject(object.op_deref()) && !IsWasmObject(object.op_deref()) {
            return false;
        }
        let mut receiver = Cast_JSReceiver_Object_DirectHandle(object, SourceLocation::CurrentIfDebug());
        loop {
            'next: {
                match LookupIterator::state(it) {
                    LookupIterator::TRANSITION => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    LookupIterator::WASM_OBJECT => break 'next,
                    LookupIterator::JSPROXY => return true,
                    LookupIterator::MODULE_NAMESPACE => return false,
                    LookupIterator::INTERCEPTOR => {
                        let holder = LookupIterator::GetHolder_JSObject(it);
                        let info = JSObject::GetNamedInterceptor(holder.op_arrow().op_arrow().op_arrow());
                        if LookupIterator::HolderIsReceiverOrHiddenPrototype(it)
                            || InterceptorInfo::has_getter(info.op_arrow())
                            || InterceptorInfo::has_query(info.op_arrow())
                        {
                            return true;
                        }
                        break 'next;
                    }
                    LookupIterator::ACCESS_CHECK => {
                        // ICs only support access checks on the lookup start object (when it
                        // is a global proxy), not on objects in the prototype chain.
                        if LookupIterator::GetHolder_JSObject(it)
                            .is_identical_to_JSAny(LookupIterator::lookup_start_object(it))
                            && !IsAccessCheckNeeded_Tagged_HeapObject(
                                LookupIterator::GetHolder_JSObject(it).op_deref().base,
                            )
                        {
                            break 'next;
                        }
                        return false;
                    }
                    LookupIterator::ACCESSOR => return !LookupIterator::IsReadOnly(it),
                    LookupIterator::TYPED_ARRAY_INDEX_NOT_FOUND => return false,
                    LookupIterator::DATA => {
                        if LookupIterator::IsReadOnly(it) {
                            return false;
                        }
                        if IC::IsAnyDefineOwn(this as *const IC) && LookupIterator::property_attributes(it) != NONE {
                            // IC doesn't support reconfiguration of property attributes,
                            // so just bail out to the slow handler.
                            return false;
                        }
                        let holder = LookupIterator::GetHolder_JSObject(it);
                        if receiver.is_identical_to_JSObject_DirectHandle_JSObject(holder) {
                            LookupIterator::PrepareForDataProperty(it, value);
                            // The previous receiver map might just have been deprecated,
                            // so reload it.
                            IC::update_lookup_start_object_map(
                                this as *mut IC,
                                DirectHandle_Object::new_JSReceiver_DirectHandle_JSReceiver(receiver),
                            );
                            return true;
                        }
                        // Receiver != holder.
                        if IsJSGlobalProxy_Tagged_HeapObject(receiver.op_deref().base) {
                            rt::local!(iter, PrototypeIterator);
                            PrototypeIterator::ctor_DirectHandle_JSReceiver(
                                iter,
                                IC::isolate(this as *const IC),
                                receiver,
                                kStartAtPrototype,
                                PrototypeIterator::END_AT_NULL,
                            );
                            return LookupIterator::GetHolder_Object(it).is_identical_to_JSPrototype(
                                PrototypeIterator::GetCurrent_JSPrototype_PrototypeIterator_ref(iter),
                            );
                        }
                        if LookupIterator::HolderIsReceiverOrHiddenPrototype(it) {
                            return false;
                        }
                        if LookupIterator::ExtendingNonExtensible(it, receiver) {
                            return false;
                        }
                        let rec = Cast_80ab(receiver, SourceLocation::CurrentIfDebug());
                        LookupIterator::PrepareTransitionToDataProperty(it, rec, value, NONE, store_origin);
                        return LookupIterator::IsCacheableTransition(it);
                    }
                    LookupIterator::STRING_LOOKUP_START_OBJECT => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    LookupIterator::NOT_FOUND => {
                        // If we are in StoreGlobal then check if we should throw on
                        // non-existent properties.
                        // TODO(ishell): make store global ic kind reliable, currently it is
                        // not if the feedback vector is not available.
                        if IC::IsStoreGlobalIC(this as *const IC)
                            && GetShouldThrow(LookupIterator::isolate(it), Nothing_ShouldThrow()) == kThrowOnError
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
                        receiver = LookupIterator::GetStoreTarget_JSReceiver(it);
                        if LookupIterator::ExtendingNonExtensible(it, receiver) {
                            return false;
                        }
                        let rec = Cast_80ab(receiver, SourceLocation::CurrentIfDebug());
                        LookupIterator::PrepareTransitionToDataProperty(it, rec, value, NONE, store_origin);
                        return LookupIterator::IsCacheableTransition(it);
                    }
                    _ => {}
                }
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            LookupIterator::Next(it);
        }
    }
}

impl StoreGlobalIC {
    pub unsafe fn Store(this: *mut Self, name: Handle_Name, value: DirectHandle_Object) -> MaybeDirectHandle_Object {
        // Look up in script context table.
        let str_name =
            DirectHandle_String_::new_String_(Cast_String__Name_Handle(name, SourceLocation::CurrentIfDebug()));
        let global = Isolate::global_object(IC::isolate(this as *const IC));
        let script_contexts = DirectHandle_ScriptContextTable::new(
            Context::script_context_table(
                JSGlobalObject::native_context(global.op_arrow().op_arrow()).op_arrow() as *const Context
            ),
            IC::isolate(this as *const IC),
        );
        let mut lookup_result = rt::room!(VariableLookupResult);
        if ScriptContextTable::Lookup(
            script_contexts.op_arrow().op_arrow().op_arrow(),
            str_name,
            &raw mut lookup_result,
        ) {
            let script_context =
                ScriptContextTable::get(script_contexts.op_arrow().op_arrow().op_arrow(), lookup_result.context_index);
            if IsImmutableLexicalVariableMode(lookup_result.mode) {
                let isolate__ = IC::isolate(this as *const IC);
                Isolate::Throw(
                    isolate__,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError(Isolate::factory(isolate__), message_template::kConstAssign)
                            .op_deref()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
            }
            if Context::IsElementTdzHole(script_context.op_arrow(), lookup_result.slot_index) {
                // Do not install stubs and stay pre-monomorphic for uninitialized
                // accesses.
                let isolate___2 = IC::isolate(this as *const IC);
                Isolate::Throw(
                    isolate___2,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewReferenceError_Handle_Name(
                            Isolate::factory(isolate___2),
                            message_template::kAccessedUninitializedVariable,
                            name,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
            }
            let use_ic: bool =
                IC::state(this as *const IC) != inline_cache_state::NO_FEEDBACK && (*v8_flags.p()).use_ic.to_bool();
            if use_ic {
                if !FeedbackNexus::ConfigureLexicalVarMode(
                    IC::nexus(this as *mut IC),
                    lookup_result.context_index,
                    lookup_result.slot_index,
                    IsImmutableLexicalVariableMode(lookup_result.mode),
                ) {
                    IC::SetCache(
                        this as *mut IC,
                        DirectHandle_Name::new_Name(name),
                        Handle_Object::new_Smi(StoreHandler::StoreSlow_Isolate_ptr(
                            IC::isolate(this as *const IC),
                            keyed_access_store_mode::kInBounds,
                        )),
                    );
                }
                IC::TraceIC(this as *mut IC, c"StoreGlobalIC".as_ptr(), DirectHandle_Object::new_Name(name));
            } else if IC::state(this as *const IC) == inline_cache_state::NO_FEEDBACK {
                IC::TraceIC(this as *mut IC, c"StoreGlobalIC".as_ptr(), DirectHandle_Object::new_Name(name));
            }
            Context::Set(
                DirectHandle_Context::new_Context(handle_Context(script_context, IC::isolate(this as *const IC))),
                lookup_result.slot_index,
                value,
                IC::isolate(this as *const IC),
            );
            return MaybeDirectHandle_Object::new_Object_DirectHandle_Object(value);
        }
        StoreIC::Store(
            this as *mut StoreIC,
            Handle_JSAny::new_JSGlobalObject(global),
            name,
            value,
            store_origin::kNamed,
        )
    }
}

pub unsafe fn DefineOwnDataProperty(
    it: *mut LookupIterator,
    original_state: LookupIterator_State,
    value: DirectHandle_JSAny,
    should_throw: Maybe_ShouldThrow,
    store_origin: StoreOrigin,
) -> Maybe_bool {
    // Handle special cases that can't be handled by
    // DefineOwnPropertyIgnoreAttributes first.
    let on_1 = LookupIterator::state(it);
    match on_1 {
        LookupIterator::JSPROXY => {
            let mut new_desc = PropertyDescriptor::new();
            PropertyDescriptor::set_value(&raw mut new_desc, value);
            PropertyDescriptor::set_writable(&raw mut new_desc, true);
            PropertyDescriptor::set_enumerable(&raw mut new_desc, true);
            PropertyDescriptor::set_configurable(&raw mut new_desc, true);
            // TODO(joyee): this will start the lookup again. Ideally we should
            // implement something that reuses the existing LookupIterator.
            return JSProxy::DefineOwnProperty(
                LookupIterator::isolate(it),
                LookupIterator::GetHolder_JSProxy(it),
                DirectHandle_Object::new_Name_DirectHandle_Name(LookupIterator::GetName(it)),
                &raw mut new_desc,
                should_throw,
            );
        }
        LookupIterator::WASM_OBJECT => {
            if kThrowOnError == kDontThrow {
                return Just_bool_148(false);
            } else {
                Isolate::Throw(
                    LookupIterator::isolate(it),
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError(
                            Isolate::factory(LookupIterator::isolate(it)),
                            message_template::kWasmObjectsAreOpaque,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Nothing_bool();
            }
        }
        LookupIterator::TRANSITION
        | LookupIterator::MODULE_NAMESPACE
        | LookupIterator::ACCESS_CHECK
        | LookupIterator::NOT_FOUND
        | LookupIterator::DATA
        | LookupIterator::ACCESSOR
        | LookupIterator::INTERCEPTOR
        | LookupIterator::TYPED_ARRAY_INDEX_NOT_FOUND => {
            if on_1 == LookupIterator::TRANSITION {
                match original_state {
                    LookupIterator::MODULE_NAMESPACE
                    | LookupIterator::JSPROXY
                    | LookupIterator::WASM_OBJECT
                    | LookupIterator::TRANSITION
                    | LookupIterator::DATA
                    | LookupIterator::INTERCEPTOR
                    | LookupIterator::ACCESSOR
                    | LookupIterator::TYPED_ARRAY_INDEX_NOT_FOUND
                    | LookupIterator::STRING_LOOKUP_START_OBJECT => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    LookupIterator::ACCESS_CHECK | LookupIterator::NOT_FOUND => {
                        if original_state == LookupIterator::ACCESS_CHECK {}
                        return Object::AddDataProperty(
                            it,
                            DirectHandle_Object::new_JSAny_DirectHandle_JSAny(value),
                            NONE,
                            Nothing_ShouldThrow(),
                            store_origin,
                            enforce_define_semantics::kDefine,
                        );
                    }
                    _ => {}
                }
            }
        }
        LookupIterator::STRING_LOOKUP_START_OBJECT => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        _ => {}
    }
    // We need to restart to handle interceptors properly.
    LookupIterator::Restart(it);
    JSObject::DefineOwnPropertyIgnoreAttributes(
        it,
        DirectHandle_Object::new_JSAny_DirectHandle_JSAny(value),
        NONE,
        should_throw,
        JSObject::DONT_FORCE_FIELD,
        enforce_define_semantics::kDefine,
        store_origin,
        MaybeDirectHandle_Object::new(),
    )
}

impl StoreIC {
    pub unsafe fn Store(
        this: *mut Self,
        object: Handle_JSAny,
        name: Handle_Name,
        value: DirectHandle_Object,
        store_origin: StoreOrigin,
    ) -> MaybeDirectHandle_Object {
        // TODO(verwaest): Let SetProperty do the migration, since storing a property
        // might deprecate the current map again, if value does not fit.
        if MigrateDeprecated(IC::isolate(this as *const IC), DirectHandle_Object::new_JSAny(object)) {
            rt::local!(key, PropertyKey);
            PropertyKey::ctor_Handle(key, IC::isolate(this as *const IC), name);
            if IC::IsDefineNamedOwnIC(this as *const IC) {
                if JSReceiver::CreateDataProperty(
                    IC::isolate(this as *const IC),
                    DirectHandle_JSAny::new_JSAny(object),
                    *key,
                    value,
                    Nothing_ShouldThrow(),
                )
                .IsEmpty()
                {
                    return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
                }
            } else {
                rt::local!(it, LookupIterator);
                LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
                    it,
                    IC::isolate(this as *const IC),
                    DirectHandle_JSAny::new_JSAny(object),
                    *key,
                    LookupIterator::DEFAULT,
                );
                if Object::SetProperty(it, value, store_origin::kNamed, Nothing_ShouldThrow()).IsEmpty() {
                    return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
                }
            }
            return MaybeDirectHandle_Object::new_Object_DirectHandle_Object(value);
        }
        let mut use_ic: bool =
            IC::state(this as *const IC) != inline_cache_state::NO_FEEDBACK && (*v8_flags.p()).use_ic.to_bool();
        // If the object is undefined or null it's illegal to try to set any
        // properties on it; throw a TypeError in that case.
        if IsNullOrUndefined(object.op_deref().base) {
            if use_ic {
                IC::update_lookup_start_object_map(this as *mut IC, DirectHandle_Object::new_JSAny(object));
                IC::SetCache(
                    this as *mut IC,
                    DirectHandle_Name::new_Name(name),
                    Handle_Object::new_Smi(StoreHandler::StoreSlow_Isolate_ptr(
                        IC::isolate(this as *const IC),
                        keyed_access_store_mode::kInBounds,
                    )),
                );
                IC::TraceIC(this as *mut IC, c"StoreIC".as_ptr(), DirectHandle_Object::new_Name(name));
            }
            return IC::TypeError(
                this as *mut IC,
                message_template::kNonObjectPropertyStoreWithProperty,
                Handle_Object::new_Name(name),
                Handle_Object::new_JSAny(object),
            );
        }
        JSObject::MakePrototypesFast(
            DirectHandle_Object::new_JSAny(object),
            kStartAtPrototype,
            IC::isolate(this as *const IC),
        );
        rt::local!(key, PropertyKey);
        PropertyKey::ctor_Handle(key, IC::isolate(this as *const IC), name);
        rt::local!(it, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
            it,
            IC::isolate(this as *const IC),
            DirectHandle_JSAny::new_JSAny(object),
            *key,
            if IC::IsAnyDefineOwn(this as *const IC) { LookupIterator::OWN } else { LookupIterator::DEFAULT },
        );
        if Name::IsAnyPrivate(name.op_arrow().op_arrow()) {
            if Name::IsAnyPrivateName(name.op_arrow().op_arrow()) {
                let can_store = JSReceiver::CheckPrivateNameStore(it, IC::IsDefineKeyedOwnIC(this as *const IC));
                if can_store.IsEmpty() {
                    return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
                }
                if !Maybe_bool::FromJust_const(&raw const can_store) {
                    return MaybeDirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                        Isolate::factory(IC::isolate(this as *const IC)) as *mut FactoryBase_Factory,
                    ));
                }
                // Restart the lookup iterator updated by CheckPrivateNameStore() for
                // UpdateCaches() to handle access checks.
                if use_ic && IsAccessCheckNeeded(object.op_deref().base) {
                    LookupIterator::Restart(it);
                }
            }
            // IC handling of private fields/symbols stores on JSProxy is not
            // supported.
            if IsJSProxy(object.op_deref().base) {
                use_ic = false;
            }
        }
        // For IsAnyDefineOwn(), we can't simply do CreateDataProperty below
        // because we need to check the attributes before UpdateCaches updates
        // the state of the LookupIterator.
        let original_state = LookupIterator::state(it);
        // We'll defer the check for JSProxy and objects with named interceptors,
        // because the defineProperty traps need to be called first if they are
        // present. We can also skip this for private names since they are not
        // bound by configurability or extensibility checks, and errors would've
        // been thrown if the private field already exists in the object.
        if IC::IsAnyDefineOwn(this as *const IC)
            && !Name::IsAnyPrivateName(name.op_arrow().op_arrow())
            && IsJSObject(object.op_deref().base)
            && !JSObject::HasNamedInterceptor(
                Cast_JSObject_JSAny_Handle(object, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow(),
            )
        {
            let can_define = JSObject::CheckIfCanDefineAsConfigurable(
                IC::isolate(this as *const IC),
                it,
                value,
                Nothing_ShouldThrow(),
            );
            if can_define.IsEmpty() {
                return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
            }
            if !Maybe_bool::FromJust_const(&raw const can_define) {
                return MaybeDirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                    Isolate::factory(IC::isolate(this as *const IC)) as *mut FactoryBase_Factory,
                ));
            }
            // Restart the lookup iterator updated by CheckIfCanDefineAsConfigurable()
            // for UpdateCaches() to handle access checks.
            if use_ic && IsAccessCheckNeeded(object.op_deref().base) {
                LookupIterator::Restart(it);
            }
        }
        if use_ic {
            Self::UpdateCaches(this, it, value, store_origin);
        } else if IC::state(this as *const IC) == inline_cache_state::NO_FEEDBACK {
            // Tracing IC Stats for No Feedback State.
            if IC::IsStoreGlobalIC(this as *const IC) {
                IC::TraceIC(this as *mut IC, c"StoreGlobalIC".as_ptr(), DirectHandle_Object::new_Name(name));
            } else {
                IC::TraceIC(this as *mut IC, c"StoreIC".as_ptr(), DirectHandle_Object::new_Name(name));
            }
        }
        // TODO(v8:12548): refactor DefinedNamedOwnIC and SetNamedIC as subclasses
        // of StoreIC so their logic doesn't get mixed here.
        // https://tc39.es/ecma262/#sec-definefield
        // https://tc39.es/ecma262/#sec-runtime-semantics-propertydefinitionevaluation
        // IsAnyDefineOwn() can be true when this method is reused by KeyedStoreIC.
        if IC::IsAnyDefineOwn(this as *const IC) {
            if Name::IsAnyPrivateName(name.op_arrow().op_arrow()) {
                if JSReceiver::AddPrivateField(it, value, Nothing_ShouldThrow()).IsEmpty() {
                    return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
                }
            } else if DefineOwnDataProperty(
                it,
                original_state,
                Cast_JSAny_Object_DirectHandle(value, SourceLocation::CurrentIfDebug()),
                Nothing_ShouldThrow(),
                store_origin,
            )
            .IsEmpty()
            {
                return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
            }
        } else if Object::SetProperty(it, value, store_origin, Nothing_ShouldThrow()).IsEmpty() {
            return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        MaybeDirectHandle_Object::new_Object_DirectHandle_Object(value)
    }

    pub unsafe fn UpdateCaches(
        this: *mut Self,
        lookup: *mut LookupIterator,
        value: DirectHandle_Object,
        store_origin: StoreOrigin,
    ) {
        let mut handler = MaybeObjectHandle::new();
        if LookupIterator::IsElement(lookup)
            && !IC::IsAnyDefineOwn(this as *const IC)
            && IsJSObject(LookupIterator::GetReceiver(lookup).op_deref().base)
            && MayHaveTypedArrayInPrototypeChain(
                IC::isolate(this as *const IC),
                Cast_JSObject_JSAny_DirectHandle(LookupIterator::GetReceiver(lookup), SourceLocation::CurrentIfDebug()),
            )
        {
            // Make sure we don't handle this in IC if there's any JSTypedArray in
            // the {receiver}'s prototype chain, since that prototype is going to
            // swallow all stores that are out-of-bounds for said prototype, and we
            // just let the runtime deal with the complexity of this.
            IC::set_slow_stub_reason(this as *mut IC, c"typed array in the prototype chain".as_ptr());
            handler = MaybeObjectHandle::new_Handle_Object(Handle_Object::new_Smi(
                StoreHandler::StoreSlow_Isolate_ptr(IC::isolate(this as *const IC), keyed_access_store_mode::kInBounds),
            ));
        } else if Self::LookupForWrite(this, lookup, value, store_origin) {
            if IC::IsStoreGlobalIC(this as *const IC) {
                if LookupIterator::state(lookup) == LookupIterator::DATA
                    && LookupIterator::GetReceiver(lookup)
                        .is_identical_to_Object(LookupIterator::GetHolder_Object(lookup))
                {
                    // Now update the cell in the feedback vector.
                    FeedbackNexus::ConfigurePropertyCellMode(
                        IC::nexus(this as *mut IC),
                        LookupIterator::GetPropertyCell(lookup),
                    );
                    IC::TraceIC(
                        this as *mut IC,
                        c"StoreGlobalIC".as_ptr(),
                        DirectHandle_Object::new_Name_DirectHandle_Name(LookupIterator::GetName(lookup)),
                    );
                    return;
                }
                // See comment in LoadIC::UpdateCaches: own DATA properties above use
                // PropertyCell on the JSGlobalObject directly, whereas other handlers
                // (e.g. prototype accessors) substitute global_proxy as the receiver,
                // which may have been rebound to a cross-origin context upon detachment.
                if JSGlobalObject::IsDetached(
                    Cast_JSGlobalObject_JSAny_Tagged(
                        LookupIterator::GetReceiver(lookup).op_deref(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                ) {
                    IC::set_slow_stub_reason(this as *mut IC, c"detached global object".as_ptr());
                    IC::SetCache(
                        this as *mut IC,
                        LookupIterator::GetName(lookup),
                        Handle_Object::new_Smi(StoreHandler::StoreSlow_Isolate_ptr(
                            IC::isolate(this as *const IC),
                            keyed_access_store_mode::kInBounds,
                        )),
                    );
                    IC::TraceIC(
                        this as *mut IC,
                        c"StoreGlobalIC".as_ptr(),
                        DirectHandle_Object::new_Name_DirectHandle_Name(LookupIterator::GetName(lookup)),
                    );
                    return;
                }
            }
            handler = Self::ComputeHandler(this, lookup);
        } else {
            IC::set_slow_stub_reason(this as *mut IC, c"LookupForWrite said 'false'".as_ptr());
            handler = MaybeObjectHandle::new_Handle_Object(Handle_Object::new_Smi(
                StoreHandler::StoreSlow_Isolate_ptr(IC::isolate(this as *const IC), keyed_access_store_mode::kInBounds),
            ));
        }
        // Can't use {lookup->name()} because the LookupIterator might be in
        // "elements" mode for keys that are strings representing integers above
        // JSArray::kMaxIndex.
        IC::SetCache_MaybeObjectHandle_ref(this as *mut IC, LookupIterator::GetName(lookup), &raw const handler);
        IC::TraceIC(
            this as *mut IC,
            c"StoreIC".as_ptr(),
            DirectHandle_Object::new_Name_DirectHandle_Name(LookupIterator::GetName(lookup)),
        );
    }

    pub unsafe fn ComputeHandler(this: *mut Self, lookup: *mut LookupIterator) -> MaybeObjectHandle {
        match LookupIterator::state(lookup) {
            LookupIterator::TRANSITION => {
                let store_target = LookupIterator::GetStoreTarget_JSObject(lookup);
                if IsJSGlobalObject_Tagged_HeapObject(store_target.op_deref().base) {
                    if IC::IsDefineKeyedOwnIC(this as *const IC) {
                        return MaybeObjectHandle::new_Handle_Object(Handle_Object::new_Smi(
                            StoreHandler::StoreSlow_Isolate_ptr(
                                IC::isolate(this as *const IC),
                                keyed_access_store_mode::kInBounds,
                            ),
                        ));
                    }
                    let smi_handler = StoreHandler::StoreGlobalProxy(IC::isolate(this as *const IC));
                    let handler = StoreHandler::StoreThroughPrototype(
                        IC::isolate(this as *const IC),
                        DirectHandle_Map::new_Map(IC::lookup_start_object_map(this as *mut IC)),
                        DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(store_target),
                        smi_handler.op_deref(),
                        MaybeObjectDirectHandle::Weak(DirectHandle_Object::new_PropertyCell_DirectHandle_PropertyCell(
                            LookupIterator::transition_cell(lookup),
                        )),
                        MaybeObjectDirectHandle::new(),
                    );
                    return MaybeObjectHandle::new_Handle_Object(handler);
                }
                if IC::IsAnyDefineOwn(this as *const IC) {
                    return StoreHandler::StoreOwnTransition(
                        IC::isolate(this as *const IC),
                        indirect_handle_Map(LookupIterator::transition_map(lookup), IC::isolate(this as *const IC)),
                    );
                }
                return StoreHandler::StoreTransition(
                    IC::isolate(this as *const IC),
                    indirect_handle_Map(LookupIterator::transition_map(lookup), IC::isolate(this as *const IC)),
                );
            }
            LookupIterator::INTERCEPTOR => {
                let holder = LookupIterator::GetHolder_JSObject(lookup);
                let info = DirectHandle_InterceptorInfo::new_Tagged_InterceptorInfo(
                    JSObject::GetNamedInterceptor(holder.op_arrow().op_arrow().op_arrow()),
                    IC::isolate(this as *const IC),
                );
                if LookupIterator::HolderIsReceiverOrHiddenPrototype(lookup) {
                    // TODO(ishell): make store global ic kind reliable, currently it is
                    // not if the feedback vector is not available.
                    if IC::IsStoreGlobalIC(this as *const IC)
                        && GetShouldThrow(IC::isolate(this as *const IC), Nothing_ShouldThrow()) == kThrowOnError
                    {
                        // This is a contextual store to an interceptor object. Use slow
                        // handler because before calling the setter callback we need to
                        // check whether the property exists. See
                        // https://tc39.es/ecma262/#sec-object-environment-records-setmutablebinding-n-v-s
                        let smi_handler = StoreHandler::StoreSlow_Isolate_ptr(
                            IC::isolate(this as *const IC),
                            keyed_access_store_mode::kInBounds,
                        );
                        return MaybeObjectHandle::new_Handle_Object(Handle_Object::new_Smi(smi_handler));
                    }
                    if InterceptorInfo::has_setter(info.op_arrow().op_arrow().op_arrow())
                        && !IC::IsAnyDefineOwn(this as *const IC)
                    {
                        if InterceptorInfo::non_masking(info.op_arrow().op_arrow().op_arrow()) {}
                        // We use complex data handler in order to cache the holder and
                        // interceptor info while also being able to use validity cell
                        // guarding against prototype chain modifications necessary for
                        // non-masking interceptors.
                        let handler = StoreHandler::StoreInterceptorHolderIsReceiver(
                            IC::isolate(this as *const IC),
                            DirectHandle_Map::new_Map(IC::lookup_start_object_map(this as *mut IC)),
                            info,
                        );
                        return MaybeObjectHandle::new_Handle_Object(Handle_Object::new_StoreHandler(handler));
                    }
                    let smi_handler = StoreHandler::StoreSlow_Isolate_ptr(
                        IC::isolate(this as *const IC),
                        keyed_access_store_mode::kInBounds,
                    );
                    return MaybeObjectHandle::new_Handle_Object(Handle_Object::new_Smi(smi_handler));
                }
                let holder_for_api = DirectHandle_JSObject::new_Tagged_JSObject(
                    LookupIterator::GetHolderForApi(lookup),
                    IC::isolate(this as *const IC),
                );
                let smi_handler = StoreHandler::StoreSlow(keyed_access_store_mode::kInBounds);
                let handler = StoreHandler::StoreThroughPrototype(
                    IC::isolate(this as *const IC),
                    DirectHandle_Map::new_Map(IC::lookup_start_object_map(this as *mut IC)),
                    DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(holder_for_api),
                    smi_handler,
                    MaybeObjectDirectHandle::new(),
                    MaybeObjectDirectHandle::new(),
                );
                return MaybeObjectHandle::new_Handle_Object(handler);
            }
            LookupIterator::ACCESSOR => {
                // This is currently guaranteed by checks in StoreIC::Store.
                let receiver = Cast_JSReceiver_JSAny_DirectHandle(
                    LookupIterator::GetReceiver(lookup),
                    SourceLocation::CurrentIfDebug(),
                );
                let holder = indirect_handle_JSObject_Isolate_ptr(
                    LookupIterator::GetHolder_JSObject(lookup),
                    IC::isolate(this as *const IC),
                );
                if IC::IsAnyDefineOwn(this as *const IC) {
                    IC::set_slow_stub_reason(this as *mut IC, c"define own with existing accessor".as_ptr());
                    return MaybeObjectHandle::new_Handle_Object(Handle_Object::new_Smi(
                        StoreHandler::StoreSlow_Isolate_ptr(
                            IC::isolate(this as *const IC),
                            keyed_access_store_mode::kInBounds,
                        ),
                    ));
                }
                if !JSReceiver::HasFastProperties(holder.op_arrow().op_arrow() as *const JSReceiver) {
                    IC::set_slow_stub_reason(this as *mut IC, c"accessor on slow map".as_ptr());
                    return MaybeObjectHandle::new_Handle_Object(Handle_Object::new_Smi(
                        StoreHandler::StoreSlow_Isolate_ptr(
                            IC::isolate(this as *const IC),
                            keyed_access_store_mode::kInBounds,
                        ),
                    ));
                }
                let accessors = LookupIterator::GetAccessors(lookup);
                if IsAccessorInfo(accessors.op_deref()) {
                    let info = Cast_AccessorInfo_Object_DirectHandle(accessors, SourceLocation::CurrentIfDebug());
                    if !AccessorInfo::has_setter(info.op_arrow().op_arrow().op_arrow(), IC::isolate(this as *const IC))
                    {
                        IC::set_slow_stub_reason(this as *mut IC, c"setter == kNullAddress".as_ptr());
                        return MaybeObjectHandle::new_Handle_Object(Handle_Object::new_Smi(
                            StoreHandler::StoreSlow_Isolate_ptr(
                                IC::isolate(this as *const IC),
                                keyed_access_store_mode::kInBounds,
                            ),
                        ));
                    }
                    if !LookupIterator::HolderIsReceiverOrHiddenPrototype(lookup) {
                        IC::set_slow_stub_reason(this as *mut IC, c"native data property in prototype chain".as_ptr());
                        return MaybeObjectHandle::new_Handle_Object(Handle_Object::new_Smi(
                            StoreHandler::StoreSlow_Isolate_ptr(
                                IC::isolate(this as *const IC),
                                keyed_access_store_mode::kInBounds,
                            ),
                        ));
                    }
                    let smi_handler = StoreHandler::StoreNativeDataProperty(
                        IC::isolate(this as *const IC),
                        LookupIterator::GetAccessorIndex(lookup),
                    );
                    if receiver.is_identical_to_JSObject(holder) {
                        return MaybeObjectHandle::new_Handle_Object(Handle_Object::new_Smi(smi_handler));
                    }
                    return MaybeObjectHandle::new_Handle_Object(StoreHandler::StoreThroughPrototype(
                        IC::isolate(this as *const IC),
                        DirectHandle_Map::new_Map(IC::lookup_start_object_map(this as *mut IC)),
                        DirectHandle_JSReceiver::new_JSObject(holder),
                        smi_handler.op_deref(),
                        MaybeObjectDirectHandle::new(),
                        MaybeObjectDirectHandle::new(),
                    ));
                } else if IsAccessorPair(accessors.op_deref()) {
                    let accessor_pair =
                        Cast_AccessorPair_Object_DirectHandle(accessors, SourceLocation::CurrentIfDebug());
                    let setter = Handle_Object::new_Tagged_Object_Isolate_ptr(
                        AccessorPair::setter(accessor_pair.op_arrow().op_arrow().op_arrow()),
                        IC::isolate(this as *const IC),
                    );
                    if !IsCallableJSFunction(setter.op_deref()) && !IsFunctionTemplateInfo(setter.op_deref()) {
                        IC::set_slow_stub_reason(this as *mut IC, c"setter not a function".as_ptr());
                        return MaybeObjectHandle::new_Handle_Object(Handle_Object::new_Smi(
                            StoreHandler::StoreSlow_Isolate_ptr(
                                IC::isolate(this as *const IC),
                                keyed_access_store_mode::kInBounds,
                            ),
                        ));
                    }
                    if (IsFunctionTemplateInfo(setter.op_deref())
                        && FunctionTemplateInfo::BreakAtEntry(
                            Cast_0593(setter.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                            IC::isolate(this as *const IC),
                        ))
                        || (IsJSFunction(setter.op_deref())
                            && SharedFunctionInfo::BreakAtEntry(
                                JSFunction::shared(
                                    Cast_JSFunction_Object_Tagged(setter.op_deref(), SourceLocation::CurrentIfDebug())
                                        .op_arrow(),
                                )
                                .op_arrow(),
                                IC::isolate(this as *const IC),
                            ))
                    {
                        return MaybeObjectHandle::new_Handle_Object(Handle_Object::new_Smi(
                            StoreHandler::StoreSlow_Isolate_ptr(
                                IC::isolate(this as *const IC),
                                keyed_access_store_mode::kInBounds,
                            ),
                        ));
                    }
                    rt::local!(call_optimization, CallOptimization);
                    CallOptimization::ctor_Isolate(call_optimization, IC::isolate(this as *const IC), setter);
                    if CallOptimization::is_simple_api_call(call_optimization) {
                        let mut holder_lookup: CallOptimization_HolderLookup = 0;
                        let api_holder =
                            DirectHandle_JSObject::new_JSObject(CallOptimization::LookupHolderOfExpectedType_Isolate(
                                call_optimization,
                                IC::isolate(this as *const IC),
                                DirectHandle_Map::new_Map(IC::lookup_start_object_map(this as *mut IC)),
                                &raw mut holder_lookup,
                            ));
                        if CallOptimization::IsCompatibleReceiverMap(
                            call_optimization,
                            api_holder,
                            holder,
                            holder_lookup,
                        ) {
                            let smi_handler = StoreHandler::StoreApiSetter(IC::isolate(this as *const IC));
                            let accessor_context = GetAccessorContext(
                                call_optimization,
                                HeapObject::map(&raw const (*holder.op_arrow().op_arrow()).base.base),
                                IC::isolate(this as *const IC),
                            );
                            return MaybeObjectHandle::new_Handle_Object(StoreHandler::StoreThroughPrototype(
                                IC::isolate(this as *const IC),
                                DirectHandle_Map::new_Map(IC::lookup_start_object_map(this as *mut IC)),
                                DirectHandle_JSReceiver::new_JSObject(holder),
                                smi_handler.op_deref(),
                                MaybeObjectDirectHandle::Weak(DirectHandle_Object::new_FunctionTemplateInfo(
                                    CallOptimization::api_call_info(call_optimization),
                                )),
                                MaybeObjectDirectHandle::Weak(DirectHandle_Object::new_NativeContext(accessor_context)),
                            ));
                        }
                        IC::set_slow_stub_reason(this as *mut IC, c"incompatible receiver".as_ptr());
                        return MaybeObjectHandle::new_Handle_Object(Handle_Object::new_Smi(
                            StoreHandler::StoreSlow_Isolate_ptr(
                                IC::isolate(this as *const IC),
                                keyed_access_store_mode::kInBounds,
                            ),
                        ));
                    } else if IsFunctionTemplateInfo(setter.op_deref()) {
                        IC::set_slow_stub_reason(this as *mut IC, c"setter non-simple template".as_ptr());
                        return MaybeObjectHandle::new_Handle_Object(Handle_Object::new_Smi(
                            StoreHandler::StoreSlow_Isolate_ptr(
                                IC::isolate(this as *const IC),
                                keyed_access_store_mode::kInBounds,
                            ),
                        ));
                    }
                    if receiver.is_identical_to_JSObject(holder) {
                        return MaybeObjectHandle::Weak(Handle_Object::new_AccessorPair(indirect_handle_AccessorPair(
                            accessor_pair,
                            IC::isolate(this as *const IC),
                        )));
                    }
                    return MaybeObjectHandle::new_Handle_Object(StoreHandler::StoreThroughPrototype(
                        IC::isolate(this as *const IC),
                        DirectHandle_Map::new_Map(IC::lookup_start_object_map(this as *mut IC)),
                        DirectHandle_JSReceiver::new_JSObject(holder),
                        StoreHandler::StoreAccessorFromPrototype(IC::isolate(this as *const IC)).op_deref(),
                        MaybeObjectDirectHandle::Weak(DirectHandle_Object::new_Object(setter)),
                        MaybeObjectDirectHandle::new(),
                    ));
                }
                return MaybeObjectHandle::new_Handle_Object(Handle_Object::new_Smi(
                    StoreHandler::StoreSlow_Isolate_ptr(
                        IC::isolate(this as *const IC),
                        keyed_access_store_mode::kInBounds,
                    ),
                ));
            }
            LookupIterator::DATA => {
                // This is currently guaranteed by checks in StoreIC::Store.
                let receiver = Cast_JSObject_JSAny_DirectHandle(
                    LookupIterator::GetReceiver(lookup),
                    SourceLocation::CurrentIfDebug(),
                );
                let holder = LookupIterator::GetHolder_JSObject(lookup);
                // -------------- Elements (for TypedArrays) -------------
                if LookupIterator::IsElement_Tagged_JSReceiver(
                    lookup,
                    Tagged_JSReceiver::new_JSObject(holder.op_deref()),
                ) {
                    return MaybeObjectHandle::new_Handle_Object(Handle_Object::new_Smi(
                        StoreHandler::StoreSlow_Isolate_ptr(
                            IC::isolate(this as *const IC),
                            keyed_access_store_mode::kInBounds,
                        ),
                    ));
                }
                if LookupIterator::is_dictionary_holder(lookup) {
                    if IsJSGlobalObject_Tagged_HeapObject(holder.op_deref().base) {
                        if IC::IsAnyDefineOwn(this as *const IC) {
                            return MaybeObjectHandle::new_Handle_Object(Handle_Object::new_Smi(
                                StoreHandler::StoreSlow_Isolate_ptr(
                                    IC::isolate(this as *const IC),
                                    keyed_access_store_mode::kInBounds,
                                ),
                            ));
                        }
                        let smi_handler = StoreHandler::StoreGlobalProxy(IC::isolate(this as *const IC));
                        let handler = StoreHandler::StoreThroughPrototype(
                            IC::isolate(this as *const IC),
                            DirectHandle_Map::new_Map(IC::lookup_start_object_map(this as *mut IC)),
                            DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(holder),
                            smi_handler.op_deref(),
                            MaybeObjectDirectHandle::Weak(
                                DirectHandle_Object::new_PropertyCell_DirectHandle_PropertyCell(
                                    LookupIterator::GetPropertyCell(lookup),
                                ),
                            ),
                            MaybeObjectDirectHandle::new(),
                        );
                        return MaybeObjectHandle::new_Handle_Object(handler);
                    }
                    let handler = StoreHandler::StoreNormal(IC::isolate(this as *const IC));
                    return MaybeObjectHandle::new_Handle_Object(Handle_Object::new_Smi(handler));
                }
                // -------------- Fields --------------
                if LookupIterator::property_details(lookup).location() == property_location::kField {
                    let descriptor = LookupIterator::GetFieldDescriptorIndex(lookup);
                    let index = LookupIterator::GetFieldIndex(lookup);
                    return MaybeObjectHandle::new_Handle_Object(Handle_Object::new_Smi(
                        StoreHandler::StoreField_InternalIndex(
                            IC::isolate(this as *const IC),
                            descriptor,
                            index,
                            LookupIterator::constness(lookup),
                            LookupIterator::representation(lookup),
                        ),
                    ));
                }
                IC::set_slow_stub_reason(this as *mut IC, c"constant property".as_ptr());
                return MaybeObjectHandle::new_Handle_Object(Handle_Object::new_Smi(
                    StoreHandler::StoreSlow_Isolate_ptr(
                        IC::isolate(this as *const IC),
                        keyed_access_store_mode::kInBounds,
                    ),
                ));
            }
            LookupIterator::JSPROXY => {
                let receiver = Cast_JSReceiver_JSAny_DirectHandle(
                    LookupIterator::GetReceiver(lookup),
                    SourceLocation::CurrentIfDebug(),
                );
                let holder = indirect_handle_JSProxy_Isolate_ptr(
                    LookupIterator::GetHolder_JSProxy(lookup),
                    IC::isolate(this as *const IC),
                );
                // IsDefineNamedOwnIC() is true when we are defining public fields on a
                // Proxy. IsDefineKeyedOwnIC() is true when we are defining computed
                // fields in a Proxy. In these cases use the slow stub to invoke the
                // define trap.
                if IC::IsDefineNamedOwnIC(this as *const IC) || IC::IsDefineKeyedOwnIC(this as *const IC) {
                    return MaybeObjectHandle::new_Handle_Object(Handle_Object::new_Smi(
                        StoreHandler::StoreSlow_Isolate_ptr(
                            IC::isolate(this as *const IC),
                            keyed_access_store_mode::kInBounds,
                        ),
                    ));
                }
                return MaybeObjectHandle::new_Handle_Object(
                    StoreHandler::StoreProxy_Isolate_ptr_DirectHandle_Map_Handle_JSProxy_Dir(
                        IC::isolate(this as *const IC),
                        DirectHandle_Map::new_Map(IC::lookup_start_object_map(this as *mut IC)),
                        holder,
                        receiver,
                    ),
                );
            }
            LookupIterator::MODULE_NAMESPACE
            | LookupIterator::TYPED_ARRAY_INDEX_NOT_FOUND
            | LookupIterator::ACCESS_CHECK
            | LookupIterator::NOT_FOUND
            | LookupIterator::WASM_OBJECT
            | LookupIterator::STRING_LOOKUP_START_OBJECT => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        MaybeObjectHandle::new()
    }
}

impl KeyedStoreIC {
    pub unsafe fn UpdateStoreElement(
        this: *mut Self,
        receiver_map: Handle_Map,
        mut store_mode: KeyedAccessStoreMode,
        new_receiver_map: Handle_Map,
    ) {
        if !IC::CanUpdateElementIC(this as *const IC) {
            return;
        }
        rt::local!(target_maps_and_handlers, MapsAndHandlers);
        MapsAndHandlers::ctor(target_maps_and_handlers, IC::isolate(this as *const IC));
        let _target_maps_and_handlers = rt::guard(target_maps_and_handlers);
        {
            rt::temp!(t_1, __Cr_function_fn_c0c0a);
            FeedbackNexus::ExtractMapsAndHandlers(IC::nexus(this as *mut IC), target_maps_and_handlers, {
                __Cr_function_fn_c0c0a::ctor_Lambda_void(
                    t_1.p(),
                    KeyedStoreIC_UpdateStoreElement_Lambda { this_: this },
                );
                t_1.live()
            })
        };
        if MapsAndHandlers::empty(target_maps_and_handlers) {
            let mut monomorphic_map = DirectHandle_Map::new_Map(receiver_map);
            // If we transitioned to a map that is a more general map than incoming
            // then use the new map.
            if IC::IsTransitionOfMonomorphicTarget(
                this as *mut IC,
                receiver_map.op_deref(),
                new_receiver_map.op_deref(),
            ) {
                monomorphic_map = DirectHandle_Map::new_Map(new_receiver_map);
            }
            let handler = DirectHandle_Object::new_Object(Self::StoreElementHandler(
                this,
                monomorphic_map,
                store_mode,
                MaybeDirectHandle_Union_Smi_Cell::new_NullMaybeHandleType(kNullMaybeHandle),
            ));
            IC::ConfigureVectorState_DirectHandle_Name_DirectHandle_Map_DirectHandle(
                this as *mut IC,
                DirectHandle_Name::new(),
                monomorphic_map,
                handler,
            );
            return;
        }
        let range_1 = MapsAndHandlers::maps(target_maps_and_handlers);
        for map in rt::values(range_1.begin(), range_1.end()) {
            if !map.is_null()
                && Map::instance_type(map.op_arrow().op_arrow().op_arrow()) == instance_types::JS_PRIMITIVE_WRAPPER_TYPE
            {
                IC::set_slow_stub_reason(this as *mut IC, c"JSPrimitiveWrapper".as_ptr());
                return;
            }
        }
        // There are several special cases where an IC that is MONOMORPHIC can still
        // transition to a different IC that handles a superset of the original IC.
        // Handle those here if the receiver map hasn't changed or it has transitioned
        // to a more general kind.
        let old_store_mode = Self::GetKeyedAccessStoreMode(this);
        let previous_receiver_map = *MapsAndHandlers::maps(target_maps_and_handlers).op_index(0);
        if IC::state(this as *const IC) == inline_cache_state::MONOMORPHIC {
            let transitioned_receiver_map = DirectHandle_Map::new_Map(new_receiver_map);
            if IC::IsTransitionOfMonomorphicTarget(
                this as *mut IC,
                previous_receiver_map.op_deref(),
                transitioned_receiver_map.op_deref(),
            ) {
                // If the "old" and "new" maps are in the same elements map family, or
                // if they at least come from the same origin for a transitioning store,
                // stay MONOMORPHIC and use the map for the most generic ElementsKind.
                let handler = DirectHandle_Object::new_Object(Self::StoreElementHandler(
                    this,
                    transitioned_receiver_map,
                    store_mode,
                    MaybeDirectHandle_Union_Smi_Cell::new_NullMaybeHandleType(kNullMaybeHandle),
                ));
                IC::ConfigureVectorState_DirectHandle_Name_DirectHandle_Map_DirectHandle(
                    this as *mut IC,
                    DirectHandle_Name::new(),
                    transitioned_receiver_map,
                    handler,
                );
                return;
            }
            // If there is no transition and if we have seen the same map earlier and
            // there is only a change in the store_mode we can still stay monomorphic.
            if receiver_map.base.is_identical_to_Map(previous_receiver_map)
                && new_receiver_map.base.is_identical_to(receiver_map.base)
                && StoreModeIsInBounds(old_store_mode)
                && !StoreModeIsInBounds(store_mode)
            {
                if IsJSArrayMap(receiver_map.op_deref()) && JSArray::MayHaveReadOnlyLength(receiver_map.op_deref()) {
                    IC::set_slow_stub_reason(
                        this as *mut IC,
                        c"can't generalize store mode (potentially read-only length)".as_ptr(),
                    );
                    return;
                }
                // A "normal" IC that handles stores can switch to a version that can
                // grow at the end of the array, handle OOB accesses or copy COW arrays
                // and still stay MONOMORPHIC.
                let handler = DirectHandle_Object::new_Object(Self::StoreElementHandler(
                    this,
                    DirectHandle_Map::new_Map(receiver_map),
                    store_mode,
                    MaybeDirectHandle_Union_Smi_Cell::new_NullMaybeHandleType(kNullMaybeHandle),
                ));
                IC::ConfigureVectorState_DirectHandle_Name_DirectHandle_Map_DirectHandle(
                    this as *mut IC,
                    DirectHandle_Name::new(),
                    DirectHandle_Map::new_Map(receiver_map),
                    handler,
                );
                return;
            }
        }
        let mut map_added = AddOneReceiverMapIfMissing(target_maps_and_handlers, receiver_map);
        if IC::IsTransitionOfMonomorphicTarget(this as *mut IC, receiver_map.op_deref(), new_receiver_map.op_deref()) {
            map_added |= AddOneReceiverMapIfMissing(target_maps_and_handlers, new_receiver_map);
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
            > (*v8_flags.p()).max_valid_polymorphic_map_count.to_i32()
        {
            return;
        }
        // Make sure all polymorphic handlers have the same store mode, otherwise the
        // megamorphic stub must be used.
        if !StoreModeIsInBounds(old_store_mode) {
            if StoreModeIsInBounds(store_mode) {
                store_mode = old_store_mode;
            } else if store_mode != old_store_mode {
                IC::set_slow_stub_reason(this as *mut IC, c"store mode mismatch".as_ptr());
                return;
            }
        }
        // If the store mode isn't the standard mode, make sure that all polymorphic
        // receivers are either external arrays, or all "normal" arrays with writable
        // length. Otherwise, use the megamorphic stub.
        if !StoreModeIsInBounds(store_mode) {
            let mut external_arrays: usize = 0;
            let range_2 = MapsAndHandlers::maps(target_maps_and_handlers);
            for map in rt::values(range_2.begin(), range_2.end()) {
                if IsJSArrayMap(map.op_deref()) && JSArray::MayHaveReadOnlyLength(map.op_deref()) {
                    IC::set_slow_stub_reason(
                        this as *mut IC,
                        c"unsupported combination of arrays (potentially read-only length)".as_ptr(),
                    );
                    return;
                } else if Map::has_typed_array_or_rab_gsab_typed_array_elements(map.op_arrow().op_arrow().op_arrow()) {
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
        Self::StoreElementPolymorphicHandlers(this, target_maps_and_handlers, store_mode);
        if MapsAndHandlers::empty(target_maps_and_handlers) {
            let handler = DirectHandle_Object::new_Object(Self::StoreElementHandler(
                this,
                DirectHandle_Map::new_Map(receiver_map),
                store_mode,
                MaybeDirectHandle_Union_Smi_Cell::new_NullMaybeHandleType(kNullMaybeHandle),
            ));
            IC::ConfigureVectorState_DirectHandle_Name_DirectHandle_Map_DirectHandle(
                this as *mut IC,
                DirectHandle_Name::new(),
                DirectHandle_Map::new_Map(receiver_map),
                handler,
            );
        } else if MapsAndHandlers::size(target_maps_and_handlers) == 1 {
            let mut parts = MapsAndHandlers::op_index(target_maps_and_handlers, 0);
            let map: *mut DirectHandle_Map = get_0_55cd(&raw mut parts);
            let handler: *mut MaybeObjectDirectHandle = get_1_54c7(&raw mut parts);
            IC::ConfigureVectorState_DirectHandle_Name_DirectHandle_Map_MaybeObjectD(
                this as *mut IC,
                DirectHandle_Name::new(),
                *map,
                handler,
            );
        } else {
            IC::ConfigureVectorState_DirectHandle_Name_MapsAndHandlers_ref(
                this as *mut IC,
                DirectHandle_Name::new(),
                target_maps_and_handlers,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyedStoreIC_UpdateStoreElement_Lambda {
    pub this_: *mut KeyedStoreIC,
}

impl KeyedStoreIC_UpdateStoreElement_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, map: Handle_Map) -> MaybeHandle_Map {
        Map::TryUpdate(IC::isolate((*this).this_ as *const IC), map)
    }
}

impl KeyedStoreIC {
    pub unsafe fn StoreElementHandler(
        this: *mut Self,
        receiver_map: DirectHandle_Map,
        store_mode: KeyedAccessStoreMode,
        prev_validity_cell: MaybeDirectHandle_Union_Smi_Cell,
    ) -> Handle_Object {
        if !IsJSObjectMap(receiver_map.op_deref())
            || Map::is_access_check_needed(receiver_map.op_arrow().op_arrow().op_arrow())
            || Map::has_indexed_interceptor(receiver_map.op_arrow().op_arrow().op_arrow())
            || Map::IsMapInArrayPrototypeChain(
                receiver_map.op_arrow().op_arrow().op_arrow(),
                IC::isolate(this as *const IC),
            )
        {
            // DefineKeyedOwnIC, which is used to define computed fields in instances,
            // should handled by the slow stub below instead of the proxy stub.
            if IsJSProxyMap(receiver_map.op_deref()) && !IC::IsDefineKeyedOwnIC(this as *const IC) {
                return Handle_Object::new_Smi(StoreHandler::StoreProxy_Isolate_ptr(IC::isolate(this as *const IC)));
            }
            if IsAnyWasmObjectMap(receiver_map.op_deref()) {
                IC::set_slow_stub_reason(this as *mut IC, c"wasm object".as_ptr());
            }
            return Handle_Object::new_Smi(StoreHandler::StoreSlow_Isolate_ptr(
                IC::isolate(this as *const IC),
                store_mode,
            ));
        }
        // TODO(ishell): move to StoreHandler::StoreElement().
        let mut code = Handle_Code::new();
        if Map::has_sloppy_arguments_elements(receiver_map.op_arrow().op_arrow().op_arrow()) {
            code = StoreHandler::StoreSloppyArgumentsBuiltin(IC::isolate(this as *const IC), store_mode);
        } else if Map::has_fast_elements(receiver_map.op_arrow().op_arrow().op_arrow())
            || Map::has_sealed_elements(receiver_map.op_arrow().op_arrow().op_arrow())
            || Map::has_nonextensible_elements(receiver_map.op_arrow().op_arrow().op_arrow())
            || Map::has_typed_array_or_rab_gsab_typed_array_elements(receiver_map.op_arrow().op_arrow().op_arrow())
        {
            if IsJSArgumentsObjectMap(receiver_map.op_deref())
                && Map::has_fast_packed_elements(receiver_map.op_arrow().op_arrow().op_arrow())
            {
                // Allow fast behaviour for in-bounds stores while making it miss and
                // properly handle the out of bounds store case.
                code = StoreHandler::StoreFastElementBuiltin(
                    IC::isolate(this as *const IC),
                    keyed_access_store_mode::kInBounds,
                );
            } else {
                code = StoreHandler::StoreFastElementBuiltin(IC::isolate(this as *const IC), store_mode);
                if Map::has_typed_array_or_rab_gsab_typed_array_elements(receiver_map.op_arrow().op_arrow().op_arrow())
                {
                    return Handle_Object::new_Code(code);
                }
            }
        } else if IC::IsStoreInArrayLiteralIC(this as *const IC) {
            return Handle_Object::new_Smi(StoreHandler::StoreSlow_Isolate_ptr(
                IC::isolate(this as *const IC),
                store_mode,
            ));
        } else {
            return Handle_Object::new_Smi(StoreHandler::StoreSlow_Isolate_ptr(
                IC::isolate(this as *const IC),
                store_mode,
            ));
        }
        if IC::IsAnyDefineOwn(this as *const IC) || IC::IsStoreInArrayLiteralIC(this as *const IC) {
            return Handle_Object::new_Code(code);
        }
        let mut validity_cell = DirectHandle_Union_Smi_Cell::new();
        if !prev_validity_cell.ToHandle_Union_Smi_Cell(&raw mut validity_cell) {
            validity_cell =
                DirectHandle_Union_Smi_Cell::new_Union_Smi_Cell(Map::GetOrCreatePrototypeChainValidityCell(
                    receiver_map,
                    IC::isolate(this as *const IC),
                    std::ptr::null_mut::<DirectHandle_PrototypeInfo>(),
                ));
        }
        if validity_cell.op_deref().base.base.op_eq_1_usize(Map::kNoValidityCellSentinel.base) {
            // There's no prototype validity cell to check, so we can just use the stub.
            return Handle_Object::new_Code(code);
        }
        let handler = Factory::NewStoreHandler(Isolate::factory(IC::isolate(this as *const IC)), 0);
        DataHandler::set_validity_cell(
            handler.op_arrow().op_arrow() as *mut DataHandler,
            validity_cell.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        DataHandler::set_smi_handler_Tagged_Code(
            handler.op_arrow().op_arrow() as *mut DataHandler,
            code.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        Handle_Object::new_StoreHandler(handler)
    }

    pub unsafe fn StoreElementPolymorphicHandlers(
        this: *mut Self,
        receiver_maps_and_handlers: *mut MapsAndHandlers,
        store_mode: KeyedAccessStoreMode,
    ) {
        let mut receiver_maps = DirectHandleVector_Map::new_Isolate(IC::isolate(this as *const IC));
        let _receiver_maps = rt::guard(&raw mut receiver_maps);
        DirectHandleVector_Map::reserve(&raw mut receiver_maps, MapsAndHandlers::size(receiver_maps_and_handlers));
        let range_1 = MapsAndHandlers::maps(receiver_maps_and_handlers);
        for map in rt::values(range_1.begin(), range_1.end()) {
            DirectHandleVector_Map::push_back(&raw mut receiver_maps, map);
        }
        let mut i: usize = 0;
        while i < MapsAndHandlers::size(receiver_maps_and_handlers) {
            let mut parts = MapsAndHandlers::op_index(receiver_maps_and_handlers, i);
            let receiver_map: *mut DirectHandle_Map = get_0_55cd(&raw mut parts);
            let old_handler: *mut MaybeObjectDirectHandle = get_1_54c7(&raw mut parts);
            let mut handler = DirectHandle_Object::new();
            let mut transition = DirectHandle_Map::new();
            if Map::instance_type((*receiver_map).op_arrow().op_arrow().op_arrow())
                < instance_types::FIRST_JS_RECEIVER_TYPE
                || Map::ShouldCheckForReadOnlyElementsInPrototypeChain(
                    (*receiver_map).op_arrow().op_arrow().op_arrow(),
                    IC::isolate(this as *const IC),
                )
            {
                handler = DirectHandle_Object::new_Smi(StoreHandler::StoreSlow_Isolate_ptr(
                    IC::isolate(this as *const IC),
                    keyed_access_store_mode::kInBounds,
                ));
            } else {
                let tmap = Map::FindElementsKindTransitionedMap(
                    (*receiver_map).op_arrow().op_arrow().op_arrow(),
                    IC::isolate(this as *const IC),
                    span_DirectHandle_Map::new_DirectHandleVector_Map_ref(&raw mut receiver_maps),
                    concurrency_mode::kSynchronous,
                );
                if !tmap.base.is_null() {
                    if Map::is_stable((*receiver_map).op_arrow().op_arrow().op_arrow()) {
                        Map::NotifyLeafMapLayoutChange(
                            (*receiver_map).op_arrow().op_arrow().op_arrow(),
                            IC::isolate(this as *const IC),
                        );
                    }
                    transition = direct_handle_Map(tmap, IC::isolate(this as *const IC));
                }
                let mut validity_cell = MaybeDirectHandle_Union_Smi_Cell::new();
                let mut old_handler_obj = Tagged_HeapObject::new();
                if !(*old_handler).is_null()
                    && (*old_handler)
                        .op_deref()
                        .base
                        .GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut old_handler_obj)
                    && IsDataHandler_Tagged_HeapObject(old_handler_obj)
                {
                    validity_cell = MaybeDirectHandle_Union_Smi_Cell::new_Union_Smi_Cell(direct_handle_Union_Smi_Cell(
                        DataHandler::validity_cell(
                            Cast_DataHandler_HeapObject_Tagged(old_handler_obj, SourceLocation::CurrentIfDebug())
                                .op_arrow(),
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
                    handler = DirectHandle_Object::new_Object(StoreHandler::StoreElementTransition(
                        IC::isolate(this as *const IC),
                        *receiver_map,
                        transition,
                        store_mode,
                        validity_cell,
                    ));
                } else {
                    handler = DirectHandle_Object::new_Object(Self::StoreElementHandler(
                        this,
                        *receiver_map,
                        store_mode,
                        validity_cell,
                    ));
                }
            }
            MapsAndHandlers::set_map(receiver_maps_and_handlers, i, *receiver_map);
            MapsAndHandlers::set_handler(
                receiver_maps_and_handlers,
                i,
                MaybeObjectDirectHandle::new_DirectHandle_Object(handler),
            );
            i = i.wrapping_add(1);
        }
    }
}

pub unsafe fn GetStoreMode(receiver: DirectHandle_JSObject, index: usize) -> KeyedAccessStoreMode {
    let oob_access = IsOutOfBoundsAccess(DirectHandle_Object::new_JSObject_DirectHandle_JSObject(receiver), index);
    // Don't consider this a growing store if the store would send the receiver to
    // dictionary mode.
    let allow_growth: bool = IsJSArray_Tagged_HeapObject(receiver.op_deref().base)
        && oob_access
        && index <= JSArray::kMaxArrayIndex as usize
        && !JSObject::WouldConvertToSlowElements(receiver.op_arrow().op_arrow().op_arrow(), index as u32);
    if allow_growth {
        return keyed_access_store_mode::kGrowAndHandleCOW;
    }
    if Map::has_typed_array_or_rab_gsab_typed_array_elements(
        HeapObject::map(&raw const (*receiver.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
    ) && oob_access
    {
        return keyed_access_store_mode::kIgnoreTypedArrayOOB;
    }
    if FixedArrayBase::IsCowArray(JSObject::elements(receiver.op_arrow().op_arrow().op_arrow()).op_arrow()) {
        keyed_access_store_mode::kHandleCOW
    } else {
        keyed_access_store_mode::kInBounds
    }
}

impl KeyedStoreIC {
    pub unsafe fn Store(
        this: *mut Self,
        object: Handle_JSAny,
        key: Handle_Object,
        value: DirectHandle_Object,
    ) -> MaybeDirectHandle_Object {
        // TODO(verwaest): Let SetProperty do the migration, since storing a property
        // might deprecate the current map again, if value does not fit.
        if MigrateDeprecated(IC::isolate(this as *const IC), DirectHandle_Object::new_JSAny(object)) {
            let mut result = DirectHandle_Object::new();
            if !(if IC::IsDefineKeyedOwnIC(this as *const IC) {
                Runtime::DefineObjectOwnProperty(
                    IC::isolate(this as *const IC),
                    DirectHandle_JSAny::new_JSAny(object),
                    DirectHandle_Object::new_Object(key),
                    value,
                    store_origin::kNamed,
                )
            } else {
                Runtime::SetObjectProperty(
                    IC::isolate(this as *const IC),
                    DirectHandle_JSAny::new_JSAny(object),
                    DirectHandle_Object::new_Object(key),
                    value,
                    store_origin::kMaybeKeyed,
                    Nothing_ShouldThrow(),
                )
            })
            .To_Object(&raw mut result)
            {
                return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
            }
            return MaybeDirectHandle_Object::new_Object_DirectHandle_Object(result);
        }
        let mut store_handle = DirectHandle_Object::new();
        let mut maybe_index: isize = 0;
        let mut maybe_name = Handle_Name::new();
        let key_type = TryConvertKey(key, IC::isolate(this as *const IC), &raw mut maybe_index, &raw mut maybe_name);
        if key_type == kName {
            if !StoreIC::Store(this as *mut StoreIC, object, maybe_name, value, store_origin::kMaybeKeyed)
                .To_Object(&raw mut store_handle)
            {
                return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
            }
            if IC::vector_needs_update(this as *mut IC) {
                if IC::ConfigureVectorState(
                    this as *mut IC,
                    inline_cache_state::MEGAMORPHIC,
                    DirectHandle_Object::new_Object(key),
                ) {
                    IC::set_slow_stub_reason(this as *mut IC, c"unhandled internalized string key".as_ptr());
                    IC::TraceIC(this as *mut IC, c"StoreIC".as_ptr(), DirectHandle_Object::new_Object(key));
                }
            }
            return MaybeDirectHandle_Object::new_Object_DirectHandle_Object(store_handle);
        }
        JSObject::MakePrototypesFast(
            DirectHandle_Object::new_JSAny(object),
            kStartAtPrototype,
            IC::isolate(this as *const IC),
        );
        // TODO(jkummerow): Refactor the condition logic here and below.
        let mut use_ic: bool = IC::state(this as *const IC) != inline_cache_state::NO_FEEDBACK
            && (*v8_flags.p()).use_ic.to_bool()
            && !IsStringWrapper(object.op_deref().base)
            && !IsAccessCheckNeeded(object.op_deref().base)
            && !IsJSGlobalProxy(object.op_deref().base);
        if use_ic && !IsSmi_Tagged_Object(object.op_deref().base) {
            // Don't use ICs for maps of the objects in Array's prototype chain. We
            // expect to be able to trap element sets to objects with those maps in
            // the runtime to enable optimization of element hole access.
            let heap_object = DirectHandle_HeapObject::new_HeapObject(Cast_HeapObject_JSAny_Handle(
                object,
                SourceLocation::CurrentIfDebug(),
            ));
            if Map::IsMapInArrayPrototypeChain(
                HeapObject::map(heap_object.op_arrow().op_arrow().op_arrow()).op_arrow(),
                IC::isolate(this as *const IC),
            ) {
                IC::set_slow_stub_reason(this as *mut IC, c"map in array prototype".as_ptr());
                use_ic = false;
            }
        }
        let mut old_receiver_map = Handle_Map::new();
        let mut is_arguments: bool = false;
        let mut key_is_valid_index: bool = key_type == kIntPtr;
        let mut store_mode: KeyedAccessStoreMode = keyed_access_store_mode::kInBounds;
        if use_ic && IsJSReceiver(object.op_deref().base) && key_is_valid_index {
            let receiver = DirectHandle_JSReceiver::new_JSReceiver(Cast_JSReceiver_JSAny_Handle(
                object,
                SourceLocation::CurrentIfDebug(),
            ));
            old_receiver_map = handle_Map(
                HeapObject::map(receiver.op_arrow().op_arrow().op_arrow() as *const HeapObject),
                IC::isolate(this as *const IC),
            );
            is_arguments = IsJSArgumentsObject_Tagged_HeapObject(receiver.op_deref().base);
            let is_jsobject = IsJSObject_Tagged_HeapObject(receiver.op_deref().base);
            let mut index: usize = 0;
            key_is_valid_index =
                IntPtrKeyToSize(maybe_index, DirectHandle_HeapObject::new_JSReceiver(receiver), &raw mut index);
            if is_jsobject && !is_arguments && key_is_valid_index {
                let receiver_object = DirectHandle_JSObject::new_JSObject(Cast_JSObject_JSAny_Handle(
                    object,
                    SourceLocation::CurrentIfDebug(),
                ));
                store_mode = GetStoreMode(receiver_object, index);
            }
        }
        // TODO(v8:12548): refactor DefineKeyedOwnIC as a subclass of StoreIC
        // so the logic doesn't get mixed here.
        let mut result: MaybeDirectHandle_Object = if IC::IsDefineKeyedOwnIC(this as *const IC) {
            Runtime::DefineObjectOwnProperty(
                IC::isolate(this as *const IC),
                DirectHandle_JSAny::new_JSAny(object),
                DirectHandle_Object::new_Object(key),
                value,
                store_origin::kNamed,
            )
        } else {
            Runtime::SetObjectProperty(
                IC::isolate(this as *const IC),
                DirectHandle_JSAny::new_JSAny(object),
                DirectHandle_Object::new_Object(key),
                value,
                store_origin::kMaybeKeyed,
                Nothing_ShouldThrow(),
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
                } else if IsJSArray(object.op_deref().base)
                    && StoreModeCanGrow(store_mode)
                    && JSArray::HasReadOnlyLength(DirectHandle_JSArray::new_JSArray(Cast_JSArray_JSAny_Handle(
                        object,
                        SourceLocation::CurrentIfDebug(),
                    )))
                {
                    IC::set_slow_stub_reason(this as *mut IC, c"array has read only length".as_ptr());
                } else if IsJSObject(object.op_deref().base)
                    && MayHaveTypedArrayInPrototypeChain(
                        IC::isolate(this as *const IC),
                        DirectHandle_JSObject::new_JSObject(Cast_JSObject_JSAny_Handle(
                            object,
                            SourceLocation::CurrentIfDebug(),
                        )),
                    )
                {
                    // Make sure we don't handle this in IC if there's any JSTypedArray in
                    // the {receiver}'s prototype chain, since that prototype is going to
                    // swallow all stores that are out-of-bounds for said prototype, and we
                    // just let the runtime deal with the complexity of this.
                    IC::set_slow_stub_reason(this as *mut IC, c"typed array in the prototype chain".as_ptr());
                } else if key_is_valid_index {
                    if Map::is_abandoned_prototype_map(old_receiver_map.op_arrow().op_arrow()) {
                        IC::set_slow_stub_reason(this as *mut IC, c"receiver with prototype map".as_ptr());
                    } else if IsAnyWasmObjectMap(old_receiver_map.op_deref()) {
                        // Handle object types for which we don't need to check for
                        // read-only prototype elements because we'll use the slow handler
                        // anyway.
                        let receiver = DirectHandle_HeapObject::new_HeapObject(Cast_HeapObject_JSAny_Handle(
                            object,
                            SourceLocation::CurrentIfDebug(),
                        ));
                        Self::UpdateStoreElement(
                            this,
                            old_receiver_map,
                            store_mode,
                            handle_Map(
                                HeapObject::map(receiver.op_arrow().op_arrow().op_arrow()),
                                IC::isolate(this as *const IC),
                            ),
                        );
                    } else if Map::has_dictionary_elements(old_receiver_map.op_arrow().op_arrow())
                        || !Map::ShouldCheckForReadOnlyElementsInPrototypeChain(
                            old_receiver_map.op_arrow().op_arrow(),
                            IC::isolate(this as *const IC),
                        )
                    {
                        // We should go generic if receiver isn't a dictionary, but our
                        // prototype chain does have dictionary elements. This ensures that
                        // other non-dictionary receivers in the polymorphic case benefit
                        // from fast path keyed stores.
                        let receiver = DirectHandle_HeapObject::new_HeapObject(Cast_HeapObject_JSAny_Handle(
                            object,
                            SourceLocation::CurrentIfDebug(),
                        ));
                        Self::UpdateStoreElement(
                            this,
                            old_receiver_map,
                            store_mode,
                            handle_Map(
                                HeapObject::map(receiver.op_arrow().op_arrow().op_arrow()),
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
            IC::ConfigureVectorState(
                this as *mut IC,
                inline_cache_state::MEGAMORPHIC,
                DirectHandle_Object::new_Object(key),
            );
        }
        IC::TraceIC(this as *mut IC, c"StoreIC".as_ptr(), DirectHandle_Object::new_Object(key));
        result
    }
}

pub unsafe fn StoreOwnElement(
    isolate: *mut Isolate,
    array: DirectHandle_JSArray,
    index: Handle_Object,
    value: DirectHandle_Object,
) -> MaybeDirectHandle_Object {
    rt::local!(key, PropertyKey);
    PropertyKey::ctor_Object_Handle(key, isolate, index);
    rt::local!(it, LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
        it,
        isolate,
        DirectHandle_JSAny::new_JSArray_DirectHandle_JSArray(array),
        *key,
        LookupIterator::OWN,
    );
    JSObject::DefineOwnPropertyIgnoreAttributes_Object_DirectHandle(
        it,
        value,
        NONE,
        JSObject::DONT_FORCE_FIELD,
        enforce_define_semantics::kSet,
    )
}

impl StoreInArrayLiteralIC {
    pub unsafe fn Store(
        this: *mut Self,
        array: DirectHandle_JSArray,
        index: Handle_Object,
        value: DirectHandle_Object,
    ) -> MaybeDirectHandle_Object {
        if !(*v8_flags.p()).use_ic.to_bool()
            || IC::state(this as *const IC) == inline_cache_state::NO_FEEDBACK
            || MigrateDeprecated(
                IC::isolate(this as *const IC),
                DirectHandle_Object::new_JSArray_DirectHandle_JSArray(array),
            )
        {
            if StoreOwnElement(IC::isolate(this as *const IC), array, index, value).IsEmpty() {
                return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
            }
            IC::TraceIC(this as *mut IC, c"StoreInArrayLiteralIC".as_ptr(), DirectHandle_Object::new_Object(index));
            return MaybeDirectHandle_Object::new_Object_DirectHandle_Object(value);
        }
        let mut store_mode: KeyedAccessStoreMode = keyed_access_store_mode::kInBounds;
        if IsSmi_Tagged_Object(index.op_deref()) {
            let index32 = Smi::ToInt(index.op_deref()) as u32;
            store_mode = GetStoreMode(DirectHandle_JSObject::new_JSArray_DirectHandle_JSArray(array), index32 as usize);
        }
        let old_array_map = Handle_Map::new_Tagged_Map_Isolate_ptr(
            HeapObject::map(&raw const (*array.op_arrow().op_arrow().op_arrow()).base.base.base),
            IC::isolate(this as *const IC),
        );
        if StoreOwnElement(IC::isolate(this as *const IC), array, index, value).IsEmpty() {
            return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        if IsSmi_Tagged_Object(index.op_deref()) {
            KeyedStoreIC::UpdateStoreElement(
                this as *mut KeyedStoreIC,
                old_array_map,
                store_mode,
                handle_Map(
                    HeapObject::map(&raw const (*array.op_arrow().op_arrow().op_arrow()).base.base.base),
                    IC::isolate(this as *const IC),
                ),
            );
        } else {
            IC::set_slow_stub_reason(this as *mut IC, c"index out of Smi range".as_ptr());
        }
        if IC::vector_needs_update(this as *mut IC) {
            IC::ConfigureVectorState(
                this as *mut IC,
                inline_cache_state::MEGAMORPHIC,
                DirectHandle_Object::new_Object(index),
            );
        }
        IC::TraceIC(this as *mut IC, c"StoreInArrayLiteralIC".as_ptr(), DirectHandle_Object::new_Object(index));
        MaybeDirectHandle_Object::new_Object_DirectHandle_Object(value)
    }
}

pub unsafe fn Runtime_LoadIC_Miss(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_LoadIC_Miss(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_LoadIC_Miss(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let mut receiver = RuntimeArguments::at_JSAny(&raw const args, 0);
    let key = RuntimeArguments::at_Name(&raw const args, 1);
    let slot = RuntimeArguments::tagged_index_value_at(&raw const args, 2);
    let vector = RuntimeArguments::at_FeedbackVector(&raw const args, 3);
    let vector_slot = FeedbackVector::ToSlot(slot as isize);
    // A monomorphic or polymorphic KeyedLoadIC with a string key can call the
    // LoadIC miss handler if the handler misses. Since the vector Nexus is
    // set up outside the IC, handle that here.
    let kind = FeedbackVector::GetKind(vector.op_arrow().op_arrow(), vector_slot);
    if IsLoadICKind(kind) {
        rt::local!(ic, LoadIC);
        LoadIC::ctor(ic, isolate, vector, vector_slot, kind, caller_frame_type::kAny);
        let _ic = rt::guard(ic);
        IC::UpdateState(ic as *mut IC, DirectHandle_Object::new_JSAny(receiver), DirectHandle_Object::new_Name(key));
        let mut result__ = DirectHandle_Object::new();
        let isolate__ = isolate;
        if !LoadIC::Load(ic, receiver, key, true, DirectHandle_JSAny::new()).To_Object(&raw mut result__) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
            );
        }
        result__.op_deref()
    } else if IsLoadGlobalICKind(kind) {
        receiver = Handle_JSAny::new_JSGlobalObject(Isolate::global_object(isolate));
        rt::local!(ic, LoadGlobalIC);
        LoadGlobalIC::ctor(ic, isolate, vector, vector_slot, kind);
        let _ic_2 = rt::guard(ic);
        IC::UpdateState(ic as *mut IC, DirectHandle_Object::new_JSAny(receiver), DirectHandle_Object::new_Name(key));
        let mut result___2 = DirectHandle_Object::new();
        let isolate___2 = isolate;
        if !LoadGlobalIC::Load(ic, key, true).To_Object(&raw mut result___2) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
            );
        }
        result___2.op_deref()
    } else {
        rt::local!(ic, KeyedLoadIC);
        KeyedLoadIC::ctor(ic, isolate, vector, vector_slot, kind);
        let _ic_3 = rt::guard(ic);
        IC::UpdateState(ic as *mut IC, DirectHandle_Object::new_JSAny(receiver), DirectHandle_Object::new_Name(key));
        let mut result___3 = DirectHandle_Object::new();
        let isolate___3 = isolate;
        if !KeyedLoadIC::Load(ic, receiver, Handle_Object::new_Name(key)).To_Object(&raw mut result___3) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
            );
        }
        result___3.op_deref()
    }
}

pub unsafe fn Runtime_LoadIC_Miss_FromBaseline(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_LoadIC_Miss_FromBaseline(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_LoadIC_Miss_FromBaseline(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let receiver = RuntimeArguments::at_JSAny(&raw const args, 0);
    let key = RuntimeArguments::at_Name(&raw const args, 1);
    let slot = RuntimeArguments::tagged_index_value_at(&raw const args, 2);
    let vector = RuntimeArguments::at_FeedbackVector(&raw const args, 3);
    let vector_slot = FeedbackVector::ToSlot(slot as isize);
    let kind = FeedbackVector::GetKind(vector.op_arrow().op_arrow(), vector_slot);
    rt::local!(ic, LoadIC);
    LoadIC::ctor(ic, isolate, vector, vector_slot, kind, caller_frame_type::kBaseline);
    let _ic = rt::guard(ic);
    IC::UpdateState(ic as *mut IC, DirectHandle_Object::new_JSAny(receiver), DirectHandle_Object::new_Name(key));
    let mut result__ = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !LoadIC::Load(ic, receiver, key, true, DirectHandle_JSAny::new()).To_Object(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result__.op_deref()
}

pub unsafe fn Runtime_PatchLoadICUninitializedBaseline(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_PatchLoadICUninitializedBaseline(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_PatchLoadICUninitializedBaseline(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    rt::check!(
        Isolate::is_short_builtin_calls_enabled(isolate),
        V8_Fatal,
        c"isolate->is_short_builtin_calls_enabled()"
    );
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let receiver = RuntimeArguments::at_JSAny(&raw const args, 0);
    let key = RuntimeArguments::at_Name(&raw const args, 1);
    let slot = RuntimeArguments::tagged_index_value_at(&raw const args, 2);
    let vector = RuntimeArguments::at_FeedbackVector(&raw const args, 3);
    let vector_slot = FeedbackVector::ToSlot(slot as isize);
    let kind = FeedbackVector::GetKind(vector.op_arrow().op_arrow(), vector_slot);
    // Get target builtin's address.
    rt::local!(nexus, FeedbackNexus);
    FeedbackNexus::ctor(nexus, isolate, vector, vector_slot);
    let target_builtin = FeedbackNexus::ic_handler(nexus);
    let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
    optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
        &raw mut no_sandbox_access,
        c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
    );
    rt::check!(
        target_builtin > builtin::FirstLoadICHandler && target_builtin <= builtin::LastLoadICHandler,
        V8_Fatal,
        c"target_builtin > Builtin::kFirstLoadICHandler && target_builtin <= Builtin::kLastLoadICHandler"
    );
    let target = Builtins::EntryOf(target_builtin, isolate);
    {
        // Get Caller's pc.
        let entry = Isolate::c_entry_fp(Isolate::thread_local_top(isolate));
        let pc_address = entry.wrapping_add(CommonFrameConstants::kCallerPCOffset as usize) as *mut usize;
        let pc: usize = StackFrame::ReadPC(pc_address).wrapping_sub(Assembler::kCallTargetAddressOffset as usize);
        // Patch caller to the target address.
        let mut jit_allocation = rt::room!(WritableJitAllocation);
        WritableJitAllocation::ForPatchableBaselineJIT(
            &raw mut jit_allocation,
            pc,
            Assembler::kCallTargetAddressOffset as usize,
        );
        let _jit_allocation = rt::guard(&raw mut jit_allocation);
        Assembler::set_target_address_at(pc, kNullAddress, target, &raw mut jit_allocation, FLUSH_ICACHE_IF_NEEDED);
    }
    // TODO(chromium:429351411): LoadIC as NO_FEEDBACK. This will go down the slow
    // path and might fail to update the feedback. However, in the future we would
    // like to directly generate a call to the handler and then it will be less
    // likely to go to this path.
    rt::local!(ic, LoadIC);
    LoadIC::ctor(ic, isolate, Handle_FeedbackVector::new(), vector_slot, kind, caller_frame_type::kAny);
    let _ic = rt::guard(ic);
    let mut result__ = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !LoadIC::Load(ic, receiver, key, true, DirectHandle_JSAny::new()).To_Object(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result__.op_deref()
}

pub unsafe fn Runtime_GetStringLengthAndUpdateFeedback(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_GetStringLengthAndUpdateFeedback(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GetStringLengthAndUpdateFeedback(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = RuntimeArguments::at_String_(&raw const args, 0);
    let slot = RuntimeArguments::tagged_index_value_at(&raw const args, 1);
    let vector = RuntimeArguments::at_FeedbackVector(&raw const args, 2);
    let vector_slot = FeedbackVector::ToSlot(slot as isize);
    rt::local!(nexus, FeedbackNexus);
    FeedbackNexus::ctor(nexus, isolate, vector, vector_slot);
    let handler = MaybeObjectHandle::new_Handle_Object(Handle_Object::new_Code(Builtins::code_handle(
        Isolate::builtins(isolate),
        builtin::LoadIC_StringLength,
    )));
    let receiver_map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
        HeapObject::map(&raw const (*receiver.op_arrow().op_arrow()).base.base.base),
        isolate,
    );
    // Update feedback.
    FeedbackNexus::ConfigureMonomorphic(
        nexus,
        DirectHandle_Name::new_Name(Handle_Name::null()),
        receiver_map,
        &MaybeObjectDirectHandle::new_MaybeObjectHandle(handler),
    );
    IC::OnFeedbackChanged_Isolate_ptr(isolate, vector.op_deref(), vector_slot, c"Monomorphic".as_ptr());
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(String_::length(receiver.op_arrow().op_arrow()) as i32).base)
}

pub unsafe fn Runtime_LoadNoFeedbackIC_Miss(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_LoadNoFeedbackIC_Miss(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_LoadNoFeedbackIC_Miss(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let receiver = RuntimeArguments::at_JSAny(&raw const args, 0);
    let key = RuntimeArguments::at_Name(&raw const args, 1);
    let slot_kind = RuntimeArguments::smi_value_at(&raw const args, 2);
    let kind = slot_kind as FeedbackSlotKind;
    let vector = Handle_FeedbackVector::new();
    let vector_slot = FeedbackSlot::Invalid();
    // This function is only called after looking up in the ScriptContextTable so
    // it is safe to call LoadIC::Load for global loads as well.
    rt::local!(ic, LoadIC);
    LoadIC::ctor(ic, isolate, vector, vector_slot, kind, caller_frame_type::kAny);
    let _ic = rt::guard(ic);
    IC::UpdateState(ic as *mut IC, DirectHandle_Object::new_JSAny(receiver), DirectHandle_Object::new_Name(key));
    let mut result__ = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !LoadIC::Load(ic, receiver, key, true, DirectHandle_JSAny::new()).To_Object(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result__.op_deref()
}

pub unsafe fn Runtime_LoadWithReceiverNoFeedbackIC_Miss(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_LoadWithReceiverNoFeedbackIC_Miss(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_LoadWithReceiverNoFeedbackIC_Miss(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let receiver = DirectHandle_JSAny::new_JSAny(RuntimeArguments::at_JSAny(&raw const args, 0));
    let object = RuntimeArguments::at_JSAny(&raw const args, 1);
    let key = RuntimeArguments::at_Name(&raw const args, 2);
    let vector = Handle_FeedbackVector::new();
    let vector_slot = FeedbackSlot::Invalid();
    rt::local!(ic, LoadIC);
    LoadIC::ctor(ic, isolate, vector, vector_slot, feedback_slot_kind::kLoadProperty, caller_frame_type::kAny);
    let _ic = rt::guard(ic);
    IC::UpdateState(ic as *mut IC, DirectHandle_Object::new_JSAny(object), DirectHandle_Object::new_Name(key));
    let mut result__ = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !LoadIC::Load(ic, object, key, true, receiver).To_Object(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result__.op_deref()
}

pub unsafe fn Runtime_LoadGlobalIC_Miss(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_LoadGlobalIC_Miss(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_LoadGlobalIC_Miss(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let global = DirectHandle_JSGlobalObject::new_JSGlobalObject(Isolate::global_object(isolate));
    let name = RuntimeArguments::at_String_(&raw const args, 0);
    let slot = RuntimeArguments::tagged_index_value_at(&raw const args, 1);
    let maybe_vector = RuntimeArguments::at_HeapObject(&raw const args, 2);
    let typeof_value = RuntimeArguments::smi_value_at(&raw const args, 3);
    let typeof_mode = typeof_value;
    let vector_slot = FeedbackVector::ToSlot(slot as isize);
    let mut vector = Handle_FeedbackVector::new();
    if !IsUndefined_Tagged_HeapObject(maybe_vector.op_deref()) {
        vector = Cast_FeedbackVector_HeapObject_Handle(maybe_vector, SourceLocation::CurrentIfDebug());
    }
    let kind: FeedbackSlotKind = if typeof_mode == typeof_mode::kInside {
        feedback_slot_kind::kLoadGlobalInsideTypeof
    } else {
        feedback_slot_kind::kLoadGlobalNotInsideTypeof
    };
    rt::local!(ic, LoadGlobalIC);
    LoadGlobalIC::ctor(ic, isolate, vector, vector_slot, kind);
    let _ic = rt::guard(ic);
    IC::UpdateState(
        ic as *mut IC,
        DirectHandle_Object::new_JSGlobalObject_DirectHandle_JSGlobalObject(global),
        DirectHandle_Object::new_String_(name),
    );
    let mut result = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !LoadGlobalIC::Load(ic, Handle_Name::new_String_(name), true).To_Object(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result.op_deref()
}

pub unsafe fn Runtime_LoadGlobalIC_Slow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_LoadGlobalIC_Slow(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_LoadGlobalIC_Slow(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let name = RuntimeArguments::at_String_(&raw const args, 0);
    let slot = RuntimeArguments::tagged_index_value_at(&raw const args, 1);
    let vector = RuntimeArguments::at_FeedbackVector(&raw const args, 2);
    let vector_slot = FeedbackVector::ToSlot(slot as isize);
    let kind = FeedbackVector::GetKind(vector.op_arrow().op_arrow(), vector_slot);
    rt::local!(ic, LoadGlobalIC);
    LoadGlobalIC::ctor(ic, isolate, vector, vector_slot, kind);
    let _ic = rt::guard(ic);
    let mut result = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !LoadGlobalIC::Load(ic, Handle_Name::new_String_(name), false).To_Object(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result.op_deref()
}

pub unsafe fn Runtime_LoadWithReceiverIC_Miss(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_LoadWithReceiverIC_Miss(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_LoadWithReceiverIC_Miss(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let receiver = DirectHandle_JSAny::new_JSAny(RuntimeArguments::at_JSAny(&raw const args, 0));
    let object = RuntimeArguments::at_JSAny(&raw const args, 1);
    let key = RuntimeArguments::at_Name(&raw const args, 2);
    let slot = RuntimeArguments::tagged_index_value_at(&raw const args, 3);
    let vector = RuntimeArguments::at_FeedbackVector(&raw const args, 4);
    let vector_slot = FeedbackVector::ToSlot(slot as isize);
    rt::local!(ic, LoadIC);
    LoadIC::ctor(ic, isolate, vector, vector_slot, feedback_slot_kind::kLoadProperty, caller_frame_type::kAny);
    let _ic = rt::guard(ic);
    IC::UpdateState(ic as *mut IC, DirectHandle_Object::new_JSAny(object), DirectHandle_Object::new_Name(key));
    let mut result__ = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !LoadIC::Load(ic, object, key, true, receiver).To_Object(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result__.op_deref()
}

pub unsafe fn Runtime_KeyedLoadIC_Miss(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_KeyedLoadIC_Miss(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_KeyedLoadIC_Miss(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let receiver = RuntimeArguments::at_JSAny(&raw const args, 0);
    let key = RuntimeArguments::at_Object(&raw const args, 1);
    let slot = RuntimeArguments::tagged_index_value_at(&raw const args, 2);
    let maybe_vector = RuntimeArguments::at_HeapObject(&raw const args, 3);
    let mut vector = Handle_FeedbackVector::new();
    if !IsUndefined_Tagged_HeapObject(maybe_vector.op_deref()) {
        vector = Cast_FeedbackVector_HeapObject_Handle(maybe_vector, SourceLocation::CurrentIfDebug());
    }
    let vector_slot = FeedbackVector::ToSlot(slot as isize);
    rt::local!(ic, KeyedLoadIC);
    KeyedLoadIC::ctor(ic, isolate, vector, vector_slot, feedback_slot_kind::kLoadKeyed);
    let _ic = rt::guard(ic);
    IC::UpdateState(ic as *mut IC, DirectHandle_Object::new_JSAny(receiver), DirectHandle_Object::new_Object(key));
    let mut result__ = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !KeyedLoadIC::Load(ic, receiver, key).To_Object(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result__.op_deref()
}

pub unsafe fn Runtime_StoreIC_Miss(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_StoreIC_Miss(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StoreIC_Miss(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    let slot = RuntimeArguments::tagged_index_value_at(&raw const args, 1);
    let maybe_vector = RuntimeArguments::at_HeapObject(&raw const args, 2);
    let receiver = RuntimeArguments::at_JSAny(&raw const args, 3);
    let key = RuntimeArguments::at_Name(&raw const args, 4);
    let vector_slot = FeedbackVector::ToSlot(slot as isize);
    // When there is no feedback vector it is OK to use SetNamedStrict as the
    // feedback slot kind because StoreIC::Store deduces strictness from the
    // caller frame rather than the feedback slot kind.
    let mut kind: FeedbackSlotKind = feedback_slot_kind::kSetNamedStrict;
    let mut vector = Handle_FeedbackVector::new();
    if !IsUndefined_Tagged_HeapObject(maybe_vector.op_deref()) {
        vector = Cast_FeedbackVector_HeapObject_Handle(maybe_vector, SourceLocation::CurrentIfDebug());
        kind = FeedbackVector::GetKind(vector.op_arrow().op_arrow(), vector_slot);
    }
    rt::local!(ic, StoreIC);
    StoreIC::ctor(ic, isolate, vector, vector_slot, kind);
    let _ic = rt::guard(ic);
    IC::UpdateState(ic as *mut IC, DirectHandle_Object::new_JSAny(receiver), DirectHandle_Object::new_Name(key));
    let mut result__ = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !StoreIC::Store(ic, receiver, key, value, store_origin::kNamed).To_Object(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result__.op_deref()
}

pub unsafe fn Runtime_DefineNamedOwnIC_Miss(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_DefineNamedOwnIC_Miss(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DefineNamedOwnIC_Miss(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    let slot = RuntimeArguments::tagged_index_value_at(&raw const args, 1);
    let maybe_vector = RuntimeArguments::at_HeapObject(&raw const args, 2);
    let receiver = RuntimeArguments::at_JSAny(&raw const args, 3);
    let key = RuntimeArguments::at_Name(&raw const args, 4);
    let vector_slot = FeedbackVector::ToSlot(slot as isize);
    // When there is no feedback vector it is OK to use the DefineNamedOwn
    // feedback kind. There _should_ be a vector, though.
    let mut kind: FeedbackSlotKind = feedback_slot_kind::kDefineNamedOwn;
    let mut vector = Handle_FeedbackVector::new();
    if !IsUndefined_Tagged_HeapObject(maybe_vector.op_deref()) {
        vector = Cast_FeedbackVector_HeapObject_Handle(maybe_vector, SourceLocation::CurrentIfDebug());
        kind = FeedbackVector::GetKind(vector.op_arrow().op_arrow(), vector_slot);
    }
    // TODO(v8:12548): refactor DefineNamedOwnIC as a subclass of StoreIC, which
    // can be called here.
    rt::local!(ic, StoreIC);
    StoreIC::ctor(ic, isolate, vector, vector_slot, kind);
    let _ic = rt::guard(ic);
    IC::UpdateState(ic as *mut IC, DirectHandle_Object::new_JSAny(receiver), DirectHandle_Object::new_Name(key));
    let mut result__ = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !StoreIC::Store(ic, receiver, key, value, store_origin::kNamed).To_Object(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result__.op_deref()
}

pub unsafe fn Runtime_DefineNamedOwnIC_Slow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_DefineNamedOwnIC_Slow(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DefineNamedOwnIC_Slow(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let value = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    let object = DirectHandle_JSAny::new_JSAny(RuntimeArguments::at_JSAny(&raw const args, 1));
    let key = RuntimeArguments::at_Object(&raw const args, 2);
    rt::local!(lookup_key, PropertyKey);
    PropertyKey::ctor_Object_Handle(lookup_key, isolate, key);
    if JSReceiver::CreateDataProperty(isolate, object, *lookup_key, value, Nothing_ShouldThrow()).IsEmpty() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    value.op_deref()
}

pub unsafe fn Runtime_StoreGlobalIC_Miss(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_StoreGlobalIC_Miss(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StoreGlobalIC_Miss(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    let slot = RuntimeArguments::tagged_index_value_at(&raw const args, 1);
    let vector = RuntimeArguments::at_FeedbackVector(&raw const args, 2);
    let key = RuntimeArguments::at_Name(&raw const args, 3);
    let vector_slot = FeedbackVector::ToSlot(slot as isize);
    let kind = FeedbackVector::GetKind(vector.op_arrow().op_arrow(), vector_slot);
    rt::local!(ic, StoreGlobalIC);
    StoreGlobalIC::ctor(ic, isolate, vector, vector_slot, kind);
    let _ic = rt::guard(ic);
    let global = DirectHandle_JSGlobalObject::new_JSGlobalObject(Isolate::global_object(isolate));
    IC::UpdateState(
        ic as *mut IC,
        DirectHandle_Object::new_JSGlobalObject_DirectHandle_JSGlobalObject(global),
        DirectHandle_Object::new_Name(key),
    );
    let mut result__ = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !StoreGlobalIC::Store(ic, key, value).To_Object(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result__.op_deref()
}

pub unsafe fn Runtime_StoreGlobalICNoFeedback_Miss(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_StoreGlobalICNoFeedback_Miss(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StoreGlobalICNoFeedback_Miss(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    let key = RuntimeArguments::at_Name(&raw const args, 1);
    // TODO(mythria): Replace StoreGlobalStrict/Sloppy with SetNamedProperty.
    rt::local!(ic, StoreGlobalIC);
    StoreGlobalIC::ctor(
        ic,
        isolate,
        Handle_FeedbackVector::new(),
        FeedbackSlot::new(),
        feedback_slot_kind::kStoreGlobalStrict,
    );
    let _ic = rt::guard(ic);
    let mut result__ = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !StoreGlobalIC::Store(ic, key, value).To_Object(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result__.op_deref()
}

pub unsafe fn Runtime_StoreGlobalIC_Slow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_StoreGlobalIC_Slow(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StoreGlobalIC_Slow(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    let name = RuntimeArguments::at_String_(&raw const args, 4);
    let global = Isolate::global_object(isolate);
    let native_context = DirectHandle_Context::new_NativeContext(Isolate::native_context(isolate));
    let script_contexts = DirectHandle_ScriptContextTable::new(
        Context::script_context_table(native_context.op_arrow().op_arrow().op_arrow()),
        isolate,
    );
    let mut lookup_result = rt::room!(VariableLookupResult);
    if ScriptContextTable::Lookup(
        script_contexts.op_arrow().op_arrow().op_arrow(),
        DirectHandle_String_::new_String_(name),
        &raw mut lookup_result,
    ) {
        let script_context = DirectHandle_Context::new_Tagged_Context_Isolate_ptr(
            ScriptContextTable::get(script_contexts.op_arrow().op_arrow().op_arrow(), lookup_result.context_index),
            isolate,
        );
        if IsImmutableLexicalVariableMode(lookup_result.mode) {
            let isolate__ = isolate;
            return Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError(Isolate::factory(isolate__), message_template::kConstAssign)
                        .op_deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        if Context::IsElementTdzHole(script_context.op_arrow().op_arrow().op_arrow(), lookup_result.slot_index) {
            let isolate___2 = isolate;
            return Isolate::Throw(
                isolate___2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewReferenceError_Handle_String_(
                        Isolate::factory(isolate___2),
                        message_template::kAccessedUninitializedVariable,
                        name,
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        Context::Set(script_context, lookup_result.slot_index, value, isolate);
        return value.op_deref();
    }
    let mut result__ = DirectHandle_Object::new();
    let isolate___3 = isolate;
    if !Runtime::SetObjectProperty(
        isolate,
        DirectHandle_JSAny::new_JSGlobalObject(global),
        DirectHandle_Object::new_String_(name),
        value,
        store_origin::kMaybeKeyed,
        Nothing_ShouldThrow(),
    )
    .To_Object(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
        );
    }
    result__.op_deref()
}

pub unsafe fn Runtime_KeyedStoreIC_Miss(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_KeyedStoreIC_Miss(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_KeyedStoreIC_Miss(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    let maybe_vector = RuntimeArguments::at_HeapObject(&raw const args, 2);
    let receiver = RuntimeArguments::at_JSAny(&raw const args, 3);
    let key = RuntimeArguments::at_Object(&raw const args, 4);
    let mut vector_slot = FeedbackSlot::new();
    // When the feedback vector is not valid the slot can only be of type
    // StoreKeyed. Storing in array literals falls back to
    // StoreInArrayLiterIC_Miss. This function is also used from store handlers
    // installed in feedback vectors. In such cases, we need to get the kind from
    // feedback vector slot since the handlers are used for both for StoreKeyed
    // and StoreInArrayLiteral kinds.
    let mut kind: FeedbackSlotKind = feedback_slot_kind::kSetKeyedStrict;
    let mut vector = Handle_FeedbackVector::new();
    if !IsUndefined_Tagged_HeapObject(maybe_vector.op_deref()) {
        vector = Cast_FeedbackVector_HeapObject_Handle(maybe_vector, SourceLocation::CurrentIfDebug());
        let slot = RuntimeArguments::tagged_index_value_at(&raw const args, 1);
        vector_slot = FeedbackVector::ToSlot(slot as isize);
        kind = FeedbackVector::GetKind(vector.op_arrow().op_arrow(), vector_slot);
    }
    // The elements store stubs miss into this function, but they are shared by
    // different ICs.
    // TODO(v8:12548): refactor DefineKeyedOwnIC as a subclass of KeyedStoreIC,
    // which can be called here.
    if IsKeyedStoreICKind(kind) || IsDefineKeyedOwnICKind(kind) {
        rt::local!(ic, KeyedStoreIC);
        KeyedStoreIC::ctor(ic, isolate, vector, vector_slot, kind);
        let _ic = rt::guard(ic);
        IC::UpdateState(ic as *mut IC, DirectHandle_Object::new_JSAny(receiver), DirectHandle_Object::new_Object(key));
        let mut result__ = DirectHandle_Object::new();
        let isolate__ = isolate;
        if !KeyedStoreIC::Store(ic, receiver, key, value).To_Object(&raw mut result__) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
            );
        }
        result__.op_deref()
    } else {
        rt::local!(ic, StoreInArrayLiteralIC);
        StoreInArrayLiteralIC::ctor(ic, isolate, vector, vector_slot);
        let _ic_2 = rt::guard(ic);
        IC::UpdateState(ic as *mut IC, DirectHandle_Object::new_JSAny(receiver), DirectHandle_Object::new_Object(key));
        let mut result___2 = DirectHandle_Object::new();
        let isolate___2 = isolate;
        if !StoreInArrayLiteralIC::Store(
            ic,
            DirectHandle_JSArray::new_JSArray(Cast_JSArray_JSAny_Handle(receiver, SourceLocation::CurrentIfDebug())),
            key,
            value,
        )
        .To_Object(&raw mut result___2)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
            );
        }
        result___2.op_deref()
    }
}

pub unsafe fn Runtime_DefineKeyedOwnIC_Miss(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_DefineKeyedOwnIC_Miss(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DefineKeyedOwnIC_Miss(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    let slot = RuntimeArguments::tagged_index_value_at(&raw const args, 1);
    let maybe_vector = RuntimeArguments::at_HeapObject(&raw const args, 2);
    let receiver = RuntimeArguments::at_JSAny(&raw const args, 3);
    let key = RuntimeArguments::at_Object(&raw const args, 4);
    let vector_slot = FeedbackVector::ToSlot(slot as isize);
    let mut kind: FeedbackSlotKind = feedback_slot_kind::kDefineKeyedOwn;
    let mut vector = Handle_FeedbackVector::new();
    if !IsUndefined_Tagged_HeapObject(maybe_vector.op_deref()) {
        vector = Cast_FeedbackVector_HeapObject_Handle(maybe_vector, SourceLocation::CurrentIfDebug());
        kind = FeedbackVector::GetKind(vector.op_arrow().op_arrow(), vector_slot);
    }
    // TODO(v8:12548): refactor DefineKeyedOwnIC as a subclass of KeyedStoreIC,
    // which can be called here.
    rt::local!(ic, KeyedStoreIC);
    KeyedStoreIC::ctor(ic, isolate, vector, vector_slot, kind);
    let _ic = rt::guard(ic);
    IC::UpdateState(ic as *mut IC, DirectHandle_Object::new_JSAny(receiver), DirectHandle_Object::new_Object(key));
    let mut result__ = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !KeyedStoreIC::Store(ic, receiver, key, value).To_Object(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result__.op_deref()
}

pub unsafe fn Runtime_StoreInArrayLiteralIC_Miss(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_StoreInArrayLiteralIC_Miss(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StoreInArrayLiteralIC_Miss(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    let slot = RuntimeArguments::tagged_index_value_at(&raw const args, 1);
    let maybe_vector = RuntimeArguments::at_HeapObject(&raw const args, 2);
    let receiver = DirectHandle_JSAny::new_JSAny(RuntimeArguments::at_JSAny(&raw const args, 3));
    let key = RuntimeArguments::at_Object(&raw const args, 4);
    let mut vector = Handle_FeedbackVector::new();
    if !IsUndefined_Tagged_HeapObject(maybe_vector.op_deref()) {
        vector = Cast_FeedbackVector_HeapObject_Handle(maybe_vector, SourceLocation::CurrentIfDebug());
    }
    let vector_slot = FeedbackVector::ToSlot(slot as isize);
    rt::local!(ic, StoreInArrayLiteralIC);
    StoreInArrayLiteralIC::ctor(ic, isolate, vector, vector_slot);
    let _ic = rt::guard(ic);
    let mut result__ = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !StoreInArrayLiteralIC::Store(
        ic,
        Cast_JSArray_JSAny_DirectHandle(receiver, SourceLocation::CurrentIfDebug()),
        key,
        value,
    )
    .To_Object(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result__.op_deref()
}

pub unsafe fn Runtime_KeyedStoreIC_Slow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_KeyedStoreIC_Slow(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_KeyedStoreIC_Slow(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    let object = DirectHandle_JSAny::new_JSAny(RuntimeArguments::at_JSAny(&raw const args, 1));
    let key = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 2));
    let mut result__ = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !Runtime::SetObjectProperty(isolate, object, key, value, store_origin::kMaybeKeyed, Nothing_ShouldThrow())
        .To_Object(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result__.op_deref()
}

pub unsafe fn Runtime_DefineKeyedOwnIC_Slow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_DefineKeyedOwnIC_Slow(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DefineKeyedOwnIC_Slow(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    let object = DirectHandle_JSAny::new_JSAny(RuntimeArguments::at_JSAny(&raw const args, 1));
    let key = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 2));
    let mut result__ = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !Runtime::DefineObjectOwnProperty(isolate, object, key, value, store_origin::kNamed).To_Object(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result__.op_deref()
}

pub unsafe fn Runtime_StoreInArrayLiteralIC_Slow(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_StoreInArrayLiteralIC_Slow(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StoreInArrayLiteralIC_Slow(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    let array = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 1));
    let index = RuntimeArguments::at_Object(&raw const args, 2);
    let mut result__ = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !StoreOwnElement(
        isolate,
        Cast_JSArray_Object_DirectHandle(array, SourceLocation::CurrentIfDebug()),
        index,
        value,
    )
    .To_Object(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result__.op_deref()
}

pub unsafe fn Runtime_ElementsTransitionAndStoreIC_Miss(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ElementsTransitionAndStoreIC_Miss(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ElementsTransitionAndStoreIC_Miss(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let object = DirectHandle_JSAny::new_JSAny(RuntimeArguments::at_JSAny(&raw const args, 0));
    let key = RuntimeArguments::at_Object(&raw const args, 1);
    let value = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 2));
    let map = DirectHandle_Map::new_Map(RuntimeArguments::at_Map(&raw const args, 3));
    let slot = RuntimeArguments::tagged_index_value_at(&raw const args, 4);
    let vector =
        DirectHandle_FeedbackVector::new_FeedbackVector(RuntimeArguments::at_FeedbackVector(&raw const args, 5));
    let vector_slot = FeedbackVector::ToSlot(slot as isize);
    let kind = FeedbackVector::GetKind(vector.op_arrow().op_arrow().op_arrow(), vector_slot);
    if IsJSObject(object.op_deref().base) {
        JSObject::TransitionElementsKind(
            isolate,
            Cast_JSObject_JSAny_DirectHandle(object, SourceLocation::CurrentIfDebug()),
            Map::elements_kind(map.op_arrow().op_arrow().op_arrow()),
        );
    }
    if IsStoreInArrayLiteralICKind(kind) {
        let mut result__ = DirectHandle_Object::new();
        let isolate__ = isolate;
        if !StoreOwnElement(
            isolate,
            Cast_JSArray_JSAny_DirectHandle(object, SourceLocation::CurrentIfDebug()),
            key,
            value,
        )
        .To_Object(&raw mut result__)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
            );
        }
        result__.op_deref()
    } else {
        let mut result___2 = DirectHandle_Object::new();
        let isolate___2 = isolate;
        if !(if IsDefineKeyedOwnICKind(kind) {
            Runtime::DefineObjectOwnProperty(
                isolate,
                object,
                DirectHandle_Object::new_Object(key),
                value,
                store_origin::kNamed,
            )
        } else {
            Runtime::SetObjectProperty(
                isolate,
                object,
                DirectHandle_Object::new_Object(key),
                value,
                store_origin::kMaybeKeyed,
                Nothing_ShouldThrow(),
            )
        })
        .To_Object(&raw mut result___2)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
            );
        }
        result___2.op_deref()
    }
}

pub type FastCloneObjectMode = i32;
pub mod fast_clone_object_mode {
    pub const kIdenticalMap: i32 = 0;
    pub const kEmptyObject: i32 = 1;
    pub const kDifferentMap: i32 = 2;
    pub const kNotSupported: i32 = 3;
    pub const kMaybeSupported: i32 = 4;
}

pub unsafe fn GetCloneModeForMapPreCheck(
    map: DirectHandle_Map,
    null_proto_literal: bool,
    isolate: *mut Isolate,
) -> FastCloneObjectMode {
    if !IsJSObjectMap(map.op_deref()) {
        // Everything that produces the empty object literal can be supported since
        // we have a special case for that.
        if null_proto_literal {
            return fast_clone_object_mode::kNotSupported;
        }
        return if IsNullOrUndefinedMap(map.op_deref())
            || IsBooleanMap(map.op_deref())
            || IsHeapNumberMap(map.op_deref())
        {
            fast_clone_object_mode::kEmptyObject
        } else {
            fast_clone_object_mode::kNotSupported
        };
    }
    let elements_kind = Map::elements_kind(map.op_arrow().op_arrow().op_arrow());
    if !IsSmiOrObjectElementsKind(elements_kind) && !IsAnyNonextensibleElementsKind(elements_kind) {
        return fast_clone_object_mode::kNotSupported;
    }
    if !Map::OnlyHasSimpleProperties(map.op_arrow().op_arrow().op_arrow()) {
        return fast_clone_object_mode::kNotSupported;
    }
    // TODO(olivf): Think about cases where cross-context copies are safe.
    if !Map::BelongsToSameNativeContextAs(map.op_arrow().op_arrow().op_arrow(), Isolate::context(isolate)) {
        return fast_clone_object_mode::kNotSupported;
    }
    fast_clone_object_mode::kMaybeSupported
}

pub unsafe fn GetCloneModeForMap(
    map: DirectHandle_Map,
    null_proto_literal: bool,
    isolate: *mut Isolate,
) -> FastCloneObjectMode {
    let pre_check = GetCloneModeForMapPreCheck(map, null_proto_literal, isolate);
    if pre_check != fast_clone_object_mode::kMaybeSupported {
        return pre_check;
    }
    // The clone must always start from an object literal map, it must be an
    // instance of the object function, have the default prototype and not be a
    // prototype itself. Only if the source map fits that criterion we can
    // directly use it as the target map.
    let mut mode: FastCloneObjectMode = if Map::instance_type(map.op_arrow().op_arrow().op_arrow())
        == instance_types::JS_OBJECT_TYPE
        && !IsAnyNonextensibleElementsKind(Map::elements_kind(map.op_arrow().op_arrow().op_arrow()))
        && Map::GetConstructor(map.op_arrow().op_arrow().op_arrow())
            .base
            .op_eq_1_usize(Isolate::object_function(isolate).op_deref().base.base)
        && Map::prototype(map.op_arrow().op_arrow().op_arrow())
            .base
            .base
            .op_eq_1_usize(Isolate::object_function_prototype(isolate).op_deref().base.base)
        && !Map::is_prototype_map(map.op_arrow().op_arrow().op_arrow())
    {
        fast_clone_object_mode::kIdenticalMap
    } else {
        fast_clone_object_mode::kDifferentMap
    };
    if null_proto_literal || IsNull_Tagged_HeapObject(Map::prototype(map.op_arrow().op_arrow().op_arrow()).base) {
        mode = fast_clone_object_mode::kDifferentMap;
    }
    let descriptors = Map::instance_descriptors(map.op_arrow().op_arrow().op_arrow());
    let mut range_1 = Map::IterateOwnDescriptors(map.op_arrow().op_arrow().op_arrow());
    let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
    let end_1 = InternalIndex_Range::end(&raw mut range_1);
    while begin_1.op_ne(end_1) {
        let i = InternalIndex::op_deref(&raw mut begin_1);
        let details = DescriptorArray::GetDetails(descriptors.op_arrow(), i);
        let key = DescriptorArray::GetKey(descriptors.op_arrow(), i);
        if details.kind() != property_kind::kData || !details.IsEnumerable() || Name::IsAnyPrivateName(key.op_arrow()) {
            return fast_clone_object_mode::kNotSupported;
        }
        if !details.IsConfigurable() || details.IsReadOnly() {
            mode = fast_clone_object_mode::kDifferentMap;
        }
        InternalIndex::op_inc(&raw mut begin_1);
    }
    mode
}

pub unsafe fn CanCacheCloneTargetMapTransition(
    source_map: DirectHandle_Map,
    mut target_map: optional_DirectHandle_Map,
    null_proto_literal: bool,
    isolate: *mut Isolate,
) -> bool {
    if !(*v8_flags.p()).clone_object_sidestep_transitions.to_bool() || null_proto_literal {
        return false;
    }
    if HeapLayout::InReadOnlySpace(source_map.op_deref().base)
        || Map::is_deprecated(source_map.op_arrow().op_arrow().op_arrow())
        || Map::is_prototype_map(source_map.op_arrow().op_arrow().op_arrow())
    {
        return false;
    }
    if !target_map.to_bool() {
        return true;
    }
    rt::check!(
        !HeapLayout::InReadOnlySpace((*optional_DirectHandle_Map::op_deref(&raw mut target_map)).op_deref().base),
        V8_Fatal,
        c"!HeapLayout::InReadOnlySpace(**target_map)"
    );
    !Map::is_deprecated((*optional_DirectHandle_Map::op_deref(&raw mut target_map)).op_arrow().op_arrow().op_arrow())
}

// Check if an object with `source_map` can be cloned by `FastCloneJSObject`
// when the result shall have `target_map`. Optionally `override_map` is the map
// of an already existing object that will be written into. If no `override_map`
// is given, we assume that a fresh target object can be allocated with
// already the correct `target_map`.
pub unsafe fn CanFastCloneObjectToObjectLiteral(
    source_map: DirectHandle_Map,
    target_map: DirectHandle_Map,
    override_map: DirectHandle_Map,
    null_proto_literal: bool,
    isolate: *mut Isolate,
) -> bool {
    // Ensure source and target have identical binary representation of properties
    // and elements as the IC relies on copying the raw bytes. This also excludes
    // cases with non-enumerable properties or accessors on the source object.
    if Map::instance_type(source_map.op_arrow().op_arrow().op_arrow()) != instance_types::JS_OBJECT_TYPE
        || Map::instance_type(target_map.op_arrow().op_arrow().op_arrow()) != instance_types::JS_OBJECT_TYPE
        || !Map::OnlyHasSimpleProperties(target_map.op_arrow().op_arrow().op_arrow())
        || !Map::has_fast_elements(target_map.op_arrow().op_arrow().op_arrow())
    {
        return false;
    }
    if !override_map.is_null() {
        // No cross-context object reuse.
        if HeapObject::map(target_map.op_arrow().op_arrow().op_arrow() as *const HeapObject).base.base.op_ne_1_usize(
            HeapObject::map(override_map.op_arrow().op_arrow().op_arrow() as *const HeapObject).base.base,
        ) {
            return false;
        }
        if Map::instance_size(override_map.op_arrow().op_arrow().op_arrow())
            != Map::instance_size(target_map.op_arrow().op_arrow().op_arrow())
            || Map::GetInObjectPropertiesStartInWords(override_map.op_arrow().op_arrow().op_arrow())
                != Map::GetInObjectPropertiesStartInWords(target_map.op_arrow().op_arrow().op_arrow())
        {
            return false;
        }
    }
    // There are no transitions between prototype maps.
    if Map::is_prototype_map(source_map.op_arrow().op_arrow().op_arrow())
        || Map::is_prototype_map(target_map.op_arrow().op_arrow().op_arrow())
    {
        return false;
    }
    // Exclude edge-cases like not copying a __proto__ property.
    if Map::NumberOfOwnDescriptors(source_map.op_arrow().op_arrow().op_arrow())
        != Map::NumberOfOwnDescriptors(target_map.op_arrow().op_arrow().op_arrow())
    {
        return false;
    }
    // Check that the source inobject properties fit into the target.
    let source_used_inobj_properties: i32 = Map::GetInObjectProperties(source_map.op_arrow().op_arrow().op_arrow())
        .wrapping_sub(Map::UnusedInObjectProperties(source_map.op_arrow().op_arrow().op_arrow()));
    let target_used_inobj_properties: i32 = Map::GetInObjectProperties(target_map.op_arrow().op_arrow().op_arrow())
        .wrapping_sub(Map::UnusedInObjectProperties(target_map.op_arrow().op_arrow().op_arrow()));
    if source_used_inobj_properties != target_used_inobj_properties {
        return false;
    }
    // The properties backing store must be of the same size as the clone ic again
    // blindly copies it.
    if Map::HasOutOfObjectProperties(source_map.op_arrow().op_arrow().op_arrow())
        != Map::HasOutOfObjectProperties(target_map.op_arrow().op_arrow().op_arrow())
        || (Map::HasOutOfObjectProperties(target_map.op_arrow().op_arrow().op_arrow())
            && Map::UnusedPropertyFields(source_map.op_arrow().op_arrow().op_arrow())
                != Map::UnusedPropertyFields(target_map.op_arrow().op_arrow().op_arrow()))
    {
        return false;
    }
    let descriptors = Map::instance_descriptors(source_map.op_arrow().op_arrow().op_arrow());
    let target_descriptors = Map::instance_descriptors(target_map.op_arrow().op_arrow().op_arrow());
    let mut range_1 = Map::IterateOwnDescriptors(target_map.op_arrow().op_arrow().op_arrow());
    let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
    let end_1 = InternalIndex_Range::end(&raw mut range_1);
    while begin_1.op_ne(end_1) {
        let i = InternalIndex::op_deref(&raw mut begin_1);
        if DescriptorArray::GetKey(descriptors.op_arrow(), i)
            .base
            .base
            .op_ne_1_usize(DescriptorArray::GetKey(target_descriptors.op_arrow(), i).base.base)
        {
            return false;
        }
        let details = DescriptorArray::GetDetails(descriptors.op_arrow(), i);
        let target_details = DescriptorArray::GetDetails(target_descriptors.op_arrow(), i);
        let type_ = DescriptorArray::GetFieldType(descriptors.op_arrow(), i);
        let target_type = DescriptorArray::GetFieldType(target_descriptors.op_arrow(), i);
        // Field updates don't generalize across prototype transitions, because the
        // transitions happen on root maps (i.e., before any field is added). In
        // other words we cannot rely on changes in the source map propagating to
        // the target map when there is a SetPrototype involved.
        let prototype_transition_is_shortcutted: bool = Map::prototype(source_map.op_arrow().op_arrow().op_arrow())
            .base
            .base
            .op_ne_1_usize(Map::prototype(target_map.op_arrow().op_arrow().op_arrow()).base.base);
        if !prototype_transition_is_shortcutted
            && CanCacheCloneTargetMapTransition(
                source_map,
                optional_DirectHandle_Map::new_DirectHandle_Map_ref_0(target_map),
                null_proto_literal,
                isolate,
            )
        {
            if !Representation::fits_into(&details.representation(), target_details.representation())
                || (target_details.representation().IsDouble() && details.representation().IsSmi())
            {
                return false;
            }
            if !FieldType::NowIs(type_, target_type) {
                return false;
            }
        } else {
            // In the case we cannot connect the maps in the transition tree (e.g.,
            // the clone also involves a proto transition) we cannot keep track of
            // representation dependencies. We can only allow the most generic target
            // representation. The same goes for field types.
            if !details.representation().MostGenericInPlaceChange().Equals(target_details.representation())
                || !IsAny(target_type)
            {
                return false;
            }
        }
        InternalIndex::op_inc(&raw mut begin_1);
    }
    true
}

pub unsafe fn CloneObjectSlowPath(
    isolate: *mut Isolate,
    source: DirectHandle_Object,
    flags: i32,
) -> MaybeDirectHandle_JSObject {
    let mut new_object = DirectHandle_JSObject::new();
    if (flags & ObjectLiteral::kHasNullPrototype as i32) != 0 {
        new_object = DirectHandle_JSObject::new_JSObject(Factory::NewJSObjectWithNullProto(Isolate::factory(isolate)));
    } else if IsJSObject(source.op_deref())
        && Map::OnlyHasSimpleProperties(
            HeapObject::map(
                &raw const (*Cast_JSObject_Object_Tagged(source.op_deref(), SourceLocation::CurrentIfDebug())
                    .op_arrow())
                .base
                .base,
            )
            .op_arrow(),
        )
    {
        let source_map = HeapObject::map(
            &raw const (*Cast_JSObject_Object_Tagged(source.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow())
                .base
                .base,
        );
        // TODO(olivf, chrome:1204540) It might be interesting to pick a map with
        // more properties, depending how many properties are added by the
        // surrounding literal.
        let properties: i32 = Map::GetInObjectProperties(source_map.op_arrow())
            .wrapping_sub(Map::UnusedInObjectProperties(source_map.op_arrow()));
        let map = DirectHandle_Map::new_Map(Factory::ObjectLiteralMapFromCache(
            Isolate::factory(isolate),
            DirectHandle_NativeContext::new_NativeContext(Isolate::native_context(isolate)),
            properties,
        ));
        new_object =
            DirectHandle_JSObject::new_JSObject(Factory::NewFastOrSlowJSObjectFromMap(Isolate::factory(isolate), map));
    } else {
        let constructor = DirectHandle_JSFunction::new_Tagged_JSFunction(
            Context::object_function(Isolate::native_context(isolate).op_arrow().op_arrow() as *const Context),
            isolate,
        );
        new_object = DirectHandle_JSObject::new_JSObject(Factory::NewJSObject(
            Isolate::factory(isolate),
            constructor,
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
    }
    if IsNullOrUndefined(source.op_deref()) {
        return MaybeDirectHandle_JSObject::new_JSObject_DirectHandle_JSObject(new_object);
    }
    if JSReceiver::SetOrCopyDataProperties(
        isolate,
        DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(new_object),
        source,
        kPropertyAdditionOrder,
        Vector_DirectHandle_Object::new(),
        false,
    )
    .IsEmpty()
    {
        return MaybeDirectHandle_JSObject::new();
    }
    MaybeDirectHandle_JSObject::new_JSObject_DirectHandle_JSObject(new_object)
}

pub unsafe fn Runtime_CloneObjectIC_Slow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_CloneObjectIC_Slow(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_CloneObjectIC_Slow(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let source = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    let flags = RuntimeArguments::smi_value_at(&raw const args, 1);
    let mut result__ = DirectHandle_JSObject::new();
    let isolate__ = isolate;
    if !CloneObjectSlowPath(isolate, source, flags).To_JSObject(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

pub unsafe fn GetCloneTargetMap_0(
    isolate: *mut Isolate,
    source_map: DirectHandle_Map,
    override_map: DirectHandle_Map,
) -> Tagged_Object {
    if !(*v8_flags.p()).clone_object_sidestep_transitions.to_bool() {
        return Tagged_Object::new_TaggedImpl_1_usize(SideStepTransition::Empty.base);
    }
    // Ensure we can follow the sidestep transition NativeContext-wise.
    if !Map::BelongsToSameNativeContextAs(source_map.op_arrow().op_arrow().op_arrow(), Isolate::context(isolate)) {
        return Tagged_Object::new_TaggedImpl_1_usize(SideStepTransition::Empty.base);
    }
    let mut result = Tagged_Object::new_TaggedImpl_1_usize(SideStepTransition::Empty.base);
    let mut transitions = TransitionsAccessor::new(isolate, source_map.op_deref(), false);
    if TransitionsAccessor::HasSideStepTransitions(&raw mut transitions) {
        result = TransitionsAccessor::GetSideStepTransition(&raw mut transitions, 0);
        if result.base.IsHeapObject() {
            // Exclude deprecated maps.
            let map = Cast_Map_HeapObject_Tagged(result.base.GetHeapObject(), SourceLocation::CurrentIfDebug());
            let is_valid: bool = !Map::is_deprecated(map.op_arrow());
            // In the case of object assign we need to check the prototype validity
            // cell on the override map. If the override map changed we cannot assume
            // that it is correct to set all properties without any getter/setter in
            // the prototype chain interfering.
            if is_valid {
                if result.base.IsHeapObject() {
                    let _cmp = CmpEQImpl_bc2e(
                        GetCloneModeForMapPreCheck(source_map, false, isolate),
                        fast_clone_object_mode::kMaybeSupported,
                    );
                    rt::check!(_cmp, V8_Fatal, c"GetCloneModeForMapPreCheck(source_map, false, isolate) == FastCloneObjectMode::kMaybeSupported");
                }
            } else {
                Tagged_Object::op_assign(&raw mut result, SideStepTransition::Empty.base);
            }
        }
    }
    result
}

pub unsafe fn GetCloneTargetMap_1(
    isolate: *mut Isolate,
    source_map: DirectHandle_Map,
    override_map: DirectHandle_Map,
) -> Tagged_Object {
    if !(*v8_flags.p()).clone_object_sidestep_transitions.to_bool() {
        return Tagged_Object::new_TaggedImpl_1_usize(SideStepTransition::Empty.base);
    }
    // Ensure we can follow the sidestep transition NativeContext-wise.
    if !Map::BelongsToSameNativeContextAs(source_map.op_arrow().op_arrow().op_arrow(), Isolate::context(isolate)) {
        return Tagged_Object::new_TaggedImpl_1_usize(SideStepTransition::Empty.base);
    }
    let mut result = Tagged_Object::new_TaggedImpl_1_usize(SideStepTransition::Empty.base);
    let mut transitions = TransitionsAccessor::new(isolate, source_map.op_deref(), false);
    if TransitionsAccessor::HasSideStepTransitions(&raw mut transitions) {
        result = TransitionsAccessor::GetSideStepTransition(&raw mut transitions, 1);
        if result.base.IsHeapObject() {
            // Exclude deprecated maps.
            let map = Cast_Map_HeapObject_Tagged(result.base.GetHeapObject(), SourceLocation::CurrentIfDebug());
            let mut is_valid: bool = !Map::is_deprecated(map.op_arrow());
            // In the case of object assign we need to check the prototype validity
            // cell on the override map. If the override map changed we cannot assume
            // that it is correct to set all properties without any getter/setter in
            // the prototype chain interfering.
            if is_valid {
                let validity_cell = TransitionsAccessor::GetSideStepTransition(
                    &raw mut transitions,
                    side_step_transition_kind::kObjectAssignValidityCell,
                );
                is_valid = validity_cell.base.IsHeapObject()
                    && Cell::maybe_value(
                        Cast_Cell_Object_Tagged(validity_cell, SourceLocation::CurrentIfDebug()).op_arrow(),
                    )
                    .base
                    .op_ne_0_usize(Map::kPrototypeChainInvalid.base);
            }
            if is_valid {
                if result.base.IsHeapObject() {
                    let _cmp = CmpEQImpl_bc2e(
                        GetCloneModeForMapPreCheck(source_map, false, isolate),
                        fast_clone_object_mode::kMaybeSupported,
                    );
                    rt::check!(_cmp, V8_Fatal, c"GetCloneModeForMapPreCheck(source_map, false, isolate) == FastCloneObjectMode::kMaybeSupported");
                }
            } else {
                Tagged_Object::op_assign(&raw mut result, SideStepTransition::Empty.base);
            }
        }
    }
    result
}

pub unsafe fn SetCloneTargetMap_0(
    isolate: *mut Isolate,
    source_map: DirectHandle_Map,
    new_target_map: DirectHandle_Map,
    override_map: DirectHandle_Map,
) {
    if !(*v8_flags.p()).clone_object_sidestep_transitions.to_bool() {
        return;
    }
    TransitionsAccessor::EnsureHasSideStepTransitions(isolate, source_map);
    let mut transitions = TransitionsAccessor::new(isolate, source_map.op_deref(), false);
    TransitionsAccessor::SetSideStepTransition(
        &raw mut transitions,
        0,
        Tagged_Object::new_TaggedImpl_1_usize(new_target_map.op_deref().base.base),
    );
}

pub unsafe fn SetCloneTargetMap_1(
    isolate: *mut Isolate,
    source_map: DirectHandle_Map,
    new_target_map: DirectHandle_Map,
    override_map: DirectHandle_Map,
) {
    if !(*v8_flags.p()).clone_object_sidestep_transitions.to_bool() {
        return;
    }
    let mut validity_cell = DirectHandle_Cell::new();
    validity_cell = DirectHandle_Cell::new_Cell(Cast_Cell_Union_Smi_Cell_Handle(
        Map::GetOrCreatePrototypeChainValidityCell(
            override_map,
            isolate,
            std::ptr::null_mut::<DirectHandle_PrototypeInfo>(),
        ),
        SourceLocation::CurrentIfDebug(),
    ));
    TransitionsAccessor::EnsureHasSideStepTransitions(isolate, source_map);
    let mut transitions = TransitionsAccessor::new(isolate, source_map.op_deref(), false);
    TransitionsAccessor::SetSideStepTransition(
        &raw mut transitions,
        1,
        Tagged_Object::new_TaggedImpl_1_usize(new_target_map.op_deref().base.base),
    );
    TransitionsAccessor::SetSideStepTransition(
        &raw mut transitions,
        side_step_transition_kind::kObjectAssignValidityCell,
        Tagged_Object::new_TaggedImpl_1_usize(validity_cell.op_deref().base.base),
    );
}

pub unsafe fn SetCloneTargetMapUnsupported_0(
    isolate: *mut Isolate,
    source_map: DirectHandle_Map,
    override_map: DirectHandle_Map,
) {
    if !(*v8_flags.p()).clone_object_sidestep_transitions.to_bool() {
        return;
    }
    // Adding this transition also ensures that when the source map field
    // generalizes, we also generalize the target map.
    TransitionsAccessor::EnsureHasSideStepTransitions(isolate, source_map);
    TransitionsAccessor::SetSideStepTransition(
        &mut TransitionsAccessor::new(isolate, source_map.op_deref(), false),
        0,
        Tagged_Object::new_TaggedImpl_1_usize(SideStepTransition::Unreachable.base),
    );
}

pub unsafe fn SetCloneTargetMapUnsupported_1(
    isolate: *mut Isolate,
    source_map: DirectHandle_Map,
    override_map: DirectHandle_Map,
) {
    if !(*v8_flags.p()).clone_object_sidestep_transitions.to_bool() {
        return;
    }
    // Adding this transition also ensures that when the source map field
    // generalizes, we also generalize the target map.
    TransitionsAccessor::EnsureHasSideStepTransitions(isolate, source_map);
    TransitionsAccessor::SetSideStepTransition(
        &mut TransitionsAccessor::new(isolate, source_map.op_deref(), false),
        1,
        Tagged_Object::new_TaggedImpl_1_usize(SideStepTransition::Unreachable.base),
    );
}

pub unsafe fn Runtime_CloneObjectIC_Miss(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_CloneObjectIC_Miss(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_CloneObjectIC_Miss(args: RuntimeArguments, mut isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let source = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    let flags = RuntimeArguments::smi_value_at(&raw const args, 1);
    if !MigrateDeprecated(isolate, source) {
        let maybe_vector = RuntimeArguments::at_HeapObject(&raw const args, 3);
        let mut nexus = optional_FeedbackNexus::new();
        if IsFeedbackVector_Tagged_HeapObject(maybe_vector.op_deref()) {
            let index = RuntimeArguments::tagged_index_value_at(&raw const args, 2);
            let mut slot = FeedbackVector::ToSlot(index as isize);
            optional_FeedbackNexus::emplace_Isolate_ptr_ref_a989(
                &raw mut nexus,
                &raw mut isolate,
                &mut Cast_FeedbackVector_HeapObject_Handle(maybe_vector, SourceLocation::CurrentIfDebug()),
                &raw mut slot,
            );
        }
        if !IsSmi_Tagged_Object(source.op_deref())
            && (!optional_FeedbackNexus::to_bool(&raw const nexus)
                || !FeedbackNexus::IsMegamorphic(optional_FeedbackNexus::op_arrow(&raw mut nexus)))
        {
            let mut null_proto_literal: bool = (flags & ObjectLiteral::kHasNullPrototype as i32) != 0;
            let mut source_map = Handle_Map::new_Tagged_Map_Isolate_ptr(
                HeapObject::map(
                    Cast_HeapObject_Object_DirectHandle(source, SourceLocation::CurrentIfDebug())
                        .op_arrow()
                        .op_arrow()
                        .op_arrow(),
                ),
                isolate,
            );
            // In case we are still slack tracking let's defer a decision. The fast
            // case does not support it.
            if !Map::IsInobjectSlackTrackingInProgress(source_map.op_arrow().op_arrow()) {
                let mut UpdateNexus = __RT_impl_Runtime_CloneObjectIC_Miss_Lambda_4318 {
                    nexus: &raw mut nexus,
                    source_map: &raw mut source_map,
                };
                let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
                let mut unsupported: bool = false;
                if !null_proto_literal {
                    let maybe_target =
                        GetCloneTargetMap_0(isolate, DirectHandle_Map::new_Map(source_map), DirectHandle_Map::new());
                    if maybe_target.base.op_eq_1_usize(SideStepTransition::Unreachable.base) {
                        unsupported = true;
                    } else if maybe_target.base.op_ne_1_usize(SideStepTransition::Empty.base) {
                        let target = handle_Map(
                            Cast_Map_HeapObject_Tagged(
                                maybe_target.base.GetHeapObject(),
                                SourceLocation::CurrentIfDebug(),
                            ),
                            isolate,
                        );
                        __RT_impl_Runtime_CloneObjectIC_Miss_Lambda_4318::call(
                            &raw const UpdateNexus,
                            Handle_Object::new_Map(target),
                        );
                        return Tagged_Object::new_TaggedImpl_1_usize(target.op_deref().base.base);
                    }
                }
                let clone_mode: FastCloneObjectMode = if unsupported {
                    fast_clone_object_mode::kNotSupported
                } else {
                    GetCloneModeForMap(DirectHandle_Map::new_Map(source_map), null_proto_literal, isolate)
                };
                let UpdateState = __RT_impl_Runtime_CloneObjectIC_Miss_Lambda_4343 {
                    UpdateNexus: &raw mut UpdateNexus,
                    source_map: &raw mut source_map,
                    null_proto_literal: &raw mut null_proto_literal,
                    isolate: &raw mut isolate,
                };
                match clone_mode {
                    fast_clone_object_mode::kIdenticalMap => {
                        __RT_impl_Runtime_CloneObjectIC_Miss_Lambda_4343::call(&raw const UpdateState, source_map);
                        // When returning a map the IC miss handler re-starts from the top.
                        return Tagged_Object::new_TaggedImpl_1_usize(source_map.op_deref().base.base);
                    }
                    fast_clone_object_mode::kEmptyObject => {
                        __RT_impl_Runtime_CloneObjectIC_Miss_Lambda_4318::call(
                            &raw const UpdateNexus,
                            Handle_Object::new_Smi(handle_Smi(Smi::zero(), isolate)),
                        );
                        let mut result__ = DirectHandle_JSObject::new();
                        let isolate__ = isolate;
                        if !CloneObjectSlowPath(isolate, source, flags).To_JSObject(&raw mut result__) {
                            return Tagged_Object::new_TaggedImpl_1_usize(
                                ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
                            );
                        }
                        return Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base);
                    }
                    fast_clone_object_mode::kDifferentMap => {
                        let mut res = DirectHandle_Object::new();
                        let isolate___2 = isolate;
                        if !CloneObjectSlowPath(isolate, source, flags).To_Object(&raw mut res) {
                            return Tagged_Object::new_TaggedImpl_1_usize(
                                ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
                            );
                        }
                        let result_map = Handle_Map::new_Tagged_Map_Isolate_ptr(
                            HeapObject::map(
                                Cast_HeapObject_Object_DirectHandle(res, SourceLocation::CurrentIfDebug())
                                    .op_arrow()
                                    .op_arrow()
                                    .op_arrow(),
                            ),
                            isolate,
                        );
                        if Map::IsInobjectSlackTrackingInProgress(result_map.op_arrow().op_arrow()) {
                            return res.op_deref();
                        }
                        if CanFastCloneObjectToObjectLiteral(
                            DirectHandle_Map::new_Map(source_map),
                            DirectHandle_Map::new_Map(result_map),
                            DirectHandle_Map::new(),
                            null_proto_literal,
                            isolate,
                        ) {
                            __RT_impl_Runtime_CloneObjectIC_Miss_Lambda_4343::call(&raw const UpdateState, result_map);
                        } else {
                            if CanCacheCloneTargetMapTransition(
                                DirectHandle_Map::new_Map(source_map),
                                optional_DirectHandle_Map::new(),
                                null_proto_literal,
                                isolate,
                            ) {
                                SetCloneTargetMapUnsupported_0(
                                    isolate,
                                    DirectHandle_Map::new_Map(source_map),
                                    DirectHandle_Map::new(),
                                );
                            }
                            if optional_FeedbackNexus::to_bool(&raw const nexus) {
                                FeedbackNexus::ConfigureMegamorphic(optional_FeedbackNexus::op_arrow(&raw mut nexus));
                            }
                        }
                        return res.op_deref();
                    }
                    fast_clone_object_mode::kNotSupported => {}
                    fast_clone_object_mode::kMaybeSupported => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    _ => {}
                }
                if optional_FeedbackNexus::to_bool(&raw const nexus) {
                    FeedbackNexus::ConfigureMegamorphic(optional_FeedbackNexus::op_arrow(&raw mut nexus));
                }
            }
        }
    }
    let mut result___2 = DirectHandle_JSObject::new();
    let isolate___3 = isolate;
    if !CloneObjectSlowPath(isolate, source, flags).To_JSObject(&raw mut result___2) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result___2.op_deref().base.base)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __RT_impl_Runtime_CloneObjectIC_Miss_Lambda_4318 {
    pub nexus: *mut optional_FeedbackNexus,
    pub source_map: *mut Handle_Map,
}

impl __RT_impl_Runtime_CloneObjectIC_Miss_Lambda_4318 {
    #[inline]
    pub unsafe fn call(this: *const Self, target_map: Handle_Object) {
        if !optional_FeedbackNexus::to_bool((*this).nexus) {
            return;
        }
        FeedbackNexus::ConfigureCloneObject(
            optional_FeedbackNexus::op_arrow((*this).nexus),
            DirectHandle_Map::new_Map(*(*this).source_map),
            &MaybeObjectHandle::new_Handle_Object(target_map),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __RT_impl_Runtime_CloneObjectIC_Miss_Lambda_4343 {
    pub UpdateNexus: *mut __RT_impl_Runtime_CloneObjectIC_Miss_Lambda_4318,
    pub source_map: *mut Handle_Map,
    pub null_proto_literal: *mut bool,
    pub isolate: *mut *mut Isolate,
}

impl __RT_impl_Runtime_CloneObjectIC_Miss_Lambda_4343 {
    #[inline]
    pub unsafe fn call(this: *const Self, target_map: Handle_Map) {
        __RT_impl_Runtime_CloneObjectIC_Miss_Lambda_4318::call((*this).UpdateNexus, Handle_Object::new_Map(target_map));
        if CanCacheCloneTargetMapTransition(
            DirectHandle_Map::new_Map(*(*this).source_map),
            optional_DirectHandle_Map::new_Handle_Map_ref_0(target_map),
            *(*this).null_proto_literal,
            *(*this).isolate,
        ) {
            SetCloneTargetMap_0(
                *(*this).isolate,
                DirectHandle_Map::new_Map(*(*this).source_map),
                DirectHandle_Map::new_Map(target_map),
                DirectHandle_Map::new(),
            );
        }
    }
}

pub unsafe fn Runtime_StoreCallbackProperty(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_StoreCallbackProperty(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StoreCallbackProperty(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let receiver = DirectHandle_JSObject::new_JSObject(RuntimeArguments::at_JSObject(&raw const args, 0));
    let holder = DirectHandle_JSObject::new_JSObject(RuntimeArguments::at_JSObject(&raw const args, 1));
    let info = DirectHandle_AccessorInfo::new_AccessorInfo(RuntimeArguments::at_AccessorInfo(&raw const args, 2));
    let name = DirectHandle_Name::new_Name(RuntimeArguments::at_Name(&raw const args, 3));
    let value = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 4));
    let _scope = rt::scoped(HandleScope::new(isolate));
    let should_throw = Nothing_ShouldThrow();
    rt::local!(arguments, PropertyCallbackArguments);
    PropertyCallbackArguments::ctor_Maybe_ShouldThrow(arguments, isolate, holder.op_deref(), should_throw);
    let _arguments = rt::guard(arguments);
    let result = PropertyCallbackArguments::CallAccessorSetter(arguments, isolate, info, name, value);
    let isolate__ = isolate;
    if Isolate::has_exception(isolate__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    if !result && GetShouldThrow(isolate, should_throw) == kThrowOnError {
        let isolate___2 = isolate;
        return Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_ad08(
                    Isolate::factory(isolate___2),
                    message_template::kStrictCannotSetProperty,
                    name,
                    receiver,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    value.op_deref()
}

pub unsafe fn MaybeCanCloneObjectForObjectAssign(
    source: DirectHandle_JSReceiver,
    source_map: DirectHandle_Map,
    target: DirectHandle_JSReceiver,
    isolate: *mut Isolate,
) -> bool {
    let clone_mode = GetCloneModeForMap(source_map, false, isolate);
    match clone_mode {
        fast_clone_object_mode::kIdenticalMap | fast_clone_object_mode::kDifferentMap => {}
        fast_clone_object_mode::kNotSupported => return false,
        fast_clone_object_mode::kEmptyObject | fast_clone_object_mode::kMaybeSupported => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        _ => {}
    }
    // We need to be sure that there are no setters or other nastiness installed
    // on the Object.prototype which clash with the properties we intende to copy.
    let mut keys = DirectHandle_FixedArray::new();
    let res = KeyAccumulator::GetKeys_Isolate_ptr(
        isolate,
        source,
        key_collection_mode::kOwnOnly,
        ONLY_ENUMERABLE,
        get_keys_conversion::kKeepNumbers,
        false,
        false,
    );
    rt::check!(res.ToHandle_FixedArray_DirectHandle_FixedArray_ptr(&raw mut keys), V8_Fatal, c"res.ToHandle(&keys)");
    let keys_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
        &raw const (*keys.op_arrow().op_arrow().op_arrow()).base.base,
    ));
    for i in 0..keys_len {
        let next_key = Handle_Object::new_Tagged_Object_Isolate_ptr(
            TaggedArrayBase_FixedArray_Object::get(
                keys.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                i,
            ),
            isolate,
        );
        rt::local!(key, PropertyKey);
        PropertyKey::ctor_Object_Handle(key, isolate, next_key);
        rt::local!(it, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
            it,
            isolate,
            DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(target),
            *key,
            LookupIterator::DEFAULT,
        );
        match LookupIterator::state(it) {
            LookupIterator::NOT_FOUND => continue,
            LookupIterator::DATA => {
                if (LookupIterator::property_attributes(it) as i32 & READ_ONLY as i32) != 0 {
                    return false;
                }
                continue;
            }
            LookupIterator::MODULE_NAMESPACE
            | LookupIterator::INTERCEPTOR
            | LookupIterator::TRANSITION
            | LookupIterator::ACCESS_CHECK
            | LookupIterator::JSPROXY
            | LookupIterator::WASM_OBJECT
            | LookupIterator::TYPED_ARRAY_INDEX_NOT_FOUND
            | LookupIterator::ACCESSOR => return false,
            LookupIterator::STRING_LOOKUP_START_OBJECT => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code");
    }
    true
}

pub unsafe fn Runtime_ObjectAssignTryFastcase(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ObjectAssignTryFastcase(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ObjectAssignTryFastcase(
    args: RuntimeArguments,
    mut isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let source = Cast_JSReceiver_Object_Handle(
        RuntimeArguments::at_Object(&raw const args, 0),
        SourceLocation::CurrentIfDebug(),
    );
    let target = Cast_JSReceiver_Object_Handle(
        RuntimeArguments::at_Object(&raw const args, 1),
        SourceLocation::CurrentIfDebug(),
    );
    let mut source_map = handle_Map(HeapObject::map(source.op_arrow().op_arrow() as *const HeapObject), isolate);
    let mut target_map = handle_Map(HeapObject::map(target.op_arrow().op_arrow() as *const HeapObject), isolate);
    let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
    let maybe_clone_target =
        GetCloneTargetMap_1(isolate, DirectHandle_Map::new_Map(source_map), DirectHandle_Map::new_Map(target_map));
    if maybe_clone_target.base.op_eq_1_usize(SideStepTransition::Unreachable.base) {
        return Tagged_Object::new_TaggedImpl_1_usize(roots.undefined_value().base.base.base);
    } else if maybe_clone_target.base.op_ne_1_usize(SideStepTransition::Empty.base) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            Cast_Map_HeapObject_Tagged(maybe_clone_target.base.GetHeapObject(), SourceLocation::CurrentIfDebug())
                .base
                .base,
        );
    }
    let UpdateCache = __RT_impl_Runtime_ObjectAssignTryFastcase_Lambda_4535 {
        source_map: &raw mut source_map,
        isolate: &raw mut isolate,
        target_map: &raw mut target_map,
    };
    let UpdateCacheNotClonable = __RT_impl_Runtime_ObjectAssignTryFastcase_Lambda_4542 {
        source_map: &raw mut source_map,
        isolate: &raw mut isolate,
        target_map: &raw mut target_map,
    };
    // In case we are still slack tracking let's defer a decision. The fast case
    // does not support it.
    if Map::IsInobjectSlackTrackingInProgress(source_map.op_arrow().op_arrow())
        || Map::IsInobjectSlackTrackingInProgress(target_map.op_arrow().op_arrow())
    {
        return Tagged_Object::new_TaggedImpl_1_usize(roots.undefined_value().base.base.base);
    }
    if MaybeCanCloneObjectForObjectAssign(
        DirectHandle_JSReceiver::new_JSReceiver(source),
        DirectHandle_Map::new_Map(source_map),
        DirectHandle_JSReceiver::new_JSReceiver(target),
        isolate,
    ) {
        rt::check!(
            Map::OnlyHasSimpleProperties(HeapObject::map(target.op_arrow().op_arrow() as *const HeapObject).op_arrow()),
            V8_Fatal,
            c"target->map()->OnlyHasSimpleProperties()"
        );
        let res = JSReceiver::SetOrCopyDataProperties(
            isolate,
            DirectHandle_JSReceiver::new_JSReceiver(target),
            DirectHandle_Object::new_JSReceiver(source),
            kEnumerationOrder,
            Vector_DirectHandle_Object::new(),
            true,
        );
        let clone_target_map = handle_Map(HeapObject::map(target.op_arrow().op_arrow() as *const HeapObject), isolate);
        if Map::IsInobjectSlackTrackingInProgress(clone_target_map.op_arrow().op_arrow()) {
            return Tagged_Object::new_TaggedImpl_1_usize(roots.true_value().base.base.base);
        }
        if CanFastCloneObjectToObjectLiteral(
            DirectHandle_Map::new_Map(source_map),
            DirectHandle_Map::new_Map(clone_target_map),
            DirectHandle_Map::new_Map(target_map),
            false,
            isolate,
        ) {
            rt::check!(
                Map::OnlyHasSimpleProperties(
                    HeapObject::map(target.op_arrow().op_arrow() as *const HeapObject).op_arrow()
                ),
                V8_Fatal,
                c"target->map()->OnlyHasSimpleProperties()"
            );
            __RT_impl_Runtime_ObjectAssignTryFastcase_Lambda_4535::call(&raw const UpdateCache, clone_target_map);
        } else {
            __RT_impl_Runtime_ObjectAssignTryFastcase_Lambda_4542::call(&raw const UpdateCacheNotClonable);
        }
        // We already did the copying here. Thus, returning true to cause the
        // CSA builtin to skip assigning anything.
        return Tagged_Object::new_TaggedImpl_1_usize(roots.true_value().base.base.base);
    }
    __RT_impl_Runtime_ObjectAssignTryFastcase_Lambda_4542::call(&raw const UpdateCacheNotClonable);
    Tagged_Object::new_TaggedImpl_1_usize(roots.undefined_value().base.base.base)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __RT_impl_Runtime_ObjectAssignTryFastcase_Lambda_4535 {
    pub source_map: *mut Handle_Map,
    pub isolate: *mut *mut Isolate,
    pub target_map: *mut Handle_Map,
}

impl __RT_impl_Runtime_ObjectAssignTryFastcase_Lambda_4535 {
    #[inline]
    pub unsafe fn call(this: *const Self, clone_target_map: Handle_Map) {
        if CanCacheCloneTargetMapTransition(
            DirectHandle_Map::new_Map(*(*this).source_map),
            optional_DirectHandle_Map::new_Handle_Map_ref_0(clone_target_map),
            false,
            *(*this).isolate,
        ) {
            SetCloneTargetMap_1(
                *(*this).isolate,
                DirectHandle_Map::new_Map(*(*this).source_map),
                DirectHandle_Map::new_Map(clone_target_map),
                DirectHandle_Map::new_Map(*(*this).target_map),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __RT_impl_Runtime_ObjectAssignTryFastcase_Lambda_4542 {
    pub source_map: *mut Handle_Map,
    pub isolate: *mut *mut Isolate,
    pub target_map: *mut Handle_Map,
}

impl __RT_impl_Runtime_ObjectAssignTryFastcase_Lambda_4542 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if CanCacheCloneTargetMapTransition(
            DirectHandle_Map::new_Map(*(*this).source_map),
            optional_DirectHandle_Map::new(),
            false,
            *(*this).isolate,
        ) {
            SetCloneTargetMapUnsupported_1(
                *(*this).isolate,
                DirectHandle_Map::new_Map(*(*this).source_map),
                DirectHandle_Map::new_Map(*(*this).target_map),
            );
        }
    }
}

pub unsafe fn Runtime_LoadPropertyPastInterceptor(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_LoadPropertyPastInterceptor(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_LoadPropertyPastInterceptor(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let name = DirectHandle_Name::new_Name(RuntimeArguments::at_Name(&raw const args, 0));
    let receiver = DirectHandle_JSAny::new_JSAny(RuntimeArguments::at_JSAny(&raw const args, 1));
    let holder = DirectHandle_JSObject::new_JSObject(RuntimeArguments::at_JSObject(&raw const args, 2));
    let interceptor =
        DirectHandle_InterceptorInfo::new_InterceptorInfo(RuntimeArguments::at_InterceptorInfo(&raw const args, 3));
    // If the interceptor hasn't handled the store request then
    //  - for non-masking interceptor the lookup is over,
    //  - for masking interceptor the store lookup needs to be proceed past the
    //    interceptor.
    if !InterceptorInfo::non_masking(interceptor.op_arrow().op_arrow().op_arrow()) {
        rt::local!(it, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8d631(
            it,
            isolate,
            receiver,
            name,
            DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(holder),
            LookupIterator::DEFAULT,
        );
        // Skip any lookup work until we hit the interceptor.
        while LookupIterator::state(it) != LookupIterator::INTERCEPTOR {
            rt::check!(LookupIterator::IsFound(it), V8_Fatal, c"it.IsFound()");
            LookupIterator::Next(it);
        }
        // Skip past the interceptor.
        LookupIterator::Next(it);
        let mut result = DirectHandle_Object::new();
        let isolate__ = isolate;
        if !Object::GetProperty(it, false).To_Object_DirectHandle_Object_ptr(&raw mut result) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
            );
        }
        if LookupIterator::IsFound(it) {
            return result.op_deref();
        }
    }
    let slot = RuntimeArguments::tagged_index_value_at(&raw const args, 4);
    let vector =
        DirectHandle_FeedbackVector::new_FeedbackVector(RuntimeArguments::at_FeedbackVector(&raw const args, 5));
    let vector_slot = FeedbackVector::ToSlot(slot as isize);
    let slot_kind = FeedbackVector::GetKind(vector.op_arrow().op_arrow().op_arrow(), vector_slot);
    // It could actually be any kind of load IC slot here but the predicate
    // handles all the cases properly.
    if !LoadIC::ShouldThrowReferenceError_FeedbackSlotKind(slot_kind) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    let isolate___2 = isolate;
    Isolate::Throw(
        isolate___2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewReferenceError_DirectHandle_Name(
                Isolate::factory(isolate___2),
                message_template::kNotDefined,
                name,
            )
            .op_deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub unsafe fn Runtime_StorePropertyPastInterceptor(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_StorePropertyPastInterceptor(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StorePropertyPastInterceptor(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    let receiver = DirectHandle_JSObject::new_JSObject(RuntimeArguments::at_JSObject(&raw const args, 1));
    let name = DirectHandle_Name::new_Name(RuntimeArguments::at_Name(&raw const args, 2));
    let interceptor =
        DirectHandle_InterceptorInfo::new_InterceptorInfo(RuntimeArguments::at_InterceptorInfo(&raw const args, 3));
    let holder = receiver;
    let non_masking = InterceptorInfo::non_masking(interceptor.op_arrow().op_arrow().op_arrow());
    // If the interceptor hasn't handled the store request then
    //  - for non-masking interceptor the lookup is over and we should proceed
    //    adding property to the receiver,
    //  - for masking interceptor the store lookup needs to be proceed past the
    //    interceptor.
    let config: LookupIterator_Configuration =
        if non_masking { LookupIterator::OWN_SKIP_INTERCEPTOR } else { LookupIterator::DEFAULT };
    rt::local!(it, LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8d631(
        it,
        isolate,
        DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(receiver),
        name,
        DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(holder),
        config,
    );
    // Skip past any access check on the receiver - they were already done
    // by the IC dispatcher.
    while LookupIterator::state(it) == LookupIterator::ACCESS_CHECK {
        LookupIterator::Next(it);
    }
    if !non_masking {
        LookupIterator::Next(it);
    }
    if Object::SetProperty(it, value, store_origin::kNamed, Nothing_ShouldThrow()).IsEmpty() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    value.op_deref()
}

pub unsafe fn Runtime_LoadElementWithInterceptor(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_LoadElementWithInterceptor(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_LoadElementWithInterceptor(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // TODO(verwaest): This should probably get the holder and receiver as input.
    let _scope = rt::scoped(HandleScope::new(isolate));
    let holder = DirectHandle_JSObject::new_JSObject(RuntimeArguments::at_JSObject(&raw const args, 0));
    // This function is called only for receiver-is-holder case.
    let receiver = holder;
    let index = RuntimeArguments::smi_value_at(&raw const args, 1) as u32;
    let interceptor = DirectHandle_InterceptorInfo::new_Tagged_InterceptorInfo(
        JSObject::GetIndexedInterceptor(holder.op_arrow().op_arrow().op_arrow()),
        isolate,
    );
    rt::local!(arguments, PropertyCallbackArguments);
    PropertyCallbackArguments::ctor(arguments, isolate, holder.op_deref());
    let _arguments = rt::guard(arguments);
    let mut result = DirectHandle_Object::new_JSAny_DirectHandle_JSAny(PropertyCallbackArguments::CallIndexedGetter(
        arguments,
        isolate,
        interceptor,
        index,
    ));
    let isolate__ = isolate;
    if Isolate::has_exception(isolate__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    if result.is_null() {
        rt::local!(it, LookupIterator);
        LookupIterator::ctor_DirectHandle_JSAny(
            it,
            isolate,
            DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(receiver),
            index as usize,
            DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(holder),
            LookupIterator::DEFAULT,
        );
        LookupIterator::Next(it);
        let isolate___2 = isolate;
        if !Object::GetProperty(it, false).To_Object_DirectHandle_Object_ptr(&raw mut result) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
            );
        }
    }
    result.op_deref()
}

pub unsafe fn Runtime_KeyedHasIC_Miss(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_KeyedHasIC_Miss(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_KeyedHasIC_Miss(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let receiver = RuntimeArguments::at_JSAny(&raw const args, 0);
    let key = RuntimeArguments::at_Object(&raw const args, 1);
    let slot = RuntimeArguments::tagged_index_value_at(&raw const args, 2);
    let maybe_vector = RuntimeArguments::at_HeapObject(&raw const args, 3);
    let mut vector = Handle_FeedbackVector::new();
    if !IsUndefined_Tagged_HeapObject(maybe_vector.op_deref()) {
        vector = Cast_FeedbackVector_HeapObject_Handle(maybe_vector, SourceLocation::CurrentIfDebug());
    }
    let vector_slot = FeedbackVector::ToSlot(slot as isize);
    rt::local!(ic, KeyedLoadIC);
    KeyedLoadIC::ctor(ic, isolate, vector, vector_slot, feedback_slot_kind::kHasKeyed);
    let _ic = rt::guard(ic);
    IC::UpdateState(ic as *mut IC, DirectHandle_Object::new_JSAny(receiver), DirectHandle_Object::new_Object(key));
    let mut result__ = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !KeyedLoadIC::Load(ic, receiver, key).To_Object(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result__.op_deref()
}

pub unsafe fn Runtime_HasElementWithInterceptor(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_HasElementWithInterceptor(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_HasElementWithInterceptor(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let holder = DirectHandle_JSObject::new_JSObject(RuntimeArguments::at_JSObject(&raw const args, 0));
    let index = RuntimeArguments::smi_value_at(&raw const args, 1) as u32;
    {
        let interceptor = DirectHandle_InterceptorInfo::new_Tagged_InterceptorInfo(
            JSObject::GetIndexedInterceptor(holder.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        rt::local!(arguments, PropertyCallbackArguments);
        PropertyCallbackArguments::ctor(arguments, isolate, holder.op_deref());
        let _arguments = rt::guard(arguments);
        if InterceptorInfo::has_query(interceptor.op_arrow().op_arrow().op_arrow()) {
            let result = PropertyCallbackArguments::CallIndexedQuery(arguments, isolate, interceptor, index);
            let isolate__ = isolate;
            if Isolate::has_exception(isolate__) {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
                );
            }
            if !result.is_null() {
                let mut value: i32 = 0;
                rt::check!(
                    Object::ToInt32(result.op_deref(), &raw mut value),
                    V8_Fatal,
                    c"Object::ToInt32(*result, &value)"
                );
                // TODO(ishell): PropertyAttributes::ABSENT is not exposed in the Api,
                // so it can't be officially returned. We should fix the tests instead.
                if value == ABSENT as i32 {
                    return Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate).false_value().base.base.base,
                    );
                }
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).true_value().base.base.base,
                );
            }
        } else if InterceptorInfo::has_getter(interceptor.op_arrow().op_arrow().op_arrow()) {
            let result = DirectHandle_Object::new_JSAny_DirectHandle_JSAny(
                PropertyCallbackArguments::CallIndexedGetter(arguments, isolate, interceptor, index),
            );
            let isolate___2 = isolate;
            if Isolate::has_exception(isolate___2) {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
                );
            }
            if !result.is_null() {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).true_value().base.base.base,
                );
            }
        }
    }
    rt::local!(it, LookupIterator);
    LookupIterator::ctor_DirectHandle_JSAny(
        it,
        isolate,
        DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(holder),
        index as usize,
        DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(holder),
        LookupIterator::DEFAULT,
    );
    LookupIterator::Next(it);
    let maybe = JSReceiver::HasProperty(it);
    if maybe.IsNothing() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate)
            .boolean_value(Maybe_bool::FromJust_const(&raw const maybe))
            .base
            .base
            .base,
    )
}

pub type NamedPropertyType = bool;
pub mod named_property_type {
    pub const kNotOwn: bool = false;
    pub const kOwn: bool = true;
}

pub type CallerFrameType = u8;
pub mod caller_frame_type {
    pub const kAny: u8 = 0;
    pub const kBaseline: u8 = 1;
}

pub static IC_TYPE_INFO: rt::Const<rt::TypeInfo> = rt::Const::new(rt::TypeInfo::new(c"N2v88internal2ICE"));

//
// IC is the base class for LoadIC, StoreIC, KeyedLoadIC, and KeyedStoreIC.
//
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IC_vtable {
    pub destroy: unsafe fn(*mut IC),
    pub delete: unsafe fn(*mut IC),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IC {
    pub vptr: *const rt::Table,
    pub isolate_: *mut Isolate,
    pub vector_set_: bool,
    pub old_state_: InlineCacheState,
    pub state_: InlineCacheState,
    pub kind_: FeedbackSlotKind,
    pub lookup_start_object_map_: Handle_Map,
    pub accessor_: MaybeHandle_Object,
    pub target_maps_: MapHandles,
    pub target_maps_set_: bool,
    pub caller_frame_type_: CallerFrameType,
    pub slow_stub_reason_: *const i8,
    pub nexus_: FeedbackNexus,
}

pub static IC_VTABLE: rt::Const<(rt::VTable<IC_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: IC_TYPE_INFO.p(),
    slots: IC_vtable {
        destroy: IC::dtor,
        delete: |p0| unsafe {
            IC::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl IC {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const IC_VTABLE.0.0.slots as *const rt::Table;
        MapHandles::dtor(&raw mut (*this).target_maps_);
    }

    #[inline]
    pub unsafe fn state(this: *const Self) -> InlineCacheState { (*this).state_ }

    #[inline]
    pub unsafe fn MarkRecomputeHandler(this: *mut Self, name: DirectHandle_Object) {
        (*this).old_state_ = (*this).state_;
        (*this).state_ = inline_cache_state::RECOMPUTE_HANDLER;
    }

    #[inline]
    pub unsafe fn IsAnyHas(this: *const Self) -> bool { Self::IsKeyedHasIC(this) }

    #[inline]
    pub unsafe fn IsAnyLoad(this: *const Self) -> bool {
        Self::IsLoadIC(this) || Self::IsLoadGlobalIC(this) || Self::IsKeyedLoadIC(this)
    }

    #[inline]
    pub unsafe fn IsAnyDefineOwn(this: *const Self) -> bool {
        Self::IsDefineNamedOwnIC(this) || Self::IsDefineKeyedOwnIC(this)
    }

    #[inline]
    pub unsafe fn set_slow_stub_reason(this: *mut Self, reason: *const i8) { (*this).slow_stub_reason_ = reason; }

    #[inline]
    pub unsafe fn set_accessor(this: *mut Self, accessor: Handle_Object) {
        (*this).accessor_ = MaybeHandle_Object::new_Object(accessor);
    }

    #[inline]
    pub unsafe fn accessor(this: *const Self) -> MaybeHandle_Object { (*this).accessor_ }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate_ }

    #[inline]
    pub unsafe fn is_vector_set(this: *mut Self) -> bool { (*this).vector_set_ }

    #[inline]
    pub unsafe fn kind(this: *const Self) -> FeedbackSlotKind { (*this).kind_ }

    #[inline]
    pub unsafe fn IsGlobalIC(this: *const Self) -> bool { Self::IsLoadGlobalIC(this) || Self::IsStoreGlobalIC(this) }

    #[inline]
    pub unsafe fn IsLoadIC(this: *const Self) -> bool { IsLoadICKind((*this).kind_) }

    #[inline]
    pub unsafe fn IsLoadGlobalIC(this: *const Self) -> bool { IsLoadGlobalICKind((*this).kind_) }

    #[inline]
    pub unsafe fn IsKeyedLoadIC(this: *const Self) -> bool { IsKeyedLoadICKind((*this).kind_) }

    #[inline]
    pub unsafe fn IsStoreGlobalIC(this: *const Self) -> bool { IsStoreGlobalICKind((*this).kind_) }

    #[inline]
    pub unsafe fn IsDefineNamedOwnIC(this: *const Self) -> bool { IsDefineNamedOwnICKind((*this).kind_) }

    #[inline]
    pub unsafe fn IsStoreInArrayLiteralIC(this: *const Self) -> bool { IsStoreInArrayLiteralICKind((*this).kind_) }

    #[inline]
    pub unsafe fn IsKeyedStoreIC(this: *const Self) -> bool { IsKeyedStoreICKind((*this).kind_) }

    #[inline]
    pub unsafe fn IsKeyedHasIC(this: *const Self) -> bool { IsKeyedHasICKind((*this).kind_) }

    #[inline]
    pub unsafe fn IsDefineKeyedOwnIC(this: *const Self) -> bool { IsDefineKeyedOwnICKind((*this).kind_) }

    #[inline]
    pub unsafe fn is_keyed(this: *const Self) -> bool {
        Self::IsKeyedLoadIC(this)
            || Self::IsKeyedStoreIC(this)
            || Self::IsStoreInArrayLiteralIC(this)
            || Self::IsKeyedHasIC(this)
            || Self::IsDefineKeyedOwnIC(this)
    }

    #[inline]
    pub unsafe fn lookup_start_object_map(this: *mut Self) -> Handle_Map { (*this).lookup_start_object_map_ }

    #[inline]
    pub unsafe fn FirstTargetMap(this: *mut Self) -> Tagged_Map {
        Self::FindTargetMaps(this);
        if !MapHandles::empty(&raw const (*this).target_maps_) {
            (*MapHandles::op_index(&raw mut (*this).target_maps_, 0)).op_deref()
        } else {
            Tagged_Map::new()
        }
    }

    #[inline]
    pub unsafe fn nexus_const(this: *const Self) -> *const FeedbackNexus { &raw const (*this).nexus_ }

    #[inline]
    pub unsafe fn nexus(this: *mut Self) -> *mut FeedbackNexus { &raw mut (*this).nexus_ }

    #[inline]
    pub unsafe fn caller_frame_type(this: *const Self) -> CallerFrameType { (*this).caller_frame_type_ }

    #[inline]
    pub unsafe fn FindTargetMaps(this: *mut Self) {
        if (*this).target_maps_set_ {
            return;
        }
        (*this).target_maps_set_ = true;
        FeedbackNexus::ExtractMaps(Self::nexus(this), &raw mut (*this).target_maps_);
    }
}

pub static LoadIC_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6LoadICE", IC_TYPE_INFO.p()));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadIC {
    pub base: IC,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadIC_vtable {
    pub destroy: unsafe fn(*mut LoadIC),
    pub delete: unsafe fn(*mut LoadIC),
}

impl rt::Destroy for LoadIC {
    #[inline(always)]
    unsafe fn destroy(this: *mut LoadIC) { LoadIC::dtor(this) }
}

pub static LoadIC_VTABLE: rt::Const<(rt::VTable<LoadIC_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: LoadIC_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: LoadIC_vtable {
        destroy: LoadIC::dtor,
        delete: |p0| unsafe {
            LoadIC::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl LoadIC {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IC::dtor(this as *mut IC); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        vector: Handle_FeedbackVector,
        slot: FeedbackSlot,
        kind: FeedbackSlotKind,
        caller_frame_type: CallerFrameType,
    ) {
        IC::ctor(this as *mut IC, isolate, vector, slot, kind, caller_frame_type);
        (*this).base.vptr = &raw const LoadIC_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn ShouldThrowReferenceError_FeedbackSlotKind(kind: FeedbackSlotKind) -> bool {
        kind == feedback_slot_kind::kLoadGlobalNotInsideTypeof
    }

    #[inline]
    pub unsafe fn ShouldThrowReferenceError(this: *const Self) -> bool {
        Self::ShouldThrowReferenceError_FeedbackSlotKind(IC::kind(this as *const IC))
    }
}

pub static LoadGlobalIC_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal12LoadGlobalICE", LoadIC_TYPE_INFO.p() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadGlobalIC {
    pub base: LoadIC,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadGlobalIC_vtable {
    pub destroy: unsafe fn(*mut LoadGlobalIC),
    pub delete: unsafe fn(*mut LoadGlobalIC),
}

impl rt::Destroy for LoadGlobalIC {
    #[inline(always)]
    unsafe fn destroy(this: *mut LoadGlobalIC) { LoadGlobalIC::dtor(this) }
}

pub static LoadGlobalIC_VTABLE: rt::Const<(rt::VTable<LoadGlobalIC_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: LoadGlobalIC_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: LoadGlobalIC_vtable {
        destroy: LoadGlobalIC::dtor,
        delete: |p0| unsafe {
            LoadGlobalIC::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl LoadGlobalIC {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoadIC::dtor(this as *mut LoadIC); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        vector: Handle_FeedbackVector,
        slot: FeedbackSlot,
        kind: FeedbackSlotKind,
    ) {
        LoadIC::ctor(this as *mut LoadIC, isolate, vector, slot, kind, caller_frame_type::kAny);
        (*this).base.base.vptr = &raw const LoadGlobalIC_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static KeyedLoadIC_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal11KeyedLoadICE", LoadIC_TYPE_INFO.p() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyedLoadIC {
    pub base: LoadIC,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyedLoadIC_vtable {
    pub destroy: unsafe fn(*mut KeyedLoadIC),
    pub delete: unsafe fn(*mut KeyedLoadIC),
}

impl rt::Destroy for KeyedLoadIC {
    #[inline(always)]
    unsafe fn destroy(this: *mut KeyedLoadIC) { KeyedLoadIC::dtor(this) }
}

pub static KeyedLoadIC_VTABLE: rt::Const<(rt::VTable<KeyedLoadIC_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: KeyedLoadIC_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: KeyedLoadIC_vtable {
        destroy: KeyedLoadIC::dtor,
        delete: |p0| unsafe {
            KeyedLoadIC::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl KeyedLoadIC {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoadIC::dtor(this as *mut LoadIC); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        vector: Handle_FeedbackVector,
        slot: FeedbackSlot,
        kind: FeedbackSlotKind,
    ) {
        LoadIC::ctor(this as *mut LoadIC, isolate, vector, slot, kind, caller_frame_type::kAny);
        (*this).base.base.vptr = &raw const KeyedLoadIC_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static StoreIC_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal7StoreICE", IC_TYPE_INFO.p()));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreIC {
    pub base: IC,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreIC_vtable {
    pub destroy: unsafe fn(*mut StoreIC),
    pub delete: unsafe fn(*mut StoreIC),
}

impl rt::Destroy for StoreIC {
    #[inline(always)]
    unsafe fn destroy(this: *mut StoreIC) { StoreIC::dtor(this) }
}

pub static StoreIC_VTABLE: rt::Const<(rt::VTable<StoreIC_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: StoreIC_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: StoreIC_vtable {
        destroy: StoreIC::dtor,
        delete: |p0| unsafe {
            StoreIC::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl StoreIC {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IC::dtor(this as *mut IC); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        vector: Handle_FeedbackVector,
        slot: FeedbackSlot,
        kind: FeedbackSlotKind,
    ) {
        IC::ctor(this as *mut IC, isolate, vector, slot, kind, caller_frame_type::kAny);
        (*this).base.vptr = &raw const StoreIC_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static StoreGlobalIC_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal13StoreGlobalICE", StoreIC_TYPE_INFO.p() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreGlobalIC {
    pub base: StoreIC,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreGlobalIC_vtable {
    pub destroy: unsafe fn(*mut StoreGlobalIC),
    pub delete: unsafe fn(*mut StoreGlobalIC),
}

impl rt::Destroy for StoreGlobalIC {
    #[inline(always)]
    unsafe fn destroy(this: *mut StoreGlobalIC) { StoreGlobalIC::dtor(this) }
}

pub static StoreGlobalIC_VTABLE: rt::Const<(rt::VTable<StoreGlobalIC_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: StoreGlobalIC_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: StoreGlobalIC_vtable {
        destroy: StoreGlobalIC::dtor,
        delete: |p0| unsafe {
            StoreGlobalIC::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl StoreGlobalIC {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StoreIC::dtor(this as *mut StoreIC); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        vector: Handle_FeedbackVector,
        slot: FeedbackSlot,
        kind: FeedbackSlotKind,
    ) {
        StoreIC::ctor(this as *mut StoreIC, isolate, vector, slot, kind);
        (*this).base.base.vptr = &raw const StoreGlobalIC_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static KeyedStoreIC_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal12KeyedStoreICE", StoreIC_TYPE_INFO.p() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyedStoreIC {
    pub base: StoreIC,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyedStoreIC_vtable {
    pub destroy: unsafe fn(*mut KeyedStoreIC),
    pub delete: unsafe fn(*mut KeyedStoreIC),
}

impl rt::Destroy for KeyedStoreIC {
    #[inline(always)]
    unsafe fn destroy(this: *mut KeyedStoreIC) { KeyedStoreIC::dtor(this) }
}

pub static KeyedStoreIC_VTABLE: rt::Const<(rt::VTable<KeyedStoreIC_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: KeyedStoreIC_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: KeyedStoreIC_vtable {
        destroy: KeyedStoreIC::dtor,
        delete: |p0| unsafe {
            KeyedStoreIC::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl KeyedStoreIC {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StoreIC::dtor(this as *mut StoreIC); }

    #[inline]
    pub unsafe fn GetKeyedAccessStoreMode(this: *mut Self) -> KeyedAccessStoreMode {
        FeedbackNexus::GetKeyedAccessStoreMode(IC::nexus(this as *mut IC))
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        vector: Handle_FeedbackVector,
        slot: FeedbackSlot,
        kind: FeedbackSlotKind,
    ) {
        StoreIC::ctor(this as *mut StoreIC, isolate, vector, slot, kind);
        (*this).base.base.vptr = &raw const KeyedStoreIC_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static StoreInArrayLiteralIC_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal21StoreInArrayLiteralICE",
        KeyedStoreIC_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreInArrayLiteralIC {
    pub base: KeyedStoreIC,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreInArrayLiteralIC_vtable {
    pub destroy: unsafe fn(*mut StoreInArrayLiteralIC),
    pub delete: unsafe fn(*mut StoreInArrayLiteralIC),
}

impl rt::Destroy for StoreInArrayLiteralIC {
    #[inline(always)]
    unsafe fn destroy(this: *mut StoreInArrayLiteralIC) { StoreInArrayLiteralIC::dtor(this) }
}

pub static StoreInArrayLiteralIC_VTABLE: rt::Const<(rt::VTable<StoreInArrayLiteralIC_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: StoreInArrayLiteralIC_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: StoreInArrayLiteralIC_vtable {
            destroy: StoreInArrayLiteralIC::dtor,
            delete: |p0| unsafe {
                StoreInArrayLiteralIC::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl StoreInArrayLiteralIC {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { KeyedStoreIC::dtor(this as *mut KeyedStoreIC); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, vector: Handle_FeedbackVector, slot: FeedbackSlot) {
        KeyedStoreIC::ctor(this as *mut KeyedStoreIC, isolate, vector, slot, feedback_slot_kind::kStoreInArrayLiteral);
        *(this as *mut *const rt::Table) = &raw const StoreInArrayLiteralIC_VTABLE.0.0.slots as *const rt::Table;
    }
}
