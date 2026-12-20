// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/debug/debug.cc, src/debug/debug.h

use crate::builtin_definitions::builtin;
use crate::imports::stdout;
use crate::include::v8_callbacks::kNoGCCallbackFlags;
use crate::include::v8_isolate::Isolate_Scope;
use crate::include::v8_object::{SideEffectType, side_effect_type};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::atomic::{__Cr_atomic_d82f7, __atomic_base_bool_0};
use crate::lib::__functional::function::{__Cr_function_703b7, __Cr_function_fn_1f131, __policy_storage};
use crate::lib::__hash_table::{__hash_iterator, __hash_node_4e92};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__memory::unique_ptr::unique_ptr_TemporaryObjectsTracker;
use crate::lib::__optional::optional::{
    __Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_ExceptionScope_0, optional_Tagged_DebugInfo,
    optional_Tagged_NativeContext,
};
use crate::lib::__tree::{
    __Cr_op_ne_T_T_76893, __tree_const_iterator_85c9, __tree_node_5714, __tree_node_Tagged_AccessorPair_void_ptr,
};
use crate::lib::__utility::pair::__Cr_get_T_610_04e97;
use crate::lib::__vector::vector::{
    __Cr_vector_BreakLocation_dc3ae, vector_7679, vector_Handle_JSFunction, vector_Handle_SharedFunctionInfo,
    vector_IsCompiledScope, vector_i32, vector_usize_ptr,
};
use crate::lib::map::{
    __Cr_op_eq_T_T_70eaf, __Cr_op_ne_T_T_02a41, __map_const_iterator, map_i32_unordered_set_i32, map_usize_usize,
};
use crate::lib::set::set_Tagged_AccessorPair;
use crate::lib::unordered_map::{
    __Cr_op_eq_T_T_7a4cb, __Cr_op_eq_T_T_95895, __hash_map_iterator, unordered_map_u32_usize_ptr,
};
use crate::lib::unordered_set::unordered_set_i32;
use crate::opaque::{AllowAllocationTag, CreateSourcePositionsTag, HeapObjectSizeTag, PerformHeapLimitCheckTag};
use crate::src::api::api::{ToApiHandle, Utils};
use crate::src::base::atomicops::{Acquire_Load_isize, Relaxed_Load_isize, Relaxed_Store_isize};
use crate::src::base::enum_set::EnumSet;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{
    V8_Fatal, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_f628d, base_CmpEQImpl_T_T_424_f7a63,
    base_CmpEQImpl_T_T_424_ff5e1,
};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::small_vector::SmallVector_FrameSummary_3;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::compilation_cache::CompilationCache;
use crate::src::codegen::compiler::Compiler;
use crate::src::codegen::handler_table::{HandlerTable, HandlerTable_CatchPrediction};
use crate::src::codegen::source_position_table::SourcePositionTableIterator;
use crate::src::common::assert_scope::{
    AllowJavascriptExecution, AllowSideEffectsInInterruptHandler, DisallowJavascriptExecution,
    internal_PerThreadAssertScopeEmpty_a2f5d,
};
use crate::src::common::globals::{
    AllocationHint, NO_ID, StackFrameId, USE_DEFAULT_MINIMUM_CAPACITY, allocation_type, garbage_collection_reason,
    kAcquireLoad, kFunctionEntryBytecodeOffset, kFunctionLiteralIdTopLevel, kMaxInt, kNoSourcePosition, kRelaxedLoad,
    kRelaxedStore, kSystemPointerSize,
};
use crate::src::common::message_template::message_template;
use crate::src::copies::base::logging::{CmpEQImpl_CodeKind_CodeKind, CmpGEImpl_i32_i32};
use crate::src::debug::debug_evaluate::DebugEvaluate;
use crate::src::debug::debug_frames::{RedirectActiveFunctions, redirect_active_functions_mode};
use crate::src::debug::debug_interface::{
    DebugDelegate, DebugDelegate_ActionAfterInstrumentation, DebugDelegate_vtable, ExceptionType, break_reason,
    debug_delegate_action_after_instrumentation, kException, kPromiseRejection,
};
use crate::src::debug::interface_types::{
    BreakLocationType, Location, kCallBreakLocation, kCommonBreakLocation, kDebuggerStatementBreakLocation,
    kReturnBreakLocation,
};
use crate::src::deoptimizer::deoptimize_reason::lazy_deoptimize_reason;
use crate::src::deoptimizer::deoptimizer::Deoptimizer;
use crate::src::execution::frames::{
    CommonFrame, CommonFrameWithJSLinkage, CommonFrameWithJSLinkage_vtable, DebuggableStackFrameIterator,
    FrameSummaries, FrameSummary, FrameSummary_JavaScriptFrameSummary, FrameSummary_WasmFrameSummary, InterpretedFrame,
    JavaScriptFrame, JavaScriptFrame_vtable, JavaScriptStackFrameIterator, StackFrame, StackFrameIterator,
    StackFrameIteratorBase, UnoptimizedJSFrame, WasmFrame,
};
use crate::src::execution::interrupts_scope::PostponeInterruptsScope;
use crate::src::execution::isolate::{
    ExecutionAccess, Isolate, Isolate_ExceptionScope, Isolate_PromiseHandler, StackLimitCheck,
};
use crate::src::execution::messages::MessageLocation;
use crate::src::execution::pointer_authentication::PointerAuthentication;
use crate::src::execution::protectors::Protectors;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::execution::thread_local_top::ThreadLocalTop;
use crate::src::execution::v8threads::{ThreadManager, ThreadVisitor};
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::{
    DirectHandle, Handle, HandleScope, direct_handle_Object, handle_Object, indirect_handle_Isolate_ptr,
    internal_direct_handle_T_Isolate_ptr_140_6c2a3, internal_handle_T_Isolate_ptr_72_3c72b,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle, MaybeObjectDirectHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::{Heap, HeapObjectAllocationTracker, HeapObjectIterator, gc_flag};
use crate::src::init::bootstrapper::Bootstrapper;
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::interpreter::bytecodes::{Bytecodes, bytecode};
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{
    CheckedCast_JSGeneratorObject_Object_Tagged, internal_Cast_T_SourceLocation_520_cef79,
    internal_Cast_T_SourceLocation_520_d1ea1, internal_Cast_T_SourceLocation_520_d4b93,
    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15, internal_Cast_Tagged_Object_SourceLocation_520_19179,
    internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb,
};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::debug_objects::{
    BreakPoint, BreakPointInfo, CoverageInfo, DebugInfo, DebugInfo_DebuggerHints, DebugScriptScopeInfo,
};
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::{
    FixedArray, TaggedArrayBase_FixedArray_Object, TaggedArrayBase_RegExpMatchInfo_Smi,
    TaggedArrayBase_WeakFixedArray_MaybeObject, WeakArrayList, WeakFixedArray, kDefaultMode,
};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::function_kind::{IsAsyncFunction, IsGeneratorFunction};
use crate::src::objects::hash_table::{
    EphemeronHashTable, EphemeronHashTableShape, HashTable, HashTableBase, ObjectHashTableBase, kElementsStartIndex,
    kEntrySize,
};
use crate::src::objects::heap_object::{
    HeapObject, IsAccessorPair, IsCode_Tagged_HeapObject, IsFeedbackVector_Tagged_HeapObject, IsFixedArray,
    IsFunctionTemplateInfo, IsJSFunction, IsJSFunction_Tagged_HeapObject, IsJSGeneratorObject_Tagged_HeapObject,
    IsJSObject_Tagged_HeapObject, IsJSPromise, IsJSReceiver, IsName, IsScript, IsScript_Tagged_HeapObject,
    IsSharedFunctionInfo_Tagged_HeapObject, IsWeakArrayList_Tagged_HeapObject, IsWeakFixedArray,
};
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_generator::JSGeneratorObject;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::js_regexp::JSRegExp;
use crate::src::objects::managed::CppGCManaged_Ptr;
use crate::src::objects::map::Map;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::object_predicates::{IsNumber, IsSmi_Tagged_Object};
use crate::src::objects::objects::{
    ACCESSOR_GETTER, ACCESSOR_SETTER, AccessorComponent, Object, SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER,
};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::{IsTheHole, IsUndefined, IsUndefined_Tagged_HeapObject};
use crate::src::objects::property_details::property_kind;
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::script::{Script, Script_Iterator_, Script_PositionInfo, script_offset_flag, script_type};
use crate::src::objects::shared_function_info::{IsCompiledScope, SharedFunctionInfo, SharedFunctionInfo_ScriptIterator};
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::{
    MakeWeak, Tagged_HeapObject, Tagged_MaybeObject, Tagged_Object, Tagged_Union_CoverageInfo_Undefined,
    internal_Tagged_c3d49,
};
use crate::src::objects::tagged_impl::{ShortPrint__IO_FILE_ptr, TaggedImpl};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::union::JSAny;
use crate::src::objects::visitors::{RootVisitor, RootVisitor_vtable, root};
use crate::src::parsing::parse_info::{
    ParseInfo, ReusableUnoptimizedCompileState, UnoptimizedCompileFlags, UnoptimizedCompileState,
};
use crate::src::runtime::runtime::Runtime_FunctionId;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::memcopy::MemCopy;
use crate::src::utils::utils::PrintF;
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode, WasmCodeRefScope};
use crate::src::wasm::wasm_objects::{
    WasmExportedFunctionData, WasmInstanceObject, WasmModuleObject, WasmScript, WasmTrustedInstanceData,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Debug_TemporaryObjectsTracker_vtable {
    pub AllocationEvent: unsafe fn(*mut Debug_TemporaryObjectsTracker, usize, i32),
    pub MoveEvent: unsafe fn(*mut Debug_TemporaryObjectsTracker, usize, usize, i32),
    pub UpdateObjectSizeEvent: unsafe fn(*mut Debug_TemporaryObjectsTracker, usize, i32),
    pub destroy: unsafe fn(*mut Debug_TemporaryObjectsTracker),
    pub delete: unsafe fn(*mut Debug_TemporaryObjectsTracker),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Debug_TemporaryObjectsTracker {
    pub base: HeapObjectAllocationTracker,
    pub disabled: bool,
    /// Tracking addresses is not enough, because a single allocation may combine
    /// multiple objects due to allocation folding. We track both start and end
    /// (exclusive) address of regions. We index by end address for faster lookup.
    /// Map: end address => start address
    pub regions_: map_usize_usize,
    pub mutex_: Mutex,
}

pub static Debug_TemporaryObjectsTracker_VTABLE: rt::Const<(rt::VTable<Debug_TemporaryObjectsTracker_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Debug_TemporaryObjectsTracker_vtable {
            AllocationEvent: Debug_TemporaryObjectsTracker::AllocationEvent,
            MoveEvent: Debug_TemporaryObjectsTracker::MoveEvent,
            UpdateObjectSizeEvent: |p0, p1, p2| unsafe {
                HeapObjectAllocationTracker::UpdateObjectSizeEvent(p0 as *mut HeapObjectAllocationTracker, p1, p2)
            },
            destroy: Debug_TemporaryObjectsTracker::dtor,
            delete: |p0| unsafe {
                Debug_TemporaryObjectsTracker::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl Debug_TemporaryObjectsTracker {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut HeapObjectAllocationTracker) = HeapObjectAllocationTracker::new();
        (*this).base.vptr = &raw const Debug_TemporaryObjectsTracker_VTABLE.0.0.slots as *const rt::Table;
        (*this).disabled = false;
        map_usize_usize::ctor(&raw mut (*this).regions_);
        Mutex::ctor(&raw mut (*this).mutex_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const Debug_TemporaryObjectsTracker_VTABLE.0.0.slots as *const rt::Table;
        Mutex::dtor(&raw mut (*this).mutex_);
        map_usize_usize::__Cr_dtor_d75ed(&raw mut (*this).regions_);
        HeapObjectAllocationTracker::dtor(this as *mut HeapObjectAllocationTracker);
    }

    #[inline]
    pub unsafe fn AllocationEvent(this: *mut Self, addr: usize, size: i32) {
        if (*this).disabled {
            Self::RemoveFromRegions(this, addr, addr.wrapping_add(size as usize));
            return;
        }
        Self::AddRegion(this, addr, addr.wrapping_add(size as usize));
    }

    #[inline]
    pub unsafe fn MoveEvent(this: *mut Self, from: usize, to: usize, size: i32) {
        if from == to {
            return;
        }
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        if Self::RemoveFromRegions(this, from, from.wrapping_add(size as usize)) {
            // We had the object tracked as temporary, so we will track the
            // new location as temporary, too.
            Self::AddRegion(this, to, to.wrapping_add(size as usize));
        } else {
            // The object we moved is a non-temporary, so the new location is also
            // non-temporary. Thus we remove everything we track there (because it
            // must have become dead).
            Self::RemoveFromRegions(this, to, to.wrapping_add(size as usize));
        }
    }

    #[inline]
    pub unsafe fn HasObject(this: *const Self, obj: DirectHandle<HeapObject>) -> bool {
        if IsJSObject_Tagged_HeapObject(obj.internal_op_deref_const_e170f())
            && JSObject::GetEmbedderFieldCount(
                internal_Cast_T_SourceLocation_520_cef79::<HeapObject, JSObject>(obj, SourceLocation::CurrentIfDebug())
                    .op_arrow()
                    .internal_op_arrow_const_e867b()
                    .op_arrow(),
            ) != 0
        {
            // Embedder may store any pointers using embedder fields and implements
            // non trivial logic, e.g. create wrappers lazily and store pointer to
            // native object inside embedder field. We should consider all objects
            // with embedder fields as non temporary.
            return false;
        }
        let addr = HeapObject::address(obj.op_arrow().internal_op_arrow_const_3ce6b().op_arrow());
        Self::HasRegionContainingObject(
            this,
            addr,
            addr.wrapping_add(HeapObject::Size(obj.op_arrow().internal_op_arrow_const_3ce6b().op_arrow()) as usize),
        )
    }

    #[inline]
    pub unsafe fn HasRegionContainingObject(this: *const Self, start: usize, end: usize) -> bool {
        // Check if there is a region that contains (overlaps) this object's space.
        let it = Self::FindOverlappingRegion(this, start, end, false);
        // If there is, we expect the region to contain the entire object.
        __Cr_op_ne_T_T_02a41::<usize, usize, __tree_node_5714>(
            it,
            map_usize_usize::end_const::<__tree_node_5714>(&raw const (*this).regions_),
        )
    }

    /// This function returns any one of the overlapping regions (there might be
    /// multiple). If {include_adjacent} is true, it will also consider regions
    /// that have no overlap but are directly connected.
    #[inline]
    pub unsafe fn FindOverlappingRegion(
        this: *const Self,
        start: usize,
        end: usize,
        include_adjacent: bool,
    ) -> __map_const_iterator<__tree_const_iterator_85c9> {
        // Region A = [start, end) overlaps with an existing region [existing_start,
        // existing_end) iff (start <= existing_end) && (existing_start <= end).
        // Since we index {regions_} by end address, we can find a candidate that
        // satisfies the first condition using lower_bound.
        if include_adjacent {
            let it = map_usize_usize::lower_bound_usize_ref_const(&raw const (*this).regions_, &raw const start);
            if __Cr_op_eq_T_T_70eaf::<usize, usize, __tree_node_5714>(
                it,
                map_usize_usize::end_const::<__tree_node_5714>(&raw const (*this).regions_),
            ) {
                return map_usize_usize::end_const::<__tree_node_5714>(&raw const (*this).regions_);
            }
            if (*__map_const_iterator::<__tree_const_iterator_85c9>::__Cr_op_arrow_const_d574b(&raw const it)).second
                <= end
            {
                return it;
            }
        } else {
            let it =
                map_usize_usize::__Cr_upper_bound_usize_ref_const_e38b1(&raw const (*this).regions_, &raw const start);
            if __Cr_op_eq_T_T_70eaf::<usize, usize, __tree_node_5714>(
                it,
                map_usize_usize::end_const::<__tree_node_5714>(&raw const (*this).regions_),
            ) {
                return map_usize_usize::end_const::<__tree_node_5714>(&raw const (*this).regions_);
            }
            if (*__map_const_iterator::<__tree_const_iterator_85c9>::__Cr_op_arrow_const_d574b(&raw const it)).second
                < end
            {
                return it;
            }
        }
        map_usize_usize::end_const::<__tree_node_5714>(&raw const (*this).regions_)
    }

    #[inline]
    pub unsafe fn AddRegion(this: *mut Self, mut start: usize, mut end: usize) {
        // Region [start, end) can be combined with an existing region if they
        // overlap.
        loop {
            let it = Self::FindOverlappingRegion(this, start, end, true);
            // If there is no such region, we don't need to merge anything.
            if __Cr_op_eq_T_T_70eaf::<usize, usize, __tree_node_5714>(
                it,
                __map_const_iterator::<__tree_const_iterator_85c9>::__Cr_new_T_d1179(map_usize_usize::end::<
                    __tree_node_5714,
                >(
                    &raw mut (*this).regions_
                )),
            ) {
                break;
            }
            // Otherwise, we found an overlapping region. We remove the old one and
            // add the new region recursively (to handle cases where the new region
            // overlaps multiple existing ones).
            start = start.min(
                (*__map_const_iterator::<__tree_const_iterator_85c9>::__Cr_op_arrow_const_d574b(&raw const it)).second,
            );
            end = end.max(
                (*__map_const_iterator::<__tree_const_iterator_85c9>::__Cr_op_arrow_const_d574b(&raw const it)).first,
            );
            map_usize_usize::erase___map_const_iterator_5da6(&raw mut (*this).regions_, it);
        }
        // Add the new (possibly combined) region.
        map_usize_usize::emplace_usize_ref_usize_ref(&raw mut (*this).regions_, &raw mut end, &raw mut start);
    }

    #[inline]
    pub unsafe fn RemoveFromRegions(this: *mut Self, start: usize, end: usize) -> bool {
        // Check if we have anything that overlaps with [start, end).
        let mut it = Self::FindOverlappingRegion(this, start, end, false);
        if __Cr_op_eq_T_T_70eaf::<usize, usize, __tree_node_5714>(
            it,
            __map_const_iterator::<__tree_const_iterator_85c9>::__Cr_new_T_d1179(map_usize_usize::end::<
                __tree_node_5714,
            >(
                &raw mut (*this).regions_
            )),
        ) {
            return false;
        }
        // We need to update all overlapping regions.
        while __Cr_op_ne_T_T_02a41::<usize, usize, __tree_node_5714>(
            it,
            __map_const_iterator::<__tree_const_iterator_85c9>::__Cr_new_T_d1179(map_usize_usize::end::<
                __tree_node_5714,
            >(
                &raw mut (*this).regions_
            )),
        ) {
            let existing_start =
                (*__map_const_iterator::<__tree_const_iterator_85c9>::__Cr_op_arrow_const_d574b(&raw const it)).second;
            let existing_end =
                (*__map_const_iterator::<__tree_const_iterator_85c9>::__Cr_op_arrow_const_d574b(&raw const it)).first;
            // If we remove the region [start, end) from an existing region
            // [existing_start, existing_end), there can be at most 2 regions left:
            map_usize_usize::erase___map_const_iterator_5da6(&raw mut (*this).regions_, it);
            // The one before {start} is: [existing_start, start)
            if existing_start < start {
                Self::AddRegion(this, existing_start, start);
            }
            // And the one after {end} is: [end, existing_end)
            if end < existing_end {
                Self::AddRegion(this, end, existing_end);
            }
            it = Self::FindOverlappingRegion(this, start, end, false);
        }
        true
    }
}

impl Debug {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).debug_delegate_ = std::ptr::null_mut::<DebugDelegate>();
        (*this).is_active_ = __Cr_atomic_d82f7::<bool, __atomic_base_bool_0>::__Cr_new_T_e4ee5(false);
        (*this).hook_on_function_call_ = false;
        (*this).is_suppressed_ = false;
        (*this).break_disabled_ = false;
        (*this).break_points_active_ = true;
        (*this).break_on_caught_exception_ = false;
        (*this).break_on_uncaught_exception_ = false;
        (*this).side_effect_check_failed_ = false;
        (*this).debug_infos_ = DebugInfoCollection::new(isolate);
        (*this).temporary_objects_ = unique_ptr_TemporaryObjectsTracker::new_157();
        (*this).regexp_match_info_ = Handle::<RegExpMatchInfo>::new();
        (*this).thread_local_ = Debug_ThreadLocal::new();
        (*this).wasm_scripts_with_break_points_ = Handle::<WeakArrayList>::new();
        (*this).script_scope_infos_ = Handle::<EphemeronHashTable>::new();
        (*this).script_to_contexts_ = Handle::<EphemeronHashTable>::new();
        (*this).ignore_side_effects_for_function_template_info_ = Handle::<FunctionTemplateInfo>::new();
        (*this).isolate_ = isolate;
        (*this).isolate_id_ = 0;
        Self::ThreadInit(this);
    }

    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_TemporaryObjectsTracker::__Cr_dtor_0da6e(&raw mut (*this).temporary_objects_);
        DebugInfoCollection::dtor(&raw mut (*this).debug_infos_);
    }

    pub unsafe fn GetScriptScopeInfo(
        this: *mut Self,
        script: DirectHandle<Script>,
    ) -> DirectHandle<DebugScriptScopeInfo> {
        if (*this).script_scope_infos_.base.is_null() {
            return DirectHandle::<DebugScriptScopeInfo>::new();
        }
        let obj = ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::internal_Lookup_DirectHandle_Object_36a37((*this).script_scope_infos_.internal_op_arrow_const_e867b().op_arrow() as *mut ObjectHashTableBase<EphemeronHashTable, EphemeronHashTableShape>, DirectHandle::<Object>::new_T_669::<Script>(script));
        if IsTheHole(obj) {
            return DirectHandle::<DebugScriptScopeInfo>::new();
        }
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<DebugScriptScopeInfo>(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<DebugScriptScopeInfo>(
                obj,
                SourceLocation::CurrentIfDebug(),
            ),
            (*this).isolate_,
        )
    }

    pub unsafe fn SetScriptScopeInfo(
        this: *mut Self,
        script: DirectHandle<Script>,
        info: DirectHandle<DebugScriptScopeInfo>,
    ) {
        let _scope = rt::scoped(HandleScope::new((*this).isolate_));
        let mut table: Handle<EphemeronHashTable> = if (*this).script_scope_infos_.base.is_null() {
            HashTable::<EphemeronHashTable, EphemeronHashTableShape>::internal_New_Isolate_Isolate_ptr_u32_AllocationType_MinimumCapacity__b68e6((*this).isolate_, 16, allocation_type::kYoung, USE_DEFAULT_MINIMUM_CAPACITY)
        } else {
            (*this).script_scope_infos_
        };
        table = ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::internal_Put_Isolate_ptr_Handle_EphemeronHashTable_DirectHan_d4181((*this).isolate_, table, DirectHandle::<Object>::new_T_669::<Script>(script), DirectHandle::<Object>::new_T_669::<DebugScriptScopeInfo>(info));
        if (*this).script_scope_infos_.base.is_null() {
            (*this).script_scope_infos_ = GlobalHandles::internal_Create_T_19_50ebd::<EphemeronHashTable>(
                Isolate::global_handles((*this).isolate_),
                table.internal_op_deref_const_a21ff(),
            );
        } else if table
            .internal_op_deref_const_a21ff()
            .base
            .base
            .op_ne::<1>((*this).script_scope_infos_.internal_op_deref_const_a21ff().base.base)
        {
            GlobalHandles::Destroy((*this).script_scope_infos_.base.location());
            (*this).script_scope_infos_ = GlobalHandles::internal_Create_T_19_50ebd::<EphemeronHashTable>(
                Isolate::global_handles((*this).isolate_),
                table.internal_op_deref_const_a21ff(),
            );
        }
    }

    pub unsafe fn ClearScriptScopeInfos(this: *mut Self) {
        if !(*this).script_scope_infos_.base.is_null() {
            GlobalHandles::Destroy((*this).script_scope_infos_.base.location());
            (*this).script_scope_infos_ = Handle::<EphemeronHashTable>::new();
        }
    }

    pub unsafe fn GetContextScripts(this: *mut Self, context_scripts: *mut map_i32_unordered_set_i32) {
        if (*this).script_to_contexts_.base.is_null() {
            return;
        }
        let mut range_1 = HashTableBase::IterateEntries(
            (*this).script_to_contexts_.internal_op_arrow_const_e867b().op_arrow() as *const HashTableBase,
        );
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let i = InternalIndex::op_deref(&raw mut begin_1);
                let mut key = Tagged_Object::new();
                if !HashTable::<EphemeronHashTable, EphemeronHashTableShape>::internal_ToKey_InternalIndex_Tagged_Object_ptr_e859f::<DirectHandle<Object>, { kEntrySize }, { kElementsStartIndex }>((*this).script_to_contexts_.internal_op_arrow_const_e867b().op_arrow() as *mut HashTable<EphemeronHashTable, EphemeronHashTableShape>, i, &raw mut key) {
                    break 'next;
                }
                let script = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Script>(
                    key,
                    SourceLocation::CurrentIfDebug(),
                );
                if !Script::HasValidSource(script.op_arrow()) {
                    break 'next;
                }
                let contexts = internal_Cast_Tagged_Object_SourceLocation_520_19179::<WeakArrayList>(
                    ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::ValueAt(
                        (*this).script_to_contexts_.internal_op_arrow_const_e867b().op_arrow()
                            as *mut ObjectHashTableBase<EphemeronHashTable, EphemeronHashTableShape>,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                );
                let contexts_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
                    &mut WeakArrayList::length(contexts.op_arrow()),
                );
                for j in 0..contexts_len {
                    let mut heap_object = Tagged_HeapObject::new();
                    if !WeakArrayList::Get(contexts.op_arrow(), j).base.GetHeapObjectIfWeak::<{
                        TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965
                    }>(&raw mut heap_object)
                    {
                        continue;
                    }
                    let debug_context_id = Context::debug_context_id(
                        internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<NativeContext>(
                            heap_object,
                            SourceLocation::CurrentIfDebug(),
                        )
                        .op_arrow() as *const Context,
                    )
                    .base;
                    if !IsSmi_Tagged_Object(debug_context_id) {
                        continue;
                    }
                    let context_id = Smi::ToInt(debug_context_id);
                    if context_id > 0 {
                        unordered_set_i32::__Cr_insert_i32_ref_d5794(
                            map_i32_unordered_set_i32::__Cr_op_index_i32_ref_de511(
                                context_scripts,
                                &raw const context_id,
                            ),
                            &mut Script::id(script.op_arrow()),
                        );
                    }
                }
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn RecordScriptContext(this: *mut Self, script: DirectHandle<Script>) {
        let _scope = rt::scoped(HandleScope::new((*this).isolate_));
        let context =
            DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context((*this).isolate_));
        let mut list = DirectHandle::<WeakArrayList>::new();
        let mut table: Handle<EphemeronHashTable>;
        if (*this).script_to_contexts_.base.is_null() {
            table = HashTable::<EphemeronHashTable, EphemeronHashTableShape>::internal_New_Isolate_Isolate_ptr_u32_AllocationType_MinimumCapacity__b68e6((*this).isolate_, 16, allocation_type::kYoung, USE_DEFAULT_MINIMUM_CAPACITY);
        } else {
            table = (*this).script_to_contexts_;
            let obj = ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::internal_Lookup_DirectHandle_Object_36a37(table.internal_op_arrow_const_e867b().op_arrow() as *mut ObjectHashTableBase<EphemeronHashTable, EphemeronHashTableShape>, DirectHandle::<Object>::new_T_669::<Script>(script));
            if !IsTheHole(obj) {
                list = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<WeakArrayList>(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<WeakArrayList>(
                        obj,
                        SourceLocation::CurrentIfDebug(),
                    ),
                    (*this).isolate_,
                );
            }
        }
        if !list.is_null()
            && WeakArrayList::Contains(
                list.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                Tagged_MaybeObject::internal_new_T_674_249b7::<NativeContext>(MakeWeak::<NativeContext>(
                    context.internal_op_deref_const_6bcd5(),
                )),
            )
        {
            return;
        }
        if list.is_null() {
            list = Factory::NewWeakArrayList(Isolate::factory((*this).isolate_), 1, allocation_type::kOld);
        }
        list = WeakArrayList::Append(
            (*this).isolate_,
            list,
            MaybeObjectDirectHandle::Weak_Tagged_Object(
                Tagged_Object::new_TaggedImpl_1_usize(context.internal_op_deref_const_6bcd5().base.base),
                (*this).isolate_,
            ),
            allocation_type::kOld,
        );
        table = ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::internal_Put_Isolate_ptr_Handle_EphemeronHashTable_DirectHan_d4181((*this).isolate_, table, DirectHandle::<Object>::new_T_669::<Script>(script), DirectHandle::<Object>::new_T_669::<WeakArrayList>(list));
        if (*this).script_to_contexts_.base.is_null() {
            (*this).script_to_contexts_ = GlobalHandles::internal_Create_T_19_50ebd::<EphemeronHashTable>(
                Isolate::global_handles((*this).isolate_),
                table.internal_op_deref_const_a21ff(),
            );
        } else if table
            .internal_op_deref_const_a21ff()
            .base
            .base
            .op_ne::<1>((*this).script_to_contexts_.internal_op_deref_const_a21ff().base.base)
        {
            GlobalHandles::Destroy((*this).script_to_contexts_.base.location());
            (*this).script_to_contexts_ = GlobalHandles::internal_Create_T_19_50ebd::<EphemeronHashTable>(
                Isolate::global_handles((*this).isolate_),
                table.internal_op_deref_const_a21ff(),
            );
        }
    }
}

impl BreakLocation {
    pub unsafe fn FromFrame(debug_info: Handle<DebugInfo>, frame: *mut JavaScriptFrame) -> Self {
        if DebugInfo::CanBreakAtEntry(debug_info.internal_op_arrow_const_e867b().op_arrow()) {
            return Self::new(Debug::kBreakAtEntryPosition, DEBUG_BREAK_AT_ENTRY);
        }
        let summary: FrameSummary_JavaScriptFrameSummary = {
            rt::temp!(t_1, FrameSummary);
            FrameSummary::GetInnermost(t_1.p(), frame as *const CommonFrame);
            *FrameSummary::AsJavaScript(t_1.live())
        };
        let offset = FrameSummary_JavaScriptFrameSummary::code_offset(&raw const summary);
        let abstract_code = DirectHandle::<AbstractCode>::internal_new_T_674_f08ef(
            FrameSummary_JavaScriptFrameSummary::abstract_code(&raw const summary),
        );
        rt::local!(it, BreakIterator);
        BreakIterator::ctor(it, debug_info);
        let _it = rt::guard(it);
        BreakIterator::SkipTo(it, Self::BreakIndexFromCodeOffset(debug_info, abstract_code, offset));
        if BreakIterator::Done(it) {
            return Self::Invalid();
        }
        BreakIterator::GetBreakLocation(it)
    }

    pub unsafe fn IsPausedInJsFunctionEntry(frame: *mut JavaScriptFrame) -> bool {
        rt::local!(summary, FrameSummary);
        FrameSummary::GetInnermost(summary, frame as *const CommonFrame);
        let _summary = rt::guard(summary);
        FrameSummary::code_offset(summary) == kFunctionEntryBytecodeOffset
    }
}

impl Debug {
    pub unsafe fn CheckBreakPointsForLocations(
        this: *mut Self,
        debug_info: Handle<DebugInfo>,
        break_locations: *mut __Cr_vector_BreakLocation_dc3ae,
        has_break_points: *mut bool,
    ) -> MaybeDirectHandle<FixedArray> {
        let break_points_hit = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>,
                DebugInfo::GetBreakPointCount(debug_info.internal_op_arrow_const_e867b().op_arrow(), (*this).isolate_),
                allocation_type::kYoung,
                AllocationHint::new(),
            ),
        );
        let mut break_points_hit_count: u32 = 0;
        let mut has_break_points_at_all = false;
        let mut i: usize = 0;
        while i < __Cr_vector_BreakLocation_dc3ae::size(break_locations) {
            let mut location_has_break_points = false;
            let check_result = MaybeDirectHandle::<FixedArray>::internal_new_T_271_1b3f5(Self::CheckBreakPoints(
                this,
                debug_info,
                __Cr_vector_BreakLocation_dc3ae::op_index(break_locations, i),
                &raw mut location_has_break_points,
            ));
            has_break_points_at_all |= location_has_break_points;
            if !check_result.is_null() {
                let break_points_current_hit = check_result.ToHandleChecked();
                let num_objects =
                    *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                        break_points_current_hit.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const FixedArrayBase,
                    ));
                for j in 0..num_objects {
                    TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                        break_points_hit.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *mut TaggedArrayBase_FixedArray_Object,
                        break_points_hit_count,
                        TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                            break_points_current_hit.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                as *const TaggedArrayBase_FixedArray_Object,
                            j,
                        ),
                        kDefaultMode,
                    );
                    break_points_hit_count = break_points_hit_count.wrapping_add(1);
                }
            }
            i = i.wrapping_add(1);
        }
        *has_break_points = has_break_points_at_all;
        if break_points_hit_count == 0 {
            return MaybeDirectHandle::<FixedArray>::new();
        }
        FixedArray::RightTrim(
            break_points_hit.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            (*this).isolate_,
            break_points_hit_count,
        );
        MaybeDirectHandle::<FixedArray>::new_T_259::<FixedArray>(break_points_hit)
    }
}

