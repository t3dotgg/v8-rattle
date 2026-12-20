// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-function-inl.h, src/objects/js-function.cc, src/objects/js-function.h

use crate::builtin::__va_list_tag;
use crate::builtin_definitions::builtin;
use crate::imports::stdout;
use crate::include::v8_internal::kHeapObjectTag;
use crate::include::v8_maybe::{
    Just_bool_148, Just_u32, Just_u32_148, Maybe_PropertyAttributes, Maybe_bool, Maybe_u32, Nothing_bool, Nothing_u32,
    kNullMaybe,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::unique_ptr::unique_ptr_i8_array;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::_IO_FILE;
use crate::src::base::logging::{CmpEQImpl_i32_i32, CmpLEImpl_i32_i32, V8_Fatal};
use crate::src::base::platform::platform::OS;
use crate::src::base::strong_alias::{AllowAllocation, JSDispatchHandle, SafeHeapObjectSize, op_eq_JSDispatchHandle_ref};
use crate::src::baseline::baseline::CanCompileWithBaseline;
use crate::src::baseline::baseline_batch_compiler::BaselineBatchCompiler;
use crate::src::builtins::builtins::{Builtins, tiering_builtin};
use crate::src::codegen::compiler::Compiler;
use crate::src::common::globals::{
    AcquireLoadTag, ConcurrencyMode, IsConcurrent, RelaxedLoadTag, ReleaseStoreTag, ShouldThrow, allocation_type,
    cached_tiering_decision, concurrency_mode, kAcquireLoad, kEmbeddedFeedbackOperandIndex,
    kEmbedderDataSlotSizeInTaggedSlots, kNoSourcePosition, kNullJSDispatchHandle, kRelaxedStore, kReleaseStore,
    kStartAtReceiver, kTaggedSizeLog2, kThrowOnError, kUnaryEmbeddedFeedbackOperandIndex,
    kUninitializedEmbeddedFeedback,
};
use crate::src::common::message_template::message_template;
use crate::src::copies::base::bits::CountLeadingZeros_u32_32;
use crate::src::copies::base::flags::{
    CodeKinds, Flags_DependencyGroup_u32, op_and_CodeKinds_ref_CodeKindFlag, op_and_CodeKinds_ref_CodeKinds_ref,
};
use crate::src::copies::base::logging::{CmpEQImpl_u32_i32, CmpEQImpl_u32_u32, CmpLEImpl_u32_u32};
use crate::src::copies::lib::__optional::comparison::op_eq_CodeKind_CodeKind_0;
use crate::src::copies::lib::__optional::optional::{
    __Cr_optional_function_fn_d5052, optional_CodeKind, optional_DisableTemporaryObjectTracking,
    optional_TieringBuiltin,
};
use crate::src::debug::debug::Debug;
use crate::src::execution::isolate::{Isolate, StackLimitCheck};
use crate::src::execution::messages::MessageLocation;
use crate::src::execution::stack_guard::stack_guard_interrupt_level;
use crate::src::execution::tiering_manager::TieringManager;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle_800e, DirectHandle_AccessorInfo, DirectHandle_ClosureFeedbackCellArray, DirectHandle_Code,
    DirectHandle_Context, DirectHandle_FeedbackVector, DirectHandle_HeapObject, DirectHandle_JSAny,
    DirectHandle_JSBoundFunction, DirectHandle_JSFunction, DirectHandle_JSObject, DirectHandle_JSPrototype,
    DirectHandle_JSReceiver, DirectHandle_JSWrappedFunction, DirectHandle_Map, DirectHandle_Name,
    DirectHandle_NativeContext, DirectHandle_Object, DirectHandle_SharedFunctionInfo, DirectHandle_String_,
    Handle_BytecodeArray, Handle_String_, direct_handle_FeedbackCell_Tagged_FeedbackCell, direct_handle_JSAny,
    direct_handle_JSBoundFunction, direct_handle_JSCallable, direct_handle_JSFunction, direct_handle_JSReceiver,
    direct_handle_Map, direct_handle_Object,
    direct_handle_SharedFunctionInfo_Tagged_SharedFunctionInfo_Isolate_ptr_140, direct_handle_String_, handle_Map,
    handle_String_, indirect_handle_Map,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle_Map, MaybeDirectHandle_Object, MaybeDirectHandle_String_, MaybeHandle_Map, MaybeHandle_String_,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::ic::ic::IC;
use crate::src::init::bootstrapper::Bootstrapper;
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::interpreter::bytecodes::Bytecodes;
use crate::src::logging::log::V8FileLogger;
use crate::src::numbers::conversions::DoubleToInteger;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{
    Cast_053e, Cast_08c0, Cast_17f8, Cast_2741, Cast_51bc, Cast_9f6d, Cast_AbstractCode_Code_Tagged,
    Cast_AbstractCode_c297, Cast_ClassPositions_Object_Tagged, Cast_CodeWrapper_HeapObject_Tagged,
    Cast_Context_Context_Tagged, Cast_FeedbackCell_FeedbackCell_Tagged, Cast_FeedbackVector_3d22,
    Cast_FixedArray_FixedArray_Tagged, Cast_HeapObject_Object_Tagged, Cast_JSAny_Object_Tagged,
    Cast_JSBoundFunction_05be, Cast_JSFunction_JSCallable_Tagged, Cast_JSFunction_d281,
    Cast_JSObject_JSReceiver_DirectHandle, Cast_JSReceiver_HeapObject_Tagged, Cast_JSReceiver_JSPrototype_Tagged,
    Cast_JSReceiver_Object_DirectHandle, Cast_Map_Map_Tagged, Cast_Map_Object_Tagged, Cast_Script_HeapObject_Tagged,
    Cast_String__Object_DirectHandle, Cast_String__Object_Handle, Cast_String__c240,
    TrustedCast_Code_Union_Smi_Code_Tagged, TryCast_JSFunction_Object_DirectHandle, TryCast_Map_HeapObject_Tagged,
    TryCast_Tuple2_HeapObject_Tagged,
};
use crate::src::objects::code::{Code, CodeWrapper};
use crate::src::objects::code_kind::{
    CodeKind, CodeKindIsJSFunction, CodeKindIsOptimizedJSFunction, CodeKindToCodeKindFlag, CodeKindToString, code_kind,
    code_kind_flag, kJSFunctionCodeKindsMask, kOptimizedJSFunctionCodeKindsMask,
};
use crate::src::objects::contexts::{Context, Context_Field};
use crate::src::objects::dependent_code::DependentCode;
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::elements_kind::{
    ElementsKind, FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND, GetCorrespondingRabGsabElementsKind,
    TERMINAL_FAST_ELEMENTS_KIND,
};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::{ClosureFeedbackCellArray, FeedbackMetadata, FeedbackVector, feedback_slot_kind};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::function_kind::{
    IsAsyncFunction, IsAsyncGeneratorFunction, IsClassConstructor, IsDerivedConstructor, IsGeneratorFunction,
    IsResumableFunction,
};
use crate::src::objects::heap_object::{
    HeapObject, IsAccessorInfo_Tagged_HeapObject, IsClassPositions, IsClosureFeedbackCellArray,
    IsContext_Tagged_HeapObject, IsFeedbackVector_Tagged_HeapObject, IsJSBoundFunction_Tagged_HeapObject,
    IsJSFunction_Tagged_HeapObject, IsJSReceiver, IsJSReceiver_Tagged_HeapObject,
    IsJSWrappedFunction_Tagged_HeapObject, IsString, IsTuple2,
};
use crate::src::objects::instance_type::{
    InstanceType, IsJSFunctionWithoutPrototypeMap, IsJSFunction_InstanceType, JS_ASYNC_GENERATOR_OBJECT_TYPE,
    JS_GENERATOR_OBJECT_TYPE, JS_OBJECT_TYPE, JS_RAB_GSAB_DATA_VIEW_TYPE,
};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::lookup::LookupIterator;
use crate::src::objects::map::Map;
use crate::src::objects::map_updater::MapUpdater;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::{IsJSObjectThatCanBeTrackedAsPrototype_Tagged_HeapObject, IsNumber};
use crate::src::objects::objects::{
    Object, SKIP_WRITE_BARRIER, SPECIAL_TRANSITION, ShortPrint__IO_FILE_ptr, UPDATE_WRITE_BARRIER, WriteBarrierMode,
    enforce_define_semantics,
};
use crate::src::objects::oddball_predicates::{IsNull_Tagged_HeapObject, IsTheHole_Tagged_HeapObject, IsUndefined};
use crate::src::objects::property_details::{ABSENT, DONT_ENUM, PropertyAttributes, READ_ONLY};
use crate::src::objects::prototype::PrototypeIterator;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::{IsCompiledScope, SharedFunctionInfo};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::struct_::{ClassPositions, Tuple2};
use crate::src::objects::tagged::{
    Tagged_5e7b, Tagged_69f1, Tagged_AbstractCode, Tagged_ClosureFeedbackCellArray, Tagged_Code, Tagged_Context,
    Tagged_FeedbackCell, Tagged_FeedbackVector, Tagged_FixedArray, Tagged_HeapObject, Tagged_JSAny, Tagged_JSCallable,
    Tagged_JSFunction, Tagged_JSGlobalProxy, Tagged_JSPrototype, Tagged_JSReceiver, Tagged_Map, Tagged_NativeContext,
    Tagged_Object, Tagged_SharedFunctionInfo, Tagged_Tuple2, Tagged_Union_Smi_Code, Tagged_accb,
};
use crate::src::objects::tagged_field::{
    JSDispatchHandleMember, TaggedMember_55dd, TaggedMember_8f8e, TaggedMember_Context, TaggedMember_FeedbackCell,
    TaggedMember_FixedArray, TaggedMember_JSCallable, TaggedMember_NativeContext, TaggedMember_SharedFunctionInfo,
};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::js_dispatch_table::JSDispatchTable;
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::strings::string_builder::IncrementalStringBuilder;
use crate::src::utils::utils::{BytecodeOffset, FeedbackSlot, PrintF, PrintF__IO_FILE_ptr};
use std::mem::offset_of;

impl JSBoundFunction {
    // JSBoundFunction accessors.
    #[inline]
    pub unsafe fn bound_target_function(this: *const Self) -> Tagged_JSCallable {
        (*this).bound_target_function_.load()
    }

    #[inline]
    pub unsafe fn set_bound_target_function(this: *mut Self, value: Tagged_JSCallable, mode: WriteBarrierMode) {
        TaggedMember_JSCallable::store(
            &raw mut (*this).bound_target_function_,
            &raw mut (*this).base.base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn bound_this(this: *const Self) -> Tagged_accb { (*this).bound_this_.load() }

    #[inline]
    pub unsafe fn set_bound_this(this: *mut Self, value: Tagged_accb, mode: WriteBarrierMode) {
        TaggedMember_8f8e::store(&raw mut (*this).bound_this_, &raw mut (*this).base.base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn bound_arguments(this: *const Self) -> Tagged_FixedArray {
        Cast_FixedArray_FixedArray_Tagged((*this).bound_arguments_.load(), SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn set_bound_arguments(this: *mut Self, value: Tagged_FixedArray, mode: WriteBarrierMode) {
        TaggedMember_FixedArray::store(
            &raw mut (*this).bound_arguments_,
            &raw mut (*this).base.base.base.base,
            value,
            mode,
        );
    }
}

impl JSWrappedFunction {
    // JSWrappedFunction accessors.
    #[inline]
    pub unsafe fn wrapped_target_function(this: *const Self) -> Tagged_JSCallable {
        (*this).wrapped_target_function_.load()
    }

    #[inline]
    pub unsafe fn set_wrapped_target_function(this: *mut Self, value: Tagged_JSCallable, mode: WriteBarrierMode) {
        TaggedMember_JSCallable::store(
            &raw mut (*this).wrapped_target_function_,
            &raw mut (*this).base.base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_context(this: *mut Self, value: Tagged_NativeContext, mode: WriteBarrierMode) {
        TaggedMember_NativeContext::store(&raw mut (*this).context_, &raw mut (*this).base.base.base.base, value, mode);
    }
}

impl JSFunction {
    #[inline]
    pub unsafe fn raw_feedback_cell(this: *const Self) -> Tagged_FeedbackCell {
        Cast_FeedbackCell_FeedbackCell_Tagged((*this).feedback_cell_.load(), SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn set_raw_feedback_cell(this: *mut Self, value: Tagged_FeedbackCell, mode: WriteBarrierMode) {
        TaggedMember_FeedbackCell::store(
            &raw mut (*this).feedback_cell_,
            &raw mut (*this).base.base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn raw_feedback_cell_AcquireLoadTag(this: *const Self, p1: AcquireLoadTag) -> Tagged_FeedbackCell {
        Cast_FeedbackCell_FeedbackCell_Tagged(
            TaggedMember_FeedbackCell::Acquire_Load(&raw const (*this).feedback_cell_),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn set_raw_feedback_cell_ReleaseStoreTag(
        this: *mut Self,
        value: Tagged_FeedbackCell,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_FeedbackCell::Release_Store(
            &raw mut (*this).feedback_cell_,
            &raw mut (*this).base.base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn feedback_vector(this: *const Self) -> Tagged_FeedbackVector {
        Cast_FeedbackVector_3d22(
            FeedbackCell::value(Self::raw_feedback_cell(this).op_arrow()),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn closure_feedback_cell_array(this: *const Self) -> Tagged_ClosureFeedbackCellArray {
        Cast_2741(FeedbackCell::value(Self::raw_feedback_cell(this).op_arrow()), SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn CompleteInobjectSlackTrackingIfActive(this: *mut Self, isolate: *mut Isolate) {
        if !Self::has_prototype_slot(this) {
            return;
        }
        let mut initial_map = Tagged_Map::new();
        if Self::TryGetInitialMap(this, &raw mut initial_map)
            && Map::IsInobjectSlackTrackingInProgress(initial_map.op_arrow())
        {
            MapUpdater::CompleteInobjectSlackTracking(isolate, initial_map);
        }
    }

    #[inline]
    pub unsafe fn abstract_code_Isolate(this: *mut Self, isolate: *mut Isolate) -> Tagged_AbstractCode {
        if Self::ActiveTierIsIgnition(this, IsolateForSandbox::new_Isolate(isolate)) {
            Cast_AbstractCode_c297(
                SharedFunctionInfo::GetBytecodeArray_Isolate(Self::shared(this).op_arrow(), isolate),
                SourceLocation::CurrentIfDebug(),
            )
        } else {
            Cast_AbstractCode_Code_Tagged(
                Self::code_AcquireLoadTag(this, IsolateForSandbox::new_Isolate(isolate), kAcquireLoad),
                SourceLocation::CurrentIfDebug(),
            )
        }
    }

    #[inline]
    pub unsafe fn length(this: *mut Self) -> u32 { SharedFunctionInfo::length(Self::shared(this).op_arrow()) as u32 }

    #[inline]
    pub unsafe fn UpdateOptimizedCode(
        this: *mut Self,
        isolate: *mut Isolate,
        code: Tagged_Code,
        mode: WriteBarrierMode,
    ) {
        if Code::is_context_specialized(code.op_arrow()) {
            // We can only set context-specialized code for single-closure cells.
            if HeapObject::map(&raw const (*Self::raw_feedback_cell(this).op_arrow()).base.base)
                .base
                .base
                .op_ne_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).one_closure_cell_map().base.base.base)
            {
                return;
            }
        }
        Self::UpdateCodeImpl(this, isolate, code, mode, false);
    }

    #[inline]
    pub unsafe fn UpdateCodeImpl(
        this: *mut Self,
        isolate: *mut Isolate,
        value: Tagged_Code,
        mode: WriteBarrierMode,
        keep_tiering_request: bool,
    ) {
        let mut handle = Self::dispatch_handle(this);
        if op_eq_JSDispatchHandle_ref(handle, kNullJSDispatchHandle) {
            handle = FeedbackCell::dispatch_handle(Self::raw_feedback_cell(this).op_arrow());
            Self::set_dispatch_handle(this, handle, mode);
        }
        if Code::is_optimized_code(value.op_arrow()) {
            Code::set_js_dispatch_handle(value.op_arrow(), handle);
        }
        if keep_tiering_request {
            JSDispatchTable::SetCodeKeepTieringRequest(
                Isolate::js_dispatch_table(isolate),
                handle,
                value,
                Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base.base),
                isolate,
                mode,
            );
        } else {
            JSDispatchTable::SetCode(
                Isolate::js_dispatch_table(isolate),
                handle,
                value,
                Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base.base),
                isolate,
                mode,
            );
        }
        if (*v8_flags.p()).log_function_events.to_bool() {
            JSDispatchTable::SetTieringRequest(
                Isolate::js_dispatch_table(isolate),
                handle,
                tiering_builtin::kFunctionLogNextExecution,
                isolate,
            );
        }
    }

    #[inline]
    pub unsafe fn UpdateCode(this: *mut Self, isolate: *mut Isolate, code: Tagged_Code, mode: WriteBarrierMode) {
        rt::check!(!Code::is_optimized_code(code.op_arrow()), V8_Fatal, c"!code->is_optimized_code()");
        Self::UpdateCodeImpl(this, isolate, code, mode, false);
    }

    #[inline]
    pub unsafe fn UpdateCodeKeepTieringRequests(
        this: *mut Self,
        isolate: *mut Isolate,
        code: Tagged_Code,
        mode: WriteBarrierMode,
    ) {
        rt::check!(!Code::is_optimized_code(code.op_arrow()), V8_Fatal, c"!code->is_optimized_code()");
        Self::UpdateCodeImpl(this, isolate, code, mode, true);
    }

    #[inline]
    pub unsafe fn code(this: *const Self, isolate: IsolateForSandbox) -> Tagged_Code {
        JSDispatchTable::GetCode(Isolate::js_dispatch_table(Isolate::Current()), Self::dispatch_handle(this))
    }

    #[inline]
    pub unsafe fn code_AcquireLoadTag(
        this: *const Self,
        isolate: IsolateForSandbox,
        tag: AcquireLoadTag,
    ) -> Tagged_Code {
        JSDispatchTable::GetCode(
            Isolate::js_dispatch_table(Isolate::Current()),
            Self::dispatch_handle_AcquireLoadTag(this, tag),
        )
    }

    #[inline]
    pub unsafe fn raw_code(this: *const Self, isolate: IsolateForSandbox) -> Tagged_Union_Smi_Code {
        let handle = Self::dispatch_handle(this);
        if op_eq_JSDispatchHandle_ref(handle, kNullJSDispatchHandle) {
            return Tagged_Union_Smi_Code::new_Smi(Smi::zero());
        }
        Tagged_Union_Smi_Code::new_Code(JSDispatchTable::GetCode(
            Isolate::js_dispatch_table(Isolate::Current()),
            handle,
        ))
    }

    #[inline]
    pub unsafe fn raw_code_AcquireLoadTag(
        this: *const Self,
        isolate: IsolateForSandbox,
        tag: AcquireLoadTag,
    ) -> Tagged_Union_Smi_Code {
        let handle = Self::dispatch_handle_AcquireLoadTag(this, tag);
        if op_eq_JSDispatchHandle_ref(handle, kNullJSDispatchHandle) {
            return Tagged_Union_Smi_Code::new_Smi(Smi::zero());
        }
        Tagged_Union_Smi_Code::new_Code(JSDispatchTable::GetCode(
            Isolate::js_dispatch_table(Isolate::Current()),
            handle,
        ))
    }

    // static
    #[inline]
    pub unsafe fn AllocateDispatchHandle(
        function: DirectHandle_JSFunction,
        isolate: *mut Isolate,
        parameter_count: u16,
        code: DirectHandle_Code,
        mode: WriteBarrierMode,
    ) -> JSDispatchHandle {
        HeapObject::AllocateAndInstallJSDispatchHandle_JSFunction(
            function,
            offset_of!(Self, dispatch_handle_),
            isolate,
            parameter_count,
            code,
            mode,
        )
    }

    #[inline]
    pub unsafe fn clear_dispatch_handle(this: *mut Self) {
        JSDispatchHandleMember::Relaxed_Clear(&raw mut (*this).dispatch_handle_);
    }

    #[inline]
    pub unsafe fn set_dispatch_handle(this: *mut Self, handle: JSDispatchHandle, mode: WriteBarrierMode) {
        JSDispatchHandleMember::Release_Store(
            &raw mut (*this).dispatch_handle_,
            &raw mut (*this).base.base.base.base,
            handle,
            mode,
        );
    }

    #[inline]
    pub unsafe fn dispatch_handle(this: *const Self) -> JSDispatchHandle {
        JSDispatchHandleMember::Relaxed_Load(&raw const (*this).dispatch_handle_)
    }

    #[inline]
    pub unsafe fn dispatch_handle_AcquireLoadTag(this: *const Self, p1: AcquireLoadTag) -> JSDispatchHandle {
        JSDispatchHandleMember::Acquire_Load(&raw const (*this).dispatch_handle_)
    }

    #[inline]
    pub unsafe fn context_AcquireLoadTag(this: *const Self, p1: AcquireLoadTag) -> Tagged_Context {
        Cast_Context_Context_Tagged(
            TaggedMember_Context::Acquire_Load(&raw const (*this).context_),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn set_context_ReleaseStoreTag(
        this: *mut Self,
        value: Tagged_Context,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Context::Release_Store(
            &raw mut (*this).context_,
            &raw mut (*this).base.base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_context(this: *mut Self, value: Tagged_Context, mode: WriteBarrierMode) {
        TaggedMember_Context::store(&raw mut (*this).context_, &raw mut (*this).base.base.base.base, value, mode);
    }

    // TODO(ishell): Why relaxed read but release store?
    #[inline]
    pub unsafe fn shared(this: *const Self) -> Tagged_SharedFunctionInfo {
        Cast_9f6d(
            TaggedMember_SharedFunctionInfo::Relaxed_Load(&raw const (*this).shared_function_info_),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn shared_RelaxedLoadTag(this: *const Self, p1: RelaxedLoadTag) -> Tagged_SharedFunctionInfo {
        Cast_9f6d(
            TaggedMember_SharedFunctionInfo::Relaxed_Load(&raw const (*this).shared_function_info_),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn set_shared(this: *mut Self, value: Tagged_SharedFunctionInfo, mode: WriteBarrierMode) {
        // Release semantics to support acquire read in NeedsResetDueToFlushedBytecode
        TaggedMember_SharedFunctionInfo::Release_Store(
            &raw mut (*this).shared_function_info_,
            &raw mut (*this).base.base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn tiering_in_progress(this: *const Self) -> bool {
        if !Self::has_feedback_vector(this) {
            return false;
        }
        FeedbackVector::tiering_in_progress(Self::feedback_vector(this).op_arrow())
    }

    #[inline]
    pub unsafe fn IsTieringRequestedOrInProgress(this: *const Self, isolate: *mut Isolate) -> bool {
        if !Self::has_feedback_vector(this) {
            return false;
        }
        Self::tiering_in_progress(this)
            || JSDispatchTable::IsTieringRequested(Isolate::js_dispatch_table(isolate), Self::dispatch_handle(this))
    }

    #[inline]
    pub unsafe fn IsMaglevRequested(this: *const Self, isolate: *mut Isolate) -> bool {
        let jdt: *mut JSDispatchTable = Isolate::js_dispatch_table(isolate);
        let entrypoint = JSDispatchTable::GetEntrypoint(jdt, Self::dispatch_handle(this));
        let embedded_data = EmbeddedData::FromBlob_Isolate_ptr(isolate);
        if entrypoint == EmbeddedData::InstructionStartOf(&raw const embedded_data, builtin::StartMaglevOptimizeJob) {
            return tiering_builtin::kStartMaglevOptimizeJob != tiering_builtin::kFunctionLogNextExecution;
        }
        if entrypoint == EmbeddedData::InstructionStartOf(&raw const embedded_data, builtin::OptimizeMaglevEager) {
            return tiering_builtin::kOptimizeMaglevEager != tiering_builtin::kFunctionLogNextExecution;
        }
        false
    }

    #[inline]
    pub unsafe fn IsTurbofanRequested(this: *const Self, isolate: *mut Isolate) -> bool {
        let jdt: *mut JSDispatchTable = Isolate::js_dispatch_table(isolate);
        let entrypoint = JSDispatchTable::GetEntrypoint(jdt, Self::dispatch_handle(this));
        let embedded_data = EmbeddedData::FromBlob_Isolate_ptr(isolate);
        if entrypoint == EmbeddedData::InstructionStartOf(&raw const embedded_data, builtin::StartTurbofanOptimizeJob) {
            return tiering_builtin::kStartTurbofanOptimizeJob != tiering_builtin::kFunctionLogNextExecution;
        }
        if entrypoint == EmbeddedData::InstructionStartOf(&raw const embedded_data, builtin::OptimizeTurbofanEager) {
            return tiering_builtin::kOptimizeTurbofanEager != tiering_builtin::kFunctionLogNextExecution;
        }
        false
    }

    #[inline]
    pub unsafe fn IsOptimizationRequested(this: *const Self, isolate: *mut Isolate) -> bool {
        Self::IsMaglevRequested(this, isolate) || Self::IsTurbofanRequested(this, isolate)
    }

    #[inline(always)]
    pub unsafe fn GetRequestedOptimizationIfAny(
        this: *const Self,
        isolate: *mut Isolate,
        mode: ConcurrencyMode,
    ) -> optional_CodeKind {
        let jdt: *mut JSDispatchTable = Isolate::js_dispatch_table(isolate);
        let mut entrypoint = JSDispatchTable::GetEntrypoint(jdt, Self::dispatch_handle(this));
        let embedded_data = EmbeddedData::FromBlob_Isolate_ptr(isolate);
        let mut builtin =
            JSFunction_GetRequestedOptimizationIfAny_Lambda::call(&JSFunction_GetRequestedOptimizationIfAny_Lambda {
                entrypoint: &raw mut entrypoint,
                embedded_data: &raw const embedded_data,
            });
        if !builtin.to_bool() {
            return optional_CodeKind::new();
        }
        match *optional_TieringBuiltin::op_deref(&raw mut builtin) {
            tiering_builtin::kOptimizeMaglevEager => {
                if mode == concurrency_mode::kSynchronous {
                    return optional_CodeKind::new_CodeKind_0(code_kind::MAGLEV);
                }
            }
            tiering_builtin::kStartMaglevOptimizeJob => {
                if mode == concurrency_mode::kConcurrent {
                    return optional_CodeKind::new_CodeKind_0(code_kind::MAGLEV);
                }
            }
            tiering_builtin::kOptimizeTurbofanEager => {
                if mode == concurrency_mode::kSynchronous {
                    return optional_CodeKind::new_CodeKind_0(code_kind::TURBOFAN_JS);
                }
            }
            tiering_builtin::kStartTurbofanOptimizeJob => {
                if mode == concurrency_mode::kConcurrent {
                    return optional_CodeKind::new_CodeKind_0(code_kind::TURBOFAN_JS);
                }
            }
            tiering_builtin::kMarkLazyDeoptimized
            | tiering_builtin::kMarkReoptimizeLazyDeoptimized
            | tiering_builtin::kMarkFlushed
            | tiering_builtin::kFunctionLogNextExecution => {}
            _ => {}
        }
        optional_CodeKind::new()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSFunction_GetRequestedOptimizationIfAny_Lambda {
    pub entrypoint: *mut usize,
    pub embedded_data: *const EmbeddedData,
}

impl JSFunction_GetRequestedOptimizationIfAny_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> optional_TieringBuiltin {
        if *(*this).entrypoint
            == EmbeddedData::InstructionStartOf((*this).embedded_data, builtin::StartMaglevOptimizeJob)
        {
            return optional_TieringBuiltin::new_TieringBuiltin_0(tiering_builtin::kStartMaglevOptimizeJob);
        }
        if *(*this).entrypoint == EmbeddedData::InstructionStartOf((*this).embedded_data, builtin::OptimizeMaglevEager)
        {
            return optional_TieringBuiltin::new_TieringBuiltin_0(tiering_builtin::kOptimizeMaglevEager);
        }
        if *(*this).entrypoint
            == EmbeddedData::InstructionStartOf((*this).embedded_data, builtin::StartTurbofanOptimizeJob)
        {
            return optional_TieringBuiltin::new_TieringBuiltin_0(tiering_builtin::kStartTurbofanOptimizeJob);
        }
        if *(*this).entrypoint
            == EmbeddedData::InstructionStartOf((*this).embedded_data, builtin::OptimizeTurbofanEager)
        {
            return optional_TieringBuiltin::new_TieringBuiltin_0(tiering_builtin::kOptimizeTurbofanEager);
        }
        if *(*this).entrypoint
            == EmbeddedData::InstructionStartOf((*this).embedded_data, builtin::FunctionLogNextExecution)
        {
            return optional_TieringBuiltin::new_TieringBuiltin_0(tiering_builtin::kFunctionLogNextExecution);
        }
        if *(*this).entrypoint
            == EmbeddedData::InstructionStartOf((*this).embedded_data, builtin::MarkReoptimizeLazyDeoptimized)
        {
            return optional_TieringBuiltin::new_TieringBuiltin_0(tiering_builtin::kMarkReoptimizeLazyDeoptimized);
        }
        if *(*this).entrypoint == EmbeddedData::InstructionStartOf((*this).embedded_data, builtin::MarkLazyDeoptimized)
        {
            return optional_TieringBuiltin::new_TieringBuiltin_0(tiering_builtin::kMarkLazyDeoptimized);
        }
        if *(*this).entrypoint == EmbeddedData::InstructionStartOf((*this).embedded_data, builtin::MarkFlushed) {
            return optional_TieringBuiltin::new_TieringBuiltin_0(tiering_builtin::kMarkFlushed);
        }
        optional_TieringBuiltin::new()
    }
}

impl JSFunction {
    #[inline]
    pub unsafe fn ResetTieringRequests(this: *mut Self, isolate: *mut Isolate) {
        if Self::has_feedback_vector(this) {
            FeedbackVector::reset_osr_urgency(Self::feedback_vector(this).op_arrow());
        }
        JSDispatchTable::ResetTieringRequest(Isolate::js_dispatch_table(isolate), Self::dispatch_handle(this));
    }

    #[inline]
    pub unsafe fn SetTieringInProgress(
        this: *mut Self,
        isolate: *mut Isolate,
        in_progress: bool,
        osr_offset: BytecodeOffset,
    ) {
        if !Self::has_feedback_vector(this) {
            return;
        }
        if osr_offset.IsNone() {
            FeedbackVector::set_tiering_in_progress(Self::feedback_vector(this).op_arrow(), in_progress);
            Self::SetInterruptBudget(this, isolate, budget_modification::kReset, optional_CodeKind::new());
        } else {
            FeedbackVector::set_osr_tiering_in_progress(Self::feedback_vector(this).op_arrow(), in_progress);
        }
    }

    #[inline]
    pub unsafe fn osr_tiering_in_progress(this: *mut Self) -> bool {
        FeedbackVector::osr_tiering_in_progress(Self::feedback_vector(this).op_arrow())
    }

    #[inline]
    pub unsafe fn has_feedback_vector(this: *const Self) -> bool {
        SharedFunctionInfo::is_compiled(Self::shared(this).op_arrow())
            && IsFeedbackVector_Tagged_HeapObject(FeedbackCell::value(Self::raw_feedback_cell(this).op_arrow()).base)
    }

    #[inline]
    pub unsafe fn has_closure_feedback_cell_array(this: *const Self) -> bool {
        SharedFunctionInfo::is_compiled(Self::shared(this).op_arrow())
            && IsClosureFeedbackCellArray(FeedbackCell::value(Self::raw_feedback_cell(this).op_arrow()).base)
    }

    #[inline]
    pub unsafe fn context(this: *mut Self) -> Tagged_Context {
        Cast_Context_Context_Tagged((*this).context_.load(), SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn has_context(this: *const Self) -> bool { IsContext_Tagged_HeapObject((*this).context_.load().base) }

    #[inline]
    pub unsafe fn global_proxy(this: *mut Self) -> Tagged_JSGlobalProxy {
        Context::global_proxy(Self::context(this).op_arrow())
    }

    #[inline]
    pub unsafe fn native_context(this: *mut Self) -> Tagged_NativeContext {
        Context::native_context(Self::context(this).op_arrow())
    }
}

impl JSFunctionWithPrototype {
    #[inline]
    pub unsafe fn prototype_or_initial_map(this: *const Self, p1: AcquireLoadTag) -> Tagged_5e7b {
        Cast_053e(
            TaggedMember_55dd::Acquire_Load(&raw const (*this).prototype_or_initial_map_),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn set_prototype_or_initial_map(
        this: *mut Self,
        value: Tagged_5e7b,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_55dd::Release_Store(
            &raw mut (*this).prototype_or_initial_map_,
            &raw mut (*this).base.base.base.base.base,
            value,
            mode,
        );
    }
}

impl JSFunction {
    #[inline]
    pub unsafe fn prototype_or_initial_map(this: *const Self, tag: AcquireLoadTag) -> Tagged_5e7b {
        JSFunctionWithPrototype::prototype_or_initial_map(
            Cast_17f8(this, SourceLocation::CurrentIfDebug()).op_arrow(),
            tag,
        )
    }

    #[inline]
    pub unsafe fn set_prototype_or_initial_map(
        this: *mut Self,
        value: Tagged_5e7b,
        tag: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        JSFunctionWithPrototype::set_prototype_or_initial_map(
            Cast_17f8(this, SourceLocation::CurrentIfDebug()).op_arrow(),
            value,
            tag,
            mode,
        );
    }

    #[inline]
    pub unsafe fn has_prototype_slot(this: *const Self) -> bool {
        // It's slightly cheaper to check for JSFunctionWithoutPrototype because
        // there's only one such instance type.
        !IsJSFunctionWithoutPrototypeMap(HeapObject::map(&raw const (*this).base.base.base.base))
    }
}

// This struct is defined outside of JSFunction class because the V8_OBJECT
// macro enables "-Wpadded" warning (requirement for explicit padding) which
// we don't need for this struct.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSFunction_PrototypeOrInitialMapData {
    pub instance_prototype: Tagged_JSPrototype,
    pub non_instance_prototype_tuple: Tagged_Tuple2,
    pub non_instance_prototype: Tagged_JSAny,
    pub initial_map: Tagged_Map,
    pub has_instance_prototype: bool,
    pub has_non_instance_prototype: bool,
    pub has_initial_map: bool,
}

impl JSFunction_PrototypeOrInitialMapData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            instance_prototype: Tagged_JSPrototype::new(),
            non_instance_prototype_tuple: Tagged_Tuple2::new(),
            non_instance_prototype: Tagged_JSAny::new(),
            initial_map: Tagged_Map::new(),
            has_instance_prototype: false,
            has_non_instance_prototype: false,
            has_initial_map: false,
        }
    }
}

impl JSFunction {
    #[inline]
    pub unsafe fn TryGetPrototypeOrInitialMap(
        this: *const Self,
        out: *mut JSFunction_PrototypeOrInitialMapData,
    ) -> bool {
        let mut proto_or_map = Self::prototype_or_initial_map(this, kAcquireLoad).base;
        if IsTheHole_Tagged_HeapObject(proto_or_map) {
            return false;
        }
        (*out).has_instance_prototype = false;
        (*out).has_non_instance_prototype = false;
        (*out).has_initial_map = false;
        let mut tuple = Tagged_Tuple2::new();
        if TryCast_Tuple2_HeapObject_Tagged(proto_or_map, &raw mut tuple) {
            (*out).non_instance_prototype_tuple = tuple;
            (*out).has_non_instance_prototype = true;
            (*out).non_instance_prototype =
                Cast_JSAny_Object_Tagged(Tuple2::value2(tuple.op_arrow()), SourceLocation::CurrentIfDebug());
            proto_or_map =
                Cast_HeapObject_Object_Tagged(Tuple2::value1(tuple.op_arrow()), SourceLocation::CurrentIfDebug());
        }
        let mut initial_map = Tagged_Map::new();
        if TryCast_Map_HeapObject_Tagged(proto_or_map, &raw mut initial_map) {
            (*out).instance_prototype = Map::prototype(initial_map.op_arrow());
            (*out).has_initial_map = true;
            (*out).initial_map = initial_map;
            (*out).has_instance_prototype = !IsNull_Tagged_HeapObject((*out).instance_prototype.base);
            return true;
        }
        (*out).has_instance_prototype = true;
        Tagged_JSPrototype::op_assign_JSReceiver(
            &raw mut (*out).instance_prototype,
            Cast_JSReceiver_HeapObject_Tagged(proto_or_map, SourceLocation::CurrentIfDebug()),
        );
        true
    }

    #[inline]
    pub unsafe fn TryGetInitialMap(this: *const Self, out_initial_map: *mut Tagged_Map) -> bool {
        let mut pomd = JSFunction_PrototypeOrInitialMapData::new();
        if !Self::TryGetPrototypeOrInitialMap(this, &raw mut pomd) {
            return false;
        }
        if pomd.has_initial_map {
            *out_initial_map = pomd.initial_map;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn initial_map(this: *const Self) -> Tagged_Map {
        let mut initial_map = Tagged_Map::new();
        let succeeded = Self::TryGetInitialMap(this, &raw mut initial_map);
        initial_map
    }

    #[inline]
    pub unsafe fn has_initial_map(this: *const Self) -> bool {
        let mut initial_map = Tagged_Map::new();
        Self::TryGetInitialMap(this, &raw mut initial_map)
    }

    #[inline]
    pub unsafe fn has_instance_prototype(this: *const Self) -> bool {
        let mut pomd = JSFunction_PrototypeOrInitialMapData::new();
        if !Self::TryGetPrototypeOrInitialMap(this, &raw mut pomd) {
            return false;
        }
        pomd.has_instance_prototype
    }

    #[inline]
    pub unsafe fn has_prototype(this: *const Self) -> bool {
        let mut pomd = JSFunction_PrototypeOrInitialMapData::new();
        Self::TryGetPrototypeOrInitialMap(this, &raw mut pomd)
    }

    #[inline]
    pub unsafe fn has_prototype_property(this: *const Self) -> bool {
        (Self::has_prototype_slot(this)
            && Map::is_constructor(HeapObject::map(&raw const (*this).base.base.base.base).op_arrow()))
            || IsGeneratorFunction(SharedFunctionInfo::kind(Self::shared(this).op_arrow()))
    }

    #[inline]
    pub unsafe fn PrototypeRequiresRuntimeLookup(this: *const Self) -> bool {
        if !Self::has_prototype_property(this) {
            return true;
        }
        let proto_or_map =
            Tagged_Object::new_TaggedImpl_1_usize(Self::prototype_or_initial_map(this, kAcquireLoad).base.base);
        IsTuple2(proto_or_map)
    }

    #[inline]
    pub unsafe fn GetIntrinsicDefaultProto(this: *const Self) -> Tagged_JSReceiver {
        let kind = SharedFunctionInfo::kind(Self::shared(this).op_arrow());
        let native_context = Context::native_context(Self::context_AcquireLoadTag(this, kAcquireLoad).op_arrow());
        Tagged_JSReceiver::new_JSObject(if IsGeneratorFunction(kind) {
            if IsAsyncFunction(kind) {
                Context::initial_async_generator_prototype(native_context.op_arrow() as *const Context)
            } else {
                Context::initial_generator_prototype(native_context.op_arrow() as *const Context)
            }
        } else {
            Context::initial_object_prototype(native_context.op_arrow() as *const Context)
        })
    }

    #[inline]
    pub unsafe fn instance_prototype(this: *const Self) -> Tagged_JSReceiver {
        let mut pomd = JSFunction_PrototypeOrInitialMapData::new();
        let succeeded = Self::TryGetPrototypeOrInitialMap(this, &raw mut pomd);
        Cast_JSReceiver_JSPrototype_Tagged(pomd.instance_prototype, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn prototype(this: *const Self) -> Tagged_JSAny {
        let mut pomd = JSFunction_PrototypeOrInitialMapData::new();
        let succeeded = Self::TryGetPrototypeOrInitialMap(this, &raw mut pomd);
        if pomd.has_non_instance_prototype {
            return pomd.non_instance_prototype;
        }
        Tagged_JSAny::new_JSPrototype(pomd.instance_prototype)
    }

    #[inline]
    pub unsafe fn is_compiled(this: *const Self, isolate: IsolateForSandbox) -> bool {
        !op_eq_JSDispatchHandle_ref(Self::dispatch_handle_AcquireLoadTag(this, kAcquireLoad), kNullJSDispatchHandle)
            && Code::builtin_id(Self::code_AcquireLoadTag(this, isolate, kAcquireLoad).op_arrow())
                != builtin::CompileLazy
            && SharedFunctionInfo::is_compiled(Self::shared(this).op_arrow())
    }

    #[inline]
    pub unsafe fn NeedsResetDueToFlushedBytecode(this: *mut Self, isolate: *mut Isolate) -> bool {
        // The function is only used sequentially. Concurrent cases need to take care
        // of loading the fields themselves.
        let sfi = Cast_9f6d(Self::shared(this), SourceLocation::CurrentIfDebug());
        let code = TrustedCast_Code_Union_Smi_Code_Tagged(
            Self::raw_code(this, IsolateForSandbox::new_Isolate(isolate)),
            SourceLocation::CurrentIfDebug(),
        );
        Self::NeedsResetDueToFlushedBytecode_Tagged_SharedFunctionInfo(this, isolate, sfi, code)
    }

    #[inline]
    pub unsafe fn NeedsResetDueToFlushedBytecode_Tagged_SharedFunctionInfo(
        this: *mut Self,
        isolate: *mut Isolate,
        sfi: Tagged_SharedFunctionInfo,
        code: Tagged_Code,
    ) -> bool {
        !SharedFunctionInfo::is_compiled(sfi.op_arrow())
            && (Code::builtin_id(code.op_arrow()) != builtin::CompileLazy
                || Self::IsOptimizationRequested(this, isolate))
    }

    #[inline]
    pub unsafe fn NeedsResetDueToFlushedBaselineCode(this: *mut Self, isolate: IsolateForSandbox) -> bool {
        Code::kind(Self::code(this, isolate).op_arrow()) == code_kind::BASELINE
            && !SharedFunctionInfo::HasBaselineCode(Self::shared(this).op_arrow())
    }

    #[inline]
    pub unsafe fn ResetIfCodeFlushed(
        this: *mut Self,
        isolate: *mut Isolate,
        gc_notify_updated_slot: *mut __Cr_optional_function_fn_d5052,
    ) {
        let kBytecodeCanFlush: bool =
            (*v8_flags.p()).flush_bytecode.to_bool() || (*v8_flags.p()).stress_snapshot.to_bool();
        let kBaselineCodeCanFlush: bool =
            (*v8_flags.p()).flush_baseline_code.to_bool() || (*v8_flags.p()).stress_snapshot.to_bool();
        if !kBytecodeCanFlush && !kBaselineCodeCanFlush {
            return;
        }
        if kBytecodeCanFlush && Self::NeedsResetDueToFlushedBytecode(this, isolate) {
            // Bytecode was flushed and function is now uncompiled, reset JSFunction
            // by setting code to CompileLazy and clearing the feedback vector.
            Self::ResetTieringRequests(this, isolate);
            Self::UpdateCode(
                this,
                isolate,
                Builtins::code_handle(Isolate::builtins(isolate), builtin::CompileLazy).op_deref(),
                SKIP_WRITE_BARRIER,
            );
            {
                rt::large_temp!(t_1, __Cr_optional_function_fn_d5052);
                FeedbackCell::reset_feedback_vector(Self::raw_feedback_cell(this).op_arrow(), {
                    __Cr_optional_function_fn_d5052::ctor(t_1.p(), gc_notify_updated_slot);
                    t_1.live()
                });
            }
            return;
        }
        if kBaselineCodeCanFlush
            && Self::NeedsResetDueToFlushedBaselineCode(this, IsolateForSandbox::new_Isolate(isolate))
        {
            // Flush baseline code from the closure if required
            Self::ResetTieringRequests(this, isolate);
            Self::UpdateCode(
                this,
                isolate,
                Builtins::code_handle(Isolate::builtins(isolate), builtin::InterpreterEntryTrampoline).op_deref(),
                SKIP_WRITE_BARRIER,
            );
        }
    }

    pub unsafe fn GetAttachedCodeKinds(this: *const Self, isolate: IsolateForSandbox) -> CodeKinds {
        let kind = Code::kind(Self::code(this, isolate).op_arrow());
        if !CodeKindIsJSFunction(kind) {
            return CodeKinds::new();
        }
        if CodeKindIsOptimizedJSFunction(kind) && Code::marked_for_deoptimization(Self::code(this, isolate).op_arrow())
        {
            return CodeKinds::new();
        }
        CodeKinds::new_CodeKindFlag(CodeKindToCodeKindFlag(kind))
    }

    pub unsafe fn GetAvailableCodeKinds(this: *const Self, isolate: IsolateForSandbox) -> CodeKinds {
        let mut result = Self::GetAttachedCodeKinds(this, isolate);
        if op_and_CodeKinds_ref_CodeKindFlag(result, code_kind_flag::INTERPRETED_FUNCTION).to_i32() == 0 {
            // The SharedFunctionInfo could have attached bytecode.
            if SharedFunctionInfo::HasBytecodeArray(Self::shared(this).op_arrow()) {
                CodeKinds::op_or_assign(&raw mut result, code_kind_flag::INTERPRETED_FUNCTION);
            }
        }
        if op_and_CodeKinds_ref_CodeKindFlag(result, code_kind_flag::BASELINE).to_i32() == 0 {
            // The SharedFunctionInfo could have attached baseline code.
            if SharedFunctionInfo::HasBaselineCode(Self::shared(this).op_arrow()) {
                CodeKinds::op_or_assign(&raw mut result, code_kind_flag::BASELINE);
            }
        }
        result
    }

    pub unsafe fn TraceOptimizationStatus(this: *mut Self, format: *const i8, va_: rt::Varargs) {
        if !(*v8_flags.p()).trace_opt_status.to_bool() {
            return;
        }
        let isolate = Isolate::Current();
        PrintF(c"[optimization status (".as_ptr(), rt::va!());
        {
            let mut arguments = rt::room!([__va_list_tag; 1]);
            rt::va_start(&raw mut arguments as *mut rt::VaList, va_);
            OS::VPrint(format, &raw mut arguments as *mut __va_list_tag);
        }
        PrintF(c")".as_ptr(), rt::va!());
        if rt::strlen(rt::scoped(Self::DebugNameCStr(this)).0.get()) == 0 {
            PrintF(
                c" (anonymous %p)".as_ptr(),
                rt::va!(HeapObject::ptr(&raw const (*this).base.base.base.base) as *mut rt::c_void),
            );
        } else {
            PrintF(c" %s".as_ptr(), rt::va!(rt::scoped(Self::DebugNameCStr(this)).0.get()));
        }
        if !Self::has_feedback_vector(this) {
            PrintF(c" !feedback]\n".as_ptr(), rt::va!());
            return;
        }
        PrintF(
            c" %s".as_ptr(),
            rt::va!(CodeKindToString(*optional_CodeKind::__Cr_value_2debd(&mut Self::GetActiveTier(
                this,
                IsolateForSandbox::new_Isolate(isolate)
            )))),
        );
        if Self::IsMaglevRequested(this, isolate) {
            PrintF(c" ^M".as_ptr(), rt::va!());
        } else if Self::IsTurbofanRequested(this, isolate) {
            PrintF(c" ^TF".as_ptr(), rt::va!());
        }
        let feedback = Self::feedback_vector(this);
        let metadata = FeedbackVector::metadata(feedback.op_arrow());
        let mut i: i32 = 0;
        while i < FeedbackMetadata::slot_count(metadata.op_arrow()) {
            let slot = FeedbackSlot::new_i32(i);
            if FeedbackMetadata::GetKind(metadata.op_arrow(), slot) == feedback_slot_kind::kJumpLoop {
                let value = FeedbackVector::Get(feedback.op_arrow(), slot);
                if value.base.IsCleared() {
                    PrintF(c" .".as_ptr(), rt::va!());
                } else {
                    let code = CodeWrapper::code(
                        Cast_CodeWrapper_HeapObject_Tagged(
                            value.base.GetHeapObjectAssumeWeak(),
                            SourceLocation::CurrentIfDebug(),
                        )
                        .op_arrow(),
                        IsolateForSandbox::new_Isolate(isolate),
                    );
                    PrintF(c" %i:".as_ptr(), rt::va!(Code::osr_offset(code.op_arrow()).ToInt()));
                    if Code::kind(code.op_arrow()) == code_kind::MAGLEV {
                        PrintF(c"m".as_ptr(), rt::va!());
                    } else {
                        PrintF(c"t".as_ptr(), rt::va!());
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        PrintF(c"]\n".as_ptr(), rt::va!());
    }

    pub unsafe fn HasAttachedOptimizedCode(this: *const Self, isolate: IsolateForSandbox) -> bool {
        let result = Self::GetAttachedCodeKinds(this, isolate);
        op_and_CodeKinds_ref_CodeKinds_ref(result, kOptimizedJSFunctionCodeKindsMask).to_i32() != 0
    }

    pub unsafe fn HasAvailableHigherTierCodeThan(
        this: *const Self,
        isolate: IsolateForSandbox,
        kind: CodeKind,
    ) -> bool {
        Self::HasAvailableHigherTierCodeThanWithFilter(this, isolate, kind, kJSFunctionCodeKindsMask)
    }

    pub unsafe fn HasAvailableHigherTierCodeThanWithFilter(
        this: *const Self,
        isolate: IsolateForSandbox,
        kind: CodeKind,
        filter_mask: CodeKinds,
    ) -> bool {
        let kind_as_int_flag = CodeKindToCodeKindFlag(kind);
        // Smear right - any higher present bit means we have a higher tier available.
        let mask: i32 = kind_as_int_flag | kind_as_int_flag.wrapping_sub(1);
        let masked_available_kinds =
            op_and_CodeKinds_ref_CodeKinds_ref(Self::GetAvailableCodeKinds(this, isolate), filter_mask);
        op_and_CodeKinds_ref_CodeKinds_ref(masked_available_kinds, CodeKinds::new_i32(!mask)).to_i32() != 0
    }

    pub unsafe fn HasAvailableOptimizedCode(this: *const Self, isolate: IsolateForSandbox) -> bool {
        let result = Self::GetAvailableCodeKinds(this, isolate);
        op_and_CodeKinds_ref_CodeKinds_ref(result, kOptimizedJSFunctionCodeKindsMask).to_i32() != 0
    }

    pub unsafe fn HasAttachedCodeKind(this: *const Self, isolate: IsolateForSandbox, kind: CodeKind) -> bool {
        let result = Self::GetAttachedCodeKinds(this, isolate);
        op_and_CodeKinds_ref_CodeKindFlag(result, CodeKindToCodeKindFlag(kind)).to_i32() != 0
    }

    pub unsafe fn HasAvailableCodeKind(this: *const Self, isolate: IsolateForSandbox, kind: CodeKind) -> bool {
        let result = Self::GetAvailableCodeKinds(this, isolate);
        op_and_CodeKinds_ref_CodeKindFlag(result, CodeKindToCodeKindFlag(kind)).to_i32() != 0
    }
}

pub unsafe fn HighestTierOf(kinds: CodeKinds, highest_tier: *mut CodeKind) -> bool {
    // Higher tiers > lower tiers.
    if kinds.to_i32() == 0 {
        return false;
    }
    let highest_tier_log2 = 31u32.wrapping_sub(CountLeadingZeros_u32_32(kinds.to_i32() as u32)) as i32;
    *highest_tier = highest_tier_log2 as CodeKind;
    true
}

impl JSFunction {
    pub unsafe fn GetActiveTier(this: *const Self, isolate: IsolateForSandbox) -> optional_CodeKind {
        let mut highest_tier: CodeKind = 0;
        if !HighestTierOf(Self::GetAvailableCodeKinds(this, isolate), &raw mut highest_tier) {
            return optional_CodeKind::new();
        }
        optional_CodeKind::new_CodeKind_0(highest_tier)
    }

    pub unsafe fn ActiveTierIsIgnition(this: *const Self, isolate: IsolateForSandbox) -> bool {
        op_eq_CodeKind_CodeKind_0(&Self::GetActiveTier(this, isolate), &code_kind::INTERPRETED_FUNCTION)
    }

    pub unsafe fn ActiveTierIsBaseline(this: *const Self, isolate: IsolateForSandbox) -> bool {
        op_eq_CodeKind_CodeKind_0(&Self::GetActiveTier(this, isolate), &code_kind::BASELINE)
    }

    pub unsafe fn ActiveTierIsMaglev(this: *const Self, isolate: IsolateForSandbox) -> bool {
        op_eq_CodeKind_CodeKind_0(&Self::GetActiveTier(this, isolate), &code_kind::MAGLEV)
    }

    pub unsafe fn ActiveTierIsTurbofan(this: *const Self, isolate: IsolateForSandbox) -> bool {
        op_eq_CodeKind_CodeKind_0(&Self::GetActiveTier(this, isolate), &code_kind::TURBOFAN_JS)
    }

    pub unsafe fn CanDiscardCompiled(this: *const Self, isolate: IsolateForSandbox) -> bool {
        // Essentially, what we are asking here is, has this function been compiled
        // from JS code? We can currently tell only indirectly, by looking at
        // available code kinds. If any JS code kind exists, we can discard.
        //
        // Attached optimized code that is marked for deoptimization will not show up
        // in the list of available code kinds, thus we must check for it manually.
        //
        // Note that when the function has not yet been compiled we also return
        // false; that's fine, since nothing must be discarded in that case.
        if CodeKindIsOptimizedJSFunction(Code::kind(Self::code(this, isolate).op_arrow())) {
            return true;
        }
        let result = Self::GetAvailableCodeKinds(this, isolate);
        op_and_CodeKinds_ref_CodeKinds_ref(result, kJSFunctionCodeKindsMask).to_i32() != 0
    }

    pub unsafe fn GetFunctionPrototype(
        isolate: *mut Isolate,
        function: DirectHandle_JSFunction,
    ) -> DirectHandle_Object {
        if !Self::has_prototype(function.op_arrow().op_arrow().op_arrow()) {
            // Disable temporary object tracking when lazily allocating .prototype for
            // permanent functions. This prevents new permanent objects from being
            // confused with dead temporary objects that left behind stale ranges.
            let mut no_temp_tracking = optional_DisableTemporaryObjectTracking::new();
            let _no_temp_tracking = rt::guard(&raw mut no_temp_tracking);
            if !Debug::IsTemporaryObject(Isolate::debug(isolate), DirectHandle_HeapObject::new_JSFunction(function)) {
                optional_DisableTemporaryObjectTracking::emplace_Debug_ptr_0(
                    &raw mut no_temp_tracking,
                    &mut Isolate::debug(isolate),
                );
            }
            let proto = Factory::NewFunctionPrototype(Isolate::factory(isolate), function);
            Self::SetPrototype(isolate, function, DirectHandle_Object::new_JSObject_DirectHandle_JSObject(proto));
        }
        DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            Self::prototype(function.op_arrow().op_arrow().op_arrow()).base,
            isolate,
        )
    }

    pub unsafe fn RequestOptimization(
        this: *mut Self,
        isolate: *mut Isolate,
        target_kind: CodeKind,
        mut mode: ConcurrencyMode,
    ) {
        if !Isolate::concurrent_recompilation_enabled(isolate) || Bootstrapper::IsActive(Isolate::bootstrapper(isolate))
        {
            mode = concurrency_mode::kSynchronous;
        }
        if IsConcurrent(mode) {
            if Self::tiering_in_progress(this) {
                if (*v8_flags.p()).trace_concurrent_recompilation.to_bool() {
                    PrintF(c"  ** Not marking ".as_ptr(), rt::va!());
                    ShortPrint__IO_FILE_ptr(
                        Tagged_Object::new_HeapObject_ptr(&raw const (*this).base.base.base.base),
                        *stdout.p(),
                    );
                    PrintF(c" -- already in optimization queue.\n".as_ptr(), rt::va!());
                }
                return;
            }
            if (*v8_flags.p()).trace_concurrent_recompilation.to_bool() {
                PrintF(c"  ** Marking ".as_ptr(), rt::va!());
                ShortPrint__IO_FILE_ptr(
                    Tagged_Object::new_HeapObject_ptr(&raw const (*this).base.base.base.base),
                    *stdout.p(),
                );
                PrintF(c" for concurrent %s recompilation.\n".as_ptr(), rt::va!(CodeKindToString(target_kind)));
            }
        }
        let jdt: *mut JSDispatchTable = Isolate::js_dispatch_table(isolate);
        match target_kind {
            code_kind::MAGLEV => match mode {
                concurrency_mode::kConcurrent => {
                    JSDispatchTable::SetTieringRequest(
                        jdt,
                        Self::dispatch_handle(this),
                        tiering_builtin::kStartMaglevOptimizeJob,
                        isolate,
                    );
                }
                concurrency_mode::kSynchronous => {
                    JSDispatchTable::SetTieringRequest(
                        jdt,
                        Self::dispatch_handle(this),
                        tiering_builtin::kOptimizeMaglevEager,
                        isolate,
                    );
                }
                _ => {}
            },
            code_kind::TURBOFAN_JS => match mode {
                concurrency_mode::kConcurrent => {
                    JSDispatchTable::SetTieringRequest(
                        jdt,
                        Self::dispatch_handle(this),
                        tiering_builtin::kStartTurbofanOptimizeJob,
                        isolate,
                    );
                }
                concurrency_mode::kSynchronous => {
                    JSDispatchTable::SetTieringRequest(
                        jdt,
                        Self::dispatch_handle(this),
                        tiering_builtin::kOptimizeTurbofanEager,
                        isolate,
                    );
                }
                _ => {}
            },
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    pub unsafe fn SetInterruptBudget(
        this: *mut Self,
        isolate: *mut Isolate,
        kind: BudgetModification,
        override_active_tier: optional_CodeKind,
    ) {
        let current = FeedbackCell::interrupt_budget(Self::raw_feedback_cell(this).op_arrow());
        let mut new_budget = TieringManager::InterruptBudgetFor(
            isolate,
            Tagged_JSFunction::new_JSFunction_ptr(this),
            override_active_tier,
        );
        match kind {
            budget_modification::kRaise => {
                new_budget = current.max(new_budget);
            }
            budget_modification::kReduce => {
                new_budget = current.min(new_budget);
            }
            budget_modification::kReset => {}
            _ => {}
        }
        FeedbackCell::set_interrupt_budget(Self::raw_feedback_cell(this).op_arrow(), new_budget);
    }
}

impl JSFunctionOrBoundFunctionOrWrappedFunction {
    // static
    pub unsafe fn CopyNameAndLength(
        isolate: *mut Isolate,
        function: DirectHandle_800e,
        target: DirectHandle_JSReceiver,
        prefix: DirectHandle_String_,
        arg_count: i32,
    ) -> Maybe_bool {
        // Setup the "length" property based on the "length" of the {target}.
        // If the targets length is the default JSFunction accessor, we can keep the
        // accessor that's installed by default on the
        // JSBoundFunction/JSWrappedFunction. It lazily computes the value from the
        // underlying internal length.
        let function_length_accessor =
            DirectHandle_AccessorInfo::new_AccessorInfo(Factory::function_length_accessor(Isolate::factory(isolate)));
        let mut length_lookup = rt::room!(LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8d631(
            &raw mut length_lookup,
            isolate,
            DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(target),
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::length_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
            DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(target),
            LookupIterator::OWN,
        );
        if !IsJSFunction_Tagged_HeapObject(target.op_deref().base)
            || LookupIterator::state(&raw const length_lookup) as i32 != LookupIterator::ACCESSOR as i32
            || !LookupIterator::GetAccessors(&raw const length_lookup)
                .is_identical_to_AccessorInfo(function_length_accessor)
        {
            let mut length = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base),
                isolate,
            );
            let attributes = JSReceiver::GetPropertyAttributes(&raw mut length_lookup);
            if attributes.IsNothing() {
                return Nothing_bool();
            }
            if Maybe_PropertyAttributes::FromJust(&raw const attributes) as i32 != ABSENT as i32 {
                let mut target_length = DirectHandle_Object::new();
                if !Object::GetProperty(&raw mut length_lookup, false)
                    .To_Object_DirectHandle_Object_ptr(&raw mut target_length)
                {
                    return Maybe_bool::new_NullMaybeType(kNullMaybe);
                }
                if IsNumber(target_length.op_deref()) {
                    length = DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        rt::max(
                            0.0f64,
                            DoubleToInteger(Object::NumberValue_Tagged_Object(target_length.op_deref()))
                                - arg_count as f64,
                        ),
                    ));
                }
            }
            let mut it = rt::room!(LookupIterator);
            LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8d631(
                &raw mut it,
                isolate,
                DirectHandle_JSAny::new_5ea6(function),
                DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::length_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                )),
                DirectHandle_JSAny::new_5ea6(function),
                LookupIterator::DEFAULT,
            );
            if JSObject::DefineOwnPropertyIgnoreAttributes_Object_DirectHandle(
                &raw mut it,
                length,
                LookupIterator::property_attributes(&raw const it),
                JSObject::DONT_FORCE_FIELD,
                enforce_define_semantics::kSet,
            )
            .IsEmpty()
            {
                return Nothing_bool();
            }
        }
        // Setup the "name" property based on the "name" of the {target}.
        // If the target's name is the default JSFunction accessor, we can keep the
        // accessor that's installed by default on the
        // JSBoundFunction/JSWrappedFunction. It lazily computes the value from the
        // underlying internal name.
        let function_name_accessor =
            DirectHandle_AccessorInfo::new_AccessorInfo(Factory::function_name_accessor(Isolate::factory(isolate)));
        let mut name_lookup = rt::room!(LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8d631(
            &raw mut name_lookup,
            isolate,
            DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(target),
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::name_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
            DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(target),
            LookupIterator::DEFAULT,
        );
        if !IsJSFunction_Tagged_HeapObject(target.op_deref().base)
            || LookupIterator::state(&raw const name_lookup) as i32 != LookupIterator::ACCESSOR as i32
            || !LookupIterator::GetAccessors(&raw const name_lookup)
                .is_identical_to_AccessorInfo(function_name_accessor)
            || (LookupIterator::IsFound(&raw const name_lookup)
                && !LookupIterator::HolderIsReceiver(&raw const name_lookup))
        {
            let mut target_name = DirectHandle_Object::new();
            if !Object::GetProperty(&raw mut name_lookup, false).To_Object_DirectHandle_Object_ptr(&raw mut target_name)
            {
                return Maybe_bool::new_NullMaybeType(kNullMaybe);
            }
            let mut name = DirectHandle_String_::new();
            if IsString(target_name.op_deref()) {
                if !Name::ToFunctionName(
                    isolate,
                    DirectHandle_Name::new_String__DirectHandle_String_(Cast_String__Object_DirectHandle(
                        target_name,
                        SourceLocation::CurrentIfDebug(),
                    )),
                )
                .To_String_(&raw mut name)
                {
                    return Maybe_bool::new_NullMaybeType(kNullMaybe);
                }
                if !prefix.is_null() {
                    if !FactoryBase_Factory::NewConsString_DirectHandle(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        prefix,
                        name,
                        allocation_type::kYoung,
                    )
                    .To_String_(&raw mut name)
                    {
                        return Maybe_bool::new_NullMaybeType(kNullMaybe);
                    }
                }
            } else if prefix.is_null() {
                name = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                ));
            } else {
                name = prefix;
            }
            let mut it = rt::room!(LookupIterator);
            LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
                &raw mut it,
                isolate,
                DirectHandle_JSAny::new_5ea6(function),
                DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::name_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory
                )),
                LookupIterator::DEFAULT,
            );
            if JSObject::DefineOwnPropertyIgnoreAttributes_String__DirectHandle(
                &raw mut it,
                name,
                LookupIterator::property_attributes(&raw const it),
                JSObject::DONT_FORCE_FIELD,
                enforce_define_semantics::kSet,
            )
            .IsEmpty()
            {
                return Nothing_bool();
            }
        }
        Just_bool_148(true)
    }
}

impl JSBoundFunction {
    // static
    pub unsafe fn GetName(isolate: *mut Isolate, mut function: DirectHandle_JSBoundFunction) -> MaybeHandle_String_ {
        let prefix = Handle_String_::new_InternalizedString(FactoryBase_Factory::bound__string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
        let mut target_name = prefix;
        let factory = Isolate::factory(isolate);
        // Concatenate the "bound " up to the last non-bound target.
        while IsJSBoundFunction_Tagged_HeapObject(
            Self::bound_target_function(function.op_arrow().op_arrow().op_arrow()).base,
        ) {
            if !FactoryBase_Factory::NewConsString_Handle(
                factory as *mut FactoryBase_Factory,
                prefix,
                target_name,
                allocation_type::kYoung,
            )
            .To_String_(&raw mut target_name)
            {
                return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
            }
            function = direct_handle_JSBoundFunction(
                Cast_JSBoundFunction_05be(
                    Self::bound_target_function(function.op_arrow().op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
        }
        if IsJSWrappedFunction_Tagged_HeapObject(
            Self::bound_target_function(function.op_arrow().op_arrow().op_arrow()).base,
        ) {
            let target = DirectHandle_JSWrappedFunction::new_Tagged_JSWrappedFunction(
                Cast_51bc(
                    Self::bound_target_function(function.op_arrow().op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            let mut name = Handle_String_::new();
            if !JSWrappedFunction::GetName(isolate, target).To_String_(&raw mut name) {
                return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
            }
            return FactoryBase_Factory::NewConsString_Handle(
                factory as *mut FactoryBase_Factory,
                target_name,
                name,
                allocation_type::kYoung,
            );
        }
        if IsJSFunction_Tagged_HeapObject(Self::bound_target_function(function.op_arrow().op_arrow().op_arrow()).base) {
            let target = DirectHandle_JSFunction::new_Tagged_JSFunction(
                Cast_JSFunction_JSCallable_Tagged(
                    Self::bound_target_function(function.op_arrow().op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            let mut name = JSFunction::GetName(isolate, target);
            return FactoryBase_Factory::NewConsString_Handle(
                factory as *mut FactoryBase_Factory,
                target_name,
                name,
                allocation_type::kYoung,
            );
        }
        // This will omit the proper target name for bound JSProxies.
        MaybeHandle_String_::new_String_(target_name)
    }

    // static
    pub unsafe fn GetLength(isolate: *mut Isolate, mut function: DirectHandle_JSBoundFunction) -> Maybe_u32 {
        let mut nof_bound_arguments = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*Self::bound_arguments(function.op_arrow().op_arrow().op_arrow()).op_arrow()).base.base,
        ));
        while IsJSBoundFunction_Tagged_HeapObject(
            Self::bound_target_function(function.op_arrow().op_arrow().op_arrow()).base,
        ) {
            function = direct_handle_JSBoundFunction(
                Cast_JSBoundFunction_05be(
                    Self::bound_target_function(function.op_arrow().op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            // Make sure we never overflow {nof_bound_arguments}, the number of
            // arguments of a function is strictly limited by the max length of an
            // JSAarray, Smi::kMaxValue is thus a reasonably good overestimate.
            let mut length = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                &raw const (*Self::bound_arguments(function.op_arrow().op_arrow().op_arrow()).op_arrow()).base.base,
            ));
            if (Smi::kMaxValue as u32).wrapping_sub(nof_bound_arguments) > length {
                nof_bound_arguments = nof_bound_arguments.wrapping_add(length);
            } else {
                nof_bound_arguments = Smi::kMaxValue as u32;
            }
        }
        if IsJSWrappedFunction_Tagged_HeapObject(
            Self::bound_target_function(function.op_arrow().op_arrow().op_arrow()).base,
        ) {
            let target = DirectHandle_JSWrappedFunction::new_Tagged_JSWrappedFunction(
                Cast_51bc(
                    Self::bound_target_function(function.op_arrow().op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            let mut target_length: u32 = 0;
            if !Maybe_u32::To(&JSWrappedFunction::GetLength(isolate, target), &raw mut target_length) {
                return Maybe_u32::new_NullMaybeType(kNullMaybe);
            }
            let mut length: u32 = 0;
            if target_length > nof_bound_arguments {
                length = target_length.wrapping_sub(nof_bound_arguments);
            }
            return Just_u32(length);
        }
        // All non JSFunction targets get a direct property and don't use this
        // accessor.
        let target = DirectHandle_JSFunction::new_Tagged_JSFunction(
            Cast_JSFunction_JSCallable_Tagged(
                Self::bound_target_function(function.op_arrow().op_arrow().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let mut target_length = JSFunction::length(target.op_arrow().op_arrow().op_arrow());
        let mut length: u32 = 0;
        if target_length > nof_bound_arguments {
            length = target_length.wrapping_sub(nof_bound_arguments);
        }
        Just_u32(length)
    }

    // static
    pub unsafe fn ToString(isolate: *mut Isolate, function: DirectHandle_JSBoundFunction) -> DirectHandle_String_ {
        DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::function_native_code_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ))
    }
}

impl JSWrappedFunction {
    // static
    pub unsafe fn GetName(isolate: *mut Isolate, function: DirectHandle_JSWrappedFunction) -> MaybeHandle_String_ {
        let mut stack_check = StackLimitCheck::new(isolate);
        if StackLimitCheck::InterruptRequested(&raw mut stack_check, stack_guard_interrupt_level::kAnyEffect)
            && StackLimitCheck::HandleStackOverflowAndTerminationRequest(&raw mut stack_check)
        {
            return MaybeHandle_String_::new();
        }
        let factory = Isolate::factory(isolate);
        let target_name = Handle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
            factory as *mut FactoryBase_Factory,
        ));
        let target = DirectHandle_JSReceiver::new_Tagged_JSReceiver(
            Tagged_JSReceiver::new_JSCallable(Self::wrapped_target_function(function.op_arrow().op_arrow().op_arrow())),
            isolate,
        );
        if IsJSBoundFunction_Tagged_HeapObject(target.op_deref().base) {
            return JSBoundFunction::GetName(
                isolate,
                direct_handle_JSBoundFunction(
                    Cast_JSBoundFunction_05be(
                        Self::wrapped_target_function(function.op_arrow().op_arrow().op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                ),
            );
        } else if IsJSFunction_Tagged_HeapObject(target.op_deref().base) {
            return MaybeHandle_String_::new_String_(JSFunction::GetName(
                isolate,
                direct_handle_JSFunction(
                    Cast_JSFunction_JSCallable_Tagged(
                        Self::wrapped_target_function(function.op_arrow().op_arrow().op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                ),
            ));
        }
        // This will omit the proper target name for bound JSProxies.
        MaybeHandle_String_::new_String_(target_name)
    }

    // static
    pub unsafe fn GetLength(isolate: *mut Isolate, function: DirectHandle_JSWrappedFunction) -> Maybe_u32 {
        let mut stack_check = StackLimitCheck::new(isolate);
        if StackLimitCheck::InterruptRequested(&raw mut stack_check, stack_guard_interrupt_level::kAnyEffect)
            && StackLimitCheck::HandleStackOverflowAndTerminationRequest(&raw mut stack_check)
        {
            return Nothing_u32();
        }
        let target = DirectHandle_JSReceiver::new_Tagged_JSReceiver(
            Tagged_JSReceiver::new_JSCallable(Self::wrapped_target_function(function.op_arrow().op_arrow().op_arrow())),
            isolate,
        );
        if IsJSBoundFunction_Tagged_HeapObject(target.op_deref().base) {
            return JSBoundFunction::GetLength(
                isolate,
                direct_handle_JSBoundFunction(
                    Cast_JSBoundFunction_05be(
                        Self::wrapped_target_function(function.op_arrow().op_arrow().op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                ),
            );
        }
        // All non JSFunction targets get a direct property and don't use this
        // accessor.
        Just_u32_148(JSFunction::length(
            Cast_JSFunction_d281(target, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow().op_arrow(),
        ))
    }

    // static
    pub unsafe fn ToString(isolate: *mut Isolate, function: DirectHandle_JSWrappedFunction) -> DirectHandle_String_ {
        DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::function_native_code_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ))
    }

    // static
    pub unsafe fn Create(
        isolate: *mut Isolate,
        creation_context: DirectHandle_NativeContext,
        mut value: DirectHandle_JSReceiver,
    ) -> MaybeDirectHandle_Object {
        // The intermediate wrapped functions are not user-visible. And calling a
        // wrapped function won't cause a side effect in the creation realm.
        // Unwrap here to avoid nested unwrapping at the call site.
        if IsJSWrappedFunction_Tagged_HeapObject(value.op_deref().base) {
            let target_wrapped = Cast_08c0(value, SourceLocation::CurrentIfDebug());
            value = DirectHandle_JSReceiver::new_JSCallable(direct_handle_JSCallable(
                Self::wrapped_target_function(target_wrapped.op_arrow().op_arrow().op_arrow()),
                isolate,
            ));
        }
        // 1. Let internalSlotsList be the internal slots listed in Table 2, plus
        // [[Prototype]] and [[Extensible]].
        // 2. Let wrapped be ! MakeBasicObject(internalSlotsList).
        // 3. Set wrapped.[[Prototype]] to
        // callerRealm.[[Intrinsics]].[[%Function.prototype%]].
        // 4. Set wrapped.[[Call]] as described in 2.1.
        // 5. Set wrapped.[[WrappedTargetFunction]] to Target.
        // 6. Set wrapped.[[Realm]] to callerRealm.
        let wrapped = Factory::NewJSWrappedFunction(
            Isolate::factory(isolate),
            creation_context,
            DirectHandle_Object::new_JSReceiver_DirectHandle_JSReceiver(value),
        );
        // 7. Let result be CopyNameAndLength(wrapped, Target, "wrapped").
        let is_abrupt = JSFunctionOrBoundFunctionOrWrappedFunction::CopyNameAndLength(
            isolate,
            DirectHandle_800e::new_JSWrappedFunction(wrapped),
            value,
            DirectHandle_String_::new(),
            0,
        );
        // 8. If result is an Abrupt Completion, throw a TypeError exception.
        if is_abrupt.IsNothing() {
            if Isolate::is_execution_terminating(isolate) {
                return MaybeDirectHandle_Object::new();
            }
            let exception = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(Isolate::exception(isolate), isolate);
            Isolate::clear_exception(isolate);
            // The TypeError thrown is created with creation Realm's TypeError
            // constructor instead of the executing Realm's.
            let type_error_function = DirectHandle_JSFunction::new_Tagged_JSFunction(
                Context::type_error_function(creation_context.op_arrow().op_arrow().op_arrow() as *const Context),
                isolate,
            );
            let string = Object::NoSideEffectsToString(isolate, exception);
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewError_DirectHandle_String__DirectHandle_JSFunction(
                        Isolate::factory(isolate__),
                        type_error_function,
                        message_template::kCannotWrap,
                        string,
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
        // 9. Return wrapped.
        MaybeDirectHandle_Object::new_JSWrappedFunction(wrapped)
    }
}

impl JSFunction {
    // static
    pub unsafe fn GetName(isolate: *mut Isolate, function: DirectHandle_JSFunction) -> Handle_String_ {
        if SharedFunctionInfo::name_should_print_as_anonymous(
            Self::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
        ) {
            return Handle_String_::new_InternalizedString(FactoryBase_Factory::anonymous_string(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase_Factory));
        }
        handle_String_(
            SharedFunctionInfo::Name(Self::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow()),
            isolate,
        )
    }

    // static
    pub unsafe fn EnsureClosureFeedbackCellArray(isolate: *mut Isolate, function: DirectHandle_JSFunction) {
        let shared = DirectHandle_SharedFunctionInfo::new_Tagged_SharedFunctionInfo_Isolate_ptr(
            Self::shared(function.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        let has_closure_feedback_cell_array: bool =
            Self::has_closure_feedback_cell_array(function.op_arrow().op_arrow().op_arrow())
                || Self::has_feedback_vector(function.op_arrow().op_arrow().op_arrow());
        if has_closure_feedback_cell_array {
            return;
        }
        // Many closure cell is used as a way to specify that there is no
        // feedback cell for this function and a new feedback cell has to be
        // allocated for this function. For ex: for eval functions, we have to create
        // a feedback cell and cache it along with the code. It is safe to use
        // many_closure_cell to indicate this because in regular cases, it should
        // already have a feedback_vector / feedback cell array allocated.
        let allocate_new_feedback_cell: bool =
            Self::raw_feedback_cell(function.op_arrow().op_arrow().op_arrow()).base.base.op_eq_1_usize(
                FactoryBase_Factory::many_closures_cell(Isolate::factory(isolate) as *mut FactoryBase_Factory)
                    .op_deref()
                    .base
                    .base,
            );
        let feedback_cell_array = ClosureFeedbackCellArray::New(isolate, shared, allocation_type::kYoung);
        if allocate_new_feedback_cell {
            let feedback_cell = Factory::NewOneClosureCell(Isolate::factory(isolate), feedback_cell_array);
            FeedbackCell::set_dispatch_handle(
                feedback_cell.op_arrow().op_arrow().op_arrow(),
                Self::dispatch_handle(function.op_arrow().op_arrow().op_arrow()),
            );
            Self::set_raw_feedback_cell_ReleaseStoreTag(
                function.op_arrow().op_arrow().op_arrow(),
                feedback_cell.op_deref(),
                kReleaseStore,
                UPDATE_WRITE_BARRIER,
            );
        } else {
            FeedbackCell::set_value_ReleaseStoreTag(
                Self::raw_feedback_cell(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
                Tagged_69f1::new_ClosureFeedbackCellArray(feedback_cell_array.op_deref()),
                kReleaseStore,
                UPDATE_WRITE_BARRIER,
            );
        }
        // Initialize the interrupt budget when initializing the feedback cell with
        // the closure feedback cell for the first time, whether the feedback cell
        // itself is new or not.
        Self::SetInterruptBudget(
            function.op_arrow().op_arrow().op_arrow(),
            isolate,
            budget_modification::kReset,
            optional_CodeKind::new(),
        );
    }

    // static
    pub unsafe fn EnsureFeedbackVector(
        isolate: *mut Isolate,
        function: DirectHandle_JSFunction,
        compiled_scope: *mut IsCompiledScope,
    ) {
        rt::check!((*compiled_scope).is_compiled(), V8_Fatal, c"compiled_scope->is_compiled()");
        if Self::has_feedback_vector(function.op_arrow().op_arrow().op_arrow()) {
            return;
        }
        Self::CreateAndAttachFeedbackVector(isolate, function, compiled_scope);
    }

    // static
    pub unsafe fn CreateAndAttachFeedbackVector(
        isolate: *mut Isolate,
        function: DirectHandle_JSFunction,
        compiled_scope: *mut IsCompiledScope,
    ) {
        rt::check!((*compiled_scope).is_compiled(), V8_Fatal, c"compiled_scope->is_compiled()");
        let shared = DirectHandle_SharedFunctionInfo::new_Tagged_SharedFunctionInfo_Isolate_ptr(
            Self::shared(function.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        Self::EnsureClosureFeedbackCellArray(isolate, function);
        let closure_feedback_cell_array = DirectHandle_ClosureFeedbackCellArray::new(
            Self::closure_feedback_cell_array(function.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        let feedback_vector = DirectHandle_FeedbackVector::new_FeedbackVector(FeedbackVector::New(
            isolate,
            shared,
            closure_feedback_cell_array,
            direct_handle_FeedbackCell_Tagged_FeedbackCell(
                Self::raw_feedback_cell(function.op_arrow().op_arrow().op_arrow()),
                isolate,
            ),
            compiled_scope,
        ));
        Self::SetInterruptBudget(
            function.op_arrow().op_arrow().op_arrow(),
            isolate,
            budget_modification::kRaise,
            optional_CodeKind::new(),
        );
        if (*v8_flags.p()).profile_guided_optimization.to_bool()
            && (*v8_flags.p()).profile_guided_optimization_for_empty_feedback_vector.to_bool()
            && *SafeHeapObjectSize::base_value_a903e(&mut FeedbackVector::length(
                Self::feedback_vector(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
            )) == 0
        {
            if SharedFunctionInfo::cached_tiering_decision(
                Self::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
            ) == cached_tiering_decision::kEarlyMaglev
            {
                Self::RequestOptimization(
                    function.op_arrow().op_arrow().op_arrow(),
                    isolate,
                    code_kind::MAGLEV,
                    concurrency_mode::kConcurrent,
                );
            } else if SharedFunctionInfo::cached_tiering_decision(
                Self::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
            ) == cached_tiering_decision::kEarlyTurbofan
            {
                Self::RequestOptimization(
                    function.op_arrow().op_arrow().op_arrow(),
                    isolate,
                    code_kind::TURBOFAN_JS,
                    concurrency_mode::kConcurrent,
                );
            }
        }
    }

    // static
    pub unsafe fn InitializeFeedbackCell(
        isolate: *mut Isolate,
        function: DirectHandle_JSFunction,
        is_compiled_scope: *mut IsCompiledScope,
        reset_budget_for_feedback_allocation: bool,
    ) {
        if Self::has_feedback_vector(function.op_arrow().op_arrow().op_arrow()) {
            let _cmp = CmpEQImpl_u32_i32(
                *SafeHeapObjectSize::base_value_a903e(&mut FeedbackVector::length(
                    Self::feedback_vector(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
                )),
                FeedbackMetadata::slot_count(
                    FeedbackVector::metadata(
                        Self::feedback_vector(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
                    )
                    .op_arrow(),
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"function->feedback_vector()->length().value() == function->feedback_vector()->metadata()->slot_count()");
            return;
        }
        let has_closure_feedback_cell_array =
            Self::has_closure_feedback_cell_array(function.op_arrow().op_arrow().op_arrow());
        if has_closure_feedback_cell_array {
            let _cmp = CmpEQImpl_u32_u32(
                *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                    &raw const (*Self::closure_feedback_cell_array(function.op_arrow().op_arrow().op_arrow())
                        .op_arrow())
                    .base
                    .base,
                )),
                FeedbackMetadata::create_closure_slot_count(
                    SharedFunctionInfo::feedback_metadata(
                        Self::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
                    )
                    .op_arrow(),
                ) as u32,
            );
            rt::check!(_cmp, V8_Fatal, c"function->closure_feedback_cell_array()->ulength().value() == static_cast<uint32_t>(function->shared() ->feedback_metadata() ->create_closure_slot_count())");
        }
        let needs_feedback_vector: bool = !(*v8_flags.p()).lazy_feedback_allocation.to_bool()
            || (*v8_flags.p()).log_function_events.to_bool()
            || !Isolate::is_best_effort_code_coverage(isolate)
            || SharedFunctionInfo::cached_tiering_decision(
                Self::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
            ) != cached_tiering_decision::kPending;
        if needs_feedback_vector {
            Self::CreateAndAttachFeedbackVector(isolate, function, is_compiled_scope);
        } else if has_closure_feedback_cell_array {
            // Initialize the interrupt budget to the feedback vector allocation budget
            // after a bytecode flush. We retain the closure feedback cell array on
            // bytecode flush, so reset_budget_for_feedback_allocation is used to reset
            // the budget in this case.
            if reset_budget_for_feedback_allocation {
                Self::SetInterruptBudget(
                    function.op_arrow().op_arrow().op_arrow(),
                    isolate,
                    budget_modification::kReset,
                    optional_CodeKind::new(),
                );
            }
        } else {
            Self::EnsureClosureFeedbackCellArray(isolate, function);
        }
        // TODO(jgruber): Unduplicate these conditions from tiering-manager.cc.
        if SharedFunctionInfo::cached_tiering_decision(
            Self::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
        ) != cached_tiering_decision::kPending
            && CanCompileWithBaseline(isolate, Self::shared(function.op_arrow().op_arrow().op_arrow()))
            && Self::ActiveTierIsIgnition(
                function.op_arrow().op_arrow().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            )
        {
            if (*v8_flags.p()).baseline_batch_compilation.to_bool() {
                BaselineBatchCompiler::EnqueueFunction(Isolate::baseline_batch_compiler(isolate), function);
            } else {
                let mut is_compiled_inner_scope = SharedFunctionInfo::is_compiled_scope_Isolate(
                    Self::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
                    isolate,
                );
                Compiler::CompileBaseline(
                    isolate,
                    function,
                    Compiler::CLEAR_EXCEPTION,
                    &raw mut is_compiled_inner_scope,
                );
            }
        }
    }
}

// Trigger initial map change dependency and optionally create a new initial
// map instead of the old one.
pub unsafe fn SetInstancePrototype(
    isolate: *mut Isolate,
    function: DirectHandle_JSFunction,
    old_initial_map: DirectHandle_Map,
    prototype: DirectHandle_JSReceiver,
) {
    // Complete any in-object slack tracking that is in progress at this point
    // because it is still tracking the old copy.
    if Map::IsInobjectSlackTrackingInProgress(old_initial_map.op_arrow().op_arrow().op_arrow()) {
        MapUpdater::CompleteInobjectSlackTracking(isolate, old_initial_map.op_deref());
    }
    // Make sure the initial map stays for essential JavaScript function objects
    // (the bootstrapper active case) and for some less common cases like builtin
    // function subclassing, while keeping lazy initial maps mode for regular
    // functions.
    if Bootstrapper::IsActive(Isolate::bootstrapper(isolate))
        || Map::instance_type(old_initial_map.op_arrow().op_arrow().op_arrow()) != JS_OBJECT_TYPE
    {
        let new_map = DirectHandle_Map::new_Map(Map::Copy_(
            isolate,
            old_initial_map,
            c"SetInstancePrototype".as_ptr(),
            SPECIAL_TRANSITION,
        ));
        JSFunction::SetInitialMap(isolate, function, new_map, DirectHandle_JSPrototype::new_JSReceiver(prototype));
    }
    // Deoptimize all code that embeds the previous initial map.
    DependentCode::DeoptimizeDependencyGroups_Map(
        isolate,
        old_initial_map.op_deref(),
        Flags_DependencyGroup_u32::new_DependencyGroup(DependentCode::kInitialMapChangedGroup),
    );
}

impl JSFunction {
    pub unsafe fn SetPrototype(isolate: *mut Isolate, function: DirectHandle_JSFunction, value: DirectHandle_Object) {
        let mut old_initial_map = DirectHandle_Map::new();
        let mut new_instance_prototype = DirectHandle_JSReceiver::new();
        // If the value is not a JSReceiver, switch to a Tuple2 mode where the
        // first field stores an initial map (if it exists) or an instance
        // prototype (the prototype used for constructing objects) and the second
        // field stores the non-instance prototype value. See
        // https://tc39.es/ecma262/#sec-ordinarycreatefromconstructor and
        // https://tc39.es/ecma262/#sec-getprototypefromconstructor.
        if !IsJSReceiver(value.op_deref()) {
            let mut pomd = JSFunction_PrototypeOrInitialMapData::new();
            if Self::TryGetPrototypeOrInitialMap(function.op_arrow().op_arrow().op_arrow(), &raw mut pomd) {
                if pomd.has_non_instance_prototype {
                    // The function is already in a non-instance prototype mode, changing
                    // the prototype value does not affect the state of initial map. Since
                    // we don't track constness of the non-instance prototype value, we
                    // just need to update the tuple.
                    Tuple2::set_value2(
                        pomd.non_instance_prototype_tuple.op_arrow(),
                        value.op_deref(),
                        kRelaxedStore,
                        UPDATE_WRITE_BARRIER,
                    );
                    return;
                }
                if pomd.has_initial_map {
                    old_initial_map = direct_handle_Map(pomd.initial_map, isolate);
                }
            }
            // The function is currently in instance prototype mode or prototype is not
            // initialized yet, switch it to non-instance prototype mode by allocating
            // a Tuple2.
            new_instance_prototype = direct_handle_JSReceiver(
                Self::GetIntrinsicDefaultProto(function.op_arrow().op_arrow().op_arrow()),
                isolate,
            );
            let mut new_prototype_or_initial_map = DirectHandle_HeapObject::new();
            if !old_initial_map.is_null()
                && Map::prototype(old_initial_map.op_arrow().op_arrow().op_arrow())
                    .base
                    .base
                    .op_eq_1_usize(new_instance_prototype.op_deref().base.base)
            {
                // We are setting the same prototype value, so initial map does not
                // change.
                new_prototype_or_initial_map = DirectHandle_HeapObject::new_Map(old_initial_map);
                // Bypass invalidation of the old initial map.
                old_initial_map = DirectHandle_Map::new();
            } else {
                new_prototype_or_initial_map = DirectHandle_HeapObject::new_JSReceiver(new_instance_prototype);
            }
            // Switch the function to non-instance prototype mode.
            let factory = Isolate::factory(isolate);
            let tuple = Factory::NewTuple2_RelaxedStoreTag(
                factory,
                DirectHandle_Object::new_HeapObject_DirectHandle_HeapObject(new_prototype_or_initial_map),
                value,
                kRelaxedStore,
                allocation_type::kYoung,
            );
            Self::set_prototype_or_initial_map(
                function.op_arrow().op_arrow().op_arrow(),
                Tagged_5e7b::new_Tuple2(tuple.op_deref()),
                kReleaseStore,
                UPDATE_WRITE_BARRIER,
            );
        } else {
            // New prototype value is a JSReceiver, i.e. instance prototype.
            new_instance_prototype = Cast_JSReceiver_Object_DirectHandle(value, SourceLocation::CurrentIfDebug());
            let mut raw_initial_map = Tagged_Map::new();
            if Self::TryGetInitialMap(function.op_arrow().op_arrow().op_arrow(), &raw mut raw_initial_map) {
                // Function has initial map.
                if Map::prototype(raw_initial_map.op_arrow())
                    .base
                    .base
                    .op_eq_1_usize(new_instance_prototype.op_deref().base.base)
                {
                    // We are setting the same prototype value, so initial map does not
                    // change. Just switch the function to instance prototype mode.
                    Self::set_prototype_or_initial_map(
                        function.op_arrow().op_arrow().op_arrow(),
                        Tagged_5e7b::new_Map(raw_initial_map),
                        kReleaseStore,
                        UPDATE_WRITE_BARRIER,
                    );
                    return;
                }
                // Old initial map can't be reused. Fall through to switch the function
                // to instance prototype mode.
                old_initial_map = direct_handle_Map(raw_initial_map, isolate);
            }
            // Switch function to instance prototype mode and let the initial map
            // be created lazily when needed.
            Self::set_prototype_or_initial_map(
                function.op_arrow().op_arrow().op_arrow(),
                Tagged_5e7b::new_JSReceiver(new_instance_prototype.op_deref()),
                kReleaseStore,
                UPDATE_WRITE_BARRIER,
            );
            if IsJSObjectThatCanBeTrackedAsPrototype_Tagged_HeapObject(new_instance_prototype.op_deref().base) {
                // Optimize as prototype to detach it from its transition tree.
                JSObject::OptimizeAsPrototype(
                    Cast_JSObject_JSReceiver_DirectHandle(new_instance_prototype, SourceLocation::CurrentIfDebug()),
                    true,
                );
            }
        }
        if !old_initial_map.is_null() {
            // The function used to have initial map, notify the old initial map
            // users about the function's prototype change.
            SetInstancePrototype(isolate, function, old_initial_map, new_instance_prototype);
        }
    }

    pub unsafe fn SetInitialMap(
        isolate: *mut Isolate,
        function: DirectHandle_JSFunction,
        initial_map: DirectHandle_Map,
        prototype: DirectHandle_JSPrototype,
    ) {
        Self::SetInitialMap_DirectHandle_JSFunction(isolate, function, initial_map, prototype, function);
    }

    pub unsafe fn SetInitialMap_DirectHandle_JSFunction(
        isolate: *mut Isolate,
        function: DirectHandle_JSFunction,
        initial_map: DirectHandle_Map,
        prototype: DirectHandle_JSPrototype,
        constructor: DirectHandle_JSFunction,
    ) {
        if Map::prototype(initial_map.op_arrow().op_arrow().op_arrow())
            .base
            .base
            .op_ne_1_usize(prototype.op_deref().base.base)
        {
            Map::SetPrototype(isolate, initial_map, prototype, true);
        }
        Map::SetConstructor(
            initial_map.op_arrow().op_arrow().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(constructor.op_deref().base.base),
            UPDATE_WRITE_BARRIER,
        );
        // Set initial map while keeping the instance/non-instance prototype mode
        // intact.
        let mut pomd = JSFunction_PrototypeOrInitialMapData::new();
        if Self::TryGetPrototypeOrInitialMap(function.op_arrow().op_arrow().op_arrow(), &raw mut pomd)
            && pomd.has_non_instance_prototype
        {
            Tuple2::set_value1(
                pomd.non_instance_prototype_tuple.op_arrow(),
                Tagged_Object::new_TaggedImpl_1_usize(initial_map.op_deref().base.base),
                kReleaseStore,
                UPDATE_WRITE_BARRIER,
            );
        } else {
            Self::set_prototype_or_initial_map(
                function.op_arrow().op_arrow().op_arrow(),
                Tagged_5e7b::new_Map(initial_map.op_deref()),
                kReleaseStore,
                UPDATE_WRITE_BARRIER,
            );
        }
        if (*v8_flags.p()).log_maps.to_bool() {
            if (*v8_flags.p()).log.to_bool() {
                V8FileLogger::MapEvent(
                    Isolate::v8_file_logger(isolate),
                    c"InitialMap".as_ptr(),
                    DirectHandle_Map::new(),
                    initial_map,
                    rt::EMPTY.as_ptr(),
                    DirectHandle_HeapObject::new_String_(SharedFunctionInfo::DebugName(
                        isolate,
                        direct_handle_SharedFunctionInfo_Tagged_SharedFunctionInfo_Isolate_ptr_140(
                            Self::shared(function.op_arrow().op_arrow().op_arrow()),
                            isolate,
                        ),
                        AllowAllocation::new(true),
                    )),
                );
            }
        }
    }

    pub unsafe fn EnsureHasInitialMap(isolate: *mut Isolate, function: DirectHandle_JSFunction) {
        if Self::has_initial_map(function.op_arrow().op_arrow().op_arrow()) {
            return;
        }
        let expected_nof_properties = Self::CalculateExpectedNofProperties(isolate, function);
        // {CalculateExpectedNofProperties} can have had the side effect of creating
        // the initial map (e.g. it could have triggered an optimized compilation
        // whose dependency installation reentered {EnsureHasInitialMap}).
        if Self::has_initial_map(function.op_arrow().op_arrow().op_arrow()) {
            return;
        }
        // Create a new map with the size and number of in-object properties suggested
        // by the function.
        let mut instance_type: InstanceType = 0;
        if IsResumableFunction(SharedFunctionInfo::kind(
            Self::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
        )) {
            instance_type = if IsAsyncGeneratorFunction(SharedFunctionInfo::kind(
                Self::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
            )) {
                JS_ASYNC_GENERATOR_OBJECT_TYPE
            } else {
                JS_GENERATOR_OBJECT_TYPE
            };
        } else {
            instance_type = JS_OBJECT_TYPE;
        }
        let mut instance_size: i32 = 0;
        let mut inobject_properties: i32 = 0;
        Self::CalculateInstanceSizeHelper(
            instance_type,
            0,
            expected_nof_properties,
            &raw mut instance_size,
            &raw mut inobject_properties,
        );
        let creation_context = DirectHandle_NativeContext::new_Tagged_NativeContext(
            Self::native_context(function.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        let map = Factory::NewContextfulMap_DirectHandle_NativeContext_InstanceType_i32_Ele(
            Isolate::factory(isolate),
            creation_context,
            instance_type,
            instance_size,
            TERMINAL_FAST_ELEMENTS_KIND,
            inobject_properties,
            allocation_type::kMap,
        );
        // Fetch or allocate prototype.
        let mut prototype = DirectHandle_JSReceiver::new();
        if Self::has_instance_prototype(function.op_arrow().op_arrow().op_arrow()) {
            prototype =
                direct_handle_JSReceiver(Self::instance_prototype(function.op_arrow().op_arrow().op_arrow()), isolate);
            Map::set_prototype(
                map.op_arrow().op_arrow().op_arrow(),
                Tagged_JSPrototype::new_JSReceiver(prototype.op_deref()),
                UPDATE_WRITE_BARRIER,
            );
        } else {
            prototype = DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(Factory::NewFunctionPrototype(
                Isolate::factory(isolate),
                function,
            ));
            Map::SetPrototype(isolate, map, DirectHandle_JSPrototype::new_JSReceiver(prototype), true);
        }
        rt::check!(IsJSReceiver_Tagged_HeapObject(prototype.op_deref().base), V8_Fatal, c"IsJSReceiver(*prototype)");
        // Initialize slack tracking before publishing the map to concurrent readers.
        Map::StartInobjectSlackTracking(map.op_arrow().op_arrow().op_arrow());
        Self::SetInitialMap(isolate, function, map, DirectHandle_JSPrototype::new_JSReceiver(prototype));
    }
}

pub unsafe fn FastInitializeDerivedMap(
    isolate: *mut Isolate,
    new_target: DirectHandle_JSFunction,
    constructor: DirectHandle_JSFunction,
    constructor_initial_map: DirectHandle_Map,
) -> bool {
    // Use the default intrinsic prototype instead.
    if !JSFunction::has_prototype_slot(new_target.op_arrow().op_arrow().op_arrow()) {
        return false;
    }
    // Check that |function|'s initial map still in sync with the |constructor|,
    // otherwise we must create a new initial map for |function|.
    if JSFunction::has_initial_map(new_target.op_arrow().op_arrow().op_arrow())
        && Map::GetConstructor(JSFunction::initial_map(new_target.op_arrow().op_arrow().op_arrow()).op_arrow())
            .base
            .op_eq_1_usize(constructor.op_deref().base.base)
    {
        return true;
    }
    let instance_type = Map::instance_type(constructor_initial_map.op_arrow().op_arrow().op_arrow());
    // Link initial map and constructor function if the new.target is actually a
    // subclass constructor.
    if !IsDerivedConstructor(SharedFunctionInfo::kind(
        JSFunction::shared(new_target.op_arrow().op_arrow().op_arrow()).op_arrow(),
    )) {
        return false;
    }
    let mut instance_size: i32 = 0;
    let mut in_object_properties: i32 = 0;
    let embedder_fields = JSObject::GetEmbedderFieldCount_Tagged_Map(constructor_initial_map.op_deref());
    // Constructor expects certain number of in-object properties to be in the
    // object. However, CalculateExpectedNofProperties() may return smaller value
    // if 1) the constructor is not in the prototype chain of new_target, or
    // 2) the prototype chain is modified during iteration, or 3) compilation
    // failure occur during prototype chain iteration.
    // So we take the maximum of two values.
    let expected_nof_properties: i32 = (SharedFunctionInfo::expected_nof_properties(
        JSFunction::shared(constructor.op_arrow().op_arrow().op_arrow()).op_arrow(),
    ) as i32)
        .max(JSFunction::CalculateExpectedNofProperties(isolate, new_target));
    JSFunction::CalculateInstanceSizeHelper(
        instance_type,
        embedder_fields,
        expected_nof_properties,
        &raw mut instance_size,
        &raw mut in_object_properties,
    );
    let pre_allocated: i32 = Map::GetInObjectProperties(constructor_initial_map.op_arrow().op_arrow().op_arrow())
        .wrapping_sub(Map::UnusedPropertyFields(constructor_initial_map.op_arrow().op_arrow().op_arrow()));
    let _cmp = CmpLEImpl_i32_i32(
        Map::UsedInstanceSize(constructor_initial_map.op_arrow().op_arrow().op_arrow()),
        instance_size,
    );
    rt::check!(_cmp, V8_Fatal, c"constructor_initial_map->UsedInstanceSize() <= instance_size");
    let unused_property_fields: i32 = in_object_properties.wrapping_sub(pre_allocated);
    let map = DirectHandle_Map::new_Map(Map::CopyInitialMap_i32(
        isolate,
        constructor_initial_map,
        instance_size,
        in_object_properties,
        unused_property_fields,
    ));
    Map::set_new_target_is_base(map.op_arrow().op_arrow().op_arrow(), false);
    // Initialize slack tracking before publishing the map to concurrent readers.
    Map::set_construction_counter(map.op_arrow().op_arrow().op_arrow(), Map::kNoSlackTracking);
    Map::StartInobjectSlackTracking(map.op_arrow().op_arrow().op_arrow());
    let prototype = DirectHandle_JSReceiver::new_Tagged_JSReceiver(
        JSFunction::instance_prototype(new_target.op_arrow().op_arrow().op_arrow()),
        isolate,
    );
    JSFunction::SetInitialMap_DirectHandle_JSFunction(
        isolate,
        new_target,
        map,
        DirectHandle_JSPrototype::new_JSReceiver(prototype),
        constructor,
    );
    true
}

impl JSFunction {
    // static
    pub unsafe fn GetDerivedMap(
        isolate: *mut Isolate,
        constructor: DirectHandle_JSFunction,
        new_target: DirectHandle_JSReceiver,
    ) -> MaybeHandle_Map {
        Self::EnsureHasInitialMap(isolate, constructor);
        let mut constructor_initial_map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
            Self::initial_map(constructor.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        if new_target.op_deref().base.base.op_eq_1_usize(constructor.op_deref().base.base) {
            return MaybeHandle_Map::new_Map(indirect_handle_Map(constructor_initial_map, isolate));
        }
        // Fast case, new.target is a subclass of constructor. The map is cacheable
        // (and may already have been cached). new.target.prototype is guaranteed to
        // be a JSReceiver.
        let new_target_instance_type = Map::instance_type(
            HeapObject::map(new_target.op_arrow().op_arrow().op_arrow() as *const HeapObject).op_arrow(),
        );
        if IsJSFunction_InstanceType(new_target_instance_type) {
            let function = Cast_JSFunction_d281(new_target, SourceLocation::CurrentIfDebug());
            if FastInitializeDerivedMap(isolate, function, constructor, constructor_initial_map) {
                return MaybeHandle_Map::new_Map(handle_Map(
                    Self::initial_map(function.op_arrow().op_arrow().op_arrow()),
                    isolate,
                ));
            }
        }
        // Slow path, new.target is either a proxy object or can't cache the map.
        // new.target.prototype is not guaranteed to be a JSReceiver, and may need to
        // fall back to the intrinsicDefaultProto.
        let mut prototype = DirectHandle_Object::new();
        if IsJSFunction_InstanceType(new_target_instance_type)
            && Self::has_prototype_slot(
                Cast_JSFunction_d281(new_target, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow().op_arrow(),
            )
        {
            let function = Cast_JSFunction_d281(new_target, SourceLocation::CurrentIfDebug());
            // Make sure the new.target.prototype is cached.
            Self::EnsureHasInitialMap(isolate, function);
            prototype = DirectHandle_Object::new_JSAny_DirectHandle_JSAny(direct_handle_JSAny(
                Self::prototype(function.op_arrow().op_arrow().op_arrow()),
                isolate,
            ));
        } else {
            // The new.target is a constructor but it's not a JSFunction with
            // a prototype slot, so get the prototype property.
            let prototype_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::prototype_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            ));
            if !JSReceiver::GetProperty_DirectHandle_Name(
                isolate,
                new_target,
                DirectHandle_Name::new_String__DirectHandle_String_(prototype_string),
            )
            .To_Object_DirectHandle_Object_ptr(&raw mut prototype)
            {
                return MaybeHandle_Map::new_NullMaybeType(kNullMaybe);
            }
            // The above prototype lookup might change the constructor and its
            // prototype, hence we have to reload the initial map.
            Self::EnsureHasInitialMap(isolate, constructor);
            constructor_initial_map =
                direct_handle_Map(Self::initial_map(constructor.op_arrow().op_arrow().op_arrow()), isolate);
        }
        // If prototype is not a JSReceiver, fetch the intrinsicDefaultProto from the
        // correct realm. Rather than directly fetching the .prototype, we fetch the
        // constructor that points to the .prototype. This relies on
        // constructor.prototype being FROZEN for those constructors.
        if !IsJSReceiver(prototype.op_deref()) {
            let mut native_context = DirectHandle_NativeContext::new();
            if !JSReceiver::GetFunctionRealm(new_target).To_NativeContext(&raw mut native_context) {
                return MaybeHandle_Map::new_NullMaybeType(kNullMaybe);
            }
            let maybe_index = DirectHandle_Object::new_Object(JSReceiver::GetDataProperty_Isolate_ptr(
                isolate,
                DirectHandle_JSReceiver::new_JSFunction_DirectHandle_JSFunction(constructor),
                DirectHandle_Name::new_Symbol(FactoryBase_Factory::native_context_index_symbol(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                )),
                AllowAllocation::new(true),
            ));
            let index = if HeapObject::IsSmi_Object(maybe_index.op_deref()) {
                Smi::ToInt(maybe_index.op_deref())
            } else {
                Context::OBJECT_FUNCTION_INDEX as i32
            } as Context_Field;
            let mut maybe_realm_constructor = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                Context::GetNoCell(native_context.op_arrow().op_arrow().op_arrow() as *mut Context, index as i32),
                isolate,
            );
            if IsUndefined(maybe_realm_constructor.op_deref()) {
                // The constructor might belong to a lazily initialized part of the
                // context. Try to initialize it.
                Bootstrapper::InitializeLazyPartOfContext(Isolate::bootstrapper(isolate), native_context, index);
                maybe_realm_constructor = direct_handle_Object(
                    Context::GetNoCell(native_context.op_arrow().op_arrow().op_arrow() as *mut Context, index as i32),
                    isolate,
                );
            }
            let mut realm_constructor = DirectHandle_JSFunction::new();
            if !TryCast_JSFunction_Object_DirectHandle(maybe_realm_constructor, &raw mut realm_constructor) {
                V8_Fatal(c"Context does not have a constructor at index %d".as_ptr(), rt::va!(index as i32));
            }
            prototype = DirectHandle_Object::new_JSAny_DirectHandle_JSAny(direct_handle_JSAny(
                Self::prototype(realm_constructor.op_arrow().op_arrow().op_arrow()),
                isolate,
            ));
        }
        MaybeHandle_Map::new_Map(Map::GetDerivedMap(
            isolate,
            constructor_initial_map,
            Cast_JSReceiver_Object_DirectHandle(prototype, SourceLocation::CurrentIfDebug()),
        ))
    }
}

pub unsafe fn TypedArrayElementsKindToConstructorIndex(elements_kind: ElementsKind) -> i32 {
    Context::FIRST_FIXED_TYPED_ARRAY_FUN_INDEX
        .wrapping_add(elements_kind as i32)
        .wrapping_sub(FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32)
}

pub unsafe fn TypedArrayElementsKindToRabGsabCtorIndex(elements_kind: ElementsKind) -> i32 {
    Context::FIRST_RAB_GSAB_TYPED_ARRAY_MAP_INDEX
        .wrapping_add(elements_kind as i32)
        .wrapping_sub(FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32)
}

impl JSFunction {
    pub unsafe fn GetDerivedRabGsabTypedArrayMap(
        isolate: *mut Isolate,
        constructor: DirectHandle_JSFunction,
        new_target: DirectHandle_JSReceiver,
    ) -> MaybeDirectHandle_Map {
        let maybe_map =
            MaybeDirectHandle_Map::new_Map_MaybeHandle_Map(Self::GetDerivedMap(isolate, constructor, new_target));
        let mut map = DirectHandle_Map::new();
        if !maybe_map.ToHandle_Map(&raw mut map) {
            return MaybeDirectHandle_Map::new();
        }
        let context = Context::native_context(Isolate::context(isolate).op_arrow());
        let mut ctor_index =
            TypedArrayElementsKindToConstructorIndex(Map::elements_kind(map.op_arrow().op_arrow().op_arrow()));
        if new_target
            .op_deref()
            .base
            .base
            .op_eq_1_usize(Context::GetNoCell(context.op_arrow() as *mut Context, ctor_index).base)
        {
            ctor_index =
                TypedArrayElementsKindToRabGsabCtorIndex(Map::elements_kind(map.op_arrow().op_arrow().op_arrow()));
            return MaybeDirectHandle_Map::new_Map_DirectHandle_Map(direct_handle_Map(
                Cast_Map_Object_Tagged(
                    Context::GetNoCell(context.op_arrow() as *mut Context, ctor_index),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            ));
        }
        // This only happens when subclassing TypedArrays. Create a new map with the
        // corresponding RAB / GSAB ElementsKind. Note: the map is not cached and
        // reused -> every array gets a unique map, making ICs slow.
        let rab_gsab_map =
            DirectHandle_Map::new_Map(Map::Copy_(isolate, map, c"RAB / GSAB".as_ptr(), SPECIAL_TRANSITION));
        Map::set_elements_kind(
            rab_gsab_map.op_arrow().op_arrow().op_arrow(),
            GetCorrespondingRabGsabElementsKind(Map::elements_kind(map.op_arrow().op_arrow().op_arrow())),
        );
        MaybeDirectHandle_Map::new_Map_DirectHandle_Map(rab_gsab_map)
    }

    pub unsafe fn GetDerivedRabGsabDataViewMap(
        isolate: *mut Isolate,
        new_target: DirectHandle_JSReceiver,
    ) -> MaybeDirectHandle_Map {
        let context = DirectHandle_Context::new_Tagged_Context_Isolate_ptr(
            Tagged_Context::new_NativeContext(Context::native_context(Isolate::context(isolate).op_arrow())),
            isolate,
        );
        let constructor = DirectHandle_JSFunction::new_Tagged_JSFunction(
            Context::data_view_fun(context.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        let maybe_map =
            MaybeDirectHandle_Map::new_Map_MaybeHandle_Map(Self::GetDerivedMap(isolate, constructor, new_target));
        let mut map = DirectHandle_Map::new();
        if !maybe_map.ToHandle_Map(&raw mut map) {
            return MaybeDirectHandle_Map::new();
        }
        if map
            .op_deref()
            .base
            .base
            .op_eq_1_usize(Self::initial_map(constructor.op_arrow().op_arrow().op_arrow()).base.base)
        {
            return MaybeDirectHandle_Map::new_Map_DirectHandle_Map(direct_handle_Map(
                Cast_Map_Map_Tagged(
                    Context::js_rab_gsab_data_view_map(context.op_arrow().op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            ));
        }
        // This only happens when subclassing DataViews. Create a new map with the
        // JS_RAB_GSAB_DATA_VIEW instance type. Note: the map is not cached and
        // reused -> every data view gets a unique map, making ICs slow.
        let rab_gsab_map =
            DirectHandle_Map::new_Map(Map::Copy_(isolate, map, c"RAB / GSAB".as_ptr(), SPECIAL_TRANSITION));
        Map::set_instance_type(rab_gsab_map.op_arrow().op_arrow().op_arrow(), JS_RAB_GSAB_DATA_VIEW_TYPE);
        MaybeDirectHandle_Map::new_Map_DirectHandle_Map(rab_gsab_map)
    }

    pub unsafe fn ComputeInstanceSizeWithMinSlack(this: *mut Self, isolate: *mut Isolate) -> i32 {
        rt::check!(Self::has_initial_map(this), V8_Fatal, c"has_initial_map()");
        if Map::IsInobjectSlackTrackingInProgress(Self::initial_map(this).op_arrow()) {
            let slack = Map::ComputeMinObjectSlack(Self::initial_map(this).op_arrow(), isolate);
            return Map::InstanceSizeFromSlack(Self::initial_map(this).op_arrow(), slack);
        }
        Map::instance_size(Self::initial_map(this).op_arrow())
    }

    pub unsafe fn DebugNameCStr(this: *mut Self) -> unique_ptr_i8_array {
        SharedFunctionInfo::DebugNameCStr(Self::shared(this).op_arrow())
    }

    pub unsafe fn PrintName(this: *mut Self, out: *mut _IO_FILE) {
        PrintF__IO_FILE_ptr(out, c"%s".as_ptr(), rt::va!(rt::scoped(Self::DebugNameCStr(this)).0.get()));
    }
}

pub unsafe fn UseFastFunctionNameLookup(isolate: *mut Isolate, map: Tagged_Map) -> bool {
    if Map::NumberOfOwnDescriptors(map.op_arrow()) < JSFunction::kMinDescriptorsForFastBindAndWrap {
        return false;
    }
    let mut value = Tagged_HeapObject::new();
    let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
    let descriptors = Map::instance_descriptors(map.op_arrow());
    let kNameIndex = InternalIndex::new(JSFunction::kNameDescriptorIndex as usize);
    if DescriptorArray::GetKey(descriptors.op_arrow(), kNameIndex)
        .base
        .base
        .op_ne_1_usize(roots.name_string().base.base.base)
        || !DescriptorArray::GetValue(descriptors.op_arrow(), kNameIndex)
            .base
            .GetHeapObjectIfStrong_Isolate_ptr(isolate, &raw mut value)
    {
        return false;
    }
    IsAccessorInfo_Tagged_HeapObject(value)
}

impl JSFunction {
    pub unsafe fn GetDebugName(
        isolate: *mut Isolate,
        function: DirectHandle_JSFunction,
        allow_allocation: AllowAllocation,
    ) -> DirectHandle_String_ {
        // Below we use the same fast-path that we already established for
        // Function.prototype.bind(), where we avoid a slow "name" property
        // lookup if the DescriptorArray for the |function| still has the
        // "name" property at the original spot and that property is still
        // implemented via an AccessorInfo (which effectively means that
        // it must be the FunctionNameGetter).
        if !UseFastFunctionNameLookup(
            isolate,
            HeapObject::map(&raw const (*function.op_arrow().op_arrow().op_arrow()).base.base.base.base),
        ) {
            // Normally there should be an else case for the fast-path check
            // above, which should invoke JSFunction::GetName(), since that's
            // what the FunctionNameGetter does, however GetDataProperty() has
            // never invoked accessors and thus always returned undefined for
            // JSFunction where the "name" property is untouched, so we retain
            // that exact behavior and go with SharedFunctionInfo::DebugName()
            // in case of the fast-path.
            let name = DirectHandle_Object::new_Object(JSReceiver::GetDataProperty_Isolate_ptr(
                isolate,
                DirectHandle_JSReceiver::new_JSFunction_DirectHandle_JSFunction(function),
                DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::name_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory
                )),
                allow_allocation,
            ));
            if IsString(name.op_deref()) {
                return Cast_String__Object_DirectHandle(name, SourceLocation::CurrentIfDebug());
            }
        }
        DirectHandle_String_::new_String_(SharedFunctionInfo::DebugName(
            isolate,
            direct_handle_SharedFunctionInfo_Tagged_SharedFunctionInfo_Isolate_ptr_140(
                Self::shared(function.op_arrow().op_arrow().op_arrow()),
                isolate,
            ),
            allow_allocation,
        ))
    }

    pub unsafe fn SetName(
        isolate: *mut Isolate,
        function: DirectHandle_JSFunction,
        name: DirectHandle_Name,
        prefix: DirectHandle_String_,
    ) -> bool {
        let mut function_name = DirectHandle_String_::new();
        if !Name::ToFunctionName(isolate, name).To_String_(&raw mut function_name) {
            return false;
        }
        if String_::length(prefix.op_arrow().op_arrow().op_arrow()) > 0 {
            let mut builder = rt::room!(IncrementalStringBuilder);
            IncrementalStringBuilder::ctor(&raw mut builder, isolate);
            IncrementalStringBuilder::AppendString_DirectHandle_String_(&raw mut builder, prefix);
            IncrementalStringBuilder::AppendCharacter(&raw mut builder, b' ');
            IncrementalStringBuilder::AppendString_DirectHandle_String_(&raw mut builder, function_name);
            if !IncrementalStringBuilder::Finish(&raw mut builder, kThrowOnError).To_String_(&raw mut function_name) {
                return false;
            }
        }
        if JSObject::DefinePropertyOrElementIgnoreAttributes(
            DirectHandle_JSObject::new_JSFunction_DirectHandle_JSFunction(function),
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::name_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
            DirectHandle_Object::new_String__DirectHandle_String_(function_name),
            (DONT_ENUM as i32 | READ_ONLY as i32) as PropertyAttributes,
        )
        .IsEmpty()
        {
            return false;
        }
        true
    }
}

pub unsafe fn NativeCodeFunctionSourceString(
    isolate: *mut Isolate,
    shared_info: DirectHandle_SharedFunctionInfo,
    should_throw: ShouldThrow,
) -> MaybeDirectHandle_String_ {
    let mut builder = rt::room!(IncrementalStringBuilder);
    IncrementalStringBuilder::ctor(&raw mut builder, isolate);
    IncrementalStringBuilder::AppendCStringLiteral_10(&raw mut builder, c"function ".as_ptr() as *const [i8; 10]);
    IncrementalStringBuilder::AppendString_DirectHandle_String_(
        &raw mut builder,
        direct_handle_String_(SharedFunctionInfo::Name(shared_info.op_arrow().op_arrow().op_arrow()), isolate),
    );
    IncrementalStringBuilder::AppendCStringLiteral_21(
        &raw mut builder,
        c"() { [native code] }".as_ptr() as *const [i8; 21],
    );
    IncrementalStringBuilder::Finish(&raw mut builder, should_throw)
}

impl JSFunction {
    // static
    pub unsafe fn ToString(
        isolate: *mut Isolate,
        function: DirectHandle_JSFunction,
        should_throw: ShouldThrow,
    ) -> MaybeDirectHandle_String_ {
        let shared_info = DirectHandle_SharedFunctionInfo::new_Tagged_SharedFunctionInfo_Isolate_ptr(
            Self::shared(function.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        // Check if {function} should hide its source code.
        if !SharedFunctionInfo::IsUserJavaScript(shared_info.op_arrow().op_arrow().op_arrow()) {
            return NativeCodeFunctionSourceString(isolate, shared_info, should_throw);
        }
        if IsClassConstructor(SharedFunctionInfo::kind(shared_info.op_arrow().op_arrow().op_arrow())) {
            // Check if we should print {function} as a class.
            let maybe_class_positions = DirectHandle_Object::new_Object(JSReceiver::GetDataProperty_Isolate_ptr(
                isolate,
                DirectHandle_JSReceiver::new_JSFunction_DirectHandle_JSFunction(function),
                DirectHandle_Name::new_Symbol(FactoryBase_Factory::class_positions_symbol(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory
                )),
                AllowAllocation::new(true),
            ));
            if IsClassPositions(maybe_class_positions.op_deref()) {
                let class_positions = Cast_ClassPositions_Object_Tagged(
                    maybe_class_positions.op_deref(),
                    SourceLocation::CurrentIfDebug(),
                );
                let start_position = ClassPositions::start(class_positions.op_arrow());
                let end_position = ClassPositions::end(class_positions.op_arrow());
                let script_source = Handle_String_::new_Tagged_String__Isolate_ptr(
                    Cast_String__c240(
                        Script::source(
                            Cast_Script_HeapObject_Tagged(
                                SharedFunctionInfo::script(shared_info.op_arrow().op_arrow().op_arrow()),
                                SourceLocation::CurrentIfDebug(),
                            )
                            .op_arrow(),
                        ),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                );
                return MaybeDirectHandle_String_::new_String_(Factory::NewSubString_String__Handle(
                    Isolate::factory(isolate),
                    script_source,
                    start_position as u32,
                    end_position as u32,
                ));
            }
        }
        // Check if we have source code for the {function}.
        if !SharedFunctionInfo::HasSourceCode(shared_info.op_arrow().op_arrow().op_arrow())
            || SharedFunctionInfo::StartPosition(shared_info.op_arrow().op_arrow().op_arrow())
                == SharedFunctionInfo::EndPosition(shared_info.op_arrow().op_arrow().op_arrow())
        {
            return NativeCodeFunctionSourceString(isolate, shared_info, should_throw);
        }
        if SharedFunctionInfo::function_token_position(shared_info.op_arrow().op_arrow().op_arrow())
            == kNoSourcePosition
        {
            // If the function token position isn't valid, return [native code] to
            // ensure calling eval on the returned source code throws rather than
            // giving inconsistent call behaviour.
            Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kFunctionTokenOffsetTooLongForToString);
            return NativeCodeFunctionSourceString(isolate, shared_info, should_throw);
        }
        MaybeDirectHandle_String_::new_String_(Cast_String__Object_Handle(
            SharedFunctionInfo::GetSourceCodeHarmony(isolate, shared_info),
            SourceLocation::CurrentIfDebug(),
        ))
    }

    // static
    pub unsafe fn CalculateExpectedNofProperties(isolate: *mut Isolate, function: DirectHandle_JSFunction) -> i32 {
        let mut expected_nof_properties: i32 = 0;
        {
            let mut iter = rt::room!(PrototypeIterator);
            PrototypeIterator::ctor_DirectHandle_JSReceiver(
                &raw mut iter,
                isolate,
                DirectHandle_JSReceiver::new_JSFunction_DirectHandle_JSFunction(function),
                kStartAtReceiver,
                PrototypeIterator::END_AT_NULL,
            );
            while !PrototypeIterator::IsAtEnd(&raw const iter) {
                let current = PrototypeIterator::GetCurrent_JSReceiver_PrototypeIterator_ref(&raw const iter);
                if !IsJSFunction_Tagged_HeapObject(current.op_deref().base) {
                    break;
                }
                let func = Cast_JSFunction_d281(current, SourceLocation::CurrentIfDebug());
                // The super constructor should be compiled for the number of expected
                // properties to be available.
                let shared = DirectHandle_SharedFunctionInfo::new_Tagged_SharedFunctionInfo_Isolate_ptr(
                    Self::shared(func.op_arrow().op_arrow().op_arrow()),
                    isolate,
                );
                let mut is_compiled_scope =
                    SharedFunctionInfo::is_compiled_scope_Isolate(shared.op_arrow().op_arrow().op_arrow(), isolate);
                if is_compiled_scope.is_compiled()
                    || Compiler::Compile(isolate, func, Compiler::CLEAR_EXCEPTION, &raw mut is_compiled_scope)
                {
                    let count =
                        SharedFunctionInfo::expected_nof_properties(shared.op_arrow().op_arrow().op_arrow()) as i32;
                    // Check that the estimate is sensible.
                    if expected_nof_properties <= JSObject::kMaxInObjectProperties.wrapping_sub(count) {
                        expected_nof_properties = expected_nof_properties.wrapping_add(count);
                    } else {
                        return JSObject::kMaxInObjectProperties;
                    }
                } else {
                    // In case there was a compilation error proceed iterating in case there
                    // will be a builtin function in the prototype chain that requires
                    // certain number of in-object properties.
                }
                PrototypeIterator::Advance(&raw mut iter);
            }
        }
        // Inobject slack tracking will reclaim redundant inobject space
        // later, so we can afford to adjust the estimate generously,
        // meaning we over-allocate by at least 8 slots in the beginning.
        if expected_nof_properties > 0 {
            expected_nof_properties = expected_nof_properties.wrapping_add(8);
            if expected_nof_properties > JSObject::kMaxInObjectProperties {
                expected_nof_properties = JSObject::kMaxInObjectProperties;
            }
        }
        expected_nof_properties
    }

    // static
    pub unsafe fn CalculateInstanceSizeHelper(
        instance_type: InstanceType,
        mut requested_embedder_fields: i32,
        requested_in_object_properties: i32,
        instance_size: *mut i32,
        in_object_properties: *mut i32,
    ) {
        let header_size = JSObject::GetHeaderSize_InstanceType(instance_type);
        requested_embedder_fields = requested_embedder_fields.wrapping_mul(kEmbedderDataSlotSizeInTaggedSlots);
        let max_nof_fields: i32 =
            JSObject::kMaxInstanceSize.wrapping_sub(header_size).wrapping_shr(kTaggedSizeLog2 as u32);
        let _cmp = CmpLEImpl_i32_i32(max_nof_fields, JSObject::kMaxInObjectProperties);
        rt::check!(_cmp, V8_Fatal, c"max_nof_fields <= JSObject::kMaxInObjectProperties");
        let _cmp = CmpLEImpl_u32_u32(requested_embedder_fields as u32, max_nof_fields as u32);
        rt::check!(
            _cmp,
            V8_Fatal,
            c"static_cast<unsigned>(requested_embedder_fields) <= static_cast<unsigned>(max_nof_fields)"
        );
        *in_object_properties =
            requested_in_object_properties.min(max_nof_fields.wrapping_sub(requested_embedder_fields));
        *instance_size = header_size.wrapping_add(
            requested_embedder_fields.wrapping_add(*in_object_properties).wrapping_shl(kTaggedSizeLog2 as u32),
        );
        let _cmp = CmpEQImpl_i32_i32(
            *in_object_properties,
            (*instance_size)
                .wrapping_sub(header_size)
                .wrapping_shr(kTaggedSizeLog2 as u32)
                .wrapping_sub(requested_embedder_fields),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"*in_object_properties == ((*instance_size - header_size) >> kTaggedSizeLog2) - requested_embedder_fields"
        );
        let _cmp = CmpLEImpl_u32_u32(*instance_size as u32, JSObject::kMaxInstanceSize as u32);
        rt::check!(
            _cmp,
            V8_Fatal,
            c"static_cast<unsigned>(*instance_size) <= static_cast<unsigned>(JSObject::kMaxInstanceSize)"
        );
    }

    pub unsafe fn ClearAllTypeFeedbackInfoForTesting(this: *mut Self, isolate: *mut Isolate) {
        Self::ResetIfCodeFlushed(this, isolate, &mut rt::scoped(__Cr_optional_function_fn_d5052::new(nullopt)).0);
        if Self::has_feedback_vector(this) {
            let vector = Self::feedback_vector(this);
            if FeedbackVector::ClearAllSlotsForTesting(vector.op_arrow(), isolate) {
                IC::OnFeedbackChanged_Isolate_ptr(
                    isolate,
                    vector,
                    FeedbackSlot::Invalid(),
                    c"ClearAllTypeFeedbackInfoForTesting".as_ptr(),
                );
            }
        }
        // Also zero any embedded-feedback bytes inside the BytecodeArray so tests
        // that rely on %ClearFunctionFeedback observe a truly reset feedback state.
        if SharedFunctionInfo::HasBytecodeArray(Self::shared(this).op_arrow()) {
            let bytecode_array = Handle_BytecodeArray::new_Tagged_BytecodeArray_Isolate_ptr(
                SharedFunctionInfo::GetBytecodeArray_Isolate(Self::shared(this).op_arrow(), isolate),
                isolate,
            );
            {
                let mut it = rt::room!(BytecodeArrayIterator);
                BytecodeArrayIterator::ctor(&raw mut it, bytecode_array, 0);
                let _it = rt::guard(&raw mut it);
                while !BytecodeArrayIterator::done(&raw const it) {
                    'next: {
                        if !Bytecodes::IsEmbeddedFeedbackBytecode(BytecodeArrayIterator::current_bytecode(
                            &raw const it,
                        )) {
                            break 'next;
                        }
                        let operand_index: i32 = if Bytecodes::IsUnaryOpWithEmbeddedFeedback(
                            BytecodeArrayIterator::current_bytecode(&raw const it),
                        ) {
                            kUnaryEmbeddedFeedbackOperandIndex
                        } else {
                            kEmbeddedFeedbackOperandIndex
                        };
                        BytecodeArray::set(
                            bytecode_array.op_arrow().op_arrow(),
                            BytecodeArrayIterator::GetEmbeddedFeedbackOffset(&raw const it, operand_index)
                                .wrapping_add(kHeapObjectTag)
                                .wrapping_sub(BytecodeArray::kHeaderSize),
                            kUninitializedEmbeddedFeedback as u8,
                        );
                    }
                    BytecodeArrayIterator::Advance(&raw mut it);
                }
            }
        }
        if SharedFunctionInfo::HasBaselineCode(Self::shared(this).op_arrow()) {
            SharedFunctionInfo::FlushBaselineCode(Self::shared(this).op_arrow());
        }
        if Self::ActiveTierIsBaseline(this, IsolateForSandbox::new_Isolate(isolate)) {
            Self::ResetTieringRequests(this, isolate);
            Self::UpdateCode(
                this,
                isolate,
                Builtins::code_handle(Isolate::builtins(isolate), builtin::InterpreterEntryTrampoline).op_deref(),
                UPDATE_WRITE_BARRIER,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSFunctionOrBoundFunctionOrWrappedFunction {
    pub base: JSObject,
}

impl JSFunctionOrBoundFunctionOrWrappedFunction {
    pub const kLengthDescriptorIndex: i32 = 0;

    pub const kNameDescriptorIndex: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSBoundFunction {
    pub base: JSFunctionOrBoundFunctionOrWrappedFunction,
    pub bound_target_function_: TaggedMember_JSCallable,
    pub bound_this_: TaggedMember_8f8e,
    pub bound_arguments_: TaggedMember_FixedArray,
}

impl JSBoundFunction {
    pub const kHeaderSize: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWrappedFunction {
    pub base: JSFunctionOrBoundFunctionOrWrappedFunction,
    pub wrapped_target_function_: TaggedMember_JSCallable,
    pub context_: TaggedMember_NativeContext,
}

impl JSWrappedFunction {
    pub const kHeaderSize: i32 = size_of::<Self>() as i32;
}

pub type BudgetModification = i32;
pub mod budget_modification {
    pub const kReduce: i32 = 0;
    pub const kRaise: i32 = 1;
    pub const kReset: i32 = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSFunction {
    pub base: JSFunctionOrBoundFunctionOrWrappedFunction,
    pub dispatch_handle_: JSDispatchHandleMember,
    pub shared_function_info_: TaggedMember_SharedFunctionInfo,
    pub context_: TaggedMember_Context,
    pub feedback_cell_: TaggedMember_FeedbackCell,
}

impl JSFunction {
    // Fast binding requires length and name accessors.
    pub const kMinDescriptorsForFastBindAndWrap: i32 = 2;

    pub const kNameDescriptorIndex: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSFunctionWithoutPrototype {
    pub base: JSFunction,
}

impl JSFunctionWithoutPrototype {
    pub const kHeaderSize: i32 = size_of::<Self>() as i32;

    pub const kMinSize: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSFunctionWithPrototype {
    pub base: JSFunction,
    pub prototype_or_initial_map_: TaggedMember_55dd,
}

impl JSFunctionWithPrototype {
    pub const kHeaderSize: i32 = size_of::<Self>() as i32;

    pub const kMinSize: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSClassConstructor {
    pub base: JSFunctionWithPrototype,
}
