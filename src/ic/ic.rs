// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ic/ic-inl.h, src/ic/ic.cc, src/ic/ic.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_internal::kNullAddress;
use crate::include::v8_maybe::{Maybe, kNullMaybe, v8_Just_T_148_b0ff5, v8_Nothing_135_9b137, v8_Nothing_135_f3b17};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::atomic::__atomic_base_ForceState_0;
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__functional::function::__Cr_function_fn_c0c0a;
use crate::lib::__optional::optional::{
    __Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_FeedbackNexus_1, optional_Tagged_NativeContext,
};
use crate::lib::__utility::pair::{__Cr_get_T_610_04e97, __Cr_get_T_610_8d36b};
use crate::lib::__vector::vector::vector_MaybeObjectHandle;
use crate::lib::span::span_DirectHandle_Map;
use crate::lib::string::string;
use crate::lib::tuple::tuple_Tagged_AbstractCode_ref_i32_ref;
use crate::opaque::{AllowAllocationTag, HeapObjectSizeTag};
use crate::src::api::api_arguments::PropertyCallbackArguments;
use crate::src::ast::ast::ObjectLiteral;
use crate::src::base::bit_field::{BitField_Kind_0_4, base_kShift_185f4};
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_a50cb, base_CmpEQImpl_T_T_424_d4273};
use crate::src::base::small_vector::base_kInlineSize_b0ac7;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::base_Vector_02473;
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
use crate::src::copies::lib::tuple::tie_Tagged_AbstractCode_i32;
use crate::src::execution::arguments::Arguments;
use crate::src::execution::frame_constants::CommonFrameConstants;
use crate::src::execution::frames::{JavaScriptFrame, JavaScriptStackFrameIterator, StackFrame};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::{ErrorUtils, MessageLocation};
use crate::src::execution::protectors::Protectors;
use crate::src::execution::tiering_manager::TieringManager;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle, DirectHandleVector, DirectHandle_Union_Smi_Cell, Handle, HandleScope, Is_Undefined_Object,
    MapHandles, handle_Smi, indirect_handle_Isolate_ptr, internal_direct_handle_T_Isolate_ptr_140_5390d,
    internal_direct_handle_T_Isolate_ptr_140_6c2a3, internal_handle_T_Isolate_ptr_72_3c72b,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle, MaybeDirectHandle_Union_Smi_Cell, MaybeHandle, MaybeObjectDirectHandle, MaybeObjectHandle,
    kNullMaybeHandle,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::ic::call_optimization::{CallOptimization, CallOptimization_HolderLookup};
use crate::src::ic::handler_configuration::{LoadHandler, StoreHandler, load_handler_kind};
use crate::src::ic::ic_stats::ICStats;
use crate::src::ic::stub_cache::StubCache;
use crate::src::logging::log::V8FileLogger;
use crate::src::logging::tracing_flags::{TracingFlags, TracingFlags_ic_stats};
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::casting::{
    Cast_HeapObject_Object_Tagged, TryCast_JSFunction_Object_DirectHandle, internal_Cast_T_SourceLocation_520_7b03b,
    internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d4b93,
    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15, internal_Cast_Tagged_Object_SourceLocation_520_19179,
    internal_TryCast_T_Tagged_Smi_ptr_281_1e5a9,
};
use crate::src::objects::cell::Cell;
use crate::src::objects::code::Code;
use crate::src::objects::contexts::{Context, NativeContext, ScriptContextTable};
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
use crate::src::objects::fixed_array::{
    FixedArray, TaggedArrayBase_56cf, TaggedArrayBase_FixedArray_Object, WeakHomomorphicFixedArray, kDefaultMode,
};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::hash_table::{
    HashTable, ObjectHashTable, ObjectHashTableBase, ObjectHashTableShape, kElementsStartIndex, kEntrySize,
};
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
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::JSTypedArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSGlobalObject, JSObject, JSReceiver};
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::keys::{KeyAccumulator, get_keys_conversion, key_collection_mode};
use crate::src::objects::lookup::{LookupIterator, LookupIterator_Configuration, LookupIterator_State, PropertyKey};
use crate::src::objects::map::{IsBooleanMap, IsNullOrUndefinedMap, Map};
use crate::src::objects::megadom_handler::MegaDomHandler;
use crate::src::objects::module::{JSDeferredModuleNamespace, JSModuleNamespace, Module};
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::objects::{
    GetShouldThrow, IsAccessCheckNeeded, IsAccessCheckNeeded_Tagged_HeapObject, IsSpecialReceiverMap, IsStringWrapper,
    Object, UPDATE_WRITE_BARRIER, enforce_define_semantics,
};
use crate::src::objects::oddball::{Boolean, Null, Undefined};
use crate::src::objects::oddball_predicates::{IsNullOrUndefined, IsNull_Tagged_HeapObject, IsUndefined_Tagged_HeapObject};
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::property_details::{
    ABSENT, NONE, ONLY_ENUMERABLE, READ_ONLY, Representation, property_constness, property_kind, property_location,
};
use crate::src::objects::prototype::PrototypeIterator;
use crate::src::objects::prototype_info::PrototypeInfo;
use crate::src::objects::scope_info::VariableLookupResult;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String_, ThinString};
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::{
    MakeWeak, Tagged_HeapObject, Tagged_MaybeObject, Tagged_Object, Tagged_Smi, internal_Tagged_c3d49,
};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::transitions::{SideStepTransition, TransitionsAccessor, side_step_transition_kind};
use crate::src::objects::union::{JSAny, MaybeObject, internal_Union_e13b5};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::runtime::runtime::Runtime;
use crate::src::snapshot::embedded::embedded_data::OffHeapInstructionStream;
use crate::src::tracing::tracing_category_observer::TracingCategoryObserver;
use crate::src::utils::utils::FeedbackSlot;
use crate::third_party::libc__::src::src::string::to_string_i32;