impl BreakLocation {
    pub unsafe fn AllAtCurrentStatement(
        debug_info: Handle<DebugInfo>,
        frame: *mut JavaScriptFrame,
        result_out: *mut __Cr_vector_BreakLocation_dc3ae,
    ) {
        let summary: FrameSummary_JavaScriptFrameSummary = {
            rt::temp!(t_1, FrameSummary);
            FrameSummary::GetInnermost(t_1.p(), frame as *const CommonFrame);
            *FrameSummary::AsJavaScript(t_1.live())
        };
        let mut offset = FrameSummary_JavaScriptFrameSummary::code_offset(&raw const summary);
        let abstract_code = DirectHandle::<AbstractCode>::internal_new_T_674_f08ef(
            FrameSummary_JavaScriptFrameSummary::abstract_code(&raw const summary),
        );
        if IsCode_Tagged_HeapObject(abstract_code.internal_op_deref_const_6bcd5().base) {
            offset = offset.wrapping_sub(1);
        }
        let statement_position: i32 = {
            rt::local!(it, BreakIterator);
            BreakIterator::ctor(it, debug_info);
            let _it = rt::guard(it);
            BreakIterator::SkipTo(it, Self::BreakIndexFromCodeOffset(debug_info, abstract_code, offset));
            BreakIterator::statement_position(it)
        };
        {
            rt::local!(it, BreakIterator);
            BreakIterator::ctor(it, debug_info);
            let _it_2 = rt::guard(it);
            while !BreakIterator::Done(it) {
                if BreakIterator::statement_position(it) == statement_position {
                    __Cr_vector_BreakLocation_dc3ae::__Cr_push_back_T_6da8b(
                        result_out,
                        &mut BreakIterator::GetBreakLocation(it),
                    );
                }
                BreakIterator::Next(it);
            }
        }
    }

    pub unsafe fn GetGeneratorObjectForSuspendedFrame(
        this: *const Self,
        frame: *mut JavaScriptFrame,
    ) -> internal_Tagged_c3d49<JSGeneratorObject, Tagged_HeapObject> {
        let _cmp = CmpGEImpl_i32_i32((*this).generator_obj_reg_index_, 0);
        rt::check!(_cmp, V8_Fatal, c"generator_obj_reg_index_ >= 0");
        let generator_obj = UnoptimizedJSFrame::ReadInterpreterRegister(
            UnoptimizedJSFrame::internal_cast_StackFrame_ptr_dbdd3(frame as *mut StackFrame),
            (*this).generator_obj_reg_index_,
        );
        CheckedCast_JSGeneratorObject_Object_Tagged(generator_obj, SourceLocation::CurrentIfDebug())
    }

    pub unsafe fn BreakIndexFromCodeOffset(
        debug_info: Handle<DebugInfo>,
        abstract_code: DirectHandle<AbstractCode>,
        offset: i32,
    ) -> i32 {
        // Run through all break points to locate the one closest to the address.
        let mut closest_break: i32 = 0;
        let mut distance = kMaxInt;
        {
            rt::local!(it, BreakIterator);
            BreakIterator::ctor(it, debug_info);
            let _it = rt::guard(it);
            while !BreakIterator::Done(it) {
                // Check if this break point is closer that what was previously found.
                if BreakIterator::code_offset(it) <= offset
                    && offset.wrapping_sub(BreakIterator::code_offset(it)) < distance
                {
                    closest_break = BreakIterator::break_index(it);
                    distance = offset.wrapping_sub(BreakIterator::code_offset(it));
                    // Check whether we can't get any closer.
                    if distance == 0 {
                        break;
                    }
                }
                BreakIterator::Next(it);
            }
        }
        closest_break
    }

    pub unsafe fn HasBreakPoint(this: *const Self, isolate: *mut Isolate, debug_info: Handle<DebugInfo>) -> bool {
        // First check whether there is a break point with the same source position.
        if !DebugInfo::HasBreakInfo(debug_info.internal_op_arrow_const_e867b().op_arrow())
            || !DebugInfo::HasBreakPoint(
                debug_info.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                (*this).position_,
            )
        {
            return false;
        }
        if DebugInfo::CanBreakAtEntry(debug_info.internal_op_arrow_const_e867b().op_arrow()) {
            DebugInfo::BreakAtEntry(debug_info.internal_op_arrow_const_e867b().op_arrow())
        } else {
            // Then check whether a break point at that source position would have
            // the same code offset. Otherwise it's just a break location that we can
            // step to, but not actually a location where we can put a break point.
            rt::local!(it, BreakIterator);
            BreakIterator::ctor(it, debug_info);
            let _it = rt::guard(it);
            BreakIterator::SkipToPosition(it, (*this).position_);
            if BreakIterator::Done(it) {
                return false;
            }
            BreakIterator::code_offset(it) == (*this).code_offset_
        }
    }

    pub unsafe fn type_(this: *const Self) -> BreakLocationType {
        match (*this).type_ {
            DEBUGGER_STATEMENT => kDebuggerStatementBreakLocation,
            DEBUG_BREAK_SLOT_AT_CALL => kCallBreakLocation,
            DEBUG_BREAK_SLOT_AT_RETURN => kReturnBreakLocation,
            // Externally, suspend breaks should look like normal breaks.
            _ => kCommonBreakLocation,
        }
    }
}

impl BreakIterator {
    pub unsafe fn ctor(this: *mut Self, debug_info: Handle<DebugInfo>) {
        (*this).debug_info_ = debug_info;
        (*this).break_index_ = -1;
        _ = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        SourcePositionTableIterator::ctor_Tagged_TrustedByteArray(
            &raw mut (*this).source_position_iterator_,
            BytecodeArray::SourcePositionTable(
                DebugInfo::DebugBytecodeArray(
                    debug_info.internal_op_arrow_const_e867b().op_arrow(),
                    Isolate::Current(),
                )
                .op_arrow(),
            ),
            SourcePositionTableIterator::kJavaScriptOnly,
            SourcePositionTableIterator::kSkipFunctionEntry,
        );
        BytecodeArrayIterator::ctor_Tagged_BytecodeArray(
            &raw mut (*this).bytecode_iterator_,
            DebugInfo::OriginalBytecodeArray(debug_info.internal_op_arrow_const_e867b().op_arrow(), Isolate::Current()),
            0,
            this as *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            BytecodeArray::length(
                DebugInfo::DebugBytecodeArray(
                    debug_info.internal_op_arrow_const_e867b().op_arrow(),
                    Isolate::Current(),
                )
                .op_arrow(),
            ),
            BytecodeArray::length(
                DebugInfo::OriginalBytecodeArray(
                    debug_info.internal_op_arrow_const_e867b().op_arrow(),
                    Isolate::Current(),
                )
                .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"debug_info->DebugBytecodeArray(Isolate::Current())->length() == debug_info->OriginalBytecodeArray(Isolate::Current())->length()");
        (*this).position_ = SharedFunctionInfo::StartPosition(
            DebugInfo::shared(debug_info.internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        );
        (*this).statement_position_ = (*this).position_;
        if !Self::Done(this) {
            Self::Next(this);
        }
    }

    pub unsafe fn BreakIndexFromPosition(this: *mut Self, source_position: i32) -> i32 {
        while !Self::Done(this) {
            'next: {
                if Self::GetDebugBreakType(this) == DEBUG_BREAK_SLOT_AT_SUSPEND {
                    break 'next;
                }
                if source_position <= Self::position(this) {
                    let first_break = Self::break_index(this);
                    while !Self::Done(this) {
                        'next2: {
                            if Self::GetDebugBreakType(this) == DEBUG_BREAK_SLOT_AT_SUSPEND {
                                break 'next2;
                            }
                            if source_position == Self::position(this) {
                                return Self::break_index(this);
                            }
                        }
                        Self::Next(this);
                    }
                    return first_break;
                }
            }
            Self::Next(this);
        }
        Self::break_index(this)
    }

    pub unsafe fn Next(this: *mut Self) {
        let mut first = (*this).break_index_ == -1;
        while !Self::Done(this) {
            if !first {
                SourcePositionTableIterator::Advance(&raw mut (*this).source_position_iterator_);
            }
            first = false;
            if Self::Done(this) {
                return;
            }
            if !SourcePositionTableIterator::is_breakable(&raw const (*this).source_position_iterator_) {
                continue;
            }
            (*this).position_ =
                SourcePositionTableIterator::source_position(&raw const (*this).source_position_iterator_)
                    .ScriptOffset();
            if SourcePositionTableIterator::is_statement(&raw const (*this).source_position_iterator_) {
                (*this).statement_position_ = (*this).position_;
            }
            while !BytecodeArrayIterator::done(&raw const (*this).bytecode_iterator_)
                && BytecodeArrayIterator::current_offset(&raw const (*this).bytecode_iterator_)
                    < Self::code_offset(this)
            {
                BytecodeArrayIterator::Advance(&raw mut (*this).bytecode_iterator_);
            }
            rt::check!(
                !BytecodeArrayIterator::done(&raw const (*this).bytecode_iterator_),
                V8_Fatal,
                c"!bytecode_iterator_.done()"
            );
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                BytecodeArrayIterator::current_offset(&raw const (*this).bytecode_iterator_),
                Self::code_offset(this),
            );
            rt::check!(_cmp, V8_Fatal, c"bytecode_iterator_.current_offset() == code_offset()");
            let type_ = Self::GetDebugBreakType(this);
            if type_ != NOT_DEBUG_BREAK {
                break;
            }
        }
        (*this).break_index_ = (*this).break_index_.wrapping_add(1);
    }

    pub unsafe fn GetDebugBreakType(this: *mut Self) -> DebugBreakType {
        let bytecode = BytecodeArrayIterator::current_bytecode(&raw const (*this).bytecode_iterator_);
        if bytecode == bytecode::kDebugger {
            DEBUGGER_STATEMENT
        } else if bytecode == bytecode::kReturn {
            DEBUG_BREAK_SLOT_AT_RETURN
        } else if bytecode == bytecode::kSuspendGenerator {
            // SuspendGenerator should always only carry an expression position that
            // is used in stack trace construction, but should never be a breakable
            // position reported to the debugger front-end.
            DEBUG_BREAK_SLOT_AT_SUSPEND
        } else if Bytecodes::IsCallOrConstruct(bytecode) {
            DEBUG_BREAK_SLOT_AT_CALL
        } else if SourcePositionTableIterator::is_statement(&raw const (*this).source_position_iterator_) {
            DEBUG_BREAK_SLOT
        } else {
            NOT_DEBUG_BREAK
        }
    }

    pub unsafe fn SkipToPosition(this: *mut Self, position: i32) {
        rt::local!(it, Self);
        Self::ctor(it, (*this).debug_info_);
        let _it = rt::guard(it);
        Self::SkipTo(this, Self::BreakIndexFromPosition(it, position));
    }

    pub unsafe fn SetDebugBreak(this: *mut Self) {
        let isolate = Isolate::Current();
        {
            rt::temp!(t_1, BytecodeArrayIterator);
            BytecodeArrayIterator::ctor_Tagged_BytecodeArray(
                t_1.p(),
                DebugInfo::DebugBytecodeArray((*this).debug_info_.internal_op_arrow_const_e867b().op_arrow(), isolate),
                Self::code_offset(this),
                this as *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
            );
            BytecodeArrayIterator::ApplyDebugBreak(t_1.live());
        }
    }

    pub unsafe fn ClearDebugBreak(this: *mut Self) {
        let isolate = Isolate::Current();
        let bytecode_array =
            DebugInfo::DebugBytecodeArray((*this).debug_info_.internal_op_arrow_const_e867b().op_arrow(), isolate);
        let original =
            DebugInfo::OriginalBytecodeArray((*this).debug_info_.internal_op_arrow_const_e867b().op_arrow(), isolate);
        BytecodeArray::set(
            bytecode_array.op_arrow(),
            Self::code_offset(this),
            BytecodeArray::get(original.op_arrow(), Self::code_offset(this)),
        );
    }

    pub unsafe fn GetBreakLocation(this: *mut Self) -> BreakLocation {
        let isolate = Isolate::Current();
        let code = Handle::<AbstractCode>::internal_new_T_Isolate_ptr_8d6f3(
            internal_Cast_T_SourceLocation_520_d1ea1::<BytecodeArray, AbstractCode>(
                DebugInfo::DebugBytecodeArray((*this).debug_info_.internal_op_arrow_const_e867b().op_arrow(), isolate),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let type_ = Self::GetDebugBreakType(this);
        let mut generator_object_reg_index: i32 = -1;
        let mut generator_suspend_id: i32 = -1;
        if type_ == DEBUG_BREAK_SLOT_AT_SUSPEND {
            // For suspend break, we'll need the generator object to be able to step
            // over the suspend as if it didn't return. We get the interpreter register
            // index that holds the generator object by reading it directly off the
            // bytecode array, and we'll read the actual generator object off the
            // interpreter stack frame in GetGeneratorObjectForSuspendedFrame.
            let generator_obj_reg = BytecodeArrayIterator::GetRegisterOperand(&raw const (*this).bytecode_iterator_, 0);
            generator_object_reg_index = generator_obj_reg.index();
            // Also memorize the suspend ID, to be able to decide whether
            // we are paused on the implicit initial yield later.
            generator_suspend_id =
                BytecodeArrayIterator::GetUnsignedImmediateOperand(&raw const (*this).bytecode_iterator_, 3) as i32;
        }
        BreakLocation::new_Handle_AbstractCode(
            code,
            type_,
            Self::code_offset(this),
            (*this).position_,
            generator_object_reg_index,
            generator_suspend_id,
        )
    }
}

impl Debug {
    /// Threading support.
    pub unsafe fn ThreadInit(this: *mut Self) {
        (*this).thread_local_.break_frame_id_ = NO_ID;
        (*this).thread_local_.last_step_action_ = StepNone;
        (*this).thread_local_.last_statement_position_ = kNoSourcePosition;
        (*this).thread_local_.last_bytecode_offset_ = kFunctionEntryBytecodeOffset;
        (*this).thread_local_.last_frame_count_ = -1;
        (*this).thread_local_.fast_forward_to_return_ = false;
        (*this).thread_local_.step_over_enters_functions_ = false;
        Tagged_Object::op_assign(&raw mut (*this).thread_local_.ignore_step_into_function_, Smi::zero().base);
        (*this).thread_local_.target_frame_count_ = -1;
        Tagged_Object::op_assign(&raw mut (*this).thread_local_.return_value_, Smi::zero().base);
        (*this).thread_local_.last_breakpoint_id_ = 0;
        Self::clear_restart_frame(this);
        Self::clear_suspended_generator(this);
        Relaxed_Store_isize(&raw mut (*this).thread_local_.current_debug_scope_, 0);
        (*this).thread_local_.break_on_next_function_call_ = false;
        (*this).thread_local_.scheduled_break_on_next_function_call_ = EnumSet::<u8, i32>::base_new_a428f();
        Self::UpdateHookOnFunctionCall(this);
        Tagged_Object::op_assign(&raw mut (*this).thread_local_.muted_function_, Smi::zero().base);
        (*this).thread_local_.muted_position_ = -1;
    }

    /// Threading support.
    pub unsafe fn ArchiveDebug(this: *mut Self, storage: *mut i8) -> *mut i8 {
        MemCopy(
            storage as *mut rt::c_void,
            &raw mut (*this).thread_local_ as *const rt::c_void,
            Self::ArchiveSpacePerThread() as usize,
        );
        storage.offset(Self::ArchiveSpacePerThread() as isize)
    }

    pub unsafe fn RestoreDebug(this: *mut Self, storage: *mut i8) -> *mut i8 {
        MemCopy(
            &raw mut (*this).thread_local_ as *mut rt::c_void,
            storage as *const rt::c_void,
            Self::ArchiveSpacePerThread() as usize,
        );
        // Enter the isolate.
        let _isolate_scope =
            rt::scoped(Isolate_Scope::new((*this).isolate_ as *mut crate::include::v8_isolate::Isolate));
        // Enter the debugger.
        rt::local!(debug_scope, DebugScope);
        DebugScope::ctor(debug_scope, this);
        let _debug_scope = rt::guard(debug_scope);
        // Clear any one-shot breakpoints that may have been set by the other
        // thread, and reapply breakpoints for this thread.
        Self::ClearOneShot(this);
        if (*this).thread_local_.last_step_action_ != StepNone {
            let mut current_frame_count = Self::CurrentFrameCount(this);
            let target_frame_count = (*this).thread_local_.target_frame_count_;
            rt::local!(frames_it, DebuggableStackFrameIterator);
            DebuggableStackFrameIterator::ctor(frames_it, (*this).isolate_);
            while current_frame_count > target_frame_count {
                current_frame_count =
                    current_frame_count.wrapping_sub(DebuggableStackFrameIterator::FrameFunctionCount(frames_it));
                DebuggableStackFrameIterator::Advance(frames_it);
            }
            // Set frame to what it was at Step break
            (*this).thread_local_.break_frame_id_ =
                StackFrame::id(DebuggableStackFrameIterator::frame(frames_it) as *const StackFrame);
            // Reset the previous step action for this thread.
            Self::PrepareStep(this, (*this).thread_local_.last_step_action_);
        }
        storage.offset(Self::ArchiveSpacePerThread() as isize)
    }

    pub unsafe fn ArchiveSpacePerThread() -> i32 { size_of::<Debug_ThreadLocal>() as i32 }

    pub unsafe fn Iterate(this: *mut Self, v: *mut RootVisitor) {
        Self::Iterate_ThreadLocal_ptr(v, &raw mut (*this).thread_local_);
    }

    pub unsafe fn Iterate_i8_ptr(v: *mut RootVisitor, thread_storage: *mut i8) -> *mut i8 {
        let thread_local_data = thread_storage as *mut Debug_ThreadLocal;
        Self::Iterate_ThreadLocal_ptr(v, thread_local_data);
        thread_storage.offset(Self::ArchiveSpacePerThread() as isize)
    }

    pub unsafe fn Iterate_ThreadLocal_ptr(v: *mut RootVisitor, thread_local_data: *mut Debug_ThreadLocal) {
        ((**(v as *const *const RootVisitor_vtable)).VisitRootPointer)(
            v,
            root::kDebug,
            std::ptr::null::<i8>(),
            rt::same_bytes(FullObjectSlot::new_TaggedImpl_1_usize_ptr(
                &raw mut (*thread_local_data).return_value_ as *mut TaggedImpl<1, usize>,
            )),
        );
        ((**(v as *const *const RootVisitor_vtable)).VisitRootPointer)(
            v,
            root::kDebug,
            std::ptr::null::<i8>(),
            rt::same_bytes(FullObjectSlot::new_TaggedImpl_1_usize_ptr(
                &raw mut (*thread_local_data).suspended_generator_ as *mut TaggedImpl<1, usize>,
            )),
        );
        ((**(v as *const *const RootVisitor_vtable)).VisitRootPointer)(
            v,
            root::kDebug,
            std::ptr::null::<i8>(),
            rt::same_bytes(FullObjectSlot::new_TaggedImpl_1_usize_ptr(
                &raw mut (*thread_local_data).ignore_step_into_function_ as *mut TaggedImpl<1, usize>,
            )),
        );
        ((**(v as *const *const RootVisitor_vtable)).VisitRootPointer)(
            v,
            root::kDebug,
            std::ptr::null::<i8>(),
            rt::same_bytes(FullObjectSlot::new_TaggedImpl_1_usize_ptr(
                &raw mut (*thread_local_data).muted_function_ as *mut TaggedImpl<1, usize>,
            )),
        );
    }
}

impl DebugInfoCollection {
    pub unsafe fn Insert(
        this: *mut Self,
        sfi: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
        debug_info: internal_Tagged_c3d49<DebugInfo, Tagged_HeapObject>,
    ) {
        let _mutex_guard = rt::scoped(LockGuard::<Mutex>::new(Isolate::shared_function_info_access((*this).isolate_)));
        let mut location = GlobalHandles::internal_Create_T_19_d469b::<DebugInfo>(
            Isolate::global_handles((*this).isolate_),
            debug_info,
        )
        .base
        .location();
        vector_usize_ptr::__Cr_push_back_T_7444b(&raw mut (*this).list_, location);
        let mut parts = unordered_map_u32_usize_ptr::emplace_i32_usize_ptr_ref(
            &raw mut (*this).map_,
            &mut SharedFunctionInfo::unique_id(sfi.op_arrow()),
            &raw mut location,
        );
        let inserted =
            __Cr_get_T_610_04e97::<__hash_map_iterator<__hash_iterator<*mut __hash_node_4e92>>, bool>(&raw mut parts);
        rt::check!(*inserted, V8_Fatal, c"inserted");
    }

    pub unsafe fn Contains(
        this: *const Self,
        sfi: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    ) -> bool {
        let it = unordered_map_u32_usize_ptr::__Cr_find_u32_ref_const_0d91d(
            &raw const (*this).map_,
            &(SharedFunctionInfo::unique_id(sfi.op_arrow()) as u32),
        );
        if __Cr_op_eq_T_T_7a4cb::<u32, *mut usize>(it, unordered_map_u32_usize_ptr::end_const(&raw const (*this).map_))
        {
            return false;
        }
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<SharedFunctionInfo, SharedFunctionInfo>(
            DebugInfo::shared(
                internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb::<DebugInfo>(
                    Tagged_Object::new_usize(*(*it.op_arrow()).second),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            ),
            sfi,
        );
        rt::check!(_cmp, V8_Fatal, c"TrustedCast<DebugInfo>(Tagged<Object>(*it->second))->shared() == sfi");
        true
    }

    pub unsafe fn Find(
        this: *const Self,
        sfi: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    ) -> optional_Tagged_DebugInfo {
        let it = unordered_map_u32_usize_ptr::__Cr_find_u32_ref_const_0d91d(
            &raw const (*this).map_,
            &(SharedFunctionInfo::unique_id(sfi.op_arrow()) as u32),
        );
        if __Cr_op_eq_T_T_7a4cb::<u32, *mut usize>(it, unordered_map_u32_usize_ptr::end_const(&raw const (*this).map_))
        {
            return optional_Tagged_DebugInfo::__Cr_new_0c043();
        }
        let di = internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb::<DebugInfo>(
            Tagged_Object::new_usize(*(*it.op_arrow()).second),
            SourceLocation::CurrentIfDebug(),
        );
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<SharedFunctionInfo, SharedFunctionInfo>(
            DebugInfo::shared(di.op_arrow()),
            sfi,
        );
        rt::check!(_cmp, V8_Fatal, c"di->shared() == sfi");
        optional_Tagged_DebugInfo::__Cr_new_T_389_124fd(di)
    }

    pub unsafe fn DeleteSlow(this: *mut Self, sfi: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>) {
        let mut it = DebugInfoCollection_Iterator_::new(this);
        while it.HasNext() {
            'next: {
                let debug_info = it.Next();
                if DebugInfo::shared(debug_info.op_arrow()).base.base.op_ne::<1>(sfi.base.base) {
                    break 'next;
                }
                DebugInfoCollection_Iterator_::DeleteNext(&raw mut it);
                return;
            }
            DebugInfoCollection_Iterator_::Advance(&raw mut it);
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn EntryAsDebugInfo(
        this: *const Self,
        index: usize,
    ) -> internal_Tagged_c3d49<DebugInfo, Tagged_HeapObject> {
        internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb::<DebugInfo>(
            Tagged_Object::new_usize(**vector_usize_ptr::op_index_const(&raw const (*this).list_, index)),
            SourceLocation::CurrentIfDebug(),
        )
    }

    pub unsafe fn DeleteIndex(this: *mut Self, index: usize) {
        let _mutex_guard = rt::scoped(LockGuard::<Mutex>::new(Isolate::shared_function_info_access((*this).isolate_)));
        let debug_info = Self::EntryAsDebugInfo(this, index);
        let sfi = DebugInfo::shared(debug_info.op_arrow());
        let it = unordered_map_u32_usize_ptr::__Cr_find_u32_ref_a6db5(
            &raw mut (*this).map_,
            &(SharedFunctionInfo::unique_id(sfi.op_arrow()) as u32),
        );
        rt::check!(
            !__Cr_op_eq_T_T_95895::<u32, *mut usize>(it, unordered_map_u32_usize_ptr::end(&raw mut (*this).map_)),
            V8_Fatal,
            c"it != map_.end()"
        );
        let location = (*it.op_arrow()).second;
        let _cmp =
            base_CmpEQImpl_T_T_424_ff5e1::<usize>(location, *vector_usize_ptr::op_index(&raw mut (*this).list_, index));
        rt::check!(_cmp, V8_Fatal, c"location == list_[index]");
        unordered_map_u32_usize_ptr::__Cr_erase_T_d10a5(&raw mut (*this).map_, it);
        *vector_usize_ptr::op_index(&raw mut (*this).list_, index) = *vector_usize_ptr::back(&raw mut (*this).list_);
        vector_usize_ptr::__Cr_pop_back_a6347(&raw mut (*this).list_);
        GlobalHandles::Destroy(location);
    }
}

impl Debug {
    pub unsafe fn Unload(this: *mut Self) {
        Self::ClearAllBreakPoints(this);
        Self::ClearStepping(this);
        Self::RemoveAllCoverageInfos(this);
        Self::ClearAllDebuggerHints(this);
        Self::ClearScriptScopeInfos(this);
        (*this).debug_delegate_ = std::ptr::null_mut::<DebugDelegate>();
    }

    pub unsafe fn OnInstrumentationBreak(this: *mut Self) -> DebugDelegate_ActionAfterInstrumentation {
        if (*this).debug_delegate_.is_null() {
            return debug_delegate_action_after_instrumentation::kPauseIfBreakpointsHit;
        }
        let _scope = rt::scoped(HandleScope::new((*this).isolate_));
        let _no_recursive_break = rt::scoped(DisableBreak::new(this, true));
        ((**((*this).debug_delegate_ as *const *const DebugDelegate_vtable)).BreakOnInstrumentation)(
            (*this).debug_delegate_,
            rt::same_bytes(Utils::ToLocal_Handle_NativeContext(Isolate::native_context((*this).isolate_))),
            Self::kInstrumentationId,
        )
    }

    /// The break target may not be the top-most frame, since we may be
    /// breaking before entering a function that cannot contain break points.
    pub unsafe fn Break(this: *mut Self, frame: *mut JavaScriptFrame, break_target: DirectHandle<JSFunction>) {
        // Just continue if breaks are disabled or debugger cannot be loaded.
        if Self::break_disabled(this) || Self::IsRestartFrameScheduled(this) {
            return;
        }
        // Enter the debugger.
        rt::local!(debug_scope, DebugScope);
        DebugScope::ctor(debug_scope, this);
        let _debug_scope = rt::guard(debug_scope);
        let _no_recursive_break = rt::scoped(DisableBreak::new(this, true));
        let shared = Handle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_8d6f3(
            JSFunction::shared(break_target.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            (*this).isolate_,
        );
        if !Self::EnsureBreakInfo(this, shared) {
            return;
        }
        let debug_info = Handle::<DebugInfo>::internal_new_T_Isolate_ptr_8d6f3(
            *optional_Tagged_DebugInfo::__Cr_value_35947(&mut Self::TryGetDebugInfo(
                this,
                shared.internal_op_deref_const_a21ff(),
            )),
            (*this).isolate_,
        );
        if !DebugInfo::CanBreakAtEntry(debug_info.internal_op_arrow_const_e867b().op_arrow()) {
            rt::check!(
                StackFrame::is_unoptimized_js(frame as *const StackFrame),
                V8_Fatal,
                c"frame->is_unoptimized_js()"
            );
            let active_bytecode = SharedFunctionInfo::GetActiveBytecodeArray(
                shared.internal_op_arrow_const_e867b().op_arrow(),
                (*this).isolate_,
            );
            let frame_bytecode = UnoptimizedJSFrame::GetBytecodeArray(
                UnoptimizedJSFrame::internal_cast_StackFrame_ptr_dbdd3(frame as *mut StackFrame),
            );
            let _cmp = base_CmpEQImpl_T_T_424_f7a63::<BytecodeArray, BytecodeArray>(active_bytecode, frame_bytecode);
            rt::check!(_cmp, V8_Fatal, c"active_bytecode == frame_bytecode");
        }
        Self::PrepareFunctionForDebugExecution(
            this,
            DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared),
        );
        if DebugInfo::CanBreakAtEntry(debug_info.internal_op_arrow_const_e867b().op_arrow()) {
            rt::check!(
                DebugInfo::BreakAtEntry(debug_info.internal_op_arrow_const_e867b().op_arrow()),
                V8_Fatal,
                c"debug_info->BreakAtEntry()"
            );
        } else {
            rt::check!(
                DebugInfo::HasInstrumentedBytecodeArray(debug_info.internal_op_arrow_const_e867b().op_arrow()),
                V8_Fatal,
                c"debug_info->HasInstrumentedBytecodeArray()"
            );
            let debug_bytecode =
                DebugInfo::DebugBytecodeArray(debug_info.internal_op_arrow_const_e867b().op_arrow(), (*this).isolate_);
            let frame_bytecode = UnoptimizedJSFrame::GetBytecodeArray(
                UnoptimizedJSFrame::internal_cast_StackFrame_ptr_dbdd3(frame as *mut StackFrame),
            );
            let _cmp = base_CmpEQImpl_T_T_424_f7a63::<BytecodeArray, BytecodeArray>(debug_bytecode, frame_bytecode);
            rt::check!(_cmp, V8_Fatal, c"debug_bytecode == frame_bytecode");
        }
        // Find the break location where execution has stopped.
        let mut location = BreakLocation::FromFrame(debug_info, frame);
        let hitInstrumentationBreak = Self::IsBreakOnInstrumentation(this, debug_info, &raw const location);
        let mut shouldPauseAfterInstrumentation = false;
        if hitInstrumentationBreak {
            let action = Self::OnInstrumentationBreak(this);
            if Self::has_scheduled_restart_frame(this) {
                return;
            }
            match action {
                debug_delegate_action_after_instrumentation::kPause => {
                    shouldPauseAfterInstrumentation = true;
                }
                debug_delegate_action_after_instrumentation::kPauseIfBreakpointsHit => {
                    shouldPauseAfterInstrumentation = false;
                }
                debug_delegate_action_after_instrumentation::kContinue => return,
                _ => {}
            }
        }
        // Find actual break points, if any, and trigger debug break event.
        Self::ClearMutedLocation(this);
        let mut has_break_points = false;
        let scheduled_break = Self::scheduled_break_on_function_call(this) || shouldPauseAfterInstrumentation;
        let break_points_hit = Self::CheckBreakPoints(this, debug_info, &raw mut location, &raw mut has_break_points);
        if !break_points_hit.base.is_null() || Self::break_on_next_function_call(this) || scheduled_break {
            let lastStepAction = Self::last_step_action(this);
            let mut break_reasons = (*this).thread_local_.scheduled_break_on_next_function_call_;
            if shouldPauseAfterInstrumentation {
                EnumSet::<u8, i32>::base_Add_T_7c411(&raw mut break_reasons, break_reason::kScheduled);
            }
            // If it's a debugger statement, add the reason and then mute the location
            // so we don't stop a second time.
            let is_debugger_statement = BreakLocation::IsDebuggerStatement(&raw const location);
            if is_debugger_statement {
                EnumSet::<u8, i32>::base_Add_T_7c411(&raw mut break_reasons, break_reason::kDebuggerStatement);
            }
            // Clear all current stepping setup.
            Self::ClearStepping(this);
            // Notify the debug event listeners.
            Self::OnDebugBreak(
                this,
                DirectHandle::<FixedArray>::internal_new_T_674_f08ef(if !break_points_hit.base.is_null() {
                    break_points_hit.ToHandleChecked()
                } else {
                    FactoryBase::<Factory>::internal_empty_fixed_array_fccb0(
                        Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
                    )
                }),
                lastStepAction,
                break_reasons,
            );
            if is_debugger_statement {
                // Don't pause here a second time
                Self::SetMutedLocation(
                    this,
                    DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared),
                    &raw const location,
                );
            }
            return;
        }
        // Debug break at function entry, do not worry about stepping.
        if BreakLocation::IsDebugBreakAtEntry(&raw const location) {
            return;
        }
        // No break point. Check for stepping.
        let step_action = Self::last_step_action(this);
        let current_frame_count = Self::CurrentFrameCount(this);
        let target_frame_count = (*this).thread_local_.target_frame_count_;
        let last_frame_count = (*this).thread_local_.last_frame_count_;
        // StepOut at not return position was requested and return break locations
        // were flooded with one shots.
        if (*this).thread_local_.fast_forward_to_return_ {
            // We might hit an instrumentation breakpoint before running into a
            // return/suspend location.
            // We have to ignore recursive calls to function.
            if current_frame_count > target_frame_count {
                return;
            }
            Self::ClearStepping(this);
            Self::PrepareStep(this, StepOut);
            return;
        }
        let mut step_break = false;
        match step_action {
            StepNone => {
                if has_break_points {
                    Self::SetMutedLocation(
                        this,
                        DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared),
                        &raw const location,
                    );
                }
                return;
            }
            StepOut => {
                // StepOut should not break in a deeper frame than target frame.
                if current_frame_count > target_frame_count {
                    return;
                }
                step_break = true;
            }
            StepOver | StepInto => {
                if step_action == StepOver {
                    // StepOver should not break in a deeper frame than target frame, unless
                    // the function was entered (see PrepareStepIn).
                    if current_frame_count > target_frame_count
                        && !(Self::step_over_enters_functions(this)
                            && Self::ShouldEnterFunction(
                                this,
                                DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared),
                            ))
                    {
                        return;
                    }
                }
                // StepInto and StepOver should enter "generator stepping" mode, except
                // for the implicit initial yield in generators, where it should simply
                // step out of the generator function.
                if BreakLocation::IsSuspend(&raw const location) {
                    Self::ClearStepping(this);
                    if !IsGeneratorFunction(SharedFunctionInfo::kind(shared.internal_op_arrow_const_e867b().op_arrow()))
                        || BreakLocation::generator_suspend_id(&raw mut location) > 0
                    {
                        Tagged_Object::op_assign(
                            &raw mut (*this).thread_local_.suspended_generator_,
                            BreakLocation::GetGeneratorObjectForSuspendedFrame(&raw const location, frame).base.base,
                        );
                    } else {
                        Self::PrepareStep(this, StepOut);
                    }
                    return;
                }
                rt::local!(summary, FrameSummary);
                FrameSummary::GetInnermost(summary, frame as *const CommonFrame);
                let _summary = rt::guard(summary);
                let frame_or_statement_changed = current_frame_count != last_frame_count
                    || (*this).thread_local_.last_statement_position_ != FrameSummary::SourceStatementPosition(summary);
                // If we stayed on the same frame and reached the same bytecode offset
                // since the last step, we are in a loop and should pause. Otherwise
                // we keep "stepping" through the loop without ever actually pausing.
                let potential_single_statement_loop = current_frame_count == last_frame_count
                    && (*this).thread_local_.last_bytecode_offset_ == FrameSummary::code_offset(summary);
                step_break = step_break
                    || BreakLocation::IsReturn(&raw const location)
                    || potential_single_statement_loop
                    || frame_or_statement_changed;
            }
            _ => {}
        }
        let lastStepAction = Self::last_step_action(this);
        // Clear all current stepping setup.
        Self::ClearStepping(this);
        if step_break {
            // If it's a debugger statement, add the reason and then mute the location
            // so we don't stop a second time.
            let mut break_reasons = EnumSet::<u8, i32>::base_new_a428f();
            let is_debugger_statement = BreakLocation::IsDebuggerStatement(&raw const location);
            if is_debugger_statement {
                EnumSet::<u8, i32>::base_Add_T_7c411(&raw mut break_reasons, break_reason::kDebuggerStatement);
            } else if Self::ContinueSteppingIfSkipped(this, lastStepAction) {
                return;
            }
            // Notify the debug event listeners.
            Self::OnDebugBreak(
                this,
                DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
                    FactoryBase::<Factory>::internal_empty_fixed_array_fccb0(
                        Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
                    ),
                ),
                lastStepAction,
                break_reasons,
            );
            if is_debugger_statement {
                // Don't pause here a second time
                Self::SetMutedLocation(
                    this,
                    DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared),
                    &raw const location,
                );
            }
        } else {
            // Re-prepare to continue.
            Self::PrepareStep(this, step_action);
        }
    }

    pub unsafe fn IsBreakOnInstrumentation(
        this: *mut Self,
        debug_info: Handle<DebugInfo>,
        location: *const BreakLocation,
    ) -> bool {
        let has_break_points_to_check =
            (*this).break_points_active_ && BreakLocation::HasBreakPoint(location, (*this).isolate_, debug_info);
        if !has_break_points_to_check {
            return false;
        }
        let break_points = DebugInfo::GetBreakPoints(
            debug_info.internal_op_arrow_const_e867b().op_arrow(),
            (*this).isolate_,
            BreakLocation::position(location),
        );
        if !IsFixedArray(break_points.internal_op_deref_const_1a7e3()) {
            let break_point = internal_Cast_T_SourceLocation_520_cef79::<Object, BreakPoint>(
                break_points,
                SourceLocation::CurrentIfDebug(),
            );
            return BreakPoint::id(break_point.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                == Self::kInstrumentationId;
        }
        let array = DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<FixedArray>(
                break_points.internal_op_deref_const_1a7e3(),
                SourceLocation::CurrentIfDebug(),
            ),
            (*this).isolate_,
        );
        let array_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ));
        for i in 0..array_len {
            let break_point = internal_Cast_T_SourceLocation_520_cef79::<Object, BreakPoint>(
                direct_handle_Object(
                    TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                        array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    (*this).isolate_,
                ),
                SourceLocation::CurrentIfDebug(),
            );
            if BreakPoint::id(break_point.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                == Self::kInstrumentationId
            {
                return true;
            }
        }
        false
    }

    /// Find break point objects for this location, if any, and evaluate them.
    /// Return an array of break point objects that evaluated true, or an empty
    /// handle if none evaluated true.
    /// has_break_points will be true, if there is any (non-instrumentation)
    /// breakpoint.
    pub unsafe fn CheckBreakPoints(
        this: *mut Self,
        debug_info: Handle<DebugInfo>,
        location: *mut BreakLocation,
        has_break_points: *mut bool,
    ) -> MaybeHandle<FixedArray> {
        let has_break_points_to_check =
            (*this).break_points_active_ && BreakLocation::HasBreakPoint(location, (*this).isolate_, debug_info);
        if !has_break_points_to_check {
            *has_break_points = false;
            return MaybeHandle::<FixedArray>::new();
        }
        Self::GetHitBreakPoints(
            this,
            DirectHandle::<DebugInfo>::internal_new_T_674_f08ef(debug_info),
            BreakLocation::position(location),
            has_break_points,
        )
    }

    pub unsafe fn IsMutedAtAnyBreakLocation(
        this: *mut Self,
        function: DirectHandle<SharedFunctionInfo>,
        locations: *const __Cr_vector_BreakLocation_dc3ae,
    ) -> bool {
        // A break location is considered muted if break locations on the current
        // statement have at least one break point, and all of these break points
        // evaluate to false. Aside from not triggering a debug break event at the
        // break location, we also do not trigger one for debugger statements, nor
        // an exception event on exception at this location.
        // This should have been computed at last break, and we should just
        // check that we are not at that location.

        if IsSmi_Tagged_Object((*this).thread_local_.muted_function_)
            || function.internal_op_deref_const_6bcd5().base.base.op_ne::<1>((*this).thread_local_.muted_function_.base)
        {
            return false;
        }
        for location in rt::each(
            __Cr_vector_BreakLocation_dc3ae::begin_const(locations).__i_,
            __Cr_vector_BreakLocation_dc3ae::end_const(locations).__i_,
        ) {
            if BreakLocation::position(location) == (*this).thread_local_.muted_position_ {
                return true;
            }
        }
        false
    }

    /// Mute additional pauses from this Wasm location.
    pub unsafe fn SetMutedWasmLocation(this: *mut Self, script: DirectHandle<Script>, position: i32) {
        Tagged_Object::op_assign(
            &raw mut (*this).thread_local_.muted_function_,
            script.internal_op_deref_const_6bcd5().base.base,
        );
        (*this).thread_local_.muted_position_ = position;
    }

    pub unsafe fn IsMutedAtWasmLocation(
        this: *mut Self,
        script: internal_Tagged_c3d49<Script, Tagged_HeapObject>,
        position: i32,
    ) -> bool {
        script.base.base.op_eq::<1>((*this).thread_local_.muted_function_.base)
            && position == (*this).thread_local_.muted_position_
    }
}

