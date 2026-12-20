// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-function-inl.h, src/objects/js-function.cc, src/objects/js-function.h

use crate::instance_types;
use crate::builtin::__va_list_tag;
use crate::builtin_definitions::builtin;
use crate::imports::stdout;
use crate::include::v8_internal::kHeapObjectTag;
use crate::include::v8_maybe::{
    Maybe, kNullMaybe, v8_Just_T_140_d378b, v8_Just_T_148_b0ff5, v8_Nothing_135_9b137, v8_Nothing_135_f3b17,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__functional::function::__Cr_function_fn_667c0;
use crate::lib::__memory::unique_ptr::unique_ptr_i8_array;
use crate::lib::__optional::comparison::__Cr_op_eq_T_T_206_ee55d;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{
    __Cr___optional_move_base_function_fn_0_1039c, __Cr_optional_15d95, __Cr_optional_695cf,
    __optional_move_base_DisableTemporaryObjectTracking_0,
};
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::_IO_FILE;
use crate::opaque::{AllowAllocationTag, HeapObjectSizeTag, JSDispatchHandleAliasTag};
use crate::src::base::flags::{Flags, base_op_and_T_T_10d27, base_op_and_T_T_701e5};
use crate::src::base::logging::{
    CmpLEImpl_i32_i32, V8_Fatal, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_88ed3,
    base_CmpEQImpl_T_i32_455_c5fa3,
};
use crate::src::base::platform::platform::OS;
use crate::src::base::strong_alias::{StrongAlias, base_op_eq_T_T_53011};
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
use crate::src::copies::base::logging::CmpLEImpl_u32_u32;
use crate::src::debug::debug::{Debug, DisableTemporaryObjectTracking};
use crate::src::execution::isolate::{Isolate, StackLimitCheck};
use crate::src::execution::messages::MessageLocation;
use crate::src::execution::stack_guard::stack_guard_interrupt_level;
use crate::src::execution::tiering_manager::TieringManager;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle, DirectHandle_JSPrototype, Handle, direct_handle_Object, indirect_handle_Isolate_ptr,
    internal_direct_handle_T_Isolate_ptr_140_5390d, internal_direct_handle_T_Isolate_ptr_140_6c2a3,
    internal_direct_handle_T_Isolate_ptr_140_b792d, internal_handle_T_Isolate_ptr_72_3c72b,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::ic::ic::IC;
use crate::src::init::bootstrapper::Bootstrapper;
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::interpreter::bytecodes::Bytecodes;
use crate::src::logging::log::V8FileLogger;
use crate::src::numbers::conversions::DoubleToInteger;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::api_callbacks::AccessorInfo;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{
    Cast_569, Cast_HeapObject_Object_Tagged, TryCast_JSFunction_Object_DirectHandle, TryCast_Map_HeapObject_Tagged,
    TryCast_Tuple2_HeapObject_Tagged, internal_Cast_T_SourceLocation_520_31341,
    internal_Cast_T_SourceLocation_520_aa431, internal_Cast_T_SourceLocation_520_cef79,
    internal_Cast_T_SourceLocation_520_d1ea1, internal_Cast_T_SourceLocation_520_d4b93,
    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15, internal_Cast_Tagged_Object_SourceLocation_520_19179,
    internal_Cast_Tagged_Object_SourceLocation_520_4a3b5, internal_TrustedCast_T_SourceLocation_390_44d53,
};
use crate::src::objects::code::{Code, CodeWrapper};
use crate::src::objects::code_kind::{
    CodeKind, CodeKindIsJSFunction, CodeKindIsOptimizedJSFunction, CodeKindToCodeKindFlag, CodeKindToString, code_kind,
    code_kind_flag, kJSFunctionCodeKindsMask, kOptimizedJSFunctionCodeKindsMask,
};
use crate::src::objects::contexts::{Context, Context_Field, NativeContext};
use crate::src::objects::dependent_code::DependentCode;
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::elements_kind::{
    BIGINT64_ELEMENTS, BIGUINT64_ELEMENTS, ElementsKind, FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND, FLOAT16_ELEMENTS,
    FLOAT32_ELEMENTS, FLOAT64_ELEMENTS, GetCorrespondingRabGsabElementsKind, INT16_ELEMENTS, INT32_ELEMENTS,
    INT8_ELEMENTS, TERMINAL_FAST_ELEMENTS_KIND, UINT16_ELEMENTS, UINT32_ELEMENTS, UINT8_CLAMPED_ELEMENTS,
    UINT8_ELEMENTS,
};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::{ClosureFeedbackCellArray, FeedbackMetadata, FeedbackVector, feedback_slot_kind};
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::function_kind::{
    IsAsyncFunction, IsAsyncGeneratorFunction, IsClassConstructor, IsDerivedConstructor, IsGeneratorFunction,
    IsResumableFunction,
};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{
    HeapObject, IsAccessorInfo_Tagged_HeapObject, IsClassPositions, IsClosureFeedbackCellArray,
    IsContext_Tagged_HeapObject, IsFeedbackVector_Tagged_HeapObject, IsJSBoundFunction_Tagged_HeapObject,
    IsJSFunction_Tagged_HeapObject, IsJSReceiver, IsJSReceiver_Tagged_HeapObject,
    IsJSWrappedFunction_Tagged_HeapObject, IsString, IsTuple2,
};
use crate::src::objects::instance_type::{InstanceType, IsJSFunctionWithoutPrototypeMap, IsJSFunction_InstanceType};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_objects::{JSGlobalProxy, JSObject, JSReceiver};
use crate::src::objects::lookup::LookupIterator;
use crate::src::objects::map::Map;
use crate::src::objects::map_updater::MapUpdater;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::object_predicates::{IsJSObjectThatCanBeTrackedAsPrototype_Tagged_HeapObject, IsNumber};
use crate::src::objects::objects::{
    Object, SKIP_WRITE_BARRIER, SPECIAL_TRANSITION, ShortPrint__IO_FILE_ptr, UPDATE_WRITE_BARRIER, WriteBarrierMode,
    enforce_define_semantics,
};
use crate::src::objects::oddball::{Null, Undefined};
use crate::src::objects::oddball_predicates::{IsNull_Tagged_HeapObject, IsTheHole_Tagged_HeapObject, IsUndefined};
use crate::src::objects::property_details::{ABSENT, DONT_ENUM, READ_ONLY};
use crate::src::objects::prototype::PrototypeIterator;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::{IsCompiledScope, SharedFunctionInfo};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::struct_::{ClassPositions, Tuple2};
use crate::src::objects::tagged::{
    Tagged_HeapObject, Tagged_JSPrototype, Tagged_Object, Tagged_Union_Smi_Code, internal_Tagged_351e1,
    internal_Tagged_c3d49,
};
use crate::src::objects::tagged_field::{JSDispatchHandleMember, TaggedMember};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::{
    JSAny, JSCallable, Union_JSReceiver_Map_Tuple2_TheHole, Union_Smi_HeapNumber_66d4, Union_Undefined_b0bf,
    internal_Union_e13b5,
};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::js_dispatch_table::JSDispatchTable;
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::strings::string_builder::IncrementalStringBuilder;
use crate::src::utils::utils::{BytecodeOffset, FeedbackSlot, PrintF, PrintF__IO_FILE_ptr};
use rt::offset_of;

impl JSBoundFunction {
    // Include the non-inl header before the rest of the headers.

    // Include other inline headers *after* including js-function.h, such that e.g.
    // the definition of JSFunction is available (and this comment prevents
    // clang-format from merging that include into the following ones).

    // Has to be the last include (doesn't have include guards):

    /// JSBoundFunction accessors.
    #[inline]
    pub unsafe fn bound_target_function(this: *const Self) -> internal_Tagged_351e1<JSCallable> {
        (*this).bound_target_function_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_bound_target_function(
        this: *mut Self,
        value: internal_Tagged_351e1<JSCallable>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<JSCallable>>::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).bound_target_function_,
            &raw mut (*this).base.base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn bound_this(this: *const Self) -> internal_Tagged_351e1<Union_Smi_HeapNumber_66d4, Tagged_Object> {
        (*this).bound_this_.internal_load_const_8b84d()
    }

    #[inline]
    pub unsafe fn set_bound_this(
        this: *mut Self,
        value: internal_Tagged_351e1<Union_Smi_HeapNumber_66d4, Tagged_Object>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union_Smi_HeapNumber_66d4>>::internal_store_HeapObject_ptr_T_WriteBarrierMode_98433(
            &raw mut (*this).bound_this_,
            &raw mut (*this).base.base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn bound_arguments(this: *const Self) -> internal_Tagged_c3d49<FixedArray> {
        internal_Cast_T_SourceLocation_520_d1ea1::<FixedArray, FixedArray>(
            (*this).bound_arguments_.internal_load_const_2c95f(),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn set_bound_arguments(
        this: *mut Self,
        value: internal_Tagged_c3d49<FixedArray>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<FixedArray>>::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).bound_arguments_,
            &raw mut (*this).base.base.base.base,
            value,
            mode,
        );
    }
}

impl JSWrappedFunction {
    /// JSWrappedFunction accessors.
    #[inline]
    pub unsafe fn wrapped_target_function(this: *const Self) -> internal_Tagged_351e1<JSCallable> {
        (*this).wrapped_target_function_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_wrapped_target_function(
        this: *mut Self,
        value: internal_Tagged_351e1<JSCallable>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<JSCallable>>::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).wrapped_target_function_,
            &raw mut (*this).base.base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_context(this: *mut Self, value: internal_Tagged_c3d49<NativeContext>, mode: WriteBarrierMode) {
        <TaggedMember<NativeContext>>::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).context_,
            &raw mut (*this).base.base.base.base,
            value,
            mode,
        );
    }
}

impl JSFunction {
    /// [raw_feedback_cell]: Gives raw access to the FeedbackCell used to hold the
    /// FeedbackVector eventually. Generally this shouldn't be used to get the
    /// feedback_vector, instead use feedback_vector() which correctly deals with
    /// the JSFunction's bytecode being flushed.
    #[inline]
    pub unsafe fn raw_feedback_cell(this: *const Self) -> internal_Tagged_c3d49<FeedbackCell> {
        internal_Cast_T_SourceLocation_520_d1ea1::<FeedbackCell, FeedbackCell>(
            (*this).feedback_cell_.internal_load_const_2c95f(),
            SourceLocation::CurrentIfDebug(),
        )
    }

    /// [raw_feedback_cell]: Gives raw access to the FeedbackCell used to hold the
    /// FeedbackVector eventually. Generally this shouldn't be used to get the
    /// feedback_vector, instead use feedback_vector() which correctly deals with
    /// the JSFunction's bytecode being flushed.
    #[inline]
    pub unsafe fn set_raw_feedback_cell(
        this: *mut Self,
        value: internal_Tagged_c3d49<FeedbackCell>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<FeedbackCell>>::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).feedback_cell_,
            &raw mut (*this).base.base.base.base,
            value,
            mode,
        );
    }

    /// [raw_feedback_cell] (synchronized version) When this is initialized from a
    /// newly allocated object (instead of a root sentinel), it should
    /// be written with release store semantics.
    #[inline]
    pub unsafe fn raw_feedback_cell_AcquireLoadTag(
        this: *const Self,
        p1: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<FeedbackCell> {
        internal_Cast_T_SourceLocation_520_d1ea1::<FeedbackCell, FeedbackCell>(
            <TaggedMember<FeedbackCell>>::internal_Acquire_Load_const_00ee9(&raw const (*this).feedback_cell_),
            SourceLocation::CurrentIfDebug(),
        )
    }

    /// [raw_feedback_cell] (synchronized version) When this is initialized from a
    /// newly allocated object (instead of a root sentinel), it should
    /// be written with release store semantics.
    #[inline]
    pub unsafe fn set_raw_feedback_cell_ReleaseStoreTag(
        this: *mut Self,
        value: internal_Tagged_c3d49<FeedbackCell>,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<FeedbackCell>>::internal_Release_Store_HeapObject_ptr_T_WriteBarrierMode_5500f(
            &raw mut (*this).feedback_cell_,
            &raw mut (*this).base.base.base.base,
            value,
            mode,
        );
    }

    /// Functions related to feedback vector. feedback_vector() can be used once
    /// the function has feedback vectors allocated. feedback vectors may not be
    /// available after compile when lazily allocating feedback vectors.
    #[inline]
    pub unsafe fn feedback_vector(this: *const Self) -> internal_Tagged_c3d49<FeedbackVector> {
        internal_Cast_T_SourceLocation_520_31341::<Union_Undefined_b0bf, FeedbackVector>(
            FeedbackCell::value(Self::raw_feedback_cell(this).op_arrow()),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn closure_feedback_cell_array(this: *const Self) -> internal_Tagged_c3d49<ClosureFeedbackCellArray> {
        internal_Cast_T_SourceLocation_520_31341::<Union_Undefined_b0bf, ClosureFeedbackCellArray>(
            FeedbackCell::value(Self::raw_feedback_cell(this).op_arrow()),
            SourceLocation::CurrentIfDebug(),
        )
    }

    /// Completes inobject slack tracking on initial map if it is active.
    #[inline]
    pub unsafe fn CompleteInobjectSlackTrackingIfActive(this: *mut Self, isolate: *mut Isolate) {
        if !Self::has_prototype_slot(this) {
            return;
        }
        let mut initial_map = <internal_Tagged_c3d49<Map>>::new();
        if Self::TryGetInitialMap(this, &raw mut initial_map)
            && Map::IsInobjectSlackTrackingInProgress(initial_map.op_arrow())
        {
            MapUpdater::CompleteInobjectSlackTracking(isolate, initial_map);
        }
    }

    /// Get the abstract code associated with the function, which will either be
    /// an InstructionStream object or a BytecodeArray.
    #[inline]
    pub unsafe fn abstract_code_Isolate(this: *mut Self, isolate: *mut Isolate) -> internal_Tagged_c3d49<AbstractCode> {
        if Self::ActiveTierIsIgnition(this, IsolateForSandbox::new_Isolate(isolate)) {
            internal_Cast_T_SourceLocation_520_d1ea1::<BytecodeArray, AbstractCode>(
                SharedFunctionInfo::GetBytecodeArray_Isolate(Self::shared(this).op_arrow(), isolate),
                SourceLocation::CurrentIfDebug(),
            )
        } else {
            internal_Cast_T_SourceLocation_520_d1ea1::<Code, AbstractCode>(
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
        code: internal_Tagged_c3d49<Code>,
        mode: WriteBarrierMode,
    ) {
        if Code::is_context_specialized(code.op_arrow()) {
            // We can only set context-specialized code for single-closure cells.
            if HeapObject::map(Self::raw_feedback_cell(this).op_arrow() as *const HeapObject)
                .base
                .base
                .op_ne::<1>(ReadOnlyRoots::new_Isolate_ptr(isolate).one_closure_cell_map().base.base.base)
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
        value: internal_Tagged_c3d49<Code>,
        mode: WriteBarrierMode,
        keep_tiering_request: bool,
    ) {
        let mut handle = Self::dispatch_handle(this);
        if base_op_eq_T_T_53011::<JSDispatchHandleAliasTag>(handle, kNullJSDispatchHandle) {
            handle = FeedbackCell::dispatch_handle(Self::raw_feedback_cell(this).op_arrow());
            Self::set_dispatch_handle(this, handle, mode);
        }
        if Code::is_optimized_code(value.op_arrow()) {
            // Required for being able to deoptimize this code.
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
    pub unsafe fn UpdateCode(
        this: *mut Self,
        isolate: *mut Isolate,
        code: internal_Tagged_c3d49<Code>,
        mode: WriteBarrierMode,
    ) {
        // Optimized code must go through UpdateOptimized code, which sets a
        // back-reference in the code object to the dispatch handle for
        // deoptimization.
        rt::check!(!Code::is_optimized_code(code.op_arrow()), V8_Fatal, c"!code->is_optimized_code()");
        Self::UpdateCodeImpl(this, isolate, code, mode, false);
    }

    #[inline]
    pub unsafe fn UpdateCodeKeepTieringRequests(
        this: *mut Self,
        isolate: *mut Isolate,
        code: internal_Tagged_c3d49<Code>,
        mode: WriteBarrierMode,
    ) {
        rt::check!(!Code::is_optimized_code(code.op_arrow()), V8_Fatal, c"!code->is_optimized_code()");
        Self::UpdateCodeImpl(this, isolate, code, mode, true);
    }

    /// [code]: The generated code object for this function.  Executed
    /// when the function is invoked, e.g. foo() or new foo(). See
    /// [[Call]] and [[Construct]] description in ECMA-262, section
    /// 8.6.2, page 27.
    /// Release/Acquire accessors are used when storing a newly-created
    /// optimized code object, or when reading from the background thread.
    /// Storing a builtin doesn't require release semantics because these objects
    /// are fully initialized.
    #[inline]
    pub unsafe fn code(this: *const Self, isolate: IsolateForSandbox) -> internal_Tagged_c3d49<Code> {
        JSDispatchTable::GetCode(Isolate::js_dispatch_table(Isolate::Current()), Self::dispatch_handle(this))
    }

    /// [code]: The generated code object for this function.  Executed
    /// when the function is invoked, e.g. foo() or new foo(). See
    /// [[Call]] and [[Construct]] description in ECMA-262, section
    /// 8.6.2, page 27.
    /// Release/Acquire accessors are used when storing a newly-created
    /// optimized code object, or when reading from the background thread.
    /// Storing a builtin doesn't require release semantics because these objects
    /// are fully initialized.
    #[inline]
    pub unsafe fn code_AcquireLoadTag(
        this: *const Self,
        isolate: IsolateForSandbox,
        tag: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<Code> {
        JSDispatchTable::GetCode(
            Isolate::js_dispatch_table(Isolate::Current()),
            Self::dispatch_handle_AcquireLoadTag(this, tag),
        )
    }

    /// Returns the raw content of the Code field. When reading from a background
    /// thread, the code field may still be uninitialized, in which case the field
    /// contains Smi::zero().
    #[inline]
    pub unsafe fn raw_code(this: *const Self, isolate: IsolateForSandbox) -> Tagged_Union_Smi_Code {
        let handle = Self::dispatch_handle(this);
        if base_op_eq_T_T_53011::<JSDispatchHandleAliasTag>(handle, kNullJSDispatchHandle) {
            return Tagged_Union_Smi_Code::internal_new_Tagged_Smi_674_36c61(Smi::zero());
        }
        Tagged_Union_Smi_Code::internal_new_T_674_97d97::<Code>(JSDispatchTable::GetCode(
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
        if base_op_eq_T_T_53011::<JSDispatchHandleAliasTag>(handle, kNullJSDispatchHandle) {
            return Tagged_Union_Smi_Code::internal_new_Tagged_Smi_674_36c61(Smi::zero());
        }
        Tagged_Union_Smi_Code::internal_new_T_674_97d97::<Code>(JSDispatchTable::GetCode(
            Isolate::js_dispatch_table(Isolate::Current()),
            handle,
        ))
    }

    #[inline]
    pub unsafe fn AllocateDispatchHandle(
        function: DirectHandle<Self>,
        isolate: *mut Isolate,
        parameter_count: u16,
        code: DirectHandle<Code>,
        mode: WriteBarrierMode,
    ) -> StrongAlias<JSDispatchHandleAliasTag, u32> {
        HeapObject::AllocateAndInstallJSDispatchHandle::<Self>(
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
    pub unsafe fn set_dispatch_handle(
        this: *mut Self,
        handle: StrongAlias<JSDispatchHandleAliasTag, u32>,
        mode: WriteBarrierMode,
    ) {
        JSDispatchHandleMember::Release_Store(
            &raw mut (*this).dispatch_handle_,
            &raw mut (*this).base.base.base.base,
            handle,
            mode,
        );
    }

    #[inline]
    pub unsafe fn dispatch_handle(this: *const Self) -> StrongAlias<JSDispatchHandleAliasTag, u32> {
        JSDispatchHandleMember::Relaxed_Load(&raw const (*this).dispatch_handle_)
    }

    #[inline]
    pub unsafe fn dispatch_handle_AcquireLoadTag(
        this: *const Self,
        p1: AcquireLoadTag,
    ) -> StrongAlias<JSDispatchHandleAliasTag, u32> {
        JSDispatchHandleMember::Acquire_Load(&raw const (*this).dispatch_handle_)
    }

    #[inline]
    pub unsafe fn context_AcquireLoadTag(this: *const Self, p1: AcquireLoadTag) -> internal_Tagged_c3d49<Context> {
        internal_Cast_T_SourceLocation_520_d1ea1::<Context, Context>(
            <TaggedMember<Context>>::internal_Acquire_Load_const_00ee9(&raw const (*this).context_),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn set_context_ReleaseStoreTag(
        this: *mut Self,
        value: internal_Tagged_c3d49<Context>,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Context>>::internal_Release_Store_HeapObject_ptr_T_WriteBarrierMode_5500f(
            &raw mut (*this).context_,
            &raw mut (*this).base.base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_context(this: *mut Self, value: internal_Tagged_c3d49<Context>, mode: WriteBarrierMode) {
        <TaggedMember<Context>>::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).context_,
            &raw mut (*this).base.base.base.base,
            value,
            mode,
        );
    }

    /// [shared]: The information about the function that can be shared by
    /// instances.
    /// TODO(ishell): Why relaxed read but release store?
    #[inline]
    pub unsafe fn shared(this: *const Self) -> internal_Tagged_c3d49<SharedFunctionInfo> {
        internal_Cast_T_SourceLocation_520_d1ea1::<SharedFunctionInfo, SharedFunctionInfo>(
            <TaggedMember<SharedFunctionInfo>>::internal_Relaxed_Load_const_4fbeb(
                &raw const (*this).shared_function_info_,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn shared_RelaxedLoadTag(
        this: *const Self,
        p1: RelaxedLoadTag,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo> {
        internal_Cast_T_SourceLocation_520_d1ea1::<SharedFunctionInfo, SharedFunctionInfo>(
            <TaggedMember<SharedFunctionInfo>>::internal_Relaxed_Load_const_4fbeb(
                &raw const (*this).shared_function_info_,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    /// [shared]: The information about the function that can be shared by
    /// instances.
    #[inline]
    pub unsafe fn set_shared(
        this: *mut Self,
        value: internal_Tagged_c3d49<SharedFunctionInfo>,
        mode: WriteBarrierMode,
    ) {
        // Release semantics to support acquire read in NeedsResetDueToFlushedBytecode
        <TaggedMember<SharedFunctionInfo>>::internal_Release_Store_HeapObject_ptr_T_WriteBarrierMode_5500f(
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

    /// NB: Tiering includes Optimization and Logging requests.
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
        let jdt = Isolate::js_dispatch_table(isolate);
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
        let jdt = Isolate::js_dispatch_table(isolate);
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
    ) -> __Cr_optional_15d95<u8> {
        let jdt = Isolate::js_dispatch_table(isolate);
        let mut entrypoint = JSDispatchTable::GetEntrypoint(jdt, Self::dispatch_handle(this));
        let embedded_data = EmbeddedData::FromBlob_Isolate_ptr(isolate);
        let mut builtin =
            JSFunction_GetRequestedOptimizationIfAny_Lambda::call(&JSFunction_GetRequestedOptimizationIfAny_Lambda {
                entrypoint: &raw mut entrypoint,
                embedded_data: &raw const embedded_data,
            });
        if !builtin.__Cr_to_bool_const_b2e93() {
            return __Cr_optional_15d95::<u8>::__Cr_new_7944d();
        }
        match *__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut builtin) {
            tiering_builtin::kOptimizeMaglevEager => {
                if mode == concurrency_mode::kSynchronous {
                    return __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(code_kind::MAGLEV);
                }
            }
            tiering_builtin::kStartMaglevOptimizeJob => {
                if mode == concurrency_mode::kConcurrent {
                    return __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(code_kind::MAGLEV);
                }
            }
            tiering_builtin::kOptimizeTurbofanEager => {
                if mode == concurrency_mode::kSynchronous {
                    return __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(code_kind::TURBOFAN_JS);
                }
            }
            tiering_builtin::kStartTurbofanOptimizeJob => {
                if mode == concurrency_mode::kConcurrent {
                    return __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(code_kind::TURBOFAN_JS);
                }
            }
            tiering_builtin::kMarkLazyDeoptimized
            | tiering_builtin::kMarkReoptimizeLazyDeoptimized
            | tiering_builtin::kMarkFlushed
            | tiering_builtin::kFunctionLogNextExecution => {}
            _ => {}
        }
        __Cr_optional_15d95::<u8>::__Cr_new_7944d()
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
    pub unsafe fn call(this: *const Self) -> __Cr_optional_15d95<i32> {
        if *(*this).entrypoint
            == EmbeddedData::InstructionStartOf((*this).embedded_data, builtin::StartMaglevOptimizeJob)
        {
            return __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(tiering_builtin::kStartMaglevOptimizeJob);
        }
        if *(*this).entrypoint == EmbeddedData::InstructionStartOf((*this).embedded_data, builtin::OptimizeMaglevEager)
        {
            return __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(tiering_builtin::kOptimizeMaglevEager);
        }
        if *(*this).entrypoint
            == EmbeddedData::InstructionStartOf((*this).embedded_data, builtin::StartTurbofanOptimizeJob)
        {
            return __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(tiering_builtin::kStartTurbofanOptimizeJob);
        }
        if *(*this).entrypoint
            == EmbeddedData::InstructionStartOf((*this).embedded_data, builtin::OptimizeTurbofanEager)
        {
            return __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(tiering_builtin::kOptimizeTurbofanEager);
        }
        if *(*this).entrypoint
            == EmbeddedData::InstructionStartOf((*this).embedded_data, builtin::FunctionLogNextExecution)
        {
            return __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(tiering_builtin::kFunctionLogNextExecution);
        }
        if *(*this).entrypoint
            == EmbeddedData::InstructionStartOf((*this).embedded_data, builtin::MarkReoptimizeLazyDeoptimized)
        {
            return __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(tiering_builtin::kMarkReoptimizeLazyDeoptimized);
        }
        if *(*this).entrypoint == EmbeddedData::InstructionStartOf((*this).embedded_data, builtin::MarkLazyDeoptimized)
        {
            return __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(tiering_builtin::kMarkLazyDeoptimized);
        }
        if *(*this).entrypoint == EmbeddedData::InstructionStartOf((*this).embedded_data, builtin::MarkFlushed) {
            return __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(tiering_builtin::kMarkFlushed);
        }
        __Cr_optional_15d95::<i32>::__Cr_new_fc009()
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
            Self::SetInterruptBudget(
                this,
                isolate,
                budget_modification::kReset,
                __Cr_optional_15d95::<u8>::__Cr_new_7944d(),
            );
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

    /// Functions related to closure feedback cell array that holds feedback cells
    /// used to create closures from this function. We allocate closure feedback
    /// cell arrays after compile, when we want to allocate feedback vectors
    /// lazily.
    #[inline]
    pub unsafe fn has_closure_feedback_cell_array(this: *const Self) -> bool {
        SharedFunctionInfo::is_compiled(Self::shared(this).op_arrow())
            && IsClosureFeedbackCellArray(FeedbackCell::value(Self::raw_feedback_cell(this).op_arrow()).base)
    }

    /// [context]: The context for this function.
    #[inline]
    pub unsafe fn context(this: *mut Self) -> internal_Tagged_c3d49<Context> {
        internal_Cast_T_SourceLocation_520_d1ea1::<Context, Context>(
            (*this).context_.internal_load_const_2c95f(),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn has_context(this: *const Self) -> bool {
        IsContext_Tagged_HeapObject((*this).context_.internal_load_const_2c95f().base)
    }

    #[inline]
    pub unsafe fn global_proxy(this: *mut Self) -> internal_Tagged_c3d49<JSGlobalProxy> {
        Context::global_proxy(Self::context(this).op_arrow())
    }

    #[inline]
    pub unsafe fn native_context(this: *mut Self) -> internal_Tagged_c3d49<NativeContext> {
        Context::native_context(Self::context(this).op_arrow())
    }
}

impl JSFunctionWithPrototype {
    /// The field can be in the following states:
    ///  - TheHole - function's prototype was never accessed and thus it's not
    ///      initialized yet,
    ///  - JSReceiver - function has an instance prototype but initial map was
    ///      not created yet (in this case the value is the prototype),
    ///  - Map - this is the function's initial map and the function has an
    ///      instance prototype,
    ///  - Tuple2<Map|JSReceiver, JSAny && !JSReceiver> - function has a
    ///      non-instance prototype, value1 contains initial map or instance
    ///      prototype value, value2 contains the non-instance prototype value.
    #[inline]
    pub unsafe fn prototype_or_initial_map(
        this: *const Self,
        p1: AcquireLoadTag,
    ) -> internal_Tagged_351e1<Union_JSReceiver_Map_Tuple2_TheHole> {
        internal_Cast_T_SourceLocation_520_aa431::<
            Union_JSReceiver_Map_Tuple2_TheHole,
            Union_JSReceiver_Map_Tuple2_TheHole,
        >(
            <TaggedMember<Union_JSReceiver_Map_Tuple2_TheHole>>::internal_Acquire_Load_const_f16c1(
                &raw const (*this).prototype_or_initial_map_,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    /// The field can be in the following states:
    ///  - TheHole - function's prototype was never accessed and thus it's not
    ///      initialized yet,
    ///  - JSReceiver - function has an instance prototype but initial map was
    ///      not created yet (in this case the value is the prototype),
    ///  - Map - this is the function's initial map and the function has an
    ///      instance prototype,
    ///  - Tuple2<Map|JSReceiver, JSAny && !JSReceiver> - function has a
    ///      non-instance prototype, value1 contains initial map or instance
    ///      prototype value, value2 contains the non-instance prototype value.
    #[inline]
    pub unsafe fn set_prototype_or_initial_map(
        this: *mut Self,
        value: internal_Tagged_351e1<Union_JSReceiver_Map_Tuple2_TheHole>,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union_JSReceiver_Map_Tuple2_TheHole>>::internal_Release_Store_HeapObject_ptr_T_WriteBarrierMode_3a5b3(&raw mut (*this).prototype_or_initial_map_, &raw mut (*this).base.base.base.base.base, value, mode);
    }
}

impl JSFunction {
    #[inline]
    pub unsafe fn prototype_or_initial_map(
        this: *const Self,
        tag: AcquireLoadTag,
    ) -> internal_Tagged_351e1<Union_JSReceiver_Map_Tuple2_TheHole> {
        JSFunctionWithPrototype::prototype_or_initial_map(
            Cast_569::<Self, JSFunctionWithPrototype>(this, SourceLocation::CurrentIfDebug()).op_arrow(),
            tag,
        )
    }

    #[inline]
    pub unsafe fn set_prototype_or_initial_map(
        this: *mut Self,
        value: internal_Tagged_351e1<Union_JSReceiver_Map_Tuple2_TheHole>,
        tag: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        JSFunctionWithPrototype::set_prototype_or_initial_map(
            Cast_569::<Self, JSFunctionWithPrototype>(this, SourceLocation::CurrentIfDebug()).op_arrow(),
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

/// This struct is defined outside of JSFunction class because the V8_OBJECT
/// macro enables "-Wpadded" warning (requirement for explicit padding) which
/// we don't need for this struct.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSFunction_PrototypeOrInitialMapData {
    pub instance_prototype: Tagged_JSPrototype,
    pub non_instance_prototype_tuple: internal_Tagged_c3d49<Tuple2>,
    pub non_instance_prototype: internal_Tagged_351e1<JSAny, Tagged_Object>,
    pub initial_map: internal_Tagged_c3d49<Map>,
    pub has_instance_prototype: bool,
    pub has_non_instance_prototype: bool,
    pub has_initial_map: bool,
}

impl JSFunction_PrototypeOrInitialMapData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            instance_prototype: Tagged_JSPrototype::internal_new_2bde7(),
            non_instance_prototype_tuple: <internal_Tagged_c3d49<Tuple2>>::new(),
            non_instance_prototype: internal_Tagged_351e1::<JSAny, Tagged_Object>::internal_new_1607f(),
            initial_map: <internal_Tagged_c3d49<Map>>::new(),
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
        let mut tuple = <internal_Tagged_c3d49<Tuple2>>::new();
        if TryCast_Tuple2_HeapObject_Tagged(proto_or_map, &raw mut tuple) {
            (*out).non_instance_prototype_tuple = tuple;
            (*out).has_non_instance_prototype = true;
            (*out).non_instance_prototype = internal_Cast_Tagged_Object_SourceLocation_520_4a3b5::<JSAny>(
                Tuple2::value2(tuple.op_arrow()),
                SourceLocation::CurrentIfDebug(),
            );
            proto_or_map =
                Cast_HeapObject_Object_Tagged(Tuple2::value1(tuple.op_arrow()), SourceLocation::CurrentIfDebug());
        }
        let mut initial_map = <internal_Tagged_c3d49<Map>>::new();
        if TryCast_Map_HeapObject_Tagged(proto_or_map, &raw mut initial_map) {
            (*out).instance_prototype = Map::prototype(initial_map.op_arrow());
            (*out).has_initial_map = true;
            (*out).initial_map = initial_map;
            (*out).has_instance_prototype = !IsNull_Tagged_HeapObject((*out).instance_prototype.base);
            return true;
        }
        (*out).has_instance_prototype = true;
        Tagged_JSPrototype::internal_op_assign_T_664_43cd3::<JSReceiver>(
            &raw mut (*out).instance_prototype,
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<JSReceiver>(
                proto_or_map,
                SourceLocation::CurrentIfDebug(),
            ),
        );
        true
    }

    #[inline]
    pub unsafe fn TryGetInitialMap(this: *const Self, out_initial_map: *mut internal_Tagged_c3d49<Map>) -> bool {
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

    /// The initial map for an object created by this constructor.
    #[inline]
    pub unsafe fn initial_map(this: *const Self) -> internal_Tagged_c3d49<Map> {
        let mut initial_map = <internal_Tagged_c3d49<Map>>::new();
        Self::TryGetInitialMap(this, &raw mut initial_map);
        initial_map
    }

    #[inline]
    pub unsafe fn has_initial_map(this: *const Self) -> bool {
        let mut initial_map = <internal_Tagged_c3d49<Map>>::new();
        Self::TryGetInitialMap(this, &raw mut initial_map)
    }

    /// Returns true if the function has an initialized instance prototype value
    /// (the prototype that will be set as __proto__ for instances created by this
    /// function).
    #[inline]
    pub unsafe fn has_instance_prototype(this: *const Self) -> bool {
        let mut pomd = JSFunction_PrototypeOrInitialMapData::new();
        if !Self::TryGetPrototypeOrInitialMap(this, &raw mut pomd) {
            return false;
        }
        pomd.has_instance_prototype
    }

    // Get and set the prototype property on a JSFunction. If the
    // function has an initial map the prototype is set on the initial
    // map. Otherwise, the prototype is put in the initial map field
    // until an initial map is needed. In case the prototype value is
    // not a JSReceiver, it's wrapped in a Tuple2, containing
    // <Map|JSReceiver, JSAny && !JSReceiver>, where the first value is the
    // initial map or instance prototype value, and the second one is the
    // non-instance prototype value.

    /// Returns true if the function has a prototype value set.
    #[inline]
    pub unsafe fn has_prototype(this: *const Self) -> bool {
        let mut pomd = JSFunction_PrototypeOrInitialMapData::new();
        Self::TryGetPrototypeOrInitialMap(this, &raw mut pomd)
    }

    /// Returns true if this function's kind guarantees that it has a
    /// non-configurable "prototype" property.
    #[inline]
    pub unsafe fn has_prototype_property(this: *const Self) -> bool {
        (Self::has_prototype_slot(this)
            && Map::is_constructor(HeapObject::map(&raw const (*this).base.base.base.base).op_arrow()))
            || IsGeneratorFunction(SharedFunctionInfo::kind(Self::shared(this).op_arrow()))
    }

    /// Returns true if accessing function's "prototype" property requires a
    /// property lookup (i.e. the function kind does not guarantee that it has
    /// a non-configurable "prototype" property).
    #[inline]
    pub unsafe fn PrototypeRequiresRuntimeLookup(this: *const Self) -> bool {
        if !Self::has_prototype_property(this) {
            return true;
        }
        let proto_or_map =
            Tagged_Object::new_TaggedImpl_1_usize(Self::prototype_or_initial_map(this, kAcquireLoad).base.base);
        IsTuple2(proto_or_map)
    }

    /// Returns instance prototype object based on function's kind which should
    /// be used when function is in non-instance prototype mode.
    /// See https://tc39.es/ecma262/#sec-ordinarycreatefromconstructor and
    /// https://tc39.es/ecma262/#sec-getprototypefromconstructor.
    #[inline]
    pub unsafe fn GetIntrinsicDefaultProto(this: *const Self) -> internal_Tagged_c3d49<JSReceiver> {
        let kind = SharedFunctionInfo::kind(Self::shared(this).op_arrow());
        let native_context = Context::native_context(Self::context_AcquireLoadTag(this, kAcquireLoad).op_arrow());
        <internal_Tagged_c3d49<JSReceiver>>::internal_new_T_768_2b277::<JSObject>(if IsGeneratorFunction(kind) {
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
    pub unsafe fn instance_prototype(this: *const Self) -> internal_Tagged_c3d49<JSReceiver> {
        let mut pomd = JSFunction_PrototypeOrInitialMapData::new();
        Self::TryGetPrototypeOrInitialMap(this, &raw mut pomd);
        // By the time of this query, the instance prototype must already be fully
        // set (initial map's prototype might be temporarily set to Null during
        // bootstrapping and creation of builtins prototypes).
        internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<JSReceiver, Null>, JSReceiver>(
            pomd.instance_prototype,
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn prototype(this: *const Self) -> internal_Tagged_351e1<JSAny, Tagged_Object> {
        let mut pomd = JSFunction_PrototypeOrInitialMapData::new();
        Self::TryGetPrototypeOrInitialMap(this, &raw mut pomd);
        if pomd.has_non_instance_prototype {
            return pomd.non_instance_prototype;
        }
        internal_Tagged_351e1::<JSAny, Tagged_Object>::internal_new_T_674_b1c67::<internal_Union_e13b5<JSReceiver, Null>>(
            pomd.instance_prototype,
        )
    }

    /// Returns if this function has been compiled to native code yet.
    #[inline]
    pub unsafe fn is_compiled(this: *const Self, isolate: IsolateForSandbox) -> bool {
        !base_op_eq_T_T_53011::<JSDispatchHandleAliasTag>(
            Self::dispatch_handle_AcquireLoadTag(this, kAcquireLoad),
            kNullJSDispatchHandle,
        ) && Code::builtin_id(Self::code_AcquireLoadTag(this, isolate, kAcquireLoad).op_arrow()) != builtin::CompileLazy
            && SharedFunctionInfo::is_compiled(Self::shared(this).op_arrow())
    }

    /// Resets function to clear compiled data after bytecode has been flushed.
    #[inline]
    pub unsafe fn NeedsResetDueToFlushedBytecode(this: *mut Self, isolate: *mut Isolate) -> bool {
        // The function is only used sequentially. Concurrent cases need to take care
        // of loading the fields themselves.
        let sfi = internal_Cast_T_SourceLocation_520_d1ea1::<SharedFunctionInfo, SharedFunctionInfo>(
            Self::shared(this),
            SourceLocation::CurrentIfDebug(),
        );
        let code = internal_TrustedCast_T_SourceLocation_390_44d53::<Code, Code>(
            Self::raw_code(this, IsolateForSandbox::new_Isolate(isolate)),
            SourceLocation::CurrentIfDebug(),
        );
        Self::NeedsResetDueToFlushedBytecode_Tagged_SharedFunctionInfo(this, isolate, sfi, code)
    }

    #[inline]
    pub unsafe fn NeedsResetDueToFlushedBytecode_Tagged_SharedFunctionInfo(
        this: *mut Self,
        isolate: *mut Isolate,
        sfi: internal_Tagged_c3d49<SharedFunctionInfo>,
        code: internal_Tagged_c3d49<Code>,
    ) -> bool {
        // With leaptiering we can have CompileLazy as the code object but
        // still an optimization trampoline installed.
        !SharedFunctionInfo::is_compiled(sfi.op_arrow())
            && (Code::builtin_id(code.op_arrow()) != builtin::CompileLazy
                || Self::IsOptimizationRequested(this, isolate))
    }

    /// Returns if the closure's code field has to be updated because it has
    /// stale baseline code.
    #[inline]
    pub unsafe fn NeedsResetDueToFlushedBaselineCode(this: *mut Self, isolate: IsolateForSandbox) -> bool {
        Code::kind(Self::code(this, isolate).op_arrow()) == code_kind::BASELINE
            && !SharedFunctionInfo::HasBaselineCode(Self::shared(this).op_arrow())
    }

    #[inline]
    pub unsafe fn ResetIfCodeFlushed(
        this: *mut Self,
        isolate: *mut Isolate,
        gc_notify_updated_slot: *mut __Cr_optional_695cf<
            __Cr_function_fn_667c0,
            __Cr___optional_move_base_function_fn_0_1039c,
        >,
    ) {
        let kBytecodeCanFlush = (*v8_flags.p()).flush_bytecode.to_bool() || (*v8_flags.p()).stress_snapshot.to_bool();
        let kBaselineCodeCanFlush =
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
                Builtins::code_handle(Isolate::builtins(isolate), builtin::CompileLazy).internal_op_deref_const_a21ff(),
                SKIP_WRITE_BARRIER,
            );
            {
                rt::temp!(t_1, __Cr_optional_695cf<__Cr_function_fn_667c0, __Cr___optional_move_base_function_fn_0_1039c>);
                FeedbackCell::reset_feedback_vector(Self::raw_feedback_cell(this).op_arrow(), {
                    __Cr_optional_695cf::<__Cr_function_fn_667c0, __Cr___optional_move_base_function_fn_0_1039c>::__Cr_ctor_optional_function_fn_ref_50c20(t_1.p(), gc_notify_updated_slot);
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
                Builtins::code_handle(Isolate::builtins(isolate), builtin::InterpreterEntryTrampoline)
                    .internal_op_deref_const_a21ff(),
                SKIP_WRITE_BARRIER,
            );
        }
    }

    // Has to be the last include (doesn't have include guards):

    /// Returns the set of code kinds of compilation artifacts (bytecode,
    /// generated code) attached to this JSFunction.
    /// Note that attached code objects that are marked_for_deoptimization are not
    /// included in this set.
    /// TODO(jgruber): Currently at most one code kind can be attached. Consider
    /// adding a NOT_COMPILED kind and changing this function to simply return the
    /// kind if this becomes more convenient in the future.
    pub unsafe fn GetAttachedCodeKinds(this: *const Self, isolate: IsolateForSandbox) -> Flags<i32> {
        let kind = Code::kind(Self::code(this, isolate).op_arrow());
        if !CodeKindIsJSFunction(kind) {
            return <Flags<i32>>::base_new_c6769();
        }
        if CodeKindIsOptimizedJSFunction(kind) && Code::marked_for_deoptimization(Self::code(this, isolate).op_arrow())
        {
            return <Flags<i32>>::base_new_c6769();
        }
        <Flags<i32>>::base_new_T_a7beb(CodeKindToCodeKindFlag(kind))
    }

    /// Returns the set of code kinds of compilation artifacts (bytecode,
    /// generated code) attached to this JSFunction.
    /// Note that attached code objects that are marked_for_deoptimization are not
    /// included in this set.
    /// Also considers locations outside of this JSFunction. For example the
    /// optimized code cache slot in the feedback vector, and the shared function
    /// info.
    pub unsafe fn GetAvailableCodeKinds(this: *const Self, isolate: IsolateForSandbox) -> Flags<i32> {
        let mut result = Self::GetAttachedCodeKinds(this, isolate);
        if base_op_and_T_T_10d27(result, code_kind_flag::INTERPRETED_FUNCTION).to_i32() == 0 {
            // The SharedFunctionInfo could have attached bytecode.
            if SharedFunctionInfo::HasBytecodeArray(Self::shared(this).op_arrow()) {
                <Flags<i32>>::base_op_or_assign_T_4c4fb(&raw mut result, code_kind_flag::INTERPRETED_FUNCTION);
            }
        }
        if base_op_and_T_T_10d27(result, code_kind_flag::BASELINE).to_i32() == 0 {
            // The SharedFunctionInfo could have attached baseline code.
            if SharedFunctionInfo::HasBaselineCode(Self::shared(this).op_arrow()) {
                <Flags<i32>>::base_op_or_assign_T_4c4fb(&raw mut result, code_kind_flag::BASELINE);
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
            rt::va!(CodeKindToString(*__Cr_optional_15d95::<u8>::__Cr_value_35947(&mut Self::GetActiveTier(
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
                if value.base.IsCleared::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
                    PrintF(c" .".as_ptr(), rt::va!());
                } else {
                    let code = CodeWrapper::code(
                        internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<CodeWrapper>(
                            value
                                .base
                                .GetHeapObjectAssumeWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(),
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
            i += 1;
        }
        PrintF(c"]\n".as_ptr(), rt::va!());
    }

    pub unsafe fn HasAttachedOptimizedCode(this: *const Self, isolate: IsolateForSandbox) -> bool {
        let result = Self::GetAttachedCodeKinds(this, isolate);
        base_op_and_T_T_701e5(result, kOptimizedJSFunctionCodeKindsMask).to_i32() != 0
    }

    // The predicates for querying code kinds related to this function have
    // specific terminology:
    //
    // - Attached: all code kinds that are directly attached to this JSFunction
    //   object.
    // - Available: all code kinds that are either attached or available through
    //   indirect means such as the feedback vector's optimized code cache.
    // - Active: the single code kind that would be executed if this function
    //   were called in its current state. Note that there may not be an active
    //   code kind if the function is not compiled. Also, asm/wasm functions are
    //   currently not supported.
    //
    // Note: code objects that are marked_for_deoptimization are not part of the
    // attached/available/active sets. This is because the JSFunction might have
    // been already deoptimized but its code() still needs to be unlinked, which
    // will happen on its next activation.

    pub unsafe fn HasAvailableHigherTierCodeThan(
        this: *const Self,
        isolate: IsolateForSandbox,
        kind: CodeKind,
    ) -> bool {
        Self::HasAvailableHigherTierCodeThanWithFilter(this, isolate, kind, kJSFunctionCodeKindsMask)
    }

    /// As above but only considers available code kinds passing the filter mask.
    pub unsafe fn HasAvailableHigherTierCodeThanWithFilter(
        this: *const Self,
        isolate: IsolateForSandbox,
        kind: CodeKind,
        filter_mask: Flags<i32>,
    ) -> bool {
        let kind_as_int_flag = CodeKindToCodeKindFlag(kind);
        // Smear right - any higher present bit means we have a higher tier available.
        let mask = kind_as_int_flag | kind_as_int_flag.wrapping_sub(1);
        let masked_available_kinds = base_op_and_T_T_701e5(Self::GetAvailableCodeKinds(this, isolate), filter_mask);
        base_op_and_T_T_701e5(masked_available_kinds, <Flags<i32>>::base_new_T_8f479(!mask)).to_i32() != 0
    }

    pub unsafe fn HasAvailableOptimizedCode(this: *const Self, isolate: IsolateForSandbox) -> bool {
        let result = Self::GetAvailableCodeKinds(this, isolate);
        base_op_and_T_T_701e5(result, kOptimizedJSFunctionCodeKindsMask).to_i32() != 0
    }

    pub unsafe fn HasAttachedCodeKind(this: *const Self, isolate: IsolateForSandbox, kind: CodeKind) -> bool {
        let result = Self::GetAttachedCodeKinds(this, isolate);
        base_op_and_T_T_10d27(result, CodeKindToCodeKindFlag(kind)).to_i32() != 0
    }

    pub unsafe fn HasAvailableCodeKind(this: *const Self, isolate: IsolateForSandbox, kind: CodeKind) -> bool {
        let result = Self::GetAvailableCodeKinds(this, isolate);
        base_op_and_T_T_10d27(result, CodeKindToCodeKindFlag(kind)).to_i32() != 0
    }
}

/// Returns false if no highest tier exists (i.e. the function is not compiled),
/// otherwise returns true and sets highest_tier.
pub unsafe fn HighestTierOf(kinds: Flags<i32>, highest_tier: *mut CodeKind) -> bool {
    // Higher tiers > lower tiers.
    const { assert!(code_kind::TURBOFAN_JS > code_kind::INTERPRETED_FUNCTION) };
    if kinds.to_i32() == 0 {
        return false;
    }
    let highest_tier_log2 = 31u32.wrapping_sub(CountLeadingZeros_u32_32(kinds.to_i32() as u32)) as i32;
    *highest_tier = highest_tier_log2 as CodeKind;
    true
}

impl JSFunction {
    pub unsafe fn GetActiveTier(this: *const Self, isolate: IsolateForSandbox) -> __Cr_optional_15d95<u8> {
        let mut highest_tier: CodeKind = 0;
        if !HighestTierOf(Self::GetAvailableCodeKinds(this, isolate), &raw mut highest_tier) {
            return __Cr_optional_15d95::<u8>::__Cr_new_7944d();
        }
        __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(highest_tier)
    }

    pub unsafe fn ActiveTierIsIgnition(this: *const Self, isolate: IsolateForSandbox) -> bool {
        __Cr_op_eq_T_T_206_ee55d(&Self::GetActiveTier(this, isolate), &code_kind::INTERPRETED_FUNCTION)
    }

    pub unsafe fn ActiveTierIsBaseline(this: *const Self, isolate: IsolateForSandbox) -> bool {
        __Cr_op_eq_T_T_206_ee55d(&Self::GetActiveTier(this, isolate), &code_kind::BASELINE)
    }

    pub unsafe fn ActiveTierIsMaglev(this: *const Self, isolate: IsolateForSandbox) -> bool {
        __Cr_op_eq_T_T_206_ee55d(&Self::GetActiveTier(this, isolate), &code_kind::MAGLEV)
    }

    pub unsafe fn ActiveTierIsTurbofan(this: *const Self, isolate: IsolateForSandbox) -> bool {
        __Cr_op_eq_T_T_206_ee55d(&Self::GetActiveTier(this, isolate), &code_kind::TURBOFAN_JS)
    }

    /// Similar to SharedFunctionInfo::CanDiscardCompiled. Returns true, if the
    /// attached code can be recreated at a later point by replacing it with
    /// CompileLazy.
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
        base_op_and_T_T_701e5(result, kJSFunctionCodeKindsMask).to_i32() != 0
    }

    pub unsafe fn GetFunctionPrototype(isolate: *mut Isolate, function: DirectHandle<Self>) -> DirectHandle<Object> {
        if !Self::has_prototype(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            // Disable temporary object tracking when lazily allocating .prototype for
            // permanent functions. This prevents new permanent objects from being
            // confused with dead temporary objects that left behind stale ranges.
            let mut no_temp_tracking = __Cr_optional_695cf::<
                DisableTemporaryObjectTracking,
                __optional_move_base_DisableTemporaryObjectTracking_0,
            >::__Cr_new_5e35f();
            let _no_temp_tracking = rt::guard(&raw mut no_temp_tracking);
            if !Debug::IsTemporaryObject(
                Isolate::debug(isolate),
                DirectHandle::<HeapObject>::new_T_669::<Self>(function),
            ) {
                __Cr_optional_695cf::<
                    DisableTemporaryObjectTracking,
                    __optional_move_base_DisableTemporaryObjectTracking_0,
                >::__Cr_emplace_Debug_ptr_0_Debug_ptr_ref_467_fb9ee(
                    &raw mut no_temp_tracking,
                    &mut Isolate::debug(isolate),
                );
            }
            let proto = Factory::NewFunctionPrototype(Isolate::factory(isolate), function);
            Self::SetPrototype(isolate, function, DirectHandle::<Object>::new_T_669::<JSObject>(proto));
        }
        DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            Self::prototype(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
            isolate,
        )
    }

    // Tiering up a function happens as follows:
    // 1. RequestOptimization is called
    //    -> From now on `IsOptimizationRequested` and also
    //    `IsTieringRequestedOrInProgress` return true.
    // 2. On the next function invocation the optimization is triggered. While the
    //    optimization progresses in the background both
    //    `IsTieringRequestedOrInProgress` and `tiering_in_progress` return
    //    true. It also means the optimization is no longer requested (i.e.,
    //    `IsOptimizationRequested` returns false).
    // 3. Once the compilation job is finalized the functions code is installed
    //    via `UpdateCode` and any remaining flags cleared by
    //    `ResetTieringRequests`.
    // NB: Osr tiering state is tracked separately from these.

    /// Mark this function for optimization. The function will be recompiled
    /// the next time it is executed.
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
        let jdt = Isolate::js_dispatch_table(isolate);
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

    /// Sets the interrupt budget based on whether the function has a feedback
    /// vector and any optimized code.
    pub unsafe fn SetInterruptBudget(
        this: *mut Self,
        isolate: *mut Isolate,
        kind: BudgetModification,
        override_active_tier: __Cr_optional_15d95<u8>,
    ) {
        let current = FeedbackCell::interrupt_budget(Self::raw_feedback_cell(this).op_arrow());
        let mut new_budget = TieringManager::InterruptBudgetFor(
            isolate,
            <internal_Tagged_c3d49<Self>>::new_T(this),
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
    /// https://tc39.es/proposal-shadowrealm/#sec-copynameandlength
    pub unsafe fn CopyNameAndLength(
        isolate: *mut Isolate,
        function: DirectHandle<Self>,
        target: DirectHandle<JSReceiver>,
        prefix: DirectHandle<String_>,
        arg_count: i32,
    ) -> Maybe<bool> {
        // Setup the "length" property based on the "length" of the {target}.
        // If the targets length is the default JSFunction accessor, we can keep the
        // accessor that's installed by default on the
        // JSBoundFunction/JSWrappedFunction. It lazily computes the value from the
        // underlying internal length.
        let function_length_accessor = DirectHandle::<AccessorInfo>::internal_new_T_674_f08ef(
            Factory::function_length_accessor(Isolate::factory(isolate)),
        );
        rt::local!(length_lookup, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8d631(
            length_lookup,
            isolate,
            DirectHandle::<JSAny>::new_T_669::<JSReceiver>(target),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_length_string_e82f3(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            DirectHandle::<JSAny>::new_T_669::<JSReceiver>(target),
            LookupIterator::OWN,
        );
        if !IsJSFunction_Tagged_HeapObject(target.internal_op_deref_const_6bcd5().base)
            || LookupIterator::state(length_lookup) != LookupIterator::ACCESSOR
            || !LookupIterator::GetAccessors(length_lookup)
                .is_identical_to_711::<AccessorInfo>(function_length_accessor)
        {
            let mut length = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base),
                isolate,
            );
            let attributes = JSReceiver::GetPropertyAttributes(length_lookup);
            if attributes.v8_IsNothing_const_179c1() {
                return v8_Nothing_135_9b137();
            }
            if Maybe::<u32>::v8_FromJust_const_fc48b(&raw const attributes) != ABSENT {
                let mut target_length = DirectHandle::<Object>::new();
                if !Object::GetProperty(length_lookup, false).internal_To_T_const_85_50569(&raw mut target_length) {
                    return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
                }
                if IsNumber(target_length.internal_op_deref_const_1a7e3()) {
                    length = DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumber::<0>(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            rt::max(
                                0.0f64,
                                DoubleToInteger(Object::NumberValue_Tagged_Object(
                                    target_length.internal_op_deref_const_1a7e3(),
                                )) - arg_count as f64,
                            ),
                        ),
                    );
                }
            }
            rt::local!(it, LookupIterator);
            LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8d631(
                it,
                isolate,
                DirectHandle::<JSAny>::new_T_669::<Self>(function),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_length_string_e82f3(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                DirectHandle::<JSAny>::new_T_669::<Self>(function),
                LookupIterator::DEFAULT,
            );
            if JSObject::DefineOwnPropertyIgnoreAttributes_Object_DirectHandle(
                it,
                length,
                LookupIterator::property_attributes(it),
                JSObject::DONT_FORCE_FIELD,
                enforce_define_semantics::kSet,
            )
            .IsEmpty()
            {
                return v8_Nothing_135_9b137();
            }
        }
        // Setup the "name" property based on the "name" of the {target}.
        // If the target's name is the default JSFunction accessor, we can keep the
        // accessor that's installed by default on the
        // JSBoundFunction/JSWrappedFunction. It lazily computes the value from the
        // underlying internal name.
        let function_name_accessor = DirectHandle::<AccessorInfo>::internal_new_T_674_f08ef(
            Factory::function_name_accessor(Isolate::factory(isolate)),
        );
        rt::local!(name_lookup, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8d631(
            name_lookup,
            isolate,
            DirectHandle::<JSAny>::new_T_669::<JSReceiver>(target),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_name_string_1aaa9(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            DirectHandle::<JSAny>::new_T_669::<JSReceiver>(target),
            LookupIterator::DEFAULT,
        );
        if !IsJSFunction_Tagged_HeapObject(target.internal_op_deref_const_6bcd5().base)
            || LookupIterator::state(name_lookup) != LookupIterator::ACCESSOR
            || !LookupIterator::GetAccessors(name_lookup).is_identical_to_711::<AccessorInfo>(function_name_accessor)
            || (LookupIterator::IsFound(name_lookup) && !LookupIterator::HolderIsReceiver(name_lookup))
        {
            let mut target_name = DirectHandle::<Object>::new();
            if !Object::GetProperty(name_lookup, false).internal_To_T_const_85_50569(&raw mut target_name) {
                return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
            }
            let mut name = DirectHandle::<String_>::new();
            if IsString(target_name.internal_op_deref_const_1a7e3()) {
                if !Name::ToFunctionName(
                    isolate,
                    DirectHandle::<Name>::new_T_669::<String_>(internal_Cast_T_SourceLocation_520_cef79::<
                        Object,
                        String_,
                    >(
                        target_name, SourceLocation::CurrentIfDebug()
                    )),
                )
                .internal_To_T_const_289_0bbc7(&raw mut name)
                {
                    return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
                }
                if !prefix.is_null() {
                    if !FactoryBase::<Factory>::internal_NewConsString_DirectHandle_DirectHandle_String__DirectHandle_String__Alloc_b479e(Isolate::factory(isolate) as *mut FactoryBase<Factory>, prefix, name, allocation_type::kYoung).internal_To_T_const_289_0bbc7(&raw mut name) {
                        return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
                    }
                }
            } else if prefix.is_null() {
                name = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_empty_string_2ea47(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            } else {
                name = prefix;
            }
            rt::local!(it, LookupIterator);
            LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
                it,
                isolate,
                DirectHandle::<JSAny>::new_T_669::<Self>(function),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_name_string_1aaa9(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                LookupIterator::DEFAULT,
            );
            if JSObject::DefineOwnPropertyIgnoreAttributes_String__DirectHandle(
                it,
                name,
                LookupIterator::property_attributes(it),
                JSObject::DONT_FORCE_FIELD,
                enforce_define_semantics::kSet,
            )
            .IsEmpty()
            {
                return v8_Nothing_135_9b137();
            }
        }
        v8_Just_T_148_b0ff5::<bool>(true)
    }
}

impl JSBoundFunction {
    pub unsafe fn GetName(isolate: *mut Isolate, mut function: DirectHandle<Self>) -> MaybeHandle<String_> {
        let prefix = Handle::<String_>::new_T_172::<InternalizedString>(
            FactoryBase::<Factory>::internal_bound__string_5dccb(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
        let mut target_name = prefix;
        let factory = Isolate::factory(isolate);
        // Concatenate the "bound " up to the last non-bound target.
        while IsJSBoundFunction_Tagged_HeapObject(
            Self::bound_target_function(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
        ) {
            if !FactoryBase::<Factory>::internal_NewConsString_Handle_Handle_String__Handle_String__AllocationType_81_5233d(factory as *mut FactoryBase<Factory>, prefix, target_name, allocation_type::kYoung).internal_To_T_const_80_722a3(&raw mut target_name) {
                return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
            }
            function = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Self>(
                internal_Cast_T_SourceLocation_520_31341::<JSCallable, Self>(
                    Self::bound_target_function(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
        }
        if IsJSWrappedFunction_Tagged_HeapObject(
            Self::bound_target_function(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
        ) {
            let target = DirectHandle::<JSWrappedFunction>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_T_SourceLocation_520_31341::<JSCallable, JSWrappedFunction>(
                    Self::bound_target_function(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            let mut name = Handle::<String_>::new();
            if !JSWrappedFunction::GetName(isolate, target).internal_To_T_const_80_722a3(&raw mut name) {
                return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
            }
            return FactoryBase::<Factory>::internal_NewConsString_Handle_Handle_String__Handle_String__AllocationType_81_5233d(factory as *mut FactoryBase<Factory>, target_name, name, allocation_type::kYoung);
        }
        if IsJSFunction_Tagged_HeapObject(
            Self::bound_target_function(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
        ) {
            let target = DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_T_SourceLocation_520_31341::<JSCallable, JSFunction>(
                    Self::bound_target_function(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            let mut name = JSFunction::GetName(isolate, target);
            return FactoryBase::<Factory>::internal_NewConsString_Handle_Handle_String__Handle_String__AllocationType_81_5233d(factory as *mut FactoryBase<Factory>, target_name, name, allocation_type::kYoung);
        }
        // This will omit the proper target name for bound JSProxies.
        MaybeHandle::<String_>::new_T_39::<String_>(target_name)
    }

    pub unsafe fn GetLength(isolate: *mut Isolate, mut function: DirectHandle<Self>) -> Maybe<u32> {
        let mut nof_bound_arguments =
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                Self::bound_arguments(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow()
                    as *const FixedArrayBase,
            ));
        while IsJSBoundFunction_Tagged_HeapObject(
            Self::bound_target_function(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
        ) {
            function = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Self>(
                internal_Cast_T_SourceLocation_520_31341::<JSCallable, Self>(
                    Self::bound_target_function(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            // Make sure we never overflow {nof_bound_arguments}, the number of
            // arguments of a function is strictly limited by the max length of an
            // JSAarray, Smi::kMaxValue is thus a reasonably good overestimate.
            let mut length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                Self::bound_arguments(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow()
                    as *const FixedArrayBase,
            ));
            if (Smi::kMaxValue as u32).wrapping_sub(nof_bound_arguments) > length {
                nof_bound_arguments = nof_bound_arguments.wrapping_add(length);
            } else {
                nof_bound_arguments = Smi::kMaxValue as u32;
            }
        }
        if IsJSWrappedFunction_Tagged_HeapObject(
            Self::bound_target_function(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
        ) {
            let target = DirectHandle::<JSWrappedFunction>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_T_SourceLocation_520_31341::<JSCallable, JSWrappedFunction>(
                    Self::bound_target_function(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            let mut target_length: u32 = 0;
            if !Maybe::<u32>::v8_To_T_const_78c1d(
                &JSWrappedFunction::GetLength(isolate, target),
                &raw mut target_length,
            ) {
                return Maybe::<u32>::v8_new_NullMaybeType_63471(kNullMaybe);
            }
            let mut length: u32 = 0;
            if target_length > nof_bound_arguments {
                length = target_length.wrapping_sub(nof_bound_arguments);
            }
            return v8_Just_T_140_d378b::<u32>(length);
        }
        // All non JSFunction targets get a direct property and don't use this
        // accessor.
        let target = DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_31341::<JSCallable, JSFunction>(
                Self::bound_target_function(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let mut target_length = JSFunction::length(target.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let mut length: u32 = 0;
        if target_length > nof_bound_arguments {
            length = target_length.wrapping_sub(nof_bound_arguments);
        }
        v8_Just_T_140_d378b::<u32>(length)
    }

    /// The bound function's string representation implemented according
    /// to ES6 section 19.2.3.5 Function.prototype.toString ( ).
    pub unsafe fn ToString(isolate: *mut Isolate, function: DirectHandle<Self>) -> DirectHandle<String_> {
        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_function_native_code_string_4ef1a(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        )
    }
}

impl JSWrappedFunction {
    pub unsafe fn GetName(isolate: *mut Isolate, function: DirectHandle<Self>) -> MaybeHandle<String_> {
        let mut stack_check = StackLimitCheck::new(isolate);
        if StackLimitCheck::InterruptRequested(&raw mut stack_check, stack_guard_interrupt_level::kAnyEffect)
            && StackLimitCheck::HandleStackOverflowAndTerminationRequest(&raw mut stack_check)
        {
            return MaybeHandle::<String_>::new();
        }
        let factory = Isolate::factory(isolate);
        let target_name = Handle::<String_>::new_T_172::<InternalizedString>(
            FactoryBase::<Factory>::internal_empty_string_2ea47(factory as *mut FactoryBase<Factory>),
        );
        let target = DirectHandle::<JSReceiver>::internal_new_T_Isolate_ptr_439a9(
            <internal_Tagged_c3d49<JSReceiver>>::internal_new_T_768_847ed::<JSCallable>(Self::wrapped_target_function(
                function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            )),
            isolate,
        );
        if IsJSBoundFunction_Tagged_HeapObject(target.internal_op_deref_const_6bcd5().base) {
            return JSBoundFunction::GetName(
                isolate,
                internal_direct_handle_T_Isolate_ptr_140_6c2a3::<JSBoundFunction>(
                    internal_Cast_T_SourceLocation_520_31341::<JSCallable, JSBoundFunction>(
                        Self::wrapped_target_function(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                ),
            );
        } else if IsJSFunction_Tagged_HeapObject(target.internal_op_deref_const_6bcd5().base) {
            return MaybeHandle::<String_>::new_T_39::<String_>(JSFunction::GetName(
                isolate,
                internal_direct_handle_T_Isolate_ptr_140_6c2a3::<JSFunction>(
                    internal_Cast_T_SourceLocation_520_31341::<JSCallable, JSFunction>(
                        Self::wrapped_target_function(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                ),
            ));
        }
        // This will omit the proper target name for bound JSProxies.
        MaybeHandle::<String_>::new_T_39::<String_>(target_name)
    }

    pub unsafe fn GetLength(isolate: *mut Isolate, function: DirectHandle<Self>) -> Maybe<u32> {
        let mut stack_check = StackLimitCheck::new(isolate);
        if StackLimitCheck::InterruptRequested(&raw mut stack_check, stack_guard_interrupt_level::kAnyEffect)
            && StackLimitCheck::HandleStackOverflowAndTerminationRequest(&raw mut stack_check)
        {
            return v8_Nothing_135_f3b17();
        }
        let target = DirectHandle::<JSReceiver>::internal_new_T_Isolate_ptr_439a9(
            <internal_Tagged_c3d49<JSReceiver>>::internal_new_T_768_847ed::<JSCallable>(Self::wrapped_target_function(
                function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            )),
            isolate,
        );
        if IsJSBoundFunction_Tagged_HeapObject(target.internal_op_deref_const_6bcd5().base) {
            return JSBoundFunction::GetLength(
                isolate,
                internal_direct_handle_T_Isolate_ptr_140_6c2a3::<JSBoundFunction>(
                    internal_Cast_T_SourceLocation_520_31341::<JSCallable, JSBoundFunction>(
                        Self::wrapped_target_function(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                ),
            );
        }
        // All non JSFunction targets get a direct property and don't use this
        // accessor.
        v8_Just_T_148_b0ff5::<u32>(JSFunction::length(
            internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSFunction>(
                target,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow()
            .internal_op_arrow_const_e867b()
            .op_arrow(),
        ))
    }

    /// The wrapped function's string representation implemented according
    /// to ES6 section 19.2.3.5 Function.prototype.toString ( ).
    pub unsafe fn ToString(isolate: *mut Isolate, function: DirectHandle<Self>) -> DirectHandle<String_> {
        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_function_native_code_string_4ef1a(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        )
    }

    /// https://tc39.es/proposal-shadowrealm/#sec-wrappedfunctioncreate
    pub unsafe fn Create(
        isolate: *mut Isolate,
        creation_context: DirectHandle<NativeContext>,
        mut value: DirectHandle<JSReceiver>,
    ) -> MaybeDirectHandle<Object> {
        // The value must be a callable according to the specification.
        // The intermediate wrapped functions are not user-visible. And calling a
        // wrapped function won't cause a side effect in the creation realm.
        // Unwrap here to avoid nested unwrapping at the call site.
        if IsJSWrappedFunction_Tagged_HeapObject(value.internal_op_deref_const_6bcd5().base) {
            let target_wrapped =
                internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, Self>(value, SourceLocation::CurrentIfDebug());
            value =
                DirectHandle::<JSReceiver>::new_T_669::<JSCallable>(internal_direct_handle_T_Isolate_ptr_140_b792d::<
                    JSCallable,
                >(
                    Self::wrapped_target_function(target_wrapped.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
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
            DirectHandle::<Object>::new_T_669::<JSReceiver>(value),
        );
        // 7. Let result be CopyNameAndLength(wrapped, Target, "wrapped").
        let is_abrupt = JSFunctionOrBoundFunctionOrWrappedFunction::CopyNameAndLength(
            isolate,
            DirectHandle::<JSFunctionOrBoundFunctionOrWrappedFunction>::new_T_669::<Self>(wrapped),
            value,
            DirectHandle::<String_>::new(),
            0,
        );
        // 8. If result is an Abrupt Completion, throw a TypeError exception.
        if is_abrupt.v8_IsNothing_const_179c1() {
            if Isolate::is_execution_terminating(isolate) {
                return MaybeDirectHandle::<Object>::new();
            }
            let exception = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(Isolate::exception(isolate), isolate);
            Isolate::clear_exception(isolate);
            // The TypeError thrown is created with creation Realm's TypeError
            // constructor instead of the executing Realm's.
            let type_error_function = DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
                Context::type_error_function(
                    creation_context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context
                ),
                isolate,
            );
            let string = Object::NoSideEffectsToString(isolate, exception);
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewError_DirectHandle_JSFunction_MessageTemplate_T_1052::<String_>(
                        Isolate::factory(isolate),
                        type_error_function,
                        message_template::kCannotWrap,
                        string,
                    )
                    .internal_op_deref_const_6bcd5()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        // 9. Return wrapped.
        MaybeDirectHandle::<Object>::new_T_259::<Self>(wrapped)
    }
}

impl JSFunction {
    pub unsafe fn GetName(isolate: *mut Isolate, function: DirectHandle<Self>) -> Handle<String_> {
        if SharedFunctionInfo::name_should_print_as_anonymous(
            Self::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        ) {
            return Handle::<String_>::new_T_172::<InternalizedString>(
                FactoryBase::<Factory>::internal_anonymous_string_3dda5(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        internal_handle_T_Isolate_ptr_72_3c72b::<String_>(
            SharedFunctionInfo::Name(
                Self::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            ),
            isolate,
        )
    }

    pub unsafe fn EnsureClosureFeedbackCellArray(isolate: *mut Isolate, function: DirectHandle<Self>) {
        let shared = DirectHandle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_439a9(
            Self::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        let has_closure_feedback_cell_array =
            Self::has_closure_feedback_cell_array(function.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                || Self::has_feedback_vector(function.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        if has_closure_feedback_cell_array {
            return;
        }
        // Many closure cell is used as a way to specify that there is no
        // feedback cell for this function and a new feedback cell has to be
        // allocated for this function. For ex: for eval functions, we have to create
        // a feedback cell and cache it along with the code. It is safe to use
        // many_closure_cell to indicate this because in regular cases, it should
        // already have a feedback_vector / feedback cell array allocated.
        let allocate_new_feedback_cell =
            Self::raw_feedback_cell(function.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                .base
                .base
                .op_eq::<1>(
                    FactoryBase::<Factory>::internal_many_closures_cell_60126(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                );
        let feedback_cell_array = ClosureFeedbackCellArray::New(isolate, shared, allocation_type::kYoung);
        if allocate_new_feedback_cell {
            let feedback_cell = Factory::NewOneClosureCell(Isolate::factory(isolate), feedback_cell_array);
            // This is a rare case where we copy the dispatch entry from a JSFunction
            // to its FeedbackCell instead of the other way around.
            // TODO(42204201): investigate whether this can be avoided so that we only
            // ever copy a dispatch handle from a FeedbackCell to a JSFunction. That
            // would probably require refactoring the way JSFunctions are built so that
            // we always allocate a FeedbackCell up front (if needed).
            // The feedback cell should never contain context specialized code.
            FeedbackCell::set_dispatch_handle(
                feedback_cell.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                Self::dispatch_handle(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            );
            Self::set_raw_feedback_cell_ReleaseStoreTag(
                function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                feedback_cell.internal_op_deref_const_6bcd5(),
                kReleaseStore,
                UPDATE_WRITE_BARRIER,
            );
        } else {
            FeedbackCell::set_value_ReleaseStoreTag(
                Self::raw_feedback_cell(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                <internal_Tagged_351e1<Union_Undefined_b0bf>>::internal_new_T_674_418ab::<ClosureFeedbackCellArray>(
                    feedback_cell_array.internal_op_deref_const_6bcd5(),
                ),
                kReleaseStore,
                UPDATE_WRITE_BARRIER,
            );
        }
        // Initialize the interrupt budget when initializing the feedback cell with
        // the closure feedback cell for the first time, whether the feedback cell
        // itself is new or not.
        Self::SetInterruptBudget(
            function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            isolate,
            budget_modification::kReset,
            __Cr_optional_15d95::<u8>::__Cr_new_7944d(),
        );
    }

    pub unsafe fn EnsureFeedbackVector(
        isolate: *mut Isolate,
        function: DirectHandle<Self>,
        compiled_scope: *mut IsCompiledScope,
    ) {
        rt::check!((*compiled_scope).is_compiled(), V8_Fatal, c"compiled_scope->is_compiled()");
        if Self::has_feedback_vector(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            return;
        }
        Self::CreateAndAttachFeedbackVector(isolate, function, compiled_scope);
    }

    pub unsafe fn CreateAndAttachFeedbackVector(
        isolate: *mut Isolate,
        function: DirectHandle<Self>,
        compiled_scope: *mut IsCompiledScope,
    ) {
        rt::check!((*compiled_scope).is_compiled(), V8_Fatal, c"compiled_scope->is_compiled()");
        let shared = DirectHandle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_439a9(
            Self::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        Self::EnsureClosureFeedbackCellArray(isolate, function);
        let closure_feedback_cell_array = DirectHandle::<ClosureFeedbackCellArray>::internal_new_T_Isolate_ptr_439a9(
            Self::closure_feedback_cell_array(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        DirectHandle::<FeedbackVector>::internal_new_T_674_f08ef(FeedbackVector::New(
            isolate,
            shared,
            closure_feedback_cell_array,
            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<FeedbackCell>(
                Self::raw_feedback_cell(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                isolate,
            ),
            compiled_scope,
        ));
        // EnsureClosureFeedbackCellArray should handle the special case where we need
        // to allocate a new feedback cell. Please look at comment in that function
        // for more details.
        Self::SetInterruptBudget(
            function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            isolate,
            budget_modification::kRaise,
            __Cr_optional_15d95::<u8>::__Cr_new_7944d(),
        );
        if (*v8_flags.p()).profile_guided_optimization.to_bool()
            && (*v8_flags.p()).profile_guided_optimization_for_empty_feedback_vector.to_bool()
            && *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FeedbackVector::length(
                Self::feedback_vector(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            )) == 0
        {
            if SharedFunctionInfo::cached_tiering_decision(
                Self::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            ) == cached_tiering_decision::kEarlyMaglev
            {
                Self::RequestOptimization(
                    function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    isolate,
                    code_kind::MAGLEV,
                    concurrency_mode::kConcurrent,
                );
            } else if SharedFunctionInfo::cached_tiering_decision(
                Self::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            ) == cached_tiering_decision::kEarlyTurbofan
            {
                Self::RequestOptimization(
                    function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    isolate,
                    code_kind::TURBOFAN_JS,
                    concurrency_mode::kConcurrent,
                );
            }
        }
    }

    /// Initializes the feedback cell of |function|. In lite mode, this would be
    /// initialized to the closure feedback cell array that holds the feedback
    /// cells for create closure calls from this function. In the regular mode,
    /// this allocates feedback vector.
    pub unsafe fn InitializeFeedbackCell(
        isolate: *mut Isolate,
        function: DirectHandle<Self>,
        is_compiled_scope: *mut IsCompiledScope,
        reset_budget_for_feedback_allocation: bool,
    ) {
        if Self::has_feedback_vector(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            let _cmp = base_CmpEQImpl_T_i32_455_c5fa3(
                *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FeedbackVector::length(
                    Self::feedback_vector(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                )),
                FeedbackMetadata::slot_count(
                    FeedbackVector::metadata(
                        Self::feedback_vector(function.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                            .op_arrow(),
                    )
                    .op_arrow(),
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"function->feedback_vector()->length().value() == function->feedback_vector()->metadata()->slot_count()");
            return;
        }
        let has_closure_feedback_cell_array =
            Self::has_closure_feedback_cell_array(function.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        if has_closure_feedback_cell_array {
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                    Self::closure_feedback_cell_array(function.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                        .op_arrow() as *const FixedArrayBase,
                )),
                FeedbackMetadata::create_closure_slot_count(
                    SharedFunctionInfo::feedback_metadata(
                        Self::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                    )
                    .op_arrow(),
                ) as u32,
            );
            rt::check!(_cmp, V8_Fatal, c"function->closure_feedback_cell_array()->ulength().value() == static_cast<uint32_t>(function->shared() ->feedback_metadata() ->create_closure_slot_count())");
        }
        // We also need a feedback vector for certain log events, collecting type
        // profile and more precise code coverage.
        let needs_feedback_vector = !(*v8_flags.p()).lazy_feedback_allocation.to_bool()
            || (*v8_flags.p()).log_function_events.to_bool()
            || !Isolate::is_best_effort_code_coverage(isolate)
            || SharedFunctionInfo::cached_tiering_decision(
                Self::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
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
                    function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    isolate,
                    budget_modification::kReset,
                    __Cr_optional_15d95::<u8>::__Cr_new_7944d(),
                );
            }
        } else {
            Self::EnsureClosureFeedbackCellArray(isolate, function);
        }
        // TODO(jgruber): Unduplicate these conditions from tiering-manager.cc.
        if SharedFunctionInfo::cached_tiering_decision(
            Self::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        ) != cached_tiering_decision::kPending
            && CanCompileWithBaseline(
                isolate,
                Self::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            )
            && Self::ActiveTierIsIgnition(
                function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            )
        {
            if (*v8_flags.p()).baseline_batch_compilation.to_bool() {
                BaselineBatchCompiler::EnqueueFunction(Isolate::baseline_batch_compiler(isolate), function);
            } else {
                let mut is_compiled_inner_scope = SharedFunctionInfo::is_compiled_scope_Isolate(
                    Self::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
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

/// Trigger initial map change dependency and optionally create a new initial
/// map instead of the old one.
pub unsafe fn SetInstancePrototype(
    isolate: *mut Isolate,
    function: DirectHandle<JSFunction>,
    old_initial_map: DirectHandle<Map>,
    prototype: DirectHandle<JSReceiver>,
) {
    // The function is already switched to a mode not containing initial map.
    // Complete any in-object slack tracking that is in progress at this point
    // because it is still tracking the old copy.
    if Map::IsInobjectSlackTrackingInProgress(old_initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
        MapUpdater::CompleteInobjectSlackTracking(isolate, old_initial_map.internal_op_deref_const_6bcd5());
    }
    // Make sure the initial map stays for essential JavaScript function objects
    // (the bootstrapper active case) and for some less common cases like builtin
    // function subclassing, while keeping lazy initial maps mode for regular
    // functions.
    if Bootstrapper::IsActive(Isolate::bootstrapper(isolate))
        || Map::instance_type(old_initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            != instance_types::JS_OBJECT_TYPE
    {
        let new_map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Copy_(
            isolate,
            old_initial_map,
            c"SetInstancePrototype".as_ptr(),
            SPECIAL_TRANSITION,
        ));
        JSFunction::SetInitialMap(
            isolate,
            function,
            new_map,
            DirectHandle_JSPrototype::new_T_669::<JSReceiver>(prototype),
        );
    }
    // Deoptimize all code that embeds the previous initial map.
    DependentCode::DeoptimizeDependencyGroups_Map(
        isolate,
        old_initial_map.internal_op_deref_const_6bcd5(),
        <Flags<u32>>::base_new_T_a7beb(DependentCode::kInitialMapChangedGroup),
    );
}

impl JSFunction {
    pub unsafe fn SetPrototype(isolate: *mut Isolate, function: DirectHandle<Self>, value: DirectHandle<Object>) {
        let mut old_initial_map = DirectHandle::<Map>::new();
        // If the value is not a JSReceiver, switch to a Tuple2 mode where the
        // first field stores an initial map (if it exists) or an instance
        // prototype (the prototype used for constructing objects) and the second
        // field stores the non-instance prototype value. See
        // https://tc39.es/ecma262/#sec-ordinarycreatefromconstructor and
        // https://tc39.es/ecma262/#sec-getprototypefromconstructor.
        let new_instance_prototype: DirectHandle<JSReceiver>;
        if !IsJSReceiver(value.internal_op_deref_const_1a7e3()) {
            let mut pomd = JSFunction_PrototypeOrInitialMapData::new();
            if Self::TryGetPrototypeOrInitialMap(
                function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                &raw mut pomd,
            ) {
                if pomd.has_non_instance_prototype {
                    // The function is already in a non-instance prototype mode, changing
                    // the prototype value does not affect the state of initial map. Since
                    // we don't track constness of the non-instance prototype value, we
                    // just need to update the tuple.
                    Tuple2::set_value2(
                        pomd.non_instance_prototype_tuple.op_arrow(),
                        value.internal_op_deref_const_1a7e3(),
                        kRelaxedStore,
                        UPDATE_WRITE_BARRIER,
                    );
                    return;
                }
                if pomd.has_initial_map {
                    old_initial_map = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(pomd.initial_map, isolate);
                }
            }
            // The function is currently in instance prototype mode or prototype is not
            // initialized yet, switch it to non-instance prototype mode by allocating
            // a Tuple2.
            new_instance_prototype = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<JSReceiver>(
                Self::GetIntrinsicDefaultProto(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                isolate,
            );
            // OptimizeAsPrototype machinery is not required because this object is
            // already a prototype.
            let new_prototype_or_initial_map: DirectHandle<HeapObject>;
            if !old_initial_map.is_null()
                && Map::prototype(old_initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                    .base
                    .base
                    .op_eq::<1>(new_instance_prototype.internal_op_deref_const_6bcd5().base.base)
            {
                // We are setting the same prototype value, so initial map does not
                // change.
                new_prototype_or_initial_map = DirectHandle::<HeapObject>::new_T_669::<Map>(old_initial_map);
                // Bypass invalidation of the old initial map.
                old_initial_map = DirectHandle::<Map>::new();
            } else {
                new_prototype_or_initial_map =
                    DirectHandle::<HeapObject>::new_T_669::<JSReceiver>(new_instance_prototype);
            }
            // Switch the function to non-instance prototype mode.
            let factory = Isolate::factory(isolate);
            let tuple = Factory::NewTuple2_RelaxedStoreTag(
                factory,
                DirectHandle::<Object>::new_T_669::<HeapObject>(new_prototype_or_initial_map),
                value,
                kRelaxedStore,
                allocation_type::kYoung,
            );
            Self::set_prototype_or_initial_map(
                function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                <internal_Tagged_351e1<Union_JSReceiver_Map_Tuple2_TheHole>>::internal_new_T_674_418ab::<Tuple2>(
                    tuple.internal_op_deref_const_6bcd5(),
                ),
                kReleaseStore,
                UPDATE_WRITE_BARRIER,
            );
        } else {
            // New prototype value is a JSReceiver, i.e. instance prototype.
            new_instance_prototype =
                internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(value, SourceLocation::CurrentIfDebug());
            let mut raw_initial_map = <internal_Tagged_c3d49<Map>>::new();
            if Self::TryGetInitialMap(
                function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                &raw mut raw_initial_map,
            ) {
                // Function has initial map.
                if Map::prototype(raw_initial_map.op_arrow())
                    .base
                    .base
                    .op_eq::<1>(new_instance_prototype.internal_op_deref_const_6bcd5().base.base)
                {
                    // We are setting the same prototype value, so initial map does not
                    // change. Just switch the function to instance prototype mode.
                    Self::set_prototype_or_initial_map(
                        function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        <internal_Tagged_351e1<Union_JSReceiver_Map_Tuple2_TheHole>>::internal_new_T_674_418ab::<Map>(
                            raw_initial_map,
                        ),
                        kReleaseStore,
                        UPDATE_WRITE_BARRIER,
                    );
                    return;
                }
                // Old initial map can't be reused. Fall through to switch the function
                // to instance prototype mode.
                old_initial_map = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(raw_initial_map, isolate);
            }
            // Switch function to instance prototype mode and let the initial map
            // be created lazily when needed.
            Self::set_prototype_or_initial_map(
                function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                <internal_Tagged_351e1<Union_JSReceiver_Map_Tuple2_TheHole>>::internal_new_T_674_418ab::<JSReceiver>(
                    new_instance_prototype.internal_op_deref_const_6bcd5(),
                ),
                kReleaseStore,
                UPDATE_WRITE_BARRIER,
            );
            if IsJSObjectThatCanBeTrackedAsPrototype_Tagged_HeapObject(
                new_instance_prototype.internal_op_deref_const_6bcd5().base,
            ) {
                // Optimize as prototype to detach it from its transition tree.
                JSObject::OptimizeAsPrototype(
                    internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSObject>(
                        new_instance_prototype,
                        SourceLocation::CurrentIfDebug(),
                    ),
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
        function: DirectHandle<Self>,
        initial_map: DirectHandle<Map>,
        prototype: DirectHandle_JSPrototype,
    ) {
        Self::SetInitialMap_DirectHandle_JSFunction(isolate, function, initial_map, prototype, function);
    }

    pub unsafe fn SetInitialMap_DirectHandle_JSFunction(
        isolate: *mut Isolate,
        function: DirectHandle<Self>,
        initial_map: DirectHandle<Map>,
        prototype: DirectHandle_JSPrototype,
        constructor: DirectHandle<Self>,
    ) {
        if Map::prototype(initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            .base
            .base
            .op_ne::<1>(prototype.internal_op_deref_const_5a375().base.base)
        {
            Map::SetPrototype(isolate, initial_map, prototype, true);
        }
        Map::SetConstructor(
            initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(constructor.internal_op_deref_const_6bcd5().base.base),
            UPDATE_WRITE_BARRIER,
        );
        // Set initial map while keeping the instance/non-instance prototype mode
        // intact.
        let mut pomd = JSFunction_PrototypeOrInitialMapData::new();
        if Self::TryGetPrototypeOrInitialMap(
            function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            &raw mut pomd,
        ) && pomd.has_non_instance_prototype
        {
            Tuple2::set_value1(
                pomd.non_instance_prototype_tuple.op_arrow(),
                Tagged_Object::new_TaggedImpl_1_usize(initial_map.internal_op_deref_const_6bcd5().base.base),
                kReleaseStore,
                UPDATE_WRITE_BARRIER,
            );
        } else {
            Self::set_prototype_or_initial_map(
                function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                <internal_Tagged_351e1<Union_JSReceiver_Map_Tuple2_TheHole>>::internal_new_T_674_418ab::<Map>(
                    initial_map.internal_op_deref_const_6bcd5(),
                ),
                kReleaseStore,
                UPDATE_WRITE_BARRIER,
            );
        }
        if (*v8_flags.p()).log_maps.to_bool() {
            if (*v8_flags.p()).log.to_bool() {
                V8FileLogger::MapEvent(
                    Isolate::v8_file_logger(isolate),
                    c"InitialMap".as_ptr(),
                    DirectHandle::<Map>::new(),
                    initial_map,
                    rt::EMPTY.as_ptr(),
                    DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<String_>(SharedFunctionInfo::DebugName(
                        isolate,
                        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<SharedFunctionInfo>(
                            Self::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                            isolate,
                        ),
                        StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true),
                    )),
                );
            }
        }
    }

    pub unsafe fn EnsureHasInitialMap(isolate: *mut Isolate, function: DirectHandle<Self>) {
        if Self::has_initial_map(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            return;
        }
        let expected_nof_properties = Self::CalculateExpectedNofProperties(isolate, function);
        // {CalculateExpectedNofProperties} can have had the side effect of creating
        // the initial map (e.g. it could have triggered an optimized compilation
        // whose dependency installation reentered {EnsureHasInitialMap}).
        if Self::has_initial_map(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            return;
        }
        // Create a new map with the size and number of in-object properties suggested
        // by the function.
        let instance_type: InstanceType = if IsResumableFunction(SharedFunctionInfo::kind(
            Self::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        )) {
            if IsAsyncGeneratorFunction(SharedFunctionInfo::kind(
                Self::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            )) {
                instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE
            } else {
                instance_types::JS_GENERATOR_OBJECT_TYPE
            }
        } else {
            instance_types::JS_OBJECT_TYPE
        };
        let mut instance_size: i32 = 0;
        let mut inobject_properties: i32 = 0;
        Self::CalculateInstanceSizeHelper(
            instance_type,
            0,
            expected_nof_properties,
            &raw mut instance_size,
            &raw mut inobject_properties,
        );
        let creation_context = DirectHandle::<NativeContext>::internal_new_T_Isolate_ptr_439a9(
            Self::native_context(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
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
        let prototype: DirectHandle<JSReceiver>;
        if Self::has_instance_prototype(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            prototype = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<JSReceiver>(
                Self::instance_prototype(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                isolate,
            );
            Map::set_prototype(
                map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                Tagged_JSPrototype::internal_new_T_674_418ab::<JSReceiver>(prototype.internal_op_deref_const_6bcd5()),
                UPDATE_WRITE_BARRIER,
            );
        } else {
            prototype = DirectHandle::<JSReceiver>::new_T_669::<JSObject>(Factory::NewFunctionPrototype(
                Isolate::factory(isolate),
                function,
            ));
            Map::SetPrototype(isolate, map, DirectHandle_JSPrototype::new_T_669::<JSReceiver>(prototype), true);
        }
        // Finally link initial map and constructor function.
        // This is a CHECK since the prototype could be Null according to the type
        // system.
        // TODO(leszeks): Figure out if this CHECK is needed.
        rt::check!(
            IsJSReceiver_Tagged_HeapObject(prototype.internal_op_deref_const_6bcd5().base),
            V8_Fatal,
            c"IsJSReceiver(*prototype)"
        );
        // Initialize slack tracking before publishing the map to concurrent readers.
        Map::StartInobjectSlackTracking(map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        Self::SetInitialMap(isolate, function, map, DirectHandle_JSPrototype::new_T_669::<JSReceiver>(prototype));
    }
}

pub unsafe fn FastInitializeDerivedMap(
    isolate: *mut Isolate,
    new_target: DirectHandle<JSFunction>,
    constructor: DirectHandle<JSFunction>,
    constructor_initial_map: DirectHandle<Map>,
) -> bool {
    // Use the default intrinsic prototype instead.
    if !JSFunction::has_prototype_slot(new_target.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
        return false;
    }
    // Check that |function|'s initial map still in sync with the |constructor|,
    // otherwise we must create a new initial map for |function|.
    if JSFunction::has_initial_map(new_target.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        && Map::GetConstructor(
            JSFunction::initial_map(new_target.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        )
        .base
        .op_eq::<1>(constructor.internal_op_deref_const_6bcd5().base.base)
    {
        return true;
    }
    let instance_type =
        Map::instance_type(constructor_initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    // Create a new map with the size and number of in-object properties
    // suggested by |function|.

    // Link initial map and constructor function if the new.target is actually a
    // subclass constructor.
    if !IsDerivedConstructor(SharedFunctionInfo::kind(
        JSFunction::shared(new_target.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
    )) {
        return false;
    }
    let mut instance_size: i32 = 0;
    let mut in_object_properties: i32 = 0;
    let embedder_fields =
        JSObject::GetEmbedderFieldCount_Tagged_Map(constructor_initial_map.internal_op_deref_const_6bcd5());
    // Constructor expects certain number of in-object properties to be in the
    // object. However, CalculateExpectedNofProperties() may return smaller value
    // if 1) the constructor is not in the prototype chain of new_target, or
    // 2) the prototype chain is modified during iteration, or 3) compilation
    // failure occur during prototype chain iteration.
    // So we take the maximum of two values.
    let expected_nof_properties = (SharedFunctionInfo::expected_nof_properties(
        JSFunction::shared(constructor.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
    ) as i32)
        .max(JSFunction::CalculateExpectedNofProperties(isolate, new_target));
    JSFunction::CalculateInstanceSizeHelper(
        instance_type,
        embedder_fields,
        expected_nof_properties,
        &raw mut instance_size,
        &raw mut in_object_properties,
    );
    let pre_allocated =
        Map::GetInObjectProperties(constructor_initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            .wrapping_sub(Map::UnusedPropertyFields(
                constructor_initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ));
    let _cmp = CmpLEImpl_i32_i32(
        Map::UsedInstanceSize(constructor_initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        instance_size,
    );
    rt::check!(_cmp, V8_Fatal, c"constructor_initial_map->UsedInstanceSize() <= instance_size");
    let unused_property_fields = in_object_properties.wrapping_sub(pre_allocated);
    let map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::CopyInitialMap_i32(
        isolate,
        constructor_initial_map,
        instance_size,
        in_object_properties,
        unused_property_fields,
    ));
    Map::set_new_target_is_base(map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), false);
    // Initialize slack tracking before publishing the map to concurrent readers.
    Map::set_construction_counter(map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), Map::kNoSlackTracking);
    Map::StartInobjectSlackTracking(map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let prototype = DirectHandle::<JSReceiver>::internal_new_T_Isolate_ptr_439a9(
        JSFunction::instance_prototype(new_target.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        isolate,
    );
    JSFunction::SetInitialMap_DirectHandle_JSFunction(
        isolate,
        new_target,
        map,
        DirectHandle_JSPrototype::new_T_669::<JSReceiver>(prototype),
        constructor,
    );
    true
}

impl JSFunction {
    pub unsafe fn GetDerivedMap(
        isolate: *mut Isolate,
        constructor: DirectHandle<Self>,
        new_target: DirectHandle<JSReceiver>,
    ) -> MaybeHandle<Map> {
        Self::EnsureHasInitialMap(isolate, constructor);
        let mut constructor_initial_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            Self::initial_map(constructor.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        if new_target
            .internal_op_deref_const_6bcd5()
            .base
            .base
            .op_eq::<1>(constructor.internal_op_deref_const_6bcd5().base.base)
        {
            return MaybeHandle::<Map>::new_T_39::<Map>(indirect_handle_Isolate_ptr::<Map>(
                constructor_initial_map,
                isolate,
            ));
        }
        // Fast case, new.target is a subclass of constructor. The map is cacheable
        // (and may already have been cached). new.target.prototype is guaranteed to
        // be a JSReceiver.
        let new_target_instance_type = Map::instance_type(
            HeapObject::map(new_target.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                .op_arrow(),
        );
        if IsJSFunction_InstanceType(new_target_instance_type) {
            let function = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, Self>(
                new_target,
                SourceLocation::CurrentIfDebug(),
            );
            if FastInitializeDerivedMap(isolate, function, constructor, constructor_initial_map) {
                return MaybeHandle::<Map>::new_T_39::<Map>(internal_handle_T_Isolate_ptr_72_3c72b::<Map>(
                    Self::initial_map(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    isolate,
                ));
            }
        }
        // Slow path, new.target is either a proxy object or can't cache the map.
        // new.target.prototype is not guaranteed to be a JSReceiver, and may need to
        // fall back to the intrinsicDefaultProto.
        let mut prototype = DirectHandle::<Object>::new();
        if IsJSFunction_InstanceType(new_target_instance_type)
            && Self::has_prototype_slot(
                internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, Self>(
                    new_target,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow(),
            )
        {
            let function = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, Self>(
                new_target,
                SourceLocation::CurrentIfDebug(),
            );
            // Make sure the new.target.prototype is cached.
            Self::EnsureHasInitialMap(isolate, function);
            prototype =
                DirectHandle::<Object>::new_T_669::<JSAny>(internal_direct_handle_T_Isolate_ptr_140_5390d::<JSAny>(
                    Self::prototype(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    isolate,
                ));
        } else {
            // The new.target is a constructor but it's not a JSFunction with
            // a prototype slot, so get the prototype property.
            let prototype_string = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_prototype_string_dca74(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
            if !JSReceiver::GetProperty_DirectHandle_Name(
                isolate,
                new_target,
                DirectHandle::<Name>::new_T_669::<String_>(prototype_string),
            )
            .internal_To_T_const_85_50569(&raw mut prototype)
            {
                return MaybeHandle::<Map>::new_NullMaybeType(kNullMaybe);
            }
            // The above prototype lookup might change the constructor and its
            // prototype, hence we have to reload the initial map.
            Self::EnsureHasInitialMap(isolate, constructor);
            constructor_initial_map = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(
                Self::initial_map(constructor.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                isolate,
            );
        }
        // If prototype is not a JSReceiver, fetch the intrinsicDefaultProto from the
        // correct realm. Rather than directly fetching the .prototype, we fetch the
        // constructor that points to the .prototype. This relies on
        // constructor.prototype being FROZEN for those constructors.
        if !IsJSReceiver(prototype.internal_op_deref_const_1a7e3()) {
            let mut native_context = DirectHandle::<NativeContext>::new();
            if !JSReceiver::GetFunctionRealm(new_target).internal_To_T_const_289_0bbc7(&raw mut native_context) {
                return MaybeHandle::<Map>::new_NullMaybeType(kNullMaybe);
            }
            let maybe_index =
                DirectHandle::<Object>::internal_new_T_674_f08ef(JSReceiver::GetDataProperty_Isolate_ptr(
                    isolate,
                    DirectHandle::<JSReceiver>::new_T_669::<Self>(constructor),
                    DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
                        FactoryBase::<Factory>::internal_native_context_index_symbol_23346(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>
                        ),
                    ),
                    StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true),
                ));
            let index = if HeapObject::IsSmi_Object(maybe_index.internal_op_deref_const_1a7e3()) {
                Smi::ToInt(maybe_index.internal_op_deref_const_1a7e3())
            } else {
                Context::OBJECT_FUNCTION_INDEX as i32
            } as Context_Field;
            let mut maybe_realm_constructor = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                Context::GetNoCell(
                    native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
                    index as i32,
                ),
                isolate,
            );
            if IsUndefined(maybe_realm_constructor.internal_op_deref_const_1a7e3()) {
                // The constructor might belong to a lazily initialized part of the
                // context. Try to initialize it.
                Bootstrapper::InitializeLazyPartOfContext(Isolate::bootstrapper(isolate), native_context, index);
                maybe_realm_constructor = direct_handle_Object(
                    Context::GetNoCell(
                        native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
                        index as i32,
                    ),
                    isolate,
                );
            }
            let mut realm_constructor = DirectHandle::<Self>::new();
            if !TryCast_JSFunction_Object_DirectHandle(maybe_realm_constructor, &raw mut realm_constructor) {
                V8_Fatal(c"Context does not have a constructor at index %d".as_ptr(), rt::va!(index as i32));
            }
            prototype =
                DirectHandle::<Object>::new_T_669::<JSAny>(internal_direct_handle_T_Isolate_ptr_140_5390d::<JSAny>(
                    Self::prototype(realm_constructor.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    isolate,
                ));
        }
        MaybeHandle::<Map>::new_T_39::<Map>(Map::GetDerivedMap(
            isolate,
            constructor_initial_map,
            internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(prototype, SourceLocation::CurrentIfDebug()),
        ))
    }
}

const _: () = assert!(
    Context::BIGINT64_ARRAY_FUN_INDEX as i32
        == Context::FIRST_FIXED_TYPED_ARRAY_FUN_INDEX + BIGINT64_ELEMENTS as i32
            - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
);

const _: () = assert!(
    Context::BIGUINT64_ARRAY_FUN_INDEX as i32
        == Context::FIRST_FIXED_TYPED_ARRAY_FUN_INDEX + BIGUINT64_ELEMENTS as i32
            - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
);

const _: () = assert!(
    Context::FLOAT16_ARRAY_FUN_INDEX as i32
        == Context::FIRST_FIXED_TYPED_ARRAY_FUN_INDEX + FLOAT16_ELEMENTS as i32
            - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
);

const _: () = assert!(
    Context::FLOAT32_ARRAY_FUN_INDEX as i32
        == Context::FIRST_FIXED_TYPED_ARRAY_FUN_INDEX + FLOAT32_ELEMENTS as i32
            - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
);

const _: () = assert!(
    Context::FLOAT64_ARRAY_FUN_INDEX as i32
        == Context::FIRST_FIXED_TYPED_ARRAY_FUN_INDEX + FLOAT64_ELEMENTS as i32
            - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
);

const _: () = assert!(
    Context::INT16_ARRAY_FUN_INDEX as i32
        == Context::FIRST_FIXED_TYPED_ARRAY_FUN_INDEX + INT16_ELEMENTS as i32
            - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
);

const _: () = assert!(
    Context::INT32_ARRAY_FUN_INDEX as i32
        == Context::FIRST_FIXED_TYPED_ARRAY_FUN_INDEX + INT32_ELEMENTS as i32
            - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
);

const _: () = assert!(
    Context::INT8_ARRAY_FUN_INDEX as i32
        == Context::FIRST_FIXED_TYPED_ARRAY_FUN_INDEX + INT8_ELEMENTS as i32
            - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
);

const _: () = assert!(
    Context::RAB_GSAB_BIGINT64_ARRAY_MAP_INDEX as i32
        == Context::FIRST_RAB_GSAB_TYPED_ARRAY_MAP_INDEX + BIGINT64_ELEMENTS as i32
            - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
);

const _: () = assert!(
    Context::RAB_GSAB_BIGUINT64_ARRAY_MAP_INDEX as i32
        == Context::FIRST_RAB_GSAB_TYPED_ARRAY_MAP_INDEX + BIGUINT64_ELEMENTS as i32
            - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
);

const _: () = assert!(
    Context::RAB_GSAB_FLOAT16_ARRAY_MAP_INDEX as i32
        == Context::FIRST_RAB_GSAB_TYPED_ARRAY_MAP_INDEX + FLOAT16_ELEMENTS as i32
            - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
);

const _: () = assert!(
    Context::RAB_GSAB_FLOAT32_ARRAY_MAP_INDEX as i32
        == Context::FIRST_RAB_GSAB_TYPED_ARRAY_MAP_INDEX + FLOAT32_ELEMENTS as i32
            - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
);

const _: () = assert!(
    Context::RAB_GSAB_FLOAT64_ARRAY_MAP_INDEX as i32
        == Context::FIRST_RAB_GSAB_TYPED_ARRAY_MAP_INDEX + FLOAT64_ELEMENTS as i32
            - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
);

const _: () = assert!(
    Context::RAB_GSAB_INT16_ARRAY_MAP_INDEX as i32
        == Context::FIRST_RAB_GSAB_TYPED_ARRAY_MAP_INDEX + INT16_ELEMENTS as i32
            - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
);

const _: () = assert!(
    Context::RAB_GSAB_INT32_ARRAY_MAP_INDEX as i32
        == Context::FIRST_RAB_GSAB_TYPED_ARRAY_MAP_INDEX + INT32_ELEMENTS as i32
            - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
);

const _: () = assert!(
    Context::RAB_GSAB_INT8_ARRAY_MAP_INDEX as i32
        == Context::FIRST_RAB_GSAB_TYPED_ARRAY_MAP_INDEX + INT8_ELEMENTS as i32
            - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
);

const _: () = assert!(
    Context::RAB_GSAB_UINT16_ARRAY_MAP_INDEX as i32
        == Context::FIRST_RAB_GSAB_TYPED_ARRAY_MAP_INDEX + UINT16_ELEMENTS as i32
            - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
);

const _: () = assert!(
    Context::RAB_GSAB_UINT32_ARRAY_MAP_INDEX as i32
        == Context::FIRST_RAB_GSAB_TYPED_ARRAY_MAP_INDEX + UINT32_ELEMENTS as i32
            - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
);

const _: () = assert!(
    Context::RAB_GSAB_UINT8_ARRAY_MAP_INDEX as i32
        == Context::FIRST_RAB_GSAB_TYPED_ARRAY_MAP_INDEX + UINT8_ELEMENTS as i32
            - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
);

const _: () = assert!(
    Context::RAB_GSAB_UINT8_CLAMPED_ARRAY_MAP_INDEX as i32
        == Context::FIRST_RAB_GSAB_TYPED_ARRAY_MAP_INDEX + UINT8_CLAMPED_ELEMENTS as i32
            - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
);

const _: () = assert!(
    Context::UINT16_ARRAY_FUN_INDEX as i32
        == Context::FIRST_FIXED_TYPED_ARRAY_FUN_INDEX + UINT16_ELEMENTS as i32
            - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
);

const _: () = assert!(
    Context::UINT32_ARRAY_FUN_INDEX as i32
        == Context::FIRST_FIXED_TYPED_ARRAY_FUN_INDEX + UINT32_ELEMENTS as i32
            - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
);

const _: () = assert!(
    Context::UINT8_ARRAY_FUN_INDEX as i32
        == Context::FIRST_FIXED_TYPED_ARRAY_FUN_INDEX + UINT8_ELEMENTS as i32
            - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
);

const _: () = assert!(
    Context::UINT8_CLAMPED_ARRAY_FUN_INDEX as i32
        == Context::FIRST_FIXED_TYPED_ARRAY_FUN_INDEX + UINT8_CLAMPED_ELEMENTS as i32
            - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
);

pub unsafe fn TypedArrayElementsKindToConstructorIndex(elements_kind: ElementsKind) -> i32 {
    Context::FIRST_FIXED_TYPED_ARRAY_FUN_INDEX + elements_kind as i32 - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
}

pub unsafe fn TypedArrayElementsKindToRabGsabCtorIndex(elements_kind: ElementsKind) -> i32 {
    Context::FIRST_RAB_GSAB_TYPED_ARRAY_MAP_INDEX + elements_kind as i32 - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
}

impl JSFunction {
    /// Like GetDerivedMap, but returns a map with a RAB / GSAB ElementsKind.
    pub unsafe fn GetDerivedRabGsabTypedArrayMap(
        isolate: *mut Isolate,
        constructor: DirectHandle<Self>,
        new_target: DirectHandle<JSReceiver>,
    ) -> MaybeDirectHandle<Map> {
        let maybe_map =
            MaybeDirectHandle::<Map>::internal_new_T_271_1b3f5(Self::GetDerivedMap(isolate, constructor, new_target));
        let mut map = DirectHandle::<Map>::new();
        if !maybe_map.internal_ToHandle_T_const_282_87837(&raw mut map) {
            return MaybeDirectHandle::<Map>::new();
        }
        let context = Context::native_context(Isolate::context(isolate).op_arrow());
        let mut ctor_index = TypedArrayElementsKindToConstructorIndex(Map::elements_kind(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ));
        if new_target
            .internal_op_deref_const_6bcd5()
            .base
            .base
            .op_eq::<1>(Context::GetNoCell(context.op_arrow() as *mut Context, ctor_index).base)
        {
            ctor_index = TypedArrayElementsKindToRabGsabCtorIndex(Map::elements_kind(
                map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ));
            return MaybeDirectHandle::<Map>::new_T_259::<Map>(internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
                    Context::GetNoCell(context.op_arrow() as *mut Context, ctor_index),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            ));
        }
        // This only happens when subclassing TypedArrays. Create a new map with the
        // corresponding RAB / GSAB ElementsKind. Note: the map is not cached and
        // reused -> every array gets a unique map, making ICs slow.
        let rab_gsab_map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Copy_(
            isolate,
            map,
            c"RAB / GSAB".as_ptr(),
            SPECIAL_TRANSITION,
        ));
        Map::set_elements_kind(
            rab_gsab_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            GetCorrespondingRabGsabElementsKind(Map::elements_kind(
                map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            )),
        );
        MaybeDirectHandle::<Map>::new_T_259::<Map>(rab_gsab_map)
    }

    /// Like GetDerivedMap, but can be used for DataViews for retrieving / creating
    /// a map with a JS_RAB_GSAB_DATA_VIEW instance type.
    pub unsafe fn GetDerivedRabGsabDataViewMap(
        isolate: *mut Isolate,
        new_target: DirectHandle<JSReceiver>,
    ) -> MaybeDirectHandle<Map> {
        let context = DirectHandle::<Context>::internal_new_T_Isolate_ptr_439a9(
            <internal_Tagged_c3d49<Context>>::internal_new_T_768_2b277::<NativeContext>(Context::native_context(
                Isolate::context(isolate).op_arrow(),
            )),
            isolate,
        );
        let constructor = DirectHandle::<Self>::internal_new_T_Isolate_ptr_439a9(
            Context::data_view_fun(context.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        let maybe_map =
            MaybeDirectHandle::<Map>::internal_new_T_271_1b3f5(Self::GetDerivedMap(isolate, constructor, new_target));
        let mut map = DirectHandle::<Map>::new();
        if !maybe_map.internal_ToHandle_T_const_282_87837(&raw mut map) {
            return MaybeDirectHandle::<Map>::new();
        }
        if map
            .internal_op_deref_const_6bcd5()
            .base
            .base
            .op_eq::<1>(Self::initial_map(constructor.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base.base)
        {
            return MaybeDirectHandle::<Map>::new_T_259::<Map>(internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(
                internal_Cast_T_SourceLocation_520_d1ea1::<Map, Map>(
                    Context::js_rab_gsab_data_view_map(context.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            ));
        }
        // This only happens when subclassing DataViews. Create a new map with the
        // JS_RAB_GSAB_DATA_VIEW instance type. Note: the map is not cached and
        // reused -> every data view gets a unique map, making ICs slow.
        let rab_gsab_map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Copy_(
            isolate,
            map,
            c"RAB / GSAB".as_ptr(),
            SPECIAL_TRANSITION,
        ));
        Map::set_instance_type(
            rab_gsab_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE,
        );
        MaybeDirectHandle::<Map>::new_T_259::<Map>(rab_gsab_map)
    }

    /// If slack tracking is active, it computes instance size of the initial map
    /// with minimum permissible object slack.  If it is not active, it simply
    /// returns the initial map's instance size.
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

pub unsafe fn UseFastFunctionNameLookup(isolate: *mut Isolate, map: internal_Tagged_c3d49<Map>) -> bool {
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
        .op_ne::<1>(roots.name_string().base.base.base)
        || !DescriptorArray::GetValue(descriptors.op_arrow(), kNameIndex).base.GetHeapObjectIfStrong_Isolate_ptr::<{
            TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965
        }>(isolate, &raw mut value)
    {
        return false;
    }
    IsAccessorInfo_Tagged_HeapObject(value)
}

impl JSFunction {
    /// The function's name if it is configured, otherwise shared function info
    /// debug name.
    pub unsafe fn GetDebugName(
        isolate: *mut Isolate,
        function: DirectHandle<Self>,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) -> DirectHandle<String_> {
        // Below we use the same fast-path that we already established for
        // Function.prototype.bind(), where we avoid a slow "name" property
        // lookup if the DescriptorArray for the |function| still has the
        // "name" property at the original spot and that property is still
        // implemented via an AccessorInfo (which effectively means that
        // it must be the FunctionNameGetter).
        if !UseFastFunctionNameLookup(
            isolate,
            HeapObject::map(function.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
        ) {
            // Normally there should be an else case for the fast-path check
            // above, which should invoke JSFunction::GetName(), since that's
            // what the FunctionNameGetter does, however GetDataProperty() has
            // never invoked accessors and thus always returned undefined for
            // JSFunction where the "name" property is untouched, so we retain
            // that exact behavior and go with SharedFunctionInfo::DebugName()
            // in case of the fast-path.
            let name = DirectHandle::<Object>::internal_new_T_674_f08ef(JSReceiver::GetDataProperty_Isolate_ptr(
                isolate,
                DirectHandle::<JSReceiver>::new_T_669::<Self>(function),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_name_string_1aaa9(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                allow_allocation,
            ));
            if IsString(name.internal_op_deref_const_1a7e3()) {
                return internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(
                    name,
                    SourceLocation::CurrentIfDebug(),
                );
            }
        }
        DirectHandle::<String_>::internal_new_T_674_f08ef(SharedFunctionInfo::DebugName(
            isolate,
            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<SharedFunctionInfo>(
                Self::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                isolate,
            ),
            allow_allocation,
        ))
    }

    /// ES6 section 9.2.11 SetFunctionName
    /// Because of the way this abstract operation is used in the spec,
    /// it should never fail, but in practice it will fail if the generated
    /// function name's length exceeds String::kMaxLength.
    pub unsafe fn SetName(
        isolate: *mut Isolate,
        function: DirectHandle<Self>,
        name: DirectHandle<Name>,
        prefix: DirectHandle<String_>,
    ) -> bool {
        let mut function_name = DirectHandle::<String_>::new();
        if !Name::ToFunctionName(isolate, name).internal_To_T_const_289_0bbc7(&raw mut function_name) {
            return false;
        }
        if String_::length(prefix.op_arrow().internal_op_arrow_const_e867b().op_arrow()) > 0 {
            rt::local!(builder, IncrementalStringBuilder);
            IncrementalStringBuilder::ctor(builder, isolate);
            IncrementalStringBuilder::AppendString_DirectHandle_String_(builder, prefix);
            IncrementalStringBuilder::AppendCharacter(builder, b' ');
            IncrementalStringBuilder::AppendString_DirectHandle_String_(builder, function_name);
            if !IncrementalStringBuilder::Finish(builder, kThrowOnError)
                .internal_To_T_const_289_0bbc7(&raw mut function_name)
            {
                return false;
            }
        }
        if JSObject::DefinePropertyOrElementIgnoreAttributes(
            DirectHandle::<JSObject>::new_T_669::<Self>(function),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_name_string_1aaa9(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            DirectHandle::<Object>::new_T_669::<String_>(function_name),
            DONT_ENUM | READ_ONLY,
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
    shared_info: DirectHandle<SharedFunctionInfo>,
    should_throw: ShouldThrow,
) -> MaybeDirectHandle<String_> {
    rt::local!(builder, IncrementalStringBuilder);
    IncrementalStringBuilder::ctor(builder, isolate);
    IncrementalStringBuilder::AppendCStringLiteral::<10, 10>(builder, rt::literal(b"function \0"));
    IncrementalStringBuilder::AppendString_DirectHandle_String_(
        builder,
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<String_>(
            SharedFunctionInfo::Name(shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        ),
    );
    IncrementalStringBuilder::AppendCStringLiteral::<21, 21>(builder, rt::literal(b"() { [native code] }\0"));
    IncrementalStringBuilder::Finish(builder, should_throw)
}

impl JSFunction {
    /// The function's string representation implemented according to
    /// ES6 section 19.2.3.5 Function.prototype.toString ( ).
    pub unsafe fn ToString(
        isolate: *mut Isolate,
        function: DirectHandle<Self>,
        should_throw: ShouldThrow,
    ) -> MaybeDirectHandle<String_> {
        let shared_info = DirectHandle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_439a9(
            Self::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        // Check if {function} should hide its source code.
        if !SharedFunctionInfo::IsUserJavaScript(shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            return NativeCodeFunctionSourceString(isolate, shared_info, should_throw);
        }
        if IsClassConstructor(SharedFunctionInfo::kind(
            shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        )) {
            // Check if we should print {function} as a class.
            let maybe_class_positions =
                DirectHandle::<Object>::internal_new_T_674_f08ef(JSReceiver::GetDataProperty_Isolate_ptr(
                    isolate,
                    DirectHandle::<JSReceiver>::new_T_669::<Self>(function),
                    DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
                        FactoryBase::<Factory>::internal_class_positions_symbol_6dc81(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>
                        ),
                    ),
                    StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true),
                ));
            if IsClassPositions(maybe_class_positions.internal_op_deref_const_1a7e3()) {
                let class_positions = internal_Cast_Tagged_Object_SourceLocation_520_19179::<ClassPositions>(
                    maybe_class_positions.internal_op_deref_const_1a7e3(),
                    SourceLocation::CurrentIfDebug(),
                );
                let start_position = ClassPositions::start(class_positions.op_arrow());
                let end_position = ClassPositions::end(class_positions.op_arrow());
                let script_source = Handle::<String_>::internal_new_T_Isolate_ptr_8d6f3(
                    internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<String_, Undefined>, String_>(
                        Script::source(
                            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                                SharedFunctionInfo::script(
                                    shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                ),
                                SourceLocation::CurrentIfDebug(),
                            )
                            .op_arrow(),
                        ),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                );
                return MaybeDirectHandle::<String_>::new_T_263::<String_>(Factory::NewSubString_String__Handle(
                    Isolate::factory(isolate),
                    script_source,
                    start_position as u32,
                    end_position as u32,
                ));
            }
        }
        // Check if we have source code for the {function}.
        if !SharedFunctionInfo::HasSourceCode(shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            || SharedFunctionInfo::StartPosition(shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                == SharedFunctionInfo::EndPosition(shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        {
            return NativeCodeFunctionSourceString(isolate, shared_info, should_throw);
        }
        if SharedFunctionInfo::function_token_position(
            shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ) == kNoSourcePosition
        {
            // If the function token position isn't valid, return [native code] to
            // ensure calling eval on the returned source code throws rather than
            // giving inconsistent call behaviour.
            Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kFunctionTokenOffsetTooLongForToString);
            return NativeCodeFunctionSourceString(isolate, shared_info, should_throw);
        }
        MaybeDirectHandle::<String_>::new_T_263::<String_>(internal_Cast_T_SourceLocation_520_d4b93::<Object, String_>(
            SharedFunctionInfo::GetSourceCodeHarmony(isolate, shared_info),
            SourceLocation::CurrentIfDebug(),
        ))
    }

    /// Calculate the instance size and in-object properties count.
    /// {CalculateExpectedNofProperties} can trigger compilation.
    pub unsafe fn CalculateExpectedNofProperties(isolate: *mut Isolate, function: DirectHandle<Self>) -> i32 {
        let mut expected_nof_properties: i32 = 0;
        {
            rt::local!(iter, PrototypeIterator);
            PrototypeIterator::ctor_DirectHandle_JSReceiver(
                iter,
                isolate,
                DirectHandle::<JSReceiver>::new_T_669::<Self>(function),
                kStartAtReceiver,
                PrototypeIterator::END_AT_NULL,
            );
            while !PrototypeIterator::IsAtEnd(iter) {
                let current = PrototypeIterator::GetCurrent_PrototypeIterator_ref::<JSReceiver>(iter);
                if !IsJSFunction_Tagged_HeapObject(current.internal_op_deref_const_6bcd5().base) {
                    break;
                }
                let func = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, Self>(
                    current,
                    SourceLocation::CurrentIfDebug(),
                );
                // The super constructor should be compiled for the number of expected
                // properties to be available.
                let shared = DirectHandle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_439a9(
                    Self::shared(func.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    isolate,
                );
                let mut is_compiled_scope = SharedFunctionInfo::is_compiled_scope_Isolate(
                    shared.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    isolate,
                );
                if is_compiled_scope.is_compiled()
                    || Compiler::Compile(isolate, func, Compiler::CLEAR_EXCEPTION, &raw mut is_compiled_scope)
                {
                    let count = SharedFunctionInfo::expected_nof_properties(
                        shared.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    ) as i32;
                    // Check that the estimate is sensible.
                    if expected_nof_properties <= JSObject::kMaxInObjectProperties - count {
                        expected_nof_properties += count;
                    } else {
                        return JSObject::kMaxInObjectProperties;
                    }
                } else {
                    // In case there was a compilation error proceed iterating in case there
                    // will be a builtin function in the prototype chain that requires
                    // certain number of in-object properties.
                }
                PrototypeIterator::Advance(iter);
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

    pub unsafe fn CalculateInstanceSizeHelper(
        instance_type: InstanceType,
        mut requested_embedder_fields: i32,
        requested_in_object_properties: i32,
        instance_size: *mut i32,
        in_object_properties: *mut i32,
    ) {
        let header_size = JSObject::GetHeaderSize_InstanceType(instance_type);
        requested_embedder_fields = requested_embedder_fields.wrapping_mul(kEmbedderDataSlotSizeInTaggedSlots);
        let max_nof_fields = JSObject::kMaxInstanceSize.wrapping_sub(header_size) >> kTaggedSizeLog2;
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
        *instance_size =
            header_size.wrapping_add(requested_embedder_fields.wrapping_add(*in_object_properties) << kTaggedSizeLog2);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            *in_object_properties,
            ((*instance_size).wrapping_sub(header_size) >> kTaggedSizeLog2).wrapping_sub(requested_embedder_fields),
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

    /// Unconditionally clear the type feedback vector, even those that we usually
    /// keep (e.g.: BinaryOp feedback).
    pub unsafe fn ClearAllTypeFeedbackInfoForTesting(this: *mut Self, isolate: *mut Isolate) {
        Self::ResetIfCodeFlushed(this, isolate, &mut rt::scoped(__Cr_optional_695cf::<__Cr_function_fn_667c0, __Cr___optional_move_base_function_fn_0_1039c>::__Cr_new_nullopt_t_77985(nullopt)).0);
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
            let bytecode_array = Handle::<BytecodeArray>::internal_new_T_Isolate_ptr_8d6f3(
                SharedFunctionInfo::GetBytecodeArray_Isolate(Self::shared(this).op_arrow(), isolate),
                isolate,
            );
            {
                rt::local!(it, BytecodeArrayIterator);
                BytecodeArrayIterator::ctor(it, bytecode_array, 0);
                let _it = rt::guard(it);
                while !BytecodeArrayIterator::done(it) {
                    'next: {
                        if !Bytecodes::IsEmbeddedFeedbackBytecode(BytecodeArrayIterator::current_bytecode(it)) {
                            break 'next;
                        }
                        let operand_index: i32 =
                            if Bytecodes::IsUnaryOpWithEmbeddedFeedback(BytecodeArrayIterator::current_bytecode(it)) {
                                kUnaryEmbeddedFeedbackOperandIndex
                            } else {
                                kEmbeddedFeedbackOperandIndex
                            };
                        BytecodeArray::set(
                            bytecode_array.internal_op_arrow_const_e867b().op_arrow(),
                            BytecodeArrayIterator::GetEmbeddedFeedbackOffset(it, operand_index)
                                .wrapping_add(kHeapObjectTag)
                                .wrapping_sub(BytecodeArray::kHeaderSize),
                            kUninitializedEmbeddedFeedback as u8,
                        );
                    }
                    BytecodeArrayIterator::Advance(it);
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
                Builtins::code_handle(Isolate::builtins(isolate), builtin::InterpreterEntryTrampoline)
                    .internal_op_deref_const_a21ff(),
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
    pub bound_target_function_: TaggedMember<JSCallable>,
    pub bound_this_: TaggedMember<Union_Smi_HeapNumber_66d4>,
    pub bound_arguments_: TaggedMember<FixedArray>,
}

impl JSBoundFunction {
    pub const kHeaderSize: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWrappedFunction {
    pub base: JSFunctionOrBoundFunctionOrWrappedFunction,
    pub wrapped_target_function_: TaggedMember<JSCallable>,
    pub context_: TaggedMember<NativeContext>,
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
    pub shared_function_info_: TaggedMember<SharedFunctionInfo>,
    pub context_: TaggedMember<Context>,
    pub feedback_cell_: TaggedMember<FeedbackCell>,
}

impl JSFunction {
    /// Fast binding requires length and name accessors.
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
    pub prototype_or_initial_map_: TaggedMember<Union_JSReceiver_Map_Tuple2_TheHole>,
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