impl IC {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn update_lookup_start_object_map(this: *mut Self, object: DirectHandle<Object>) {
        if IsSmi_Tagged_Object(object.internal_op_deref_const_1a7e3()) {
            (*this).lookup_start_object_map_ = FactoryBase::<Factory>::internal_heap_number_map_285fb(
                Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>,
            );
        } else {
            (*this).lookup_start_object_map_ = internal_handle_T_Isolate_ptr_72_3c72b::<Map>(
                HeapObject::map(
                    Cast_HeapObject_Object_Tagged(
                        object.internal_op_deref_const_1a7e3(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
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

pub unsafe fn MayHaveTypedArrayInPrototypeChain(isolate: *mut Isolate, object: DirectHandle<JSObject>) -> bool {
    {
        rt::local!(iter, PrototypeIterator);
        PrototypeIterator::ctor(
            iter,
            isolate,
            internal_Tagged_c3d49::<JSReceiver, Tagged_HeapObject>::internal_new_T_768_2b277::<JSObject>(
                object.internal_op_deref_const_6bcd5(),
            ),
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
    pub unsafe fn TraceIC(this: *mut Self, type_: *const i8, name: DirectHandle<Object>) {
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
        name: DirectHandle<Object>,
        old_state: InlineCacheState,
        new_state: InlineCacheState,
    ) {
        if !TracingFlags::is_ic_stats_enabled() {
            return;
        }
        let map = DirectHandle::<Map>::internal_new_T_674_f08ef(Self::lookup_start_object_map(this)); // Might be empty.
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
        let keyed_prefix = Self::is_keyed(this) && !Self::IsStoreInArrayLiteralIC(this);
        if (__atomic_base_ForceState_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*TracingFlags_ic_stats.p()).base.base,
            memory_order_relaxed,
        ) & TracingCategoryObserver::ENABLED_BY_TRACING)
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
        let function: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> = JavaScriptFrame::function(frame);
        let ic_info = ICStats::Current(ic_stats);
        string::op_assign_i8_ptr(
            &raw mut (*ic_info).type_,
            if keyed_prefix { c"Keyed".as_ptr() } else { rt::EMPTY.as_ptr() },
        );
        string::op_add_assign_i8_ptr(&raw mut (*ic_info).type_, type_);
        let mut code_offset: i32 = 0;
        let mut code = internal_Tagged_c3d49::<AbstractCode, Tagged_HeapObject>::new();
        let mut t_2 = JavaScriptFrame::GetActiveCodeAndOffset(frame);
        tuple_Tagged_AbstractCode_ref_i32_ref::op_assign_Tagged_AbstractCode_i32_0(
            &mut tie_Tagged_AbstractCode_i32(&raw mut code, &raw mut code_offset),
            &raw mut t_2,
        );
        JavaScriptFrame::CollectFunctionAndOffsetForICStats(Self::isolate(this), function, code, code_offset);
        // Reserve enough space for IC transition state, the longest length is 17.
        string::__Cr_reserve_usize_7eeac(&raw mut (*ic_info).state, 17);
        string::op_assign_i8_ptr(&raw mut (*ic_info).state, c"(".as_ptr());
        string::op_add_assign(&raw mut (*ic_info).state, Self::TransitionMarkFromState(this, old_state));
        string::op_add_assign_i8_ptr(&raw mut (*ic_info).state, c"->".as_ptr());
        string::op_add_assign(&raw mut (*ic_info).state, Self::TransitionMarkFromState(this, new_state));
        string::op_add_assign_i8_ptr(&raw mut (*ic_info).state, modifier);
        string::op_add_assign(&raw mut (*ic_info).state, b')' as i8);
        if !map.is_null() {
            (*ic_info).map =
                HeapObject::ptr(map.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    as *mut rt::c_void;
            (*ic_info).is_dictionary_map =
                Map::is_dictionary_map(map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
            (*ic_info).number_of_own_descriptors =
                Map::NumberOfOwnDescriptors(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as u32;
            {
                rt::temp!(t_3, string);
                to_string_i32(
                    t_3.p(),
                    Map::instance_type(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as i32,
                );
                string::__Cr_op_assign_string_ref_7549b(&raw mut (*ic_info).instance_type, t_3.live());
            }
        } else {
            (*ic_info).map = std::ptr::null_mut::<rt::c_void>();
        }
        // TODO(lpy) Add name as key field in ICStats.
        ICStats::End(ic_stats);
    }

    /// Construct the IC structure with the given number of extra
    /// JavaScript frames on the stack.
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        vector: Handle<FeedbackVector>,
        slot: FeedbackSlot,
        kind: FeedbackSlotKind,
        caller_frame_type: CallerFrameType,
    ) {
        (*this).vptr = &raw const IC_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).vector_set_ = false;
        (*this).kind_ = kind;
        (*this).lookup_start_object_map_ = Handle::<Map>::new();
        (*this).accessor_ = MaybeHandle::<Object>::new();
        MapHandles::ctor::<Isolate, { base_kInlineSize_b0ac7 }>(&raw mut (*this).target_maps_, isolate);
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
                LookupIterator::WASM_OBJECT => {
                    // Continue to the prototype, if present.
                    break 'next;
                }
                LookupIterator::INTERCEPTOR => {
                    // If there is a getter, return; otherwise loop to perform the lookup.
                    let holder = LookupIterator::GetHolder::<JSObject>(it);
                    let interceptor =
                        JSObject::GetNamedInterceptor(holder.op_arrow().internal_op_arrow_const_e867b().op_arrow());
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
                    if LookupIterator::GetHolder::<JSObject>(it)
                        .is_identical_to_711::<JSAny>(LookupIterator::lookup_start_object(it))
                        && !IsAccessCheckNeeded_Tagged_HeapObject(
                            LookupIterator::GetHolder::<JSObject>(it).internal_op_deref_const_6bcd5().base,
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
    pub unsafe fn ShouldRecomputeHandler(this: *mut Self, name: DirectHandle<Name>) -> bool {
        if !Self::RecomputeHandlerForName(this, DirectHandle::<Object>::new_T_669::<Name>(name)) {
            return false;
        }
        // This is a contextual access, always just update the handler and stay
        // monomorphic.
        if Self::IsGlobalIC(this) {
            return true;
        }
        let maybe_handler = FeedbackNexus::FindHandlerForMap(
            Self::nexus(this),
            DirectHandle::<Map>::internal_new_T_674_f08ef(Self::lookup_start_object_map(this)),
        );
        // The current map wasn't handled yet. There's no reason to stay monomorphic,
        // *unless* we're moving from a deprecated map to its replacement, or
        // to a more general elements kind.
        // TODO(verwaest): Check if the current map is actually what the old map
        // would transition to.
        if maybe_handler.is_null() {
            if !IsJSObjectMap(Self::lookup_start_object_map(this).internal_op_deref_const_a21ff()) {
                return false;
            }
            let first_map = Self::FirstTargetMap(this);
            if first_map.base.is_null() {
                return false;
            }
            let old_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(first_map, Self::isolate(this));
            if Map::is_deprecated(old_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
                return true;
            }
            return IsMoreGeneralElementsKindTransition(
                Map::elements_kind(old_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                Map::elements_kind(Self::lookup_start_object_map(this).internal_op_arrow_const_e867b().op_arrow()),
            );
        }
        true
    }

    pub unsafe fn RecomputeHandlerForName(this: *mut Self, name: DirectHandle<Object>) -> bool {
        if Self::is_keyed(this) {
            // Determine whether the failure is due to a name failure.
            if !IsName(name.internal_op_deref_const_1a7e3()) {
                return false;
            }
            let stub_name = FeedbackNexus::GetName(Self::nexus(this));
            if name.internal_op_deref_const_1a7e3().base.op_ne::<1>(stub_name.base.base) {
                return false;
            }
        }
        true
    }

    /// Compute the current IC state based on the target stub, lookup_start_object
    /// and name.
    pub unsafe fn UpdateState(this: *mut Self, lookup_start_object: DirectHandle<Object>, name: DirectHandle<Object>) {
        if Self::state(this) == inline_cache_state::NO_FEEDBACK {
            return;
        }
        Self::update_lookup_start_object_map(this, lookup_start_object);
        if !IsName(name.internal_op_deref_const_1a7e3()) {
            return;
        }
        if Self::state(this) != inline_cache_state::MONOMORPHIC && Self::state(this) != inline_cache_state::POLYMORPHIC
        {
            return;
        }
        if IsNullOrUndefined(lookup_start_object.internal_op_deref_const_1a7e3()) {
            return;
        }
        // Remove the target from the code cache if it became invalid
        // because of changes in the prototype chain to avoid hitting it
        // again.
        if Self::ShouldRecomputeHandler(
            this,
            internal_Cast_T_SourceLocation_520_cef79::<Object, Name>(name, SourceLocation::CurrentIfDebug()),
        ) {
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
        object: Handle<Object>,
        key: Handle<Object>,
    ) -> MaybeDirectHandle<Object> {
        let _scope = rt::scoped(HandleScope::new(Self::isolate(this)));
        let isolate = Self::isolate(this);
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_Object_Handle_Object(Isolate::factory(isolate), index, key, object)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe)
    }

    pub unsafe fn ReferenceError(this: *mut Self, name: Handle<Name>) -> MaybeDirectHandle<Object> {
        let _scope = rt::scoped(HandleScope::new(Self::isolate(this)));
        let isolate = Self::isolate(this);
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewReferenceError_MessageTemplate_T_1091_dac85::<Name>(
                    Isolate::factory(isolate),
                    message_template::kNotDefined,
                    name,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe)
    }

    pub unsafe fn OnFeedbackChanged(this: *mut Self, reason: *const i8) {
        (*this).vector_set_ = true;
        let vector = FeedbackNexus::vector(Self::nexus(this));
        let slot = FeedbackNexus::slot(Self::nexus(this));
        Self::OnFeedbackChanged_Isolate_ptr(Self::isolate(this), vector, slot, reason);
    }

    /// Notify the IC system that a feedback has changed.
    pub unsafe fn OnFeedbackChanged_Isolate_ptr(
        isolate: *mut Isolate,
        vector: internal_Tagged_c3d49<FeedbackVector, Tagged_HeapObject>,
        slot: FeedbackSlot,
        reason: *const i8,
    ) {
        TieringManager::NotifyICChanged(Isolate::tiering_manager(isolate), vector);
    }
}

pub unsafe fn MigrateDeprecated(isolate: *mut Isolate, object: DirectHandle<Object>) -> bool {
    if !IsJSObject(object.internal_op_deref_const_1a7e3()) {
        return false;
    }
    let receiver =
        internal_Cast_T_SourceLocation_520_cef79::<Object, JSObject>(object, SourceLocation::CurrentIfDebug());
    if !Map::is_deprecated(
        HeapObject::map(receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).op_arrow(),
    ) {
        return false;
    }
    JSObject::MigrateInstance(isolate, receiver);
    true
}

impl IC {
    /// Configure for most states.
    pub unsafe fn ConfigureVectorState(
        this: *mut Self,
        new_state: InlineCacheState,
        key: DirectHandle<Object>,
    ) -> bool {
        let check_type: IcCheckType = if IsName(key.internal_op_deref_const_1a7e3())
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

    /// Configure the vector for MONOMORPHIC.
    pub unsafe fn ConfigureVectorState_DirectHandle_Name_DirectHandle_Map_DirectHandle(
        this: *mut Self,
        name: DirectHandle<Name>,
        map: DirectHandle<Map>,
        handler: DirectHandle<Object>,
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
        mut name: DirectHandle<Name>,
        map: DirectHandle<Map>,
        handler: *const MaybeObjectDirectHandle,
    ) {
        if Self::IsGlobalIC(this) {
            FeedbackNexus::ConfigureHandlerMode(Self::nexus(this), handler);
        } else {
            // Non-keyed ICs don't track the name explicitly.
            if !Self::is_keyed(this) {
                name = DirectHandle::<Name>::internal_new_T_674_f08ef(Handle::<Name>::null());
            }
            FeedbackNexus::ConfigureMonomorphic(Self::nexus(this), name, map, handler);
        }
        Self::OnFeedbackChanged(
            this,
            if Self::IsLoadGlobalIC(this) { c"LoadGlobal".as_ptr() } else { c"Monomorphic".as_ptr() },
        );
    }

    /// Configure the vector for POLYMORPHIC.
    pub unsafe fn ConfigureVectorState_DirectHandle_Name_span_DirectHandle_Map_vector_(
        this: *mut Self,
        name: DirectHandle<Name>,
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
                *maps.__Cr_op_index_usize_const_83f89(i),
                MaybeObjectDirectHandle::new_MaybeObjectHandle(*vector_MaybeObjectHandle::__Cr_at_usize_ca7ed(
                    handlers, i,
                )),
            );
        }
        Self::ConfigureVectorState_DirectHandle_Name_MapsAndHandlers_ref(this, name, maps_and_handlers);
    }

    pub unsafe fn ConfigureVectorState_DirectHandle_Name_MapsAndHandlers_ref(
        this: *mut Self,
        mut name: DirectHandle<Name>,
        maps_and_handlers: *const MapsAndHandlers,
    ) {
        // Non-keyed ICs don't track the name explicitly.
        if !Self::is_keyed(this) {
            name = DirectHandle::<Name>::internal_new_T_674_f08ef(Handle::<Name>::null());
        }
        FeedbackNexus::ConfigurePolymorphic(Self::nexus(this), name, maps_and_handlers);
        Self::OnFeedbackChanged(this, c"Polymorphic".as_ptr());
    }
}

impl LoadIC {
    /// If receiver is empty, use object as the receiver.
    pub unsafe fn Load(
        this: *mut Self,
        object: Handle<JSAny>,
        name: Handle<Name>,
        update_feedback: bool,
        mut receiver: DirectHandle<JSAny>,
    ) -> MaybeDirectHandle<Object> {
        let use_ic = IC::state(this as *const IC) != inline_cache_state::NO_FEEDBACK
            && (*v8_flags.p()).use_ic.to_bool()
            && update_feedback;
        if receiver.is_null() {
            receiver = DirectHandle::<JSAny>::internal_new_T_674_f08ef(object);
        }
        // If the object is undefined or null it's illegal to try to get any
        // of its properties; throw a TypeError in that case.
        if if IC::IsAnyHas(this as *const IC) {
            !IsJSReceiver(object.internal_op_deref_const_fd519().base)
        } else {
            IsNullOrUndefined(object.internal_op_deref_const_fd519().base)
        } {
            if use_ic {
                IC::update_lookup_start_object_map(
                    this as *mut IC,
                    DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(object),
                );
                IC::SetCache(
                    this as *mut IC,
                    DirectHandle::<Name>::internal_new_T_674_f08ef(name),
                    Handle::<Object>::new_T_172::<Smi>(LoadHandler::LoadSlow(IC::isolate(this as *const IC))),
                );
                IC::TraceIC(
                    this as *mut IC,
                    c"LoadIC".as_ptr(),
                    DirectHandle::<Object>::internal_new_T_674_84c5b::<Name>(name),
                );
            }
            if IC::IsAnyHas(this as *const IC) {
                return IC::TypeError(
                    this as *mut IC,
                    message_template::kInvalidInOperatorUse,
                    Handle::<Object>::new_T_172::<JSAny>(object),
                    Handle::<Object>::new_T_172::<Name>(name),
                );
            } else {
                ErrorUtils::ThrowLoadFromNullOrUndefined(
                    IC::isolate(this as *const IC),
                    DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(object),
                    MaybeDirectHandle::<Object>::new_T_263::<Name>(name),
                );
                return MaybeDirectHandle::<Object>::new();
            }
        }
        // If we encounter an object with a deprecated map, we want to update the
        // feedback vector with the migrated map.
        // Mark ourselves as RECOMPUTE_HANDLER so that we don't turn megamorphic due
        // to seeing the same map and handler.
        if MigrateDeprecated(
            IC::isolate(this as *const IC),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(object),
        ) {
            IC::UpdateState(
                this as *mut IC,
                DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(object),
                DirectHandle::<Object>::internal_new_T_674_84c5b::<Name>(name),
            );
        }
        JSObject::MakePrototypesFast(
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(object),
            kStartAtReceiver,
            IC::isolate(this as *const IC),
        );
        IC::update_lookup_start_object_map(
            this as *mut IC,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(object),
        );
        rt::local!(key, PropertyKey);
        PropertyKey::ctor_Handle(key, IC::isolate(this as *const IC), name);
        rt::local!(it, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__c02d8(
            it,
            IC::isolate(this as *const IC),
            receiver,
            *key,
            DirectHandle::<JSAny>::internal_new_T_674_f08ef(object),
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
                    IC::TraceIC(
                        this as *mut IC,
                        c"LoadGlobalIC".as_ptr(),
                        DirectHandle::<Object>::internal_new_T_674_84c5b::<Name>(name),
                    );
                } else {
                    IC::TraceIC(
                        this as *mut IC,
                        c"LoadIC".as_ptr(),
                        DirectHandle::<Object>::internal_new_T_674_84c5b::<Name>(name),
                    );
                }
            }
            if IC::IsAnyHas(this as *const IC) {
                // Named lookup in the object.
                let maybe = JSReceiver::HasProperty(it);
                if maybe.v8_IsNothing_const_179c1() {
                    return MaybeDirectHandle::<Object>::new();
                }
                return MaybeDirectHandle::<Object>::new_T_263::<Boolean>(
                    FactoryBase::<Factory>::internal_ToBoolean_bool_3796a(
                        Isolate::factory(IC::isolate(this as *const IC)) as *mut FactoryBase<Factory>,
                        Maybe::<bool>::v8_FromJust_const_fc48b(&raw const maybe),
                    ),
                );
            }
            // Get the property.
            let mut result = DirectHandle::<Object>::new();
            if !Object::GetProperty(it, IC::IsLoadGlobalIC(this as *const IC))
                .internal_To_T_const_85_50569(&raw mut result)
            {
                return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
            }
            if LookupIterator::IsFound(it) {
                return MaybeDirectHandle::<Object>::new_T_259::<Object>(result);
            } else if !Self::ShouldThrowReferenceError(this) {
                return MaybeDirectHandle::<Object>::new_T_259::<Object>(result);
            }
        }
        IC::ReferenceError(this as *mut IC, name)
    }
}

impl LoadGlobalIC {
    pub unsafe fn Load(this: *mut Self, name: Handle<Name>, update_feedback: bool) -> MaybeDirectHandle<Object> {
        let global = Isolate::global_object(IC::isolate(this as *const IC));
        if IsString_Tagged_HeapObject(name.internal_op_deref_const_a21ff().base) {
            // Look up in script context table.
            let str_name =
                DirectHandle::<String_>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                    Name,
                    String_,
                >(
                    name, SourceLocation::CurrentIfDebug()
                ));
            let script_contexts = DirectHandle::<ScriptContextTable>::internal_new_T_Isolate_ptr_439a9(
                Context::script_context_table(
                    JSGlobalObject::native_context(global.internal_op_arrow_const_e867b().op_arrow()).op_arrow()
                        as *const Context,
                ),
                IC::isolate(this as *const IC),
            );
            let mut lookup_result = rt::room!(VariableLookupResult);
            if ScriptContextTable::Lookup(
                script_contexts.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                str_name,
                &raw mut lookup_result,
            ) {
                let script_context = DirectHandle::<Context>::internal_new_T_Isolate_ptr_439a9(
                    ScriptContextTable::get(
                        script_contexts.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        lookup_result.context_index,
                    ),
                    IC::isolate(this as *const IC),
                );
                if Context::IsElementTdzHole(
                    script_context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    lookup_result.slot_index,
                ) {
                    // Do not install stubs and stay pre-monomorphic for
                    // uninitialized accesses.
                    let isolate = IC::isolate(this as *const IC);
                    Isolate::Throw(
                        isolate,
                        Tagged_Object::new_TaggedImpl_1_usize(
                            Factory::internal_NewReferenceError_MessageTemplate_T_1091_dac85::<Name>(
                                Isolate::factory(isolate),
                                message_template::kAccessedUninitializedVariable,
                                name,
                            )
                            .internal_op_deref_const_a21ff()
                            .base
                            .base,
                        ),
                        std::ptr::null_mut::<MessageLocation>(),
                        false,
                    );
                    return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
                }
                let use_ic = IC::state(this as *const IC) != inline_cache_state::NO_FEEDBACK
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
                            DirectHandle::<Name>::internal_new_T_674_f08ef(name),
                            Handle::<Object>::new_T_172::<Smi>(LoadHandler::LoadSlow(IC::isolate(this as *const IC))),
                        );
                    }
                    IC::TraceIC(
                        this as *mut IC,
                        c"LoadGlobalIC".as_ptr(),
                        DirectHandle::<Object>::internal_new_T_674_84c5b::<Name>(name),
                    );
                } else if IC::state(this as *const IC) == inline_cache_state::NO_FEEDBACK {
                    IC::TraceIC(
                        this as *mut IC,
                        c"LoadGlobalIC".as_ptr(),
                        DirectHandle::<Object>::internal_new_T_674_84c5b::<Name>(name),
                    );
                }
                return MaybeDirectHandle::<Object>::new_T_259::<Object>(Context::Get(
                    script_context,
                    lookup_result.slot_index,
                    IC::isolate(this as *const IC),
                ));
            }
        }
        LoadIC::Load(
            this as *mut LoadIC,
            Handle::<JSAny>::new_T_172::<JSGlobalObject>(global),
            name,
            update_feedback,
            DirectHandle::<JSAny>::new(),
        )
    }
}

pub unsafe fn AddOneReceiverMapIfMissing(
    receiver_maps_and_handlers: *mut MapsAndHandlers,
    new_receiver_map: Handle<Map>,
) -> bool {
    if Map::is_deprecated(new_receiver_map.internal_op_arrow_const_e867b().op_arrow()) {
        return false;
    }
    let range_1 = MapsAndHandlers::maps(receiver_maps_and_handlers);
    for map in rt::values(range_1.begin(), range_1.end()) {
        if !map.is_null() && map.is_identical_to::<Map>(new_receiver_map) {
            return false;
        }
    }
    MapsAndHandlers::emplace_back(
        receiver_maps_and_handlers,
        DirectHandle::<Map>::internal_new_T_674_f08ef(new_receiver_map),
        MaybeObjectDirectHandle::new(),
    );
    true
}

pub unsafe fn GetAccessorContext(
    call_optimization: *const CallOptimization,
    holder_map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    isolate: *mut Isolate,
) -> DirectHandle<NativeContext> {
    let mut maybe_context = CallOptimization::GetAccessorContext(call_optimization, holder_map);
    // Holders which are remote objects are not expected in the IC system.
    rt::check!(
        maybe_context.base.base.base.base.base.__Cr_has_value_const_bef97(),
        V8_Fatal,
        c"maybe_context.has_value()"
    );
    internal_direct_handle_T_Isolate_ptr_140_6c2a3::<NativeContext>(
        *optional_Tagged_NativeContext::__Cr_value_f7c19(&raw mut maybe_context),
        isolate,
    )
}

impl IC {
    pub unsafe fn UpdateHomomorphicIC(
        this: *mut Self,
        new_handler: *const MaybeObjectDirectHandle,
        name: DirectHandle<Name>,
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
        if !internal_TryCast_T_Tagged_Smi_ptr_281_1e5a9::<MaybeObject>(
            (*new_handler).op_deref(),
            &raw mut new_smi_handler,
        ) {
            return false;
        }
        // TODO(leszeks): Support non-field cases
        if BitField_Kind_0_4::base_decode_u32_94e85::<{ BitField_Kind_0_4::base_kMask_cbb72 }, { base_kShift_185f4 }>(
            new_smi_handler.value() as u32,
        ) != load_handler_kind::kField
        {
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
                &mut rt::scoped(__Cr_function_fn_c0c0a::__Cr_new_d15c2()).0,
            );
            let mut begin_1 = MapsAndHandlers::begin(maps_and_handlers);
            let end_1 = MapsAndHandlers::end(maps_and_handlers);
            while MapsAndHandlers_Iterator_::op_ne(&raw mut begin_1, end_1) {
                let mut parts = begin_1.op_deref();
                let old_handler = __Cr_get_T_610_04e97::<DirectHandle<Map>, MaybeObjectDirectHandle>(&raw mut parts);
                if (*old_handler).op_deref().base.op_ne::<1>(new_smi_handler.base) {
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
            let _cmp = base_CmpEQImpl_T_T_424_d4273(Self::state(this), inline_cache_state::RECOMPUTE_HANDLER);
            rt::check!(_cmp, V8_Fatal, c"state() == RECOMPUTE_HANDLER");
        }
        let mut capacity = (*v8_flags.p()).homomorphic_ic_count.to_u32();
        let array = DirectHandle::<WeakHomomorphicFixedArray>::internal_new_T_674_f08ef(
            WeakHomomorphicFixedArray::New_Isolate(
                Self::isolate(this),
                capacity,
                allocation_type::kOld,
                MaybeDirectHandle::<Object>::new(),
            ),
        );
        let get_hash = IC_UpdateHomomorphicIC_Lambda { capacity: &raw mut capacity };
        let mut begin_2 = MapsAndHandlers::begin(maps_and_handlers);
        let end_2 = MapsAndHandlers::end(maps_and_handlers);
        while MapsAndHandlers_Iterator_::op_ne(&raw mut begin_2, end_2) {
            let mut parts_2 = begin_2.op_deref();
            let map = __Cr_get_T_610_8d36b::<DirectHandle<Map>, MaybeObjectDirectHandle>(&raw mut parts_2);
            TaggedArrayBase_56cf::internal_set_u32_Tagged_MaybeObject_WriteBarrierMode_d53ee(
                array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_56cf,
                IC_UpdateHomomorphicIC_Lambda::call(&raw const get_hash, (*map).internal_op_deref_const_6bcd5()) as u32,
                Tagged_MaybeObject::internal_new_T_674_249b7::<Map>(MakeWeak::<Map>(
                    (*map).internal_op_deref_const_6bcd5(),
                )),
                kDefaultMode,
            );
            MapsAndHandlers_Iterator_::op_inc(&raw mut begin_2);
        }
        TaggedArrayBase_56cf::internal_set_u32_Tagged_MaybeObject_WriteBarrierMode_d53ee(
            array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_56cf,
            IC_UpdateHomomorphicIC_Lambda::call(
                &raw const get_hash,
                Self::lookup_start_object_map(this).internal_op_deref_const_a21ff(),
            ) as u32,
            Tagged_MaybeObject::internal_new_T_674_249b7::<Map>(MakeWeak::<Map>(
                Self::lookup_start_object_map(this).internal_op_deref_const_a21ff(),
            )),
            kDefaultMode,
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
    pub unsafe fn call(this: *const Self, map: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> i32 {
        (map.base.base.ptr().wrapping_shr(kTaggedSizeLog2 as u32) & (*(*this).capacity).wrapping_sub(1) as usize) as i32
    }
}

impl IC {
    pub unsafe fn UpdateMegaDOMIC(
        this: *mut Self,
        handler: *const MaybeObjectDirectHandle,
        name: DirectHandle<Name>,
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
        let map = DirectHandle::<Map>::internal_new_T_674_f08ef(Self::lookup_start_object_map(this));
        if !IsJSApiObject_InstanceType(Map::instance_type(map.op_arrow().internal_op_arrow_const_e867b().op_arrow())) {
            return false;
        }
        let mut accessor_obj = Handle::<Object>::new();
        // TODO(gsathya): Check if there are overloads possible for this accessor and
        // transition only if it isn't possible.
        if !Self::accessor(this).internal_ToHandle_T_const_64_1503d(&raw mut accessor_obj) {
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
        let accessor_context =
            GetAccessorContext(call_optimization, map.internal_op_deref_const_6bcd5(), Self::isolate(this));
        let fti: DirectHandle<FunctionTemplateInfo> = if IsJSFunction(accessor_obj.internal_op_deref_const_2e33d()) {
            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<FunctionTemplateInfo>(
                SharedFunctionInfo::api_func_data(
                    JSFunction::shared(
                        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
                            accessor_obj.internal_op_deref_const_2e33d(),
                            SourceLocation::CurrentIfDebug(),
                        )
                        .op_arrow(),
                    )
                    .op_arrow(),
                ),
                Self::isolate(this),
            )
        } else {
            DirectHandle::<FunctionTemplateInfo>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                Object,
                FunctionTemplateInfo,
            >(
                accessor_obj,
                SourceLocation::CurrentIfDebug(),
            ))
        };
        let new_handler = Factory::NewMegaDomHandler(
            Isolate::factory(Self::isolate(this)),
            MaybeObjectDirectHandle::Weak(DirectHandle::<Object>::new_T_669::<FunctionTemplateInfo>(fti)),
            MaybeObjectDirectHandle::Weak(DirectHandle::<Object>::new_T_669::<NativeContext>(accessor_context)),
        );
        FeedbackNexus::ConfigureMegaDOM(
            Self::nexus(this),
            &MaybeObjectDirectHandle::new_DirectHandle_Object(DirectHandle::<Object>::new_T_669::<MegaDomHandler>(
                new_handler,
            )),
        );
        true
    }

    pub unsafe fn UpdateOneMapManyNamesIC(this: *mut Self, new_name: DirectHandle<Name>) -> bool {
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
        if old_map.base.base.op_ne::<1>(Self::lookup_start_object_map(this).internal_op_deref_const_a21ff().base.base) {
            return false;
        }
        let old_name = FeedbackNexus::GetName(Self::nexus(this));
        if old_name.base.is_null() {
            // Saw indexed access before.
            return false;
        }
        if old_name.base.base.op_eq::<1>(new_name.internal_op_deref_const_6bcd5().base.base) {
            // Something else is wrong.
            return false;
        }
        let generic = DirectHandle::<Smi>::internal_new_T_674_f08ef(if Self::IsKeyedLoadIC(this) {
            LoadHandler::LoadGeneric_Isolate_ptr(Self::isolate(this))
        } else {
            StoreHandler::StoreGeneric_Isolate_ptr(Self::isolate(this))
        });
        Self::ConfigureVectorState_DirectHandle_Name_DirectHandle_Map_DirectHandle(
            this,
            DirectHandle::<Name>::new(),
            DirectHandle::<Map>::internal_new_T_674_f08ef(Self::lookup_start_object_map(this)),
            DirectHandle::<Object>::new_T_669::<Smi>(generic),
        );
        true
    }

    pub unsafe fn UpdatePolymorphicIC(
        this: *mut Self,
        name: DirectHandle<Name>,
        handler: *const MaybeObjectDirectHandle,
    ) -> bool {
        if Self::is_keyed(this) && Self::state(this) != inline_cache_state::RECOMPUTE_HANDLER {
            if FeedbackNexus::GetName(Self::nexus(this))
                .base
                .base
                .op_ne::<1>(name.internal_op_deref_const_6bcd5().base.base)
            {
                return false;
            }
        }
        let map = DirectHandle::<Map>::internal_new_T_674_f08ef(Self::lookup_start_object_map(this));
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
                    if FeedbackIterator::handler(it)
                        .base
                        .IsCleared::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>()
                    {
                        break 'next;
                    }
                    let existing_handler =
                        MaybeObjectDirectHandle::new_MaybeObject(FeedbackIterator::handler(it), Self::isolate(this));
                    let existing_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
                        FeedbackIterator::map(it),
                        Self::isolate(this),
                    );
                    MapsAndHandlers::emplace_back(maps_and_handlers, existing_map, existing_handler);
                    if Map::is_deprecated(existing_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
                        // Filter out deprecated maps to ensure their instances get migrated.
                        deprecated_maps = deprecated_maps.wrapping_add(1);
                    } else if map.is_identical_to_711::<Map>(existing_map) {
                        if LoadHandler::IsFastProxyHandler((*handler).op_deref())
                            && !DataHandler::AreEquivalent(handler, &raw const existing_handler)
                        {
                            // Special case for FastProxy: if we are seeing the same map again,
                            // this means the inner loadIC or the inner callIC missed. We
                            // downgrade to a normal slow proxy handler and not directly to
                            // MEGAMORPHIC.
                            override_handler = MaybeObjectDirectHandle::new_DirectHandle_Object(
                                DirectHandle::<Object>::internal_new_T_674_84c5b::<Smi>(LoadHandler::LoadProxy(
                                    Self::isolate(this),
                                )),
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
                        if Map::is_dictionary_map(map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                            && !IsJSProxyMap(map.internal_op_deref_const_6bcd5())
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
                        && Self::IsTransitionOfMonomorphicTarget(
                            this,
                            existing_map.internal_op_deref_const_6bcd5(),
                            map.internal_op_deref_const_6bcd5(),
                        )
                    {
                        handler_to_overwrite = i;
                    }
                    i = i.wrapping_add(1);
                }
                FeedbackIterator::Advance(it);
            }
        }
        let number_of_maps = MapsAndHandlers::size(maps_and_handlers) as i32;
        let mut number_of_valid_maps =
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
                DirectHandle::<Map>::internal_new_T_674_f08ef(Self::lookup_start_object_map(this)),
                &raw const override_handler,
            );
        } else {
            if Self::is_keyed(this)
                && FeedbackNexus::GetName(Self::nexus(this))
                    .base
                    .base
                    .op_ne::<1>(name.internal_op_deref_const_6bcd5().base.base)
            {
                return false;
            }
            if handler_to_overwrite >= 0 {
                MapsAndHandlers::set_handler(maps_and_handlers, handler_to_overwrite as usize, override_handler);
                if !map.is_identical_to_711::<Map>(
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
    // Currently we only have LoadIC handlers. {current_builtin} should not be the
    // generic handler because we should be able to return early in that case.
    rt::check!(
        current_builtin >= builtin::FirstLoadICHandler && op_lt(current_builtin, builtin::LastLoadICHandler),
        V8_Fatal,
        c"current_builtin >= Builtin::kFirstLoadICHandler && current_builtin < Builtin::kLastLoadICHandler"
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
        let pc = StackFrame::ReadPC(pc_address).wrapping_sub(Assembler::kCallTargetAddressOffset as usize);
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
        name: DirectHandle<Name>,
    ) {
        Self::ConfigureVectorState_DirectHandle_Name_DirectHandle_Map_MaybeObjectD(
            this,
            name,
            DirectHandle::<Map>::internal_new_T_674_f08ef(Self::lookup_start_object_map(this)),
            handler,
        );
    }

    pub unsafe fn CopyICToMegamorphicCache(this: *mut Self, name: DirectHandle<Name>) {
        rt::local!(maps_and_handlers, MapsAndHandlers);
        MapsAndHandlers::ctor(maps_and_handlers, Self::isolate(this));
        let _maps_and_handlers = rt::guard(maps_and_handlers);
        FeedbackNexus::ExtractMapsAndHandlers(
            Self::nexus(this),
            maps_and_handlers,
            &mut rt::scoped(__Cr_function_fn_c0c0a::__Cr_new_d15c2()).0,
        );
        let mut begin_1 = MapsAndHandlers::begin(maps_and_handlers);
        let end_1 = MapsAndHandlers::end(maps_and_handlers);
        while MapsAndHandlers_Iterator_::op_ne(&raw mut begin_1, end_1) {
            let mut parts = begin_1.op_deref();
            let map = __Cr_get_T_610_8d36b::<DirectHandle<Map>, MaybeObjectDirectHandle>(&raw mut parts);
            let handler = __Cr_get_T_610_04e97::<DirectHandle<Map>, MaybeObjectDirectHandle>(&raw mut parts);
            Self::UpdateMegamorphicCache(this, *map, name, handler);
            MapsAndHandlers_Iterator_::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn IsTransitionOfMonomorphicTarget(
        this: *mut Self,
        source_map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        target_map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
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
        let mut transitioned_map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if more_general_transition {
            let mut single_map: [DirectHandle<Map>; 1] =
                [internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(target_map, (*this).isolate_)];
            transitioned_map = Map::FindElementsKindTransitionedMap(
                source_map.op_arrow(),
                Self::isolate(this),
                span_DirectHandle_Map::__Cr_new_T_452_e3f5f::<1>(&raw mut single_map),
                concurrency_mode::kSynchronous,
            );
        }
        transitioned_map.base.base.op_eq::<1>(target_map.base.base)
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
        if feedback_map
            .base
            .base
            .op_ne::<1>(Self::lookup_start_object_map(this).internal_op_deref_const_a21ff().base.base)
        {
            return false;
        }
        let feedback_handler = FeedbackNexus::FindHandlerForMap(
            Self::nexus(this),
            DirectHandle::<Map>::internal_new_T_674_f08ef(Self::lookup_start_object_map(this)),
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

    pub unsafe fn SetCache(this: *mut Self, name: DirectHandle<Name>, handler: Handle<Object>) {
        Self::SetCache_MaybeObjectHandle_ref(this, name, &MaybeObjectHandle::new_Handle_Object(handler));
    }

    pub unsafe fn SetCache_MaybeObjectHandle_ref(
        this: *mut Self,
        name: DirectHandle<Name>,
        handler: *const MaybeObjectHandle,
    ) {
        // Currently only load and store ICs support non-code handlers.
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
                        DirectHandle::<Object>::new_T_669::<Name>(name),
                    );
                }
                Self::UpdateMegamorphicCache(
                    this,
                    DirectHandle::<Map>::internal_new_T_674_f08ef(Self::lookup_start_object_map(this)),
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
    /// Update the inline cache and the global stub cache based on the
    /// lookup result.
    pub unsafe fn UpdateCaches(this: *mut Self, lookup: *mut LookupIterator) {
        let handler: MaybeObjectHandle;
        if LookupIterator::state(lookup) == LookupIterator::ACCESS_CHECK {
            handler = MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<Smi>(LoadHandler::LoadSlow(
                IC::isolate(this as *const IC),
            )));
        } else if !LookupIterator::IsFound(lookup) {
            if LookupIterator::IsAnyPrivateName(lookup) {
                handler = MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<Smi>(
                    LoadHandler::LoadSlow(IC::isolate(this as *const IC)),
                ));
            } else {
                handler = MaybeObjectHandle::new_Handle_Object(LoadHandler::LoadNonExistent_DirectHandle_Map(
                    IC::isolate(this as *const IC),
                    DirectHandle::<Map>::internal_new_T_674_f08ef(IC::lookup_start_object_map(this as *mut IC)),
                ));
            }
        } else if IC::IsLoadGlobalIC(this as *const IC) && LookupIterator::state(lookup) == LookupIterator::JSPROXY {
            // If there is proxy just install the slow stub since we need to call the
            // HasProperty trap for global loads. The ProxyGetProperty builtin doesn't
            // handle this case.
            handler = MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<Smi>(LoadHandler::LoadSlow(
                IC::isolate(this as *const IC),
            )));
        } else if LookupIterator::state(lookup) == LookupIterator::MODULE_NAMESPACE {
            return;
        } else {
            if IC::IsLoadGlobalIC(this as *const IC) {
                LookupIterator::TryLookupCachedProperty(lookup);
                if LookupIterator::state(lookup) == LookupIterator::DATA
                    && LookupIterator::GetReceiver(lookup)
                        .is_identical_to_711::<Object>(LookupIterator::GetHolder::<Object>(lookup))
                {
                    // Now update the cell in the feedback vector.
                    FeedbackNexus::ConfigurePropertyCellMode(
                        IC::nexus(this as *mut IC),
                        LookupIterator::GetPropertyCell(lookup),
                    );
                    IC::TraceIC(
                        this as *mut IC,
                        c"LoadGlobalIC".as_ptr(),
                        DirectHandle::<Object>::new_T_669::<Name>(LookupIterator::name(lookup)),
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
                    internal_Cast_T_SourceLocation_520_7b03b::<JSAny, JSGlobalObject>(
                        LookupIterator::GetReceiver(lookup).internal_op_deref_const_8c205(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                ) {
                    IC::SetCache(
                        this as *mut IC,
                        LookupIterator::GetName(lookup),
                        Handle::<Object>::new_T_172::<Smi>(LoadHandler::LoadSlow(IC::isolate(this as *const IC))),
                    );
                    IC::TraceIC(
                        this as *mut IC,
                        c"LoadGlobalIC".as_ptr(),
                        DirectHandle::<Object>::new_T_669::<Name>(LookupIterator::GetName(lookup)),
                    );
                    return;
                }
            }
            handler = Self::ComputeHandler(this, lookup);
            rt::check!(LookupIterator::state(lookup) == LookupIterator::STRING_LOOKUP_START_OBJECT || LookupIterator::GetHolder::<Object>(lookup).internal_op_deref_const_1a7e3().base.op_eq::<1>(LookupIterator::lookup_start_object(lookup).internal_op_deref_const_8c205().base.base) || LoadHandler::CanHandleHolderNotLookupStart(handler.object().internal_op_deref_const_2e33d()), V8_Fatal, c"lookup->state() == LookupIterator::STRING_LOOKUP_START_OBJECT || *lookup->GetHolder<Object>() == *(lookup->lookup_start_object()) || LoadHandler::CanHandleHolderNotLookupStart(*handler.object())");
        }
        // Can't use {lookup->name()} because the LookupIterator might be in
        // "elements" mode for keys that are strings representing integers above
        // JSArray::kMaxIndex.
        IC::SetCache_MaybeObjectHandle_ref(this as *mut IC, LookupIterator::GetName(lookup), &raw const handler);
        IC::TraceIC(
            this as *mut IC,
            c"LoadIC".as_ptr(),
            DirectHandle::<Object>::new_T_669::<Name>(LookupIterator::GetName(lookup)),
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
        map: DirectHandle<Map>,
        name: DirectHandle<Name>,
        handler: *const MaybeObjectDirectHandle,
    ) {
        if !Self::IsAnyHas(this) && LoadHandler::IsFastProxyHandler((*handler).op_deref()) {
            // Special case for FastProxy: if we are seeing the same map again,
            // this means the inner loadIC or the inner callIC missed. We downgrade
            // to a normal slow proxy handler and not directly to MEGAMORPHIC.
            StubCache::Set(
                Self::stub_cache(this),
                name.internal_op_deref_const_6bcd5(),
                map.internal_op_deref_const_6bcd5(),
                MaybeObjectDirectHandle::new_DirectHandle_Object(
                    DirectHandle::<Object>::internal_new_T_674_84c5b::<Smi>(LoadHandler::LoadProxy(Self::isolate(
                        this,
                    ))),
                )
                .op_deref(),
            );
        } else {
            StubCache::Set(
                Self::stub_cache(this),
                name.internal_op_deref_const_6bcd5(),
                map.internal_op_deref_const_6bcd5(),
                (*handler).op_deref(),
            );
        }
    }
}

impl LoadIC {
    pub unsafe fn ComputeHandler(this: *mut Self, lookup: *mut LookupIterator) -> MaybeObjectHandle {
        let receiver = DirectHandle::<Object>::new_T_669::<JSAny>(LookupIterator::GetReceiver(lookup));
        let roots = ReadOnlyRoots::new_Isolate_ptr(IC::isolate(this as *const IC));
        let lookup_start_object =
            DirectHandle::<Object>::new_T_669::<JSAny>(LookupIterator::lookup_start_object(lookup));
        // `in` cannot be called on strings, and will always return true for string
        // wrapper length and function prototypes. The latter two cases are given
        // LoadHandler::LoadNativeDataProperty below.
        if !IC::IsAnyHas(this as *const IC) && !LookupIterator::IsElement(lookup) {
            if IsString(lookup_start_object.internal_op_deref_const_1a7e3())
                && LookupIterator::name(lookup)
                    .internal_op_deref_const_6bcd5()
                    .base
                    .base
                    .op_eq::<1>(roots.length_string().base.base.base)
            {
                return MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<Code>(
                    Builtins::code_handle(
                        Isolate::builtins(IC::isolate(this as *const IC)),
                        builtin::LoadIC_StringLength,
                    ),
                ));
            }
            if IsStringWrapper(lookup_start_object.internal_op_deref_const_1a7e3())
                && LookupIterator::name(lookup)
                    .internal_op_deref_const_6bcd5()
                    .base
                    .base
                    .op_eq::<1>(roots.length_string().base.base.base)
            {
                return MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<Code>(
                    Builtins::code_handle(
                        Isolate::builtins(IC::isolate(this as *const IC)),
                        builtin::LoadIC_StringWrapperLength,
                    ),
                ));
            }
            // Use specialized code for getting prototype of functions.
            if IsJSFunction(lookup_start_object.internal_op_deref_const_1a7e3())
                && LookupIterator::name(lookup)
                    .internal_op_deref_const_6bcd5()
                    .base
                    .base
                    .op_eq::<1>(roots.prototype_string().base.base.base)
                && !JSFunction::PrototypeRequiresRuntimeLookup(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
                        lookup_start_object.internal_op_deref_const_1a7e3(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                )
            {
                return MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<Code>(
                    Builtins::code_handle(
                        Isolate::builtins(IC::isolate(this as *const IC)),
                        builtin::LoadIC_FunctionPrototype,
                    ),
                ));
            }
        }
        let map = DirectHandle::<Map>::internal_new_T_674_f08ef(IC::lookup_start_object_map(this as *mut IC));
        let holder_is_lookup_start_object =
            lookup_start_object.is_identical_to_711::<JSReceiver>(LookupIterator::GetHolder::<JSReceiver>(lookup));
        match LookupIterator::state(lookup) {
            LookupIterator::INTERCEPTOR => {
                let holder = LookupIterator::GetHolder::<JSObject>(lookup);
                let interceptor_info = DirectHandle::<InterceptorInfo>::internal_new_T_Isolate_ptr_439a9(
                    JSObject::GetNamedInterceptor(holder.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    IC::isolate(this as *const IC),
                );
                if holder_is_lookup_start_object {
                    InterceptorInfo::non_masking(
                        interceptor_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    );
                    let handler = LoadHandler::LoadInterceptorHolderIsLookupStartupObject(
                        IC::isolate(this as *const IC),
                        map,
                        interceptor_info,
                    );
                    return MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<LoadHandler>(handler));
                }
                let holder_for_api = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
                    LookupIterator::GetHolderForApi(lookup),
                    IC::isolate(this as *const IC),
                );
                let mut smi_handler = LoadHandler::LoadInterceptor(InterceptorInfo::non_masking(
                    interceptor_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ));
                let handler = LoadHandler::LoadFromPrototype(
                    IC::isolate(this as *const IC),
                    map,
                    DirectHandle::<JSReceiver>::new_T_669::<JSObject>(holder_for_api),
                    smi_handler,
                    /* no data1 (make it use holder instead). */ MaybeObjectDirectHandle::new(),
                    MaybeObjectDirectHandle::new_DirectHandle_Object(DirectHandle::<Object>::new_T_669::<
                        InterceptorInfo,
                    >(interceptor_info)),
                );
                return MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<LoadHandler>(handler));
            }
            LookupIterator::ACCESSOR => {
                let holder = indirect_handle_Isolate_ptr::<JSObject>(
                    LookupIterator::GetHolder::<JSObject>(lookup),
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
                    return MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<Smi>(
                        LoadHandler::LoadField(IC::isolate(this as *const IC), field_index, fake_descriptor_index),
                    ));
                }
                if IsJSModuleNamespace_Tagged_HeapObject(holder.internal_op_deref_const_a21ff().base) {
                    let exports = DirectHandle::<ObjectHashTable>::internal_new_T_Isolate_ptr_439a9(
                        Module::exports(
                            JSModuleNamespace::module(
                                internal_Cast_T_SourceLocation_520_d4b93::<JSObject, JSModuleNamespace>(
                                    holder,
                                    SourceLocation::CurrentIfDebug(),
                                )
                                .internal_op_arrow_const_e867b()
                                .op_arrow(),
                            )
                            .op_arrow(),
                        ),
                        IC::isolate(this as *const IC),
                    );
                    let entry = HashTable::<ObjectHashTable, ObjectHashTableShape>::internal_FindEntry_ReadOnlyRoots_DirectHandle_Object_i32_4665b::<{ kEntrySize }, { kElementsStartIndex }>(exports.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut HashTable<ObjectHashTable, ObjectHashTableShape>, roots, DirectHandle::<Object>::new_T_669::<Name>(LookupIterator::name(lookup)), Smi::ToInt(Object::GetHash(Tagged_Object::new_TaggedImpl_1_usize(LookupIterator::name(lookup).internal_op_deref_const_6bcd5().base.base))));
                    // We found the accessor, so the entry must exist.
                    rt::check!(entry.is_found(), V8_Fatal, c"entry.is_found()");
                    let value_index =
                        ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::EntryToValueIndex(entry);
                    let mut smi_handler = LoadHandler::LoadModuleExport(IC::isolate(this as *const IC), value_index);
                    if holder_is_lookup_start_object {
                        return MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<Smi>(smi_handler));
                    }
                    return MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<LoadHandler>(
                        LoadHandler::LoadFromPrototype(
                            IC::isolate(this as *const IC),
                            map,
                            DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSObject>(holder),
                            smi_handler.internal_op_deref_const_dc0a4(),
                            MaybeObjectDirectHandle::new(),
                            MaybeObjectDirectHandle::new(),
                        ),
                    ));
                }
                let accessors = LookupIterator::GetAccessors(lookup);
                if IsAccessorPair(accessors.internal_op_deref_const_1a7e3()) {
                    let accessor_pair = internal_Cast_T_SourceLocation_520_cef79::<Object, AccessorPair>(
                        accessors,
                        SourceLocation::CurrentIfDebug(),
                    );
                    if LookupIterator::TryLookupCachedProperty_DirectHandle_AccessorPair(lookup, accessor_pair) {
                        return Self::ComputeHandler(this, lookup);
                    }
                    let getter = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
                        AccessorPair::getter(accessor_pair.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                        IC::isolate(this as *const IC),
                    );
                    if !IsCallableJSFunction(getter.internal_op_deref_const_2e33d())
                        && !IsFunctionTemplateInfo(getter.internal_op_deref_const_2e33d())
                    {
                        return MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<Smi>(
                            LoadHandler::LoadSlow(IC::isolate(this as *const IC)),
                        ));
                    }
                    IC::set_accessor(this as *mut IC, getter);
                    if (IsFunctionTemplateInfo(getter.internal_op_deref_const_2e33d())
                        && FunctionTemplateInfo::BreakAtEntry(
                            internal_Cast_Tagged_Object_SourceLocation_520_19179::<FunctionTemplateInfo>(
                                getter.internal_op_deref_const_2e33d(),
                                SourceLocation::CurrentIfDebug(),
                            )
                            .op_arrow(),
                            IC::isolate(this as *const IC),
                        ))
                        || (IsJSFunction(getter.internal_op_deref_const_2e33d())
                            && SharedFunctionInfo::BreakAtEntry(
                                JSFunction::shared(
                                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
                                        getter.internal_op_deref_const_2e33d(),
                                        SourceLocation::CurrentIfDebug(),
                                    )
                                    .op_arrow(),
                                )
                                .op_arrow(),
                                IC::isolate(this as *const IC),
                            ))
                    {
                        return MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<Smi>(
                            LoadHandler::LoadSlow(IC::isolate(this as *const IC)),
                        ));
                    }
                    let mut smi_handler = Handle::<Smi>::new();
                    rt::local!(call_optimization, CallOptimization);
                    CallOptimization::ctor_Isolate(call_optimization, IC::isolate(this as *const IC), getter);
                    if CallOptimization::is_simple_api_call(call_optimization) {
                        let mut holder_lookup: CallOptimization_HolderLookup = 0;
                        let api_holder = DirectHandle::<JSObject>::internal_new_T_674_f08ef(
                            CallOptimization::LookupHolderOfExpectedType_Isolate(
                                call_optimization,
                                IC::isolate(this as *const IC),
                                map,
                                &raw mut holder_lookup,
                            ),
                        );
                        if !CallOptimization::IsCompatibleReceiverMap(
                            call_optimization,
                            api_holder,
                            holder,
                            holder_lookup,
                        ) || !JSReceiver::HasFastProperties(
                            holder.internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
                        ) {
                            return MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<Smi>(
                                LoadHandler::LoadSlow(IC::isolate(this as *const IC)),
                            ));
                        }
                        smi_handler = LoadHandler::LoadApiGetter(IC::isolate(this as *const IC));
                        let accessor_context = GetAccessorContext(
                            call_optimization,
                            HeapObject::map(holder.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
                            IC::isolate(this as *const IC),
                        );
                        return MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<LoadHandler>(
                            LoadHandler::LoadFromPrototype(
                                IC::isolate(this as *const IC),
                                map,
                                DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSObject>(holder),
                                smi_handler.internal_op_deref_const_dc0a4(),
                                MaybeObjectDirectHandle::Weak(
                                    DirectHandle::<Object>::new_T_669::<FunctionTemplateInfo>(
                                        CallOptimization::api_call_info(call_optimization),
                                    ),
                                ),
                                MaybeObjectDirectHandle::Weak(DirectHandle::<Object>::new_T_669::<NativeContext>(
                                    accessor_context,
                                )),
                            ),
                        ));
                    }
                    if JSReceiver::HasFastProperties(
                        holder.internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
                    ) {
                        if holder_is_lookup_start_object {
                            return MaybeObjectHandle::Weak(Handle::<Object>::new_T_172::<AccessorPair>(
                                indirect_handle_Isolate_ptr::<AccessorPair>(
                                    accessor_pair,
                                    IC::isolate(this as *const IC),
                                ),
                            ));
                        }
                        return MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<LoadHandler>(
                            LoadHandler::LoadFromPrototype(
                                IC::isolate(this as *const IC),
                                map,
                                DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSObject>(holder),
                                LoadHandler::LoadAccessorFromPrototype(IC::isolate(this as *const IC))
                                    .internal_op_deref_const_d0b72(),
                                MaybeObjectDirectHandle::Weak(DirectHandle::<Object>::internal_new_T_674_f08ef(getter)),
                                MaybeObjectDirectHandle::new(),
                            ),
                        ));
                    }
                    if IsJSGlobalObject_Tagged_HeapObject(holder.internal_op_deref_const_a21ff().base) {
                        smi_handler = LoadHandler::LoadGlobal(IC::isolate(this as *const IC));
                        return MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<LoadHandler>(
                            LoadHandler::LoadFromPrototype(
                                IC::isolate(this as *const IC),
                                map,
                                DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSObject>(holder),
                                smi_handler.internal_op_deref_const_dc0a4(),
                                MaybeObjectDirectHandle::Weak(DirectHandle::<Object>::new_T_669::<PropertyCell>(
                                    LookupIterator::GetPropertyCell(lookup),
                                )),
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
                        return MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<Smi>(smi_handler));
                    }
                    return MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<LoadHandler>(
                        LoadHandler::LoadFromPrototype(
                            IC::isolate(this as *const IC),
                            map,
                            DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSObject>(holder),
                            smi_handler.internal_op_deref_const_dc0a4(),
                            MaybeObjectDirectHandle::new(),
                            MaybeObjectDirectHandle::new(),
                        ),
                    ));
                }
                let info = internal_Cast_T_SourceLocation_520_cef79::<Object, AccessorInfo>(
                    accessors,
                    SourceLocation::CurrentIfDebug(),
                );
                if AccessorInfo::replace_on_access(info.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
                    IC::set_slow_stub_reason(
                        this as *mut IC,
                        c"getter needs to be reconfigured to data property".as_ptr(),
                    );
                    return MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<Smi>(
                        LoadHandler::LoadSlow(IC::isolate(this as *const IC)),
                    ));
                }
                if !AccessorInfo::has_getter(
                    info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    IC::isolate(this as *const IC),
                ) || !JSReceiver::HasFastProperties(
                    holder.internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
                ) || (AccessorInfo::is_sloppy(info.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                    && !IsJSReceiver(receiver.internal_op_deref_const_1a7e3()))
                {
                    return MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<Smi>(
                        LoadHandler::LoadSlow(IC::isolate(this as *const IC)),
                    ));
                }
                let mut smi_handler = LoadHandler::LoadNativeDataProperty(
                    IC::isolate(this as *const IC),
                    LookupIterator::GetAccessorIndex(lookup),
                );
                if holder_is_lookup_start_object {
                    return MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<Smi>(smi_handler));
                }
                return MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<LoadHandler>(
                    LoadHandler::LoadFromPrototype(
                        IC::isolate(this as *const IC),
                        map,
                        DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSObject>(holder),
                        smi_handler.internal_op_deref_const_dc0a4(),
                        MaybeObjectDirectHandle::new(),
                        MaybeObjectDirectHandle::new(),
                    ),
                ));
            }
            LookupIterator::DATA => {
                let holder = LookupIterator::GetHolder::<JSReceiver>(lookup);
                let mut smi_handler = Handle::<Smi>::new();
                if LookupIterator::IsElement_Tagged_JSReceiver(lookup, holder.internal_op_deref_const_6bcd5()) {
                    return MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<Smi>(
                        LoadHandler::LoadSlow(IC::isolate(this as *const IC)),
                    ));
                }
                if LookupIterator::is_dictionary_holder(lookup) {
                    if IsJSGlobalObject_Tagged_HeapObject(holder.internal_op_deref_const_6bcd5().base) {
                        smi_handler = LoadHandler::LoadGlobal(IC::isolate(this as *const IC));
                        return MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<LoadHandler>(
                            LoadHandler::LoadFromPrototype(
                                IC::isolate(this as *const IC),
                                map,
                                holder,
                                smi_handler.internal_op_deref_const_dc0a4(),
                                MaybeObjectDirectHandle::Weak(DirectHandle::<Object>::new_T_669::<PropertyCell>(
                                    LookupIterator::GetPropertyCell(lookup),
                                )),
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
                        return MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<Smi>(smi_handler));
                    }
                } else {
                    let field = LookupIterator::GetFieldIndex(lookup);
                    let descriptor = LookupIterator::GetFieldDescriptorIndex(lookup);
                    smi_handler = LoadHandler::LoadField(IC::isolate(this as *const IC), field, descriptor);
                    if holder_is_lookup_start_object {
                        return MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<Smi>(smi_handler));
                    }
                }
                if LookupIterator::constness(lookup) == property_constness::kConst && !holder_is_lookup_start_object {
                    let mut value = DirectHandle::<Object>::internal_new_T_674_f08ef(LookupIterator::GetDataValue(
                        lookup,
                        StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true),
                    ));
                    if IsThinString(value.internal_op_deref_const_1a7e3()) {
                        value = DirectHandle::<Object>::new_T_669::<InternalizedString>(
                            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<InternalizedString>(
                                ThinString::actual(
                                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<ThinString>(
                                        value.internal_op_deref_const_1a7e3(),
                                        SourceLocation::CurrentIfDebug(),
                                    )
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
                    if !IsString(value.internal_op_deref_const_1a7e3())
                        || (IsString(value.internal_op_deref_const_1a7e3())
                            && IsInternalizedString(value.internal_op_deref_const_1a7e3()))
                    {
                        let weak_value = MaybeObjectDirectHandle::new_MaybeObjectHandle(
                            if IsSmi_Tagged_Object(value.internal_op_deref_const_1a7e3()) {
                                MaybeObjectHandle::new_Tagged_Object_Isolate_ptr(
                                    value.internal_op_deref_const_1a7e3(),
                                    IC::isolate(this as *const IC),
                                )
                            } else {
                                MaybeObjectHandle::Weak_Tagged_Object(
                                    value.internal_op_deref_const_1a7e3(),
                                    IC::isolate(this as *const IC),
                                )
                            },
                        );
                        smi_handler = LoadHandler::LoadConstantFromPrototype(IC::isolate(this as *const IC));
                        return MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<LoadHandler>(
                            LoadHandler::LoadFromPrototype(
                                IC::isolate(this as *const IC),
                                map,
                                holder,
                                smi_handler.internal_op_deref_const_dc0a4(),
                                weak_value,
                                MaybeObjectDirectHandle::new(),
                            ),
                        ));
                    }
                }
                return MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<LoadHandler>(
                    LoadHandler::LoadFromPrototype(
                        IC::isolate(this as *const IC),
                        map,
                        holder,
                        smi_handler.internal_op_deref_const_dc0a4(),
                        MaybeObjectDirectHandle::new(),
                        MaybeObjectDirectHandle::new(),
                    ),
                ));
            }
            LookupIterator::TYPED_ARRAY_INDEX_NOT_FOUND => {
                return MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<Smi>(
                    LoadHandler::LoadNonExistent(IC::isolate(this as *const IC)),
                ));
            }
            LookupIterator::JSPROXY => {
                // Private names on JSProxy is currently not supported.
                if Name::IsAnyPrivate(
                    LookupIterator::name(lookup).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ) {
                    return MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<Smi>(
                        LoadHandler::LoadSlow(IC::isolate(this as *const IC)),
                    ));
                }
                let slow_proxy_handler = MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<Smi>(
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
                    let proxy = LookupIterator::GetHolder::<JSProxy>(lookup);
                    let proxy_handler = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                        Tagged_Object::new_TaggedImpl_1_usize(
                            JSProxy::handler(proxy.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base.base,
                        ),
                        IC::isolate(this as *const IC),
                    );
                    let proxy_target = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                        Tagged_Object::new_TaggedImpl_1_usize(
                            JSProxy::target(proxy.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base.base,
                        ),
                        IC::isolate(this as *const IC),
                    );
                    if IsJSReceiver(proxy_handler.internal_op_deref_const_1a7e3())
                        && IsJSReceiver(proxy_target.internal_op_deref_const_1a7e3())
                    {
                        let js_proxy_handler = internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(
                            proxy_handler,
                            SourceLocation::CurrentIfDebug(),
                        );
                        let handler_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
                            HeapObject::map(js_proxy_handler.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                as *const HeapObject),
                            IC::isolate(this as *const IC),
                        );
                        let target = internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(
                            proxy_target,
                            SourceLocation::CurrentIfDebug(),
                        );
                        let target_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
                            HeapObject::map(
                                target.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
                            ),
                            IC::isolate(this as *const IC),
                        );
                        // We require the target object to be extensible (to avoid proxy
                        // consistency checks) and neither handler nor target to have special
                        // properties (such as interceptors or access checks).
                        if !Map::is_extensible(target_map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                            || Map::is_dictionary_map(target_map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                            || Map::is_dictionary_map(handler_map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                            || IsSpecialReceiverMap(target_map.internal_op_deref_const_6bcd5())
                            || IsSpecialReceiverMap(handler_map.internal_op_deref_const_6bcd5())
                        {
                            return slow_proxy_handler;
                        }
                        let name = LookupIterator::GetName(lookup);
                        // Non configurable property on the target object requires more checks
                        // (e.g., the proxy must return a value compatible with the target
                        // object value). The fast case only supports cases where the check is
                        // not needed.
                        let mut has_non_configurable = false;
                        let descriptors = DirectHandle::<DescriptorArray>::internal_new_T_Isolate_ptr_439a9(
                            Map::instance_descriptors(target_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                            IC::isolate(this as *const IC),
                        );
                        let descriptor = DescriptorArray::Search_Tagged_Map(
                            descriptors.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                            name.internal_op_deref_const_6bcd5(),
                            target_map.internal_op_deref_const_6bcd5(),
                            false,
                        );
                        if descriptor.is_found() {
                            let details = DescriptorArray::GetDetails(
                                Map::instance_descriptors(
                                    target_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                )
                                .op_arrow(),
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
                        let get_string = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                            FactoryBase::<Factory>::internal_get_string_1626c(Isolate::factory(IC::isolate(
                                this as *const IC,
                            ))
                                as *mut FactoryBase<Factory>),
                        );
                        rt::local!(it, LookupIterator);
                        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8d631(
                            it,
                            IC::isolate(this as *const IC),
                            DirectHandle::<JSAny>::new_T_669::<JSReceiver>(js_proxy_handler),
                            DirectHandle::<Name>::new_T_669::<String_>(get_string),
                            DirectHandle::<JSAny>::new_T_669::<JSReceiver>(js_proxy_handler),
                            LookupIterator::OWN_SKIP_INTERCEPTOR,
                        );
                        if LookupIterator::state(it) == LookupIterator::DATA
                            && LookupIterator::HolderIsReceiver(it)
                            && JSReceiver::HasFastProperties(
                                js_proxy_handler.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                            )
                            && LookupIterator::property_details(it).location() == property_location::kField
                        {
                            let trap_method =
                                DirectHandle::<Object>::internal_new_T_674_f08ef(LookupIterator::GetDataValue(
                                    it,
                                    StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true),
                                ));
                            let get_smi_handler =
                                DirectHandle::<Smi>::internal_new_T_674_f08ef(LoadHandler::LoadField(
                                    IC::isolate(this as *const IC),
                                    LookupIterator::GetFieldIndex(it),
                                    LookupIterator::GetFieldDescriptorIndex(it),
                                ));
                            let mut trap = DirectHandle::<JSFunction>::new();
                            if TryCast_JSFunction_Object_DirectHandle(trap_method, &raw mut trap) {
                                if !SharedFunctionInfo::is_class_constructor(
                                    JSFunction::shared(trap.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                                        .op_arrow(),
                                ) {
                                    return MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<
                                        LoadHandler,
                                    >(
                                        LoadHandler::LoadProxyFast(
                                            IC::isolate(this as *const IC),
                                            target_map,
                                            handler_map,
                                            get_smi_handler,
                                            DirectHandle::<Object>::new_T_669::<JSFunction>(trap),
                                        ),
                                    ));
                                }
                            }
                        }
                    }
                    return slow_proxy_handler;
                }
                let holder_proxy = LookupIterator::GetHolder::<JSProxy>(lookup);
                return MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<LoadHandler>(
                    LoadHandler::LoadFromPrototype(
                        IC::isolate(this as *const IC),
                        map,
                        DirectHandle::<JSReceiver>::new_T_669::<JSProxy>(holder_proxy),
                        LoadHandler::LoadProxy(IC::isolate(this as *const IC)).internal_op_deref_const_dc0a4(),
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
        MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<InstructionStream>(Handle::<
            InstructionStream,
        >::null()))
    }
}

impl KeyedLoadIC {
    pub unsafe fn GetKeyedAccessLoadModeFor(this: *const Self, receiver_map: DirectHandle<Map>) -> KeyedAccessLoadMode {
        let handler = FeedbackNexus::FindHandlerForMap(IC::nexus_const(this as *const IC), receiver_map);
        if handler.is_null() {
            return keyed_access_load_mode::kInBounds;
        }
        LoadHandler::GetKeyedAccessLoadMode(handler.op_deref())
    }
}

/// Returns whether the load mode transition is allowed.
pub unsafe fn AllowedHandlerChange(old_mode: KeyedAccessLoadMode, new_mode: KeyedAccessLoadMode) -> bool {
    // Only allow transitions to allow OOB or allow converting a hole to
    // undefined.
    ((old_mode ^ GeneralizeKeyedAccessLoadMode(old_mode, new_mode)) & 3) != 0
}

impl KeyedLoadIC {
    /// receiver is HeapObject because it could be a String or a JSObject
    pub unsafe fn UpdateLoadElement(
        this: *mut Self,
        receiver: DirectHandle<HeapObject>,
        new_load_mode: KeyedAccessLoadMode,
    ) {
        if !IC::CanUpdateElementIC(this as *const IC) {
            return;
        }
        let receiver_map = Handle::<Map>::internal_new_T_Isolate_ptr_8d6f3(
            HeapObject::map(receiver.op_arrow().internal_op_arrow_const_3ce6b().op_arrow()),
            IC::isolate(this as *const IC),
        );
        rt::local!(target_maps_and_handlers, MapsAndHandlers);
        MapsAndHandlers::ctor(target_maps_and_handlers, IC::isolate(this as *const IC));
        let _target_maps_and_handlers = rt::guard(target_maps_and_handlers);
        FeedbackNexus::ExtractMapsAndHandlers(
            IC::nexus(this as *mut IC),
            target_maps_and_handlers,
            &mut rt::scoped(__Cr_function_fn_c0c0a::__Cr_new_d15c2()).0,
        );
        if MapsAndHandlers::empty(target_maps_and_handlers) {
            let handler = DirectHandle::<Object>::internal_new_T_674_f08ef(Self::LoadElementHandler(
                this,
                DirectHandle::<Map>::internal_new_T_674_f08ef(receiver_map),
                new_load_mode,
                MaybeDirectHandle::<Map>::new(),
            ));
            IC::ConfigureVectorState_DirectHandle_Name_DirectHandle_Map_DirectHandle(
                this as *mut IC,
                DirectHandle::<Name>::new(),
                DirectHandle::<Map>::internal_new_T_674_f08ef(receiver_map),
                handler,
            );
            return;
        }
        let range_1 = MapsAndHandlers::maps(target_maps_and_handlers);
        for map in rt::values(range_1.begin(), range_1.end()) {
            if map.is_null() {
                continue;
            }
            if Map::instance_type(map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                == instance_types::JS_PRIMITIVE_WRAPPER_TYPE
            {
                IC::set_slow_stub_reason(this as *mut IC, c"JSPrimitiveWrapper".as_ptr());
                return;
            }
            if Map::instance_type(map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                == instance_types::JS_PROXY_TYPE
            {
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
            if (IsJSObject_Tagged_HeapObject(receiver.internal_op_deref_const_e170f())
                && IsMoreGeneralElementsKindTransition(
                    Map::elements_kind(
                        MapsAndHandlers::op_index(target_maps_and_handlers, 0)
                            .first
                            .op_arrow()
                            .internal_op_arrow_const_e867b()
                            .op_arrow(),
                    ),
                    JSObject::GetElementsKind(
                        internal_Cast_T_SourceLocation_520_cef79::<HeapObject, JSObject>(
                            receiver,
                            SourceLocation::CurrentIfDebug(),
                        )
                        .op_arrow()
                        .internal_op_arrow_const_e867b()
                        .op_arrow(),
                    ),
                ))
                || IsWasmObject_Tagged_HeapObject(receiver.internal_op_deref_const_e170f())
            {
                let handler = DirectHandle::<Object>::internal_new_T_674_f08ef(Self::LoadElementHandler(
                    this,
                    DirectHandle::<Map>::internal_new_T_674_f08ef(receiver_map),
                    new_load_mode,
                    MaybeDirectHandle::<Map>::new(),
                ));
                IC::ConfigureVectorState_DirectHandle_Name_DirectHandle_Map_DirectHandle(
                    this as *mut IC,
                    DirectHandle::<Name>::new(),
                    DirectHandle::<Map>::internal_new_T_674_f08ef(receiver_map),
                    handler,
                );
                return;
            }
        }
        // Determine the list of receiver maps that this call site has seen,
        // adding the map that was just encountered.
        let mut old_load_mode = keyed_access_load_mode::kInBounds;
        if !AddOneReceiverMapIfMissing(target_maps_and_handlers, receiver_map) {
            old_load_mode =
                Self::GetKeyedAccessLoadModeFor(this, DirectHandle::<Map>::internal_new_T_674_f08ef(receiver_map));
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
            let handler = DirectHandle::<Object>::internal_new_T_674_f08ef(Self::LoadElementHandler(
                this,
                DirectHandle::<Map>::internal_new_T_674_f08ef(receiver_map),
                new_load_mode,
                MaybeDirectHandle::<Map>::new(),
            ));
            IC::ConfigureVectorState_DirectHandle_Name_DirectHandle_Map_DirectHandle(
                this as *mut IC,
                DirectHandle::<Name>::new(),
                DirectHandle::<Map>::internal_new_T_674_f08ef(receiver_map),
                handler,
            );
        } else if MapsAndHandlers::size(new_maps_and_handlers) == 1 {
            IC::ConfigureVectorState_DirectHandle_Name_DirectHandle_Map_MaybeObjectD(
                this as *mut IC,
                DirectHandle::<Name>::new(),
                MapsAndHandlers::op_index(new_maps_and_handlers, 0).first,
                &MapsAndHandlers::op_index(new_maps_and_handlers, 0).second,
            );
        } else {
            IC::ConfigureVectorState_DirectHandle_Name_MapsAndHandlers_ref(
                this as *mut IC,
                DirectHandle::<Name>::new(),
                new_maps_and_handlers,
            );
        }
    }
}

pub unsafe fn AllowConvertHoleElementToUndefined(isolate: *mut Isolate, receiver_map: DirectHandle<Map>) -> bool {
    if IsJSTypedArrayMap(receiver_map.internal_op_deref_const_6bcd5()) {
        // For JSTypedArray we never lookup elements in the prototype chain.
        return true;
    }
    // For other {receiver}s we need to check the "no elements" protector.
    if Protectors::IsNoElementsIntact(isolate) {
        if IsStringMap(receiver_map.internal_op_deref_const_6bcd5()) {
            return true;
        }
        if IsJSObjectMap(receiver_map.internal_op_deref_const_6bcd5()) {
            // For other JSObjects (including JSArrays) we can only continue if
            // the {receiver}s prototype is either the initial Object.prototype
            // or the initial Array.prototype, which are both guarded by the
            // "no elements" protector checked above.
            let receiver_prototype =
                Map::prototype(receiver_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base;
            if Map::IsMapInArrayPrototypeChain(HeapObject::map(receiver_prototype.op_arrow()).op_arrow(), isolate) {
                return true;
            }
        }
    }
    false
}

pub unsafe fn IsOutOfBoundsAccess(receiver: DirectHandle<Object>, index: usize) -> bool {
    let length: usize = if IsJSArray(receiver.internal_op_deref_const_1a7e3()) {
        rt::f64_to_usize(Object::NumberValue_Tagged_Number(JSArray::length(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSArray>(
                receiver.internal_op_deref_const_1a7e3(),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
        )))
    } else if IsJSTypedArray(receiver.internal_op_deref_const_1a7e3()) {
        JSTypedArray::GetLength(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSTypedArray>(
                receiver.internal_op_deref_const_1a7e3(),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
        )
    } else if IsJSObject(receiver.internal_op_deref_const_1a7e3()) {
        *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            JSObject::elements(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSObject>(
                    receiver.internal_op_deref_const_1a7e3(),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            )
            .op_arrow(),
        )) as usize
    } else if IsString(receiver.internal_op_deref_const_1a7e3()) {
        String_::length(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                receiver.internal_op_deref_const_1a7e3(),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
        ) as usize
    } else {
        return false;
    };
    index >= length
}

pub unsafe fn GetNewKeyedLoadMode(
    isolate: *mut Isolate,
    receiver: DirectHandle<HeapObject>,
    index: usize,
    is_found: bool,
    result: MaybeDirectHandle<Object>,
) -> KeyedAccessLoadMode {
    let receiver_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
        HeapObject::map(
            internal_Cast_T_SourceLocation_520_cef79::<HeapObject, HeapObject>(
                receiver,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow()
            .internal_op_arrow_const_3ce6b()
            .op_arrow(),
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
    let elements_kind = Map::elements_kind(receiver_map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let mut always_handle_holes = elements_kind == HOLEY_ELEMENTS;
    // In bound access and did not read a hole.
    if is_found {
        // We can encode undefined in HOLEY_DOUBLE_ELEMENTS, so we always have to
        // check for those even if we found a value.
        if elements_kind == HOLEY_DOUBLE_ELEMENTS {
            let mut result_handle = DirectHandle::<Object>::new();
            if result.internal_ToHandle_T_const_282_87837(&raw mut result_handle) {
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
    let is_oob_access = IsOutOfBoundsAccess(DirectHandle::<Object>::new_T_669::<HeapObject>(receiver), index);
    if is_oob_access {
        return if always_handle_holes {
            keyed_access_load_mode::kHandleOOBAndHoles
        } else {
            keyed_access_load_mode::kHandleOOB
        };
    }
    // Read a hole.
    let handle_hole = IsHoleyElementsKind(elements_kind);
    if handle_hole { keyed_access_load_mode::kHandleHoles } else { keyed_access_load_mode::kInBounds }
}

pub unsafe fn GetUpdatedLoadModeForMap(
    isolate: *mut Isolate,
    map: DirectHandle<Map>,
    old_load_mode: KeyedAccessLoadMode,
    load_mode: KeyedAccessLoadMode,
) -> KeyedAccessLoadMode {
    // If we are not allowed to convert a hole to undefined, then we should not
    // handle OOB nor reading holes.
    if !AllowConvertHoleElementToUndefined(isolate, map) {
        return keyed_access_load_mode::kInBounds;
    }
    // Check if the elements kind allow reading a hole.
    let allow_reading_hole_element =
        IsHoleyElementsKind(Map::elements_kind(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()));
    let old_allow_oob = LoadModeHandlesOOB(old_load_mode);
    let old_allow_holes = LoadModeHandlesHoles(old_load_mode);
    let new_allow_oob = LoadModeHandlesOOB(load_mode);
    let new_allow_holes = LoadModeHandlesHoles(load_mode);
    let updated_allow_oob = old_allow_oob || new_allow_oob;
    let updated_allow_holes = allow_reading_hole_element && (old_allow_holes || new_allow_holes);
    CreateKeyedAccessLoadMode(updated_allow_oob, updated_allow_holes)
}

impl KeyedLoadIC {
    pub unsafe fn LoadElementHandler(
        this: *mut Self,
        receiver_map: DirectHandle<Map>,
        new_load_mode: KeyedAccessLoadMode,
        maybe_transition_target: MaybeDirectHandle<Map>,
    ) -> Handle<Object> {
        let instance_type = Map::instance_type(receiver_map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        if instance_type < instance_types::FIRST_NONSTRING_TYPE {
            if IC::IsAnyHas(this as *const IC) {
                return Handle::<Object>::new_T_172::<Smi>(LoadHandler::LoadSlow(IC::isolate(this as *const IC)));
            }
            return Handle::<Object>::new_T_172::<Smi>(LoadHandler::LoadIndexedString(
                IC::isolate(this as *const IC),
                new_load_mode,
            ));
        }
        if instance_type < instance_types::FIRST_JS_RECEIVER_TYPE {
            return Handle::<Object>::new_T_172::<Smi>(LoadHandler::LoadSlow(IC::isolate(this as *const IC)));
        }
        if instance_type == instance_types::JS_PROXY_TYPE {
            return Handle::<Object>::new_T_172::<Smi>(LoadHandler::LoadProxy(IC::isolate(this as *const IC)));
        }
        if Map::is_access_check_needed(receiver_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            return Handle::<Object>::new_T_172::<Smi>(LoadHandler::LoadSlow(IC::isolate(this as *const IC)));
        }
        // Has a getter interceptor, or is any has and has a query interceptor.
        if Map::has_indexed_interceptor(receiver_map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            && (InterceptorInfo::has_getter(
                Map::GetIndexedInterceptor(receiver_map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                    .op_arrow(),
            ) || (IC::IsAnyHas(this as *const IC)
                && InterceptorInfo::has_query(
                    Map::GetIndexedInterceptor(receiver_map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                        .op_arrow(),
                )))
            && !InterceptorInfo::non_masking(
                Map::GetIndexedInterceptor(receiver_map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                    .op_arrow(),
            )
        {
            return Handle::<Object>::new_T_172::<Code>(if IC::IsAnyHas(this as *const IC) {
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
            return Handle::<Object>::new_T_172::<Smi>(LoadHandler::LoadSlow(IC::isolate(this as *const IC)));
        }
        let elements_kind = Map::elements_kind(receiver_map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        if IsSloppyArgumentsElementsKind(elements_kind) {
            return Handle::<Object>::new_T_172::<Code>(if IC::IsAnyHas(this as *const IC) {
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
        if elements_kind == DICTIONARY_ELEMENTS {
            return Handle::<Object>::new_T_172::<Smi>(LoadHandler::LoadElement(
                IC::isolate(this as *const IC),
                elements_kind,
                is_js_array,
                new_load_mode,
            ));
        }
        let mut transition_target = DirectHandle::<Map>::new();
        if is_js_array && maybe_transition_target.internal_ToHandle_T_const_282_87837(&raw mut transition_target) {
            return Handle::<Object>::new_T_172::<Smi>(LoadHandler::TransitionAndLoadElement(
                IC::isolate(this as *const IC),
                Map::elements_kind(transition_target.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                new_load_mode,
            ));
        }
        Handle::<Object>::new_T_172::<Smi>(LoadHandler::LoadElement(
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
        let mut begin_1 = MapsAndHandlers::begin(old_maps_and_handlers);
        let end_1 = MapsAndHandlers::end(old_maps_and_handlers);
        while MapsAndHandlers_Iterator_::op_ne(&raw mut begin_1, end_1) {
            'next: {
                let mut parts = begin_1.op_deref();
                let old_map = __Cr_get_T_610_8d36b::<DirectHandle<Map>, MaybeObjectDirectHandle>(&raw mut parts);
                let maybe_old_handler =
                    __Cr_get_T_610_04e97::<DirectHandle<Map>, MaybeObjectDirectHandle>(&raw mut parts);
                // Filter out deprecated maps to ensure their instances get migrated.
                if Map::is_deprecated((*old_map).op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
                    break 'next;
                }
                let mut old_load_mode = keyed_access_load_mode::kInBounds;
                if !(*maybe_old_handler).is_null() {
                    old_load_mode = LoadHandler::GetKeyedAccessLoadMode((*maybe_old_handler).op_deref());
                }
                let tmap = Map::FindElementsKindTransitionedMap(
                    (*old_map).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    IC::isolate(this as *const IC),
                    span_DirectHandle_Map::__Cr_new_T_465_20c53(MapsAndHandlers::maps(old_maps_and_handlers)),
                    concurrency_mode::kSynchronous,
                );
                // Do not transition on load for simple map-change transitions (such as
                // PACKED_ELEMENTS -> HOLEY_ELEMENTS or SMI -> OBJECT), as they share the
                // same backing store representation and optimized code
                // (ConsolidateElementLoad) consolidates them without transitioning.
                if !tmap.base.is_null()
                    && !IsSimpleMapChangeTransition(
                        Map::elements_kind((*old_map).op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                        Map::elements_kind(tmap.op_arrow()),
                    )
                {
                    // Mark all stable receiver maps that have elements kind transition map
                    // among receiver_maps as unstable because the ICs and the optimizing
                    // compilers may perform an elements kind transition for this kind of
                    // receivers.
                    if Map::is_stable((*old_map).op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
                        Map::NotifyLeafMapLayoutChange(
                            (*old_map).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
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
                                MaybeDirectHandle::<Map>::new_T_263::<Map>(
                                    internal_handle_T_Isolate_ptr_72_3c72b::<Map>(tmap, IC::isolate(this as *const IC)),
                                ),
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
                                MaybeDirectHandle::<Map>::new(),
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

/// The cases where kIntPtr is returned must match what
/// CodeStubAssembler::TryToIntptr can handle!
pub unsafe fn TryConvertKey(
    mut key: Handle<Object>,
    isolate: *mut Isolate,
    index_out: *mut isize,
    name_out: *mut Handle<Name>,
) -> KeyType {
    let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
    if key.internal_op_deref_const_2e33d().base.op_eq::<1>(roots.undefined_value().base.base.base) {
        *name_out =
            Handle::<Name>::new_T_172::<InternalizedString>(FactoryBase::<Factory>::internal_undefined_string_21d3e(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ));
        return kName;
    }
    if key.internal_op_deref_const_2e33d().base.op_eq::<1>(roots.null_value().base.base.base) {
        *name_out = Handle::<Name>::new_T_172::<InternalizedString>(
            FactoryBase::<Factory>::internal_null_string_26a5c(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
        return kName;
    }
    if key.internal_op_deref_const_2e33d().base.op_eq::<1>(roots.true_value().base.base.base) {
        *name_out = Handle::<Name>::new_T_172::<InternalizedString>(
            FactoryBase::<Factory>::internal_true_string_f8266(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
        return kName;
    }
    if key.internal_op_deref_const_2e33d().base.op_eq::<1>(roots.false_value().base.base.base) {
        *name_out = Handle::<Name>::new_T_172::<InternalizedString>(
            FactoryBase::<Factory>::internal_false_string_6386e(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
        return kName;
    }
    if IsSmi_Tagged_Object(key.internal_op_deref_const_2e33d()) {
        *index_out = Smi::ToInt(key.internal_op_deref_const_2e33d()) as isize;
        return kIntPtr;
    }
    if IsHeapNumber(key.internal_op_deref_const_2e33d()) {
        let num = HeapNumber::value(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<HeapNumber>(
                key.internal_op_deref_const_2e33d(),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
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
    if IsString(key.internal_op_deref_const_2e33d()) {
        key = Handle::<Object>::new_T_172::<String_>(Factory::InternalizeString_String_(
            Isolate::factory(isolate),
            internal_Cast_T_SourceLocation_520_d4b93::<Object, String_>(key, SourceLocation::CurrentIfDebug()),
        ));
        let mut maybe_array_index: u32 = 0;
        if String_::AsArrayIndex(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                key.internal_op_deref_const_2e33d(),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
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
        *name_out = Handle::<Name>::new_T_172::<String_>(internal_Cast_T_SourceLocation_520_d4b93::<Object, String_>(
            key,
            SourceLocation::CurrentIfDebug(),
        ));
        return kName;
    }
    if IsSymbol(key.internal_op_deref_const_2e33d()) {
        *name_out = Handle::<Name>::new_T_172::<Symbol>(internal_Cast_T_SourceLocation_520_d4b93::<Object, Symbol>(
            key,
            SourceLocation::CurrentIfDebug(),
        ));
        return kName;
    }
    kBailout
}

pub unsafe fn IntPtrKeyToSize(index: isize, receiver: DirectHandle<HeapObject>, out: *mut usize) -> bool {
    if index < 0 {
        if IsJSTypedArray_Tagged_HeapObject(receiver.internal_op_deref_const_e170f()) {
            // For JSTypedArray receivers, we can support negative keys, which we
            // just map to a very large value. This is valid because all OOB accesses
            // (negative or positive) are handled the same way, and size_t::max is
            // guaranteed to be an OOB access.
            *out = usize::MAX;
            return true;
        }
        return false;
    }
    if index > JSObject::kMaxElementIndex as isize
        && !IsJSTypedArray_Tagged_HeapObject(receiver.internal_op_deref_const_e170f())
    {
        return false;
    }
    *out = index as usize;
    true
}

pub unsafe fn CanCache(receiver: DirectHandle<Object>, state: InlineCacheState) -> bool {
    if !(*v8_flags.p()).use_ic.to_bool() || state == inline_cache_state::NO_FEEDBACK {
        return false;
    }
    if !IsJSReceiver(receiver.internal_op_deref_const_1a7e3()) && !IsString(receiver.internal_op_deref_const_1a7e3()) {
        return false;
    }
    !IsAccessCheckNeeded(receiver.internal_op_deref_const_1a7e3())
        && !IsJSPrimitiveWrapper(receiver.internal_op_deref_const_1a7e3())
}

impl KeyedLoadIC {
    pub unsafe fn RuntimeLoad(
        this: *mut Self,
        object: DirectHandle<JSAny>,
        key: DirectHandle<Object>,
        is_found: *mut bool,
    ) -> MaybeDirectHandle<Object> {
        let mut result = DirectHandle::<Object>::new();
        if IC::IsKeyedLoadIC(this as *const IC) {
            if !Runtime::GetObjectProperty(
                IC::isolate(this as *const IC),
                object,
                key,
                DirectHandle::<JSAny>::new(),
                is_found,
            )
            .internal_To_T_const_289_0bbc7(&raw mut result)
            {
                return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
            }
        } else if !Runtime::HasProperty(
            IC::isolate(this as *const IC),
            DirectHandle::<Object>::new_T_669::<JSAny>(object),
            key,
        )
        .internal_To_T_const_289_0bbc7(&raw mut result)
        {
            return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        MaybeDirectHandle::<Object>::new_T_259::<Object>(result)
    }

    pub unsafe fn LoadName(
        this: *mut Self,
        object: Handle<JSAny>,
        key: DirectHandle<Object>,
        name: Handle<Name>,
    ) -> MaybeDirectHandle<Object> {
        let mut load_handle = DirectHandle::<Object>::new();
        if !LoadIC::Load(this as *mut LoadIC, object, name, true, DirectHandle::<JSAny>::new())
            .internal_To_T_const_289_0bbc7(&raw mut load_handle)
        {
            return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        if IC::vector_needs_update(this as *mut IC) {
            IC::ConfigureVectorState(this as *mut IC, inline_cache_state::MEGAMORPHIC, key);
            IC::TraceIC(this as *mut IC, c"LoadIC".as_ptr(), key);
        }
        MaybeDirectHandle::<Object>::new_T_259::<Object>(load_handle)
    }

    pub unsafe fn Load(this: *mut Self, object: Handle<JSAny>, key: Handle<Object>) -> MaybeDirectHandle<Object> {
        if MigrateDeprecated(
            IC::isolate(this as *const IC),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(object),
        ) {
            return Self::RuntimeLoad(
                this,
                DirectHandle::<JSAny>::internal_new_T_674_f08ef(object),
                DirectHandle::<Object>::internal_new_T_674_f08ef(key),
                std::ptr::null_mut::<bool>(),
            );
        }
        let mut maybe_index: isize = 0;
        let mut maybe_name = Handle::<Name>::new();
        let key_type = TryConvertKey(key, IC::isolate(this as *const IC), &raw mut maybe_index, &raw mut maybe_name);
        if key_type == kName {
            return Self::LoadName(this, object, DirectHandle::<Object>::internal_new_T_674_f08ef(key), maybe_name);
        }
        let mut is_found = false;
        let result = Self::RuntimeLoad(
            this,
            DirectHandle::<JSAny>::internal_new_T_674_f08ef(object),
            DirectHandle::<Object>::internal_new_T_674_f08ef(key),
            &raw mut is_found,
        );
        let mut index: usize = 0;
        if key_type == kIntPtr
            && CanCache(DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(object), IC::state(this as *const IC))
            && IntPtrKeyToSize(
                maybe_index,
                DirectHandle::<HeapObject>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                    JSAny,
                    HeapObject,
                >(
                    object, SourceLocation::CurrentIfDebug()
                )),
                &raw mut index,
            )
        {
            let receiver =
                DirectHandle::<HeapObject>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                    JSAny,
                    HeapObject,
                >(
                    object, SourceLocation::CurrentIfDebug()
                ));
            let load_mode = GetNewKeyedLoadMode(IC::isolate(this as *const IC), receiver, index, is_found, result);
            Self::UpdateLoadElement(this, receiver, load_mode);
            if IC::is_vector_set(this as *mut IC) {
                IC::TraceIC(this as *mut IC, c"LoadIC".as_ptr(), DirectHandle::<Object>::internal_new_T_674_f08ef(key));
            }
        }
        if IC::vector_needs_update(this as *mut IC) {
            IC::ConfigureVectorState(
                this as *mut IC,
                inline_cache_state::MEGAMORPHIC,
                DirectHandle::<Object>::internal_new_T_674_f08ef(key),
            );
            IC::TraceIC(this as *mut IC, c"LoadIC".as_ptr(), DirectHandle::<Object>::internal_new_T_674_f08ef(key));
        }
        result
    }
}

impl StoreIC {
    pub unsafe fn LookupForWrite(
        this: *mut Self,
        it: *mut LookupIterator,
        value: DirectHandle<Object>,
        store_origin: StoreOrigin,
    ) -> bool {
        // Disable ICs for non-JSObjects for now.
        let object = DirectHandle::<Object>::new_T_669::<JSAny>(LookupIterator::GetReceiver(it));
        if IsJSProxy(object.internal_op_deref_const_1a7e3()) {
            return true;
        }
        if !IsJSObject(object.internal_op_deref_const_1a7e3()) && !IsWasmObject(object.internal_op_deref_const_1a7e3())
        {
            return false;
        }
        let mut receiver =
            internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(object, SourceLocation::CurrentIfDebug());
        loop {
            'next: {
                match LookupIterator::state(it) {
                    LookupIterator::TRANSITION => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    LookupIterator::WASM_OBJECT => {
                        // Continue to the prototype, if present.
                        break 'next;
                    }
                    LookupIterator::JSPROXY => return true,
                    LookupIterator::MODULE_NAMESPACE => return false,
                    LookupIterator::INTERCEPTOR => {
                        let holder = LookupIterator::GetHolder::<JSObject>(it);
                        let info =
                            JSObject::GetNamedInterceptor(holder.op_arrow().internal_op_arrow_const_e867b().op_arrow());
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
                        if LookupIterator::GetHolder::<JSObject>(it)
                            .is_identical_to_711::<JSAny>(LookupIterator::lookup_start_object(it))
                            && !IsAccessCheckNeeded_Tagged_HeapObject(
                                LookupIterator::GetHolder::<JSObject>(it).internal_op_deref_const_6bcd5().base,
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
                        let holder = LookupIterator::GetHolder::<JSObject>(it);
                        if receiver.is_identical_to_711::<JSObject>(holder) {
                            LookupIterator::PrepareForDataProperty(it, value);
                            // The previous receiver map might just have been deprecated,
                            // so reload it.
                            IC::update_lookup_start_object_map(
                                this as *mut IC,
                                DirectHandle::<Object>::new_T_669::<JSReceiver>(receiver),
                            );
                            return true;
                        }
                        // Receiver != holder.
                        if IsJSGlobalProxy_Tagged_HeapObject(receiver.internal_op_deref_const_6bcd5().base) {
                            rt::local!(iter, PrototypeIterator);
                            PrototypeIterator::ctor_DirectHandle_JSReceiver(
                                iter,
                                IC::isolate(this as *const IC),
                                receiver,
                                kStartAtPrototype,
                                PrototypeIterator::END_AT_NULL,
                            );
                            return LookupIterator::GetHolder::<Object>(it)
                                .is_identical_to_711::<internal_Union_e13b5<JSReceiver, Null>>(
                                    PrototypeIterator::GetCurrent_PrototypeIterator_ref::<
                                        internal_Union_e13b5<JSReceiver, Null>,
                                    >(iter),
                                );
                        }
                        if LookupIterator::HolderIsReceiverOrHiddenPrototype(it) {
                            return false;
                        }
                        if LookupIterator::ExtendingNonExtensible(it, receiver) {
                            return false;
                        }
                        let rec = internal_Cast_T_SourceLocation_520_cef79::<
                            JSReceiver,
                            internal_Union_e13b5<JSObject, JSProxy>,
                        >(receiver, SourceLocation::CurrentIfDebug());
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
                            && GetShouldThrow(LookupIterator::isolate(it), v8_Nothing_135_f3b17()) == kThrowOnError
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
                        receiver = LookupIterator::GetStoreTarget::<JSReceiver>(it);
                        if LookupIterator::ExtendingNonExtensible(it, receiver) {
                            return false;
                        }
                        let rec = internal_Cast_T_SourceLocation_520_cef79::<
                            JSReceiver,
                            internal_Union_e13b5<JSObject, JSProxy>,
                        >(receiver, SourceLocation::CurrentIfDebug());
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
    pub unsafe fn Store(this: *mut Self, name: Handle<Name>, value: DirectHandle<Object>) -> MaybeDirectHandle<Object> {
        // Look up in script context table.
        let str_name =
            DirectHandle::<String_>::internal_new_T_674_f08ef(
                internal_Cast_T_SourceLocation_520_d4b93::<Name, String_>(name, SourceLocation::CurrentIfDebug()),
            );
        let global = Isolate::global_object(IC::isolate(this as *const IC));
        let script_contexts = DirectHandle::<ScriptContextTable>::internal_new_T_Isolate_ptr_439a9(
            Context::script_context_table(
                JSGlobalObject::native_context(global.internal_op_arrow_const_e867b().op_arrow()).op_arrow()
                    as *const Context,
            ),
            IC::isolate(this as *const IC),
        );
        let mut lookup_result = rt::room!(VariableLookupResult);
        if ScriptContextTable::Lookup(
            script_contexts.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            str_name,
            &raw mut lookup_result,
        ) {
            let script_context = ScriptContextTable::get(
                script_contexts.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                lookup_result.context_index,
            );
            if IsImmutableLexicalVariableMode(lookup_result.mode) {
                let isolate = IC::isolate(this as *const IC);
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError(Isolate::factory(isolate), message_template::kConstAssign)
                            .internal_op_deref_const_a21ff()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
            }
            if Context::IsElementTdzHole(script_context.op_arrow(), lookup_result.slot_index) {
                // Do not install stubs and stay pre-monomorphic for uninitialized
                // accesses.
                let isolate_2 = IC::isolate(this as *const IC);
                Isolate::Throw(
                    isolate_2,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::internal_NewReferenceError_MessageTemplate_T_1091_dac85::<Name>(
                            Isolate::factory(isolate_2),
                            message_template::kAccessedUninitializedVariable,
                            name,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
            }
            let use_ic =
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
                        DirectHandle::<Name>::internal_new_T_674_f08ef(name),
                        Handle::<Object>::new_T_172::<Smi>(StoreHandler::StoreSlow_Isolate_ptr(
                            IC::isolate(this as *const IC),
                            keyed_access_store_mode::kInBounds,
                        )),
                    );
                }
                IC::TraceIC(
                    this as *mut IC,
                    c"StoreGlobalIC".as_ptr(),
                    DirectHandle::<Object>::internal_new_T_674_84c5b::<Name>(name),
                );
            } else if IC::state(this as *const IC) == inline_cache_state::NO_FEEDBACK {
                IC::TraceIC(
                    this as *mut IC,
                    c"StoreGlobalIC".as_ptr(),
                    DirectHandle::<Object>::internal_new_T_674_84c5b::<Name>(name),
                );
            }
            Context::Set(
                DirectHandle::<Context>::internal_new_T_674_f08ef(internal_handle_T_Isolate_ptr_72_3c72b::<Context>(
                    script_context,
                    IC::isolate(this as *const IC),
                )),
                lookup_result.slot_index,
                value,
                IC::isolate(this as *const IC),
            );
            return MaybeDirectHandle::<Object>::new_T_259::<Object>(value);
        }
        StoreIC::Store(
            this as *mut StoreIC,
            Handle::<JSAny>::new_T_172::<JSGlobalObject>(global),
            name,
            value,
            store_origin::kNamed,
        )
    }
}

pub unsafe fn DefineOwnDataProperty(
    it: *mut LookupIterator,
    original_state: LookupIterator_State,
    value: DirectHandle<JSAny>,
    should_throw: Maybe<u32>,
    store_origin: StoreOrigin,
) -> Maybe<bool> {
    // It should not be possible to call DefineOwnDataProperty in a
    // contextual store (indicated by IsJSGlobalObject()).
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
                LookupIterator::GetHolder::<JSProxy>(it),
                DirectHandle::<Object>::new_T_669::<Name>(LookupIterator::GetName(it)),
                &raw mut new_desc,
                should_throw,
            );
        }
        LookupIterator::WASM_OBJECT => {
            if kThrowOnError == kDontThrow {
                return v8_Just_T_148_b0ff5::<bool>(false);
            } else {
                Isolate::Throw(
                    LookupIterator::isolate(it),
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError(
                            Isolate::factory(LookupIterator::isolate(it)),
                            message_template::kWasmObjectsAreOpaque,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return v8_Nothing_135_9b137();
            }
        }
        // When lazy feedback is disabled, the original state could be different
        // while the object is already prepared for TRANSITION.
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
                        return Object::AddDataProperty(
                            it,
                            DirectHandle::<Object>::new_T_669::<JSAny>(value),
                            NONE,
                            v8_Nothing_135_f3b17(),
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
        DirectHandle::<Object>::new_T_669::<JSAny>(value),
        NONE,
        should_throw,
        JSObject::DONT_FORCE_FIELD,
        enforce_define_semantics::kDefine,
        store_origin,
        MaybeDirectHandle::<Object>::new(),
    )
}

impl StoreIC {
    pub unsafe fn Store(
        this: *mut Self,
        object: Handle<JSAny>,
        name: Handle<Name>,
        value: DirectHandle<Object>,
        store_origin: StoreOrigin,
    ) -> MaybeDirectHandle<Object> {
        // TODO(verwaest): Let SetProperty do the migration, since storing a property
        // might deprecate the current map again, if value does not fit.
        if MigrateDeprecated(
            IC::isolate(this as *const IC),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(object),
        ) {
            // KeyedStoreIC should handle DefineKeyedOwnIC with deprecated maps directly
            // instead of reusing this method.
            rt::local!(key, PropertyKey);
            PropertyKey::ctor_Handle(key, IC::isolate(this as *const IC), name);
            if IC::IsDefineNamedOwnIC(this as *const IC) {
                if JSReceiver::CreateDataProperty(
                    IC::isolate(this as *const IC),
                    DirectHandle::<JSAny>::internal_new_T_674_f08ef(object),
                    *key,
                    value,
                    v8_Nothing_135_f3b17(),
                )
                .v8_IsEmpty_const_ccf13()
                {
                    return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
                }
            } else {
                rt::local!(it, LookupIterator);
                LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
                    it,
                    IC::isolate(this as *const IC),
                    DirectHandle::<JSAny>::internal_new_T_674_f08ef(object),
                    *key,
                    LookupIterator::DEFAULT,
                );
                if Object::SetProperty(it, value, store_origin::kNamed, v8_Nothing_135_f3b17()).v8_IsEmpty_const_ccf13()
                {
                    return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
                }
            }
            return MaybeDirectHandle::<Object>::new_T_259::<Object>(value);
        }
        let mut use_ic =
            IC::state(this as *const IC) != inline_cache_state::NO_FEEDBACK && (*v8_flags.p()).use_ic.to_bool();
        // If the object is undefined or null it's illegal to try to set any
        // properties on it; throw a TypeError in that case.
        if IsNullOrUndefined(object.internal_op_deref_const_fd519().base) {
            if use_ic {
                IC::update_lookup_start_object_map(
                    this as *mut IC,
                    DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(object),
                );
                IC::SetCache(
                    this as *mut IC,
                    DirectHandle::<Name>::internal_new_T_674_f08ef(name),
                    Handle::<Object>::new_T_172::<Smi>(StoreHandler::StoreSlow_Isolate_ptr(
                        IC::isolate(this as *const IC),
                        keyed_access_store_mode::kInBounds,
                    )),
                );
                IC::TraceIC(
                    this as *mut IC,
                    c"StoreIC".as_ptr(),
                    DirectHandle::<Object>::internal_new_T_674_84c5b::<Name>(name),
                );
            }
            return IC::TypeError(
                this as *mut IC,
                message_template::kNonObjectPropertyStoreWithProperty,
                Handle::<Object>::new_T_172::<Name>(name),
                Handle::<Object>::new_T_172::<JSAny>(object),
            );
        }
        JSObject::MakePrototypesFast(
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(object),
            kStartAtPrototype,
            IC::isolate(this as *const IC),
        );
        rt::local!(key, PropertyKey);
        PropertyKey::ctor_Handle(key, IC::isolate(this as *const IC), name);
        rt::local!(it, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
            it,
            IC::isolate(this as *const IC),
            DirectHandle::<JSAny>::internal_new_T_674_f08ef(object),
            *key,
            if IC::IsAnyDefineOwn(this as *const IC) { LookupIterator::OWN } else { LookupIterator::DEFAULT },
        );
        if Name::IsAnyPrivate(name.internal_op_arrow_const_e867b().op_arrow()) {
            if Name::IsAnyPrivateName(name.internal_op_arrow_const_e867b().op_arrow()) {
                let can_store = JSReceiver::CheckPrivateNameStore(it, IC::IsDefineKeyedOwnIC(this as *const IC));
                if can_store.v8_IsEmpty_const_ccf13() {
                    return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
                }
                if !Maybe::<bool>::v8_FromJust_const_fc48b(&raw const can_store) {
                    return MaybeDirectHandle::<Object>::new_T_263::<Undefined>(
                        FactoryBase::<Factory>::internal_undefined_value_cd139(Isolate::factory(IC::isolate(
                            this as *const IC,
                        ))
                            as *mut FactoryBase<Factory>),
                    );
                }
                // Restart the lookup iterator updated by CheckPrivateNameStore() for
                // UpdateCaches() to handle access checks.
                if use_ic && IsAccessCheckNeeded(object.internal_op_deref_const_fd519().base) {
                    LookupIterator::Restart(it);
                }
            }
            // IC handling of private fields/symbols stores on JSProxy is not
            // supported.
            if IsJSProxy(object.internal_op_deref_const_fd519().base) {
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
            && !Name::IsAnyPrivateName(name.internal_op_arrow_const_e867b().op_arrow())
            && IsJSObject(object.internal_op_deref_const_fd519().base)
            && !JSObject::HasNamedInterceptor(
                internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSObject>(object, SourceLocation::CurrentIfDebug())
                    .internal_op_arrow_const_e867b()
                    .op_arrow(),
            )
        {
            let can_define = JSObject::CheckIfCanDefineAsConfigurable(
                IC::isolate(this as *const IC),
                it,
                value,
                v8_Nothing_135_f3b17(),
            );
            if can_define.v8_IsEmpty_const_ccf13() {
                return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
            }
            if !Maybe::<bool>::v8_FromJust_const_fc48b(&raw const can_define) {
                return MaybeDirectHandle::<Object>::new_T_263::<Undefined>(
                    FactoryBase::<Factory>::internal_undefined_value_cd139(Isolate::factory(IC::isolate(
                        this as *const IC,
                    ))
                        as *mut FactoryBase<Factory>),
                );
            }
            // Restart the lookup iterator updated by CheckIfCanDefineAsConfigurable()
            // for UpdateCaches() to handle access checks.
            if use_ic && IsAccessCheckNeeded(object.internal_op_deref_const_fd519().base) {
                LookupIterator::Restart(it);
            }
        }
        if use_ic {
            Self::UpdateCaches(this, it, value, store_origin);
        } else if IC::state(this as *const IC) == inline_cache_state::NO_FEEDBACK {
            // Tracing IC Stats for No Feedback State.
            if IC::IsStoreGlobalIC(this as *const IC) {
                IC::TraceIC(
                    this as *mut IC,
                    c"StoreGlobalIC".as_ptr(),
                    DirectHandle::<Object>::internal_new_T_674_84c5b::<Name>(name),
                );
            } else {
                IC::TraceIC(
                    this as *mut IC,
                    c"StoreIC".as_ptr(),
                    DirectHandle::<Object>::internal_new_T_674_84c5b::<Name>(name),
                );
            }
        }
        // TODO(v8:12548): refactor DefinedNamedOwnIC and SetNamedIC as subclasses
        // of StoreIC so their logic doesn't get mixed here.
        // https://tc39.es/ecma262/#sec-definefield
        // https://tc39.es/ecma262/#sec-runtime-semantics-propertydefinitionevaluation
        // IsAnyDefineOwn() can be true when this method is reused by KeyedStoreIC.
        if IC::IsAnyDefineOwn(this as *const IC) {
            if Name::IsAnyPrivateName(name.internal_op_arrow_const_e867b().op_arrow()) {
                // We should define private fields without triggering traps or checking
                // extensibility.
                if JSReceiver::AddPrivateField(it, value, v8_Nothing_135_f3b17()).v8_IsEmpty_const_ccf13() {
                    return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
                }
            } else if DefineOwnDataProperty(
                it,
                original_state,
                internal_Cast_T_SourceLocation_520_cef79::<Object, JSAny>(value, SourceLocation::CurrentIfDebug()),
                v8_Nothing_135_f3b17(),
                store_origin,
            )
            .v8_IsEmpty_const_ccf13()
            {
                return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
            }
        } else {
            // TODO(ishell): deduce should throw from IC kind once it's reliable,
            // currently it is not if the feedback vector is not available.
            if Object::SetProperty(it, value, store_origin, v8_Nothing_135_f3b17()).v8_IsEmpty_const_ccf13() {
                return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
            }
        }
        MaybeDirectHandle::<Object>::new_T_259::<Object>(value)
    }

    /// Stub accessors.
    /// Update the inline cache and the global stub cache based on the
    /// lookup result.
    pub unsafe fn UpdateCaches(
        this: *mut Self,
        lookup: *mut LookupIterator,
        value: DirectHandle<Object>,
        store_origin: StoreOrigin,
    ) {
        let handler: MaybeObjectHandle = if LookupIterator::IsElement(lookup)
            && !IC::IsAnyDefineOwn(this as *const IC)
            && IsJSObject(LookupIterator::GetReceiver(lookup).internal_op_deref_const_8c205().base)
            && MayHaveTypedArrayInPrototypeChain(
                IC::isolate(this as *const IC),
                internal_Cast_T_SourceLocation_520_cef79::<JSAny, JSObject>(
                    LookupIterator::GetReceiver(lookup),
                    SourceLocation::CurrentIfDebug(),
                ),
            ) {
            // Make sure we don't handle this in IC if there's any JSTypedArray in
            // the {receiver}'s prototype chain, since that prototype is going to
            // swallow all stores that are out-of-bounds for said prototype, and we
            // just let the runtime deal with the complexity of this.
            IC::set_slow_stub_reason(this as *mut IC, c"typed array in the prototype chain".as_ptr());
            MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<Smi>(
                StoreHandler::StoreSlow_Isolate_ptr(IC::isolate(this as *const IC), keyed_access_store_mode::kInBounds),
            ))
        } else if Self::LookupForWrite(this, lookup, value, store_origin) {
            if IC::IsStoreGlobalIC(this as *const IC) {
                if LookupIterator::state(lookup) == LookupIterator::DATA
                    && LookupIterator::GetReceiver(lookup)
                        .is_identical_to_711::<Object>(LookupIterator::GetHolder::<Object>(lookup))
                {
                    // Now update the cell in the feedback vector.
                    FeedbackNexus::ConfigurePropertyCellMode(
                        IC::nexus(this as *mut IC),
                        LookupIterator::GetPropertyCell(lookup),
                    );
                    IC::TraceIC(
                        this as *mut IC,
                        c"StoreGlobalIC".as_ptr(),
                        DirectHandle::<Object>::new_T_669::<Name>(LookupIterator::GetName(lookup)),
                    );
                    return;
                }
                // See comment in LoadIC::UpdateCaches: own DATA properties above use
                // PropertyCell on the JSGlobalObject directly, whereas other handlers
                // (e.g. prototype accessors) substitute global_proxy as the receiver,
                // which may have been rebound to a cross-origin context upon detachment.
                if JSGlobalObject::IsDetached(
                    internal_Cast_T_SourceLocation_520_7b03b::<JSAny, JSGlobalObject>(
                        LookupIterator::GetReceiver(lookup).internal_op_deref_const_8c205(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                ) {
                    IC::set_slow_stub_reason(this as *mut IC, c"detached global object".as_ptr());
                    IC::SetCache(
                        this as *mut IC,
                        LookupIterator::GetName(lookup),
                        Handle::<Object>::new_T_172::<Smi>(StoreHandler::StoreSlow_Isolate_ptr(
                            IC::isolate(this as *const IC),
                            keyed_access_store_mode::kInBounds,
                        )),
                    );
                    IC::TraceIC(
                        this as *mut IC,
                        c"StoreGlobalIC".as_ptr(),
                        DirectHandle::<Object>::new_T_669::<Name>(LookupIterator::GetName(lookup)),
                    );
                    return;
                }
            }
            Self::ComputeHandler(this, lookup)
        } else {
            IC::set_slow_stub_reason(this as *mut IC, c"LookupForWrite said 'false'".as_ptr());
            MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<Smi>(
                StoreHandler::StoreSlow_Isolate_ptr(IC::isolate(this as *const IC), keyed_access_store_mode::kInBounds),
            ))
        };
        // Can't use {lookup->name()} because the LookupIterator might be in
        // "elements" mode for keys that are strings representing integers above
        // JSArray::kMaxIndex.
        IC::SetCache_MaybeObjectHandle_ref(this as *mut IC, LookupIterator::GetName(lookup), &raw const handler);
        IC::TraceIC(
            this as *mut IC,
            c"StoreIC".as_ptr(),
            DirectHandle::<Object>::new_T_669::<Name>(LookupIterator::GetName(lookup)),
        );
    }

    pub unsafe fn ComputeHandler(this: *mut Self, lookup: *mut LookupIterator) -> MaybeObjectHandle {
        match LookupIterator::state(lookup) {
            LookupIterator::TRANSITION => {
                let store_target = LookupIterator::GetStoreTarget::<JSObject>(lookup);
                if IsJSGlobalObject_Tagged_HeapObject(store_target.internal_op_deref_const_6bcd5().base) {
                    if IC::IsDefineKeyedOwnIC(this as *const IC) {
                        return MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<Smi>(
                            StoreHandler::StoreSlow_Isolate_ptr(
                                IC::isolate(this as *const IC),
                                keyed_access_store_mode::kInBounds,
                            ),
                        ));
                    }
                    let smi_handler = StoreHandler::StoreGlobalProxy(IC::isolate(this as *const IC));
                    let handler = StoreHandler::StoreThroughPrototype(
                        IC::isolate(this as *const IC),
                        DirectHandle::<Map>::internal_new_T_674_f08ef(IC::lookup_start_object_map(this as *mut IC)),
                        DirectHandle::<JSReceiver>::new_T_669::<JSObject>(store_target),
                        smi_handler.internal_op_deref_const_d0b72(),
                        MaybeObjectDirectHandle::Weak(DirectHandle::<Object>::new_T_669::<PropertyCell>(
                            LookupIterator::transition_cell(lookup),
                        )),
                        MaybeObjectDirectHandle::new(),
                    );
                    return MaybeObjectHandle::new_Handle_Object(handler);
                }
                // Dictionary-to-fast transitions are not expected and not supported.
                if IC::IsAnyDefineOwn(this as *const IC) {
                    return StoreHandler::StoreOwnTransition(
                        IC::isolate(this as *const IC),
                        indirect_handle_Isolate_ptr::<Map>(
                            LookupIterator::transition_map(lookup),
                            IC::isolate(this as *const IC),
                        ),
                    );
                }
                return StoreHandler::StoreTransition(
                    IC::isolate(this as *const IC),
                    indirect_handle_Isolate_ptr::<Map>(
                        LookupIterator::transition_map(lookup),
                        IC::isolate(this as *const IC),
                    ),
                );
            }
            LookupIterator::INTERCEPTOR => {
                let holder = LookupIterator::GetHolder::<JSObject>(lookup);
                let info = DirectHandle::<InterceptorInfo>::internal_new_T_Isolate_ptr_439a9(
                    JSObject::GetNamedInterceptor(holder.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    IC::isolate(this as *const IC),
                );
                if LookupIterator::HolderIsReceiverOrHiddenPrototype(lookup) {
                    // TODO(ishell): make store global ic kind reliable, currently it is
                    // not if the feedback vector is not available.
                    if IC::IsStoreGlobalIC(this as *const IC)
                        && GetShouldThrow(IC::isolate(this as *const IC), v8_Nothing_135_f3b17()) == kThrowOnError
                    {
                        // This is a contextual store to an interceptor object. Use slow
                        // handler because before calling the setter callback we need to
                        // check whether the property exists. See
                        // https://tc39.es/ecma262/#sec-object-environment-records-setmutablebinding-n-v-s
                        let smi_handler = StoreHandler::StoreSlow_Isolate_ptr(
                            IC::isolate(this as *const IC),
                            keyed_access_store_mode::kInBounds,
                        );
                        return MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<Smi>(smi_handler));
                    }
                    if InterceptorInfo::has_setter(info.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                        && !IC::IsAnyDefineOwn(this as *const IC)
                    {
                        InterceptorInfo::non_masking(info.op_arrow().internal_op_arrow_const_e867b().op_arrow());
                        // We use complex data handler in order to cache the holder and
                        // interceptor info while also being able to use validity cell
                        // guarding against prototype chain modifications necessary for
                        // non-masking interceptors.
                        let handler = StoreHandler::StoreInterceptorHolderIsReceiver(
                            IC::isolate(this as *const IC),
                            DirectHandle::<Map>::internal_new_T_674_f08ef(IC::lookup_start_object_map(this as *mut IC)),
                            info,
                        );
                        return MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<StoreHandler>(
                            handler,
                        ));
                    }
                    let smi_handler = StoreHandler::StoreSlow_Isolate_ptr(
                        IC::isolate(this as *const IC),
                        keyed_access_store_mode::kInBounds,
                    );
                    return MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<Smi>(smi_handler));
                }
                // If the interceptor is a getter/query interceptor on the prototype
                // chain, return an invalidatable slow handler so it can turn fast
                // if the interceptor is masked by a regular property later.
                // Note, that in this case we don't need to call the setter callback
                // at all, we just need to query the interceptor to ensure that the
                // property does not exist or it's writable.
                // TODO(ishell): consider creating an appropriate simple store handler
                // instead of kSlow when possible.
                let holder_for_api = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
                    LookupIterator::GetHolderForApi(lookup),
                    IC::isolate(this as *const IC),
                );
                let smi_handler = StoreHandler::StoreSlow(keyed_access_store_mode::kInBounds);
                let handler = StoreHandler::StoreThroughPrototype(
                    IC::isolate(this as *const IC),
                    DirectHandle::<Map>::internal_new_T_674_f08ef(IC::lookup_start_object_map(this as *mut IC)),
                    DirectHandle::<JSReceiver>::new_T_669::<JSObject>(holder_for_api),
                    smi_handler,
                    MaybeObjectDirectHandle::new(),
                    MaybeObjectDirectHandle::new(),
                );
                return MaybeObjectHandle::new_Handle_Object(handler);
            }
            LookupIterator::ACCESSOR => {
                // This is currently guaranteed by checks in StoreIC::Store.
                let receiver = internal_Cast_T_SourceLocation_520_cef79::<JSAny, JSReceiver>(
                    LookupIterator::GetReceiver(lookup),
                    SourceLocation::CurrentIfDebug(),
                );
                let holder = indirect_handle_Isolate_ptr::<JSObject>(
                    LookupIterator::GetHolder::<JSObject>(lookup),
                    IC::isolate(this as *const IC),
                );
                if IC::IsAnyDefineOwn(this as *const IC) {
                    IC::set_slow_stub_reason(this as *mut IC, c"define own with existing accessor".as_ptr());
                    return MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<Smi>(
                        StoreHandler::StoreSlow_Isolate_ptr(
                            IC::isolate(this as *const IC),
                            keyed_access_store_mode::kInBounds,
                        ),
                    ));
                }
                if !JSReceiver::HasFastProperties(holder.internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver)
                {
                    IC::set_slow_stub_reason(this as *mut IC, c"accessor on slow map".as_ptr());
                    return MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<Smi>(
                        StoreHandler::StoreSlow_Isolate_ptr(
                            IC::isolate(this as *const IC),
                            keyed_access_store_mode::kInBounds,
                        ),
                    ));
                }
                let accessors = LookupIterator::GetAccessors(lookup);
                if IsAccessorInfo(accessors.internal_op_deref_const_1a7e3()) {
                    let info = internal_Cast_T_SourceLocation_520_cef79::<Object, AccessorInfo>(
                        accessors,
                        SourceLocation::CurrentIfDebug(),
                    );
                    if !AccessorInfo::has_setter(
                        info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        IC::isolate(this as *const IC),
                    ) {
                        IC::set_slow_stub_reason(this as *mut IC, c"setter == kNullAddress".as_ptr());
                        return MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<Smi>(
                            StoreHandler::StoreSlow_Isolate_ptr(
                                IC::isolate(this as *const IC),
                                keyed_access_store_mode::kInBounds,
                            ),
                        ));
                    }
                    if !LookupIterator::HolderIsReceiverOrHiddenPrototype(lookup) {
                        IC::set_slow_stub_reason(this as *mut IC, c"native data property in prototype chain".as_ptr());
                        return MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<Smi>(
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
                    if receiver.is_identical_to::<JSObject>(holder) {
                        return MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<Smi>(smi_handler));
                    }
                    return MaybeObjectHandle::new_Handle_Object(StoreHandler::StoreThroughPrototype(
                        IC::isolate(this as *const IC),
                        DirectHandle::<Map>::internal_new_T_674_f08ef(IC::lookup_start_object_map(this as *mut IC)),
                        DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSObject>(holder),
                        smi_handler.internal_op_deref_const_dc0a4(),
                        MaybeObjectDirectHandle::new(),
                        MaybeObjectDirectHandle::new(),
                    ));
                } else if IsAccessorPair(accessors.internal_op_deref_const_1a7e3()) {
                    let accessor_pair = internal_Cast_T_SourceLocation_520_cef79::<Object, AccessorPair>(
                        accessors,
                        SourceLocation::CurrentIfDebug(),
                    );
                    let setter = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
                        AccessorPair::setter(accessor_pair.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                        IC::isolate(this as *const IC),
                    );
                    if !IsCallableJSFunction(setter.internal_op_deref_const_2e33d())
                        && !IsFunctionTemplateInfo(setter.internal_op_deref_const_2e33d())
                    {
                        IC::set_slow_stub_reason(this as *mut IC, c"setter not a function".as_ptr());
                        return MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<Smi>(
                            StoreHandler::StoreSlow_Isolate_ptr(
                                IC::isolate(this as *const IC),
                                keyed_access_store_mode::kInBounds,
                            ),
                        ));
                    }
                    if (IsFunctionTemplateInfo(setter.internal_op_deref_const_2e33d())
                        && FunctionTemplateInfo::BreakAtEntry(
                            internal_Cast_Tagged_Object_SourceLocation_520_19179::<FunctionTemplateInfo>(
                                setter.internal_op_deref_const_2e33d(),
                                SourceLocation::CurrentIfDebug(),
                            )
                            .op_arrow(),
                            IC::isolate(this as *const IC),
                        ))
                        || (IsJSFunction(setter.internal_op_deref_const_2e33d())
                            && SharedFunctionInfo::BreakAtEntry(
                                JSFunction::shared(
                                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
                                        setter.internal_op_deref_const_2e33d(),
                                        SourceLocation::CurrentIfDebug(),
                                    )
                                    .op_arrow(),
                                )
                                .op_arrow(),
                                IC::isolate(this as *const IC),
                            ))
                    {
                        return MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<Smi>(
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
                        let api_holder = DirectHandle::<JSObject>::internal_new_T_674_f08ef(
                            CallOptimization::LookupHolderOfExpectedType_Isolate(
                                call_optimization,
                                IC::isolate(this as *const IC),
                                DirectHandle::<Map>::internal_new_T_674_f08ef(IC::lookup_start_object_map(
                                    this as *mut IC,
                                )),
                                &raw mut holder_lookup,
                            ),
                        );
                        if CallOptimization::IsCompatibleReceiverMap(
                            call_optimization,
                            api_holder,
                            holder,
                            holder_lookup,
                        ) {
                            let smi_handler = StoreHandler::StoreApiSetter(IC::isolate(this as *const IC));
                            let accessor_context = GetAccessorContext(
                                call_optimization,
                                HeapObject::map(holder.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
                                IC::isolate(this as *const IC),
                            );
                            return MaybeObjectHandle::new_Handle_Object(StoreHandler::StoreThroughPrototype(
                                IC::isolate(this as *const IC),
                                DirectHandle::<Map>::internal_new_T_674_f08ef(IC::lookup_start_object_map(
                                    this as *mut IC,
                                )),
                                DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSObject>(holder),
                                smi_handler.internal_op_deref_const_d0b72(),
                                MaybeObjectDirectHandle::Weak(
                                    DirectHandle::<Object>::new_T_669::<FunctionTemplateInfo>(
                                        CallOptimization::api_call_info(call_optimization),
                                    ),
                                ),
                                MaybeObjectDirectHandle::Weak(DirectHandle::<Object>::new_T_669::<NativeContext>(
                                    accessor_context,
                                )),
                            ));
                        }
                        IC::set_slow_stub_reason(this as *mut IC, c"incompatible receiver".as_ptr());
                        return MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<Smi>(
                            StoreHandler::StoreSlow_Isolate_ptr(
                                IC::isolate(this as *const IC),
                                keyed_access_store_mode::kInBounds,
                            ),
                        ));
                    } else if IsFunctionTemplateInfo(setter.internal_op_deref_const_2e33d()) {
                        IC::set_slow_stub_reason(this as *mut IC, c"setter non-simple template".as_ptr());
                        return MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<Smi>(
                            StoreHandler::StoreSlow_Isolate_ptr(
                                IC::isolate(this as *const IC),
                                keyed_access_store_mode::kInBounds,
                            ),
                        ));
                    }
                    if receiver.is_identical_to::<JSObject>(holder) {
                        return MaybeObjectHandle::Weak(Handle::<Object>::new_T_172::<AccessorPair>(
                            indirect_handle_Isolate_ptr::<AccessorPair>(accessor_pair, IC::isolate(this as *const IC)),
                        ));
                    }
                    return MaybeObjectHandle::new_Handle_Object(StoreHandler::StoreThroughPrototype(
                        IC::isolate(this as *const IC),
                        DirectHandle::<Map>::internal_new_T_674_f08ef(IC::lookup_start_object_map(this as *mut IC)),
                        DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSObject>(holder),
                        StoreHandler::StoreAccessorFromPrototype(IC::isolate(this as *const IC))
                            .internal_op_deref_const_d0b72(),
                        MaybeObjectDirectHandle::Weak(DirectHandle::<Object>::internal_new_T_674_f08ef(setter)),
                        MaybeObjectDirectHandle::new(),
                    ));
                }
                return MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<Smi>(
                    StoreHandler::StoreSlow_Isolate_ptr(
                        IC::isolate(this as *const IC),
                        keyed_access_store_mode::kInBounds,
                    ),
                ));
            }
            LookupIterator::DATA => {
                // This is currently guaranteed by checks in StoreIC::Store.
                let holder = LookupIterator::GetHolder::<JSObject>(lookup);
                // -------------- Elements (for TypedArrays) -------------
                if LookupIterator::IsElement_Tagged_JSReceiver(
                    lookup,
                    internal_Tagged_c3d49::<JSReceiver, Tagged_HeapObject>::internal_new_T_768_2b277::<JSObject>(
                        holder.internal_op_deref_const_6bcd5(),
                    ),
                ) {
                    return MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<Smi>(
                        StoreHandler::StoreSlow_Isolate_ptr(
                            IC::isolate(this as *const IC),
                            keyed_access_store_mode::kInBounds,
                        ),
                    ));
                }
                if LookupIterator::is_dictionary_holder(lookup) {
                    if IsJSGlobalObject_Tagged_HeapObject(holder.internal_op_deref_const_6bcd5().base) {
                        if IC::IsAnyDefineOwn(this as *const IC) {
                            return MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<Smi>(
                                StoreHandler::StoreSlow_Isolate_ptr(
                                    IC::isolate(this as *const IC),
                                    keyed_access_store_mode::kInBounds,
                                ),
                            ));
                        }
                        let smi_handler = StoreHandler::StoreGlobalProxy(IC::isolate(this as *const IC));
                        let handler = StoreHandler::StoreThroughPrototype(
                            IC::isolate(this as *const IC),
                            DirectHandle::<Map>::internal_new_T_674_f08ef(IC::lookup_start_object_map(this as *mut IC)),
                            DirectHandle::<JSReceiver>::new_T_669::<JSObject>(holder),
                            smi_handler.internal_op_deref_const_d0b72(),
                            MaybeObjectDirectHandle::Weak(DirectHandle::<Object>::new_T_669::<PropertyCell>(
                                LookupIterator::GetPropertyCell(lookup),
                            )),
                            MaybeObjectDirectHandle::new(),
                        );
                        return MaybeObjectHandle::new_Handle_Object(handler);
                    }
                    let handler = StoreHandler::StoreNormal(IC::isolate(this as *const IC));
                    return MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<Smi>(handler));
                }
                // -------------- Fields --------------
                if LookupIterator::property_details(lookup).location() == property_location::kField {
                    let descriptor = LookupIterator::GetFieldDescriptorIndex(lookup);
                    let index = LookupIterator::GetFieldIndex(lookup);
                    return MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<Smi>(
                        StoreHandler::StoreField_InternalIndex(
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
                return MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<Smi>(
                    StoreHandler::StoreSlow_Isolate_ptr(
                        IC::isolate(this as *const IC),
                        keyed_access_store_mode::kInBounds,
                    ),
                ));
            }
            LookupIterator::JSPROXY => {
                let receiver = internal_Cast_T_SourceLocation_520_cef79::<JSAny, JSReceiver>(
                    LookupIterator::GetReceiver(lookup),
                    SourceLocation::CurrentIfDebug(),
                );
                let holder = indirect_handle_Isolate_ptr::<JSProxy>(
                    LookupIterator::GetHolder::<JSProxy>(lookup),
                    IC::isolate(this as *const IC),
                );
                // IsDefineNamedOwnIC() is true when we are defining public fields on a
                // Proxy. IsDefineKeyedOwnIC() is true when we are defining computed
                // fields in a Proxy. In these cases use the slow stub to invoke the
                // define trap.
                if IC::IsDefineNamedOwnIC(this as *const IC) || IC::IsDefineKeyedOwnIC(this as *const IC) {
                    return MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<Smi>(
                        StoreHandler::StoreSlow_Isolate_ptr(
                            IC::isolate(this as *const IC),
                            keyed_access_store_mode::kInBounds,
                        ),
                    ));
                }
                return MaybeObjectHandle::new_Handle_Object(
                    StoreHandler::StoreProxy_Isolate_ptr_DirectHandle_Map_Handle_JSProxy_Dir(
                        IC::isolate(this as *const IC),
                        DirectHandle::<Map>::internal_new_T_674_f08ef(IC::lookup_start_object_map(this as *mut IC)),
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
        receiver_map: Handle<Map>,
        mut store_mode: KeyedAccessStoreMode,
        new_receiver_map: Handle<Map>,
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
                __Cr_function_fn_c0c0a::__Cr_ctor_Lambda_void_Lambda_647_37d06(
                    t_1.p(),
                    KeyedStoreIC_UpdateStoreElement_Lambda { this_: this },
                );
                t_1.live()
            });
        }
        if MapsAndHandlers::empty(target_maps_and_handlers) {
            let mut monomorphic_map = DirectHandle::<Map>::internal_new_T_674_f08ef(receiver_map);
            // If we transitioned to a map that is a more general map than incoming
            // then use the new map.
            if IC::IsTransitionOfMonomorphicTarget(
                this as *mut IC,
                receiver_map.internal_op_deref_const_a21ff(),
                new_receiver_map.internal_op_deref_const_a21ff(),
            ) {
                monomorphic_map = DirectHandle::<Map>::internal_new_T_674_f08ef(new_receiver_map);
            }
            let handler = DirectHandle::<Object>::internal_new_T_674_f08ef(Self::StoreElementHandler(
                this,
                monomorphic_map,
                store_mode,
                MaybeDirectHandle_Union_Smi_Cell::new_NullMaybeHandleType(kNullMaybeHandle),
            ));
            IC::ConfigureVectorState_DirectHandle_Name_DirectHandle_Map_DirectHandle(
                this as *mut IC,
                DirectHandle::<Name>::new(),
                monomorphic_map,
                handler,
            );
            return;
        }
        let range_1 = MapsAndHandlers::maps(target_maps_and_handlers);
        for map in rt::values(range_1.begin(), range_1.end()) {
            if !map.is_null()
                && Map::instance_type(map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                    == instance_types::JS_PRIMITIVE_WRAPPER_TYPE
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
            let transitioned_receiver_map = DirectHandle::<Map>::internal_new_T_674_f08ef(new_receiver_map);
            if IC::IsTransitionOfMonomorphicTarget(
                this as *mut IC,
                previous_receiver_map.internal_op_deref_const_6bcd5(),
                transitioned_receiver_map.internal_op_deref_const_6bcd5(),
            ) {
                // If the "old" and "new" maps are in the same elements map family, or
                // if they at least come from the same origin for a transitioning store,
                // stay MONOMORPHIC and use the map for the most generic ElementsKind.
                let handler = DirectHandle::<Object>::internal_new_T_674_f08ef(Self::StoreElementHandler(
                    this,
                    transitioned_receiver_map,
                    store_mode,
                    MaybeDirectHandle_Union_Smi_Cell::new_NullMaybeHandleType(kNullMaybeHandle),
                ));
                IC::ConfigureVectorState_DirectHandle_Name_DirectHandle_Map_DirectHandle(
                    this as *mut IC,
                    DirectHandle::<Name>::new(),
                    transitioned_receiver_map,
                    handler,
                );
                return;
            }
            // If there is no transition and if we have seen the same map earlier and
            // there is only a change in the store_mode we can still stay monomorphic.
            if receiver_map.base.is_identical_to_T::<Map>(previous_receiver_map)
                && new_receiver_map.base.is_identical_to(receiver_map.base)
                && StoreModeIsInBounds(old_store_mode)
                && !StoreModeIsInBounds(store_mode)
            {
                if IsJSArrayMap(receiver_map.internal_op_deref_const_a21ff())
                    && JSArray::MayHaveReadOnlyLength(receiver_map.internal_op_deref_const_a21ff())
                {
                    IC::set_slow_stub_reason(
                        this as *mut IC,
                        c"can't generalize store mode (potentially read-only length)".as_ptr(),
                    );
                    return;
                }
                // A "normal" IC that handles stores can switch to a version that can
                // grow at the end of the array, handle OOB accesses or copy COW arrays
                // and still stay MONOMORPHIC.
                let handler = DirectHandle::<Object>::internal_new_T_674_f08ef(Self::StoreElementHandler(
                    this,
                    DirectHandle::<Map>::internal_new_T_674_f08ef(receiver_map),
                    store_mode,
                    MaybeDirectHandle_Union_Smi_Cell::new_NullMaybeHandleType(kNullMaybeHandle),
                ));
                IC::ConfigureVectorState_DirectHandle_Name_DirectHandle_Map_DirectHandle(
                    this as *mut IC,
                    DirectHandle::<Name>::new(),
                    DirectHandle::<Map>::internal_new_T_674_f08ef(receiver_map),
                    handler,
                );
                return;
            }
        }
        let mut map_added = AddOneReceiverMapIfMissing(target_maps_and_handlers, receiver_map);
        if IC::IsTransitionOfMonomorphicTarget(
            this as *mut IC,
            receiver_map.internal_op_deref_const_a21ff(),
            new_receiver_map.internal_op_deref_const_a21ff(),
        ) {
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
                if IsJSArrayMap(map.internal_op_deref_const_6bcd5())
                    && JSArray::MayHaveReadOnlyLength(map.internal_op_deref_const_6bcd5())
                {
                    IC::set_slow_stub_reason(
                        this as *mut IC,
                        c"unsupported combination of arrays (potentially read-only length)".as_ptr(),
                    );
                    return;
                } else if Map::has_typed_array_or_rab_gsab_typed_array_elements(
                    map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ) {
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
            let handler = DirectHandle::<Object>::internal_new_T_674_f08ef(Self::StoreElementHandler(
                this,
                DirectHandle::<Map>::internal_new_T_674_f08ef(receiver_map),
                store_mode,
                MaybeDirectHandle_Union_Smi_Cell::new_NullMaybeHandleType(kNullMaybeHandle),
            ));
            IC::ConfigureVectorState_DirectHandle_Name_DirectHandle_Map_DirectHandle(
                this as *mut IC,
                DirectHandle::<Name>::new(),
                DirectHandle::<Map>::internal_new_T_674_f08ef(receiver_map),
                handler,
            );
        } else if MapsAndHandlers::size(target_maps_and_handlers) == 1 {
            let mut parts = MapsAndHandlers::op_index(target_maps_and_handlers, 0);
            let map = __Cr_get_T_610_8d36b::<DirectHandle<Map>, MaybeObjectDirectHandle>(&raw mut parts);
            let handler = __Cr_get_T_610_04e97::<DirectHandle<Map>, MaybeObjectDirectHandle>(&raw mut parts);
            IC::ConfigureVectorState_DirectHandle_Name_DirectHandle_Map_MaybeObjectD(
                this as *mut IC,
                DirectHandle::<Name>::new(),
                *map,
                handler,
            );
        } else {
            IC::ConfigureVectorState_DirectHandle_Name_MapsAndHandlers_ref(
                this as *mut IC,
                DirectHandle::<Name>::new(),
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
    pub unsafe fn call(this: *const Self, map: Handle<Map>) -> MaybeHandle<Map> {
        Map::TryUpdate(IC::isolate((*this).this_ as *const IC), map)
    }
}

impl KeyedStoreIC {
    pub unsafe fn StoreElementHandler(
        this: *mut Self,
        receiver_map: DirectHandle<Map>,
        store_mode: KeyedAccessStoreMode,
        prev_validity_cell: MaybeDirectHandle_Union_Smi_Cell,
    ) -> Handle<Object> {
        if !IsJSObjectMap(receiver_map.internal_op_deref_const_6bcd5())
            || Map::is_access_check_needed(receiver_map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            || Map::has_indexed_interceptor(receiver_map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            || Map::IsMapInArrayPrototypeChain(
                receiver_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                IC::isolate(this as *const IC),
            )
        {
            // DefineKeyedOwnIC, which is used to define computed fields in instances,
            // should handled by the slow stub below instead of the proxy stub.
            if IsJSProxyMap(receiver_map.internal_op_deref_const_6bcd5()) && !IC::IsDefineKeyedOwnIC(this as *const IC)
            {
                return Handle::<Object>::new_T_172::<Smi>(StoreHandler::StoreProxy_Isolate_ptr(IC::isolate(
                    this as *const IC,
                )));
            }
            if IsAnyWasmObjectMap(receiver_map.internal_op_deref_const_6bcd5()) {
                IC::set_slow_stub_reason(this as *mut IC, c"wasm object".as_ptr());
            }
            return Handle::<Object>::new_T_172::<Smi>(StoreHandler::StoreSlow_Isolate_ptr(
                IC::isolate(this as *const IC),
                store_mode,
            ));
        }
        // The only case when could keep using non-slow element store handler for
        // a fast array with potentially read-only elements is when it's an
        // initializing store to array literal.
        // TODO(ishell): move to StoreHandler::StoreElement().
        let code: Handle<Code>;
        if Map::has_sloppy_arguments_elements(receiver_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            code = StoreHandler::StoreSloppyArgumentsBuiltin(IC::isolate(this as *const IC), store_mode);
        } else if Map::has_fast_elements(receiver_map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            || Map::has_sealed_elements(receiver_map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            || Map::has_nonextensible_elements(receiver_map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            || Map::has_typed_array_or_rab_gsab_typed_array_elements(
                receiver_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            )
        {
            if IsJSArgumentsObjectMap(receiver_map.internal_op_deref_const_6bcd5())
                && Map::has_fast_packed_elements(receiver_map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            {
                // Allow fast behaviour for in-bounds stores while making it miss and
                // properly handle the out of bounds store case.
                code = StoreHandler::StoreFastElementBuiltin(
                    IC::isolate(this as *const IC),
                    keyed_access_store_mode::kInBounds,
                );
            } else {
                code = StoreHandler::StoreFastElementBuiltin(IC::isolate(this as *const IC), store_mode);
                if Map::has_typed_array_or_rab_gsab_typed_array_elements(
                    receiver_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ) {
                    return Handle::<Object>::new_T_172::<Code>(code);
                }
            }
        } else if IC::IsStoreInArrayLiteralIC(this as *const IC) {
            return Handle::<Object>::new_T_172::<Smi>(StoreHandler::StoreSlow_Isolate_ptr(
                IC::isolate(this as *const IC),
                store_mode,
            ));
        } else {
            return Handle::<Object>::new_T_172::<Smi>(StoreHandler::StoreSlow_Isolate_ptr(
                IC::isolate(this as *const IC),
                store_mode,
            ));
        }
        if IC::IsAnyDefineOwn(this as *const IC) || IC::IsStoreInArrayLiteralIC(this as *const IC) {
            return Handle::<Object>::new_T_172::<Code>(code);
        }
        let mut validity_cell = DirectHandle_Union_Smi_Cell::new();
        if !prev_validity_cell.internal_ToHandle_T_const_282_87837(&raw mut validity_cell) {
            validity_cell =
                DirectHandle_Union_Smi_Cell::internal_new_T_674_f08ef(Map::GetOrCreatePrototypeChainValidityCell(
                    receiver_map,
                    IC::isolate(this as *const IC),
                    std::ptr::null_mut::<DirectHandle<PrototypeInfo>>(),
                ));
        }
        if validity_cell.internal_op_deref_const_8c205().base.base.op_eq::<1>(Map::kNoValidityCellSentinel.base) {
            // There's no prototype validity cell to check, so we can just use the stub.
            return Handle::<Object>::new_T_172::<Code>(code);
        }
        let handler = Factory::NewStoreHandler(Isolate::factory(IC::isolate(this as *const IC)), 0);
        DataHandler::set_validity_cell(
            handler.internal_op_arrow_const_e867b().op_arrow() as *mut DataHandler,
            validity_cell.internal_op_deref_const_8c205(),
            UPDATE_WRITE_BARRIER,
        );
        DataHandler::set_smi_handler_Tagged_Code(
            handler.internal_op_arrow_const_e867b().op_arrow() as *mut DataHandler,
            code.internal_op_deref_const_a21ff(),
            UPDATE_WRITE_BARRIER,
        );
        Handle::<Object>::new_T_172::<StoreHandler>(handler)
    }

    pub unsafe fn StoreElementPolymorphicHandlers(
        this: *mut Self,
        receiver_maps_and_handlers: *mut MapsAndHandlers,
        store_mode: KeyedAccessStoreMode,
    ) {
        let mut receiver_maps = DirectHandleVector::<Map>::new_T::<Isolate>(IC::isolate(this as *const IC));
        let _receiver_maps = rt::guard(&raw mut receiver_maps);
        DirectHandleVector::<Map>::reserve(&raw mut receiver_maps, MapsAndHandlers::size(receiver_maps_and_handlers));
        let range_1 = MapsAndHandlers::maps(receiver_maps_and_handlers);
        for map in rt::values(range_1.begin(), range_1.end()) {
            DirectHandleVector::<Map>::push_back(&raw mut receiver_maps, map);
        }
        let mut i: usize = 0;
        while i < MapsAndHandlers::size(receiver_maps_and_handlers) {
            let mut parts = MapsAndHandlers::op_index(receiver_maps_and_handlers, i);
            let receiver_map = __Cr_get_T_610_8d36b::<DirectHandle<Map>, MaybeObjectDirectHandle>(&raw mut parts);
            let old_handler = __Cr_get_T_610_04e97::<DirectHandle<Map>, MaybeObjectDirectHandle>(&raw mut parts);
            let mut transition = DirectHandle::<Map>::new();
            let handler: DirectHandle<Object> = if Map::instance_type(
                (*receiver_map).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ) < instance_types::FIRST_JS_RECEIVER_TYPE
                || Map::ShouldCheckForReadOnlyElementsInPrototypeChain(
                    (*receiver_map).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    IC::isolate(this as *const IC),
                ) {
                DirectHandle::<Object>::internal_new_T_674_84c5b::<Smi>(StoreHandler::StoreSlow_Isolate_ptr(
                    IC::isolate(this as *const IC),
                    keyed_access_store_mode::kInBounds,
                ))
            } else {
                let tmap = Map::FindElementsKindTransitionedMap(
                    (*receiver_map).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    IC::isolate(this as *const IC),
                    span_DirectHandle_Map::new_DirectHandleVector_Map_ref(&raw mut receiver_maps),
                    concurrency_mode::kSynchronous,
                );
                if !tmap.base.is_null() {
                    if Map::is_stable((*receiver_map).op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
                        Map::NotifyLeafMapLayoutChange(
                            (*receiver_map).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                            IC::isolate(this as *const IC),
                        );
                    }
                    transition =
                        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(tmap, IC::isolate(this as *const IC));
                }
                let mut validity_cell = MaybeDirectHandle_Union_Smi_Cell::new();
                let mut old_handler_obj = Tagged_HeapObject::new();
                if !(*old_handler).is_null() && (*old_handler).op_deref().base.GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(&raw mut old_handler_obj) && IsDataHandler_Tagged_HeapObject(old_handler_obj) {
                    validity_cell = MaybeDirectHandle_Union_Smi_Cell::new_T_259::<internal_Union_e13b5<Smi, Cell>>(internal_direct_handle_T_Isolate_ptr_140_5390d::<internal_Union_e13b5<Smi, Cell>>(DataHandler::validity_cell(internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<DataHandler>(old_handler_obj, SourceLocation::CurrentIfDebug()).op_arrow()), IC::isolate(this as *const IC)));
                }
                // TODO(mythria): Do not recompute the handler if we know there is no
                // change in the handler.
                // TODO(mvstanton): The code below is doing pessimistic elements
                // transitions. I would like to stop doing that and rely on Allocation
                // Site Tracking to do a better job of ensuring the data types are what
                // they need to be. Not all the elements are in place yet, pessimistic
                // elements transitions are still important for performance.
                if !transition.is_null() {
                    DirectHandle::<Object>::internal_new_T_674_f08ef(StoreHandler::StoreElementTransition(
                        IC::isolate(this as *const IC),
                        *receiver_map,
                        transition,
                        store_mode,
                        validity_cell,
                    ))
                } else {
                    DirectHandle::<Object>::internal_new_T_674_f08ef(Self::StoreElementHandler(
                        this,
                        *receiver_map,
                        store_mode,
                        validity_cell,
                    ))
                }
            };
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

pub unsafe fn GetStoreMode(receiver: DirectHandle<JSObject>, index: usize) -> KeyedAccessStoreMode {
    let oob_access = IsOutOfBoundsAccess(DirectHandle::<Object>::new_T_669::<JSObject>(receiver), index);
    // Don't consider this a growing store if the store would send the receiver to
    // dictionary mode.
    let allow_growth = IsJSArray_Tagged_HeapObject(receiver.internal_op_deref_const_6bcd5().base)
        && oob_access
        && index <= JSArray::kMaxArrayIndex as usize
        && !JSObject::WouldConvertToSlowElements(
            receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            index as u32,
        );
    if allow_growth {
        return keyed_access_store_mode::kGrowAndHandleCOW;
    }
    if Map::has_typed_array_or_rab_gsab_typed_array_elements(
        HeapObject::map(receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).op_arrow(),
    ) && oob_access
    {
        return keyed_access_store_mode::kIgnoreTypedArrayOOB;
    }
    if FixedArrayBase::IsCowArray(
        JSObject::elements(receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
    ) {
        keyed_access_store_mode::kHandleCOW
    } else {
        keyed_access_store_mode::kInBounds
    }
}

impl KeyedStoreIC {
    pub unsafe fn Store(
        this: *mut Self,
        object: Handle<JSAny>,
        key: Handle<Object>,
        value: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Object> {
        // TODO(verwaest): Let SetProperty do the migration, since storing a property
        // might deprecate the current map again, if value does not fit.
        if MigrateDeprecated(
            IC::isolate(this as *const IC),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(object),
        ) {
            let mut result = DirectHandle::<Object>::new();
            // TODO(v8:12548): refactor DefineKeyedOwnIC as a subclass of StoreIC
            // so the logic doesn't get mixed here.
            if !(if IC::IsDefineKeyedOwnIC(this as *const IC) {
                Runtime::DefineObjectOwnProperty(
                    IC::isolate(this as *const IC),
                    DirectHandle::<JSAny>::internal_new_T_674_f08ef(object),
                    DirectHandle::<Object>::internal_new_T_674_f08ef(key),
                    value,
                    store_origin::kNamed,
                )
            } else {
                Runtime::SetObjectProperty(
                    IC::isolate(this as *const IC),
                    DirectHandle::<JSAny>::internal_new_T_674_f08ef(object),
                    DirectHandle::<Object>::internal_new_T_674_f08ef(key),
                    value,
                    store_origin::kMaybeKeyed,
                    v8_Nothing_135_f3b17(),
                )
            })
            .internal_To_T_const_289_0bbc7(&raw mut result)
            {
                return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
            }
            return MaybeDirectHandle::<Object>::new_T_259::<Object>(result);
        }
        let mut store_handle = DirectHandle::<Object>::new();
        let mut maybe_index: isize = 0;
        let mut maybe_name = Handle::<Name>::new();
        let key_type = TryConvertKey(key, IC::isolate(this as *const IC), &raw mut maybe_index, &raw mut maybe_name);
        if key_type == kName {
            if !StoreIC::Store(this as *mut StoreIC, object, maybe_name, value, store_origin::kMaybeKeyed)
                .internal_To_T_const_289_0bbc7(&raw mut store_handle)
            {
                return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
            }
            if IC::vector_needs_update(this as *mut IC) {
                if IC::ConfigureVectorState(
                    this as *mut IC,
                    inline_cache_state::MEGAMORPHIC,
                    DirectHandle::<Object>::internal_new_T_674_f08ef(key),
                ) {
                    IC::set_slow_stub_reason(this as *mut IC, c"unhandled internalized string key".as_ptr());
                    IC::TraceIC(
                        this as *mut IC,
                        c"StoreIC".as_ptr(),
                        DirectHandle::<Object>::internal_new_T_674_f08ef(key),
                    );
                }
            }
            return MaybeDirectHandle::<Object>::new_T_259::<Object>(store_handle);
        }
        JSObject::MakePrototypesFast(
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(object),
            kStartAtPrototype,
            IC::isolate(this as *const IC),
        );
        // TODO(jkummerow): Refactor the condition logic here and below.
        let mut use_ic = IC::state(this as *const IC) != inline_cache_state::NO_FEEDBACK
            && (*v8_flags.p()).use_ic.to_bool()
            && !IsStringWrapper(object.internal_op_deref_const_fd519().base)
            && !IsAccessCheckNeeded(object.internal_op_deref_const_fd519().base)
            && !IsJSGlobalProxy(object.internal_op_deref_const_fd519().base);
        if use_ic && !IsSmi_Tagged_Object(object.internal_op_deref_const_fd519().base) {
            // Don't use ICs for maps of the objects in Array's prototype chain. We
            // expect to be able to trap element sets to objects with those maps in
            // the runtime to enable optimization of element hole access.
            let heap_object =
                DirectHandle::<HeapObject>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                    JSAny,
                    HeapObject,
                >(
                    object, SourceLocation::CurrentIfDebug()
                ));
            if Map::IsMapInArrayPrototypeChain(
                HeapObject::map(heap_object.op_arrow().internal_op_arrow_const_3ce6b().op_arrow()).op_arrow(),
                IC::isolate(this as *const IC),
            ) {
                IC::set_slow_stub_reason(this as *mut IC, c"map in array prototype".as_ptr());
                use_ic = false;
            }
        }
        let mut old_receiver_map = Handle::<Map>::new();
        let mut is_arguments = false;
        let mut key_is_valid_index = key_type == kIntPtr;
        let mut store_mode = keyed_access_store_mode::kInBounds;
        if use_ic && IsJSReceiver(object.internal_op_deref_const_fd519().base) && key_is_valid_index {
            let receiver =
                DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                    JSAny,
                    JSReceiver,
                >(
                    object, SourceLocation::CurrentIfDebug()
                ));
            old_receiver_map = internal_handle_T_Isolate_ptr_72_3c72b::<Map>(
                HeapObject::map(receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
                IC::isolate(this as *const IC),
            );
            is_arguments = IsJSArgumentsObject_Tagged_HeapObject(receiver.internal_op_deref_const_6bcd5().base);
            let is_jsobject = IsJSObject_Tagged_HeapObject(receiver.internal_op_deref_const_6bcd5().base);
            let mut index: usize = 0;
            key_is_valid_index = IntPtrKeyToSize(
                maybe_index,
                DirectHandle::<HeapObject>::new_T_669::<JSReceiver>(receiver),
                &raw mut index,
            );
            if is_jsobject && !is_arguments && key_is_valid_index {
                let receiver_object =
                    DirectHandle::<JSObject>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                        JSAny,
                        JSObject,
                    >(
                        object, SourceLocation::CurrentIfDebug()
                    ));
                store_mode = GetStoreMode(receiver_object, index);
            }
        }
        // TODO(v8:12548): refactor DefineKeyedOwnIC as a subclass of StoreIC
        // so the logic doesn't get mixed here.
        let mut result: MaybeDirectHandle<Object> = if IC::IsDefineKeyedOwnIC(this as *const IC) {
            Runtime::DefineObjectOwnProperty(
                IC::isolate(this as *const IC),
                DirectHandle::<JSAny>::internal_new_T_674_f08ef(object),
                DirectHandle::<Object>::internal_new_T_674_f08ef(key),
                value,
                store_origin::kNamed,
            )
        } else {
            Runtime::SetObjectProperty(
                IC::isolate(this as *const IC),
                DirectHandle::<JSAny>::internal_new_T_674_f08ef(object),
                DirectHandle::<Object>::internal_new_T_674_f08ef(key),
                value,
                store_origin::kMaybeKeyed,
                v8_Nothing_135_f3b17(),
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
                } else if IsJSArray(object.internal_op_deref_const_fd519().base)
                    && StoreModeCanGrow(store_mode)
                    && JSArray::HasReadOnlyLength(DirectHandle::<JSArray>::internal_new_T_674_f08ef(
                        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSArray>(
                            object,
                            SourceLocation::CurrentIfDebug(),
                        ),
                    ))
                {
                    IC::set_slow_stub_reason(this as *mut IC, c"array has read only length".as_ptr());
                } else if IsJSObject(object.internal_op_deref_const_fd519().base)
                    && MayHaveTypedArrayInPrototypeChain(
                        IC::isolate(this as *const IC),
                        DirectHandle::<JSObject>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                            JSAny,
                            JSObject,
                        >(
                            object, SourceLocation::CurrentIfDebug()
                        )),
                    )
                {
                    // Make sure we don't handle this in IC if there's any JSTypedArray in
                    // the {receiver}'s prototype chain, since that prototype is going to
                    // swallow all stores that are out-of-bounds for said prototype, and we
                    // just let the runtime deal with the complexity of this.
                    IC::set_slow_stub_reason(this as *mut IC, c"typed array in the prototype chain".as_ptr());
                } else if key_is_valid_index {
                    if Map::is_abandoned_prototype_map(old_receiver_map.internal_op_arrow_const_e867b().op_arrow()) {
                        IC::set_slow_stub_reason(this as *mut IC, c"receiver with prototype map".as_ptr());
                    } else if IsAnyWasmObjectMap(old_receiver_map.internal_op_deref_const_a21ff()) {
                        // Handle object types for which we don't need to check for
                        // read-only prototype elements because we'll use the slow handler
                        // anyway.
                        let receiver = DirectHandle::<HeapObject>::internal_new_T_674_f08ef(
                            internal_Cast_T_SourceLocation_520_d4b93::<JSAny, HeapObject>(
                                object,
                                SourceLocation::CurrentIfDebug(),
                            ),
                        );
                        Self::UpdateStoreElement(
                            this,
                            old_receiver_map,
                            store_mode,
                            internal_handle_T_Isolate_ptr_72_3c72b::<Map>(
                                HeapObject::map(receiver.op_arrow().internal_op_arrow_const_3ce6b().op_arrow()),
                                IC::isolate(this as *const IC),
                            ),
                        );
                    } else if Map::has_dictionary_elements(old_receiver_map.internal_op_arrow_const_e867b().op_arrow())
                        || !Map::ShouldCheckForReadOnlyElementsInPrototypeChain(
                            old_receiver_map.internal_op_arrow_const_e867b().op_arrow(),
                            IC::isolate(this as *const IC),
                        )
                    {
                        // We should go generic if receiver isn't a dictionary, but our
                        // prototype chain does have dictionary elements. This ensures that
                        // other non-dictionary receivers in the polymorphic case benefit
                        // from fast path keyed stores.
                        let receiver = DirectHandle::<HeapObject>::internal_new_T_674_f08ef(
                            internal_Cast_T_SourceLocation_520_d4b93::<JSAny, HeapObject>(
                                object,
                                SourceLocation::CurrentIfDebug(),
                            ),
                        );
                        Self::UpdateStoreElement(
                            this,
                            old_receiver_map,
                            store_mode,
                            internal_handle_T_Isolate_ptr_72_3c72b::<Map>(
                                HeapObject::map(receiver.op_arrow().internal_op_arrow_const_3ce6b().op_arrow()),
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
                DirectHandle::<Object>::internal_new_T_674_f08ef(key),
            );
        }
        IC::TraceIC(this as *mut IC, c"StoreIC".as_ptr(), DirectHandle::<Object>::internal_new_T_674_f08ef(key));
        result
    }
}

pub unsafe fn StoreOwnElement(
    isolate: *mut Isolate,
    array: DirectHandle<JSArray>,
    index: Handle<Object>,
    value: DirectHandle<Object>,
) -> MaybeDirectHandle<Object> {
    rt::local!(key, PropertyKey);
    PropertyKey::internal_ctor_Isolate_ptr_T_171_6ae89::<Object>(key, isolate, index);
    rt::local!(it, LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
        it,
        isolate,
        DirectHandle::<JSAny>::new_T_669::<JSArray>(array),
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
        array: DirectHandle<JSArray>,
        index: Handle<Object>,
        value: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Object> {
        if !(*v8_flags.p()).use_ic.to_bool()
            || IC::state(this as *const IC) == inline_cache_state::NO_FEEDBACK
            || MigrateDeprecated(IC::isolate(this as *const IC), DirectHandle::<Object>::new_T_669::<JSArray>(array))
        {
            if StoreOwnElement(IC::isolate(this as *const IC), array, index, value).IsEmpty() {
                return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
            }
            IC::TraceIC(
                this as *mut IC,
                c"StoreInArrayLiteralIC".as_ptr(),
                DirectHandle::<Object>::internal_new_T_674_f08ef(index),
            );
            return MaybeDirectHandle::<Object>::new_T_259::<Object>(value);
        }
        // TODO(neis): Convert HeapNumber to Smi if possible?

        let mut store_mode = keyed_access_store_mode::kInBounds;
        if IsSmi_Tagged_Object(index.internal_op_deref_const_2e33d()) {
            let index32 = Smi::ToInt(index.internal_op_deref_const_2e33d()) as u32;
            store_mode = GetStoreMode(DirectHandle::<JSObject>::new_T_669::<JSArray>(array), index32 as usize);
        }
        let old_array_map = Handle::<Map>::internal_new_T_Isolate_ptr_8d6f3(
            HeapObject::map(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            IC::isolate(this as *const IC),
        );
        if StoreOwnElement(IC::isolate(this as *const IC), array, index, value).IsEmpty() {
            return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        if IsSmi_Tagged_Object(index.internal_op_deref_const_2e33d()) {
            KeyedStoreIC::UpdateStoreElement(
                this as *mut KeyedStoreIC,
                old_array_map,
                store_mode,
                internal_handle_T_Isolate_ptr_72_3c72b::<Map>(
                    HeapObject::map(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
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
                DirectHandle::<Object>::internal_new_T_674_f08ef(index),
            );
        }
        IC::TraceIC(
            this as *mut IC,
            c"StoreInArrayLiteralIC".as_ptr(),
            DirectHandle::<Object>::internal_new_T_674_f08ef(index),
        );
        MaybeDirectHandle::<Object>::new_T_259::<Object>(value)
    }
}

/// ----------------------------------------------------------------------------
/// Static IC stub generators.
///
///
pub unsafe fn Runtime_LoadIC_Miss(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // ----------------------------------------------------------------------------
    // Static IC stub generators.
    //
    //
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_LoadIC_Miss(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_LoadIC_Miss(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let mut receiver = args.at::<JSAny>(0);
    let key = args.at::<Name>(1);
    let slot = args.tagged_index_value_at(2);
    let vector = args.at::<FeedbackVector>(3);
    let vector_slot = FeedbackVector::ToSlot(slot as isize);
    // A monomorphic or polymorphic KeyedLoadIC with a string key can call the
    // LoadIC miss handler if the handler misses. Since the vector Nexus is
    // set up outside the IC, handle that here.
    let kind = FeedbackVector::GetKind(vector.internal_op_arrow_const_e867b().op_arrow(), vector_slot);
    if IsLoadICKind(kind) {
        rt::local!(ic, LoadIC);
        LoadIC::ctor(ic, isolate, vector, vector_slot, kind, caller_frame_type::kAny);
        let _ic = rt::guard(ic);
        IC::UpdateState(
            ic as *mut IC,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(receiver),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Name>(key),
        );
        let mut result = DirectHandle::<Object>::new();
        let isolate_2 = isolate;
        if !LoadIC::Load(ic, receiver, key, true, DirectHandle::<JSAny>::new())
            .internal_To_T_const_289_0bbc7(&raw mut result)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
            );
        }
        result.internal_op_deref_const_1a7e3()
    } else if IsLoadGlobalICKind(kind) {
        receiver = Handle::<JSAny>::new_T_172::<JSGlobalObject>(Isolate::global_object(isolate));
        rt::local!(ic, LoadGlobalIC);
        LoadGlobalIC::ctor(ic, isolate, vector, vector_slot, kind);
        let _ic_2 = rt::guard(ic);
        IC::UpdateState(
            ic as *mut IC,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(receiver),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Name>(key),
        );
        let mut result_2 = DirectHandle::<Object>::new();
        let isolate_3 = isolate;
        if !LoadGlobalIC::Load(ic, key, true).internal_To_T_const_289_0bbc7(&raw mut result_2) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
            );
        }
        result_2.internal_op_deref_const_1a7e3()
    } else {
        rt::local!(ic, KeyedLoadIC);
        KeyedLoadIC::ctor(ic, isolate, vector, vector_slot, kind);
        let _ic_3 = rt::guard(ic);
        IC::UpdateState(
            ic as *mut IC,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(receiver),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Name>(key),
        );
        let mut result_3 = DirectHandle::<Object>::new();
        let isolate_4 = isolate;
        if !KeyedLoadIC::Load(ic, receiver, Handle::<Object>::new_T_172::<Name>(key))
            .internal_To_T_const_289_0bbc7(&raw mut result_3)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
            );
        }
        result_3.internal_op_deref_const_1a7e3()
    }
}

pub unsafe fn Runtime_LoadIC_Miss_FromBaseline(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_LoadIC_Miss_FromBaseline(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_LoadIC_Miss_FromBaseline(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let receiver = args.at::<JSAny>(0);
    let key = args.at::<Name>(1);
    let slot = args.tagged_index_value_at(2);
    let vector = args.at::<FeedbackVector>(3);
    let vector_slot = FeedbackVector::ToSlot(slot as isize);
    let kind = FeedbackVector::GetKind(vector.internal_op_arrow_const_e867b().op_arrow(), vector_slot);
    rt::local!(ic, LoadIC);
    LoadIC::ctor(ic, isolate, vector, vector_slot, kind, caller_frame_type::kBaseline);
    let _ic = rt::guard(ic);
    IC::UpdateState(
        ic as *mut IC,
        DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(receiver),
        DirectHandle::<Object>::internal_new_T_674_84c5b::<Name>(key),
    );
    let mut result = DirectHandle::<Object>::new();
    let isolate_2 = isolate;
    if !LoadIC::Load(ic, receiver, key, true, DirectHandle::<JSAny>::new())
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_1a7e3()
}

pub unsafe fn Runtime_PatchLoadICUninitializedBaseline(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_PatchLoadICUninitializedBaseline(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_PatchLoadICUninitializedBaseline(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    rt::check!(
        Isolate::is_short_builtin_calls_enabled(isolate),
        V8_Fatal,
        c"isolate->is_short_builtin_calls_enabled()"
    );
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let receiver = args.at::<JSAny>(0);
    let key = args.at::<Name>(1);
    let slot = args.tagged_index_value_at(2);
    let vector = args.at::<FeedbackVector>(3);
    let vector_slot = FeedbackVector::ToSlot(slot as isize);
    let kind = FeedbackVector::GetKind(vector.internal_op_arrow_const_e867b().op_arrow(), vector_slot);
    // Get target builtin's address.
    rt::local!(nexus, FeedbackNexus);
    FeedbackNexus::ctor(nexus, isolate, vector, vector_slot);
    let target_builtin = FeedbackNexus::ic_handler(nexus);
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
        let pc = StackFrame::ReadPC(pc_address).wrapping_sub(Assembler::kCallTargetAddressOffset as usize);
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
    LoadIC::ctor(ic, isolate, Handle::<FeedbackVector>::new(), vector_slot, kind, caller_frame_type::kAny);
    let _ic = rt::guard(ic);
    let mut result = DirectHandle::<Object>::new();
    let isolate_2 = isolate;
    if !LoadIC::Load(ic, receiver, key, true, DirectHandle::<JSAny>::new())
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_1a7e3()
}

pub unsafe fn Runtime_GetStringLengthAndUpdateFeedback(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_GetStringLengthAndUpdateFeedback(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GetStringLengthAndUpdateFeedback(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = args.at::<String_>(0);
    let slot = args.tagged_index_value_at(1);
    let vector = args.at::<FeedbackVector>(2);
    let vector_slot = FeedbackVector::ToSlot(slot as isize);
    rt::local!(nexus, FeedbackNexus);
    FeedbackNexus::ctor(nexus, isolate, vector, vector_slot);
    let handler = MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<Code>(Builtins::code_handle(
        Isolate::builtins(isolate),
        builtin::LoadIC_StringLength,
    )));
    let receiver_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
        HeapObject::map(receiver.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
        isolate,
    );
    // Update feedback.
    FeedbackNexus::ConfigureMonomorphic(
        nexus,
        DirectHandle::<Name>::internal_new_T_674_f08ef(Handle::<Name>::null()),
        receiver_map,
        &MaybeObjectDirectHandle::new_MaybeObjectHandle(handler),
    );
    IC::OnFeedbackChanged_Isolate_ptr(
        isolate,
        vector.internal_op_deref_const_a21ff(),
        vector_slot,
        c"Monomorphic".as_ptr(),
    );
    Tagged_Object::new_TaggedImpl_1_usize(
        Smi::FromInt(String_::length(receiver.internal_op_arrow_const_e867b().op_arrow()) as i32).base,
    )
}

pub unsafe fn Runtime_LoadNoFeedbackIC_Miss(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_LoadNoFeedbackIC_Miss(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_LoadNoFeedbackIC_Miss(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let receiver = args.at::<JSAny>(0);
    let key = args.at::<Name>(1);
    let slot_kind = args.smi_value_at(2);
    let kind = slot_kind as FeedbackSlotKind;
    let vector = Handle::<FeedbackVector>::new();
    let vector_slot = FeedbackSlot::Invalid();
    // This function is only called after looking up in the ScriptContextTable so
    // it is safe to call LoadIC::Load for global loads as well.
    rt::local!(ic, LoadIC);
    LoadIC::ctor(ic, isolate, vector, vector_slot, kind, caller_frame_type::kAny);
    let _ic = rt::guard(ic);
    IC::UpdateState(
        ic as *mut IC,
        DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(receiver),
        DirectHandle::<Object>::internal_new_T_674_84c5b::<Name>(key),
    );
    let mut result = DirectHandle::<Object>::new();
    let isolate_2 = isolate;
    if !LoadIC::Load(ic, receiver, key, true, DirectHandle::<JSAny>::new())
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_1a7e3()
}

pub unsafe fn Runtime_LoadWithReceiverNoFeedbackIC_Miss(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_LoadWithReceiverNoFeedbackIC_Miss(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_LoadWithReceiverNoFeedbackIC_Miss(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let receiver = DirectHandle::<JSAny>::internal_new_T_674_f08ef(args.at::<JSAny>(0));
    let object = args.at::<JSAny>(1);
    let key = args.at::<Name>(2);
    let vector = Handle::<FeedbackVector>::new();
    let vector_slot = FeedbackSlot::Invalid();
    rt::local!(ic, LoadIC);
    LoadIC::ctor(ic, isolate, vector, vector_slot, feedback_slot_kind::kLoadProperty, caller_frame_type::kAny);
    let _ic = rt::guard(ic);
    IC::UpdateState(
        ic as *mut IC,
        DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(object),
        DirectHandle::<Object>::internal_new_T_674_84c5b::<Name>(key),
    );
    let mut result = DirectHandle::<Object>::new();
    let isolate_2 = isolate;
    if !LoadIC::Load(ic, object, key, true, receiver).internal_To_T_const_289_0bbc7(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_1a7e3()
}

pub unsafe fn Runtime_LoadGlobalIC_Miss(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_LoadGlobalIC_Miss(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_LoadGlobalIC_Miss(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let global = DirectHandle::<JSGlobalObject>::internal_new_T_674_f08ef(Isolate::global_object(isolate));
    let name = args.at::<String_>(0);
    let slot = args.tagged_index_value_at(1);
    let maybe_vector = args.at::<HeapObject>(2);
    let typeof_value = args.smi_value_at(3);
    let typeof_mode = typeof_value;
    let vector_slot = FeedbackVector::ToSlot(slot as isize);
    let mut vector = Handle::<FeedbackVector>::new();
    if !IsUndefined_Tagged_HeapObject(maybe_vector.internal_op_deref_const_34859()) {
        vector = internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, FeedbackVector>(
            maybe_vector,
            SourceLocation::CurrentIfDebug(),
        );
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
        DirectHandle::<Object>::new_T_669::<JSGlobalObject>(global),
        DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(name),
    );
    let mut result = DirectHandle::<Object>::new();
    let isolate_2 = isolate;
    if !LoadGlobalIC::Load(ic, Handle::<Name>::new_T_172::<String_>(name), true)
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_1a7e3()
}

pub unsafe fn Runtime_LoadGlobalIC_Slow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_LoadGlobalIC_Slow(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_LoadGlobalIC_Slow(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let name = args.at::<String_>(0);
    let slot = args.tagged_index_value_at(1);
    let vector = args.at::<FeedbackVector>(2);
    let vector_slot = FeedbackVector::ToSlot(slot as isize);
    let kind = FeedbackVector::GetKind(vector.internal_op_arrow_const_e867b().op_arrow(), vector_slot);
    rt::local!(ic, LoadGlobalIC);
    LoadGlobalIC::ctor(ic, isolate, vector, vector_slot, kind);
    let _ic = rt::guard(ic);
    let mut result = DirectHandle::<Object>::new();
    let isolate_2 = isolate;
    if !LoadGlobalIC::Load(ic, Handle::<Name>::new_T_172::<String_>(name), false)
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_1a7e3()
}

pub unsafe fn Runtime_LoadWithReceiverIC_Miss(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_LoadWithReceiverIC_Miss(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_LoadWithReceiverIC_Miss(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let receiver = DirectHandle::<JSAny>::internal_new_T_674_f08ef(args.at::<JSAny>(0));
    let object = args.at::<JSAny>(1);
    let key = args.at::<Name>(2);
    let slot = args.tagged_index_value_at(3);
    let vector = args.at::<FeedbackVector>(4);
    let vector_slot = FeedbackVector::ToSlot(slot as isize);
    rt::local!(ic, LoadIC);
    LoadIC::ctor(ic, isolate, vector, vector_slot, feedback_slot_kind::kLoadProperty, caller_frame_type::kAny);
    let _ic = rt::guard(ic);
    IC::UpdateState(
        ic as *mut IC,
        DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(object),
        DirectHandle::<Object>::internal_new_T_674_84c5b::<Name>(key),
    );
    let mut result = DirectHandle::<Object>::new();
    let isolate_2 = isolate;
    if !LoadIC::Load(ic, object, key, true, receiver).internal_To_T_const_289_0bbc7(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_1a7e3()
}

pub unsafe fn Runtime_KeyedLoadIC_Miss(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_KeyedLoadIC_Miss(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_KeyedLoadIC_Miss(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let receiver = args.at::<JSAny>(0);
    let key = args.at::<Object>(1);
    let slot = args.tagged_index_value_at(2);
    let maybe_vector = args.at::<HeapObject>(3);
    let mut vector = Handle::<FeedbackVector>::new();
    if !IsUndefined_Tagged_HeapObject(maybe_vector.internal_op_deref_const_34859()) {
        vector = internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, FeedbackVector>(
            maybe_vector,
            SourceLocation::CurrentIfDebug(),
        );
    }
    let vector_slot = FeedbackVector::ToSlot(slot as isize);
    rt::local!(ic, KeyedLoadIC);
    KeyedLoadIC::ctor(ic, isolate, vector, vector_slot, feedback_slot_kind::kLoadKeyed);
    let _ic = rt::guard(ic);
    IC::UpdateState(
        ic as *mut IC,
        DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(receiver),
        DirectHandle::<Object>::internal_new_T_674_f08ef(key),
    );
    let mut result = DirectHandle::<Object>::new();
    let isolate_2 = isolate;
    if !KeyedLoadIC::Load(ic, receiver, key).internal_To_T_const_289_0bbc7(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_1a7e3()
}

pub unsafe fn Runtime_StoreIC_Miss(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_StoreIC_Miss(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StoreIC_Miss(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    let slot = args.tagged_index_value_at(1);
    let maybe_vector = args.at::<HeapObject>(2);
    let receiver = args.at::<JSAny>(3);
    let key = args.at::<Name>(4);
    let vector_slot = FeedbackVector::ToSlot(slot as isize);
    // When there is no feedback vector it is OK to use SetNamedStrict as the
    // feedback slot kind because StoreIC::Store deduces strictness from the
    // caller frame rather than the feedback slot kind.
    let mut kind = feedback_slot_kind::kSetNamedStrict;
    let mut vector = Handle::<FeedbackVector>::new();
    if !IsUndefined_Tagged_HeapObject(maybe_vector.internal_op_deref_const_34859()) {
        vector = internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, FeedbackVector>(
            maybe_vector,
            SourceLocation::CurrentIfDebug(),
        );
        kind = FeedbackVector::GetKind(vector.internal_op_arrow_const_e867b().op_arrow(), vector_slot);
    }
    rt::local!(ic, StoreIC);
    StoreIC::ctor(ic, isolate, vector, vector_slot, kind);
    let _ic = rt::guard(ic);
    IC::UpdateState(
        ic as *mut IC,
        DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(receiver),
        DirectHandle::<Object>::internal_new_T_674_84c5b::<Name>(key),
    );
    let mut result = DirectHandle::<Object>::new();
    let isolate_2 = isolate;
    if !StoreIC::Store(ic, receiver, key, value, store_origin::kNamed).internal_To_T_const_289_0bbc7(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_1a7e3()
}

/// Shared between DefineNamedOwn and DefineNamedOwnInLiteral. This
/// is fine, since the IC handlers we create are identical - only when using the
/// handler we check whether we're in the "in literal" case or not.
pub unsafe fn Runtime_DefineNamedOwnIC_Miss(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // Shared between DefineNamedOwn and DefineNamedOwnInLiteral. This
    // is fine, since the IC handlers we create are identical - only when using the
    // handler we check whether we're in the "in literal" case or not.
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_DefineNamedOwnIC_Miss(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DefineNamedOwnIC_Miss(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    let slot = args.tagged_index_value_at(1);
    let maybe_vector = args.at::<HeapObject>(2);
    let receiver = args.at::<JSAny>(3);
    let key = args.at::<Name>(4);
    let vector_slot = FeedbackVector::ToSlot(slot as isize);
    // When there is no feedback vector it is OK to use the DefineNamedOwn
    // feedback kind. There _should_ be a vector, though.
    let mut kind = feedback_slot_kind::kDefineNamedOwn;
    let mut vector = Handle::<FeedbackVector>::new();
    if !IsUndefined_Tagged_HeapObject(maybe_vector.internal_op_deref_const_34859()) {
        vector = internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, FeedbackVector>(
            maybe_vector,
            SourceLocation::CurrentIfDebug(),
        );
        kind = FeedbackVector::GetKind(vector.internal_op_arrow_const_e867b().op_arrow(), vector_slot);
    }
    // TODO(v8:12548): refactor DefineNamedOwnIC as a subclass of StoreIC, which
    // can be called here.
    rt::local!(ic, StoreIC);
    StoreIC::ctor(ic, isolate, vector, vector_slot, kind);
    let _ic = rt::guard(ic);
    IC::UpdateState(
        ic as *mut IC,
        DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(receiver),
        DirectHandle::<Object>::internal_new_T_674_84c5b::<Name>(key),
    );
    let mut result = DirectHandle::<Object>::new();
    let isolate_2 = isolate;
    if !StoreIC::Store(ic, receiver, key, value, store_origin::kNamed).internal_To_T_const_289_0bbc7(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_1a7e3()
}

/// Also usable for both DefineNamedOwn and DefineNamedOwnInLiteral.
pub unsafe fn Runtime_DefineNamedOwnIC_Slow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // Also usable for both DefineNamedOwn and DefineNamedOwnInLiteral.
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_DefineNamedOwnIC_Slow(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DefineNamedOwnIC_Slow(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let value = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    let object = DirectHandle::<JSAny>::internal_new_T_674_f08ef(args.at::<JSAny>(1));
    let key = args.at::<Object>(2);
    // Unlike DefineKeyedOwnIC, DefineNamedOwnIC doesn't handle private
    // fields and is used for defining data properties in object literals
    // and defining named public class fields.
    rt::local!(lookup_key, PropertyKey);
    PropertyKey::internal_ctor_Isolate_ptr_T_171_6ae89::<Object>(lookup_key, isolate, key);
    if JSReceiver::CreateDataProperty(isolate, object, *lookup_key, value, v8_Nothing_135_f3b17())
        .v8_IsEmpty_const_ccf13()
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    value.internal_op_deref_const_1a7e3()
}

pub unsafe fn Runtime_StoreGlobalIC_Miss(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_StoreGlobalIC_Miss(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StoreGlobalIC_Miss(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    let slot = args.tagged_index_value_at(1);
    let vector = args.at::<FeedbackVector>(2);
    let key = args.at::<Name>(3);
    let vector_slot = FeedbackVector::ToSlot(slot as isize);
    let kind = FeedbackVector::GetKind(vector.internal_op_arrow_const_e867b().op_arrow(), vector_slot);
    rt::local!(ic, StoreGlobalIC);
    StoreGlobalIC::ctor(ic, isolate, vector, vector_slot, kind);
    let _ic = rt::guard(ic);
    let global = DirectHandle::<JSGlobalObject>::internal_new_T_674_f08ef(Isolate::global_object(isolate));
    IC::UpdateState(
        ic as *mut IC,
        DirectHandle::<Object>::new_T_669::<JSGlobalObject>(global),
        DirectHandle::<Object>::internal_new_T_674_84c5b::<Name>(key),
    );
    let mut result = DirectHandle::<Object>::new();
    let isolate_2 = isolate;
    if !StoreGlobalIC::Store(ic, key, value).internal_To_T_const_289_0bbc7(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_1a7e3()
}

pub unsafe fn Runtime_StoreGlobalICNoFeedback_Miss(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_StoreGlobalICNoFeedback_Miss(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StoreGlobalICNoFeedback_Miss(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    let key = args.at::<Name>(1);
    // TODO(mythria): Replace StoreGlobalStrict/Sloppy with SetNamedProperty.
    rt::local!(ic, StoreGlobalIC);
    StoreGlobalIC::ctor(
        ic,
        isolate,
        Handle::<FeedbackVector>::new(),
        FeedbackSlot::new(),
        feedback_slot_kind::kStoreGlobalStrict,
    );
    let _ic = rt::guard(ic);
    let mut result = DirectHandle::<Object>::new();
    let isolate_2 = isolate;
    if !StoreGlobalIC::Store(ic, key, value).internal_To_T_const_289_0bbc7(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_1a7e3()
}

/// TODO(mythria): Remove Feedback vector and slot. Since they are not used apart
/// from the DCHECK.
pub unsafe fn Runtime_StoreGlobalIC_Slow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // TODO(mythria): Remove Feedback vector and slot. Since they are not used apart
    // from the DCHECK.
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_StoreGlobalIC_Slow(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StoreGlobalIC_Slow(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    let name = args.at::<String_>(4);
    let global = Isolate::global_object(isolate);
    let native_context =
        DirectHandle::<Context>::internal_new_T_674_84c5b::<NativeContext>(Isolate::native_context(isolate));
    let script_contexts = DirectHandle::<ScriptContextTable>::internal_new_T_Isolate_ptr_439a9(
        Context::script_context_table(native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        isolate,
    );
    let mut lookup_result = rt::room!(VariableLookupResult);
    if ScriptContextTable::Lookup(
        script_contexts.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        DirectHandle::<String_>::internal_new_T_674_f08ef(name),
        &raw mut lookup_result,
    ) {
        let script_context = DirectHandle::<Context>::internal_new_T_Isolate_ptr_439a9(
            ScriptContextTable::get(
                script_contexts.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                lookup_result.context_index,
            ),
            isolate,
        );
        if IsImmutableLexicalVariableMode(lookup_result.mode) {
            let isolate_2 = isolate;
            return Isolate::Throw(
                isolate_2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError(Isolate::factory(isolate_2), message_template::kConstAssign)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        if Context::IsElementTdzHole(
            script_context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            lookup_result.slot_index,
        ) {
            let isolate_3 = isolate;
            return Isolate::Throw(
                isolate_3,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewReferenceError_MessageTemplate_T_1091_dac85::<String_>(
                        Isolate::factory(isolate_3),
                        message_template::kAccessedUninitializedVariable,
                        name,
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        Context::Set(script_context, lookup_result.slot_index, value, isolate);
        return value.internal_op_deref_const_1a7e3();
    }
    let mut result = DirectHandle::<Object>::new();
    let isolate_4 = isolate;
    if !Runtime::SetObjectProperty(
        isolate,
        DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSGlobalObject>(global),
        DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(name),
        value,
        store_origin::kMaybeKeyed,
        v8_Nothing_135_f3b17(),
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_1a7e3()
}

pub unsafe fn Runtime_KeyedStoreIC_Miss(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_KeyedStoreIC_Miss(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_KeyedStoreIC_Miss(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    let maybe_vector = args.at::<HeapObject>(2);
    let receiver = args.at::<JSAny>(3);
    let key = args.at::<Object>(4);
    let mut vector_slot = FeedbackSlot::new();
    // When the feedback vector is not valid the slot can only be of type
    // StoreKeyed. Storing in array literals falls back to
    // StoreInArrayLiterIC_Miss. This function is also used from store handlers
    // installed in feedback vectors. In such cases, we need to get the kind from
    // feedback vector slot since the handlers are used for both for StoreKeyed
    // and StoreInArrayLiteral kinds.
    let mut kind = feedback_slot_kind::kSetKeyedStrict;
    let mut vector = Handle::<FeedbackVector>::new();
    if !IsUndefined_Tagged_HeapObject(maybe_vector.internal_op_deref_const_34859()) {
        vector = internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, FeedbackVector>(
            maybe_vector,
            SourceLocation::CurrentIfDebug(),
        );
        let slot = args.tagged_index_value_at(1);
        vector_slot = FeedbackVector::ToSlot(slot as isize);
        kind = FeedbackVector::GetKind(vector.internal_op_arrow_const_e867b().op_arrow(), vector_slot);
    }
    // The elements store stubs miss into this function, but they are shared by
    // different ICs.
    // TODO(v8:12548): refactor DefineKeyedOwnIC as a subclass of KeyedStoreIC,
    // which can be called here.
    if IsKeyedStoreICKind(kind) || IsDefineKeyedOwnICKind(kind) {
        rt::local!(ic, KeyedStoreIC);
        KeyedStoreIC::ctor(ic, isolate, vector, vector_slot, kind);
        let _ic = rt::guard(ic);
        IC::UpdateState(
            ic as *mut IC,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(receiver),
            DirectHandle::<Object>::internal_new_T_674_f08ef(key),
        );
        let mut result = DirectHandle::<Object>::new();
        let isolate_2 = isolate;
        if !KeyedStoreIC::Store(ic, receiver, key, value).internal_To_T_const_289_0bbc7(&raw mut result) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
            );
        }
        result.internal_op_deref_const_1a7e3()
    } else {
        rt::local!(ic, StoreInArrayLiteralIC);
        StoreInArrayLiteralIC::ctor(ic, isolate, vector, vector_slot);
        let _ic_2 = rt::guard(ic);
        IC::UpdateState(
            ic as *mut IC,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(receiver),
            DirectHandle::<Object>::internal_new_T_674_f08ef(key),
        );
        let mut result_2 = DirectHandle::<Object>::new();
        let isolate_3 = isolate;
        if !StoreInArrayLiteralIC::Store(
            ic,
            DirectHandle::<JSArray>::internal_new_T_674_f08ef(
                internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSArray>(receiver, SourceLocation::CurrentIfDebug()),
            ),
            key,
            value,
        )
        .internal_To_T_const_289_0bbc7(&raw mut result_2)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
            );
        }
        result_2.internal_op_deref_const_1a7e3()
    }
}

pub unsafe fn Runtime_DefineKeyedOwnIC_Miss(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_DefineKeyedOwnIC_Miss(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DefineKeyedOwnIC_Miss(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    let slot = args.tagged_index_value_at(1);
    let maybe_vector = args.at::<HeapObject>(2);
    let receiver = args.at::<JSAny>(3);
    let key = args.at::<Object>(4);
    let vector_slot = FeedbackVector::ToSlot(slot as isize);
    let mut kind = feedback_slot_kind::kDefineKeyedOwn;
    let mut vector = Handle::<FeedbackVector>::new();
    if !IsUndefined_Tagged_HeapObject(maybe_vector.internal_op_deref_const_34859()) {
        vector = internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, FeedbackVector>(
            maybe_vector,
            SourceLocation::CurrentIfDebug(),
        );
        kind = FeedbackVector::GetKind(vector.internal_op_arrow_const_e867b().op_arrow(), vector_slot);
    }
    // TODO(v8:12548): refactor DefineKeyedOwnIC as a subclass of KeyedStoreIC,
    // which can be called here.
    rt::local!(ic, KeyedStoreIC);
    KeyedStoreIC::ctor(ic, isolate, vector, vector_slot, kind);
    let _ic = rt::guard(ic);
    IC::UpdateState(
        ic as *mut IC,
        DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(receiver),
        DirectHandle::<Object>::internal_new_T_674_f08ef(key),
    );
    let mut result = DirectHandle::<Object>::new();
    let isolate_2 = isolate;
    if !KeyedStoreIC::Store(ic, receiver, key, value).internal_To_T_const_289_0bbc7(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_1a7e3()
}

pub unsafe fn Runtime_StoreInArrayLiteralIC_Miss(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_StoreInArrayLiteralIC_Miss(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StoreInArrayLiteralIC_Miss(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    let slot = args.tagged_index_value_at(1);
    let maybe_vector = args.at::<HeapObject>(2);
    let receiver = DirectHandle::<JSAny>::internal_new_T_674_f08ef(args.at::<JSAny>(3));
    let key = args.at::<Object>(4);
    let mut vector = Handle::<FeedbackVector>::new();
    if !IsUndefined_Tagged_HeapObject(maybe_vector.internal_op_deref_const_34859()) {
        vector = internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, FeedbackVector>(
            maybe_vector,
            SourceLocation::CurrentIfDebug(),
        );
    }
    let vector_slot = FeedbackVector::ToSlot(slot as isize);
    rt::local!(ic, StoreInArrayLiteralIC);
    StoreInArrayLiteralIC::ctor(ic, isolate, vector, vector_slot);
    let _ic = rt::guard(ic);
    let mut result = DirectHandle::<Object>::new();
    let isolate_2 = isolate;
    if !StoreInArrayLiteralIC::Store(
        ic,
        internal_Cast_T_SourceLocation_520_cef79::<JSAny, JSArray>(receiver, SourceLocation::CurrentIfDebug()),
        key,
        value,
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_1a7e3()
}

pub unsafe fn Runtime_KeyedStoreIC_Slow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_KeyedStoreIC_Slow(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_KeyedStoreIC_Slow(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    let object = DirectHandle::<JSAny>::internal_new_T_674_f08ef(args.at::<JSAny>(1));
    let key = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(2));
    let mut result = DirectHandle::<Object>::new();
    let isolate_2 = isolate;
    if !Runtime::SetObjectProperty(isolate, object, key, value, store_origin::kMaybeKeyed, v8_Nothing_135_f3b17())
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_1a7e3()
}

pub unsafe fn Runtime_DefineKeyedOwnIC_Slow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_DefineKeyedOwnIC_Slow(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DefineKeyedOwnIC_Slow(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    let object = DirectHandle::<JSAny>::internal_new_T_674_f08ef(args.at::<JSAny>(1));
    let key = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(2));
    let mut result = DirectHandle::<Object>::new();
    let isolate_2 = isolate;
    if !Runtime::DefineObjectOwnProperty(isolate, object, key, value, store_origin::kNamed)
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_1a7e3()
}

pub unsafe fn Runtime_StoreInArrayLiteralIC_Slow(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_StoreInArrayLiteralIC_Slow(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StoreInArrayLiteralIC_Slow(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    let array = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    let index = args.at::<Object>(2);
    let mut result = DirectHandle::<Object>::new();
    let isolate_2 = isolate;
    if !StoreOwnElement(
        isolate,
        internal_Cast_T_SourceLocation_520_cef79::<Object, JSArray>(array, SourceLocation::CurrentIfDebug()),
        index,
        value,
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_1a7e3()
}

pub unsafe fn Runtime_ElementsTransitionAndStoreIC_Miss(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ElementsTransitionAndStoreIC_Miss(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ElementsTransitionAndStoreIC_Miss(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let object = DirectHandle::<JSAny>::internal_new_T_674_f08ef(args.at::<JSAny>(0));
    let key = args.at::<Object>(1);
    let value = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(2));
    let map = DirectHandle::<Map>::internal_new_T_674_f08ef(args.at::<Map>(3));
    let slot = args.tagged_index_value_at(4);
    let vector = DirectHandle::<FeedbackVector>::internal_new_T_674_f08ef(args.at::<FeedbackVector>(5));
    let vector_slot = FeedbackVector::ToSlot(slot as isize);
    let kind = FeedbackVector::GetKind(vector.op_arrow().internal_op_arrow_const_e867b().op_arrow(), vector_slot);
    if IsJSObject(object.internal_op_deref_const_8c205().base) {
        JSObject::TransitionElementsKind(
            isolate,
            internal_Cast_T_SourceLocation_520_cef79::<JSAny, JSObject>(object, SourceLocation::CurrentIfDebug()),
            Map::elements_kind(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
    }
    if IsStoreInArrayLiteralICKind(kind) {
        let mut result = DirectHandle::<Object>::new();
        let isolate_2 = isolate;
        if !StoreOwnElement(
            isolate,
            internal_Cast_T_SourceLocation_520_cef79::<JSAny, JSArray>(object, SourceLocation::CurrentIfDebug()),
            key,
            value,
        )
        .internal_To_T_const_289_0bbc7(&raw mut result)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
            );
        }
        result.internal_op_deref_const_1a7e3()
    } else {
        let mut result_2 = DirectHandle::<Object>::new();
        let isolate_3 = isolate;
        if !(if IsDefineKeyedOwnICKind(kind) {
            Runtime::DefineObjectOwnProperty(
                isolate,
                object,
                DirectHandle::<Object>::internal_new_T_674_f08ef(key),
                value,
                store_origin::kNamed,
            )
        } else {
            Runtime::SetObjectProperty(
                isolate,
                object,
                DirectHandle::<Object>::internal_new_T_674_f08ef(key),
                value,
                store_origin::kMaybeKeyed,
                v8_Nothing_135_f3b17(),
            )
        })
        .internal_To_T_const_289_0bbc7(&raw mut result_2)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
            );
        }
        result_2.internal_op_deref_const_1a7e3()
    }
}

pub type FastCloneObjectMode = i32;
pub mod fast_clone_object_mode {
    /// The clone has the same map as the input.
    pub const kIdenticalMap: i32 = 0;
    /// The clone is the empty object literal.
    pub const kEmptyObject: i32 = 1;
    /// The clone has an empty object literal map.
    pub const kDifferentMap: i32 = 2;
    /// The source map is to complicated to handle.
    pub const kNotSupported: i32 = 3;
    /// Returned by PreCheck
    pub const kMaybeSupported: i32 = 4;
}

pub unsafe fn GetCloneModeForMapPreCheck(
    map: DirectHandle<Map>,
    null_proto_literal: bool,
    isolate: *mut Isolate,
) -> FastCloneObjectMode {
    if !IsJSObjectMap(map.internal_op_deref_const_6bcd5()) {
        // Everything that produces the empty object literal can be supported since
        // we have a special case for that.
        if null_proto_literal {
            return fast_clone_object_mode::kNotSupported;
        }
        return if IsNullOrUndefinedMap(map.internal_op_deref_const_6bcd5())
            || IsBooleanMap(map.internal_op_deref_const_6bcd5())
            || IsHeapNumberMap(map.internal_op_deref_const_6bcd5())
        {
            fast_clone_object_mode::kEmptyObject
        } else {
            fast_clone_object_mode::kNotSupported
        };
    }
    let elements_kind = Map::elements_kind(map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    if !IsSmiOrObjectElementsKind(elements_kind) && !IsAnyNonextensibleElementsKind(elements_kind) {
        return fast_clone_object_mode::kNotSupported;
    }
    if !Map::OnlyHasSimpleProperties(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
        return fast_clone_object_mode::kNotSupported;
    }
    // TODO(olivf): Think about cases where cross-context copies are safe.
    if !Map::BelongsToSameNativeContextAs(
        map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        Isolate::context(isolate),
    ) {
        return fast_clone_object_mode::kNotSupported;
    }
    fast_clone_object_mode::kMaybeSupported
}

pub unsafe fn GetCloneModeForMap(
    map: DirectHandle<Map>,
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
    let mut mode: FastCloneObjectMode = if Map::instance_type(map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        == instance_types::JS_OBJECT_TYPE
        && !IsAnyNonextensibleElementsKind(Map::elements_kind(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ))
        && Map::GetConstructor(map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            .base
            .op_eq::<1>(Isolate::object_function(isolate).internal_op_deref_const_a21ff().base.base)
        && Map::prototype(map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            .base
            .base
            .op_eq::<1>(Isolate::object_function_prototype(isolate).internal_op_deref_const_a21ff().base.base)
        && !Map::is_prototype_map(map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
    {
        fast_clone_object_mode::kIdenticalMap
    } else {
        fast_clone_object_mode::kDifferentMap
    };
    if null_proto_literal
        || IsNull_Tagged_HeapObject(Map::prototype(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base)
    {
        mode = fast_clone_object_mode::kDifferentMap;
    }
    let descriptors = Map::instance_descriptors(map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let mut range_1 = Map::IterateOwnDescriptors(map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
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
    source_map: DirectHandle<Map>,
    mut target_map: __Cr_optional_15d95<DirectHandle<Map>>,
    null_proto_literal: bool,
    isolate: *mut Isolate,
) -> bool {
    if !(*v8_flags.p()).clone_object_sidestep_transitions.to_bool() || null_proto_literal {
        return false;
    }
    // As of now any R/O source object should end up in the kEmptyObject case, but
    // there is not really a way of ensuring it. Thus, we also check it below.
    // This is a performance dcheck. If it fails, the clone IC does not handle a
    // case it probably could.
    // TODO(olivf): Either remove that dcheck or move it to GetCloneModeForMap.
    if HeapLayout::InReadOnlySpace(source_map.internal_op_deref_const_6bcd5().base)
        || Map::is_deprecated(source_map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        || Map::is_prototype_map(source_map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
    {
        return false;
    }
    if !target_map.__Cr_to_bool_const_b2e93() {
        return true;
    }
    rt::check!(
        !HeapLayout::InReadOnlySpace(
            (*__Cr_optional_15d95::<DirectHandle<Map>>::__Cr_op_deref_67575(&raw mut target_map))
                .internal_op_deref_const_6bcd5()
                .base
        ),
        V8_Fatal,
        c"!HeapLayout::InReadOnlySpace(**target_map)"
    );
    !Map::is_deprecated(
        (*__Cr_optional_15d95::<DirectHandle<Map>>::__Cr_op_deref_67575(&raw mut target_map))
            .op_arrow()
            .internal_op_arrow_const_e867b()
            .op_arrow(),
    )
}

/// Check if an object with `source_map` can be cloned by `FastCloneJSObject`
/// when the result shall have `target_map`. Optionally `override_map` is the map
/// of an already existing object that will be written into. If no `override_map`
/// is given, we assume that a fresh target object can be allocated with
/// already the correct `target_map`.
pub unsafe fn CanFastCloneObjectToObjectLiteral(
    source_map: DirectHandle<Map>,
    target_map: DirectHandle<Map>,
    override_map: DirectHandle<Map>,
    null_proto_literal: bool,
    isolate: *mut Isolate,
) -> bool {
    // Ensure source and target have identical binary representation of properties
    // and elements as the IC relies on copying the raw bytes. This also excludes
    // cases with non-enumerable properties or accessors on the source object.
    if Map::instance_type(source_map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        != instance_types::JS_OBJECT_TYPE
        || Map::instance_type(target_map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            != instance_types::JS_OBJECT_TYPE
        || !Map::OnlyHasSimpleProperties(target_map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        || !Map::has_fast_elements(target_map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
    {
        return false;
    }
    if !override_map.is_null() {
        // No cross-context object reuse.
        if HeapObject::map(target_map.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).base.base.op_ne::<1>(HeapObject::map(override_map.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).base.base) {
            return false;
        }
        // In case we want to clone into an existing target object, we must ensure
        // that this existing object has a compatible size. In particular we cannot
        // shrink or grow the already given object. We also exclude a different
        // start offset, since this doesn't allow us to change the object in-place
        // in a GC safe way.
        if Map::instance_size(override_map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            != Map::instance_size(target_map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            || Map::GetInObjectPropertiesStartInWords(
                override_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ) != Map::GetInObjectPropertiesStartInWords(
                target_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            )
        {
            return false;
        }
    }
    // There are no transitions between prototype maps.
    if Map::is_prototype_map(source_map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        || Map::is_prototype_map(target_map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
    {
        return false;
    }
    // Exclude edge-cases like not copying a __proto__ property.
    if Map::NumberOfOwnDescriptors(source_map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        != Map::NumberOfOwnDescriptors(target_map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
    {
        return false;
    }
    // Check that the source inobject properties fit into the target.
    let source_used_inobj_properties = Map::GetInObjectProperties(
        source_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
    )
    .wrapping_sub(Map::UnusedInObjectProperties(source_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()));
    let target_used_inobj_properties = Map::GetInObjectProperties(
        target_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
    )
    .wrapping_sub(Map::UnusedInObjectProperties(target_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()));
    if source_used_inobj_properties != target_used_inobj_properties {
        return false;
    }
    // The properties backing store must be of the same size as the clone ic again
    // blindly copies it.
    if Map::HasOutOfObjectProperties(source_map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        != Map::HasOutOfObjectProperties(target_map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        || (Map::HasOutOfObjectProperties(target_map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            && Map::UnusedPropertyFields(source_map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                != Map::UnusedPropertyFields(target_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()))
    {
        return false;
    }
    let descriptors = Map::instance_descriptors(source_map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let target_descriptors =
        Map::instance_descriptors(target_map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let mut range_1 = Map::IterateOwnDescriptors(target_map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
    let end_1 = InternalIndex_Range::end(&raw mut range_1);
    while begin_1.op_ne(end_1) {
        let i = InternalIndex::op_deref(&raw mut begin_1);
        if DescriptorArray::GetKey(descriptors.op_arrow(), i)
            .base
            .base
            .op_ne::<1>(DescriptorArray::GetKey(target_descriptors.op_arrow(), i).base.base)
        {
            return false;
        }
        let details = DescriptorArray::GetDetails(descriptors.op_arrow(), i);
        let target_details = DescriptorArray::GetDetails(target_descriptors.op_arrow(), i);
        let type_ = DescriptorArray::GetFieldType(descriptors.op_arrow(), i);
        let target_type = DescriptorArray::GetFieldType(target_descriptors.op_arrow(), i);
        // This DCHECK rests on the fact that we only clear field types when there
        // are no instances of the host map left. Thus, to enter the clone IC at
        // least one object of the source map needs to be created, which in turn
        // will re-initialize the source maps field type. This is guaranteed to also
        // update the target map through the sidestep transition, unless the target
        // map is deprecated.
        // Field updates don't generalize across prototype transitions, because the
        // transitions happen on root maps (i.e., before any field is added). In
        // other words we cannot rely on changes in the source map propagating to
        // the target map when there is a SetPrototype involved.
        let prototype_transition_is_shortcutted =
            Map::prototype(source_map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                .base
                .base
                .op_ne::<1>(Map::prototype(target_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base.base);
        if !prototype_transition_is_shortcutted
            && CanCacheCloneTargetMapTransition(
                source_map,
                __Cr_optional_15d95::<DirectHandle<Map>>::__Cr_new_T_389_124fd(target_map),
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
    source: DirectHandle<Object>,
    flags: i32,
) -> MaybeDirectHandle<JSObject> {
    let new_object: DirectHandle<JSObject> = if (flags & ObjectLiteral::kHasNullPrototype as i32) != 0 {
        DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObjectWithNullProto(Isolate::factory(isolate)))
    } else if IsJSObject(source.internal_op_deref_const_1a7e3())
        && Map::OnlyHasSimpleProperties(
            HeapObject::map(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSObject>(
                    source.internal_op_deref_const_1a7e3(),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow() as *const HeapObject,
            )
            .op_arrow(),
        )
    {
        let source_map = HeapObject::map(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSObject>(
                source.internal_op_deref_const_1a7e3(),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow() as *const HeapObject,
        );
        // TODO(olivf, chrome:1204540) It might be interesting to pick a map with
        // more properties, depending how many properties are added by the
        // surrounding literal.
        let properties = Map::GetInObjectProperties(source_map.op_arrow())
            .wrapping_sub(Map::UnusedInObjectProperties(source_map.op_arrow()));
        let map = DirectHandle::<Map>::internal_new_T_674_f08ef(Factory::ObjectLiteralMapFromCache(
            Isolate::factory(isolate),
            DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context(isolate)),
            properties,
        ));
        DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewFastOrSlowJSObjectFromMap(
            Isolate::factory(isolate),
            map,
        ))
    } else {
        let constructor = DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
            Context::object_function(
                Isolate::native_context(isolate).internal_op_arrow_const_e867b().op_arrow() as *const Context
            ),
            isolate,
        );
        DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            Isolate::factory(isolate),
            constructor,
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ))
    };
    if IsNullOrUndefined(source.internal_op_deref_const_1a7e3()) {
        return MaybeDirectHandle::<JSObject>::new_T_259::<JSObject>(new_object);
    }
    if JSReceiver::SetOrCopyDataProperties(
        isolate,
        DirectHandle::<JSReceiver>::new_T_669::<JSObject>(new_object),
        source,
        kPropertyAdditionOrder,
        base_Vector_02473::<DirectHandle<Object>>::new(),
        false,
    )
    .v8_IsEmpty_const_ccf13()
    {
        return MaybeDirectHandle::<JSObject>::new();
    }
    MaybeDirectHandle::<JSObject>::new_T_259::<JSObject>(new_object)
}

pub unsafe fn Runtime_CloneObjectIC_Slow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_CloneObjectIC_Slow(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_CloneObjectIC_Slow(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let source = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    let flags = args.smi_value_at(1);
    let mut result = DirectHandle::<JSObject>::new();
    let isolate_2 = isolate;
    if !CloneObjectSlowPath(isolate, source, flags).internal_To_T_const_289_0bbc7(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

pub unsafe fn GetCloneTargetMap_0(
    isolate: *mut Isolate,
    source_map: DirectHandle<Map>,
    override_map: DirectHandle<Map>,
) -> Tagged_Object {
    if !(*v8_flags.p()).clone_object_sidestep_transitions.to_bool() {
        return Tagged_Object::new_TaggedImpl_1_usize(SideStepTransition::Empty.base);
    }
    // Ensure we can follow the sidestep transition NativeContext-wise.
    if !Map::BelongsToSameNativeContextAs(
        source_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        Isolate::context(isolate),
    ) {
        return Tagged_Object::new_TaggedImpl_1_usize(SideStepTransition::Empty.base);
    }
    let mut result = Tagged_Object::new_TaggedImpl_1_usize(SideStepTransition::Empty.base);
    let mut transitions = TransitionsAccessor::new(isolate, source_map.internal_op_deref_const_6bcd5(), false);
    if TransitionsAccessor::HasSideStepTransitions(&raw mut transitions) {
        result = TransitionsAccessor::GetSideStepTransition(&raw mut transitions, 0);
        if result.base.IsHeapObject::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>() {
            // Exclude deprecated maps.
            let map = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Map>(
                result.base.GetHeapObject::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>(),
                SourceLocation::CurrentIfDebug(),
            );
            let is_valid = !Map::is_deprecated(map.op_arrow());
            // In the case of object assign we need to check the prototype validity
            // cell on the override map. If the override map changed we cannot assume
            // that it is correct to set all properties without any getter/setter in
            // the prototype chain interfering.
            if is_valid {
                if result.base.IsHeapObject::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>() {
                    let _cmp = base_CmpEQImpl_T_T_424_a50cb(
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
    source_map: DirectHandle<Map>,
    override_map: DirectHandle<Map>,
) -> Tagged_Object {
    if !(*v8_flags.p()).clone_object_sidestep_transitions.to_bool() {
        return Tagged_Object::new_TaggedImpl_1_usize(SideStepTransition::Empty.base);
    }
    // Ensure we can follow the sidestep transition NativeContext-wise.
    if !Map::BelongsToSameNativeContextAs(
        source_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        Isolate::context(isolate),
    ) {
        return Tagged_Object::new_TaggedImpl_1_usize(SideStepTransition::Empty.base);
    }
    let mut result = Tagged_Object::new_TaggedImpl_1_usize(SideStepTransition::Empty.base);
    let mut transitions = TransitionsAccessor::new(isolate, source_map.internal_op_deref_const_6bcd5(), false);
    if TransitionsAccessor::HasSideStepTransitions(&raw mut transitions) {
        result = TransitionsAccessor::GetSideStepTransition(&raw mut transitions, 1);
        if result.base.IsHeapObject::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>() {
            // Exclude deprecated maps.
            let map = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Map>(
                result.base.GetHeapObject::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>(),
                SourceLocation::CurrentIfDebug(),
            );
            let mut is_valid = !Map::is_deprecated(map.op_arrow());
            // In the case of object assign we need to check the prototype validity
            // cell on the override map. If the override map changed we cannot assume
            // that it is correct to set all properties without any getter/setter in
            // the prototype chain interfering.
            if is_valid {
                let validity_cell = TransitionsAccessor::GetSideStepTransition(
                    &raw mut transitions,
                    side_step_transition_kind::kObjectAssignValidityCell,
                );
                is_valid = validity_cell.base.IsHeapObject::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>()
                    && Cell::maybe_value(
                        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Cell>(
                            validity_cell,
                            SourceLocation::CurrentIfDebug(),
                        )
                        .op_arrow(),
                    )
                    .base
                    .op_ne::<0>(Map::kPrototypeChainInvalid.base);
            }
            if is_valid {
                if result.base.IsHeapObject::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>() {
                    let _cmp = base_CmpEQImpl_T_T_424_a50cb(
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
    source_map: DirectHandle<Map>,
    new_target_map: DirectHandle<Map>,
    override_map: DirectHandle<Map>,
) {
    if !(*v8_flags.p()).clone_object_sidestep_transitions.to_bool() {
        return;
    }
    // Adding this transition also ensures that when the source map field
    // generalizes, we also generalize the target map.
    TransitionsAccessor::EnsureHasSideStepTransitions(isolate, source_map);
    let mut transitions = TransitionsAccessor::new(isolate, source_map.internal_op_deref_const_6bcd5(), false);
    TransitionsAccessor::SetSideStepTransition(
        &raw mut transitions,
        0,
        Tagged_Object::new_TaggedImpl_1_usize(new_target_map.internal_op_deref_const_6bcd5().base.base),
    );
}

pub unsafe fn SetCloneTargetMap_1(
    isolate: *mut Isolate,
    source_map: DirectHandle<Map>,
    new_target_map: DirectHandle<Map>,
    override_map: DirectHandle<Map>,
) {
    if !(*v8_flags.p()).clone_object_sidestep_transitions.to_bool() {
        return;
    }
    // Adding this transition also ensures that when the source map field
    // generalizes, we also generalize the target map.
    // Since we only clone into empty object literals we only need one validity
    // cell on that prototype chain.
    let validity_cell = DirectHandle::<Cell>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
        internal_Union_e13b5<Smi, Cell>,
        Cell,
    >(
        Map::GetOrCreatePrototypeChainValidityCell(
            override_map,
            isolate,
            std::ptr::null_mut::<DirectHandle<PrototypeInfo>>(),
        ),
        SourceLocation::CurrentIfDebug(),
    ));
    TransitionsAccessor::EnsureHasSideStepTransitions(isolate, source_map);
    let mut transitions = TransitionsAccessor::new(isolate, source_map.internal_op_deref_const_6bcd5(), false);
    TransitionsAccessor::SetSideStepTransition(
        &raw mut transitions,
        1,
        Tagged_Object::new_TaggedImpl_1_usize(new_target_map.internal_op_deref_const_6bcd5().base.base),
    );
    TransitionsAccessor::SetSideStepTransition(
        &raw mut transitions,
        side_step_transition_kind::kObjectAssignValidityCell,
        Tagged_Object::new_TaggedImpl_1_usize(validity_cell.internal_op_deref_const_6bcd5().base.base),
    );
}

pub unsafe fn SetCloneTargetMapUnsupported<const KIND: u32>(
    isolate: *mut Isolate,
    source_map: DirectHandle<Map>,
    override_map: DirectHandle<Map>,
) {
    if !(*v8_flags.p()).clone_object_sidestep_transitions.to_bool() {
        return;
    }
    // Adding this transition also ensures that when the source map field
    // generalizes, we also generalize the target map.
    TransitionsAccessor::EnsureHasSideStepTransitions(isolate, source_map);
    TransitionsAccessor::SetSideStepTransition(
        &mut TransitionsAccessor::new(isolate, source_map.internal_op_deref_const_6bcd5(), false),
        KIND,
        Tagged_Object::new_TaggedImpl_1_usize(SideStepTransition::Unreachable.base),
    );
}

pub unsafe fn Runtime_CloneObjectIC_Miss(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_CloneObjectIC_Miss(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_CloneObjectIC_Miss(args: Arguments<0>, mut isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let source = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    let flags = args.smi_value_at(1);
    if !MigrateDeprecated(isolate, source) {
        let maybe_vector = args.at::<HeapObject>(3);
        let mut nexus = __Cr_optional_695cf::<FeedbackNexus, __optional_move_base_FeedbackNexus_1>::__Cr_new_9b70d();
        if IsFeedbackVector_Tagged_HeapObject(maybe_vector.internal_op_deref_const_34859()) {
            let index = args.tagged_index_value_at(2);
            let mut slot = FeedbackVector::ToSlot(index as isize);
            __Cr_optional_695cf::<FeedbackNexus, __optional_move_base_FeedbackNexus_1>::emplace_Isolate_ptr_ref_a989(
                &raw mut nexus,
                &raw mut isolate,
                &mut internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, FeedbackVector>(
                    maybe_vector,
                    SourceLocation::CurrentIfDebug(),
                ),
                &raw mut slot,
            );
        }
        if !IsSmi_Tagged_Object(source.internal_op_deref_const_1a7e3())
            && (!__Cr_optional_695cf::<FeedbackNexus, __optional_move_base_FeedbackNexus_1>::__Cr_to_bool_const_47481(
                &raw const nexus,
            ) || !FeedbackNexus::IsMegamorphic(__Cr_optional_695cf::<
                FeedbackNexus,
                __optional_move_base_FeedbackNexus_1,
            >::__Cr_op_arrow_a72c8(&raw mut nexus)))
        {
            let mut null_proto_literal = (flags & ObjectLiteral::kHasNullPrototype as i32) != 0;
            let mut source_map = Handle::<Map>::internal_new_T_Isolate_ptr_8d6f3(
                HeapObject::map(
                    internal_Cast_T_SourceLocation_520_cef79::<Object, HeapObject>(
                        source,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow()
                    .internal_op_arrow_const_3ce6b()
                    .op_arrow(),
                ),
                isolate,
            );
            // In case we are still slack tracking let's defer a decision. The fast
            // case does not support it.
            if !Map::IsInobjectSlackTrackingInProgress(source_map.internal_op_arrow_const_e867b().op_arrow()) {
                let mut UpdateNexus = __RT_impl_Runtime_CloneObjectIC_Miss_Lambda_4318 {
                    nexus: &raw mut nexus,
                    source_map: &raw mut source_map,
                };
                let mut unsupported = false;
                if !null_proto_literal {
                    let maybe_target = GetCloneTargetMap_0(
                        isolate,
                        DirectHandle::<Map>::internal_new_T_674_f08ef(source_map),
                        DirectHandle::<Map>::new(),
                    );
                    if maybe_target.base.op_eq::<1>(SideStepTransition::Unreachable.base) {
                        unsupported = true;
                    } else if maybe_target.base.op_ne::<1>(SideStepTransition::Empty.base) {
                        let target = internal_handle_T_Isolate_ptr_72_3c72b::<Map>(
                            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Map>(
                                maybe_target
                                    .base
                                    .GetHeapObject::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>(),
                                SourceLocation::CurrentIfDebug(),
                            ),
                            isolate,
                        );
                        __RT_impl_Runtime_CloneObjectIC_Miss_Lambda_4318::call(
                            &raw const UpdateNexus,
                            Handle::<Object>::new_T_172::<Map>(target),
                        );
                        return Tagged_Object::new_TaggedImpl_1_usize(target.internal_op_deref_const_a21ff().base.base);
                    }
                }
                let clone_mode: FastCloneObjectMode = if unsupported {
                    fast_clone_object_mode::kNotSupported
                } else {
                    GetCloneModeForMap(
                        DirectHandle::<Map>::internal_new_T_674_f08ef(source_map),
                        null_proto_literal,
                        isolate,
                    )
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
                        return Tagged_Object::new_TaggedImpl_1_usize(
                            source_map.internal_op_deref_const_a21ff().base.base,
                        );
                    }
                    fast_clone_object_mode::kEmptyObject => {
                        __RT_impl_Runtime_CloneObjectIC_Miss_Lambda_4318::call(
                            &raw const UpdateNexus,
                            Handle::<Object>::new_T_172::<Smi>(handle_Smi(Smi::zero(), isolate)),
                        );
                        let mut result = DirectHandle::<JSObject>::new();
                        let isolate_2 = isolate;
                        if !CloneObjectSlowPath(isolate, source, flags).internal_To_T_const_289_0bbc7(&raw mut result) {
                            return Tagged_Object::new_TaggedImpl_1_usize(
                                ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
                            );
                        }
                        return Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base);
                    }
                    fast_clone_object_mode::kDifferentMap => {
                        let mut res = DirectHandle::<Object>::new();
                        let isolate_3 = isolate;
                        if !CloneObjectSlowPath(isolate, source, flags)
                            .internal_To_T_const_289_76f8d::<Object>(&raw mut res)
                        {
                            return Tagged_Object::new_TaggedImpl_1_usize(
                                ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
                            );
                        }
                        let result_map = Handle::<Map>::internal_new_T_Isolate_ptr_8d6f3(
                            HeapObject::map(
                                internal_Cast_T_SourceLocation_520_cef79::<Object, HeapObject>(
                                    res,
                                    SourceLocation::CurrentIfDebug(),
                                )
                                .op_arrow()
                                .internal_op_arrow_const_3ce6b()
                                .op_arrow(),
                            ),
                            isolate,
                        );
                        if Map::IsInobjectSlackTrackingInProgress(result_map.internal_op_arrow_const_e867b().op_arrow())
                        {
                            return res.internal_op_deref_const_1a7e3();
                        }
                        if CanFastCloneObjectToObjectLiteral(
                            DirectHandle::<Map>::internal_new_T_674_f08ef(source_map),
                            DirectHandle::<Map>::internal_new_T_674_f08ef(result_map),
                            DirectHandle::<Map>::new(),
                            null_proto_literal,
                            isolate,
                        ) {
                            __RT_impl_Runtime_CloneObjectIC_Miss_Lambda_4343::call(&raw const UpdateState, result_map);
                        } else {
                            if CanCacheCloneTargetMapTransition(
                                DirectHandle::<Map>::internal_new_T_674_f08ef(source_map),
                                __Cr_optional_15d95::<DirectHandle<Map>>::__Cr_new_0c043(),
                                null_proto_literal,
                                isolate,
                            ) {
                                SetCloneTargetMapUnsupported::<0>(
                                    isolate,
                                    DirectHandle::<Map>::internal_new_T_674_f08ef(source_map),
                                    DirectHandle::<Map>::new(),
                                );
                            }
                            if __Cr_optional_695cf::<FeedbackNexus, __optional_move_base_FeedbackNexus_1>::__Cr_to_bool_const_47481(&raw const nexus) {
                                FeedbackNexus::ConfigureMegamorphic(__Cr_optional_695cf::<FeedbackNexus, __optional_move_base_FeedbackNexus_1>::__Cr_op_arrow_a72c8(&raw mut nexus));
                            }
                        }
                        return res.internal_op_deref_const_1a7e3();
                    }
                    fast_clone_object_mode::kNotSupported => {}
                    fast_clone_object_mode::kMaybeSupported => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    _ => {}
                }
                if __Cr_optional_695cf::<FeedbackNexus, __optional_move_base_FeedbackNexus_1>::__Cr_to_bool_const_47481(
                    &raw const nexus,
                ) {
                    FeedbackNexus::ConfigureMegamorphic(__Cr_optional_695cf::<
                        FeedbackNexus,
                        __optional_move_base_FeedbackNexus_1,
                    >::__Cr_op_arrow_a72c8(&raw mut nexus));
                }
            }
        }
    }
    let mut result_2 = DirectHandle::<JSObject>::new();
    let isolate_4 = isolate;
    if !CloneObjectSlowPath(isolate, source, flags).internal_To_T_const_289_0bbc7(&raw mut result_2) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result_2.internal_op_deref_const_6bcd5().base.base)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __RT_impl_Runtime_CloneObjectIC_Miss_Lambda_4318 {
    pub nexus: *mut __Cr_optional_695cf<FeedbackNexus, __optional_move_base_FeedbackNexus_1>,
    pub source_map: *mut Handle<Map>,
}

impl __RT_impl_Runtime_CloneObjectIC_Miss_Lambda_4318 {
    #[inline]
    pub unsafe fn call(this: *const Self, target_map: Handle<Object>) {
        if !__Cr_optional_695cf::<FeedbackNexus, __optional_move_base_FeedbackNexus_1>::__Cr_to_bool_const_47481(
            (*this).nexus,
        ) {
            return;
        }
        FeedbackNexus::ConfigureCloneObject(
            __Cr_optional_695cf::<FeedbackNexus, __optional_move_base_FeedbackNexus_1>::__Cr_op_arrow_a72c8(
                (*this).nexus,
            ),
            DirectHandle::<Map>::internal_new_T_674_f08ef(*(*this).source_map),
            &MaybeObjectHandle::new_Handle_Object(target_map),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __RT_impl_Runtime_CloneObjectIC_Miss_Lambda_4343 {
    pub UpdateNexus: *mut __RT_impl_Runtime_CloneObjectIC_Miss_Lambda_4318,
    pub source_map: *mut Handle<Map>,
    pub null_proto_literal: *mut bool,
    pub isolate: *mut *mut Isolate,
}

impl __RT_impl_Runtime_CloneObjectIC_Miss_Lambda_4343 {
    #[inline]
    pub unsafe fn call(this: *const Self, target_map: Handle<Map>) {
        __RT_impl_Runtime_CloneObjectIC_Miss_Lambda_4318::call(
            (*this).UpdateNexus,
            Handle::<Object>::new_T_172::<Map>(target_map),
        );
        if CanCacheCloneTargetMapTransition(
            DirectHandle::<Map>::internal_new_T_674_f08ef(*(*this).source_map),
            __Cr_optional_15d95::<DirectHandle<Map>>::new_Handle_Map_ref_0(target_map),
            *(*this).null_proto_literal,
            *(*this).isolate,
        ) {
            SetCloneTargetMap_0(
                *(*this).isolate,
                DirectHandle::<Map>::internal_new_T_674_f08ef(*(*this).source_map),
                DirectHandle::<Map>::internal_new_T_674_f08ef(target_map),
                DirectHandle::<Map>::new(),
            );
        }
    }
}

pub unsafe fn Runtime_StoreCallbackProperty(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_StoreCallbackProperty(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StoreCallbackProperty(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let receiver = DirectHandle::<JSObject>::internal_new_T_674_f08ef(args.at::<JSObject>(0));
    let holder = DirectHandle::<JSObject>::internal_new_T_674_f08ef(args.at::<JSObject>(1));
    let info = DirectHandle::<AccessorInfo>::internal_new_T_674_f08ef(args.at::<AccessorInfo>(2));
    let name = DirectHandle::<Name>::internal_new_T_674_f08ef(args.at::<Name>(3));
    let value = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(4));
    let _scope = rt::scoped(HandleScope::new(isolate));
    let should_throw = v8_Nothing_135_f3b17();
    rt::local!(arguments, PropertyCallbackArguments);
    PropertyCallbackArguments::ctor_Maybe_ShouldThrow(
        arguments,
        isolate,
        holder.internal_op_deref_const_6bcd5(),
        should_throw,
    );
    let _arguments = rt::guard(arguments);
    let result = PropertyCallbackArguments::CallAccessorSetter(arguments, isolate, info, name, value);
    let isolate_2 = isolate;
    if Isolate::has_exception(isolate_2) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    if !result && GetShouldThrow(isolate, should_throw) == kThrowOnError {
        // Throw TypeError if necessary in case the callback failed
        // to set the property.
        let isolate_3 = isolate;
        return Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_de769::<Name, JSObject>(
                    Isolate::factory(isolate_3),
                    message_template::kStrictCannotSetProperty,
                    name,
                    receiver,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    value.internal_op_deref_const_1a7e3()
}

pub unsafe fn MaybeCanCloneObjectForObjectAssign(
    source: DirectHandle<JSReceiver>,
    source_map: DirectHandle<Map>,
    target: DirectHandle<JSReceiver>,
    isolate: *mut Isolate,
) -> bool {
    let clone_mode = GetCloneModeForMap(source_map, false, isolate);
    match clone_mode {
        fast_clone_object_mode::kIdenticalMap | fast_clone_object_mode::kDifferentMap => {}
        fast_clone_object_mode::kNotSupported => return false,
        fast_clone_object_mode::kEmptyObject | fast_clone_object_mode::kMaybeSupported => {
            // Cannot happen since we should only be called with JSObjects.
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        _ => {}
    }
    // We need to be sure that there are no setters or other nastiness installed
    // on the Object.prototype which clash with the properties we intende to copy.
    let mut keys = DirectHandle::<FixedArray>::new();
    let res = KeyAccumulator::GetKeys_Isolate_ptr(
        isolate,
        source,
        key_collection_mode::kOwnOnly,
        ONLY_ENUMERABLE,
        get_keys_conversion::kKeepNumbers,
        false,
        false,
    );
    rt::check!(res.internal_ToHandle_T_const_35_257d1(&raw mut keys), V8_Fatal, c"res.ToHandle(&keys)");
    let keys_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
        keys.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
    ));
    for i in 0..keys_len {
        let next_key = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
            TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                keys.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                i,
            ),
            isolate,
        );
        rt::local!(key, PropertyKey);
        PropertyKey::internal_ctor_Isolate_ptr_T_171_6ae89::<Object>(key, isolate, next_key);
        rt::local!(it, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
            it,
            isolate,
            DirectHandle::<JSAny>::new_T_669::<JSReceiver>(target),
            *key,
            LookupIterator::DEFAULT,
        );
        match LookupIterator::state(it) {
            LookupIterator::NOT_FOUND => continue,
            LookupIterator::DATA => {
                if (LookupIterator::property_attributes(it) & READ_ONLY) as i32 != 0 {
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

/// Returns one of:
/// * A map to be used with FastCloneJSObject
/// * Undefined if fast cloning is not possible
/// * True if assignment must be skipped (i.e., the runtime already did it)
pub unsafe fn Runtime_ObjectAssignTryFastcase(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // Returns one of:
    // * A map to be used with FastCloneJSObject
    // * Undefined if fast cloning is not possible
    // * True if assignment must be skipped (i.e., the runtime already did it)
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ObjectAssignTryFastcase(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ObjectAssignTryFastcase(
    args: Arguments<0>,
    mut isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let source = internal_Cast_T_SourceLocation_520_d4b93::<Object, JSReceiver>(
        args.at::<Object>(0),
        SourceLocation::CurrentIfDebug(),
    );
    let target = internal_Cast_T_SourceLocation_520_d4b93::<Object, JSReceiver>(
        args.at::<Object>(1),
        SourceLocation::CurrentIfDebug(),
    );
    let mut source_map = internal_handle_T_Isolate_ptr_72_3c72b::<Map>(
        HeapObject::map(source.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
        isolate,
    );
    let mut target_map = internal_handle_T_Isolate_ptr_72_3c72b::<Map>(
        HeapObject::map(target.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
        isolate,
    );
    let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
    let maybe_clone_target = GetCloneTargetMap_1(
        isolate,
        DirectHandle::<Map>::internal_new_T_674_f08ef(source_map),
        DirectHandle::<Map>::internal_new_T_674_f08ef(target_map),
    );
    if maybe_clone_target.base.op_eq::<1>(SideStepTransition::Unreachable.base) {
        return Tagged_Object::new_TaggedImpl_1_usize(roots.undefined_value().base.base.base);
    } else if maybe_clone_target.base.op_ne::<1>(SideStepTransition::Empty.base) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Map>(
                maybe_clone_target.base.GetHeapObject::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>(),
                SourceLocation::CurrentIfDebug(),
            )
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
    if Map::IsInobjectSlackTrackingInProgress(source_map.internal_op_arrow_const_e867b().op_arrow())
        || Map::IsInobjectSlackTrackingInProgress(target_map.internal_op_arrow_const_e867b().op_arrow())
    {
        return Tagged_Object::new_TaggedImpl_1_usize(roots.undefined_value().base.base.base);
    }
    if MaybeCanCloneObjectForObjectAssign(
        DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(source),
        DirectHandle::<Map>::internal_new_T_674_f08ef(source_map),
        DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(target),
        isolate,
    ) {
        rt::check!(
            Map::OnlyHasSimpleProperties(
                HeapObject::map(target.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).op_arrow()
            ),
            V8_Fatal,
            c"target->map()->OnlyHasSimpleProperties()"
        );
        JSReceiver::SetOrCopyDataProperties(
            isolate,
            DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(target),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSReceiver>(source),
            kEnumerationOrder,
            base_Vector_02473::<DirectHandle<Object>>::new(),
            true,
        );
        let clone_target_map = internal_handle_T_Isolate_ptr_72_3c72b::<Map>(
            HeapObject::map(target.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            isolate,
        );
        if Map::IsInobjectSlackTrackingInProgress(clone_target_map.internal_op_arrow_const_e867b().op_arrow()) {
            return Tagged_Object::new_TaggedImpl_1_usize(roots.true_value().base.base.base);
        }
        if CanFastCloneObjectToObjectLiteral(
            DirectHandle::<Map>::internal_new_T_674_f08ef(source_map),
            DirectHandle::<Map>::internal_new_T_674_f08ef(clone_target_map),
            DirectHandle::<Map>::internal_new_T_674_f08ef(target_map),
            false,
            isolate,
        ) {
            rt::check!(
                Map::OnlyHasSimpleProperties(
                    HeapObject::map(target.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).op_arrow()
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
    pub source_map: *mut Handle<Map>,
    pub isolate: *mut *mut Isolate,
    pub target_map: *mut Handle<Map>,
}

impl __RT_impl_Runtime_ObjectAssignTryFastcase_Lambda_4535 {
    #[inline]
    pub unsafe fn call(this: *const Self, clone_target_map: Handle<Map>) {
        if CanCacheCloneTargetMapTransition(
            DirectHandle::<Map>::internal_new_T_674_f08ef(*(*this).source_map),
            __Cr_optional_15d95::<DirectHandle<Map>>::new_Handle_Map_ref_0(clone_target_map),
            false,
            *(*this).isolate,
        ) {
            SetCloneTargetMap_1(
                *(*this).isolate,
                DirectHandle::<Map>::internal_new_T_674_f08ef(*(*this).source_map),
                DirectHandle::<Map>::internal_new_T_674_f08ef(clone_target_map),
                DirectHandle::<Map>::internal_new_T_674_f08ef(*(*this).target_map),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __RT_impl_Runtime_ObjectAssignTryFastcase_Lambda_4542 {
    pub source_map: *mut Handle<Map>,
    pub isolate: *mut *mut Isolate,
    pub target_map: *mut Handle<Map>,
}

impl __RT_impl_Runtime_ObjectAssignTryFastcase_Lambda_4542 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if CanCacheCloneTargetMapTransition(
            DirectHandle::<Map>::internal_new_T_674_f08ef(*(*this).source_map),
            __Cr_optional_15d95::<DirectHandle<Map>>::__Cr_new_0c043(),
            false,
            *(*this).isolate,
        ) {
            SetCloneTargetMapUnsupported::<1>(
                *(*this).isolate,
                DirectHandle::<Map>::internal_new_T_674_f08ef(*(*this).source_map),
                DirectHandle::<Map>::internal_new_T_674_f08ef(*(*this).target_map),
            );
        }
    }
}

/// *
/// Loads a property with an interceptor performing post interceptor
/// lookup if interceptor failed.
pub unsafe fn Runtime_LoadPropertyPastInterceptor(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // *
    // Loads a property with an interceptor performing post interceptor
    // lookup if interceptor failed.
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_LoadPropertyPastInterceptor(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_LoadPropertyPastInterceptor(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let name = DirectHandle::<Name>::internal_new_T_674_f08ef(args.at::<Name>(0));
    let receiver = DirectHandle::<JSAny>::internal_new_T_674_f08ef(args.at::<JSAny>(1));
    let holder = DirectHandle::<JSObject>::internal_new_T_674_f08ef(args.at::<JSObject>(2));
    let interceptor = DirectHandle::<InterceptorInfo>::internal_new_T_674_f08ef(args.at::<InterceptorInfo>(3));
    // If the interceptor hasn't handled the store request then
    //  - for non-masking interceptor the lookup is over,
    //  - for masking interceptor the store lookup needs to be proceed past the
    //    interceptor.
    if !InterceptorInfo::non_masking(interceptor.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
        rt::local!(it, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8d631(
            it,
            isolate,
            receiver,
            name,
            DirectHandle::<JSAny>::new_T_669::<JSObject>(holder),
            LookupIterator::DEFAULT,
        );
        // Skip any lookup work until we hit the interceptor.
        while LookupIterator::state(it) != LookupIterator::INTERCEPTOR {
            rt::check!(LookupIterator::IsFound(it), V8_Fatal, c"it.IsFound()");
            LookupIterator::Next(it);
        }
        // Skip past the interceptor.
        LookupIterator::Next(it);
        let mut result = DirectHandle::<Object>::new();
        let isolate_2 = isolate;
        if !Object::GetProperty(it, false).internal_To_T_const_85_50569(&raw mut result) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
            );
        }
        if LookupIterator::IsFound(it) {
            return result.internal_op_deref_const_1a7e3();
        }
    }
    let slot = args.tagged_index_value_at(4);
    let vector = DirectHandle::<FeedbackVector>::internal_new_T_674_f08ef(args.at::<FeedbackVector>(5));
    let vector_slot = FeedbackVector::ToSlot(slot as isize);
    let slot_kind = FeedbackVector::GetKind(vector.op_arrow().internal_op_arrow_const_e867b().op_arrow(), vector_slot);
    // It could actually be any kind of load IC slot here but the predicate
    // handles all the cases properly.
    if !LoadIC::ShouldThrowReferenceError_FeedbackSlotKind(slot_kind) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    // Throw a reference error.
    let isolate_3 = isolate;
    Isolate::Throw(
        isolate_3,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::internal_NewReferenceError_MessageTemplate_T_1091_d8bc3::<Name>(
                Isolate::factory(isolate_3),
                message_template::kNotDefined,
                name,
            )
            .internal_op_deref_const_a21ff()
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
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_StorePropertyPastInterceptor(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StorePropertyPastInterceptor(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let value = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    let receiver = DirectHandle::<JSObject>::internal_new_T_674_f08ef(args.at::<JSObject>(1));
    let name = DirectHandle::<Name>::internal_new_T_674_f08ef(args.at::<Name>(2));
    let interceptor = DirectHandle::<InterceptorInfo>::internal_new_T_674_f08ef(args.at::<InterceptorInfo>(3));
    let holder = receiver;
    let non_masking = InterceptorInfo::non_masking(interceptor.op_arrow().internal_op_arrow_const_e867b().op_arrow());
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
        DirectHandle::<JSAny>::new_T_669::<JSObject>(receiver),
        name,
        DirectHandle::<JSAny>::new_T_669::<JSObject>(holder),
        config,
    );
    // Skip past any access check on the receiver - they were already done
    // by the IC dispatcher.
    while LookupIterator::state(it) == LookupIterator::ACCESS_CHECK {
        LookupIterator::Next(it);
    }
    if !non_masking {
        // Skip past the interceptor on the interceptor_holder.
        LookupIterator::Next(it);
    }
    if Object::SetProperty(it, value, store_origin::kNamed, v8_Nothing_135_f3b17()).v8_IsEmpty_const_ccf13() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    value.internal_op_deref_const_1a7e3()
}

pub unsafe fn Runtime_LoadElementWithInterceptor(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_LoadElementWithInterceptor(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_LoadElementWithInterceptor(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    // TODO(verwaest): This should probably get the holder and receiver as input.
    let _scope = rt::scoped(HandleScope::new(isolate));
    let holder = DirectHandle::<JSObject>::internal_new_T_674_f08ef(args.at::<JSObject>(0));
    // This function is called only for receiver-is-holder case.
    let receiver = holder;
    let index = args.smi_value_at(1) as u32;
    let interceptor = DirectHandle::<InterceptorInfo>::internal_new_T_Isolate_ptr_439a9(
        JSObject::GetIndexedInterceptor(holder.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        isolate,
    );
    rt::local!(arguments, PropertyCallbackArguments);
    PropertyCallbackArguments::ctor(arguments, isolate, holder.internal_op_deref_const_6bcd5());
    let _arguments = rt::guard(arguments);
    let mut result = DirectHandle::<Object>::new_T_669::<JSAny>(PropertyCallbackArguments::CallIndexedGetter(
        arguments,
        isolate,
        interceptor,
        index,
    ));
    // An exception was thrown in the interceptor. Propagate.
    let isolate_2 = isolate;
    if Isolate::has_exception(isolate_2) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    if result.is_null() {
        rt::local!(it, LookupIterator);
        LookupIterator::ctor_DirectHandle_JSAny(
            it,
            isolate,
            DirectHandle::<JSAny>::new_T_669::<JSObject>(receiver),
            index as usize,
            DirectHandle::<JSAny>::new_T_669::<JSObject>(holder),
            LookupIterator::DEFAULT,
        );
        LookupIterator::Next(it);
        let isolate_3 = isolate;
        if !Object::GetProperty(it, false).internal_To_T_const_85_50569(&raw mut result) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
            );
        }
    }
    result.internal_op_deref_const_1a7e3()
}

pub unsafe fn Runtime_KeyedHasIC_Miss(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_KeyedHasIC_Miss(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_KeyedHasIC_Miss(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Runtime functions don't follow the IC's calling convention.
    let receiver = args.at::<JSAny>(0);
    let key = args.at::<Object>(1);
    let slot = args.tagged_index_value_at(2);
    let maybe_vector = args.at::<HeapObject>(3);
    let mut vector = Handle::<FeedbackVector>::new();
    if !IsUndefined_Tagged_HeapObject(maybe_vector.internal_op_deref_const_34859()) {
        vector = internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, FeedbackVector>(
            maybe_vector,
            SourceLocation::CurrentIfDebug(),
        );
    }
    let vector_slot = FeedbackVector::ToSlot(slot as isize);
    rt::local!(ic, KeyedLoadIC);
    KeyedLoadIC::ctor(ic, isolate, vector, vector_slot, feedback_slot_kind::kHasKeyed);
    let _ic = rt::guard(ic);
    IC::UpdateState(
        ic as *mut IC,
        DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(receiver),
        DirectHandle::<Object>::internal_new_T_674_f08ef(key),
    );
    let mut result = DirectHandle::<Object>::new();
    let isolate_2 = isolate;
    if !KeyedLoadIC::Load(ic, receiver, key).internal_To_T_const_289_0bbc7(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_1a7e3()
}

pub unsafe fn Runtime_HasElementWithInterceptor(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_HasElementWithInterceptor(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_HasElementWithInterceptor(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let holder = DirectHandle::<JSObject>::internal_new_T_674_f08ef(args.at::<JSObject>(0));
    let index = args.smi_value_at(1) as u32;
    {
        let interceptor = DirectHandle::<InterceptorInfo>::internal_new_T_Isolate_ptr_439a9(
            JSObject::GetIndexedInterceptor(holder.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        rt::local!(arguments, PropertyCallbackArguments);
        PropertyCallbackArguments::ctor(arguments, isolate, holder.internal_op_deref_const_6bcd5());
        let _arguments = rt::guard(arguments);
        if InterceptorInfo::has_query(interceptor.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            let result = PropertyCallbackArguments::CallIndexedQuery(arguments, isolate, interceptor, index);
            // An exception was thrown in the interceptor. Propagate.
            let isolate_2 = isolate;
            if Isolate::has_exception(isolate_2) {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
                );
            }
            if !result.is_null() {
                let mut value: i32 = 0;
                rt::check!(
                    Object::ToInt32(result.internal_op_deref_const_1a7e3(), &raw mut value),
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
        } else if InterceptorInfo::has_getter(interceptor.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            let result = DirectHandle::<Object>::new_T_669::<JSAny>(PropertyCallbackArguments::CallIndexedGetter(
                arguments,
                isolate,
                interceptor,
                index,
            ));
            // An exception was thrown in the interceptor. Propagate.
            let isolate_3 = isolate;
            if Isolate::has_exception(isolate_3) {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
                );
            }
            if !result.is_null() {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).true_value().base.base.base,
                );
            }
        }
        // If the interceptor didn't handle the request, then there must be no
        // side effects.
    }
    rt::local!(it, LookupIterator);
    LookupIterator::ctor_DirectHandle_JSAny(
        it,
        isolate,
        DirectHandle::<JSAny>::new_T_669::<JSObject>(holder),
        index as usize,
        DirectHandle::<JSAny>::new_T_669::<JSObject>(holder),
        LookupIterator::DEFAULT,
    );
    LookupIterator::Next(it);
    let maybe = JSReceiver::HasProperty(it);
    if maybe.v8_IsNothing_const_179c1() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate)
            .boolean_value(Maybe::<bool>::v8_FromJust_const_fc48b(&raw const maybe))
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

///
/// IC is the base class for LoadIC, StoreIC, KeyedLoadIC, and KeyedStoreIC.
///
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
    /// For saving if we marked as prototype failure.
    pub old_state_: InlineCacheState,
    pub state_: InlineCacheState,
    pub kind_: FeedbackSlotKind,
    pub lookup_start_object_map_: Handle<Map>,
    pub accessor_: MaybeHandle<Object>,
    pub target_maps_: MapHandles,
    pub target_maps_set_: bool,
    pub caller_frame_type_: CallerFrameType,
    pub slow_stub_reason_: *const i8,
    pub nexus_: FeedbackNexus,
}

pub static IC_VTABLE: rt::Const<(rt::VTable<IC_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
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
    pub unsafe fn MarkRecomputeHandler(this: *mut Self, name: DirectHandle<Object>) {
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
    pub unsafe fn set_accessor(this: *mut Self, accessor: Handle<Object>) {
        (*this).accessor_ = MaybeHandle::<Object>::new_T_39::<Object>(accessor);
    }

    #[inline]
    pub unsafe fn accessor(this: *const Self) -> MaybeHandle<Object> { (*this).accessor_ }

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
    pub unsafe fn lookup_start_object_map(this: *mut Self) -> Handle<Map> { (*this).lookup_start_object_map_ }

    #[inline]
    pub unsafe fn FirstTargetMap(this: *mut Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        Self::FindTargetMaps(this);
        if !MapHandles::empty(&raw const (*this).target_maps_) {
            (*MapHandles::op_index(&raw mut (*this).target_maps_, 0)).internal_op_deref_const_6bcd5()
        } else {
            internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new()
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
    type_info: std::ptr::null(),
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
        vector: Handle<FeedbackVector>,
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
    type_info: std::ptr::null(),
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
        vector: Handle<FeedbackVector>,
        slot: FeedbackSlot,
        kind: FeedbackSlotKind,
    ) {
        LoadIC::ctor(this as *mut LoadIC, isolate, vector, slot, kind, caller_frame_type::kAny);
        (*this).base.base.vptr = &raw const LoadGlobalIC_VTABLE.0.0.slots as *const rt::Table;
    }
}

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
    type_info: std::ptr::null(),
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
        vector: Handle<FeedbackVector>,
        slot: FeedbackSlot,
        kind: FeedbackSlotKind,
    ) {
        LoadIC::ctor(this as *mut LoadIC, isolate, vector, slot, kind, caller_frame_type::kAny);
        (*this).base.base.vptr = &raw const KeyedLoadIC_VTABLE.0.0.slots as *const rt::Table;
    }
}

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
    type_info: std::ptr::null(),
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
        vector: Handle<FeedbackVector>,
        slot: FeedbackSlot,
        kind: FeedbackSlotKind,
    ) {
        IC::ctor(this as *mut IC, isolate, vector, slot, kind, caller_frame_type::kAny);
        (*this).base.vptr = &raw const StoreIC_VTABLE.0.0.slots as *const rt::Table;
    }
}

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
    type_info: std::ptr::null(),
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
        vector: Handle<FeedbackVector>,
        slot: FeedbackSlot,
        kind: FeedbackSlotKind,
    ) {
        StoreIC::ctor(this as *mut StoreIC, isolate, vector, slot, kind);
        (*this).base.base.vptr = &raw const StoreGlobalIC_VTABLE.0.0.slots as *const rt::Table;
    }
}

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
    type_info: std::ptr::null(),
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
        vector: Handle<FeedbackVector>,
        slot: FeedbackSlot,
        kind: FeedbackSlotKind,
    ) {
        StoreIC::ctor(this as *mut StoreIC, isolate, vector, slot, kind);
        (*this).base.base.vptr = &raw const KeyedStoreIC_VTABLE.0.0.slots as *const rt::Table;
    }
}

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
        type_info: std::ptr::null(),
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
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, vector: Handle<FeedbackVector>, slot: FeedbackSlot) {
        KeyedStoreIC::ctor(this as *mut KeyedStoreIC, isolate, vector, slot, feedback_slot_kind::kStoreInArrayLiteral);
        *(this as *mut *const rt::Table) = &raw const StoreInArrayLiteralIC_VTABLE.0.0.slots as *const rt::Table;
    }
}