/// Convenience helper for easier std::optional translation.
pub unsafe fn ToHandle(
    isolate: *mut Isolate,
    mut debug_info: optional_Tagged_DebugInfo,
    out: *mut Handle<DebugInfo>,
) -> bool {
    if !debug_info.base.base.base.base.base.__Cr_has_value_const_bef97() {
        return false;
    }
    *out = internal_handle_T_Isolate_ptr_72_3c72b::<DebugInfo>(
        *optional_Tagged_DebugInfo::__Cr_value_f7c19(&raw mut debug_info),
        isolate,
    );
    true
}

impl Debug {
    /// Check whether a BreakPoint object is hit. Evaluate condition depending
    /// on whether this is a regular break location or a break at function entry.
    /// Check whether a single break point object is triggered.
    pub unsafe fn CheckBreakPoint(
        this: *mut Self,
        break_point: DirectHandle<BreakPoint>,
        is_break_at_entry: bool,
    ) -> bool {
        let _scope = rt::scoped(HandleScope::new((*this).isolate_));
        // Instrumentation breakpoints are handled separately.
        if BreakPoint::id(break_point.op_arrow().internal_op_arrow_const_e867b().op_arrow()) == Self::kInstrumentationId
        {
            return false;
        }
        // The condition of another break point at the same location might have
        // disabled the debugger (see below). Don't evaluate any further conditions
        // in that case, debug-evaluate requires an active debugger.
        if (*this).debug_delegate_.is_null() {
            return false;
        }
        if String_::length(
            BreakPoint::condition(break_point.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        ) == 0
        {
            return true;
        }
        let condition = DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9(
            BreakPoint::condition(break_point.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            (*this).isolate_,
        );
        let mut result = DirectHandle::<Object>::new();
        let maybe_result: MaybeDirectHandle<Object> = if is_break_at_entry {
            DebugEvaluate::WithTopmostArguments((*this).isolate_, condition)
        } else {
            // Since we call CheckBreakpoint only for deoptimized frame on top of stack,
            // we can use 0 as index of inlined frame.
            let inlined_jsframe_index: i32 = 0;
            let throw_on_side_effect = false;
            DebugEvaluate::Local(
                (*this).isolate_,
                Self::break_frame_id(this),
                inlined_jsframe_index,
                condition,
                throw_on_side_effect,
                0,
            )
        };
        let mut maybe_exception = DirectHandle::<Object>::new();
        let mut exception_thrown = true;
        if maybe_result.internal_ToHandle_T_const_282_87837(&raw mut result) {
            exception_thrown = false;
        } else if Isolate::has_exception((*this).isolate_) {
            maybe_exception = direct_handle_Object(Isolate::exception((*this).isolate_), (*this).isolate_);
            Isolate::clear_exception((*this).isolate_);
        }
        rt::check!(Self::in_debug_scope(this), V8_Fatal, c"in_debug_scope()");
        // Evaluating the condition might have disabled the debugger (e.g. an
        // embedder that dispatches `Debugger.disable` synchronously from within the
        // condition), in which case there is no delegate anymore and the break point
        // has been cleared.
        if (*this).debug_delegate_.is_null() {
            return false;
        }
        let _no_recursive_break = rt::scoped(DisableBreak::new(this, true));
        ((**((*this).debug_delegate_ as *const *const DebugDelegate_vtable)).BreakpointConditionEvaluated)(
            (*this).debug_delegate_,
            rt::same_bytes(Utils::ToLocal_Handle_NativeContext(Isolate::native_context((*this).isolate_))),
            BreakPoint::id(break_point.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            exception_thrown,
            rt::same_bytes(Utils::ToLocal_DirectHandle_Object(maybe_exception)),
        );
        if !result.is_null() {
            Object::BooleanValue::<Isolate>(result.internal_op_deref_const_1a7e3(), (*this).isolate_)
        } else {
            false
        }
    }

    pub unsafe fn SetBreakpoint(
        this: *mut Self,
        shared: Handle<SharedFunctionInfo>,
        break_point: DirectHandle<BreakPoint>,
        source_position: *mut i32,
    ) -> bool {
        let _scope = rt::scoped(HandleScope::new((*this).isolate_));
        // Make sure the function is compiled and has set up the debug info.
        if !Self::EnsureBreakInfo(this, shared) {
            return false;
        }
        Self::PrepareFunctionForDebugExecution(
            this,
            DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared),
        );
        let debug_info = Handle::<DebugInfo>::internal_new_T_Isolate_ptr_8d6f3(
            *optional_Tagged_DebugInfo::__Cr_value_35947(&mut Self::TryGetDebugInfo(
                this,
                shared.internal_op_deref_const_a21ff(),
            )),
            (*this).isolate_,
        );
        // Source positions starts with zero.
        // Find the break point and change it.
        *source_position = Self::FindBreakablePosition(this, debug_info, *source_position);
        DebugInfo::SetBreakPoint(
            (*this).isolate_,
            DirectHandle::<DebugInfo>::internal_new_T_674_f08ef(debug_info),
            *source_position,
            break_point,
        );
        // At least one active break point now.
        Self::ClearBreakPoints(this, debug_info);
        Self::ApplyBreakPoints(this, debug_info);
        true
    }

    pub unsafe fn SetBreakPointForScript(
        this: *mut Self,
        script: Handle<Script>,
        condition: DirectHandle<String_>,
        source_position: *mut i32,
        id: *mut i32,
    ) -> bool {
        (*this).thread_local_.last_breakpoint_id_ = (*this).thread_local_.last_breakpoint_id_.wrapping_add(1);
        *id = (*this).thread_local_.last_breakpoint_id_;
        let break_point = DirectHandle::<BreakPoint>::internal_new_T_674_f08ef(Factory::NewBreakPoint(
            Isolate::factory((*this).isolate_),
            *id,
            condition,
        ));
        if Script::type_(script.internal_op_arrow_const_e867b().op_arrow()) == script_type::kWasm {
            return WasmScript::SetBreakPoint(
                DirectHandle::<Script>::internal_new_T_674_f08ef(script),
                source_position,
                break_point,
            );
        }
        let _scope = rt::scoped(HandleScope::new((*this).isolate_));
        // Obtain shared function info for the innermost function containing this
        // position.
        let result = Self::FindInnermostContainingFunctionInfo(this, script, *source_position);
        if IsUndefined(result.internal_op_deref_const_2e33d()) {
            return false;
        }
        let mut shared = internal_Cast_T_SourceLocation_520_d4b93::<Object, SharedFunctionInfo>(
            result,
            SourceLocation::CurrentIfDebug(),
        );
        if !Self::EnsureBreakInfo(this, shared) {
            return false;
        }
        Self::PrepareFunctionForDebugExecution(
            this,
            DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared),
        );
        // Find the nested shared function info that is closest to the position within
        // the containing function.
        shared = Self::FindClosestSharedFunctionInfoFromPosition(this, *source_position, script, shared);
        // Set the breakpoint in the function.
        Self::SetBreakpoint(this, shared, break_point, source_position)
    }

    /// Find the closest source position for a break point for a given position.
    pub unsafe fn FindBreakablePosition(this: *mut Self, debug_info: Handle<DebugInfo>, source_position: i32) -> i32 {
        if DebugInfo::CanBreakAtEntry(debug_info.internal_op_arrow_const_e867b().op_arrow()) {
            Self::kBreakAtEntryPosition
        } else {
            rt::local!(it, BreakIterator);
            BreakIterator::ctor(it, debug_info);
            let _it = rt::guard(it);
            BreakIterator::SkipToPosition(it, source_position);
            BreakIterator::position(it)
        }
    }

    /// Instrument code to break at break points.
    pub unsafe fn ApplyBreakPoints(this: *mut Self, debug_info: Handle<DebugInfo>) {
        if DebugInfo::CanBreakAtEntry(debug_info.internal_op_arrow_const_e867b().op_arrow()) {
            DebugInfo::SetBreakAtEntry(debug_info.internal_op_arrow_const_e867b().op_arrow());
        } else {
            if !DebugInfo::HasInstrumentedBytecodeArray(debug_info.internal_op_arrow_const_e867b().op_arrow()) {
                return;
            }
            let break_points = DebugInfo::break_points(debug_info.internal_op_arrow_const_e867b().op_arrow());
            let break_points_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
                &mut FixedArrayBase::ulength(break_points.op_arrow() as *const FixedArrayBase),
            );
            for i in 0..break_points_len {
                if IsUndefined(TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    break_points.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    i,
                )) {
                    continue;
                }
                let info = internal_Cast_Tagged_Object_SourceLocation_520_19179::<BreakPointInfo>(
                    TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                        break_points.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                );
                if BreakPointInfo::GetBreakPointCount(info.op_arrow(), (*this).isolate_) == 0 {
                    continue;
                }
                rt::local!(it, BreakIterator);
                BreakIterator::ctor(it, debug_info);
                let _it = rt::guard(it);
                BreakIterator::SkipToPosition(it, BreakPointInfo::source_position(info.op_arrow()));
                if BreakIterator::Done(it) {
                    continue;
                }
                BreakIterator::SetDebugBreak(it);
            }
        }
        DebugInfo::SetDebugExecutionMode(
            debug_info.internal_op_arrow_const_e867b().op_arrow(),
            DebugInfo::kBreakpoints,
        );
    }

    /// Clear code from instrumentation.
    pub unsafe fn ClearBreakPoints(this: *mut Self, debug_info: Handle<DebugInfo>) {
        if DebugInfo::CanBreakAtEntry(debug_info.internal_op_arrow_const_e867b().op_arrow()) {
            DebugInfo::ClearBreakAtEntry(debug_info.internal_op_arrow_const_e867b().op_arrow());
        } else {
            // If we attempt to clear breakpoints but none exist, simply return. This
            // can happen e.g. CoverageInfos exist but no breakpoints are set.
            if !DebugInfo::HasInstrumentedBytecodeArray(debug_info.internal_op_arrow_const_e867b().op_arrow())
                || !DebugInfo::HasBreakInfo(debug_info.internal_op_arrow_const_e867b().op_arrow())
            {
                return;
            }
            {
                rt::local!(it, BreakIterator);
                BreakIterator::ctor(it, debug_info);
                let _it = rt::guard(it);
                while !BreakIterator::Done(it) {
                    BreakIterator::ClearDebugBreak(it);
                    BreakIterator::Next(it);
                }
            }
        }
    }

    pub unsafe fn ClearBreakPoint(this: *mut Self, break_point: DirectHandle<BreakPoint>) {
        let _scope = rt::scoped(HandleScope::new((*this).isolate_));
        let mut it = DebugInfoCollection_Iterator_::new(&raw mut (*this).debug_infos_);
        while it.HasNext() {
            'next: {
                let debug_info = Handle::<DebugInfo>::internal_new_T_Isolate_ptr_8d6f3(it.Next(), (*this).isolate_);
                if !DebugInfo::HasBreakInfo(debug_info.internal_op_arrow_const_e867b().op_arrow()) {
                    break 'next;
                }
                let result = DebugInfo::FindBreakPointInfo(
                    (*this).isolate_,
                    DirectHandle::<DebugInfo>::internal_new_T_674_f08ef(debug_info),
                    break_point,
                );
                if IsUndefined(result.internal_op_deref_const_1a7e3()) {
                    break 'next;
                }
                if DebugInfo::ClearBreakPoint(
                    (*this).isolate_,
                    DirectHandle::<DebugInfo>::internal_new_T_674_f08ef(debug_info),
                    break_point,
                ) {
                    Self::ClearBreakPoints(this, debug_info);
                    if DebugInfo::GetBreakPointCount(
                        debug_info.internal_op_arrow_const_e867b().op_arrow(),
                        (*this).isolate_,
                    ) == 0
                    {
                        DebugInfo::ClearBreakInfo(
                            debug_info.internal_op_arrow_const_e867b().op_arrow(),
                            (*this).isolate_,
                        );
                        if DebugInfo::IsEmpty(debug_info.internal_op_arrow_const_e867b().op_arrow()) {
                            DebugInfoCollection_Iterator_::DeleteNext(&raw mut it);
                        }
                    } else {
                        Self::ApplyBreakPoints(this, debug_info);
                    }
                    return;
                }
            }
            DebugInfoCollection_Iterator_::Advance(&raw mut it);
        }
    }

    pub unsafe fn GetFunctionDebuggingId(this: *mut Self, function: DirectHandle<JSFunction>) -> i32 {
        let shared = DirectHandle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_439a9(
            JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            (*this).isolate_,
        );
        let debug_info = DirectHandle::<DebugInfo>::internal_new_T_674_f08ef(Self::GetOrCreateDebugInfo(this, shared));
        let mut id = DebugInfo::debugging_id(debug_info.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        if id == DebugInfo::kNoDebuggingId {
            id = Heap::NextDebuggingId(Isolate::heap((*this).isolate_));
            DebugInfo::set_debugging_id(debug_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(), id);
        }
        id
    }

    pub unsafe fn SetBreakpointForFunction(
        this: *mut Self,
        shared: Handle<SharedFunctionInfo>,
        condition: DirectHandle<String_>,
        id: *mut i32,
        kind: Debug_BreakPointKind,
    ) -> bool {
        if kind == Self::kInstrumentation {
            *id = Self::kInstrumentationId;
        } else {
            (*this).thread_local_.last_breakpoint_id_ = (*this).thread_local_.last_breakpoint_id_.wrapping_add(1);
            *id = (*this).thread_local_.last_breakpoint_id_;
        }
        let breakpoint = DirectHandle::<BreakPoint>::internal_new_T_674_f08ef(Factory::NewBreakPoint(
            Isolate::factory((*this).isolate_),
            *id,
            condition,
        ));
        let mut source_position: i32 = 0;
        if SharedFunctionInfo::HasWasmExportedFunctionData(
            shared.internal_op_arrow_const_e867b().op_arrow(),
            IsolateForSandbox::new_Isolate((*this).isolate_),
        ) {
            let function_data =
                SharedFunctionInfo::wasm_exported_function_data(shared.internal_op_arrow_const_e867b().op_arrow());
            let func_index = WasmExportedFunctionData::function_index(function_data.op_arrow());
            // TODO(42204563): Avoid crashing if the instance object is not available.
            rt::check!(
                WasmTrustedInstanceData::has_instance_object(
                    WasmExportedFunctionData::instance_data(function_data.op_arrow()).op_arrow()
                ),
                V8_Fatal,
                c"function_data->instance_data()->has_instance_object()"
            );
            let module_obj = WasmInstanceObject::module_object(
                WasmTrustedInstanceData::instance_object(
                    WasmExportedFunctionData::instance_data(function_data.op_arrow()).op_arrow(),
                )
                .op_arrow(),
            );
            let script = DirectHandle::<Script>::internal_new_T_Isolate_ptr_439a9(
                WasmModuleObject::script(module_obj.op_arrow()),
                (*this).isolate_,
            );
            return WasmScript::SetBreakPointOnFirstBreakableForFunction(script, func_index, breakpoint);
        }
        Self::SetBreakpoint(this, shared, breakpoint, &raw mut source_position)
    }

    pub unsafe fn RemoveBreakpoint(this: *mut Self, id: i32) {
        let breakpoint = DirectHandle::<BreakPoint>::internal_new_T_674_f08ef(Factory::NewBreakPoint(
            Isolate::factory((*this).isolate_),
            id,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47(
                    Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
                ),
            ),
        ));
        Self::ClearBreakPoint(this, breakpoint);
    }

    pub unsafe fn SetInstrumentationBreakpointForWasmScript(
        this: *mut Self,
        script: DirectHandle<Script>,
        id: *mut i32,
    ) {
        *id = Self::kInstrumentationId;
        let break_point = DirectHandle::<BreakPoint>::internal_new_T_674_f08ef(Factory::NewBreakPoint(
            Isolate::factory((*this).isolate_),
            *id,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47(
                    Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
                ),
            ),
        ));
        WasmScript::SetInstrumentationBreakpoint(script, break_point);
    }

    pub unsafe fn RemoveBreakpointForWasmScript(this: *mut Self, script: DirectHandle<Script>, id: i32) {
        if Script::type_(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()) == script_type::kWasm {
            WasmScript::ClearBreakPointById(script, id);
        }
    }

    pub unsafe fn RecordWasmScriptWithBreakpoints(this: *mut Self, script: DirectHandle<Script>) {
        if (*this).wasm_scripts_with_break_points_.base.is_null() {
            let new_list = Factory::NewWeakArrayList(Isolate::factory((*this).isolate_), 4, allocation_type::kYoung);
            (*this).wasm_scripts_with_break_points_ = GlobalHandles::internal_Create_T_19_50ebd::<WeakArrayList>(
                Isolate::global_handles((*this).isolate_),
                new_list.internal_op_deref_const_6bcd5(),
            );
        }
        let wasm_scripts_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut WeakArrayList::length(
            (*this).wasm_scripts_with_break_points_.internal_op_arrow_const_e867b().op_arrow(),
        ));
        let mut idx = (wasm_scripts_len as i32).wrapping_sub(1);
        while idx >= 0 {
            let mut wasm_script = Tagged_HeapObject::new();
            if WeakArrayList::Get(
                (*this).wasm_scripts_with_break_points_.internal_op_arrow_const_e867b().op_arrow(),
                idx as u32,
            )
            .base
            .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                &raw mut wasm_script,
            ) && wasm_script.base.op_eq::<1>(script.internal_op_deref_const_6bcd5().base.base)
            {
                return;
            }
            idx = idx.wrapping_sub(1);
        }
        let new_list = WeakArrayList::Append(
            (*this).isolate_,
            DirectHandle::<WeakArrayList>::internal_new_T_674_f08ef((*this).wasm_scripts_with_break_points_),
            MaybeObjectDirectHandle::new_DirectHandle_Object(DirectHandle::<Object>::new_T_669::<Script>(script)),
            allocation_type::kYoung,
        );
        if new_list
            .internal_op_deref_const_6bcd5()
            .base
            .base
            .op_ne::<1>((*this).wasm_scripts_with_break_points_.internal_op_deref_const_a21ff().base.base)
        {
            GlobalHandles::Destroy((*this).wasm_scripts_with_break_points_.base.location());
            (*this).wasm_scripts_with_break_points_ = GlobalHandles::internal_Create_T_19_50ebd::<WeakArrayList>(
                Isolate::global_handles((*this).isolate_),
                new_list.internal_op_deref_const_6bcd5(),
            );
        }
    }

    /// Clear all code from instrumentation.
    /// Clear out all the debug break code.
    pub unsafe fn ClearAllBreakPoints(this: *mut Self) {
        {
            rt::temp!(t_1, __Cr_function_fn_1f131);
            __Cr_function_fn_1f131::__Cr_ctor_Lambda_void_Lambda_647_258ae(
                t_1.p(),
                Debug_ClearAllBreakPoints_Lambda { this_: this },
            );
            Self::ClearAllDebugInfos(this, t_1.live());
        }
        // Clear all wasm breakpoints.
        if !(*this).wasm_scripts_with_break_points_.base.is_null() {
            let wasm_scripts_len =
                *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut WeakArrayList::length(
                    (*this).wasm_scripts_with_break_points_.internal_op_arrow_const_e867b().op_arrow(),
                ));
            let mut idx = (wasm_scripts_len as i32).wrapping_sub(1);
            while idx >= 0 {
                let mut raw_wasm_script = Tagged_HeapObject::new();
                if WeakArrayList::Get(
                    (*this).wasm_scripts_with_break_points_.internal_op_arrow_const_e867b().op_arrow(),
                    idx as u32,
                )
                .base
                .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                    &raw mut raw_wasm_script,
                ) {
                    let wasm_script = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                        raw_wasm_script,
                        SourceLocation::CurrentIfDebug(),
                    );
                    WasmScript::ClearAllBreakpoints(wasm_script);
                    crate::src::wasm::wasm_debug::DebugInfo::RemoveIsolate(
                        NativeModule::GetDebugInfo(CppGCManaged_Ptr::<NativeModule>::op_arrow(
                            &mut rt::scoped(Script::wasm_native_module(wasm_script.op_arrow())).0,
                        )),
                        (*this).isolate_,
                    );
                }
                idx = idx.wrapping_sub(1);
            }
            (*this).wasm_scripts_with_break_points_ = Handle::<WeakArrayList>::new();
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Debug_ClearAllBreakPoints_Lambda {
    pub this_: *mut Debug,
}

impl Debug_ClearAllBreakPoints_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, info: Handle<DebugInfo>) {
        Debug::ClearBreakPoints((*this).this_, info);
        DebugInfo::ClearBreakInfo(info.internal_op_arrow_const_e867b().op_arrow(), (*(*this).this_).isolate_);
    }
}

impl Debug {
    /// Instrument a function with one-shots. Blackboxed functions are ignored.
    pub unsafe fn FloodWithOneShot(this: *mut Self, shared: Handle<SharedFunctionInfo>, returns_only: bool) {
        if Self::IsBlackboxed(this, DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared)) {
            return;
        }
        Self::FloodWithOneShotIncludingBlackboxed(this, shared, returns_only);
    }

    /// Same as {FloodWithOneShot}, but also instruments blackboxed functions.
    pub unsafe fn FloodWithOneShotIncludingBlackboxed(
        this: *mut Self,
        shared: Handle<SharedFunctionInfo>,
        returns_only: bool,
    ) {
        // Make sure the function is compiled and has set up the debug info.
        if !Self::EnsureBreakInfo(this, shared) {
            return;
        }
        Self::PrepareFunctionForDebugExecution(
            this,
            DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared),
        );
        let debug_info = Handle::<DebugInfo>::internal_new_T_Isolate_ptr_8d6f3(
            *optional_Tagged_DebugInfo::__Cr_value_35947(&mut Self::TryGetDebugInfo(
                this,
                shared.internal_op_deref_const_a21ff(),
            )),
            (*this).isolate_,
        );
        // Flood the function with break points.
        {
            rt::local!(it, BreakIterator);
            BreakIterator::ctor(it, debug_info);
            let _it = rt::guard(it);
            while !BreakIterator::Done(it) {
                'next: {
                    if returns_only && !BreakLocation::IsReturnOrSuspend(&BreakIterator::GetBreakLocation(it)) {
                        break 'next;
                    }
                    BreakIterator::SetDebugBreak(it);
                }
                BreakIterator::Next(it);
            }
        }
    }

    pub unsafe fn ChangeBreakOnException(this: *mut Self, type_: ExceptionBreakType, enable: bool) {
        if type_ == BreakUncaughtException {
            (*this).break_on_uncaught_exception_ = enable;
        } else {
            (*this).break_on_caught_exception_ = enable;
        }
    }

    pub unsafe fn IsBreakOnException(this: *mut Self, type_: ExceptionBreakType) -> bool {
        if type_ == BreakUncaughtException {
            (*this).break_on_uncaught_exception_
        } else {
            (*this).break_on_caught_exception_
        }
    }

    /// Find breakpoints from the debug info and the break location and check
    /// whether they are hit. Return an empty handle if not, or a FixedArray with
    /// hit BreakPoint objects. has_break_points is set to true if position has
    /// any non-instrumentation breakpoint.
    pub unsafe fn GetHitBreakPoints(
        this: *mut Self,
        debug_info: DirectHandle<DebugInfo>,
        position: i32,
        has_break_points: *mut bool,
    ) -> MaybeHandle<FixedArray> {
        let break_points = DebugInfo::GetBreakPoints(
            debug_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            (*this).isolate_,
            position,
        );
        let is_break_at_entry =
            DebugInfo::BreakAtEntry(debug_info.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        if !IsFixedArray(break_points.internal_op_deref_const_1a7e3()) {
            let break_point = internal_Cast_T_SourceLocation_520_cef79::<Object, BreakPoint>(
                break_points,
                SourceLocation::CurrentIfDebug(),
            );
            *has_break_points = BreakPoint::id(break_point.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                != Self::kInstrumentationId;
            if !Self::CheckBreakPoint(this, break_point, is_break_at_entry) {
                return MaybeHandle::<FixedArray>::new();
            }
            let break_points_hit =
                FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                    Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>,
                    1,
                    allocation_type::kYoung,
                    AllocationHint::new(),
                );
            TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                break_points_hit.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                0,
                break_points.internal_op_deref_const_1a7e3(),
                kDefaultMode,
            );
            return MaybeHandle::<FixedArray>::new_T_39::<FixedArray>(break_points_hit);
        }
        let array = DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<FixedArray>(
                break_points.internal_op_deref_const_1a7e3(),
                SourceLocation::CurrentIfDebug(),
            ),
            (*this).isolate_,
        );
        let num_objects = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ));
        let break_points_hit = FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
            Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>,
            num_objects,
            allocation_type::kYoung,
            AllocationHint::new(),
        );
        let mut break_points_hit_count: u32 = 0;
        *has_break_points = false;
        for i in 0..num_objects {
            let break_point = internal_Cast_T_SourceLocation_520_cef79::<Object, BreakPoint>(
                direct_handle_Object(
                    TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                        array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    (*this).isolate_,
                ),
                SourceLocation::CurrentIfDebug(),
            );
            *has_break_points |= BreakPoint::id(break_point.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                != Self::kInstrumentationId;
            if Self::CheckBreakPoint(this, break_point, is_break_at_entry) {
                TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    break_points_hit.internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase_FixedArray_Object,
                    break_points_hit_count,
                    Tagged_Object::new_TaggedImpl_1_usize(break_point.internal_op_deref_const_6bcd5().base.base),
                    kDefaultMode,
                );
                break_points_hit_count = break_points_hit_count.wrapping_add(1);
            }
        }
        if break_points_hit_count == 0 {
            return MaybeHandle::<FixedArray>::new();
        }
        FixedArray::RightTrim(
            break_points_hit.internal_op_arrow_const_e867b().op_arrow(),
            (*this).isolate_,
            break_points_hit_count,
        );
        MaybeHandle::<FixedArray>::new_T_39::<FixedArray>(break_points_hit)
    }

    pub unsafe fn SetBreakOnNextFunctionCall(this: *mut Self) {
        // This method forces V8 to break on next function call regardless current
        // last_step_action_. If any break happens between SetBreakOnNextFunctionCall
        // and ClearBreakOnNextFunctionCall, we will clear this flag and stepping. If
        // break does not happen, e.g. all called functions are blackboxed or no
        // function is called, then we will clear this flag and let stepping continue
        // its normal business.
        (*this).thread_local_.break_on_next_function_call_ = true;
        Self::UpdateHookOnFunctionCall(this);
    }

    pub unsafe fn ClearBreakOnNextFunctionCall(this: *mut Self) {
        (*this).thread_local_.break_on_next_function_call_ = false;
        Self::UpdateHookOnFunctionCall(this);
    }

    pub unsafe fn PrepareStepIn(this: *mut Self, function: DirectHandle<JSFunction>) {
        let step_in = Self::last_step_action(this) >= StepInto
            || Self::break_on_next_function_call(this)
            || Self::scheduled_break_on_function_call(this);
        rt::check!(
            step_in || Self::step_over_enters_functions(this),
            V8_Fatal,
            c"step_in || step_over_enters_functions()"
        );
        if Self::ignore_events(this) {
            return;
        }
        if Self::in_debug_scope(this) {
            return;
        }
        if Self::break_disabled(this) {
            return;
        }
        let shared = Handle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_8d6f3(
            JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            (*this).isolate_,
        );
        if Self::IsBlackboxed(this, DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared)) {
            return;
        }
        if !step_in
            && !Self::ShouldEnterFunction(this, DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared))
        {
            return;
        }
        if function
            .internal_op_deref_const_6bcd5()
            .base
            .base
            .op_eq::<1>((*this).thread_local_.ignore_step_into_function_.base)
        {
            return;
        }
        Tagged_Object::op_assign(&raw mut (*this).thread_local_.ignore_step_into_function_, Smi::zero().base);
        Self::FloodWithOneShot(this, shared, false);
    }

    pub unsafe fn PrepareStepInSuspendedGenerator(this: *mut Self) {
        rt::check!(Self::has_suspended_generator(this), V8_Fatal, c"has_suspended_generator()");
        if Self::ignore_events(this) {
            return;
        }
        if Self::in_debug_scope(this) {
            return;
        }
        if Self::break_disabled(this) {
            return;
        }
        (*this).thread_local_.last_step_action_ = StepInto;
        Self::UpdateHookOnFunctionCall(this);
        let function = DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
            JSGeneratorObject::function(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSGeneratorObject>(
                    (*this).thread_local_.suspended_generator_,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            ),
            (*this).isolate_,
        );
        Self::FloodWithOneShot(
            this,
            internal_handle_T_Isolate_ptr_72_3c72b::<SharedFunctionInfo>(
                JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                (*this).isolate_,
            ),
            false,
        );
        Self::clear_suspended_generator(this);
    }

    pub unsafe fn PrepareStepOnThrow(this: *mut Self) {
        if Self::last_step_action(this) == StepNone {
            return;
        }
        if Self::ignore_events(this) {
            return;
        }
        if Self::in_debug_scope(this) {
            return;
        }
        if Self::break_disabled(this) {
            return;
        }
        Self::ClearOneShot(this);
        let mut current_frame_count = Self::CurrentFrameCount(this);
        // Iterate through the stack looking for handlers.
        // To keep current_frame_count consistent with CurrentFrameCount() and
        // target_frame_count_, iterate with DebuggableStackFrameIterator and
        // decrement by it.FrameFunctionCount() for every frame visited (including
        // Wasm frames, which cannot contain JS catch handlers).
        rt::local!(it, DebuggableStackFrameIterator);
        DebuggableStackFrameIterator::ctor(it, (*this).isolate_);
        while !DebuggableStackFrameIterator::done(it) {
            if DebuggableStackFrameIterator::is_javascript(it) {
                let frame = DebuggableStackFrameIterator::javascript_frame(it);
                if ((**(frame as *const *const CommonFrameWithJSLinkage_vtable)).LookupExceptionHandlerInTable)(
                    frame as *mut CommonFrameWithJSLinkage,
                    std::ptr::null_mut::<i32>(),
                    std::ptr::null_mut::<HandlerTable_CatchPrediction>(),
                ) > 0
                {
                    break;
                }
            }
            current_frame_count =
                current_frame_count.wrapping_sub(DebuggableStackFrameIterator::FrameFunctionCount(it));
            DebuggableStackFrameIterator::Advance(it);
        }
        // No handler found. Nothing to instrument.
        if DebuggableStackFrameIterator::done(it) {
            return;
        }
        let mut found_handler = false;
        // Iterate frames, including inlined frames. First, find the handler frame.
        // Then skip to the frame we want to break in, then instrument for stepping.
        while !DebuggableStackFrameIterator::done(it) {
            'next: {
                if !DebuggableStackFrameIterator::is_javascript(it) {
                    current_frame_count =
                        current_frame_count.wrapping_sub(DebuggableStackFrameIterator::FrameFunctionCount(it));
                    break 'next;
                }
                let frame = DebuggableStackFrameIterator::javascript_frame(it);
                if Self::last_step_action(this) == StepInto || Self::step_over_enters_functions(this) {
                    // Deoptimize frame to ensure calls are checked for step-in.
                    Deoptimizer::DeoptimizeFunction(
                        JavaScriptFrame::function(frame),
                        lazy_deoptimize_reason::kDebugger,
                        StackFrame::LookupCode(frame as *const StackFrame),
                    );
                }
                rt::local!(summaries, FrameSummaries);
                ((**(frame as *const *const CommonFrameWithJSLinkage_vtable)).Summarize)(
                    summaries,
                    frame as *const CommonFrameWithJSLinkage,
                    rt::same_bytes(StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true)),
                );
                let _summaries = rt::guard(summaries);
                let mut i = FrameSummaries::size(summaries) as usize;
                while i != 0 {
                    'next2: {
                        let summary =
                            SmallVector_FrameSummary_3::op_index(&raw mut (*summaries).frames, i.wrapping_sub(1))
                                as *const FrameSummary;
                        if !found_handler {
                            // We have yet to find the handler. If the frame inlines multiple
                            // functions, we have to check each one for the handler.
                            // If it only contains one function, we already found the handler.
                            if FrameSummaries::size(summaries) > 1 {
                                if !FrameSummary::IsJavaScript(summary) {
                                    break 'next2;
                                }
                                let code = DirectHandle::<AbstractCode>::internal_new_T_674_f08ef(
                                    FrameSummary_JavaScriptFrameSummary::abstract_code(FrameSummary::AsJavaScript(
                                        summary,
                                    )),
                                );
                                if AbstractCode::kind(code.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                                    == code_kind::BUILTIN
                                {
                                    break 'next2;
                                }
                                let _cmp = CmpEQImpl_CodeKind_CodeKind(
                                    code_kind::INTERPRETED_FUNCTION,
                                    AbstractCode::kind(code.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                                );
                                rt::check!(_cmp, V8_Fatal, c"CodeKind::INTERPRETED_FUNCTION == code->kind()");
                                rt::local!(table, HandlerTable);
                                HandlerTable::ctor_Tagged_BytecodeArray(
                                    table,
                                    AbstractCode::GetBytecodeArray(
                                        code.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                    ),
                                );
                                let code_offset = FrameSummary::code_offset(summary);
                                found_handler = HandlerTable::LookupHandlerIndexForRange(table, code_offset)
                                    != HandlerTable::kNoHandlerFound;
                            } else {
                                found_handler = true;
                            }
                        }
                        if found_handler {
                            // We found the handler. If we are stepping next or out, we need to
                            // iterate until we found the suitable target frame to break in.
                            if (Self::last_step_action(this) == StepOver || Self::last_step_action(this) == StepOut)
                                && current_frame_count > (*this).thread_local_.target_frame_count_
                            {
                                break 'next2;
                            }
                            if !FrameSummary::IsJavaScript(summary) {
                                break 'next2;
                            }
                            let info = Handle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_8d6f3(
                                JSFunction::shared(
                                    FrameSummary_JavaScriptFrameSummary::function(FrameSummary::AsJavaScript(summary))
                                        .internal_op_arrow_const_e867b()
                                        .op_arrow(),
                                ),
                                (*this).isolate_,
                            );
                            if !SharedFunctionInfo::IsSubjectToDebugging(
                                info.internal_op_arrow_const_e867b().op_arrow(),
                            ) {
                                break 'next2;
                            }
                            if Self::IsBlackboxed(
                                this,
                                DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(info),
                            ) {
                                break 'next2;
                            }
                            Self::FloodWithOneShot(this, info, false);
                            return;
                        }
                    }
                    i = i.wrapping_sub(1);
                    current_frame_count = current_frame_count.wrapping_sub(1);
                }
            }
            DebuggableStackFrameIterator::Advance(it);
        }
    }

    /// Stepping handling.
    pub unsafe fn PrepareStep(this: *mut Self, mut step_action: StepAction) {
        let _scope = rt::scoped(HandleScope::new((*this).isolate_));
        // Get the frame where the execution has stopped and skip the debug frame if
        // any. The debug frame will only be present if execution was stopped due to
        // hitting a break point. In other situations (e.g. unhandled exception) the
        // debug frame is not present.
        let frame_id = Self::break_frame_id(this);
        // If there is no JavaScript stack don't do anything.
        if frame_id == NO_ID {
            return;
        }
        (*this).thread_local_.last_step_action_ = step_action;
        rt::local!(frames_it, DebuggableStackFrameIterator);
        DebuggableStackFrameIterator::ctor_StackFrameId(frames_it, (*this).isolate_, frame_id);
        let frame = DebuggableStackFrameIterator::frame(frames_it);
        let mut location = BreakLocation::Invalid();
        let mut shared = Handle::<SharedFunctionInfo>::new();
        let mut current_frame_count = Self::CurrentFrameCount(this);
        if StackFrame::is_javascript(frame as *const StackFrame) {
            // Get the debug info (create it if it does not exist).
            let summary: FrameSummary_JavaScriptFrameSummary = {
                rt::temp!(t_1, FrameSummary);
                FrameSummary::GetInnermost(t_1.p(), frame);
                *FrameSummary::AsJavaScript(t_1.live())
            };
            let function = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(
                FrameSummary_JavaScriptFrameSummary::function(&raw const summary),
            );
            shared = Handle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_8d6f3(
                JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                (*this).isolate_,
            );
            if !Self::EnsureBreakInfo(this, shared) {
                return;
            }
            Self::PrepareFunctionForDebugExecution(
                this,
                DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared),
            );
            // PrepareFunctionForDebugExecution can invalidate Baseline frames
            let js_frame = JavaScriptFrame::cast(DebuggableStackFrameIterator::Reframe(frames_it) as *mut StackFrame);
            let debug_info = Handle::<DebugInfo>::internal_new_T_Isolate_ptr_8d6f3(
                *optional_Tagged_DebugInfo::__Cr_value_35947(&mut Self::TryGetDebugInfo(
                    this,
                    shared.internal_op_deref_const_a21ff(),
                )),
                (*this).isolate_,
            );
            location = BreakLocation::FromFrame(debug_info, js_frame);
            // Any step at a return is a step-out, and a step-out at a suspend behaves
            // like a return.
            if BreakLocation::IsReturn(&raw const location)
                || (BreakLocation::IsSuspend(&raw const location) && step_action == StepOut)
            {
                // On StepOut we'll ignore our further calls to current function in
                // PrepareStepIn callback.
                if Self::last_step_action(this) == StepOut {
                    Tagged_Object::op_assign(
                        &raw mut (*this).thread_local_.ignore_step_into_function_,
                        function.internal_op_deref_const_6bcd5().base.base,
                    );
                }
                step_action = StepOut;
                if !Self::step_over_enters_functions(this) {
                    (*this).thread_local_.last_step_action_ = StepInto;
                }
            }
            // We need to schedule DebugOnFunction call callback
            Self::UpdateHookOnFunctionCall(this);
            // A step-next in blackboxed function is a step-out.
            if step_action == StepOver
                && Self::IsBlackboxed(this, DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared))
            {
                step_action = StepOut;
            }
            (*this).thread_local_.last_statement_position_ =
                FrameSummary_JavaScriptFrameSummary::SourceStatementPosition(&raw const summary);
            (*this).thread_local_.last_bytecode_offset_ =
                FrameSummary_JavaScriptFrameSummary::code_offset(&raw const summary);
            (*this).thread_local_.last_frame_count_ = current_frame_count;
            // No longer perform the current async step.
            Self::clear_suspended_generator(this);
        } else if StackFrame::is_wasm(frame as *const StackFrame) && step_action != StepOut {
            // Handle stepping in wasm.
            let wasm_frame = WasmFrame::cast(frame as *mut StackFrame);
            let native_module = WasmFrame::native_module(wasm_frame);
            let debug_info = NativeModule::GetDebugInfo(native_module);
            if crate::src::wasm::wasm_debug::DebugInfo::PrepareStep(debug_info, wasm_frame) {
                Self::UpdateHookOnFunctionCall(this);
                return;
            }
            // If the wasm code is not debuggable or will return after this step
            // (indicated by {PrepareStep} returning false), then step out of that frame
            // instead.
            step_action = StepOut;
            Self::UpdateHookOnFunctionCall(this);
        }
        match step_action {
            StepNone => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            StepOut => {
                // Clear last position info. For stepping out it does not matter.
                (*this).thread_local_.last_statement_position_ = kNoSourcePosition;
                (*this).thread_local_.last_bytecode_offset_ = kFunctionEntryBytecodeOffset;
                (*this).thread_local_.last_frame_count_ = -1;
                if !shared.base.is_null() {
                    if !BreakLocation::IsReturnOrSuspend(&raw const location)
                        && !Self::IsBlackboxed(
                            this,
                            DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared),
                        )
                    {
                        // At not return position we flood return positions with one shots and
                        // will repeat StepOut automatically at next break.
                        (*this).thread_local_.target_frame_count_ = current_frame_count;
                        (*this).thread_local_.fast_forward_to_return_ = true;
                        Self::FloodWithOneShot(this, shared, true);
                        return;
                    }
                    if IsAsyncFunction(SharedFunctionInfo::kind(shared.internal_op_arrow_const_e867b().op_arrow())) {
                        // Stepping out of an async function whose implicit promise is awaited
                        // by some other async function, should resume the latter. The return
                        // value here is either a JSPromise or a JSGeneratorObject (for the
                        // initial yield of async generators).
                        // It's possible to change the return value to something else though
                        // via the Chrome DevTools Protocol, so double-check first.
                        if IsJSReceiver((*this).thread_local_.return_value_) {
                            let return_value = DirectHandle::<JSReceiver>::internal_new_T_Isolate_ptr_439a9(
                                internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSReceiver>(
                                    (*this).thread_local_.return_value_,
                                    SourceLocation::CurrentIfDebug(),
                                ),
                                (*this).isolate_,
                            );
                            let awaited_by_holder = DirectHandle::<Object>::internal_new_T_674_f08ef(
                                JSReceiver::GetDataProperty_Isolate_ptr(
                                    (*this).isolate_,
                                    return_value,
                                    DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
                                        FactoryBase::<Factory>::internal_promise_awaited_by_symbol_16c22(
                                            Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>,
                                        ),
                                    ),
                                    StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true),
                                ),
                            );
                            if IsWeakFixedArray(awaited_by_holder.internal_op_deref_const_1a7e3()) {
                                let weak_fixed_array = internal_Cast_T_SourceLocation_520_cef79::<Object, WeakFixedArray>(
                                    awaited_by_holder,
                                    SourceLocation::CurrentIfDebug(),
                                );
                                if *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
                                    &mut FixedArrayBase::ulength(
                                        weak_fixed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                            as *const FixedArrayBase,
                                    ),
                                ) == 1
                                    && TaggedArrayBase_WeakFixedArray_MaybeObject::internal_get_u32_const_15473(
                                        weak_fixed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                            as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                                        0,
                                    )
                                    .base
                                    .IsWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>()
                                {
                                    let awaited_by = DirectHandle::<HeapObject>::new_Tagged_HeapObject_Isolate_ptr(TaggedArrayBase_WeakFixedArray_MaybeObject::internal_get_u32_const_15473(weak_fixed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject, 0).base.GetHeapObjectAssumeWeak_Isolate_ptr::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>((*this).isolate_), (*this).isolate_);
                                    if IsJSGeneratorObject_Tagged_HeapObject(awaited_by.internal_op_deref_const_e170f())
                                    {
                                        Tagged_Object::op_assign(
                                            &raw mut (*this).thread_local_.suspended_generator_,
                                            awaited_by.internal_op_deref_const_e170f().base,
                                        );
                                        Self::ClearStepping(this);
                                        return;
                                    }
                                }
                            }
                        }
                    }
                }
                // Skip the current frame, find the first frame we want to step out to
                // and deoptimize every frame along the way.
                let mut in_current_frame = true;
                while !DebuggableStackFrameIterator::done(frames_it) {
                    'next: {
                        if StackFrame::is_wasm(DebuggableStackFrameIterator::frame(frames_it) as *const StackFrame) {
                            if in_current_frame {
                                in_current_frame = false;
                                break 'next;
                            }
                            // Handle stepping out into Wasm.
                            let wasm_frame =
                                WasmFrame::cast(DebuggableStackFrameIterator::frame(frames_it) as *mut StackFrame);
                            let native_module = WasmFrame::native_module(wasm_frame);
                            let debug_info = NativeModule::GetDebugInfo(native_module);
                            if crate::src::wasm::wasm_debug::DebugInfo::IsFrameBlackboxed(debug_info, wasm_frame) {
                                break 'next;
                            }
                            crate::src::wasm::wasm_debug::DebugInfo::PrepareStepOutTo(debug_info, wasm_frame);
                            return;
                        }
                        let js_frame =
                            JavaScriptFrame::cast(DebuggableStackFrameIterator::frame(frames_it) as *mut StackFrame);
                        if Self::last_step_action(this) == StepInto || Self::step_over_enters_functions(this) {
                            // Deoptimize frame to ensure calls are checked for step-in.
                            Deoptimizer::DeoptimizeFunction(
                                JavaScriptFrame::function(js_frame),
                                lazy_deoptimize_reason::kDebugger,
                                StackFrame::LookupCode(js_frame as *const StackFrame),
                            );
                        }
                        let _inner_scope = rt::scoped(HandleScope::new((*this).isolate_));
                        let mut infos = vector_Handle_SharedFunctionInfo::new();
                        let _infos = rt::guard(&raw mut infos);
                        JavaScriptFrame::GetFunctions(js_frame, &raw mut infos);
                        while !vector_Handle_SharedFunctionInfo::empty(&raw const infos) {
                            'next2: {
                                let info = *vector_Handle_SharedFunctionInfo::back(&raw mut infos);
                                vector_Handle_SharedFunctionInfo::__Cr_pop_back_a6347(&raw mut infos);
                                if in_current_frame {
                                    // We want to step out, so skip the current frame.
                                    in_current_frame = false;
                                    break 'next2;
                                }
                                if Self::IsBlackboxed(
                                    this,
                                    DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(info),
                                ) {
                                    break 'next2;
                                }
                                Self::FloodWithOneShot(this, info, false);
                                (*this).thread_local_.target_frame_count_ = current_frame_count;
                                return;
                            }
                            current_frame_count = current_frame_count.wrapping_sub(1);
                        }
                    }
                    DebuggableStackFrameIterator::Advance(frames_it);
                }
            }
            StepOver | StepInto => {
                if step_action == StepOver {
                    (*this).thread_local_.target_frame_count_ = current_frame_count;
                }
                Self::FloodWithOneShot(this, shared, false);
            }
            _ => {}
        }
    }

    /// Simple function for returning the source positions for active break points.
    /// static
    pub unsafe fn GetSourceBreakLocations(
        isolate: *mut Isolate,
        shared: DirectHandle<SharedFunctionInfo>,
    ) -> DirectHandle<Object> {
        if !SharedFunctionInfo::HasBreakInfo(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow(), isolate) {
            return DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                FactoryBase::<Factory>::internal_undefined_value_cd139(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        let debug_info = DirectHandle::<DebugInfo>::internal_new_T_Isolate_ptr_439a9(
            *optional_Tagged_DebugInfo::__Cr_value_35947(&mut Self::TryGetDebugInfo(
                Isolate::debug(isolate),
                shared.internal_op_deref_const_6bcd5(),
            )),
            isolate,
        );
        if DebugInfo::GetBreakPointCount(debug_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(), isolate) == 0
        {
            return DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                FactoryBase::<Factory>::internal_undefined_value_cd139(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        let locations = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                DebugInfo::GetBreakPointCount(
                    debug_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    isolate,
                ),
                allocation_type::kYoung,
                AllocationHint::new(),
            ),
        );
        let mut count: u32 = 0;
        let break_points_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            DebugInfo::break_points(debug_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow()
                as *const FixedArrayBase,
        ));
        for i in 0..break_points_len {
            if !IsUndefined(TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                DebugInfo::break_points(debug_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow()
                    as *const TaggedArrayBase_FixedArray_Object,
                i,
            )) {
                let break_point_info = internal_Cast_Tagged_Object_SourceLocation_520_19179::<BreakPointInfo>(
                    TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                        DebugInfo::break_points(debug_info.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                            .op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                );
                let break_points = BreakPointInfo::GetBreakPointCount(break_point_info.op_arrow(), isolate);
                if break_points == 0 {
                    continue;
                }
                for _ in 0..break_points {
                    TaggedArrayBase_FixedArray_Object::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
                        locations.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *mut TaggedArrayBase_FixedArray_Object,
                        count,
                        Smi::FromInt(BreakPointInfo::source_position(break_point_info.op_arrow())),
                    );
                    count = count.wrapping_add(1);
                }
            }
        }
        DirectHandle::<Object>::new_T_669::<FixedArray>(locations)
    }

    pub unsafe fn ClearStepping(this: *mut Self) {
        // Clear the various stepping setup.
        Self::ClearOneShot(this);
        Self::ClearMutedLocation(this);
        (*this).thread_local_.last_step_action_ = StepNone;
        (*this).thread_local_.last_statement_position_ = kNoSourcePosition;
        (*this).thread_local_.last_bytecode_offset_ = kFunctionEntryBytecodeOffset;
        Tagged_Object::op_assign(&raw mut (*this).thread_local_.ignore_step_into_function_, Smi::zero().base);
        (*this).thread_local_.fast_forward_to_return_ = false;
        (*this).thread_local_.last_frame_count_ = -1;
        (*this).thread_local_.target_frame_count_ = -1;
        (*this).thread_local_.break_on_next_function_call_ = false;
        (*this).thread_local_.scheduled_break_on_next_function_call_ = EnumSet::<u8, i32>::base_new_a428f();
        Self::clear_restart_frame(this);
        Self::UpdateHookOnFunctionCall(this);
    }

    /// Clear all one-shot instrumentations, but restore break points.
    /// Clears all the one-shot break points that are currently set. Normally this
    /// function is called each time a break point is hit as one shot break points
    /// are used to support stepping.
    pub unsafe fn ClearOneShot(this: *mut Self) {
        // The current implementation just runs through all the breakpoints. When the
        // last break point for a function is removed that function is automatically
        // removed from the list.
        let _scope = rt::scoped(HandleScope::new((*this).isolate_));
        let mut it = DebugInfoCollection_Iterator_::new(&raw mut (*this).debug_infos_);
        while it.HasNext() {
            let debug_info = Handle::<DebugInfo>::internal_new_T_Isolate_ptr_8d6f3(it.Next(), (*this).isolate_);
            Self::ClearBreakPoints(this, debug_info);
            Self::ApplyBreakPoints(this, debug_info);
            DebugInfoCollection_Iterator_::Advance(&raw mut it);
        }
    }

    /// Clear information pertaining to break location muting.
    pub unsafe fn ClearMutedLocation(this: *mut Self) {
        Tagged_Object::op_assign(&raw mut (*this).thread_local_.muted_function_, Smi::zero().base);
        (*this).thread_local_.muted_position_ = -1;
    }

    /// Mute additional pauses from this JavaScript location.
    pub unsafe fn SetMutedLocation(
        this: *mut Self,
        function: DirectHandle<SharedFunctionInfo>,
        location: *const BreakLocation,
    ) {
        Tagged_Object::op_assign(
            &raw mut (*this).thread_local_.muted_function_,
            function.internal_op_deref_const_6bcd5().base.base,
        );
        (*this).thread_local_.muted_position_ = BreakLocation::position(location);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiscardBaselineCodeVisitor_vtable {
    pub VisitThread: unsafe fn(*mut DiscardBaselineCodeVisitor, *mut Isolate, *mut ThreadLocalTop),
    pub destroy: unsafe fn(*mut DiscardBaselineCodeVisitor),
    pub delete: unsafe fn(*mut DiscardBaselineCodeVisitor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiscardBaselineCodeVisitor {
    pub base: ThreadVisitor,
    pub shared_: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
}

pub static DiscardBaselineCodeVisitor_VTABLE: rt::Const<(rt::VTable<DiscardBaselineCodeVisitor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DiscardBaselineCodeVisitor_vtable {
            VisitThread: DiscardBaselineCodeVisitor::VisitThread,
            destroy: DiscardBaselineCodeVisitor::dtor,
            delete: |p0| unsafe {
                DiscardBaselineCodeVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl DiscardBaselineCodeVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ThreadVisitor::dtor(this as *mut ThreadVisitor); }

    #[inline]
    pub unsafe fn new_Tagged_SharedFunctionInfo(
        shared: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    ) -> Self {
        let mut this = Self { base: ThreadVisitor::new(), shared_: shared };
        this.base.vptr = &raw const DiscardBaselineCodeVisitor_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: ThreadVisitor::new(),
            shared_: internal_Tagged_c3d49::<SharedFunctionInfo, Tagged_HeapObject>::new(),
        };
        this.base.vptr = &raw const DiscardBaselineCodeVisitor_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn VisitThread(this: *mut Self, isolate: *mut Isolate, top: *mut ThreadLocalTop) {
        let deopt_all = (*this)
            .shared_
            .base
            .base
            .op_eq::<1>(internal_Tagged_c3d49::<SharedFunctionInfo, Tagged_HeapObject>::new().base.base);
        {
            rt::local!(it, JavaScriptStackFrameIterator);
            JavaScriptStackFrameIterator::ctor_ThreadLocalTop_ptr(it, isolate, top);
            while !JavaScriptStackFrameIterator::done(it) {
                'next: {
                    if !deopt_all
                        && JSFunction::shared(
                            ({
                                let this_1 = JavaScriptStackFrameIterator::frame(it) as *const JavaScriptFrame;
                                JavaScriptFrame::function(this_1)
                            })
                            .op_arrow(),
                        )
                        .base
                        .base
                        .op_ne::<1>((*this).shared_.base.base)
                    {
                        break 'next;
                    }
                    let this_2 = JavaScriptStackFrameIterator::frame(it) as *const JavaScriptFrame;
                    if ((**(this_2 as *const *const JavaScriptFrame_vtable)).type_)(this_2) != StackFrame::BASELINE && {
                        let this_3 = JavaScriptStackFrameIterator::frame(it) as *const JavaScriptFrame;
                        ((**(this_3 as *const *const JavaScriptFrame_vtable)).type_)(this_3)
                    }
                        != StackFrame::INTERPRETED
                    {
                        break 'next;
                    }
                    let code = StackFrame::LookupCode(JavaScriptStackFrameIterator::frame(it) as *const StackFrame);
                    // We need to check CodeKind rather than StackFrame type here since
                    // previous iterations might already patched this baseline code,
                    // but we need to update remaining baseline stack frames as well.
                    if Code::kind(code.op_arrow()) == code_kind::BASELINE {
                        let frame = UnoptimizedJSFrame::internal_cast_StackFrame_ptr_dbdd3(
                            JavaScriptStackFrameIterator::frame(it) as *mut StackFrame,
                        );
                        if (*v8_flags.p()).trace_baseline.to_bool() {
                            PrintF(c"[Sparkplug] discarding on-stack ".as_ptr(), rt::va!());
                            ShortPrint__IO_FILE_ptr::<1>(code.base.base, *stdout.p());
                            PrintF(c"\n".as_ptr(), rt::va!());
                        }
                        let bytecode_offset = Code::GetBytecodeOffsetForBaselinePC(
                            code.op_arrow(),
                            StackFrame::pc(frame as *const StackFrame),
                            UnoptimizedJSFrame::GetBytecodeArray(frame),
                        );
                        let pc_addr = StackFrame::pc_address(frame as *const StackFrame);
                        let advance: usize = if bytecode_offset == kFunctionEntryBytecodeOffset {
                            Code::instruction_start(
                                Builtins::code_handle(
                                    Isolate::builtins(isolate),
                                    builtin::BaselineOutOfLinePrologueDeopt,
                                )
                                .internal_op_arrow_const_e867b()
                                .op_arrow(),
                            )
                        } else {
                            Code::instruction_start(
                                Builtins::code_handle(
                                    Isolate::builtins(isolate),
                                    builtin::InterpreterEnterAtNextBytecode,
                                )
                                .internal_op_arrow_const_e867b()
                                .op_arrow(),
                            )
                        };
                        if FlagValues::cet_compatible.to_bool() {
                            Code::SetMarkedForDeoptimization(
                                StackFrame::LookupCode(frame as *const StackFrame).op_arrow(),
                                isolate,
                                lazy_deoptimize_reason::kDebugger,
                            );
                            Deoptimizer::PatchToJump(*pc_addr, advance);
                        } else {
                            PointerAuthentication::ReplacePC(
                                pc_addr,
                                advance,
                                kSystemPointerSize,
                                StackFrame::iteration_depth(JavaScriptStackFrameIterator::frame(it) as *const StackFrame)
                                    as i32,
                            );
                        }
                        InterpretedFrame::PatchBytecodeOffset(
                            InterpretedFrame::internal_cast_StackFrame_ptr_833ac(
                                JavaScriptStackFrameIterator::Reframe(it) as *mut StackFrame,
                            ),
                            bytecode_offset,
                        );
                    }
                }
                JavaScriptStackFrameIterator::Advance(it);
            }
        }
    }
}

impl Debug {
    pub unsafe fn DiscardBaselineCode(
        this: *mut Self,
        shared: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    ) {
        if (*v8_flags.p()).trace_baseline.to_bool() {
            PrintF(c"[Sparkplug] discarding baseline code for ".as_ptr(), rt::va!());
            ShortPrint__IO_FILE_ptr::<1>(shared.base.base, *stdout.p());
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        let mut visitor = DiscardBaselineCodeVisitor::new_Tagged_SharedFunctionInfo(shared);
        DiscardBaselineCodeVisitor::VisitThread(
            &raw mut visitor,
            (*this).isolate_,
            Isolate::thread_local_top((*this).isolate_),
        );
        ThreadManager::IterateArchivedThreads(
            Isolate::thread_manager((*this).isolate_),
            &raw mut visitor as *mut ThreadVisitor,
        );
        // TODO(v8:11429): Avoid this heap walk somehow.
        rt::local!(iterator, HeapObjectIterator);
        HeapObjectIterator::ctor(iterator, Isolate::heap((*this).isolate_), HeapObjectIterator::kNoFiltering);
        let _iterator = rt::guard(iterator);
        let trampoline =
            Builtins::code_handle(Isolate::builtins((*this).isolate_), builtin::InterpreterEntryTrampoline);
        SharedFunctionInfo::FlushBaselineCode(shared.op_arrow());
        let mut obj = HeapObjectIterator::Next(iterator);
        while !obj.is_null() {
            if IsJSFunction_Tagged_HeapObject(obj) {
                let fun = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<JSFunction>(
                    obj,
                    SourceLocation::CurrentIfDebug(),
                );
                if JSFunction::shared(fun.op_arrow()).base.base.op_eq::<1>(shared.base.base)
                    && JSFunction::ActiveTierIsBaseline(
                        fun.op_arrow(),
                        IsolateForSandbox::new_Isolate((*this).isolate_),
                    )
                {
                    JSFunction::UpdateCode(
                        fun.op_arrow(),
                        (*this).isolate_,
                        trampoline.internal_op_deref_const_a21ff(),
                        UPDATE_WRITE_BARRIER,
                    );
                }
            }
            obj = HeapObjectIterator::Next(iterator);
        }
    }

    pub unsafe fn DiscardAllBaselineCode(this: *mut Self) {
        if (*v8_flags.p()).trace_baseline.to_bool() {
            PrintF(c"[Sparkplug] discarding all baseline code\n".as_ptr(), rt::va!());
        }
        let mut visitor = DiscardBaselineCodeVisitor::new();
        DiscardBaselineCodeVisitor::VisitThread(
            &raw mut visitor,
            (*this).isolate_,
            Isolate::thread_local_top((*this).isolate_),
        );
        rt::local!(iterator, HeapObjectIterator);
        HeapObjectIterator::ctor(iterator, Isolate::heap((*this).isolate_), HeapObjectIterator::kNoFiltering);
        let _iterator = rt::guard(iterator);
        let trampoline =
            Builtins::code_handle(Isolate::builtins((*this).isolate_), builtin::InterpreterEntryTrampoline);
        ThreadManager::IterateArchivedThreads(
            Isolate::thread_manager((*this).isolate_),
            &raw mut visitor as *mut ThreadVisitor,
        );
        let mut obj = HeapObjectIterator::Next(iterator);
        while !obj.is_null() {
            if IsJSFunction_Tagged_HeapObject(obj) {
                let fun = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<JSFunction>(
                    obj,
                    SourceLocation::CurrentIfDebug(),
                );
                if JSFunction::ActiveTierIsBaseline(fun.op_arrow(), IsolateForSandbox::new_Isolate((*this).isolate_)) {
                    JSFunction::UpdateCode(
                        fun.op_arrow(),
                        (*this).isolate_,
                        trampoline.internal_op_deref_const_a21ff(),
                        UPDATE_WRITE_BARRIER,
                    );
                }
            } else if IsSharedFunctionInfo_Tagged_HeapObject(obj) {
                let shared = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SharedFunctionInfo>(
                    obj,
                    SourceLocation::CurrentIfDebug(),
                );
                if SharedFunctionInfo::HasBaselineCode(shared.op_arrow()) {
                    SharedFunctionInfo::FlushBaselineCode(shared.op_arrow());
                }
            }
            obj = HeapObjectIterator::Next(iterator);
        }
    }

    pub unsafe fn DeoptimizeFunction(this: *mut Self, shared: DirectHandle<SharedFunctionInfo>) {
        if SharedFunctionInfo::HasBaselineCode(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            Self::DiscardBaselineCode(this, shared.internal_op_deref_const_6bcd5());
        }
        Deoptimizer::DeoptimizeAllOptimizedCodeWithFunction((*this).isolate_, shared);
    }

    pub unsafe fn PrepareFunctionForDebugExecution(this: *mut Self, shared: DirectHandle<SharedFunctionInfo>) {
        // To prepare bytecode for debugging, we already need to have the debug
        // info (containing the debug copy) upfront, but since we do not recompile,
        // preparing for break points cannot fail.
        let debug_info = DirectHandle::<DebugInfo>::internal_new_T_Isolate_ptr_439a9(
            *optional_Tagged_DebugInfo::__Cr_value_35947(&mut Self::TryGetDebugInfo(
                this,
                shared.internal_op_deref_const_6bcd5(),
            )),
            (*this).isolate_,
        );
        let flags = DebugInfo::flags(debug_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(), kRelaxedLoad);
        let needs_deopt_for_break_info =
            DebugInfo::HasBreakInfo(debug_info.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                && !flags.deoptimized_for_break_info();
        if flags.prepared_for_debug_execution() && !needs_deopt_for_break_info {
            return;
        }
        // Ensure all optimized code (and inlined callers) are deoptimized. We only
        // mark deoptimized_for_break_info when HasBreakInfo() is true so that an
        // earlier side-effect check does not prevent subsequent deoptimization when
        // break info is added later.
        if !flags.deoptimized_for_break_info() {
            if DebugInfo::CanBreakAtEntry(debug_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
                // Deopt everything in case the function is inlined anywhere.
                Deoptimizer::DeoptimizeAll((*this).isolate_);
                Self::DiscardAllBaselineCode(this);
            } else {
                Self::DeoptimizeFunction(this, shared);
            }
            if DebugInfo::HasBreakInfo(debug_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
                DebugInfo::set_flags(
                    debug_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    DebugInfo::flags(debug_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(), kRelaxedLoad)
                        .with_deoptimized_for_break_info(true),
                    kRelaxedStore,
                );
            }
        }
        if flags.prepared_for_debug_execution() {
            return;
        }
        if SharedFunctionInfo::HasBytecodeArray(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            SharedFunctionInfo::InstallDebugBytecode(shared, (*this).isolate_);
        }
        if DebugInfo::CanBreakAtEntry(debug_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            Self::InstallDebugBreakTrampoline(this);
        } else {
            // Update PCs on the stack to point to recompiled code.
            rt::local!(redirect_visitor, RedirectActiveFunctions);
            RedirectActiveFunctions::ctor(
                redirect_visitor,
                (*this).isolate_,
                shared.internal_op_deref_const_6bcd5(),
                redirect_active_functions_mode::kUseDebugBytecode,
            );
            RedirectActiveFunctions::VisitThread(
                redirect_visitor,
                (*this).isolate_,
                Isolate::thread_local_top((*this).isolate_),
            );
            ThreadManager::IterateArchivedThreads(
                Isolate::thread_manager((*this).isolate_),
                redirect_visitor as *mut ThreadVisitor,
            );
        }
        DebugInfo::set_flags(
            debug_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            DebugInfo::flags(debug_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(), kRelaxedLoad)
                .with_prepared_for_debug_execution(true),
            kRelaxedStore,
        );
    }
}

pub unsafe fn IsJSFunctionAndNeedsTrampoline(isolate: *mut Isolate, maybe_function: Tagged_Object) -> bool {
    if !IsJSFunction(maybe_function) {
        return false;
    }
    let mut debug_info = Debug::TryGetDebugInfo(
        Isolate::debug(isolate),
        JSFunction::shared(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
                maybe_function,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
        ),
    );
    debug_info.base.base.base.base.base.__Cr_has_value_const_bef97()
        && DebugInfo::CanBreakAtEntry((*optional_Tagged_DebugInfo::__Cr_value_f7c19(&raw mut debug_info)).op_arrow())
}

impl Debug {
    pub unsafe fn InstallDebugBreakTrampoline(this: *mut Self) {
        // Check the list of debug infos whether the debug break trampoline needs to
        // be installed. If that's the case, iterate the heap for functions to rewire
        // to the trampoline.
        // If there is a breakpoint at function entry, we need to install trampoline.
        let mut needs_to_use_trampoline = false;
        // If there we break at entry to an api callback, we need to clear ICs.
        let mut needs_to_clear_ic = false;
        let mut it = DebugInfoCollection_Iterator_::new(&raw mut (*this).debug_infos_);
        while it.HasNext() {
            let debug_info = it.Next();
            if DebugInfo::CanBreakAtEntry(debug_info.op_arrow()) {
                needs_to_use_trampoline = true;
                if SharedFunctionInfo::IsApiFunction(DebugInfo::shared(debug_info.op_arrow()).op_arrow()) {
                    needs_to_clear_ic = true;
                    break;
                }
            }
            DebugInfoCollection_Iterator_::Advance(&raw mut it);
        }
        if !needs_to_use_trampoline {
            return;
        }
        let _scope = rt::scoped(HandleScope::new((*this).isolate_));
        let trampoline = DirectHandle::<Code>::internal_new_T_674_f08ef(Builtins::code_handle(
            Isolate::builtins((*this).isolate_),
            builtin::DebugBreakTrampoline,
        ));
        let mut needs_compile = vector_Handle_JSFunction::new();
        let _needs_compile = rt::guard(&raw mut needs_compile);
        let mut needs_instantiate = vector_7679::new();
        let _needs_instantiate = rt::guard(&raw mut needs_instantiate);
        {
            // Deduplicate {needs_instantiate} by recording all collected AccessorPairs.
            rt::local!(recorded, set_Tagged_AccessorPair);
            set_Tagged_AccessorPair::ctor(recorded);
            let _recorded = rt::guard(recorded);
            rt::local!(iterator, HeapObjectIterator);
            HeapObjectIterator::ctor(iterator, Isolate::heap((*this).isolate_), HeapObjectIterator::kNoFiltering);
            let _iterator = rt::guard(iterator);
            let mut obj = HeapObjectIterator::Next(iterator);
            while !obj.is_null() {
                if needs_to_clear_ic && IsFeedbackVector_Tagged_HeapObject(obj) {
                    FeedbackVector::ClearSlots(
                        internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<FeedbackVector>(
                            obj,
                            SourceLocation::CurrentIfDebug(),
                        )
                        .op_arrow(),
                        (*this).isolate_,
                    );
                } else if IsJSFunctionAndNeedsTrampoline(
                    (*this).isolate_,
                    Tagged_Object::new_TaggedImpl_1_usize(obj.base),
                ) {
                    let fun = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<JSFunction>(
                        obj,
                        SourceLocation::CurrentIfDebug(),
                    );
                    if !JSFunction::is_compiled(fun.op_arrow(), IsolateForSandbox::new_Isolate((*this).isolate_)) {
                        vector_Handle_JSFunction::__Cr_push_back_T_780bf(
                            &raw mut needs_compile,
                            internal_handle_T_Isolate_ptr_72_3c72b::<JSFunction>(fun, (*this).isolate_),
                        );
                    } else {
                        JSFunction::UpdateCode(
                            fun.op_arrow(),
                            (*this).isolate_,
                            trampoline.internal_op_deref_const_6bcd5(),
                            UPDATE_WRITE_BARRIER,
                        );
                    }
                } else if IsJSObject_Tagged_HeapObject(obj) {
                    let object = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<JSObject>(
                        obj,
                        SourceLocation::CurrentIfDebug(),
                    );
                    let descriptors = Map::instance_descriptors_AcquireLoadTag(
                        HeapObject::map(object.op_arrow() as *const HeapObject).op_arrow(),
                        kAcquireLoad,
                    );
                    let mut range_1 =
                        Map::IterateOwnDescriptors(HeapObject::map(object.op_arrow() as *const HeapObject).op_arrow());
                    let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
                    let end_1 = InternalIndex_Range::end(&raw mut range_1);
                    while begin_1.op_ne(end_1) {
                        'next: {
                            let i = InternalIndex::op_deref(&raw mut begin_1);
                            if DescriptorArray::GetDetails(descriptors.op_arrow(), i).kind() == property_kind::kAccessor
                            {
                                let value = DescriptorArray::GetStrongValue(descriptors.op_arrow(), i);
                                if !IsAccessorPair(value) {
                                    break 'next;
                                }
                                let accessor_pair = internal_Cast_Tagged_Object_SourceLocation_520_19179::<AccessorPair>(
                                    value,
                                    SourceLocation::CurrentIfDebug(),
                                );
                                if !IsFunctionTemplateInfo(AccessorPair::getter(accessor_pair.op_arrow()))
                                    && !IsFunctionTemplateInfo(AccessorPair::setter(accessor_pair.op_arrow()))
                                {
                                    break 'next;
                                }
                                if __Cr_op_ne_T_T_76893::<
                                    internal_Tagged_c3d49<AccessorPair, Tagged_HeapObject>,
                                    __tree_node_Tagged_AccessorPair_void_ptr,
                                >(
                                    set_Tagged_AccessorPair::find_Tagged_AccessorPair_ref(
                                        recorded,
                                        &raw const accessor_pair,
                                    ),
                                    set_Tagged_AccessorPair::__Cr_end_f4c17::<__tree_node_Tagged_AccessorPair_void_ptr>(
                                        recorded,
                                    ),
                                ) {
                                    break 'next;
                                }
                                vector_7679::__Cr_emplace_back_T_T_1091_e37cb(
                                    &raw mut needs_instantiate,
                                    internal_handle_T_Isolate_ptr_72_3c72b::<AccessorPair>(
                                        accessor_pair,
                                        (*this).isolate_,
                                    ),
                                    internal_handle_T_Isolate_ptr_72_3c72b::<NativeContext>(
                                        *optional_Tagged_NativeContext::__Cr_value_35947(
                                            &mut JSReceiver::GetCreationContext(object.op_arrow() as *const JSReceiver),
                                        ),
                                        (*this).isolate_,
                                    ),
                                );
                                set_Tagged_AccessorPair::insert_Tagged_AccessorPair_ref(
                                    recorded,
                                    &raw const accessor_pair,
                                );
                            }
                        }
                        InternalIndex::op_inc(&raw mut begin_1);
                    }
                }
                obj = HeapObjectIterator::Next(iterator);
            }
        }
        // Forcibly instantiate all lazy accessor pairs to make sure that they
        // properly hit the debug break trampoline.
        for tuple in rt::values(
            vector_7679::begin(&raw mut needs_instantiate).__i_,
            vector_7679::end(&raw mut needs_instantiate).__i_,
        ) {
            let accessor_pair = DirectHandle::<AccessorPair>::internal_new_T_674_f08ef(tuple.first);
            let native_context = DirectHandle::<NativeContext>::internal_new_T_674_f08ef(tuple.second);
            let getter = DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(AccessorPair::GetComponent(
                (*this).isolate_,
                native_context,
                accessor_pair,
                ACCESSOR_GETTER,
            ));
            if IsJSFunctionAndNeedsTrampoline((*this).isolate_, getter.internal_op_deref_const_1a7e3()) {
                JSFunction::UpdateCode(
                    internal_Cast_T_SourceLocation_520_cef79::<Object, JSFunction>(
                        getter,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow()
                    .internal_op_arrow_const_e867b()
                    .op_arrow(),
                    (*this).isolate_,
                    trampoline.internal_op_deref_const_6bcd5(),
                    UPDATE_WRITE_BARRIER,
                );
            }
            let setter = DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(AccessorPair::GetComponent(
                (*this).isolate_,
                native_context,
                accessor_pair,
                ACCESSOR_SETTER,
            ));
            if IsJSFunctionAndNeedsTrampoline((*this).isolate_, setter.internal_op_deref_const_1a7e3()) {
                JSFunction::UpdateCode(
                    internal_Cast_T_SourceLocation_520_cef79::<Object, JSFunction>(
                        setter,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow()
                    .internal_op_arrow_const_e867b()
                    .op_arrow(),
                    (*this).isolate_,
                    trampoline.internal_op_deref_const_6bcd5(),
                    UPDATE_WRITE_BARRIER,
                );
            }
        }
        // By overwriting the function code with DebugBreakTrampoline, which tailcalls
        // to shared code, we bypass CompileLazy. Perform CompileLazy here instead.
        let mut begin_3 = vector_Handle_JSFunction::begin(&raw mut needs_compile);
        let end_3 = vector_Handle_JSFunction::end(&raw mut needs_compile);
        while !__Cr_op_eq_T_T_bc68b::<Handle<JSFunction>>(begin_3, end_3) {
            let fun = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(*begin_3.op_deref());
            let mut is_compiled_scope = IsCompiledScope::new();
            Compiler::Compile((*this).isolate_, fun, Compiler::CLEAR_EXCEPTION, &raw mut is_compiled_scope);
            JSFunction::UpdateCode(
                fun.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                (*this).isolate_,
                trampoline.internal_op_deref_const_6bcd5(),
                UPDATE_WRITE_BARRIER,
            );
            __wrap_iter::<*mut Handle<JSFunction>>::__Cr_op_inc_0be8d(&raw mut begin_3);
        }
    }
}

pub unsafe fn FindBreakablePositions(
    debug_info: Handle<DebugInfo>,
    start_position: i32,
    end_position: i32,
    locations: *mut __Cr_vector_BreakLocation_dc3ae,
) {
    rt::local!(it, BreakIterator);
    BreakIterator::ctor(it, debug_info);
    let _it = rt::guard(it);
    while !BreakIterator::Done(it) {
        if BreakIterator::GetDebugBreakType(it) != DEBUG_BREAK_SLOT_AT_SUSPEND
            && BreakIterator::position(it) >= start_position
            && BreakIterator::position(it) < end_position
        {
            __Cr_vector_BreakLocation_dc3ae::__Cr_push_back_T_6da8b(
                locations,
                &mut BreakIterator::GetBreakLocation(it),
            );
        }
        BreakIterator::Next(it);
    }
}

pub unsafe fn CompileTopLevel(
    isolate: *mut Isolate,
    script: Handle<Script>,
    result: *mut MaybeHandle<SharedFunctionInfo>,
) -> bool {
    if !Script::is_host(script.internal_op_arrow_const_e867b().op_arrow()) {
        return false;
    }
    let mut compile_state = UnoptimizedCompileState::new();
    let _compile_state = rt::guard(&raw mut compile_state);
    rt::local!(reusable_state, ReusableUnoptimizedCompileState);
    ReusableUnoptimizedCompileState::ctor(reusable_state, isolate);
    let _reusable_state = rt::guard(reusable_state);
    let mut flags = UnoptimizedCompileFlags::ForScriptCompile(isolate, script.internal_op_deref_const_a21ff());
    UnoptimizedCompileFlags::set_is_reparse(&raw mut flags, true);
    rt::local!(parse_info, ParseInfo);
    ParseInfo::ctor(parse_info, isolate, flags, &raw mut compile_state, reusable_state);
    let _parse_info = rt::guard(parse_info);
    let mut is_compiled_scope = IsCompiledScope::new();
    let maybe_result = Compiler::CompileToplevel(parse_info, script, isolate, &raw mut is_compiled_scope);
    if maybe_result.base.is_null() {
        if Isolate::has_exception(isolate) {
            Isolate::clear_exception(isolate);
        }
        return false;
    }
    if !result.is_null() {
        *result = maybe_result;
    }
    true
}

impl Debug {
    pub unsafe fn GetPossibleBreakpoints(
        this: *mut Self,
        script: Handle<Script>,
        start_position: i32,
        end_position: i32,
        restrict_to_function: bool,
        locations: *mut __Cr_vector_BreakLocation_dc3ae,
    ) -> bool {
        if restrict_to_function {
            let result = Self::FindInnermostContainingFunctionInfo(this, script, start_position);
            if IsUndefined(result.internal_op_deref_const_2e33d()) {
                return false;
            }
            // Make sure the function has set up the debug info.
            let shared = internal_Cast_T_SourceLocation_520_d4b93::<Object, SharedFunctionInfo>(
                result,
                SourceLocation::CurrentIfDebug(),
            );
            if !Self::EnsureBreakInfo(this, shared) {
                return false;
            }
            Self::PrepareFunctionForDebugExecution(
                this,
                DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared),
            );
            let debug_info = Handle::<DebugInfo>::internal_new_T_Isolate_ptr_8d6f3(
                *optional_Tagged_DebugInfo::__Cr_value_35947(&mut Self::TryGetDebugInfo(
                    this,
                    shared.internal_op_deref_const_a21ff(),
                )),
                (*this).isolate_,
            );
            FindBreakablePositions(debug_info, start_position, end_position, locations);
            return true;
        }
        let _scope = rt::scoped(HandleScope::new((*this).isolate_));
        let mut candidates = vector_Handle_SharedFunctionInfo::new();
        let _candidates = rt::guard(&raw mut candidates);
        if !Self::FindSharedFunctionInfosIntersectingRange(
            this,
            script,
            start_position,
            end_position,
            &raw mut candidates,
        ) {
            return false;
        }
        for candidate in rt::each(
            vector_Handle_SharedFunctionInfo::begin(&raw mut candidates).__i_,
            vector_Handle_SharedFunctionInfo::end(&raw mut candidates).__i_,
        ) {
            rt::check!(
                SharedFunctionInfo::HasBreakInfo(
                    (*candidate).internal_op_arrow_const_e867b().op_arrow(),
                    (*this).isolate_
                ),
                V8_Fatal,
                c"candidate->HasBreakInfo(isolate_)"
            );
            let debug_info = Handle::<DebugInfo>::internal_new_T_Isolate_ptr_8d6f3(
                *optional_Tagged_DebugInfo::__Cr_value_35947(&mut Self::TryGetDebugInfo(
                    this,
                    (*candidate).internal_op_deref_const_a21ff(),
                )),
                (*this).isolate_,
            );
            FindBreakablePositions(debug_info, start_position, end_position, locations);
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedFunctionInfoFinder {
    pub current_candidate_: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    pub current_candidate_closure_: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
    pub current_start_position_: i32,
    pub target_position_: i32,
}

impl SharedFunctionInfoFinder {
    #[inline]
    pub unsafe fn new(target_position: i32) -> Self {
        Self {
            current_candidate_: internal_Tagged_c3d49::<SharedFunctionInfo, Tagged_HeapObject>::new(),
            current_candidate_closure_: internal_Tagged_c3d49::<JSFunction, Tagged_HeapObject>::new(),
            current_start_position_: kNoSourcePosition,
            target_position_: target_position,
        }
    }

    #[inline]
    pub unsafe fn NewCandidate(
        this: *mut Self,
        shared: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
        closure: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
    ) {
        if !SharedFunctionInfo::IsSubjectToDebugging(shared.op_arrow()) {
            return;
        }
        let mut start_position = SharedFunctionInfo::function_token_position(shared.op_arrow());
        if start_position == kNoSourcePosition {
            start_position = SharedFunctionInfo::StartPosition(shared.op_arrow());
        }
        if start_position > (*this).target_position_ {
            return;
        }
        if (*this).target_position_ >= SharedFunctionInfo::EndPosition(shared.op_arrow()) {
            // The SharedFunctionInfo::EndPosition() is generally exclusive, but there
            // are assumptions in various places in the debugger that for script level
            // (toplevel function) there's an end position that is technically outside
            // the script. It might be worth revisiting the overall design here at
            // some point in the future.
            if !SharedFunctionInfo::is_toplevel(shared.op_arrow())
                || (*this).target_position_ > SharedFunctionInfo::EndPosition(shared.op_arrow())
            {
                return;
            }
        }
        if !(*this).current_candidate_.base.is_null() {
            if (*this).current_start_position_ == start_position
                && SharedFunctionInfo::EndPosition(shared.op_arrow())
                    == SharedFunctionInfo::EndPosition((*this).current_candidate_.op_arrow())
            {
                // If we already have a matching closure, do not throw it away.
                if !(*this).current_candidate_closure_.base.is_null() && closure.base.is_null() {
                    return;
                }
                // If a top-level function contains only one function
                // declaration the source for the top-level and the function
                // is the same. In that case prefer the non top-level function.
                if !SharedFunctionInfo::is_toplevel((*this).current_candidate_.op_arrow())
                    && SharedFunctionInfo::is_toplevel(shared.op_arrow())
                {
                    return;
                }
            } else if start_position < (*this).current_start_position_
                || SharedFunctionInfo::EndPosition((*this).current_candidate_.op_arrow())
                    < SharedFunctionInfo::EndPosition(shared.op_arrow())
            {
                return;
            }
        }
        (*this).current_start_position_ = start_position;
        (*this).current_candidate_ = shared;
        (*this).current_candidate_closure_ = closure;
    }

    #[inline]
    pub unsafe fn Result_(this: *mut Self) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        (*this).current_candidate_
    }
}

pub unsafe fn FindSharedFunctionInfoCandidate(
    position: i32,
    script: DirectHandle<Script>,
    isolate: *mut Isolate,
) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
    let mut finder = SharedFunctionInfoFinder::new(position);
    rt::local!(iterator, SharedFunctionInfo_ScriptIterator);
    SharedFunctionInfo_ScriptIterator::ctor_Isolate_ptr(iterator, isolate, script.internal_op_deref_const_6bcd5());
    let mut info = SharedFunctionInfo_ScriptIterator::Next(iterator);
    while !info.base.is_null() {
        SharedFunctionInfoFinder::NewCandidate(
            &raw mut finder,
            info,
            internal_Tagged_c3d49::<JSFunction, Tagged_HeapObject>::new(),
        );
        info = SharedFunctionInfo_ScriptIterator::Next(iterator);
    }
    SharedFunctionInfoFinder::Result_(&raw mut finder)
}

impl Debug {
    pub unsafe fn FindClosestSharedFunctionInfoFromPosition(
        this: *mut Self,
        position: i32,
        script: Handle<Script>,
        outer_shared: Handle<SharedFunctionInfo>,
    ) -> Handle<SharedFunctionInfo> {
        let outer_debug_info = Handle::<DebugInfo>::internal_new_T_Isolate_ptr_8d6f3(
            *optional_Tagged_DebugInfo::__Cr_value_35947(&mut Self::TryGetDebugInfo(
                this,
                outer_shared.internal_op_deref_const_a21ff(),
            )),
            (*this).isolate_,
        );
        rt::check!(
            DebugInfo::HasBreakInfo(outer_debug_info.internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"outer_debug_info->HasBreakInfo()"
        );
        let mut closest_position = Self::FindBreakablePosition(this, outer_debug_info, position);
        let mut closest_candidate = outer_shared;
        if closest_position == position {
            return outer_shared;
        }
        let start_position = SharedFunctionInfo::StartPosition(outer_shared.internal_op_arrow_const_e867b().op_arrow());
        let end_position = SharedFunctionInfo::EndPosition(outer_shared.internal_op_arrow_const_e867b().op_arrow());
        if start_position == end_position {
            return outer_shared;
        }
        // If the outer function has no breakable position at or after the requested
        // position, FindBreakablePosition() returns the last breakable position of
        // the outer function (or its start position if it has no breakable positions
        // at all), which comes before the requested position. In that case, search
        // for nested functions until the end of the outer function instead.
        if closest_position < position {
            closest_position = end_position;
        }
        let mut candidates = vector_Handle_SharedFunctionInfo::new();
        let _candidates = rt::guard(&raw mut candidates);
        // Find all shared function infos of functions that are intersecting from
        // the requested position until the end of the enclosing function.
        if !Self::FindSharedFunctionInfosIntersectingRange(
            this,
            script,
            position,
            closest_position,
            &raw mut candidates,
        ) {
            return outer_shared;
        }
        for candidate in rt::values(
            vector_Handle_SharedFunctionInfo::begin(&raw mut candidates).__i_,
            vector_Handle_SharedFunctionInfo::end(&raw mut candidates).__i_,
        ) {
            let debug_info = Handle::<DebugInfo>::internal_new_T_Isolate_ptr_8d6f3(
                *optional_Tagged_DebugInfo::__Cr_value_35947(&mut Self::TryGetDebugInfo(
                    this,
                    candidate.internal_op_deref_const_a21ff(),
                )),
                (*this).isolate_,
            );
            rt::check!(
                DebugInfo::HasBreakInfo(debug_info.internal_op_arrow_const_e867b().op_arrow()),
                V8_Fatal,
                c"debug_info->HasBreakInfo()"
            );
            let candidate_position = Self::FindBreakablePosition(this, debug_info, position);
            if candidate_position >= position && candidate_position < closest_position {
                closest_position = candidate_position;
                closest_candidate = candidate;
            }
            if closest_position == position {
                break;
            }
        }
        closest_candidate
    }

    pub unsafe fn FindSharedFunctionInfosIntersectingRange(
        this: *mut Self,
        script: Handle<Script>,
        start_position: i32,
        end_position: i32,
        intersecting_shared: *mut vector_Handle_SharedFunctionInfo,
    ) -> bool {
        let mut candidateSubsumesRange = false;
        let mut triedTopLevelCompile = false;
        loop {
            let mut candidates = vector_Handle_SharedFunctionInfo::new();
            let _candidates = rt::guard(&raw mut candidates);
            let mut compiled_scopes = vector_IsCompiledScope::new();
            let _compiled_scopes = rt::guard(&raw mut compiled_scopes);
            {
                rt::local!(iterator, SharedFunctionInfo_ScriptIterator);
                SharedFunctionInfo_ScriptIterator::ctor_Isolate_ptr(
                    iterator,
                    (*this).isolate_,
                    script.internal_op_deref_const_a21ff(),
                );
                let mut info = SharedFunctionInfo_ScriptIterator::Next(iterator);
                while !info.base.is_null() {
                    'next: {
                        if SharedFunctionInfo::EndPosition(info.op_arrow()) < start_position
                            || SharedFunctionInfo::StartPosition(info.op_arrow()) >= end_position
                        {
                            break 'next;
                        }
                        candidateSubsumesRange |= SharedFunctionInfo::StartPosition(info.op_arrow()) <= start_position
                            && SharedFunctionInfo::EndPosition(info.op_arrow()) >= end_position;
                        if !SharedFunctionInfo::IsSubjectToDebugging(info.op_arrow()) {
                            break 'next;
                        }
                        if !SharedFunctionInfo::is_compiled(info.op_arrow())
                            && !SharedFunctionInfo::allows_lazy_compilation(info.op_arrow())
                        {
                            break 'next;
                        }
                        vector_Handle_SharedFunctionInfo::__Cr_push_back_T_780bf(
                            &raw mut candidates,
                            internal_handle_T_Isolate_ptr_72_3c72b::<SharedFunctionInfo>(info, (*this).isolate_),
                        );
                    }
                    info = SharedFunctionInfo_ScriptIterator::Next(iterator);
                }
            }
            if !triedTopLevelCompile
                && !candidateSubsumesRange
                && *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                    Script::infos(script.internal_op_arrow_const_e867b().op_arrow()).op_arrow()
                        as *const FixedArrayBase,
                )) > 0
            {
                let shared = Self::GetTopLevelWithRecompile(this, script, &raw mut triedTopLevelCompile);
                if shared.is_null() {
                    return false;
                }
                if triedTopLevelCompile {
                    continue;
                }
            }
            let mut was_compiled = false;
            for candidate in rt::each(
                vector_Handle_SharedFunctionInfo::begin(&raw mut candidates).__i_,
                vector_Handle_SharedFunctionInfo::end(&raw mut candidates).__i_,
            ) {
                let mut is_compiled_scope = SharedFunctionInfo::is_compiled_scope_Isolate(
                    (*candidate).internal_op_arrow_const_e867b().op_arrow(),
                    (*this).isolate_,
                );
                if !is_compiled_scope.is_compiled() {
                    // InstructionStream that cannot be compiled lazily are internal and not
                    // debuggable.
                    if !Compiler::Compile_Handle_SharedFunctionInfo(
                        (*this).isolate_,
                        *candidate,
                        Compiler::CLEAR_EXCEPTION,
                        &raw mut is_compiled_scope,
                        StrongAlias::<CreateSourcePositionsTag, bool>::base_new_T_68e01(false),
                    ) {
                        return false;
                    } else {
                        was_compiled = true;
                    }
                }
                vector_IsCompiledScope::__Cr_push_back_T_7444b(&raw mut compiled_scopes, is_compiled_scope);
                if !Self::EnsureBreakInfo(this, *candidate) {
                    return false;
                }
                Self::PrepareFunctionForDebugExecution(
                    this,
                    DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(*candidate),
                );
            }
            if was_compiled {
                continue;
            }
            vector_Handle_SharedFunctionInfo::__Cr_op_assign_T_3184f(intersecting_shared, &raw mut candidates);
            return true;
        }
    }

    pub unsafe fn GetTopLevelWithRecompile(
        this: *mut Self,
        script: Handle<Script>,
        did_compile: *mut bool,
    ) -> MaybeDirectHandle<SharedFunctionInfo> {
        let maybeToplevel = TaggedArrayBase_WeakFixedArray_MaybeObject::internal_get_u32_const_15473(
            Script::infos(script.internal_op_arrow_const_e867b().op_arrow()).op_arrow()
                as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
            kFunctionLiteralIdTopLevel as u32,
        );
        let mut heap_object = Tagged_HeapObject::new();
        let topLevelInfoExists = maybeToplevel
            .base
            .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                &raw mut heap_object,
            )
            && !IsUndefined_Tagged_HeapObject(heap_object);
        if topLevelInfoExists {
            if !did_compile.is_null() {
                *did_compile = false;
            }
            return MaybeDirectHandle::<SharedFunctionInfo>::new_T_259::<SharedFunctionInfo>(
                internal_direct_handle_T_Isolate_ptr_140_6c2a3::<SharedFunctionInfo>(
                    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SharedFunctionInfo>(
                        heap_object,
                        SourceLocation::CurrentIfDebug(),
                    ),
                    (*this).isolate_,
                ),
            );
        }
        let mut shared = MaybeHandle::<SharedFunctionInfo>::new();
        CompileTopLevel((*this).isolate_, script, &raw mut shared);
        if !did_compile.is_null() {
            *did_compile = true;
        }
        MaybeDirectHandle::<SharedFunctionInfo>::internal_new_T_271_1b3f5(shared)
    }

    /// This function is used in FunctionNameUsing* tests.
    /// We need to find a SFI for a literal that may not yet have been compiled yet,
    /// and there may not be a JSFunction referencing it. Find the SFI closest to
    /// the given position, compile it to reveal possible inner SFIs and repeat.
    /// While we are at this, also ensure code with debug break slots so that we do
    /// not have to compile a SFI without JSFunction, which is paifu for those that
    /// cannot be compiled without context (need to find outer compilable SFI etc.)
    pub unsafe fn FindInnermostContainingFunctionInfo(
        this: *mut Self,
        script: Handle<Script>,
        position: i32,
    ) -> Handle<Object> {
        let mut iteration: i32 = 0;
        'outer: loop {
            'next: {
                // Go through all shared function infos associated with this script to
                // find the innermost function containing this position.
                // If there is no shared function info for this script at all, there is
                // no point in looking for it by walking the heap.

                let shared = FindSharedFunctionInfoCandidate(
                    position,
                    DirectHandle::<Script>::internal_new_T_674_f08ef(script),
                    (*this).isolate_,
                );
                if shared.base.is_null() {
                    if iteration > 0 {
                        break 'outer;
                    }
                    // It might be that the shared function info is not available as the
                    // top level functions are removed due to the GC. Try to recompile
                    // the top level functions.
                    let success = CompileTopLevel(
                        (*this).isolate_,
                        script,
                        std::ptr::null_mut::<MaybeHandle<SharedFunctionInfo>>(),
                    );
                    if !success {
                        break 'outer;
                    }
                    break 'next;
                }
                // We found it if it's already compiled.
                let mut is_compiled_scope =
                    SharedFunctionInfo::is_compiled_scope_Isolate(shared.op_arrow(), (*this).isolate_);
                if is_compiled_scope.is_compiled() {
                    let shared_handle =
                        Handle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_8d6f3(shared, (*this).isolate_);
                    // If the iteration count is larger than 1, we had to compile the outer
                    // function in order to create this shared function info. So there can
                    // be no JSFunction referencing it. We can anticipate creating a debug
                    // info while bypassing PrepareFunctionForDebugExecution.
                    if iteration > 1 {
                        Self::CreateBreakInfo(
                            this,
                            DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared_handle),
                        );
                    }
                    return Handle::<Object>::new_T_172::<SharedFunctionInfo>(shared_handle);
                }
                // If not, compile to reveal inner functions.
                let _scope = rt::scoped(HandleScope::new((*this).isolate_));
                // InstructionStream that cannot be compiled lazily are internal and not
                // debuggable.
                if !Compiler::Compile_Handle_SharedFunctionInfo(
                    (*this).isolate_,
                    internal_handle_T_Isolate_ptr_72_3c72b::<SharedFunctionInfo>(shared, (*this).isolate_),
                    Compiler::CLEAR_EXCEPTION,
                    &raw mut is_compiled_scope,
                    StrongAlias::<CreateSourcePositionsTag, bool>::base_new_T_68e01(false),
                ) {
                    break 'outer;
                }
            }
            iteration = iteration.wrapping_add(1);
        }
        Handle::<Object>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
            Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>,
        ))
    }

    /// Returns whether the operation succeeded.
    /// Ensures the debug information is present for shared.
    pub unsafe fn EnsureBreakInfo(this: *mut Self, shared: Handle<SharedFunctionInfo>) -> bool {
        // Return if we already have the break info for shared.
        if SharedFunctionInfo::HasBreakInfo(shared.internal_op_arrow_const_e867b().op_arrow(), (*this).isolate_) {
            return true;
        }
        if !SharedFunctionInfo::IsSubjectToDebugging(shared.internal_op_arrow_const_e867b().op_arrow())
            && !Self::CanBreakAtEntry(this, DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared))
        {
            return false;
        }
        let mut is_compiled_scope = SharedFunctionInfo::is_compiled_scope_Isolate(
            shared.internal_op_arrow_const_e867b().op_arrow(),
            (*this).isolate_,
        );
        if !is_compiled_scope.is_compiled()
            && !Compiler::Compile_Handle_SharedFunctionInfo(
                (*this).isolate_,
                shared,
                Compiler::CLEAR_EXCEPTION,
                &raw mut is_compiled_scope,
                StrongAlias::<CreateSourcePositionsTag, bool>::base_new_T_68e01(true),
            )
        {
            return false;
        }
        Self::CreateBreakInfo(this, DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared))
    }

    pub unsafe fn CreateBreakInfo(this: *mut Self, shared: DirectHandle<SharedFunctionInfo>) -> bool {
        let _scope = rt::scoped(HandleScope::new((*this).isolate_));
        SharedFunctionInfo::EnsureSourcePositionsAvailable((*this).isolate_, shared);
        if SharedFunctionInfo::HasBytecodeArray(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            && !BytecodeArray::HasSourcePositionTable(
                SharedFunctionInfo::GetBytecodeArray_Isolate(
                    shared.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    (*this).isolate_,
                )
                .op_arrow(),
            )
        {
            return false;
        }
        let debug_info = DirectHandle::<DebugInfo>::internal_new_T_674_f08ef(Self::GetOrCreateDebugInfo(this, shared));
        // Initialize with break information.

        let factory = Isolate::factory((*this).isolate_);
        let break_points = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                factory as *mut FactoryBase<Factory>,
                DebugInfo::kEstimatedNofBreakPointsInFunction as u32,
                allocation_type::kYoung,
                AllocationHint::new(),
            ),
        );
        let mut flags =
            DebugInfo::flags(debug_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(), kRelaxedLoad)
                .with_has_break_info(true);
        if Self::CanBreakAtEntry(this, shared) {
            flags = flags.with_can_break_at_entry(true);
        }
        DebugInfo::set_flags(debug_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(), flags, kRelaxedStore);
        DebugInfo::set_break_points(
            debug_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            break_points.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        true
    }

    pub unsafe fn GetOrCreateDebugInfo(this: *mut Self, shared: DirectHandle<SharedFunctionInfo>) -> Handle<DebugInfo> {
        let mut di = DebugInfoCollection::Find(&raw const (*this).debug_infos_, shared.internal_op_deref_const_6bcd5());
        if di.__Cr_to_bool_const_b2e93() {
            return internal_handle_T_Isolate_ptr_72_3c72b::<DebugInfo>(
                *optional_Tagged_DebugInfo::__Cr_value_f7c19(&raw mut di),
                (*this).isolate_,
            );
        }
        let debug_info = Factory::NewDebugInfo(Isolate::factory((*this).isolate_), shared);
        DebugInfoCollection::Insert(
            &raw mut (*this).debug_infos_,
            shared.internal_op_deref_const_6bcd5(),
            debug_info.internal_op_deref_const_a21ff(),
        );
        debug_info
    }

    pub unsafe fn InstallCoverageInfo(
        this: *mut Self,
        shared: DirectHandle<SharedFunctionInfo>,
        coverage_info: DirectHandle<CoverageInfo>,
    ) {
        let debug_info = DirectHandle::<DebugInfo>::internal_new_T_674_f08ef(Self::GetOrCreateDebugInfo(this, shared));
        DebugInfo::set_flags(
            debug_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            DebugInfo::flags(debug_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(), kRelaxedLoad)
                .with_has_coverage_info(true),
            kRelaxedStore,
        );
        DebugInfo::set_coverage_info(
            debug_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Union_CoverageInfo_Undefined::internal_new_T_674_418ab::<CoverageInfo>(
                coverage_info.internal_op_deref_const_6bcd5(),
            ),
            UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn RemoveAllCoverageInfos(this: *mut Self) {
        {
            rt::temp!(t_1, __Cr_function_fn_1f131);
            __Cr_function_fn_1f131::__Cr_ctor_Lambda_void_Lambda_647_1a549(
                t_1.p(),
                Debug_RemoveAllCoverageInfos_Lambda { this_: this },
            );
            Self::ClearAllDebugInfos(this, t_1.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Debug_RemoveAllCoverageInfos_Lambda {
    pub this_: *mut Debug,
}

impl Debug_RemoveAllCoverageInfos_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, info: DirectHandle<DebugInfo>) {
        DebugInfo::ClearCoverageInfo(
            info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            (*(*this).this_).isolate_,
        );
    }
}

impl Debug {
    pub unsafe fn ClearAllDebuggerHints(this: *mut Self) {
        {
            rt::temp!(t_1, __Cr_function_fn_1f131);
            __Cr_function_fn_1f131::__Cr_ctor_Lambda_void_Lambda_647_15023(
                t_1.p(),
                Debug_ClearAllDebuggerHints_Lambda { _empty: 0 },
            );
            Self::ClearAllDebugInfos(this, t_1.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Debug_ClearAllDebuggerHints_Lambda {
    pub _empty: u8,
}

impl Debug_ClearAllDebuggerHints_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, info: DirectHandle<DebugInfo>) {
        DebugInfo::set_debugger_hints(
            info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            DebugInfo_DebuggerHints::new(0),
        );
    }
}

impl Debug {
    pub unsafe fn ClearAllDebugInfos(this: *mut Self, clear_function: *const __Cr_function_fn_1f131) {
        let _scope = rt::scoped(HandleScope::new((*this).isolate_));
        let mut it = DebugInfoCollection_Iterator_::new(&raw mut (*this).debug_infos_);
        while it.HasNext() {
            let debug_info = Handle::<DebugInfo>::internal_new_T_Isolate_ptr_8d6f3(it.Next(), (*this).isolate_);
            __Cr_function_fn_1f131::__Cr_call_T_const_031c3(clear_function, debug_info);
            if DebugInfo::IsEmpty(debug_info.internal_op_arrow_const_e867b().op_arrow()) {
                DebugInfoCollection_Iterator_::DeleteNext(&raw mut it);
            }
            DebugInfoCollection_Iterator_::Advance(&raw mut it);
        }
    }

    pub unsafe fn RemoveBreakInfoAndMaybeFree(this: *mut Self, debug_info: DirectHandle<DebugInfo>) {
        DebugInfo::ClearBreakInfo(debug_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(), (*this).isolate_);
        if DebugInfo::IsEmpty(debug_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            DebugInfoCollection::DeleteSlow(
                &raw mut (*this).debug_infos_,
                DebugInfo::shared(debug_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            );
        }
    }

    /// Check whether this frame is just about to return.
    pub unsafe fn IsBreakAtReturn(this: *mut Self, frame: *mut JavaScriptFrame) -> bool {
        let _scope = rt::scoped(HandleScope::new((*this).isolate_));
        // Get the executing function in which the debug break occurred.
        let shared = DirectHandle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_439a9(
            JSFunction::shared(JavaScriptFrame::function(frame).op_arrow()),
            (*this).isolate_,
        );
        // With no debug info there are no break points, so we can't be at a return.
        let mut debug_info = Handle::<DebugInfo>::new();
        if !ToHandle(
            (*this).isolate_,
            Self::TryGetDebugInfo(this, shared.internal_op_deref_const_6bcd5()),
            &raw mut debug_info,
        ) || !DebugInfo::HasBreakInfo(debug_info.internal_op_arrow_const_e867b().op_arrow())
        {
            return false;
        }
        let location = BreakLocation::FromFrame(debug_info, frame);
        BreakLocation::IsReturn(&raw const location)
    }

    /// Scripts handling.
    pub unsafe fn GetLoadedScripts(this: *mut Self) -> DirectHandle<FixedArray> {
        Heap::CollectAllGarbage(
            Isolate::heap((*this).isolate_),
            Flags::<u8, u8>::base_new_T_a7beb(gc_flag::kNoFlags),
            garbage_collection_reason::kDebugger,
            kNoGCCallbackFlags,
            StrongAlias::<PerformHeapLimitCheckTag, bool>::base_new_T_68e01(true),
        );
        let factory = Isolate::factory((*this).isolate_);
        if !IsWeakArrayList_Tagged_HeapObject(Factory::script_list(factory).internal_op_deref_const_a21ff().base) {
            return DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_empty_fixed_array_fccb0(factory as *mut FactoryBase<Factory>),
            );
        }
        let array = internal_Cast_T_SourceLocation_520_d4b93::<WeakArrayList, WeakArrayList>(
            Factory::script_list(factory),
            SourceLocation::CurrentIfDebug(),
        );
        let array_length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut WeakArrayList::length(
            array.internal_op_arrow_const_e867b().op_arrow(),
        ));
        let results = FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
            factory as *mut FactoryBase<Factory>,
            array_length,
            allocation_type::kYoung,
            AllocationHint::new(),
        );
        let mut length: i32 = 0;
        {
            rt::local!(iterator, Script_Iterator_);
            Script_Iterator_::ctor(iterator, (*this).isolate_);
            let mut script = Script_Iterator_::Next(iterator);
            while !script.base.is_null() {
                if Script::HasValidSource(script.op_arrow()) {
                    TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                        results.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                        length as u32,
                        Tagged_Object::new_TaggedImpl_1_usize(script.base.base),
                        kDefaultMode,
                    );
                    length = length.wrapping_add(1);
                }
                script = Script_Iterator_::Next(iterator);
            }
        }
        DirectHandle::<FixedArray>::internal_new_T_674_f08ef(FixedArray::RightTrimOrEmpty_Handle(
            (*this).isolate_,
            results,
            length as u32,
        ))
    }

    /// DebugInfo accessors.
    pub unsafe fn TryGetDebugInfo(
        this: *mut Self,
        sfi: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    ) -> optional_Tagged_DebugInfo {
        DebugInfoCollection::Find(&raw const (*this).debug_infos_, sfi)
    }

    pub unsafe fn HasDebugInfo(
        this: *mut Self,
        sfi: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    ) -> bool {
        Self::TryGetDebugInfo(this, sfi).base.base.base.base.base.__Cr_has_value_const_bef97()
    }

    pub unsafe fn HasCoverageInfo(
        this: *mut Self,
        sfi: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    ) -> bool {
        let mut debug_info = Self::TryGetDebugInfo(this, sfi);
        if debug_info.__Cr_to_bool_const_b2e93() {
            return DebugInfo::HasCoverageInfo(
                (*optional_Tagged_DebugInfo::__Cr_value_f7c19(&raw mut debug_info)).op_arrow(),
            );
        }
        false
    }

    pub unsafe fn HasBreakInfo(
        this: *mut Self,
        sfi: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    ) -> bool {
        let mut debug_info = Self::TryGetDebugInfo(this, sfi);
        if debug_info.__Cr_to_bool_const_b2e93() {
            return DebugInfo::HasBreakInfo(
                (*optional_Tagged_DebugInfo::__Cr_value_f7c19(&raw mut debug_info)).op_arrow(),
            );
        }
        false
    }

    pub unsafe fn BreakAtEntry(
        this: *mut Self,
        sfi: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    ) -> bool {
        let mut debug_info = Self::TryGetDebugInfo(this, sfi);
        if debug_info.__Cr_to_bool_const_b2e93() {
            return DebugInfo::BreakAtEntry(
                (*optional_Tagged_DebugInfo::__Cr_value_f7c19(&raw mut debug_info)).op_arrow(),
            );
        }
        false
    }

    pub unsafe fn OnThrow(
        this: *mut Self,
        exception: DirectHandle<Object>,
        is_stack_overflow: bool,
    ) -> __Cr_optional_15d95<Tagged_Object> {
        if Self::in_debug_scope(this) || Self::ignore_events(this) {
            return __Cr_optional_15d95::<Tagged_Object>::__Cr_new_0c043();
        }
        // Temporarily clear any exception to allow evaluating
        // JavaScript from the debug event handler.
        let _scope = rt::scoped(HandleScope::new((*this).isolate_));
        {
            let mut exception_scope =
                __Cr_optional_695cf::<Isolate_ExceptionScope, __optional_move_base_ExceptionScope_0>::__Cr_new_5e35f();
            let _exception_scope = rt::guard(&raw mut exception_scope);
            if Isolate::has_exception((*this).isolate_) {
                __Cr_optional_695cf::<Isolate_ExceptionScope, __optional_move_base_ExceptionScope_0>::__Cr_emplace_Isolate_ptr_ref_0_Isolate_ptr_ref_467_80816(&raw mut exception_scope, &raw mut (*this).isolate_);
            }
            let catch_type = Isolate::PredictExceptionCatcher((*this).isolate_);
            Self::OnException(
                this,
                exception,
                MaybeDirectHandle::<JSPromise>::new(),
                if catch_type == Isolate::CAUGHT_BY_ASYNC_AWAIT || catch_type == Isolate::CAUGHT_BY_PROMISE {
                    kPromiseRejection
                } else {
                    kException
                },
                is_stack_overflow,
            );
        }
        // If the OnException handler requested frame restart or termination, then
        // indicate this to our caller Isolate::Throw so it can deal with it
        // immediately instead of throwing the original exception.
        if Self::IsRestartFrameScheduled(this) {
            return __Cr_optional_15d95::<Tagged_Object>::__Cr_new_T_389_124fd(Isolate::TerminateExecution(
                (*this).isolate_,
            ));
        }
        if StackGuard::CheckTerminateExecution(Isolate::stack_guard((*this).isolate_)) {
            StackGuard::ClearTerminateExecution(Isolate::stack_guard((*this).isolate_));
            return __Cr_optional_15d95::<Tagged_Object>::__Cr_new_T_389_124fd(Isolate::TerminateExecution(
                (*this).isolate_,
            ));
        }
        Self::PrepareStepOnThrow(this);
        __Cr_optional_15d95::<Tagged_Object>::__Cr_new_0c043()
    }

    pub unsafe fn OnPromiseReject(this: *mut Self, promise: DirectHandle<Object>, value: DirectHandle<Object>) {
        if Self::in_debug_scope(this) || Self::ignore_events(this) {
            return;
        }
        let mut maybe_promise = MaybeDirectHandle::<JSPromise>::new();
        if IsJSPromise(promise.internal_op_deref_const_1a7e3()) {
            let js_promise = internal_Cast_T_SourceLocation_520_cef79::<Object, JSPromise>(
                promise,
                SourceLocation::CurrentIfDebug(),
            );
            if JSPromise::is_silent(js_promise.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
                return;
            }
            maybe_promise = MaybeDirectHandle::<JSPromise>::new_T_259::<JSPromise>(js_promise);
        }
        Self::OnException(this, value, maybe_promise, kPromiseRejection, false);
    }

    pub unsafe fn IsFrameBlackboxed(this: *mut Self, frame: *mut JavaScriptFrame) -> bool {
        let _scope = rt::scoped(HandleScope::new((*this).isolate_));
        let mut infos = vector_Handle_SharedFunctionInfo::new();
        let _infos = rt::guard(&raw mut infos);
        JavaScriptFrame::GetFunctions(frame, &raw mut infos);
        for info in rt::each(
            vector_Handle_SharedFunctionInfo::begin(&raw mut infos).__i_,
            vector_Handle_SharedFunctionInfo::end(&raw mut infos).__i_,
        ) {
            if !Self::IsBlackboxed(this, DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(*info)) {
                return false;
            }
        }
        true
    }

    pub unsafe fn OnException(
        this: *mut Self,
        exception: DirectHandle<Object>,
        promise: MaybeDirectHandle<JSPromise>,
        exception_type: ExceptionType,
        is_stack_overflow: bool,
    ) {
        // Do not trigger exception event on stack overflow. We cannot perform
        // anything useful for debugging in that situation.
        if is_stack_overflow {
            return;
        }
        // Return if the event has nowhere to go.
        if (*this).debug_delegate_.is_null() {
            return;
        }
        // Return if we are not interested in exception events.
        if !(*this).break_on_caught_exception_ && !(*this).break_on_uncaught_exception_ {
            return;
        }
        let _scope = rt::scoped(HandleScope::new((*this).isolate_));
        let mut all_frames_ignored = true;
        let mut is_debuggable = false;
        let uncaught: bool = {
            rt::temp!(t_1, __Cr_function_703b7<*const __policy_storage, *mut Isolate_PromiseHandler>);
            !Isolate::WalkCallStackAndPromiseTree((*this).isolate_, promise, {
                __Cr_function_703b7::<*const __policy_storage, *mut Isolate_PromiseHandler>::__Cr_ctor_Lambda_void_Lambda_647_be29c(t_1.p(), Debug_OnException_Lambda { this_: this, all_frames_ignored: &raw mut all_frames_ignored, is_debuggable: &raw mut is_debuggable });
                t_1.live()
            })
        };
        if all_frames_ignored || !is_debuggable {
            return;
        }
        if !uncaught {
            if !(*this).break_on_caught_exception_ {
                return;
            }
        } else if !(*this).break_on_uncaught_exception_ {
            return;
        }
        {
            rt::local!(it, StackFrameIterator);
            StackFrameIterator::ctor(it, (*this).isolate_);
            'outer: while !StackFrameIteratorBase::done(it as *const StackFrameIteratorBase) {
                'next: {
                    if StackFrame::is_javascript(StackFrameIterator::frame(it)) {
                        let frame = JavaScriptFrame::cast(StackFrameIterator::frame(it));
                        rt::local!(summaries, FrameSummaries);
                        ((**(frame as *const *const CommonFrameWithJSLinkage_vtable)).Summarize)(
                            summaries,
                            frame as *const CommonFrameWithJSLinkage,
                            rt::same_bytes(StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true)),
                        );
                        let _summaries = rt::guard(summaries);
                        if FrameSummaries::size(summaries) == 0 {
                            break 'next;
                        }
                        let summary = SmallVector_FrameSummary_3::back(&raw mut (*summaries).frames);
                        let shared = DirectHandle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_439a9(
                            JSFunction::shared(
                                FrameSummary_JavaScriptFrameSummary::function(FrameSummary::AsJavaScript(summary))
                                    .internal_op_arrow_const_e867b()
                                    .op_arrow(),
                            ),
                            (*this).isolate_,
                        );
                        if SharedFunctionInfo::IsSubjectToDebugging(
                            shared.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        ) {
                            let mut debug_info = Handle::<DebugInfo>::new();
                            let mut break_locations = __Cr_vector_BreakLocation_dc3ae::new();
                            let _break_locations = rt::guard(&raw mut break_locations);
                            if ToHandle(
                                (*this).isolate_,
                                Self::TryGetDebugInfo(this, shared.internal_op_deref_const_6bcd5()),
                                &raw mut debug_info,
                            ) && DebugInfo::HasBreakInfo(debug_info.internal_op_arrow_const_e867b().op_arrow())
                            {
                                // Enter the debugger.
                                rt::local!(debug_scope, DebugScope);
                                DebugScope::ctor(debug_scope, this);
                                let _debug_scope = rt::guard(debug_scope);
                                BreakLocation::AllAtCurrentStatement(debug_info, frame, &raw mut break_locations);
                            }
                            if Self::IsMutedAtAnyBreakLocation(this, shared, &raw const break_locations) {
                                return;
                            }
                            // Stop at first debuggable function
                            break 'outer;
                        }
                    } else if StackFrame::is_wasm(StackFrameIterator::frame(it)) {
                        let frame = WasmFrame::cast(StackFrameIterator::frame(it)) as *const WasmFrame;
                        let top_wasm_position: i32 = {
                            rt::temp!(t_2, FrameSummary);
                            FrameSummary::GetInnermost(t_2.p(), frame as *const CommonFrame);
                            FrameSummary_WasmFrameSummary::SourcePosition(FrameSummary::AsWasm(t_2.live()))
                        };
                        if Self::IsMutedAtWasmLocation(this, WasmFrame::script(frame), top_wasm_position) {
                            return;
                        }
                        // Wasm is always subject to debugging
                        break 'outer;
                    }
                }
                StackFrameIterator::Advance(it);
            }
            if StackFrameIteratorBase::done(it as *const StackFrameIteratorBase) {
                // Do not trigger an event with an empty stack.
                return;
            }
        }
        rt::local!(debug_scope, DebugScope);
        DebugScope::ctor(debug_scope, this);
        let _debug_scope_2 = rt::guard(debug_scope);
        let _no_recursive_break = rt::scoped(DisableBreak::new(this, true));
        // An API call inside a restricted API_INTERRUPT (e.g. v8::Script::Compile
        // syntax error) can throw with JS frames on the stack and pause here when
        // pause-on-exceptions is active. All optimized JS frames were already
        // lazy-deoptimized above, so re-allow side effects for ExceptionThrown /
        // pause inspection.
        rt::local!(allow_side_effects, AllowSideEffectsInInterruptHandler);
        AllowSideEffectsInInterruptHandler::ctor_Isolate_ptr(allow_side_effects, (*this).isolate_);
        let _allow_side_effects = rt::guard(allow_side_effects);
        let mut promise_object = DirectHandle::<Object>::new();
        if !promise.internal_ToHandle_T_const_282_02e1b::<Object>(&raw mut promise_object) {
            promise_object = DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                FactoryBase::<Factory>::internal_undefined_value_cd139(
                    Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
                ),
            );
        }
        (*this).thread_local_.step_over_enters_functions_ = false;
        ((**((*this).debug_delegate_ as *const *const DebugDelegate_vtable)).ExceptionThrown)(
            (*this).debug_delegate_,
            rt::same_bytes(Utils::ToLocal_Handle_NativeContext(Isolate::native_context((*this).isolate_))),
            rt::same_bytes(Utils::ToLocal_DirectHandle_Object(exception)),
            rt::same_bytes(Utils::ToLocal_DirectHandle_Object(promise_object)),
            uncaught,
            exception_type,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Debug_OnException_Lambda {
    pub this_: *mut Debug,
    pub all_frames_ignored: *mut bool,
    pub is_debuggable: *mut bool,
}

impl Debug_OnException_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, handler: Isolate_PromiseHandler) {
        if !handler.async_ {
            *(*this).is_debuggable = true;
        } else if !*(*this).is_debuggable {
            // Don't bother checking ignore listing if there are no debuggable
            // frames on the callstack
            return;
        }
        *(*this).all_frames_ignored = *(*this).all_frames_ignored
            && Debug::IsBlackboxed(
                (*this).this_,
                internal_direct_handle_T_Isolate_ptr_140_6c2a3::<SharedFunctionInfo>(
                    handler.function_info,
                    (*(*this).this_).isolate_,
                ),
            );
    }
}

impl Debug {
    /// Debug event triggers.
    pub unsafe fn OnDebugBreak(
        this: *mut Self,
        break_points_hit: DirectHandle<FixedArray>,
        lastStepAction: StepAction,
        mut break_reasons: EnumSet<u8, i32>,
    ) {
        // The caller provided for DebugScope.
        // Bail out if there is no listener for this event
        if Self::ignore_events(this) {
            return;
        }
        if (*this).debug_delegate_.is_null() {
            return;
        }
        let _scope = rt::scoped(HandleScope::new((*this).isolate_));
        let _no_recursive_break = rt::scoped(DisableBreak::new(this, true));
        let mut inspector_break_points_hit = vector_i32::new();
        let _inspector_break_points_hit = rt::guard(&raw mut inspector_break_points_hit);
        // This array contains breakpoints installed using JS debug API.
        let break_points_hit_count =
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                break_points_hit.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
            ));
        for i in 0..break_points_hit_count {
            let break_point = internal_Cast_Tagged_Object_SourceLocation_520_19179::<BreakPoint>(
                TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    break_points_hit.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase_FixedArray_Object,
                    i,
                ),
                SourceLocation::CurrentIfDebug(),
            );
            vector_i32::__Cr_push_back_T_780bf(
                &raw mut inspector_break_points_hit,
                BreakPoint::id(break_point.op_arrow()),
            );
        }
        if lastStepAction != StepNone {
            EnumSet::<u8, i32>::base_Add_T_7c411(&raw mut break_reasons, break_reason::kStep);
        }
        (*this).thread_local_.step_over_enters_functions_ = false;
        ((**((*this).debug_delegate_ as *const *const DebugDelegate_vtable)).BreakProgramRequested)(
            (*this).debug_delegate_,
            rt::same_bytes(Utils::ToLocal_Handle_NativeContext(Isolate::native_context((*this).isolate_))),
            &raw const inspector_break_points_hit,
            rt::same_bytes(break_reasons),
        );
    }

    /// Must only be called for breaks that are caused purely by stepping (i.e.
    /// not by breakpoints, debugger statements, scheduled pauses, asserts, ...)
    /// after stepping was cleared. If the current location is covered by the skip
    /// list of the last StepInto/StepOver, stepping is re-armed and true is
    /// returned. In that case the caller must not pause.
    pub unsafe fn ContinueSteppingIfSkipped(this: *mut Self, last_step_action: StepAction) -> bool {
        // The skip list only applies to StepInto and StepOver.
        if last_step_action != StepOver && last_step_action != StepInto {
            return false;
        }
        if Self::ignore_events(this) || (*this).debug_delegate_.is_null() {
            return false;
        }
        let _scope = rt::scoped(HandleScope::new((*this).isolate_));
        if !Self::ShouldBeSkipped(this) {
            return false;
        }
        Self::PrepareStep(this, last_step_action);
        true
    }
}

pub unsafe fn GetDebugLocation(script: DirectHandle<Script>, source_position: i32) -> Location {
    let mut info = Script_PositionInfo::new();
    Script::GetPositionInfo_DirectHandle_Script(
        script,
        source_position,
        &raw mut info,
        script_offset_flag::kWithOffset,
    );
    // V8 provides ScriptCompiler::CompileFunction method which takes
    // expression and compile it as anonymous function like (function() ..
    // expression ..). To produce correct locations for stmts inside of this
    // expression V8 compile this function with negative offset. Instead of stmt
    // position blackboxing use function start position which is negative in
    // described case.
    {
        rt::local!(v_1, Location);
        Location::ctor_i32(v_1, info.line.max(0), info.column.max(0));
        *v_1
    }
}

impl Debug {
    pub unsafe fn IsFunctionBlackboxed(this: *mut Self, script: DirectHandle<Script>, start: i32, end: i32) -> bool {
        let start_location = GetDebugLocation(script, start);
        let end_location = GetDebugLocation(script, end);
        ((**((*this).debug_delegate_ as *const *const DebugDelegate_vtable)).IsFunctionBlackboxed)(
            (*this).debug_delegate_,
            rt::same_bytes(ToApiHandle::<crate::src::debug::debug_interface::Script>(
                DirectHandle::<Object>::new_T_669::<Script>(script),
            )),
            &raw const start_location,
            &raw const end_location,
        )
    }

    pub unsafe fn ShouldEnterFunction(this: *mut Self, shared: DirectHandle<SharedFunctionInfo>) -> bool {
        if (*this).debug_delegate_.is_null()
            || !SharedFunctionInfo::IsSubjectToDebugging(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            || !IsScript_Tagged_HeapObject(SharedFunctionInfo::script(
                shared.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ))
        {
            return false;
        }
        let _while_processing = rt::scoped(SuppressDebug::new(this));
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate_));
        rt::local!(no_interrupts, PostponeInterruptsScope);
        PostponeInterruptsScope::ctor(no_interrupts, (*this).isolate_, StackGuard::ALL_INTERRUPTS);
        let _no_interrupts = rt::guard(no_interrupts);
        let _no_recursive_break = rt::scoped(DisableBreak::new(this, true));
        let script = DirectHandle::<Script>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                SharedFunctionInfo::script(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            (*this).isolate_,
        );
        ((**((*this).debug_delegate_ as *const *const DebugDelegate_vtable)).ShouldEnterFunction)(
            (*this).debug_delegate_,
            rt::same_bytes(ToApiHandle::<crate::src::debug::debug_interface::Script>(
                DirectHandle::<Object>::new_T_669::<Script>(script),
            )),
            &GetDebugLocation(
                script,
                SharedFunctionInfo::StartPosition(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            ),
            &GetDebugLocation(
                script,
                SharedFunctionInfo::EndPosition(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            ),
        )
    }

    pub unsafe fn IsBlackboxed(this: *mut Self, shared: DirectHandle<SharedFunctionInfo>) -> bool {
        if (*this).debug_delegate_.is_null() {
            return !SharedFunctionInfo::IsSubjectToDebugging(
                shared.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            );
        }
        let debug_info = DirectHandle::<DebugInfo>::internal_new_T_674_f08ef(Self::GetOrCreateDebugInfo(this, shared));
        if !DebugInfo::computed_debug_is_blackboxed(debug_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            let mut is_blackboxed =
                !SharedFunctionInfo::IsSubjectToDebugging(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                    || !IsScript_Tagged_HeapObject(SharedFunctionInfo::script(
                        shared.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    ));
            if !is_blackboxed {
                let _while_processing = rt::scoped(SuppressDebug::new(this));
                let _handle_scope = rt::scoped(HandleScope::new((*this).isolate_));
                rt::local!(no_interrupts, PostponeInterruptsScope);
                PostponeInterruptsScope::ctor(no_interrupts, (*this).isolate_, StackGuard::ALL_INTERRUPTS);
                let _no_interrupts = rt::guard(no_interrupts);
                let _no_recursive_break = rt::scoped(DisableBreak::new(this, true));
                let script = DirectHandle::<Script>::internal_new_T_Isolate_ptr_439a9(
                    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                        SharedFunctionInfo::script(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    (*this).isolate_,
                );
                is_blackboxed = Self::IsFunctionBlackboxed(
                    this,
                    script,
                    SharedFunctionInfo::StartPosition(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    SharedFunctionInfo::EndPosition(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                );
            }
            DebugInfo::set_debug_is_blackboxed(
                debug_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                is_blackboxed,
            );
            DebugInfo::set_computed_debug_is_blackboxed(
                debug_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                true,
            );
        }
        DebugInfo::debug_is_blackboxed(debug_info.op_arrow().internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn ShouldBeSkipped(this: *mut Self) -> bool {
        let _while_processing = rt::scoped(SuppressDebug::new(this));
        rt::local!(no_interrupts, PostponeInterruptsScope);
        PostponeInterruptsScope::ctor(no_interrupts, (*this).isolate_, StackGuard::ALL_INTERRUPTS);
        let _no_interrupts = rt::guard(no_interrupts);
        let _no_recursive_break = rt::scoped(DisableBreak::new(this, true));
        rt::local!(iterator, DebuggableStackFrameIterator);
        DebuggableStackFrameIterator::ctor(iterator, (*this).isolate_);
        rt::local!(summary, FrameSummary);
        DebuggableStackFrameIterator::GetTopValidFrame(summary, iterator);
        let _summary = rt::guard(summary);
        let script_obj = DirectHandle::<Object>::internal_new_T_674_f08ef(FrameSummary::script(summary));
        if !IsScript(script_obj.internal_op_deref_const_1a7e3()) {
            return false;
        }
        let script =
            internal_Cast_T_SourceLocation_520_cef79::<Object, Script>(script_obj, SourceLocation::CurrentIfDebug());
        FrameSummary::EnsureSourcePositionsAvailable(summary);
        let source_position = FrameSummary::SourcePosition(summary);
        let mut info = Script_PositionInfo::new();
        Script::GetPositionInfo_DirectHandle_Script(
            script,
            source_position,
            &raw mut info,
            script_offset_flag::kWithOffset,
        );
        ((**((*this).debug_delegate_ as *const *const DebugDelegate_vtable)).ShouldBeSkipped)(
            (*this).debug_delegate_,
            rt::same_bytes(ToApiHandle::<crate::src::debug::debug_interface::Script>(
                DirectHandle::<Object>::new_T_669::<Script>(script),
            )),
            info.line,
            info.column,
        )
    }

    /// Walks the call stack to see if any frames are not ignore listed.
    pub unsafe fn AllFramesOnStackAreBlackboxed(this: *mut Self) -> bool {
        let _scope = rt::scoped(HandleScope::new((*this).isolate_));
        {
            rt::local!(it, StackFrameIterator);
            StackFrameIterator::ctor_Isolate_ptr_ThreadLocalTop_ptr(
                it,
                (*this).isolate_,
                Isolate::thread_local_top((*this).isolate_),
            );
            while !StackFrameIteratorBase::done(it as *const StackFrameIteratorBase) {
                let frame = StackFrameIterator::frame(it);
                if StackFrame::is_javascript(frame) && !Self::IsFrameBlackboxed(this, JavaScriptFrame::cast(frame)) {
                    return false;
                }
                StackFrameIterator::Advance(it);
            }
        }
        true
    }

    pub unsafe fn CanBreakAtEntry(this: *mut Self, shared: DirectHandle<SharedFunctionInfo>) -> bool {
        // Allow break at entry for builtin functions.
        if SharedFunctionInfo::native(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            || SharedFunctionInfo::IsApiFunction(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        {
            // Functions that are subject to debugging can have regular breakpoints.
            return true;
        }
        false
    }

    pub unsafe fn OnCompileError(this: *mut Self, script: DirectHandle<Script>) {
        Self::ProcessCompileEvent(this, true, script);
    }

    pub unsafe fn OnAfterCompile(this: *mut Self, script: DirectHandle<Script>) {
        Self::ProcessCompileEvent(this, false, script);
    }

    pub unsafe fn ProcessCompileEvent(this: *mut Self, has_compile_error: bool, script: DirectHandle<Script>) {
        // Ignore temporary scripts.
        if Script::id(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()) == Script::kTemporaryScriptId {
            return;
        }
        if !Script::IsSubjectToDebugging(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            return;
        }
        if !Isolate::context((*this).isolate_).base.is_null() {
            let debug_context_id =
                Context::debug_context_id(Isolate::raw_native_context((*this).isolate_).op_arrow() as *const Context)
                    .base;
            if IsSmi_Tagged_Object(debug_context_id) && Smi::ToInt(debug_context_id) > 0 {
                Self::RecordScriptContext(this, script);
            }
        }
        if Self::ignore_events(this) {
            return;
        }
        if (*this).debug_delegate_.is_null() {
            return;
        }
        let _while_processing = rt::scoped(SuppressDebug::new(this));
        rt::local!(debug_scope, DebugScope);
        DebugScope::ctor(debug_scope, this);
        let _debug_scope = rt::guard(debug_scope);
        let _scope = rt::scoped(HandleScope::new((*this).isolate_));
        let _no_recursive_break = rt::scoped(DisableBreak::new(this, true));
        rt::local!(allow_script, AllowJavascriptExecution);
        AllowJavascriptExecution::ctor_Isolate_ptr(allow_script, (*this).isolate_);
        let _allow_script = rt::guard(allow_script);
        rt::local!(allow_side_effects, AllowSideEffectsInInterruptHandler);
        AllowSideEffectsInInterruptHandler::ctor_Isolate_ptr(allow_side_effects, (*this).isolate_);
        let _allow_side_effects = rt::guard(allow_side_effects);
        ((**((*this).debug_delegate_ as *const *const DebugDelegate_vtable)).ScriptCompiled)(
            (*this).debug_delegate_,
            rt::same_bytes(ToApiHandle::<crate::src::debug::debug_interface::Script>(
                DirectHandle::<Object>::new_T_669::<Script>(script),
            )),
            has_compile_error,
        );
    }

    /// Return the number of virtual frames below debugger entry.
    pub unsafe fn CurrentFrameCount(this: *mut Self) -> i32 {
        rt::local!(it, DebuggableStackFrameIterator);
        DebuggableStackFrameIterator::ctor(it, (*this).isolate_);
        if Self::break_frame_id(this) != NO_ID {
            // Skip to break frame.
            while !DebuggableStackFrameIterator::done(it)
                && StackFrame::id(DebuggableStackFrameIterator::frame(it) as *const StackFrame)
                    != Self::break_frame_id(this)
            {
                DebuggableStackFrameIterator::Advance(it);
            }
        }
        let mut counter: i32 = 0;
        while !DebuggableStackFrameIterator::done(it) {
            counter = counter.wrapping_add(DebuggableStackFrameIterator::FrameFunctionCount(it));
            DebuggableStackFrameIterator::Advance(it);
        }
        counter
    }

    pub unsafe fn SetDebugDelegate(this: *mut Self, delegate: *mut DebugDelegate) {
        (*this).debug_delegate_ = delegate;
        Self::UpdateState(this);
    }

    pub unsafe fn UpdateState(this: *mut Self) {
        let mut is_active = !(*this).debug_delegate_.is_null();
        if is_active == __atomic_base_bool_0::to_bool(&raw const (*this).is_active_.base) {
            return;
        }
        if is_active {
            // Note that the debug context could have already been loaded to
            // bootstrap test cases.
            CompilationCache::DisableScriptAndEval(Isolate::compilation_cache((*this).isolate_));
            Isolate::CollectSourcePositionsForAllBytecodeArrays((*this).isolate_);
            is_active = true;
        } else {
            CompilationCache::EnableScriptAndEval(Isolate::compilation_cache((*this).isolate_));
            Self::Unload(this);
        }
        __Cr_atomic_d82f7::<bool, __atomic_base_bool_0>::op_assign(&raw mut (*this).is_active_, is_active);
        Isolate::PromiseHookStateUpdated((*this).isolate_);
    }

    pub unsafe fn UpdateHookOnFunctionCall(this: *mut Self) {
        (*this).hook_on_function_call_ = (*this).thread_local_.last_step_action_ == StepInto
            || Self::step_over_enters_functions(this)
            || Isolate::debug_execution_mode((*this).isolate_) == DebugInfo::kSideEffects
            || (*this).thread_local_.break_on_next_function_call_;
    }

    /// Breaks execution at the current statement if possible, or schedules a break
    /// on function entry / next function call. Returns true if the break was
    /// delivered or scheduled; false if it was dropped (e.g. breaks disabled,
    /// ignore_events, or stack overflow).
    pub unsafe fn HandleDebugBreak(
        this: *mut Self,
        ignore_break_mode: IgnoreBreakMode,
        break_reasons: EnumSet<u8, i32>,
    ) -> bool {
        // Ignore debug break during bootstrapping.
        if Bootstrapper::IsActive(Isolate::bootstrapper((*this).isolate_)) {
            return false;
        }
        // Just continue if breaks are disabled.
        if Self::break_disabled(this) || Self::IsRestartFrameScheduled(this) {
            return false;
        }
        // Ignore debug break if debugger is not active.
        if !Self::is_active(this) {
            return false;
        }
        let check = StackLimitCheck::new((*this).isolate_);
        if check.HasOverflowed() {
            return false;
        }
        let _scope = rt::scoped(HandleScope::new((*this).isolate_));
        let break_points = MaybeHandle::<FixedArray>::new();
        {
            rt::local!(it, DebuggableStackFrameIterator);
            DebuggableStackFrameIterator::ctor(it, (*this).isolate_);
            // We can get here when the early steps of processing microtasks find
            // a pending interrupt request for an OOM callback; in that case there
            // is no debuggable frame on the stack.
            let frame: *mut JavaScriptFrame = if !DebuggableStackFrameIterator::done(it)
                && StackFrame::is_javascript(DebuggableStackFrameIterator::frame(it) as *const StackFrame)
            {
                JavaScriptFrame::cast(DebuggableStackFrameIterator::frame(it) as *mut StackFrame)
            } else {
                std::ptr::null_mut::<JavaScriptFrame>()
            };
            if !frame.is_null() && IsJSFunction_Tagged_HeapObject(JavaScriptFrame::function(frame).base) {
                let function = DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
                    JavaScriptFrame::function(frame),
                    (*this).isolate_,
                );
                let shared = DirectHandle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_439a9(
                    JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    (*this).isolate_,
                );
                // If the top frame is optimized, deoptimize it. A debugger pause can
                // execute arbitrary JS (e.g. via evaluation or inspector listeners),
                // which can modify heap state (like detaching typed arrays). We must
                // deoptimize the execution stack to discard any load-eliminated values
                // (like backing store pointers or array lengths) that could be
                // invalidated. We only need to deoptimize the topmost frame because any
                // caller frames are at a call site, which acts as a memory serialization
                // barrier, forcing them to reload all heap state upon return anyway.
                if JavaScriptFrame::is_optimized(frame) {
                    Deoptimizer::DeoptimizeFunction(
                        function.internal_op_deref_const_6bcd5(),
                        lazy_deoptimize_reason::kDebugger,
                        StackFrame::LookupCode(frame as *const StackFrame),
                    );
                }
                // Don't stop in builtin and blackboxed functions. The exception are OOM
                // breaks: They are a last resort before the process dies and the
                // inspector relies on them to happen (see
                // V8Debugger::nearHeapLimitCallback). This mirrors the inspector, where
                // OOM breaks also override "skip all pauses".
                let ignore_break = !break_reasons.base_contains_T_const_4261d(break_reason::kOOM)
                    && if ignore_break_mode == kIgnoreIfTopFrameBlackboxed {
                        Self::IsBlackboxed(this, shared)
                    } else {
                        Self::AllFramesOnStackAreBlackboxed(this)
                    };
                if ignore_break {
                    return false;
                }
                // kScheduled and kOOM breaks are triggered by the stack check. While we
                // could pause here, the JSFunction didn't have time yet to create and
                // push its context. Instead, we step into the function and pause at the
                // first official breakable position.
                // This behavior mirrors "BreakOnNextFunctionCall". Note that we flood
                // the function directly instead of using PrepareStepIn: The step-in
                // filters (e.g. blackboxing) must not drop an explicitly requested
                // pause. Blackboxing was already taken into account above.
                if (break_reasons.base_contains_T_const_4261d(break_reason::kScheduled)
                    || break_reasons.base_contains_T_const_4261d(break_reason::kOOM))
                    && BreakLocation::IsPausedInJsFunctionEntry(frame)
                {
                    if Self::ignore_events(this) {
                        return false;
                    }
                    EnumSet::<u8, i32>::base_Add_T_ffeb1(
                        &raw mut (*this).thread_local_.scheduled_break_on_next_function_call_,
                        break_reasons,
                    );
                    Self::FloodWithOneShotIncludingBlackboxed(
                        this,
                        internal_handle_T_Isolate_ptr_72_3c72b::<SharedFunctionInfo>(
                            shared.internal_op_deref_const_6bcd5(),
                            (*this).isolate_,
                        ),
                        false,
                    );
                    return true;
                }
                let mut debug_info = Handle::<DebugInfo>::new();
                if ToHandle(
                    (*this).isolate_,
                    Self::TryGetDebugInfo(this, shared.internal_op_deref_const_6bcd5()),
                    &raw mut debug_info,
                ) && DebugInfo::HasBreakInfo(debug_info.internal_op_arrow_const_e867b().op_arrow())
                {
                    // Enter the debugger.
                    rt::local!(debug_scope, DebugScope);
                    DebugScope::ctor(debug_scope, this);
                    let _debug_scope = rt::guard(debug_scope);
                    let mut break_locations = __Cr_vector_BreakLocation_dc3ae::new();
                    let _break_locations = rt::guard(&raw mut break_locations);
                    BreakLocation::AllAtCurrentStatement(debug_info, frame, &raw mut break_locations);
                    if !break_reasons.base_contains_T_const_4261d(break_reason::kOOM)
                        && Self::IsMutedAtAnyBreakLocation(this, shared, &raw const break_locations)
                    {
                        // If we get to this point, a break was triggered because e.g. of
                        // a debugger statement, an assert, .. . However, we do not stop
                        // if this position "is muted", which happens if a conditional
                        // breakpoint at this point evaluated to false. The exception are
                        // OOM breaks: They are a last resort before the process dies and
                        // the inspector relies on them to happen.
                        return false;
                    }
                }
            } else if !DebuggableStackFrameIterator::done(it)
                && StackFrame::is_wasm(DebuggableStackFrameIterator::frame(it) as *const StackFrame)
            {
                {
                    let wasm_frame = WasmFrame::cast(DebuggableStackFrameIterator::frame(it) as *mut StackFrame);
                    rt::local!(code_ref_scope, WasmCodeRefScope);
                    WasmCodeRefScope::ctor(code_ref_scope);
                    let _code_ref_scope = rt::guard(code_ref_scope);
                    // Optimized Wasm frames cannot be deoptimized on-stack at loop stack
                    // checks. Defer the pause to the next function call (or return to a
                    // debuggable caller frame) so that JavaScript executed during the
                    // pause cannot invalidate load-eliminated state in the optimized Wasm
                    // frame.
                    if !WasmCode::is_liftoff(WasmFrame::wasm_code(wasm_frame)) {
                        if Self::ignore_events(this) {
                            return false;
                        }
                        EnumSet::<u8, i32>::base_Add_T_ffeb1(
                            &raw mut (*this).thread_local_.scheduled_break_on_next_function_call_,
                            break_reasons,
                        );
                        Self::SetBreakOnNextFunctionCall(this);
                        DebuggableStackFrameIterator::Advance(it);
                        'outer: while !DebuggableStackFrameIterator::done(it) {
                            'next: {
                                if StackFrame::is_wasm(DebuggableStackFrameIterator::frame(it) as *const StackFrame) {
                                    let caller_wasm =
                                        WasmFrame::cast(DebuggableStackFrameIterator::frame(it) as *mut StackFrame);
                                    if !WasmCode::is_inspectable(WasmFrame::wasm_code(caller_wasm)) {
                                        break 'next;
                                    }
                                    let mut debug_info =
                                        NativeModule::GetDebugInfo(WasmFrame::native_module(caller_wasm));
                                    if crate::src::wasm::wasm_debug::DebugInfo::IsFrameBlackboxed(
                                        debug_info,
                                        caller_wasm,
                                    ) {
                                        break 'next;
                                    }
                                    crate::src::wasm::wasm_debug::DebugInfo::PrepareStepOutTo(debug_info, caller_wasm);
                                    break 'outer;
                                }
                                let js_frame =
                                    JavaScriptFrame::cast(DebuggableStackFrameIterator::frame(it) as *mut StackFrame);
                                if JavaScriptFrame::is_optimized(js_frame) {
                                    Deoptimizer::DeoptimizeFunction(
                                        JavaScriptFrame::function(js_frame),
                                        lazy_deoptimize_reason::kDebugger,
                                        StackFrame::LookupCode(js_frame as *const StackFrame),
                                    );
                                }
                                let _inner_scope = rt::scoped(HandleScope::new((*this).isolate_));
                                let mut infos = vector_Handle_SharedFunctionInfo::new();
                                let _infos = rt::guard(&raw mut infos);
                                JavaScriptFrame::GetFunctions(js_frame, &raw mut infos);
                                let mut flooded = false;
                                'outer2: while !vector_Handle_SharedFunctionInfo::empty(&raw const infos) {
                                    'next2: {
                                        let info = *vector_Handle_SharedFunctionInfo::back(&raw mut infos);
                                        if Self::IsBlackboxed(
                                            this,
                                            DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(info),
                                        ) {
                                            break 'next2;
                                        }
                                        Self::FloodWithOneShot(this, info, false);
                                        flooded = true;
                                        break 'outer2;
                                    }
                                    vector_Handle_SharedFunctionInfo::__Cr_pop_back_a6347(&raw mut infos);
                                }
                                if flooded {
                                    break 'outer;
                                }
                            }
                            DebuggableStackFrameIterator::Advance(it);
                        }
                        return true;
                    }
                }
            }
        }
        let lastStepAction = Self::last_step_action(this);
        // Clear stepping to avoid duplicate breaks.
        Self::ClearStepping(this);
        rt::local!(debug_scope, DebugScope);
        DebugScope::ctor(debug_scope, this);
        let _debug_scope_2 = rt::guard(debug_scope);
        // Breaks scheduled through an API interrupt (Debugger.pause, OOM) arrive here
        // with interrupt-handler side effects disallowed. DeoptimizeTopmostFrame
        // above has already invalidated the interrupted frame's optimized
        // assumptions, so re-allow side effects for OnDebugBreak.
        rt::local!(allow_side_effects, AllowSideEffectsInInterruptHandler);
        AllowSideEffectsInInterruptHandler::ctor_Isolate_ptr(allow_side_effects, (*this).isolate_);
        let _allow_side_effects = rt::guard(allow_side_effects);
        Self::OnDebugBreak(
            this,
            DirectHandle::<FixedArray>::internal_new_T_674_f08ef(if break_points.base.is_null() {
                FactoryBase::<Factory>::internal_empty_fixed_array_fccb0(
                    Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
                )
            } else {
                break_points.ToHandleChecked()
            }),
            lastStepAction,
            break_reasons,
        );
        true
    }
}

impl DebugScope {
    pub unsafe fn ctor(this: *mut Self, debug: *mut Debug) {
        (*this).debug_ = debug;
        (*this).prev_ =
            Relaxed_Load_isize(&raw const (*debug).thread_local_.current_debug_scope_) as usize as *mut Self;
        PostponeInterruptsScope::ctor(
            &raw mut (*this).no_interrupts_,
            (*(*this).debug_).isolate_,
            StackGuard::ALL_INTERRUPTS,
        );
        (*this).terminate_on_resume_ = false;
        // Link recursive debugger entry.
        Relaxed_Store_isize(&raw mut (*(*this).debug_).thread_local_.current_debug_scope_, this as usize as isize);
        // Store the previous frame id and return value.
        (*this).break_frame_id_ = Debug::break_frame_id((*this).debug_);
        // Create the new break info. If there is no proper frames there is no break
        // frame id.
        rt::local!(it, DebuggableStackFrameIterator);
        DebuggableStackFrameIterator::ctor(it, Isolate::Current());
        let has_frames = !DebuggableStackFrameIterator::done(it);
        (*(*this).debug_).thread_local_.break_frame_id_ = if has_frames {
            StackFrame::id(DebuggableStackFrameIterator::frame(it) as *const StackFrame)
        } else {
            NO_ID
        };
        Debug::UpdateState((*this).debug_);
    }

    pub unsafe fn set_terminate_on_resume(this: *mut Self) { (*this).terminate_on_resume_ = true; }

    pub unsafe fn dtor(this: *mut Self) {
        // Terminate on resume must have been handled by retrieving it, if this is
        // the outer scope.
        if (*this).terminate_on_resume_ {
            if (*this).prev_.is_null() {
                StackGuard::RequestTerminateExecution(Isolate::stack_guard((*(*this).debug_).isolate_));
            } else {
                Self::set_terminate_on_resume((*this).prev_);
            }
        }
        // Leaving this debugger entry.
        Relaxed_Store_isize(
            &raw mut (*(*this).debug_).thread_local_.current_debug_scope_,
            (*this).prev_ as usize as isize,
        );
        // Restore to the previous break state.
        (*(*this).debug_).thread_local_.break_frame_id_ = (*this).break_frame_id_;
        Debug::UpdateState((*this).debug_);
        PostponeInterruptsScope::dtor(&raw mut (*this).no_interrupts_);
    }
}

impl ReturnValueScope {
    pub unsafe fn ctor(this: *mut Self, debug: *mut Debug) {
        (*this).debug_ = debug;
        (*this).return_value_ = Handle::<Object>::new();
        (*this).return_value_ = Debug::return_value_handle((*this).debug_);
    }

    pub unsafe fn dtor(this: *mut Self) {
        Debug::set_return_value((*this).debug_, (*this).return_value_.internal_op_deref_const_2e33d());
    }
}

impl Debug {
    pub unsafe fn UpdateDebugInfosForExecutionMode(this: *mut Self) {
        // Walk all debug infos and update their execution mode if it is different
        // from the isolate execution mode.
        let current_debug_execution_mode = Isolate::debug_execution_mode((*this).isolate_);
        let _scope = rt::scoped(HandleScope::new((*this).isolate_));
        let mut it = DebugInfoCollection_Iterator_::new(&raw mut (*this).debug_infos_);
        while it.HasNext() {
            let debug_info = Handle::<DebugInfo>::internal_new_T_Isolate_ptr_8d6f3(it.Next(), (*this).isolate_);
            if DebugInfo::HasInstrumentedBytecodeArray(debug_info.internal_op_arrow_const_e867b().op_arrow())
                && DebugInfo::DebugExecutionMode(debug_info.internal_op_arrow_const_e867b().op_arrow())
                    != current_debug_execution_mode
            {
                if current_debug_execution_mode == DebugInfo::kBreakpoints {
                    Self::ClearSideEffectChecks(this, DirectHandle::<DebugInfo>::internal_new_T_674_f08ef(debug_info));
                    Self::ApplyBreakPoints(this, debug_info);
                } else {
                    Self::ClearBreakPoints(this, debug_info);
                    Self::ApplySideEffectChecks(this, DirectHandle::<DebugInfo>::internal_new_T_674_f08ef(debug_info));
                }
            }
            DebugInfoCollection_Iterator_::Advance(&raw mut it);
        }
    }

    pub unsafe fn SetTerminateOnResume(this: *mut Self) {
        let scope =
            Acquire_Load_isize(&raw const (*this).thread_local_.current_debug_scope_) as usize as *mut DebugScope;
        rt::check!(!scope.is_null(), V8_Fatal, c"(scope) != nullptr");
        DebugScope::set_terminate_on_resume(scope);
    }

    pub unsafe fn StartSideEffectCheckMode(this: *mut Self) {
        Isolate::set_debug_execution_mode((*this).isolate_, DebugInfo::kSideEffects);
        Self::UpdateHookOnFunctionCall(this);
        (*this).side_effect_check_failed_ = false;
        let p_1 = rt::operator_new(size_of::<Debug_TemporaryObjectsTracker>()) as *mut Debug_TemporaryObjectsTracker;
        *p_1 = rt::zeroed!(Debug_TemporaryObjectsTracker);
        Debug_TemporaryObjectsTracker::ctor(p_1);
        unique_ptr_TemporaryObjectsTracker::reset_TemporaryObjectsTracker_ptr(&raw mut (*this).temporary_objects_, p_1);
        Heap::AddHeapObjectAllocationTracker(
            Isolate::heap((*this).isolate_),
            (*this).temporary_objects_.get() as *mut HeapObjectAllocationTracker,
        );
        let current_match_info = DirectHandle::<RegExpMatchInfo>::internal_new_T_Isolate_ptr_439a9(
            Context::regexp_last_match_info(
                Isolate::native_context((*this).isolate_).internal_op_arrow_const_e867b().op_arrow() as *const Context,
            ),
            (*this).isolate_,
        );
        let register_count = RegExpMatchInfo::number_of_capture_registers(
            current_match_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        );
        (*this).regexp_match_info_ = indirect_handle_Isolate_ptr::<RegExpMatchInfo>(
            RegExpMatchInfo::New(
                (*this).isolate_,
                JSRegExp::CaptureCountForRegisters(register_count),
                allocation_type::kYoung,
            ),
            (*this).isolate_,
        );
        RegExpMatchInfo::set_last_subject(
            (*this).regexp_match_info_.internal_op_arrow_const_e867b().op_arrow(),
            RegExpMatchInfo::last_subject(current_match_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            UPDATE_WRITE_BARRIER,
        );
        RegExpMatchInfo::set_last_input(
            (*this).regexp_match_info_.internal_op_arrow_const_e867b().op_arrow(),
            RegExpMatchInfo::last_input(current_match_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            UPDATE_WRITE_BARRIER,
        );
        TaggedArrayBase_RegExpMatchInfo_Smi::CopyElements_Tagged_RegExpMatchInfo(
            (*this).isolate_,
            (*this).regexp_match_info_.internal_op_deref_const_a21ff(),
            0,
            current_match_info.internal_op_deref_const_6bcd5(),
            0,
            register_count as u32,
            SKIP_WRITE_BARRIER,
        );
        // Update debug infos to have correct execution mode.
        Self::UpdateDebugInfosForExecutionMode(this);
    }

    pub unsafe fn StopSideEffectCheckMode(this: *mut Self) {
        if (*this).side_effect_check_failed_ {
            // Convert the termination exception into a regular exception.
            Isolate::CancelTerminateExecution((*this).isolate_);
            Isolate::Throw(
                (*this).isolate_,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewEvalError(
                        Isolate::factory((*this).isolate_),
                        message_template::kNoSideEffectDebugEvaluate,
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        Isolate::set_debug_execution_mode((*this).isolate_, DebugInfo::kBreakpoints);
        Self::UpdateHookOnFunctionCall(this);
        (*this).side_effect_check_failed_ = false;
        Heap::RemoveHeapObjectAllocationTracker(
            Isolate::heap((*this).isolate_),
            (*this).temporary_objects_.get() as *mut HeapObjectAllocationTracker,
        );
        unique_ptr_TemporaryObjectsTracker::reset_TemporaryObjectsTracker_ptr(
            &raw mut (*this).temporary_objects_,
            std::ptr::null_mut::<Debug_TemporaryObjectsTracker>(),
        );
        Context::set_regexp_last_match_info(
            Isolate::native_context((*this).isolate_).internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            (*this).regexp_match_info_.internal_op_deref_const_a21ff(),
        );
        (*this).regexp_match_info_ = Handle::<RegExpMatchInfo>::null();
        // Update debug infos to have correct execution mode.
        Self::UpdateDebugInfosForExecutionMode(this);
    }

    pub unsafe fn ApplySideEffectChecks(this: *mut Self, debug_info: DirectHandle<DebugInfo>) {
        let debug_bytecode = Handle::<BytecodeArray>::internal_new_T_Isolate_ptr_8d6f3(
            DebugInfo::DebugBytecodeArray(
                debug_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                (*this).isolate_,
            ),
            (*this).isolate_,
        );
        DebugEvaluate::ApplySideEffectChecks(debug_bytecode);
        DebugInfo::SetDebugExecutionMode(
            debug_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            DebugInfo::kSideEffects,
        );
    }

    pub unsafe fn ClearSideEffectChecks(this: *mut Self, debug_info: DirectHandle<DebugInfo>) {
        let debug_bytecode = Handle::<BytecodeArray>::internal_new_T_Isolate_ptr_8d6f3(
            DebugInfo::DebugBytecodeArray(
                debug_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                (*this).isolate_,
            ),
            (*this).isolate_,
        );
        let original = DirectHandle::<BytecodeArray>::internal_new_T_Isolate_ptr_439a9(
            DebugInfo::OriginalBytecodeArray(
                debug_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                (*this).isolate_,
            ),
            (*this).isolate_,
        );
        {
            rt::local!(it, BytecodeArrayIterator);
            BytecodeArrayIterator::ctor(it, debug_bytecode, 0);
            let _it = rt::guard(it);
            while !BytecodeArrayIterator::done(it) {
                // Restore from original. This may copy only the scaling prefix, which is
                // correct, since we patch scaling prefixes to debug breaks if exists.
                BytecodeArray::set(
                    debug_bytecode.internal_op_arrow_const_e867b().op_arrow(),
                    BytecodeArrayIterator::current_offset(it),
                    BytecodeArray::get(
                        original.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        BytecodeArrayIterator::current_offset(it),
                    ),
                );
                BytecodeArrayIterator::Advance(it);
            }
        }
    }

    pub unsafe fn PerformSideEffectCheck(
        this: *mut Self,
        function: DirectHandle<JSFunction>,
        receiver: DirectHandle<Object>,
    ) -> bool {
        rt::local!(no_js, DisallowJavascriptExecution);
        DisallowJavascriptExecution::ctor_Isolate_ptr(no_js, (*this).isolate_);
        let _no_js = rt::guard(no_js);
        let mut is_compiled_scope = SharedFunctionInfo::is_compiled_scope_Isolate(
            JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            (*this).isolate_,
        );
        if !JSFunction::is_compiled(
            function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            IsolateForSandbox::new_Isolate((*this).isolate_),
        ) && !Compiler::Compile((*this).isolate_, function, Compiler::KEEP_EXCEPTION, &raw mut is_compiled_scope)
        {
            return false;
        }
        let shared = DirectHandle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_439a9(
            JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            (*this).isolate_,
        );
        let debug_info = DirectHandle::<DebugInfo>::internal_new_T_674_f08ef(Self::GetOrCreateDebugInfo(this, shared));
        let side_effect_state = DebugInfo::GetSideEffectState(
            debug_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            (*this).isolate_,
        );
        if SharedFunctionInfo::HasBuiltinId(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            Self::PrepareBuiltinForSideEffectCheck(
                this,
                (*this).isolate_,
                SharedFunctionInfo::builtin_id(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            );
        }
        match side_effect_state {
            DebugInfo::kHasSideEffects => {
                if (*v8_flags.p()).trace_side_effect_free_debug_evaluate.to_bool() {
                    PrintF(
                        c"[debug-evaluate] Function %s failed side effect check.\n".as_ptr(),
                        rt::va!(
                            rt::scoped(SharedFunctionInfo::DebugNameCStr(
                                JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                                    .op_arrow()
                            ))
                            .0
                            .get()
                        ),
                    );
                }
                (*this).side_effect_check_failed_ = true;
                // Throw an uncatchable termination exception.
                Isolate::TerminateExecution((*this).isolate_);
                false
            }
            DebugInfo::kRequiresRuntimeChecks => {
                if !SharedFunctionInfo::HasBytecodeArray(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
                    return Self::PerformSideEffectCheckForObject(this, receiver);
                }
                // If function has bytecode array then prepare function for debug
                // execution to perform runtime side effect checks.
                Self::PrepareFunctionForDebugExecution(this, shared);
                Self::ApplySideEffectChecks(this, debug_info);
                true
            }
            DebugInfo::kHasNoSideEffect => true,
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    pub unsafe fn return_value_handle(this: *mut Self) -> Handle<Object> {
        handle_Object((*this).thread_local_.return_value_, (*this).isolate_)
    }

    pub unsafe fn PrepareBuiltinForSideEffectCheck(this: *mut Self, isolate: *mut Isolate, id: Builtin) {
        match id {
            builtin::StringPrototypeMatch
            | builtin::StringPrototypeSearch
            | builtin::StringPrototypeSplit
            | builtin::StringPrototypeMatchAll
            | builtin::StringPrototypeReplace
            | builtin::StringPrototypeReplaceAll => {
                if Protectors::IsRegExpSpeciesLookupChainIntact((*this).isolate_) {
                    // Force RegExps to go slow path so that we have a chance to perform
                    // side-effect checks for the functions for Symbol.match,
                    // Symbol.matchAll, Symbol.search, Symbol.split and Symbol.replace.
                    if (*v8_flags.p()).trace_side_effect_free_debug_evaluate.to_bool() {
                        PrintF(c"[debug-evaluate] invalidating protector cell for RegExps\n".as_ptr(), rt::va!());
                    }
                    Protectors::InvalidateRegExpSpeciesLookupChain((*this).isolate_);
                }
            }
            _ => {}
        }
    }

    pub unsafe fn PerformSideEffectCheckForAccessor(
        this: *mut Self,
        accessor_info: DirectHandle<AccessorInfo>,
        holder: DirectHandle<Object>,
        component: AccessorComponent,
    ) -> bool {
        // List of allowlisted internal accessors can be found in accessors.h.
        let side_effect_type: SideEffectType = if component == ACCESSOR_SETTER {
            AccessorInfo::setter_side_effect_type(accessor_info.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        } else {
            AccessorInfo::getter_side_effect_type(accessor_info.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        };
        match side_effect_type {
            side_effect_type::kHasNoSideEffect => {
                // We do not support setter accessors with no side effects, since
                // calling set accessors go through a store bytecode. Store bytecodes
                // are considered to cause side effects (to non-temporary objects).
                return true;
            }
            side_effect_type::kHasSideEffectToReceiver => {
                // For the setter case receiver is the holder but for the getter case
                // the actual receiver is not available. So, for getters we treat this
                // side effect type as "has side effect to holder".
                if Self::PerformSideEffectCheckForObject(this, holder) {
                    return true;
                }
                return false;
            }
            side_effect_type::kHasSideEffect => {}
            _ => {}
        }
        if (*v8_flags.p()).trace_side_effect_free_debug_evaluate.to_bool() {
            PrintF(
                c"[debug-evaluate] API Native Accessor Callback (%s) '".as_ptr(),
                rt::va!(if component == ACCESSOR_GETTER {
                    c"getter".as_ptr() as *const [i8; 7]
                } else {
                    c"setter".as_ptr() as *const [i8; 7]
                } as *const i8),
            );
            ShortPrint__IO_FILE_ptr::<1>(
                AccessorInfo::name(accessor_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base.base,
                *stdout.p(),
            );
            PrintF(c"' may cause side effect.\n".as_ptr(), rt::va!());
        }
        (*this).side_effect_check_failed_ = true;
        // Throw an uncatchable termination exception.
        Isolate::TerminateExecution((*this).isolate_);
        false
    }

    /// Make a one-time exception for a next call to given side-effectful API
    /// function.
    pub unsafe fn IgnoreSideEffectsOnNextCallTo(this: *mut Self, function: Handle<FunctionTemplateInfo>) {
        // There must be only one such call handler info.
        rt::check!(
            (*this).ignore_side_effects_for_function_template_info_.base.is_null(),
            V8_Fatal,
            c"ignore_side_effects_for_function_template_info_.is_null()"
        );
        (*this).ignore_side_effects_for_function_template_info_ = function;
    }

    pub unsafe fn PerformSideEffectCheckForCallback(this: *mut Self, function: Handle<FunctionTemplateInfo>) -> bool {
        // If an empty |function| handle is passed here then it means that
        // the callback IS side-effectful (see CallApiCallbackWithSideEffects
        // builtin).
        if !function.base.is_null()
            && !FunctionTemplateInfo::has_side_effects(function.internal_op_arrow_const_e867b().op_arrow())
        {
            return true;
        }
        if !(*this).ignore_side_effects_for_function_template_info_.base.is_null() {
            // If the |ignore_side_effects_for_function_template_info_| is set then
            // the next API callback call must be made to this function.
            rt::check!(
                (*this).ignore_side_effects_for_function_template_info_.base.is_identical_to(function.base),
                V8_Fatal,
                c"ignore_side_effects_for_function_template_info_.is_identical_to( function)"
            );
            (*this).ignore_side_effects_for_function_template_info_ = Handle::<FunctionTemplateInfo>::new();
            return true;
        }
        if (*v8_flags.p()).trace_side_effect_free_debug_evaluate.to_bool() {
            PrintF(c"[debug-evaluate] FunctionTemplateInfo may cause side effect.\n".as_ptr(), rt::va!());
        }
        (*this).side_effect_check_failed_ = true;
        // Throw an uncatchable termination exception.
        Isolate::TerminateExecution((*this).isolate_);
        false
    }

    pub unsafe fn PerformSideEffectCheckForInterceptor(
        this: *mut Self,
        interceptor_info: DirectHandle<InterceptorInfo>,
    ) -> bool {
        // Empty InterceptorInfo represents operations that do produce side effects.
        if !interceptor_info.is_null() {
            if InterceptorInfo::has_no_side_effect(
                interceptor_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ) {
                return true;
            }
        }
        if (*v8_flags.p()).trace_side_effect_free_debug_evaluate.to_bool() {
            PrintF(c"[debug-evaluate] API Interceptor may cause side effect.\n".as_ptr(), rt::va!());
        }
        (*this).side_effect_check_failed_ = true;
        // Throw an uncatchable termination exception.
        Isolate::TerminateExecution((*this).isolate_);
        false
    }

    pub unsafe fn FailSideEffectCheckForDeferredModuleEvaluation(this: *mut Self) {
        // Evaluating a deferred module mutates the module graph (status, top-level
        // capability) before any of its code runs, so it has to be rejected before
        // Module::Evaluate is called. Terminating later, from inside the module
        // body, would be recorded as the module's evaluation error.
        if (*v8_flags.p()).trace_side_effect_free_debug_evaluate.to_bool() {
            PrintF(c"[debug-evaluate] Deferred module evaluation may cause side effect.\n".as_ptr(), rt::va!());
        }
        (*this).side_effect_check_failed_ = true;
        // Throw an uncatchable termination exception.
        Isolate::TerminateExecution((*this).isolate_);
    }

    pub unsafe fn PerformSideEffectCheckAtBytecode(this: *mut Self, frame: *mut InterpretedFrame) -> bool {
        let shared = JSFunction::shared(JavaScriptFrame::function(frame as *const JavaScriptFrame).op_arrow());
        let mut debug_info = Self::TryGetDebugInfo(this, shared);
        rt::check!(
            debug_info.base.base.base.base.base.__Cr_has_value_const_bef97()
                && DebugInfo::HasInstrumentedBytecodeArray(
                    (*optional_Tagged_DebugInfo::__Cr_value_f7c19(&raw mut debug_info)).op_arrow()
                ),
            V8_Fatal,
            c"debug_info.has_value() && debug_info.value()->HasInstrumentedBytecodeArray()"
        );
        let debug_bytecode = DebugInfo::DebugBytecodeArray(
            (*optional_Tagged_DebugInfo::__Cr_value_f7c19(&raw mut debug_info)).op_arrow(),
            (*this).isolate_,
        );
        let _cmp = base_CmpEQImpl_T_T_424_f7a63::<BytecodeArray, BytecodeArray>(
            debug_bytecode,
            UnoptimizedJSFrame::GetBytecodeArray(frame as *const UnoptimizedJSFrame),
        );
        rt::check!(_cmp, V8_Fatal, c"debug_bytecode == frame->GetBytecodeArray()");
        let bytecode_array = DebugInfo::OriginalBytecodeArray(
            (*optional_Tagged_DebugInfo::__Cr_value_f7c19(&raw mut debug_info)).op_arrow(),
            (*this).isolate_,
        );
        let offset: i32 = InterpretedFrame::GetBytecodeOffset(frame);
        rt::local!(bytecode_iterator, BytecodeArrayIterator);
        BytecodeArrayIterator::ctor(
            bytecode_iterator,
            internal_handle_T_Isolate_ptr_72_3c72b::<BytecodeArray>(bytecode_array, (*this).isolate_),
            offset,
        );
        let _bytecode_iterator = rt::guard(bytecode_iterator);
        let bytecode = BytecodeArrayIterator::current_bytecode(bytecode_iterator);
        if Bytecodes::IsCallRuntime(bytecode) {
            let id: Runtime_FunctionId = if bytecode == bytecode::kInvokeIntrinsic {
                BytecodeArrayIterator::GetIntrinsicIdOperand(bytecode_iterator, 0)
            } else {
                BytecodeArrayIterator::GetRuntimeIdOperand(bytecode_iterator, 0)
            };
            if DebugEvaluate::IsSideEffectFreeIntrinsic(id) {
                return true;
            }
            (*this).side_effect_check_failed_ = true;
            // Throw an uncatchable termination exception.
            Isolate::TerminateExecution((*this).isolate_);
            return false;
        }
        let reg: Register = match bytecode {
            bytecode::kStaCurrentContextSlotNoCell => Register::current_context(),
            _ => BytecodeArrayIterator::GetRegisterOperand(bytecode_iterator, 0),
        };
        let object = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            UnoptimizedJSFrame::ReadInterpreterRegister(frame as *const UnoptimizedJSFrame, reg.index()),
            (*this).isolate_,
        );
        Self::PerformSideEffectCheckForObject(this, object)
    }

    pub unsafe fn PerformSideEffectCheckForObject(this: *mut Self, object: DirectHandle<Object>) -> bool {
        // We expect no side-effects for primitives.
        if IsNumber(object.internal_op_deref_const_1a7e3()) {
            return true;
        }
        if IsName(object.internal_op_deref_const_1a7e3()) {
            return true;
        }
        if Debug_TemporaryObjectsTracker::HasObject(
            (*this).temporary_objects_.op_arrow(),
            internal_Cast_T_SourceLocation_520_cef79::<Object, HeapObject>(object, SourceLocation::CurrentIfDebug()),
        ) {
            return true;
        }
        if (*v8_flags.p()).trace_side_effect_free_debug_evaluate.to_bool() {
            PrintF(c"[debug-evaluate] failed runtime side effect check.\n".as_ptr(), rt::va!());
        }
        (*this).side_effect_check_failed_ = true;
        // Throw an uncatchable termination exception.
        Isolate::TerminateExecution((*this).isolate_);
        false
    }

    pub unsafe fn SetTemporaryObjectTrackingDisabled(this: *mut Self, disabled: bool) {
        if (*this).temporary_objects_.to_bool() {
            (*(*this).temporary_objects_.op_arrow()).disabled = disabled;
        }
    }

    pub unsafe fn GetTemporaryObjectTrackingDisabled(this: *const Self) -> bool {
        if (*this).temporary_objects_.to_bool() {
            return (*(*this).temporary_objects_.op_arrow()).disabled;
        }
        false
    }

    pub unsafe fn IsTemporaryObject(this: *const Self, object: DirectHandle<HeapObject>) -> bool {
        if (*this).temporary_objects_.to_bool() {
            return Debug_TemporaryObjectsTracker::HasObject((*this).temporary_objects_.op_arrow(), object);
        }
        false
    }

    pub unsafe fn PrepareRestartFrame(this: *mut Self, frame: *mut JavaScriptFrame, inlined_frame_index: i32) {
        if JavaScriptFrame::is_optimized(frame) {
            Deoptimizer::DeoptimizeFunction(
                JavaScriptFrame::function(frame),
                lazy_deoptimize_reason::kDebugger,
                StackFrame::LookupCode(frame as *const StackFrame),
            );
        }
        (*this).thread_local_.restart_frame_id_ = StackFrame::id(frame as *const StackFrame);
        (*this).thread_local_.restart_inline_frame_index_ = inlined_frame_index;
        // TODO(crbug.com/1303521): A full "StepInto" is probably not needed. Get the
        // necessary bits out of PrepareSTep into a separate method or fold them
        // into Debug::PrepareRestartFrame.
        Self::PrepareStep(this, StepInto);
    }
}

/// Step actions.
pub type StepAction = i8;
/// Stepping not prepared.
pub const StepNone: StepAction = -1;
/// Step out of the current function.
pub const StepOut: StepAction = 0;
/// Step to the next statement in the current function.
pub const StepOver: StepAction = 1;
/// Step into new functions invoked or the next statement
/// in the current function.
pub const StepInto: StepAction = 2;
pub const LastStepAction: StepAction = StepInto;

/// Type of exception break. NOTE: These values are in macros.py as well.
pub type ExceptionBreakType = u32;
pub const BreakCaughtException: ExceptionBreakType = 0;
pub const BreakUncaughtException: ExceptionBreakType = 1;

/// Type of debug break. NOTE: The order matters for the predicates
/// below inside BreakLocation, so be careful when adding / removing.
pub type DebugBreakType = u32;
pub const NOT_DEBUG_BREAK: DebugBreakType = 0;
pub const DEBUG_BREAK_AT_ENTRY: DebugBreakType = 1;
pub const DEBUGGER_STATEMENT: DebugBreakType = 2;
pub const DEBUG_BREAK_SLOT: DebugBreakType = 3;
pub const DEBUG_BREAK_SLOT_AT_CALL: DebugBreakType = 4;
pub const DEBUG_BREAK_SLOT_AT_RETURN: DebugBreakType = 5;
pub const DEBUG_BREAK_SLOT_AT_SUSPEND: DebugBreakType = 6;

pub type IgnoreBreakMode = u32;
pub const kIgnoreIfAllFramesBlackboxed: IgnoreBreakMode = 0;
pub const kIgnoreIfTopFrameBlackboxed: IgnoreBreakMode = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakLocation {
    pub abstract_code_: Handle<AbstractCode>,
    pub code_offset_: i32,
    pub type_: DebugBreakType,
    pub position_: i32,
    pub generator_obj_reg_index_: i32,
    pub generator_suspend_id_: i32,
}

impl BreakLocation {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).abstract_code_ = (*p1).abstract_code_;
        (*this).code_offset_ = (*p1).code_offset_;
        (*this).type_ = (*p1).type_;
        (*this).position_ = (*p1).position_;
        (*this).generator_obj_reg_index_ = (*p1).generator_obj_reg_index_;
        (*this).generator_suspend_id_ = (*p1).generator_suspend_id_;
        this
    }

    #[inline]
    pub unsafe fn Invalid() -> Self { Self::new(-1, NOT_DEBUG_BREAK) }

    #[inline]
    pub unsafe fn IsSuspend(this: *const Self) -> bool { (*this).type_ == DEBUG_BREAK_SLOT_AT_SUSPEND }

    #[inline]
    pub unsafe fn IsReturn(this: *const Self) -> bool { (*this).type_ == DEBUG_BREAK_SLOT_AT_RETURN }

    #[inline]
    pub unsafe fn IsReturnOrSuspend(this: *const Self) -> bool {
        (*this).type_ as i32 >= DEBUG_BREAK_SLOT_AT_RETURN as i32
    }

    #[inline]
    pub unsafe fn IsCall(this: *const Self) -> bool { (*this).type_ == DEBUG_BREAK_SLOT_AT_CALL }

    #[inline]
    pub unsafe fn IsDebugBreakSlot(this: *const Self) -> bool { (*this).type_ as i32 >= DEBUG_BREAK_SLOT as i32 }

    #[inline]
    pub unsafe fn IsDebuggerStatement(this: *const Self) -> bool { (*this).type_ == DEBUGGER_STATEMENT }

    #[inline]
    pub unsafe fn IsDebugBreakAtEntry(this: *const Self) -> bool { (*this).type_ == DEBUG_BREAK_AT_ENTRY }

    #[inline]
    pub unsafe fn generator_suspend_id(this: *mut Self) -> i32 { (*this).generator_suspend_id_ }

    #[inline]
    pub unsafe fn position(this: *const Self) -> i32 { (*this).position_ }

    #[inline]
    pub unsafe fn new_Handle_AbstractCode(
        abstract_code: Handle<AbstractCode>,
        type_: DebugBreakType,
        code_offset: i32,
        position: i32,
        generator_obj_reg_index: i32,
        generator_suspend_id: i32,
    ) -> Self {
        Self {
            abstract_code_: abstract_code,
            code_offset_: code_offset,
            type_,
            position_: position,
            generator_obj_reg_index_: generator_obj_reg_index,
            generator_suspend_id_: generator_suspend_id,
        }
    }

    #[inline]
    pub unsafe fn new(position: i32, type_: DebugBreakType) -> Self {
        Self {
            abstract_code_: Handle::<AbstractCode>::new(),
            code_offset_: 0,
            type_,
            position_: position,
            generator_obj_reg_index_: 0,
            generator_suspend_id_: -1,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakIterator {
    pub debug_info_: Handle<DebugInfo>,
    pub break_index_: i32,
    pub position_: i32,
    pub statement_position_: i32,
    pub source_position_iterator_: SourcePositionTableIterator,
    pub bytecode_iterator_: BytecodeArrayIterator,
}

impl rt::Destroy for BreakIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut BreakIterator) { BreakIterator::dtor(this) }
}

impl BreakIterator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeArrayIterator::dtor(&raw mut (*this).bytecode_iterator_); }

    #[inline]
    pub unsafe fn Done(this: *const Self) -> bool {
        SourcePositionTableIterator::done(&raw const (*this).source_position_iterator_)
    }

    #[inline]
    pub unsafe fn SkipTo(this: *mut Self, mut count: i32) {
        while {
            let v_1 = count;
            count = v_1.wrapping_sub(1);
            v_1
        } > 0
        {
            Self::Next(this);
        }
    }

    #[inline]
    pub unsafe fn code_offset(this: *mut Self) -> i32 {
        SourcePositionTableIterator::code_offset(&raw const (*this).source_position_iterator_)
    }

    #[inline]
    pub unsafe fn break_index(this: *const Self) -> i32 { (*this).break_index_ }

    #[inline]
    pub unsafe fn position(this: *const Self) -> i32 { (*this).position_ }

    #[inline]
    pub unsafe fn statement_position(this: *const Self) -> i32 { (*this).statement_position_ }
}

/// Holds all active DebugInfo objects. This is a composite data structure
/// consisting of
///
/// - an unsorted list-like structure for fast iteration and
///   deletion-during-iteration, and
/// - a map-like structure for fast SharedFunctionInfo-DebugInfo lookups.
///
/// DebugInfos are held strongly through global handles.
///
/// TODO(jgruber): Now that we use an unordered_map as the map-like structure,
/// which supports deletion-during-iteration, the list-like part of this data
/// structure could be removed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugInfoCollection {
    pub isolate_: *mut Isolate,
    pub list_: vector_usize_ptr,
    pub map_: unordered_map_u32_usize_ptr,
}

impl DebugInfoCollection {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unordered_map_u32_usize_ptr::__Cr_dtor_0fbf7(&raw mut (*this).map_);
        vector_usize_ptr::__Cr_dtor_6810b(&raw mut (*this).list_);
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        Self { isolate_: isolate, list_: vector_usize_ptr::new(), map_: unordered_map_u32_usize_ptr::new() }
    }

    #[inline]
    pub unsafe fn Size(this: *const Self) -> usize { vector_usize_ptr::size(&raw const (*this).list_) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugInfoCollection_Iterator_ {
    pub collection_: *mut DebugInfoCollection,
    /// `int` because deletion may rewind to -1.
    pub index_: i32,
}

impl DebugInfoCollection_Iterator_ {
    #[inline]
    pub unsafe fn new(collection: *mut DebugInfoCollection) -> Self { Self { collection_: collection, index_: 0 } }

    #[inline]
    pub unsafe fn HasNext(self) -> bool {
        self.index_ < vector_usize_ptr::size(&raw const (*self.collection_).list_) as i32
    }

    #[inline]
    pub unsafe fn Next(self) -> internal_Tagged_c3d49<DebugInfo, Tagged_HeapObject> {
        if !self.HasNext() {
            return internal_Tagged_c3d49::<DebugInfo, Tagged_HeapObject>::new();
        }
        DebugInfoCollection::EntryAsDebugInfo(self.collection_, self.index_ as usize)
    }

    #[inline]
    pub unsafe fn Advance(this: *mut Self) { (*this).index_ = (*this).index_.wrapping_add(1); }

    #[inline]
    pub unsafe fn DeleteNext(this: *mut Self) {
        DebugInfoCollection::DeleteIndex((*this).collection_, (*this).index_ as usize);
        (*this).index_ = (*this).index_.wrapping_sub(1); // `Advance` must be called next.
    }
}

/// This class contains the debugger support. The main purpose is to handle
/// setting break points in the code.
///
/// This class controls the debug info for all functions which currently have
/// active breakpoints in them. This debug info is held in the heap root object
/// debug_info which is a FixedArray. Each entry in this list is of class
/// DebugInfo.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Debug {
    pub debug_delegate_: *mut DebugDelegate,
    /// Debugger is active, i.e. there is a debug event listener attached.
    /// This field is atomic because background compilation jobs can read it
    /// through Isolate::NeedsDetailedOptimizedCodeLineInfo.
    pub is_active_: __Cr_atomic_d82f7<bool, __atomic_base_bool_0>,
    /// Debugger needs to be notified on every new function call.
    /// Used for stepping and read-only checks
    pub hook_on_function_call_: bool,
    /// Suppress debug events.
    pub is_suppressed_: bool,
    /// Do not trigger debug break events.
    pub break_disabled_: bool,
    /// Do not break on break points.
    pub break_points_active_: bool,
    /// Trigger debug break events for caught exceptions.
    pub break_on_caught_exception_: bool,
    /// Trigger debug break events for uncaught exceptions.
    pub break_on_uncaught_exception_: bool,
    /// Termination exception because side effect check has failed.
    pub side_effect_check_failed_: bool,
    /// List of active debug info objects.
    pub debug_infos_: DebugInfoCollection,
    pub temporary_objects_: unique_ptr_TemporaryObjectsTracker,
    pub regexp_match_info_: Handle<RegExpMatchInfo>,
    /// Storage location for registers when handling debug break calls
    pub thread_local_: Debug_ThreadLocal,
    /// This is a global handle, lazily initialized.
    pub wasm_scripts_with_break_points_: Handle<WeakArrayList>,
    /// Ephemeron table caching DebugScriptScopeInfo for Scripts.
    /// This is a global handle, lazily initialized.
    pub script_scope_infos_: Handle<EphemeronHashTable>,
    /// Ephemeron table mapping Scripts to WeakArrayLists of NativeContexts.
    /// This is a global handle, lazily initialized.
    /// Unlike script_scope_infos_, this intentionally survives Debug::Unload():
    /// it is populated regardless of whether a delegate is attached, since it has
    /// to be able to reconstruct the mapping on a later Debugger.enable.
    pub script_to_contexts_: Handle<EphemeronHashTable>,
    /// This is a part of machinery for allowing to ignore side effects for one
    /// call to this API function. See Function::NewInstanceWithSideEffectType().
    /// Since the FunctionTemplateInfo is allowlisted right before the call to
    /// constructor there must be never more than one such object at a time.
    pub ignore_side_effects_for_function_template_info_: Handle<FunctionTemplateInfo>,
    pub isolate_: *mut Isolate,
    /// The isolate id is set by the inspector via an embedder provided RNG
    /// (if provided) but stored in debug instance so we can access it internally
    /// in V8.
    pub isolate_id_: usize,
}

/// Break point handling.
pub type Debug_BreakPointKind = u32;
impl Debug {
    pub const kRegular: Debug_BreakPointKind = 0;
    pub const kInstrumentation: Debug_BreakPointKind = 1;

    #[inline]
    pub unsafe fn wasm_scripts_with_break_points(this: *const Self) -> DirectHandle<WeakArrayList> {
        DirectHandle::<WeakArrayList>::internal_new_T_674_f08ef((*this).wasm_scripts_with_break_points_)
    }

    #[inline]
    pub unsafe fn InitThread(this: *mut Self, lock: *const ExecutionAccess) { Self::ThreadInit(this); }

    #[inline]
    pub unsafe fn CheckExecutionState(this: *mut Self) -> bool { Self::is_active(this) }

    /// Flags and states.
    #[inline]
    pub unsafe fn is_active(this: *const Self) -> bool {
        __atomic_base_bool_0::to_bool(&raw const (*this).is_active_.base)
    }

    #[inline]
    pub unsafe fn in_debug_scope(this: *const Self) -> bool {
        Relaxed_Load_isize(&raw const (*this).thread_local_.current_debug_scope_) != 0
    }

    #[inline]
    pub unsafe fn needs_check_on_function_call(this: *const Self) -> bool { (*this).hook_on_function_call_ }

    #[inline]
    pub unsafe fn set_break_points_active(this: *mut Self, v: bool) { (*this).break_points_active_ = v; }

    #[inline]
    pub unsafe fn break_points_active(this: *const Self) -> bool { (*this).break_points_active_ }

    #[inline]
    pub unsafe fn break_frame_id(this: *mut Self) -> StackFrameId { (*this).thread_local_.break_frame_id_ }

    #[inline]
    pub unsafe fn return_value(this: *mut Self) -> Tagged_Object { (*this).thread_local_.return_value_ }

    #[inline]
    pub unsafe fn set_return_value(this: *mut Self, value: Tagged_Object) {
        (*this).thread_local_.return_value_ = value;
    }

    /// Support for embedding into generated code.
    #[inline]
    pub unsafe fn is_active_address(this: *mut Self) -> usize { &raw mut (*this).is_active_ as usize }

    #[inline]
    pub unsafe fn hook_on_function_call_address(this: *mut Self) -> usize {
        &raw mut (*this).hook_on_function_call_ as usize
    }

    #[inline]
    pub unsafe fn suspended_generator_address(this: *mut Self) -> usize {
        &raw mut (*this).thread_local_.suspended_generator_ as usize
    }

    #[inline]
    pub unsafe fn last_step_action(this: *mut Self) -> StepAction { (*this).thread_local_.last_step_action_ }

    #[inline]
    pub unsafe fn break_on_next_function_call(this: *const Self) -> bool {
        (*this).thread_local_.break_on_next_function_call_
    }

    #[inline]
    pub unsafe fn set_step_over_enters_functions(this: *mut Self, value: bool) {
        (*this).thread_local_.step_over_enters_functions_ = value;
    }

    /// Whether the current StepOver enters functions selected by the delegate.
    #[inline]
    pub unsafe fn step_over_enters_functions(this: *const Self) -> bool {
        (*this).thread_local_.last_step_action_ == StepOver && (*this).thread_local_.step_over_enters_functions_
    }

    #[inline]
    pub unsafe fn scheduled_break_on_function_call(this: *const Self) -> bool {
        !(*this).thread_local_.scheduled_break_on_next_function_call_.base_empty_const_4c3c9()
    }

    #[inline]
    pub unsafe fn scheduled_break_on_next_function_call(this: *const Self) -> EnumSet<u8, i32> {
        (*this).thread_local_.scheduled_break_on_next_function_call_
    }

    /// Raw state, for Debug-internal checks right after a delegate callback
    /// returns while a DebugScope is still on the stack (e.g.
    /// OnInstrumentationBreak).
    #[inline]
    pub unsafe fn has_scheduled_restart_frame(this: *const Self) -> bool {
        (*this).thread_local_.restart_frame_id_ != NO_ID
    }

    /// For code that runs JS or unwinds frames. False while a DebugScope is
    /// active, so embedder JS that runs from inspector notifications does not see
    /// the pending restart.
    #[inline]
    pub unsafe fn IsRestartFrameScheduled(this: *const Self) -> bool {
        !Self::in_debug_scope(this) && Self::has_scheduled_restart_frame(this)
    }

    #[inline]
    pub unsafe fn ShouldRestartFrame(this: *const Self, id: StackFrameId) -> bool {
        Self::IsRestartFrameScheduled(this) && (*this).thread_local_.restart_frame_id_ == id
    }

    #[inline]
    pub unsafe fn clear_restart_frame(this: *mut Self) {
        (*this).thread_local_.restart_frame_id_ = NO_ID;
        (*this).thread_local_.restart_inline_frame_index_ = -1;
    }

    #[inline]
    pub unsafe fn restart_inline_frame_index(this: *const Self) -> i32 {
        (*this).thread_local_.restart_inline_frame_index_
    }

    #[inline]
    pub unsafe fn break_disabled(this: *const Self) -> bool { (*this).break_disabled_ }

    /// For functions in which we cannot set a break point, use a canonical
    /// source position for break points.
    pub const kBreakAtEntryPosition: i32 = 0;

    /// Use -1 to encode instrumentation breakpoints.
    pub const kInstrumentationId: i32 = -1;

    #[inline]
    pub unsafe fn IsolateId(this: *const Self) -> usize { (*this).isolate_id_ }

    #[inline]
    pub unsafe fn SetIsolateId(this: *mut Self, id: usize) { (*this).isolate_id_ = id; }

    #[inline]
    pub unsafe fn ignore_events(this: *const Self) -> bool {
        (*this).is_suppressed_
            || !__atomic_base_bool_0::to_bool(&raw const (*this).is_active_.base)
            || Isolate::debug_execution_mode((*this).isolate_) == DebugInfo::kSideEffects
    }

    #[inline]
    pub unsafe fn clear_suspended_generator(this: *mut Self) {
        Tagged_Object::op_assign(&raw mut (*this).thread_local_.suspended_generator_, Smi::zero().base);
    }

    #[inline]
    pub unsafe fn has_suspended_generator(this: *const Self) -> bool {
        (*this).thread_local_.suspended_generator_.base.op_ne::<1>(Smi::zero().base)
    }
}

/// Per-thread data.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Debug_ThreadLocal {
    /// Top debugger entry.
    pub current_debug_scope_: isize,
    /// Frame id for the frame of the current break.
    pub break_frame_id_: StackFrameId,
    /// Step action for last step performed.
    pub last_step_action_: StepAction,
    /// If set, next PrepareStepIn will ignore this function until stepped into
    /// another function, at which point this will be cleared.
    pub ignore_step_into_function_: Tagged_Object,
    /// If set then we need to repeat StepOut action at return.
    pub fast_forward_to_return_: bool,
    /// If set, StepOver also enters functions selected by the delegate. Set by
    /// StepOver with enter_functions and preserved across internally re-prepared
    /// steps (e.g. stepping out of entered functions or generator initial
    /// yield).
    pub step_over_enters_functions_: bool,
    /// Source statement position from last step next action.
    pub last_statement_position_: i32,
    /// Bytecode offset from last step next action.
    pub last_bytecode_offset_: i32,
    /// Frame pointer from last step next or step frame action.
    pub last_frame_count_: i32,
    /// Frame pointer of the target frame we want to arrive at.
    pub target_frame_count_: i32,
    /// Value of the accumulator at the point of entering the debugger.
    pub return_value_: Tagged_Object,
    /// The suspended generator object to track when stepping.
    pub suspended_generator_: Tagged_Object,
    /// Last used inspector breakpoint id.
    pub last_breakpoint_id_: i32,
    /// This flag is true when SetBreakOnNextFunctionCall is called and it forces
    /// debugger to break on next function call.
    pub break_on_next_function_call_: bool,
    /// Non-empty when we break via stack check (BreakReason::kScheduled or
    /// BreakReason::kOOM). We don't stay paused there but instead "step in" to
    /// the function similar to what "BreakOnNextFunctionCall" does.
    pub scheduled_break_on_next_function_call_: EnumSet<u8, i32>,
    /// Frame ID for the frame that needs to be restarted. StackFrameId::NO_ID
    /// otherwise. The unwinder uses the id to restart execution in this frame
    /// instead of any potential catch handler.
    pub restart_frame_id_: StackFrameId,
    /// If `restart_frame_id_` is an optimized frame, then this index denotes
    /// which of the inlined frames we actually want to restart. The
    /// deoptimizer uses the info to materialize and drop execution into the
    /// right frame.
    pub restart_inline_frame_index_: i32,
    /// If the most recent breakpoint did not result in a break because its
    /// condition was false, we will mute other break reasons if we are still at
    /// the same location. In that case, this points to the SharedFunctionInfo
    /// (if JavaScript) or Script (if Wasm) of the location where stopping has
    /// been muted; otherwise it is Smi::zero().
    pub muted_function_: Tagged_Object,
    /// The source position at which breaking is muted. Only relevant if
    /// muted_function_ is set.
    pub muted_position_: i32,
}

impl Debug_ThreadLocal {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            current_debug_scope_: 0,
            break_frame_id_: 0,
            last_step_action_: 0,
            ignore_step_into_function_: Tagged_Object::new(),
            fast_forward_to_return_: false,
            step_over_enters_functions_: false,
            last_statement_position_: 0,
            last_bytecode_offset_: 0,
            last_frame_count_: 0,
            target_frame_count_: 0,
            return_value_: Tagged_Object::new(),
            suspended_generator_: Tagged_Object::new(),
            last_breakpoint_id_: 0,
            break_on_next_function_call_: false,
            scheduled_break_on_next_function_call_: EnumSet::<u8, i32>::base_new_a428f(),
            restart_frame_id_: 0,
            restart_inline_frame_index_: 0,
            muted_function_: Tagged_Object::new(),
            muted_position_: 0,
        }
    }
}

/// This scope is used to load and enter the debug context and create a new
/// break state.  Leaving the scope will restore the previous state.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScope {
    pub debug_: *mut Debug,
    /// Previous scope if entered recursively.
    pub prev_: *mut DebugScope,
    /// Previous break frame id.
    pub break_frame_id_: StackFrameId,
    pub no_interrupts_: PostponeInterruptsScope,
    /// This is used as a boolean.
    pub terminate_on_resume_: bool,
}

impl rt::Destroy for DebugScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut DebugScope) { DebugScope::dtor(this) }
}

/// This scope is used to handle return values in nested debug break points.
/// When there are nested debug breaks, we use this to restore the return
/// value to the previous state. This is not merged with DebugScope because
/// return_value_ will not be cleared when we use DebugScope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnValueScope {
    pub debug_: *mut Debug,
    /// Previous result.
    pub return_value_: Handle<Object>,
}

impl rt::Destroy for ReturnValueScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReturnValueScope) { ReturnValueScope::dtor(this) }
}

/// Stack allocated class for disabling break.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisableBreak {
    pub debug_: *mut Debug,
    pub previous_break_disabled_: bool,
}

impl rt::Destroy for DisableBreak {
    #[inline(always)]
    unsafe fn destroy(this: *mut DisableBreak) { DisableBreak::dtor(this) }
}

impl DisableBreak {
    #[inline]
    pub unsafe fn new(debug: *mut Debug, disable: bool) -> Self {
        let this = Self { debug_: debug, previous_break_disabled_: (*debug).break_disabled_ };
        (*this.debug_).break_disabled_ = disable;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { (*(*this).debug_).break_disabled_ = (*this).previous_break_disabled_; }
}

/// Stack allocated class for disabling temporary object tracking.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisableTemporaryObjectTracking {
    pub debug_: *mut Debug,
    pub previous_tracking_disabled_: bool,
}

impl DisableTemporaryObjectTracking {
    #[inline]
    pub unsafe fn new(debug: *mut Debug) -> Self {
        let this =
            Self { debug_: debug, previous_tracking_disabled_: Debug::GetTemporaryObjectTrackingDisabled(debug) };
        Debug::SetTemporaryObjectTrackingDisabled(this.debug_, true);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Debug::SetTemporaryObjectTrackingDisabled((*this).debug_, (*this).previous_tracking_disabled_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SuppressDebug {
    pub debug_: *mut Debug,
    pub old_state_: bool,
}

impl rt::Destroy for SuppressDebug {
    #[inline(always)]
    unsafe fn destroy(this: *mut SuppressDebug) { SuppressDebug::dtor(this) }
}

impl SuppressDebug {
    #[inline]
    pub unsafe fn new(debug: *mut Debug) -> Self {
        let this = Self { debug_: debug, old_state_: (*debug).is_suppressed_ };
        (*this.debug_).is_suppressed_ = true;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { (*(*this).debug_).is_suppressed_ = (*this).old_state_; }
}
